"""Turn a resolved Wwise event into a sample stream and play it.

``EventTimeline`` expands what ``wwise_bank.event_playback`` returns (voices,
random/sequence containers, layers) into timed placements, lazily, so
infinite loops cost nothing ahead of time. ``Mixer`` sums the placements
into 48 kHz stereo int16 blocks. ``WinmmOutput`` streams those blocks to the
default Windows audio device through winmm ``waveOut`` (ctypes, no extra
package). ``StreamPlayer`` ties them together on one background thread.

Approximations (documented in docs/shared/fixes/sound.md): no 3D attenuation or
panning (the viewer has no listener), no RTPC/state/bus processing, cross-
fade transitions overlap without fade curves, other sample rates are
resampled linearly.
"""
from __future__ import annotations

import array
import collections
import itertools
import math
import operator
import sys
import threading

try:
    import debug_tools
except Exception:  # noqa: BLE001 - optional diagnostics
    debug_tools = None

import wwise_bank

OUTPUT_RATE = 48000
OUTPUT_CHANNELS = 2
BLOCK_FRAMES = 2400                 # 50 ms per output buffer
QUEUED_BLOCKS = 50                  # 2.5 s of rendered audio the producer may
                                    # run ahead: a 117 building loop decodes a
                                    # long ambience variant (up to ~4 s) when a
                                    # random container picks it, and the queue
                                    # absorbs most of that burst; the first
                                    # pick of every layer is decoded before
                                    # playback starts (sounds_117 WARM_SECONDS)


# eTransitionMode of a random/sequence container (Wwise RSType).
TRANSITION_DISABLED = 0
TRANSITION_CROSSFADE_AMP = 1
TRANSITION_CROSSFADE_POWER = 2
TRANSITION_DELAY = 3
TRANSITION_SAMPLE_ACCURATE = 4
TRANSITION_TRIGGER_RATE = 5

_MIN_STEP = 0.01                     # s; keeps a zero-length loop from spinning


def _dbg(tag, message, **fields):
    if debug_tools is not None:
        debug_tools.log(tag, message, **fields)


class Clip:
    """Decoded media at the output rate: interleaved stereo int16."""

    def __init__(self, frames, samples):
        self.frames = frames
        self.samples = samples

    @property
    def seconds(self):
        return self.frames / OUTPUT_RATE

    @classmethod
    def silence(cls, seconds):
        frames = max(0, int(round(seconds * OUTPUT_RATE)))
        return cls(frames, array.array("h", bytes(4 * frames)))

    @classmethod
    def from_pcm(cls, samples, channels, rate):
        """Stereo, ``OUTPUT_RATE`` copy of interleaved int16 *samples*.

        Mono is duplicated, more than two channels keep the first two, and
        another rate is resampled linearly.
        """
        if channels <= 0:
            raise ValueError("no channels")
        frames = len(samples) // channels
        if channels == 1:
            left = right = samples
        else:
            left = samples[0::channels]
            right = samples[1::channels]
        if rate != OUTPUT_RATE and frames:
            left = _resample(left, rate)
            right = _resample(right, rate) if right is not left else left
        out = array.array("h", bytes(4 * len(left)))
        out[0::2] = array.array("h", left)
        out[1::2] = array.array("h", right)
        return cls(len(left), out)


def _resample(channel, rate):
    count = len(channel)
    target = max(1, int(round(count * OUTPUT_RATE / rate)))
    ratio = rate / OUTPUT_RATE
    out = array.array("h", bytes(2 * target))
    last = count - 1
    for i in range(target):
        pos = i * ratio
        j = int(pos)
        if j >= last:
            out[i] = channel[last]
            continue
        frac = pos - j
        out[i] = int(channel[j] + (channel[j + 1] - channel[j]) * frac)
    return out


PITCH_STEP_CENTS = 25            # shifted copies are cached in these steps
PITCH_MAX_SECONDS = 5.0         # longer clips play unshifted: resampling them in
                                # Python on the audio thread would stall the stream
_PITCHED = collections.OrderedDict()
_PITCHED_LIMIT = 64
_PITCHED_LOCK = threading.Lock()    # ambience and cues each have an audio thread


