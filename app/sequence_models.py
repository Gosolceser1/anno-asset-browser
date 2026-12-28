"""Which models a playing sequence draws, and which sequence a package plays.

The engine counts how many running clips use a model and draws it only while
that count is above zero. A model no sequence of its CFG names keeps the count
0xff and is always drawn; one that a sequence names starts at 0. So a person's
CFG lists every tool it can hold, and only the one in use shows.

Anno 1800 (Anno1800.exe): count byte at counter+0x40, reset 0x141cc10d0,
zeroed per named model 0x141cc7980, +1 0x141dbc620, -1 0x141dbc550, draw test
0x141caa610. Anno 117 (Anno117.exe database): byte +0x6e of the model node,
set to 0 or 0xff by 0x1424ccfe0, +1 0x142477930, -1 0x142477980, draw test
0x1424b2fc0.
"""

import functools

import cfg_text
import feedback_actors
import state_clock

# The condition bit of a clip gate's own clock; no CFG bit is compared with it.
_CLIP_BIT = 1
_LASTING_LOOPS = 2      # Loop0 and Loop1; Loop2 only runs when the state ends


def unplayed_models(text, sequence):
    """MODEL indexes some sequence of the CFG *text* uses and *sequence* does not.

    Empty when *sequence* plays no clip: the engine would draw none of them,
    but the viewer has no state to show there, so it keeps every part.
    """
    return _put_away(text, {clip["model"] for clip in (sequence or {}).get("clips", ())})


def put_away_models(text, sequence_ids):
    """MODEL indexes some sequence of the CFG *text* uses and none of
    *sequence_ids* does: what a feedback actor playing those leaves away.

    A model no sequence names is never among them, its count stays 0xff: the
    smith's hammer (117 worker_lean_m_01, model 1) has no clip and shows by
    its VISIBILITY_TRANSFORM alone. Empty when the CFG has none of the ids.
    """
    return _put_away(text, cfg_text.sequence_models(text, sequence_ids))


def _put_away(text, playing):
    return set(_named_models(text) - playing) if playing else set()


@functools.lru_cache(maxsize=256)
def _named_models(text):
    """MODEL indexes that any sequence of the CFG *text* uses; each of a
    crowd's people asks for it again."""
    return frozenset(clip["model"] for sequence in cfg_text.cfg_sequences(text)
                     for clip in sequence["clips"])


def clip_gate(text, sequence, model_id):
    """A gate link that shows a model only while one of its clips runs, or None.

    A clip runs from its StartTime until its EndTime, except one that starts
    at 0 and loops for ever (LoopCount 0): that one stays (Anno1800.exe
    0x141dbc040; Anno117.exe database 0x14a8c30fa). None when the model shows
    for the whole sequence. Both games count alike (addresses above).
    """
    length = (sequence or {}).get("length", 0.0)
    clips = [clip for clip in (sequence or {}).get("clips", ()) if clip["model"] == model_id]
    if not clips or length <= 0.0:
        return None
    entries = cfg_text.cfg_model_animation_entries(text, model_id)
    windows = []
    for clip in clips:
        loops = entries[clip["animation"]][3] if clip["animation"] < len(entries) else None
        held = clip["start"] <= 0.0 and loops == 0
        windows.append({"bits": _CLIP_BIT, "start": clip["start"],
                        "end": length if held else clip["end"]})
    clock = {"length": length, "looped": sequence.get("looped", True),
             "speed": sequence.get("speed", 1.0),
             "conditions": _CLIP_BIT, "condition_windows": windows}
    if not cfg_text.toggled_bits(clock):
        return None
    return {"kind": "gate", "need": _CLIP_BIT, "color": None, "fade": None, "slice": None,
            "clock": state_clock.record(clock)}


def scripted_sequence(document, state, text):
    """The sequence the .fc *document* orders its own building to play in feedback
    *state*, or None. *text*: the building's CFG.

    An entry marked MainObject has no person: its actor stands for the building
    and hands every sequence its script starts to the building's own mesh, which
    takes it only when its CFG has it and otherwise goes on with the one it plays
    (Anno1800.exe 0x140ed6af0, 0x140ed81c0 -> 0x1410696c0; Anno117.exe database
    0x143c2c2a0, 0x143c2e6a0 -> 0x14375b0f0). Loop0 runs once and Loop1 for ever,
    so the last order of the two stays. No shipped script orders more than one in
    a loop.
    """
    known = {entry["id"] for entry in cfg_text.cfg_sequences(text)}
    ordered = None
    for config in document.configs if document is not None else ():
        number = config.loops.get(state) if config.main_object else None
        if number is None or not 0 <= number < len(config.definitions):
            continue
        for loop in config.definitions[number][:_LASTING_LOOPS]:
            for sequence in feedback_actors.ordered_sequences(loop):
                ordered = sequence if sequence in known else ordered
    return ordered


def package_state(text, sequence_id=None):
    """The sequence id a package plays, from its top CFG *text*, or None.

    The engine starts one id in the object and in every child file that has it
    (Anno1800.exe 0x141cc1370), also when the object's own sequence moves
    nothing (fightclub_rq: 1030 has no track, its crowd cheers with it).
    """
    sequence = cfg_text.playing_sequence(text, sequence_id)
    if sequence is not None and not sequence.get("placed_only"):
        return sequence["id"]
    looped = [entry["id"] for entry in cfg_text.cfg_sequences(text) if entry["looped"]]
    return looped[0] if looped else None


def child_sequence(text, state):
    """The sequence a child file plays under the package's *state*: that one
    when it has it, else its own default (the engine leaves it still; the
    viewer keeps it moving)."""
    if state is not None:
        found = cfg_text.sequence_of(text, state)
        if found is not None:
            return cfg_text.placed_state(found, text)
    return cfg_text.playing_sequence(text)
