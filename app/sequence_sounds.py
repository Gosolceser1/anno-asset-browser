"""Sounds a CFG's sequences start, and when (both games).

A SEQUENCE's ``TrackElement`` of ``Type`` 3 starts the ``Audio`` asset
``GUID`` at ``StartTime`` (anno-editor ``formats/src/model.rs``
``Play::Sound``; 1800 ships 5,342 such elements in 510 CFGs, 117 2,977 in
338, docs/shared/engine/game-data-scan.md). ``Looped`` (or the asset's own ``IsLooping``)
keeps the sound running until the sequence stops; otherwise it plays once
each time the playhead passes its start (anno-editor ``src/model/sound.rs``
``sounds_between`` / ``looped_before``).

The clock is the viewer's playback clock, the one particle clips use
(``particle_playback.effect_time``): seconds since play started, wrapped at
the sequence length when the sequence loops.
"""
from __future__ import annotations

import functools
import math
import time
from dataclasses import dataclass, replace

import cfg_text
import cfg_twins
import sequence_models
from feedback_timeline import loop_clock


@dataclass(frozen=True)
class Cue:
    """One sound element of the sequence a CFG plays."""
    index: int
    cfg: str
    guid: int
    start: float              # seconds on the sequence clock
    looped: bool              # the element's Looped flag
    length: float             # the sequence's length (its last element's end)
    sequence_looped: bool
    speed: float = 1.0        # the sequence's Speed: its clock's rate
    end: float | None = None  # when a looping sound stops; None: with playback
    lead: float = 0.0         # the part before it is played once, not repeated
    night: object = None      # night_people.Night of the person who makes it

    def clock(self, seconds):
        """Sequence-clock seconds *seconds* of playback after play started.

        The sequence runs at its own Speed, as its animation does
        (anno-editor playback.rs: time += dt * speed); comparing start
        times with playback seconds put every sound of a Speed 0.3 sequence
        (117 units) 3.3x early against the animation.
        """
        return seconds * (self.speed if self.speed > 0.0 else 1.0)

    def sequence_time(self, seconds):
        """Where the sequence clock is *seconds* after play started."""
        seconds = self.clock(seconds)
        if self.length <= 0.0:
            return seconds
        if self.sequence_looped:
            return loop_clock(seconds, self.length, self.lead)
        return min(seconds, self.length)


def playing_sequences(cfg_texts, picked_sequence=None):
    """``[(cfg, sequence)]`` for each CFG of a package that plays one.

    The first CFG is the top one: it plays the picked sequence or its
    default (cfg_text.playing_sequence). The others follow it like their
    particle effects do (particle_playback.effect_sequence): the top's
    sequence id when they have it, else their own default.
    """
    import particle_playback
    found = []
    state_id = None
    for position, (cfg, text) in enumerate(cfg_texts):
        text = cfg_text.normalize_cfg(text or "")
        if position == 0:
            sequence = cfg_text.playing_sequence(text, picked_sequence)
            state_id = sequence_models.package_state(text, picked_sequence)
        else:
            sequence = particle_playback.effect_sequence(text, state_id)
        if sequence is not None:
            found.append((cfg, sequence))
    return found


def package_cues(cfg_texts, picked_sequence=None, actors=()):
    """The Cues of a package: the object's own CFGs play their sequence, its
    feedback *actors* (actor_sounds.package_actors) their .fc steps."""
    import actor_sounds
    acted = {actor[0] for actor in actors}
    cues = sequence_cues([entry for position, entry in enumerate(cfg_texts)
                          if position == 0 or entry[0] not in acted], picked_sequence)
    return cues + actor_sounds.actor_cues(actors, dict(cfg_texts), len(cues))


def sequence_cues(cfg_texts, picked_sequence=None):
    """Every sound element the playing sequences hold, as Cues."""
    cues = []
    for cfg, sequence in playing_sequences(cfg_texts, picked_sequence):
        for sound in sequence.get("sounds", ()):
            cues.append(Cue(index=len(cues), cfg=cfg, guid=sound["guid"],
                            start=sound["start"], looped=sound["looped"],
                            length=sequence.get("length", 0.0),
                            sequence_looped=bool(sequence.get("looped", True)),
                            speed=float(sequence.get("speed") or 1.0)))
    return cues


