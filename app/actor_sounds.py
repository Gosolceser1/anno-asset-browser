"""When the sounds of feedback actors (people, animals, carts) play.

An actor does not play its CFG's own default sequence: its .fc loop is a list
of timed steps (``feedback_actors.Timeline``), each naming the sequence it
plays. A worker CFG's default is its work sequence, which hammers in 118 of
the 124 1800 unit CFGs that hold the hammer sound, so taking the default made
nearly every building hammer while its people walked or sat.

The steps are on the viewer's playback clock, the one their clip windows use
(``anno_asset_browser._feedback_step_timing``), so a blow is heard when the
arm comes down. A sequence runs on through the waits and turns after its step,
until a step plays another one, and so do its sounds.

An actor who is not to be seen at all makes no sound, whether the script hides
them or they are at home at night (``night_people``). Each tick keeps the sounds
going of those only whose opacity is above 0 and who are shown: 1800 0x140d55c80
calls 0x140ed7450, 117 0x143720020 calls 0x143c2d840. Both ask for the listener
to be within 80 m too, which the viewer leaves out.
"""
from __future__ import annotations

import math
from typing import NamedTuple

import cfg_text
from sequence_sounds import Cue


class Acted(NamedTuple):
    """A feedback actor: its CFG, its steps and the Night it stays home at."""
    cfg: str
    steps: list
    night: object = None


def package_actors(model):
    """The Acted of each feedback actor of *model*.

    A person is several parts (body, hat, tool) sharing one CFG and one step
    list; they are one actor and sound once.
    """
    records = list(getattr(model, "skin_parts", None) or ())
    records += getattr(model, "rigid_actors", None) or ()
    actors, seen = [], set()
    for record in records:
        cfg, steps = str(record.get("cfg") or ""), record.get("steps")
        if not steps or not cfg.lower().endswith(".cfg"):
            continue
        night = record.get("night")
        key = (cfg.lower(), repr(steps), night)
        if key not in seen:
            seen.add(key)
            actors.append(Acted(cfg, steps, night))
    return actors


def actor_cues(actors, texts, first_index=0):
    """The Cues of *actors* (package_actors); *texts* maps a CFG to its text."""
    sequences = {}
    cues = []
    for cfg, steps, night in (Acted(*actor) for actor in actors):
        if cfg not in sequences:
            sequences[cfg] = {
                sequence["id"]: sequence for sequence in
                cfg_text.cfg_sequences(cfg_text.normalize_cfg(texts.get(cfg) or ""))}
        loop = max(step["at"] + step["duration"] for step in steps)
        lead = steps[0].get("lead", 0.0)
        for begin, end, number, since in sequence_runs(steps, loop):
            sequence = sequences[cfg].get(number)
            if sequence is None:
                continue
            for guid, start, looped in _run_sounds(begin, end, sequence, since):
                # What sounds on from the lead into the repeat starts again
                # with every repeat.
                parts = ([(start, lead), (lead, end)] if looped and start < lead < end
                         else [(start, end)])
                cues.extend(Cue(index=first_index + len(cues) + place, cfg=cfg, guid=guid,
                                start=first, looped=looped, length=loop, night=night,
                                sequence_looped=True, end=last, lead=lead)
                            for place, (first, last) in enumerate(parts))
    return cues


def sequence_runs(steps, loop):
    """``(begin, end, sequence, since)``: how long each step's sequence is
    seen, up to the next step that plays one or hides the actor, or the
    loop's end; *since* is when it started, perhaps unseen."""
    runs = []
    current = None                                  # (begin, sequence, since)
    for step in steps:
        plays = step["sequence"] > 0 and step["duration"] > 0.0
        visible = step.get("visible", True)
        if current is not None and (plays or not visible):
            runs.append((current[0], step["at"], *current[1:]))
            current = None
        if plays and visible:
            current = (step["at"], step["sequence"], step.get("since", step["at"]))
    if current is not None:
        runs.append((current[0], loop, *current[1:]))
    return runs


def script_runs(timeline):
    """``(runs, length, lead)``: the sequence_runs of a feedback actor's whole
    *timeline*, how long they last and where they repeat from."""
    steps = timeline.cycle_extras() if timeline is not None else ()
    if not steps:
        return (), 0.0, 0.0
    length = max(step["at"] + step["duration"] for step in steps)
    return sequence_runs(steps, length), length, steps[0].get("lead", 0.0)


def _run_sounds(begin, end, sequence, since):
    """``(guid, start, looped)`` of every sound *sequence*, playing *since*
    then, starts between *begin* and *end*: once per pass of a looped
    sequence, except a looped sound, which runs on until *end*."""
    speed = float(sequence.get("speed") or 1.0)
    length = float(sequence.get("length") or 0.0) / speed
    for sound in sequence["sounds"]:
        first = since + sound["start"] / speed
        if sound["looped"]:
            first = max(first, begin)
        repeats = length > 0.0 and sequence.get("looped", True) and not sound["looped"]
        passes = max(math.ceil((begin - first) / length), 0) if repeats else 0
        if first < begin and not repeats:
            continue
        while first + passes * length < end:
            yield sound["guid"], first + passes * length, sound["looped"]
            passes += 1
            if not repeats:
                break