def pitched(clip, cents):
    """*clip* played *cents* higher (shorter) or lower, linear resampling.

    Returns *clip* itself within half a step of 0 or when it is longer than
    PITCH_MAX_SECONDS. Copies are cached per (clip, step).
    """
    step = int(round(cents / PITCH_STEP_CENTS))
    if step == 0 or clip is None or clip.seconds > PITCH_MAX_SECONDS or not clip.frames:
        return clip
    key = (id(clip), step)
    with _PITCHED_LOCK:
        found = _PITCHED.get(key)
        if found is not None and found[0] is clip:
            _PITCHED.move_to_end(key)
            return found[1]
    rate = OUTPUT_RATE * 2.0 ** (step * PITCH_STEP_CENTS / 1200.0)
    left = _resample(clip.samples[0::2], rate)
    right = _resample(clip.samples[1::2], rate)
    out = array.array("h", bytes(4 * len(left)))
    out[0::2] = left
    out[1::2] = right
    shifted = Clip(len(left), out)
    with _PITCHED_LOCK:
        _PITCHED[key] = (clip, shifted)
        while len(_PITCHED) > _PITCHED_LIMIT:
            _PITCHED.popitem(last=False)
    return shifted


class Placement:
    __slots__ = ("start", "clip", "gain")

    def __init__(self, start, clip, gain):
        self.start = start
        self.clip = clip
        self.gain = gain


# ------------------------------------------------------------- timeline
# What a ``clip_for`` answers while the media is still being decoded.
PENDING = object()
# Seconds before its start a sound is picked and its media asked for.
LOOK_AHEAD = 3.0


class _VoiceTrack:
    """One sound. What it varies is drawn when it is made; its media is asked
    for when it is first played, so a loader can see what comes first."""

    def __init__(self, voice, start, clip_for, play):
        self.voice = voice
        self.clip_for = clip_for
        self.play = play
        self.start = start + play.delay(voice)
        self.gain = 10.0 ** ((voice.volume_db + play.sum_of(voice.volume_ranges)) / 20.0)
        self.cents = voice.pitch_cents + play.sum_of(voice.pitch_ranges)
        self.loops = voice.loop
        if any(voice.loop_range):
            self.loops = max(voice.loop + play.dice.whole(*voice.loop_range), 0)
        self.count = 0
        self.asked = False
        self.length = None               # seconds, known with the media

    def opening(self, until, out):
        if self.start < until:
            out.append(self.voice)

    def _load(self, until):
        """Get the media. One that is still being decoded starts late, or
        with ``on_time`` is left out: a late step or blow is a wrong one."""
        clip = self.clip_for(self.voice)
        if clip is PENDING:
            if not self.play.on_time:
                self.start = until
                return False
            clip = None
        self.clip = pitched(clip, self.cents)
        length = self.clip.seconds if self.clip is not None else 0.0
        self.length = max(length, _MIN_STEP)
        if self.clip is None:
            self.loops = 1
        return True

    def pull(self, until, out):
        if self.length is None:
            if self.start >= until:
                if not self.asked and self.start < until + self.play.look_ahead:
                    self.asked = True
                    self.clip_for(self.voice)
                return
            if not self._load(until):
                return
        while ((self.loops == 0 or self.count < self.loops)
               and self.start + self.count * self.length < until):
            if self.clip is not None:
                out.append(Placement(self.start + self.count * self.length,
                                     self.clip, self.gain))
            self.count += 1

    def end(self):
        if self.loops == 0 or self.length is None:
            return None
        return self.start + self.loops * self.length if self.count >= self.loops else None

    def infinite(self):
        return self.loops == 0


class _LayerTrack:
    def __init__(self, children, start=0.0):
        self.children = children
        self.start = start                  # the end of a layer with nothing in it

    def opening(self, until, out):
        for child in self.children:
            child.opening(until, out)

    def pull(self, until, out):
        for child in self.children:
            child.pull(until, out)

    def end(self):
        ends = [child.end() for child in self.children]
        if any(e is None for e in ends):
            return None
        return max(ends, default=self.start)

    def infinite(self):
        return any(child.infinite() for child in self.children)