def start_cues(cfg, text, picked_sequence, guids, first=0):
    """Cues for sounds that start with the sequence *cfg* shows and play once
    per pass of it (a destroyed ship's wreck sounds); numbered from *first*."""
    sequence = cfg_text.playing_sequence(cfg_text.normalize_cfg(text or ""), picked_sequence) or {}
    return [Cue(index=first + number, cfg=cfg, guid=guid, start=0.0, looped=False,
                length=sequence.get("length", 0.0),
                sequence_looped=bool(sequence.get("looped", True)),
                speed=float(sequence.get("speed") or 1.0))
            for number, guid in enumerate(guids)]


class CueSchedule:
    """Which cues start and stop in a stretch of playback, and exactly when.

    *loops(cue)* says whether a cue's sound runs until playback stops (its
    Looped flag or its asset's IsLooping); a looping cue starts once and
    keeps running, up to its ``end`` when it has one.
    """

    def __init__(self, cues, loops):
        self.cues = list(cues)
        self.loops = loops
        self.running = set()

    def restart(self, seconds):
        """The looping cues already sounding when playback starts at *seconds*."""
        self.running.clear()
        started = []
        for cue in self.cues:
            if not self.loops(cue):
                continue
            at = cue.sequence_time(seconds)
            if (cue.start < cue.clock(seconds) if cue.end is None
                    else cue.start < at < cue.end):
                self.running.add(cue.index)
                started.append(cue)
        return started

    def between(self, begin, end):
        """``[(seconds, cue, starts)]`` in [begin, end), in playing order."""
        marks = []
        for cue in self.cues:
            marks += [(at, 1, cue) for at in _crossings(cue, cue.start, begin, end)]
            if cue.end is not None and self.loops(cue):
                marks += [(at, 0, cue) for at in _crossings(cue, cue.end, begin, end)]
        found = []
        for at, starts, cue in sorted(marks, key=lambda mark: mark[:2]):
            if self.loops(cue):
                if bool(starts) == (cue.index in self.running):
                    continue
                (self.running.add if starts else self.running.discard)(cue.index)
            found.append((at, cue, bool(starts)))
        return found


def _crossings(cue, mark, begin, end):
    """Playback seconds in [begin, end) at which *cue*'s sequence clock
    reaches *mark*: once per pass of a looped sequence, else once."""
    speed = cue.speed if cue.speed > 0.0 else 1.0
    first, last = begin * speed, end * speed
    if cue.length <= 0.0 or not cue.sequence_looped:
        return [mark / speed] if first <= mark < last else []
    if mark < cue.lead:
        return [mark / speed] if first <= mark < last else []
    found = []
    period = cue.length - cue.lead
    turn = max(math.floor((first - mark) / period), 0)
    while mark + turn * period < last:
        if mark + turn * period >= first:
            found.append((mark + turn * period) / speed)
        turn += 1
    return found


class PlaybackClock:
    """The viewer's playback seconds, readable from the audio thread.

    The viewer shows ``(perf_counter() - origin) * speed`` (its
    ``playback_clock``); the UI thread publishes that pair, the audio thread
    works out which moment is on screen when a queued sample is heard.
    """

    def __init__(self, now=time.perf_counter):
        self._now = now
        self._state = (now(), 1.0)
        self.gone = frozenset()     # the Nights of the people who are at home

    def publish(self, origin, speed, gone=frozenset()):
        self._state = (float(origin), float(speed))
        self.gone = gone

    def seconds(self, ahead=0.0):
        """``(playback seconds *ahead* wall seconds from now, speed)``."""
        origin, speed = self._state
        return max(self._now() + ahead - origin, 0.0) * speed, speed


