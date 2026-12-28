"""Game-neutral parts of the object sound libraries (sounds_1800, sounds_117).

Codebook extraction and its disk cache, ``.wem`` decoding into mixer clips,
and the result a viewer's sound loader hands back (SoundSet). What a game's
assets and banks mean stays in its own module.
"""
from __future__ import annotations

import collections
import concurrent.futures
import hashlib
import os
import threading
import time
from dataclasses import dataclass, field

try:
    import debug_tools
except Exception:  # noqa: BLE001 - optional diagnostics
    debug_tools = None

import sound_decode_worker
import sound_output
import wwise_bank
import wwise_vorbis

CLIP_CACHE_LIMIT = 48
DECODE_ERRORS = (wwise_vorbis.VorbisError, wwise_vorbis.EndOfPacket, OSError)


def dbg(tag, message, **fields):
    if debug_tools is not None:
        debug_tools.log(tag, message, **fields)


class SoundUnavailable(Exception):
    """The sound chain stops somewhere; the message says where."""


def entry_key(entries, path):
    """A stable identity for one archive entry, for on-disk cache keys.

    *entries* maps archive paths to ``(archive, entry)``. Raises
    SoundUnavailable when the install lacks the file, so a caller cannot
    cache an index built from nothing.
    """
    pair = entries.get(path.lower())
    if not pair:
        raise SoundUnavailable(f"{path} is not in the archives")
    archive, entry = pair
    return (f"{archive}:{getattr(entry, 'raw_size', 0)}:"
            f"{getattr(entry, 'mtime', 0)}")


# ------------------------------------------------------------- disk cache
def cache_file(cache_dir, prefix, key, suffix):
    if not cache_dir:
        return ""
    digest = hashlib.sha1(key.encode("utf-8", "replace")).hexdigest()
    return os.path.join(cache_dir, f"{prefix}-{digest}{suffix}")


def write_atomic(path, payload):
    temp = f"{path}.{os.getpid()}.{threading.get_ident()}.tmp"
    try:
        with open(temp, "wb") as fh:
            fh.write(payload)
        os.replace(temp, path)
    except OSError as exc:
        dbg("sound", "cache write failed", path=path, error=str(exc))
        try:
            os.remove(temp)
        except OSError:
            pass


def pack_blobs(blobs):
    offsets, body = [], bytearray()
    for blob in blobs:
        offsets.append(len(body))
        body += blob
    offsets.append(len(body))
    table = len(body)
    return bytes(body) + b"".join(o.to_bytes(4, "little") for o in offsets) \
        + table.to_bytes(4, "little")


def unpack_blobs(data):
    """Inverse of pack_blobs (the packed-codebook file layout: offset table last)."""
    if len(data) < 8:
        raise ValueError("codebook cache too short")
    table = int.from_bytes(data[-4:], "little")
    count = (len(data) - 4 - table) // 4
    offsets = [int.from_bytes(data[table + 4 * i:table + 4 * i + 4], "little")
               for i in range(count)]
    if count < 2 or offsets[-1] != table:
        raise ValueError("codebook cache offset table is inconsistent")
    return [data[a:b] for a, b in zip(offsets, offsets[1:])]


def load_codebooks(exe, cache_dir, label):
    """The Wwise Vorbis codebooks the game executable *exe* carries.

    Both games keep the 598 packed books as a pointer table in their
    executable (Anno1800.exe file offset 0x5E600F0, Anno117.exe 0x6BADE70);
    the blobs are cached in *cache_dir* under *label*.
    """
    try:
        info = os.stat(exe)
    except OSError as exc:
        raise SoundUnavailable(f"Wwise Vorbis codebooks are read from {exe}: {exc}") from exc
    key = f"{os.path.normcase(exe)}|{info.st_size}|{info.st_mtime_ns}"
    path = cache_file(cache_dir, f"wwise-codebooks-{label}", key, ".bin")
    blobs = None
    if path and os.path.isfile(path):
        try:
            with open(path, "rb") as fh:
                blobs = unpack_blobs(fh.read())
        except (OSError, ValueError) as exc:
            dbg("sound", "codebook cache rejected", path=path, error=str(exc))
    if blobs is None:
        started = time.perf_counter()
        with open(exe, "rb") as fh:
            image = fh.read()
        table, blobs = wwise_vorbis.find_codebook_table(image)
        if blobs is None:
            raise SoundUnavailable(f"no Wwise codebook table found in {exe}")
        dbg("sound", "codebooks read from executable", exe=exe, table_offset=hex(table),
            books=len(blobs), ms=round((time.perf_counter() - started) * 1000))
        if path:
            write_atomic(path, pack_blobs(blobs))
    return wwise_vorbis.CodebookLibrary(blobs)