class _SequenceTrack:
    """One random/sequence container on the timeline. Which child plays next
    is the game engine's rule (sound_random.ContainerPlay)."""

    def __init__(self, sequence, start, make_track, play):
        self.sequence = sequence
        self.make_track = make_track
        self.play = play
        self.dice = play.dice
        self.trigger_minimum = play.session.numbers.trigger_minimum
        self.picks = play.session.play(sequence, play.owner)
        self.next_start = start + play.delay(sequence)
        self.current = None
        self.current_start = self.next_start
        self.earlier = []                 # still sounding while a later one plays
        self.last_end = self.next_start

    def _transition(self):
        """Seconds; the bank stores fTransitionTime and its range in ms
        (1800 grain farm hay: 10000 ms, range -3000..10000 ms)."""
        value = self.sequence.transition + self.dice.between(*self.sequence.transition_mod)
        return max(value, 0.0) / 1000.0

    def _following(self, end):
        """When the next child starts after the current one, which ends at *end*."""
        mode = self.sequence.transition_mode
        if mode == TRANSITION_TRIGGER_RATE:
            return self.current_start + max(self._transition(), self.trigger_minimum)
        if mode == TRANSITION_DELAY:
            end += self._transition()
        elif mode in (TRANSITION_CROSSFADE_AMP, TRANSITION_CROSSFADE_POWER):
            end = max(self.current_start, end - self._transition())
        return max(end, self.current_start + _MIN_STEP)

    def _begin(self, until):
        """Start the next child when its time comes before *until*."""
        if self.current is not None or self.picks.done or self.next_start >= until:
            return
        item = self.picks.next()
        if item is not None:
            self.current_start = self.next_start
            self.current = self.make_track(item, self.next_start)

    def opening(self, until, out):
        self._begin(until)
        if self.current is not None:
            self.current.opening(until, out)

    def _pull_earlier(self, until, out):
        sounding = []
        for track in self.earlier:
            track.pull(until, out)
            end = track.end()
            if end is None:
                sounding.append(track)
            else:
                self.last_end = max(self.last_end, end)
        self.earlier = sounding

    def pull(self, until, out):
        self._pull_earlier(until, out)
        while True:
            self._begin(until + self.play.look_ahead)
            if self.current is None:
                return
            self.current.pull(until, out)
            if self.current_start >= until:
                return
            end = self.current.end()
            if end is not None:
                self.last_end = max(self.last_end, end)
            elif (self.sequence.transition_mode != TRANSITION_TRIGGER_RATE
                  or self.current.infinite()):
                return
            else:
                self.earlier.append(self.current)
            if not self.picks.done:
                self.next_start = self._following(end)
            self.current = None

    def end(self):
        if self.picks.done and self.current is None and not self.earlier:
            return self.last_end
        return None

    def infinite(self):
        return (self.picks.endless
                or any(track.infinite() for track in self._sounding()))

    def _sounding(self):
        return self.earlier if self.current is None else [*self.earlier, self.current]


class _Play:
    """What one play of an event draws with: the *session* of its game
    (sound_random.Session) and the object it plays on."""

    def __init__(self, session, owner):
        self.session = session
        self.owner = owner
        self.look_ahead = LOOK_AHEAD
        self.on_time = False
        self.dice = session.dice if session is not None else None

    def sum_of(self, ranges):
        return sum(self.dice.between(low, high) for low, high in ranges)

    def delay(self, node):
        low, high = node.delay_range
        drawn = self.dice.between(low, high) if low != high else low
        return max(node.delay + drawn, 0.0)


class EventTimeline:
    """Placements of one event's playback tree, produced on demand.

    *session* is the running sound engine of the game (sound_random); a tree
    that leaves nothing to chance needs none. *owner* is the object the event
    plays on. ``begin_at`` moves a timeline that was made ahead of its start.
    """

    def __init__(self, items, clip_for, start=0.0, session=None, owner=None):
        self.clip_for = clip_for
        self.play = _Play(session, owner)
        self.offset = 0.0
        self.pulled = []                    # made ahead, not handed out yet
        self.tracks = [self._track(node, start + delay) for delay, node in items]

    def _track(self, node, start):
        if isinstance(node, wwise_bank.Voice):
            return _VoiceTrack(node, start, self.clip_for, self.play)
        if isinstance(node, wwise_bank.Sequence):
            return _SequenceTrack(node, start, self._track, self.play)
        if isinstance(node, wwise_bank.Chance):
            if not self.play.dice.happens(node.probability):
                return _LayerTrack([], start)
        elif isinstance(node, wwise_bank.Late):
            start += self.play.dice.whole(node.low, node.high) / 1000.0
        elif isinstance(node, wwise_bank.Layer):
            start += self.play.delay(node)
        return _LayerTrack([self._track(child, start) for child in node], start)

    def on_time(self):
        """Leave out what cannot start on time (sounds of a picture)."""
        self.play.on_time = True
        return self

    def begin_at(self, start):
        """Play from *start* what was made to play from 0."""
        self.offset = start
        return self

    def opening(self, seconds):
        """The voices that start in the first *seconds*, as far as they are
        known before their media are. They are really picked: ``pull`` hands
        out the same ones."""
        voices = []
        for track in self.tracks:
            track.opening(seconds, voices)
        return voices

    def _pull(self, until):
        out = []
        for track in self.tracks:
            track.pull(until, out)
        return out

    def make_ahead(self, seconds):
        """Do the first *seconds* now (decodes their media); ``pull`` hands
        them out later."""
        self.play.look_ahead = 0.0
        self.pulled += self._pull(seconds)
        self.play.look_ahead = LOOK_AHEAD

    def pull(self, until):
        out = [p for p in self.pulled if p.start < until - self.offset]
        self.pulled = [p for p in self.pulled if p.start >= until - self.offset]
        out += self._pull(until - self.offset)
        if self.offset:
            out = [Placement(p.start + self.offset, p.clip, p.gain) for p in out]
        out.sort(key=lambda p: p.start)
        return out

    def end(self):
        """Seconds when the last placement ends, once every track knows it;
        None while that is not known yet or a track runs forever."""
        ends = []
        for track in self.tracks:
            if track.infinite():
                return None
            end = track.end()
            if end is None:
                return None
            ends.append(end)
        return max(ends, default=0.0) + self.offset