class CuePlayer:
    """Puts a SoundSet's sequence cues on a mixer in step with the picture.

    The audio device plays from a queue of rendered blocks, so a sound mixed
    now is heard when the queue has run down. Starting cues as the picture
    reached them made every blow up to a whole queue (2.5 s) late. The audio
    thread instead asks, before each block, which stretch of the animation
    will be on screen while that block is heard (``place``), and starts the
    cues of that stretch at their own sample. When the picture has jumped
    (scrub, speed change, a stall) or people went home or came out, what is
    queued no longer fits: ``fits`` says so and the queue is rendered again
    from ``restart``.
    """

    # A queue this far from the picture is thrown away; smaller differences
    # are taken up block by block. Viewer choice: sound up to about this far
    # off is still perceived as simultaneous.
    TOLERANCE_SECONDS = 0.06

    def __init__(self, mixer, sound_set, clock):
        self.mixer = mixer
        self.events = sound_set.events
        self.clock = clock
        self.schedule = CueSchedule(sound_set.cues, sound_set.loops)
        self._next = None                 # playback seconds the queue reaches
        self._speed = 1.0
        self._gone = frozenset()          # who is silent in what is queued

    def fits(self, queued):
        """True while the *queued* seconds of audio match the picture."""
        heard, speed = self.clock.seconds(queued)
        return (self._next is not None and speed == self._speed
                and self.clock.gone == self._gone
                and abs(heard - self._next) <= self.TOLERANCE_SECONDS * speed)

    def restart(self, queued):
        """Begin again at what is on screen once *queued* seconds are played."""
        self._next, self._speed = self.clock.seconds(queued)
        self._gone = self.clock.gone
        self.mixer.stop_live()
        for cue in self.schedule.restart(self._next):
            self._start(cue, self.mixer.seconds)

    def place(self, queued, block_seconds):
        """Request the cues heard during the next block, each at its time."""
        begin = self._next
        end = max(self.clock.seconds(queued + block_seconds)[0], begin)
        self._next = end
        for at, cue, starts in self.schedule.between(begin, end):
            if starts:
                self._start(cue, self.mixer.seconds
                            + (at - begin) / (end - begin) * block_seconds)
            else:
                self.mixer.stop_live({cue.index})

    def _start(self, cue, at):
        if cue.night in self._gone:
            return
        event = self.events.get(cue.guid)      # missing: the SoundSet noted why
        if event is not None:
            self.mixer.start_live(cue.index, functools.partial(event.replay, owner=cue.cfg),
                                  repeat=self.schedule.loops(cue), at=at)


def _model_parts(model):
    """The package's moving parts that name their CFG: skinned ones and
    feedback actors without a skeleton (carts, boats)."""
    return [*(getattr(model, "skin_parts", None) or ()),
            *(getattr(model, "rigid_actors", None) or ())]


def _add_cfg(found, browser, cfg, acted=False):
    """Put *cfg* into *found* unless it or its copy (cfg_twins) is there: each
    file sounds only once. An *acted* one belongs to a feedback actor, which
    plays its own steps and is looked up by this very name: it always stays."""
    game = getattr(getattr(browser, "app", None), "game", "")
    found.setdefault((acted, cfg if acted else cfg_twins.source_name(cfg, game)), cfg)


def package_cfgs(browser, viewer, path):
    """The CFG files whose sounds belong to the previewed package, top first.

    The previewed CFG comes first, then the CFGs of the package's own parts
    (a warehouse's crane, a building's animated door); a path that is not a
    CFG (an .rdm previewed on its own) contributes nothing.
    """
    candidates = [(path, False), (getattr(browser, "current_cfg_path", ""), False)]
    for part in _model_parts(getattr(viewer, "model", None)):
        candidates.append((part.get("cfg"), bool(part.get("steps"))))
    found = {}
    for cfg, acted in candidates:
        if cfg and str(cfg).lower().endswith(".cfg"):
            _add_cfg(found, browser, str(cfg), acted)
    return list(dict.fromkeys(found.values()))


# A scene (scene_layout) plays the loops of its first few assets only: the
# viewer mixes every loop flat, with no distance falloff, so ten buildings'
# ambience sounds like one wall of noise. A viewer choice, not a game rule.
MAX_SCENE_SOUND_ASSETS = 4