# ------------------------------------------------------------------ clips
class ClipCache:
    """Decoded clips by key, least recently used dropped first."""

    def __init__(self, codebooks, limit=CLIP_CACHE_LIMIT):
        self.codebooks = codebooks           # callable: the CodebookLibrary
        self.limit = limit
        self._clips = collections.OrderedDict()
        self._lock = threading.Lock()

    def clip(self, key, data, where):
        with self._lock:
            clip = self._clips.get(key)
            if clip is not None:
                self._clips.move_to_end(key)
                return clip
        started = time.perf_counter()
        info = wwise_vorbis.parse_wem_header(data)
        # Only Vorbis needs the codebooks (and so the game executable).
        library = self.codebooks() if info.fmt_tag == wwise_vorbis.FORMAT_VORBIS else None
        # A child process decodes: pure-Python Vorbis would hold the GIL and
        # stall the viewer's frames (sound_decode_worker).
        frames, samples = sound_decode_worker.POOL.decode(data, library)
        clip = sound_output.Clip(frames, samples)
        dbg("sound", "media decoded", source=where, codec=info.codec, channels=info.channels,
            rate=info.sample_rate, seconds=round(clip.seconds, 3),
            ms=round((time.perf_counter() - started) * 1000))
        with self._lock:
            self._clips[key] = clip
            while len(self._clips) > self.limit:
                self._clips.popitem(last=False)
        return clip


# Lazy decoding: the audio thread must not wait seconds for a media (every
# other sound would stop with it), so for a voice that is not decoded yet it
# gets sound_output.PENDING while a worker decodes it; ``warm`` waits instead.
_WAIT = threading.local()
DECODE_POOL = concurrent.futures.ThreadPoolExecutor(
    max_workers=sound_decode_worker.WORKERS, thread_name_prefix="sound-decode")
# What plays next must not queue behind what is only fetched ahead.
URGENT_POOL = concurrent.futures.ThreadPoolExecutor(
    max_workers=sound_decode_worker.WORKERS, thread_name_prefix="sound-urgent")


def waits_for_decode():
    """True on a thread that should decode a missing clip before going on."""
    return getattr(_WAIT, "on", False)


def voices(items):
    """Every Voice an event_playback tree can reach."""
    return (node for node in wwise_bank.nodes(items) if isinstance(node, wwise_bank.Voice))


# ---------------------------------------------------------- what plays
@dataclass
class PreparedEvent:
    """An Audio asset resolved to its playback tree.

    *clips* holds the decoded media by sound id for events decoded up front
    (1800); *clip_for* decodes a voice on first use for events whose media
    would cost more to decode than a playthrough reaches (117 building loops).
    """
    guid: int
    name: str
    event: int
    looping: bool                    # the asset's IsLooping
    items: list
    clips: dict                      # sound id -> Clip (up-front decoding)
    clip_for: object = None          # callable: Voice -> Clip or None (lazy)
    session: object = None           # the game's sound engine (sound_random)

    def __post_init__(self):
        self._lock = threading.Lock()
        self._ready = {}             # owner -> the next play, already picked
        # Only a container that remembers per object cares which one plays.
        self._personal = any(isinstance(node, wwise_bank.Sequence) and not node.is_global
                             for node in wwise_bank.nodes(self.items))

    def player(self, owner):
        """The object whose memory a play on *owner* uses; None: any."""
        return owner if self._personal else None

    def pick(self, owner=None):
        """A new play, from 0; ``keep`` holds it for later."""
        clips, clip_for = self.clips, self.clip_for
        if clip_for is None:
            clip_for = lambda voice: clips.get(voice.sound_id)  # noqa: E731 - tiny callback
        return sound_output.EventTimeline(self.items, clip_for, session=self.session,
                                          owner=self.player(owner))

    def timeline(self, start, owner=None):
        """A play of the event from *start* on the object *owner*: the one
        that was picked ahead when there is one."""
        with self._lock:
            made = self._ready.pop(self.player(owner), None)
        return (self.pick(owner) if made is None else made).begin_at(start)

    def replay(self, start, owner=None, seconds=0.05):
        """``timeline`` for a sound that goes with the picture and will come
        again: the play after it is picked now, so its media can be decoded
        in time."""
        made = self.timeline(start, owner).on_time()
        if self.clip_for is not None and not self.is_ready(owner):
            made.opening(seconds)               # picks before the next one does
            following = self.pick(owner)
            for voice in following.opening(seconds):
                URGENT_POOL.submit(_decode_now, self, voice)
            self.keep(following, owner)
        return made

    def is_ready(self, owner=None):
        with self._lock:
            return self.player(owner) in self._ready

    def keep(self, made, owner=None):
        """Make *made* the next play on *owner*."""
        with self._lock:
            self._ready.setdefault(self.player(owner), made)

    def warm(self, seconds=0.05, owner=None):
        """Decode the voices the event starts with, in this (loader) thread."""
        warm_events([(self, owner)], seconds)