# ---------------------------------------------------------------- mixer
LIVE_LIMIT = 24     # cue-started events at once; anno-editor VOICES (117's busiest
                    # sequence starts 6 together, a looped clip holds its slot)


class _Live:
    """An event started while the mixer runs (a sequence sound clip)."""

    __slots__ = ("key", "make", "repeat", "timeline")

    def __init__(self, key, make, repeat, timeline):
        self.key = key
        self.make = make
        self.repeat = repeat
        self.timeline = timeline


class Mixer:
    """Sum timeline placements into stereo int16 blocks.

    *timelines* play from the start. ``start_live`` adds an event from any
    thread at a time on the mixer's own clock (``seconds``: where the next
    block begins), or with that block. ``stop_live`` drops such events and
    cuts what they were playing.
    """

    def __init__(self, timelines, volume=1.0):
        self.timelines = list(timelines)
        self.volume = volume
        self.frame = 0
        self.active = []                    # [start_frame, placement, owner key]
        self.live = []
        self._requests = []
        self._requests_lock = threading.Lock()

    @property
    def seconds(self):
        """Where the next block begins on the mixer's clock."""
        return self.frame / OUTPUT_RATE

    def start_live(self, key, make, repeat=False, at=None):
        """Start ``make(start_seconds)`` (an EventTimeline) in the next block:
        at mixer time *at*, else at its beginning; with *repeat* it starts
        again each time it ends."""
        with self._requests_lock:
            self._requests.append(("start", key, make, repeat, at))

    def stop_live(self, keys=None):
        """Stop the live events with these keys (all of them when None)."""
        with self._requests_lock:
            self._requests.append(("stop", None if keys is None else set(keys),
                                   None, False, None))

    def live_keys(self):
        return [live.key for live in self.live]

    def _apply_requests(self, now):
        with self._requests_lock:
            requests, self._requests = self._requests, []
        for action, key, make, repeat, at in requests:
            if action == "stop":
                self.live = [live for live in self.live if key is not None and live.key not in key]
                kept = {live.key for live in self.live}
                self.active = [entry for entry in self.active
                               if entry[2] is None or entry[2] in kept]
                continue
            if len(self.live) >= LIVE_LIMIT:
                dropped = next((live for live in self.live if not live.repeat), self.live[0])
                self.live.remove(dropped)
            self.live.append(_Live(key, make, repeat, make(now if at is None else max(at, now))))

    def _pull_live(self, until):
        placements = []
        kept = []
        for live in self.live:
            for placement in live.timeline.pull(until):
                placements.append((placement, live.key))
            end = live.timeline.end()
            if end is not None and end < until:
                if not live.repeat:
                    continue
                live.timeline = live.make(max(end, until - BLOCK_FRAMES / OUTPUT_RATE))
            kept.append(live)
        self.live = kept
        return placements

    def render(self, frames):
        start = self.frame
        stop = start + frames
        until = stop / OUTPUT_RATE
        self._apply_requests(start / OUTPUT_RATE)
        for timeline in self.timelines:
            for placement in timeline.pull(until):
                self.active.append((int(round(placement.start * OUTPUT_RATE)), placement, None))
        for placement, key in self._pull_live(until):
            self.active.append((int(round(placement.start * OUTPUT_RATE)), placement, key))
        mix = [0.0] * (frames * 2)
        mixed = False
        keep = []
        volume = self.volume
        for begin, placement, owner in self.active:
            clip = placement.clip
            finish = begin + clip.frames
            if finish <= start:
                continue
            if finish > stop:
                keep.append((begin, placement, owner))
            lo = max(begin, start)
            hi = min(finish, stop)
            if hi <= lo:
                continue
            gain = placement.gain * volume
            src = clip.samples[(lo - begin) * 2:(hi - begin) * 2]
            offset = (lo - start) * 2
            # map() runs these per-sample steps in C: a Python loop here cost
            # the viewer's UI thread its GIL time (the mixer runs every 50 ms).
            mix[offset:offset + len(src)] = map(
                operator.add, mix[offset:offset + len(src)],
                map(operator.mul, src, itertools.repeat(gain)))
            mixed = True
        self.active = keep
        self.frame = stop
        if not mixed:
            return array.array("h", bytes(4 * frames))
        return array.array("h", map(int, map(min, itertools.repeat(32767.0),
                                             map(max, itertools.repeat(-32768.0), mix))))