def scene_groups(browser, viewer):
    """``[(asset cfg, [cfg, ...])]`` for a scene: each asset's own CFG first,
    then the CFGs of its animated parts (by ``model.scene_assets``)."""
    model = getattr(viewer, "model", None)
    owners = getattr(model, "scene_assets", None) or {}
    groups = {}
    for cfg in browser._scene_cfgs():
        _add_cfg(groups.setdefault(cfg, {}), browser, cfg)
    for part in _model_parts(model):
        cfg = str(part.get("cfg") or "")
        asset = owners.get(cfg.replace("\\", "/").lower())
        if asset in groups and cfg.lower().endswith(".cfg"):
            _add_cfg(groups[asset], browser, cfg, bool(part.get("steps")))
    return [(asset, list(dict.fromkeys(cfgs.values()))) for asset, cfgs in groups.items()]


def scene_sound_set(sets_by_asset, limit=MAX_SCENE_SOUND_ASSETS):
    """One SoundSet from each asset's: ``[(asset cfg, SoundSet or None)]``,
    those past *limit* left silent and named in the notes."""
    import sound_common
    result = sound_common.SoundSet()
    for index, (asset, sound_set) in enumerate(sets_by_asset):
        if index >= limit:
            result.notes.append(f"{asset}: silent (a scene plays the first {limit} assets)")
            continue
        if sound_set is None:
            continue
        result.ambient.extend(sound_set.ambient)
        # Each asset numbers its cues from 0; the mixer keys sounds by number.
        result.cues.extend(replace(cue, index=len(result.cues) + number)
                           for number, cue in enumerate(sound_set.cues))
        result.events.update(sound_set.events)
        result.rows.extend(sound_set.rows)
        result.notes.extend(sound_set.notes)
        result.gain_db = sound_set.gain_db
    return result


def scene_loader(browser, groups, library, picked_sequence=None,
                 limit=MAX_SCENE_SOUND_ASSETS, actors=()):
    """A viewer loader for a scene: each of the first *limit* assets' sounds
    resolved on its own (as when it is previewed alone) and mixed."""
    read = browser._read_entry

    def load():
        sets = []
        for index, (asset, cfgs) in enumerate(groups):
            sound_set = None
            if index < limit:
                sound_set = library.sound_set([(cfg, read(cfg) or "") for cfg in cfgs],
                                              picked_sequence,
                                              actors=[actor for actor in actors
                                                      if actor[0] in cfgs])
            sets.append((asset, sound_set))
        return scene_sound_set(sets, limit)

    return load


def viewer_loader(browser, viewer, path, library):
    """``(loader, description)`` for *path*'s package or scene, or
    ``(None, reason)`` when there is no CFG to read sounds from."""
    import actor_sounds
    import scene_layout
    actors = actor_sounds.package_actors(getattr(viewer, "model", None))
    picked = getattr(browser, "_package_sequence", lambda _cfg: None)(str(path))
    if str(path).lower() == scene_layout.SCENE_CFG:
        groups = scene_groups(browser, viewer)
        if not groups:
            return None, "the scene is empty"
        heard = min(len(groups), MAX_SCENE_SOUND_ASSETS)
        return (scene_loader(browser, groups, library, picked, actors=actors),
                f"scene sounds, {heard} of {len(groups)} asset(s)")
    cfgs = package_cfgs(browser, viewer, path)
    if not cfgs:
        return None, "no cfg to read sounds from"
    return package_loader(browser, cfgs, library, picked, actors), f"{len(cfgs)} part{'' if len(cfgs) == 1 else 's'}"


def package_loader(browser, cfgs, library, picked_sequence=None, actors=()):
    """A viewer loader: read the package's CFGs and resolve their sounds."""
    read = browser._read_entry

    def load():
        texts = [(cfg, read(cfg) or "") for cfg in cfgs]
        return library.sound_set(texts, picked_sequence, actors=actors)

    return load