@dataclass
class SoundSet:
    """What a viewer's sound loader returns.

    *ambient* timelines play from the start (1800 ActiveSounds); *cues*
    (sequence_sounds.Cue) start *events* entries by GUID as the playhead
    crosses them. *rows* name what was found, *notes* what was not, and
    *gain_db* is the listening gain the game's loader suggests for its
    levels (sounds_1800 / sounds_117 SUGGESTED_GAIN_DB). *extras* are the
    object's sounds for game events that show no sequence (built, on fire):
    ``(label, callable returning PreparedEvents)``, played on request.
    """
    ambient: list = field(default_factory=list)
    cues: list = field(default_factory=list)
    events: dict = field(default_factory=dict)
    rows: list = field(default_factory=list)
    notes: list = field(default_factory=list)
    gain_db: float = 0.0
    extras: list = field(default_factory=list)

    def is_empty(self):
        return not self.ambient and not any(cue.guid in self.events for cue in self.cues)

    def loops(self, cue):
        event = self.events.get(cue.guid)
        return cue.looped or bool(event and event.looping)


def lazy_clips(decode_clip, name, notes):
    """A ``PreparedEvent.clip_for`` that decodes each voice on first use.

    *decode_clip(voice)* returns its Clip; a media that fails stays silent
    and is reported in *notes*.
    """
    clips = {}
    pending = set()
    lock = threading.Lock()

    def decode(voice):
        try:
            clip = decode_clip(voice)
        except (SoundUnavailable, *DECODE_ERRORS) as exc:
            notes.append(f"{name}: sound {voice.sound_id}: {exc}")
            clip = None
        with lock:
            clips[voice.sound_id] = clip
            pending.discard(voice.sound_id)
        return clip

    def clip_for(voice):
        with lock:
            if voice.sound_id in clips:
                return clips[voice.sound_id]
            if not waits_for_decode():
                if voice.sound_id not in pending:
                    pending.add(voice.sound_id)
                    URGENT_POOL.submit(decode, voice)
                return sound_output.PENDING
        return decode(voice)

    return clip_for


_PREFETCHES = []          # what is decoded ahead, dropped when other sounds are wanted


def _decode_now(event, voice):
    _WAIT.on = True
    try:
        event.clip_for(voice)
    finally:
        _WAIT.on = False


def warm_events(plays, seconds):
    """Pick the next play of each ``(event, owner)`` and decode what it starts
    with, side by side: the player can begin as soon as this returns. Sounds
    still being fetched ahead for an earlier choice give way."""
    while _PREFETCHES:
        _PREFETCHES.pop().cancel()
    wanted = {(id(event), event.player(owner)): (event, owner) for event, owner in plays}
    picked = [(event, owner, event.pick(owner)) for event, owner in wanted.values()
              if event.clip_for is not None and not event.is_ready(owner)]
    opening = [(event, voice) for event, _owner, made in picked
               for voice in made.opening(seconds)]
    list(DECODE_POOL.map(lambda pair: _decode_now(*pair), opening))
    _WAIT.on = True
    try:
        for event, owner, made in picked:    # what follows a clip shorter than *seconds*
            made.make_ahead(seconds)
            event.keep(made, owner)
    finally:
        _WAIT.on = False


def prefetch(events):
    """Decode the rest of what *events* can reach in the background, so a
    later pick finds its media ready."""
    for event in events:
        for voice in {voice.sound_id: voice for voice in voices(event.items)}.values():
            _PREFETCHES.append(DECODE_POOL.submit(_decode_now, event, voice))


def browser_cache_dir():
    """The asset browser's cache folder, or "" to run without a disk cache."""
    try:
        import anno_asset_browser
        return anno_asset_browser._cache_folder()
    except Exception as exc:  # noqa: BLE001 - run without a disk cache
        dbg("sound", "no cache folder for sounds", error=str(exc))
        return ""