# --------------------------------------------------------------- output
class OutputUnavailable(Exception):
    """No audio output on this platform or device."""


class WinmmOutput:
    """Streams int16 stereo blocks to the default device with winmm waveOut."""

    WHDR_DONE = 0x00000001
    TIME_SAMPLES = 0x0002

    def __init__(self):
        if not sys.platform.startswith("win"):
            raise OutputUnavailable("sound output needs Windows (winmm waveOut)")
        import ctypes
        from ctypes import wintypes
        self.ctypes = ctypes
        self.winmm = ctypes.WinDLL("winmm")

        class WAVEFORMATEX(ctypes.Structure):
            _fields_ = [("wFormatTag", wintypes.WORD), ("nChannels", wintypes.WORD),
                        ("nSamplesPerSec", wintypes.DWORD),
                        ("nAvgBytesPerSec", wintypes.DWORD),
                        ("nBlockAlign", wintypes.WORD), ("wBitsPerSample", wintypes.WORD),
                        ("cbSize", wintypes.WORD)]

        class WAVEHDR(ctypes.Structure):
            pass

        WAVEHDR._fields_ = [("lpData", ctypes.c_void_p), ("dwBufferLength", wintypes.DWORD),
                            ("dwBytesRecorded", wintypes.DWORD),
                            ("dwUser", ctypes.c_size_t), ("dwFlags", wintypes.DWORD),
                            ("dwLoops", wintypes.DWORD),
                            ("lpNext", ctypes.POINTER(WAVEHDR)),
                            ("reserved", ctypes.c_size_t)]
        self.WAVEHDR = WAVEHDR
        fmt = WAVEFORMATEX(1, OUTPUT_CHANNELS, OUTPUT_RATE,
                           OUTPUT_RATE * OUTPUT_CHANNELS * 2, OUTPUT_CHANNELS * 2, 16, 0)
        self.handle = ctypes.c_void_p()
        result = self.winmm.waveOutOpen(ctypes.byref(self.handle), 0xFFFFFFFF,
                                        ctypes.byref(fmt), None, None, 0)
        if result != 0:
            raise OutputUnavailable(f"waveOutOpen failed with MMRESULT {result}")
        self.headers = []
        self.buffers = []
        self.written = 0                # frames since the device last started

        class MMTIME(ctypes.Structure):
            _fields_ = [("wType", wintypes.UINT), ("sample", wintypes.DWORD),
                        ("pad", wintypes.DWORD)]
        self.MMTIME = MMTIME

    def queued_seconds(self):
        """Seconds of written audio the device has not played yet."""
        ctypes = self.ctypes
        now = self.MMTIME(self.TIME_SAMPLES, 0, 0)
        result = self.winmm.waveOutGetPosition(self.handle, ctypes.byref(now),
                                               ctypes.sizeof(now))
        if result != 0 or now.wType != self.TIME_SAMPLES:   # to whole blocks only
            waiting = sum(1 for header in self.headers if not header.dwFlags & self.WHDR_DONE)
            return waiting * BLOCK_FRAMES / OUTPUT_RATE
        return max(self.written - now.sample, 0) / OUTPUT_RATE

    def flush(self):
        """Throw away what is written and not played yet."""
        self.winmm.waveOutReset(self.handle)
        self.written = 0

    def _header_size(self):
        return self.ctypes.sizeof(self.WAVEHDR)

    def free_slots(self):
        """Indices of headers the device finished with (or never used)."""
        free = []
        for index, header in enumerate(self.headers):
            if header.dwFlags & self.WHDR_DONE:
                free.append(index)
        return free

    def write(self, block, slot=None):
        ctypes = self.ctypes
        data = block.tobytes()
        buffer = ctypes.create_string_buffer(data, len(data))
        if slot is None:
            header = self.WAVEHDR()
            self.headers.append(header)
            self.buffers.append(buffer)
        else:
            header = self.headers[slot]
            self.winmm.waveOutUnprepareHeader(self.handle, ctypes.byref(header),
                                              self._header_size())
            self.buffers[slot] = buffer
        header.lpData = ctypes.cast(buffer, ctypes.c_void_p)
        header.dwBufferLength = len(data)
        header.dwFlags = 0
        self.winmm.waveOutPrepareHeader(self.handle, ctypes.byref(header), self._header_size())
        self.winmm.waveOutWrite(self.handle, ctypes.byref(header), self._header_size())
        self.written += len(block) // OUTPUT_CHANNELS

    def pause(self):
        self.winmm.waveOutPause(self.handle)

    def resume(self):
        self.winmm.waveOutRestart(self.handle)

    def close(self):
        ctypes = self.ctypes
        self.winmm.waveOutReset(self.handle)
        for header in self.headers:
            self.winmm.waveOutUnprepareHeader(self.handle, ctypes.byref(header),
                                              self._header_size())
        self.winmm.waveOutClose(self.handle)
        self.headers, self.buffers = [], []


