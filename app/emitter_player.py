"""Plays the sound lists of a previewed object (both games).

Which lists play with the shown sequence is each game's own rule
(emitter_sounds, emitter_sounds_117); preparing, cueing and starting them is
the same work and lives here.
"""
from __future__ import annotations

import functools

import emitter_index
import sequence_sounds
import sound_common

_dbg = sound_common.dbg


def _voice_count(event):
    return len(list(sound_common.voices(event.items))) if event else 0


class EmitterPlayer:
    """Base of a game's SoundLibrary, which supplies ``index()``,
    ``prepare(audio guid, notes, values)``, ``event_rows(cfg, kind)``,
    ``playing(cfg, text, sequence)`` and ``listening_gain(notes)``."""

    GAME = ""
    WARM_SECONDS = 0.05              # decoded before playback starts
    ENGINE_LISTS = ()                # the lists a sequence can play

    def cfg_guids(self, cfg_path):
        return self.index()["cfg_assets"].get(cfg_path.replace("\\", "/").lower(), ())

    def _prepare_rows(self, cfg_path, kinds, notes, values):
        """``[(row, PreparedEvent)]`` of the lists *kinds* of *cfg_path*'s assets."""
        prepared = []
        for kind in kinds:
            for row in self.event_rows(cfg_path, kind):
                event = self.prepare(row["audio"], notes, values)
                prepared.append((dict(row, kind=kind, voices=_voice_count(event)), event))
        return prepared

    def _extras(self, cfg_path):
        """The lists that wait for a game event, each prepared when asked for."""
        index = self.index()
        kinds = dict.fromkeys(kind for guid in self.cfg_guids(cfg_path)
                              for kind in emitter_index.emitter_kinds(index, guid))

        def prepare(kind):
            notes = []
            events = [event for _row, event in
                      self._prepare_rows(cfg_path, (kind,), notes, None) if event]
            sound_common.warm_events([(event, None) for event in events], self.WARM_SECONDS)
            _dbg("sound", "event sounds asked for", cfg=cfg_path, kind=kind,
                 events=[event.name for event in events], notes=" | ".join(notes)[:400])
            return events

        return [(kind, functools.partial(prepare, kind))
                for kind in kinds if kind not in self.ENGINE_LISTS]

    def sound_set(self, cfg_texts, picked_sequence=None, actors=()):
        """The SoundSet of a package: the lists its top CFG's assets play with
        the sequence it shows, and the sound elements of every CFG's own.

        *cfg_texts* is ``[(cfg path, text)]``, the top CFG first; *actors*
        (actor_sounds.package_actors) play their .fc steps instead.
        """
        result = sound_common.SoundSet()
        result.gain_db = self.listening_gain(result.notes)
        result.cues = sequence_sounds.package_cues(cfg_texts, picked_sequence, actors)
        loops, once, values = [], [], {}
        if cfg_texts:
            cfg, text = cfg_texts[0]
            state = self.playing(cfg, text, picked_sequence)
            values = state.values
            loops = self._prepare_rows(cfg, state.loops, result.notes, values)
            once = self._prepare_rows(cfg, state.once, result.notes, values)
            result.cues += sequence_sounds.start_cues(
                cfg, text, picked_sequence, [row["audio"] for row, _event in once],
                len(result.cues))
            result.extras = self._extras(cfg)
        result.rows = [row for row, _event in loops + once]
        result.events = {row["audio"]: event for row, event in once if event}
        for guid in dict.fromkeys(cue.guid for cue in result.cues):
            event = result.events.get(guid) or self.prepare(guid, result.notes, values)
            if event is not None and guid not in result.events:
                result.events[guid] = event
                result.rows.append({"name": event.name, "audio": guid, "kind": "sequence",
                                    "voices": _voice_count(event)})
        running = [event for _row, event in loops if event]
        everything = [*running, *result.events.values()]
        top = cfg_texts[0][0] if cfg_texts else None
        sound_common.warm_events(
            [(event, top) for event in running]
            + [(result.events[cue.guid], cue.cfg) for cue in result.cues
               if cue.guid in result.events], self.WARM_SECONDS)
        sound_common.prefetch(everything)
        result.ambient = [event.timeline(0.0, top) for event in running]
        _dbg("sound", "package sounds resolved", game=self.GAME, cfgs=len(cfg_texts),
             ambient=len(result.ambient), cues=len(result.cues), events=len(result.events),
             played=[f"{row['kind']}:{row['name']}" for row in result.rows], values=values,
             notes=" | ".join(result.notes)[:800])
        return result