class StreamPlayer:
    """One background thread feeding a Mixer to an output device.

    ``set_running`` follows the viewer's Play state, ``set_volume`` its
    volume control; ``close`` stops the thread and releases the device.
    *cues* (sequence_sounds.CuePlayer) keeps the stream in step with the
    picture: it fills every block and has the queue thrown away when the
    picture jumped.
    """

    def __init__(self, mixer, output_factory=WinmmOutput, label="", cues=None):
        self.mixer = mixer
        self.cues = cues
        self.label = label
        self._output_factory = output_factory
        self._running = threading.Event()
        self._stop = threading.Event()
        self._lock = threading.Lock()
        self.error = ""
        self.blocks_written = 0
        self._thread = threading.Thread(target=self._run, name="viewer-sound", daemon=True)
        self._thread.start()

    def set_running(self, running):
        if running:
            self._running.set()
        else:
            self._running.clear()

    def set_volume(self, volume):
        with self._lock:
            self.mixer.volume = max(0.0, min(float(volume), 100.0))

    def close(self):
        self._stop.set()
        self._running.set()
        self._thread.join(timeout=2.0)

    def _run(self):
        try:
            output = self._output_factory()
        except Exception as exc:  # noqa: BLE001 - shown in the viewer, logged
            self.error = f"{type(exc).__name__}: {exc}"
            _dbg("sound", "audio output unavailable", label=self.label, error=self.error)
            return
        paused = False
        try:
            while not self._stop.is_set():
                if not self._running.is_set():
                    if not paused:
                        output.pause()
                        paused = True
                    self._running.wait(0.2)
                    continue
                if self.cues is not None and not self.cues.fits(output.queued_seconds()):
                    output.flush()
                    self.cues.restart(0.0)
                if paused:
                    output.resume()
                    paused = False
                if len(output.headers) < QUEUED_BLOCKS:
                    slot = None
                else:
                    free = output.free_slots()
                    if not free:
                        self._stop.wait(0.01)
                        continue
                    slot = free[0]
                if self.cues is not None:
                    self.cues.place(output.queued_seconds(), BLOCK_FRAMES / OUTPUT_RATE)
                with self._lock:
                    block = self.mixer.render(BLOCK_FRAMES)
                output.write(block, slot)
                self.blocks_written += 1
        except Exception as exc:  # noqa: BLE001 - keep the viewer alive, log the cause
            self.error = f"{type(exc).__name__}: {exc}"
            if debug_tools is not None:
                debug_tools.exception("sound", (type(exc), exc, exc.__traceback__),
                                      label=self.label, stage="stream")
        finally:
            output.close()
            _dbg("sound", "audio stream closed", label=self.label,
                 blocks=self.blocks_written, seconds=round(
                     self.blocks_written * BLOCK_FRAMES / OUTPUT_RATE, 2))


def peak_and_rms(block):
    """(peak, rms) of an int16 block, for logs and tests."""
    if not block:
        return 0, 0.0
    peak = max(abs(v) for v in block)
    return peak, math.sqrt(sum(v * v for v in block) / len(block))
