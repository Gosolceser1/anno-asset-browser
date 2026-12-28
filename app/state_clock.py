"""Which condition bits a CFG's playing sequence raises at a moment.

A sequence's type-2 track elements raise bits while they run; every step of an
entry's ``<Transformer>`` that has ``Conditions`` listens to them
(transform_steps, cfg_text.condition_gate). Four clocks are answered here:

* ``raised_at``: a sequence, on its own seconds;
* ``state_at``: a ``record`` of one, on the viewer's seconds, which run at the
  sequence's ``Speed`` as its animation does;
* a *scripted* clock: an actor whose .fc plays one sequence after another
  (``scripted``). The mask follows the sequence it plays now;
* a *layered* one: a child file, which sees its parent's bits too (``under``).

A record is plain data: a package carries it in its node extras.
"""
from __future__ import annotations

import functools
import operator


# A mask that lasts less than a frame at 30 frames a second is not a state of
# its own. Many sequences end a few milliseconds after their last window (117
# voada_ship_archer_01) and would blink once per loop. A viewer choice, not read
# from the game: whether its frames step over such a gap is not known.
SHORTEST_STATE = 1.0 / 30.0
# Sequences whose masks are kept: every entry of a CFG asks for those it plays.
_KEPT_SEQUENCES = 1024


# What a child file that plays no sequence of its own has beside its state.
PLAYS_NOTHING = {"id": -1, "clips": (), "particles": (), "sounds": (),
                 "disable_effects": False, "placed_only": True}


def loop_clock(at, length, lead=0.0):
    """Where a record of *length* that repeats from *lead* on is at *at*."""
    if at < length or length <= lead:
        return at
    return lead + (at - lead) % (length - lead)


def raised_at(sequence, seconds):
    """Condition bits *sequence* raises *seconds* into its own clock: the OR of
    its type-2 elements live then (anno-editor playback.rs: live from start
    until end, or for good when it ends with the sequence). A looped
    sequence wraps at its length. ``conditions`` is the union over the whole
    loop; a COLOR_TRANSFORM toggled by the timeline needs this one."""
    length = sequence.get("length", 0.0)
    if length > 0.0 and sequence.get("looped", True):
        seconds %= length
    bits = 0
    for window in sequence.get("condition_windows", ()):
        if seconds >= window["start"] and (seconds < window["end"] or window["end"] >= length):
            bits |= window["bits"]
    return bits


class _Raising:
    """A sequence as the key to its masks: those that raise the same bits at the
    same times are one."""
    __slots__ = ("sequence", "content")

    def __init__(self, sequence):
        self.sequence, self.content = sequence, _content(sequence)

    def __hash__(self):
        return hash(self.content)

    def __eq__(self, other):
        return self.content == other.content


def _content(sequence):
    """Everything that ``_masks`` reads of *sequence*."""
    union = sequence.get("conditions", 0)
    if sequence.get("layers"):
        return (union, *map(_content, sequence["layers"]))
    script = sequence.get("script")
    if script:
        return (union, tuple([_content(clock) for clock in script["clocks"]]),
                tuple([run[-1] for run in script["runs"]]))
    return (union, sequence.get("length", 0.0), sequence.get("looped", True),
            tuple([(window["bits"], window["start"], window["end"])
                   for window in sequence.get("condition_windows", ())]))


def states(sequence):
    """The masks that last on *sequence*, in the order they come."""
    return list(_masks(_Raising(sequence))[0])


def changes(sequence):
    """The ``states`` of a *sequence* that has ``toggled_bits``, else ()."""
    found, _always, toggled = _masks(_Raising(sequence))
    return found if toggled else ()


@functools.lru_cache(maxsize=_KEPT_SEQUENCES)
def _masks(raising):
    """``(states, always_bits, toggled_bits)`` of a sequence."""
    sequence = raising.sequence
    found = tuple(_lasting(sequence))
    always = functools.reduce(operator.and_, found or (0,))
    changing = len(set(found)) > 1
    return found, always, sequence.get("conditions", 0) & ~always if changing else 0


def _lasting(sequence):
    if sequence.get("layers"):
        above, own = sequence["layers"]
        # The layers run on clocks of their own: every pair can come up.
        highs, lows = (list(dict.fromkeys(states(layer))) or [0] for layer in (above, own))
        return list(dict.fromkeys(low | high for high in highs for low in lows))
    if sequence.get("script"):
        script = sequence["script"]
        of_clock = [states(clock) for clock in script["clocks"]]
        return [mask for *_run, index in script["runs"] for mask in of_clock[index]]
    windows = sequence.get("condition_windows", ())
    length = sequence.get("length", 0.0)
    # The mask can change where a window starts or ends; a single window that
    # covers part of the sequence leaves the rest of it without its bits.
    moments = {0.0} | {window[side] for window in windows for side in ("start", "end")}
    moments = sorted(moment for moment in moments if length <= 0.0 or moment < length)
    ends = moments[1:] + [length if length > 0.0 else float("inf")]
    return [raised_at(sequence, moment) for moment, end in zip(moments, ends)
            if end - moment >= SHORTEST_STATE]


def always_bits(sequence):
    """The bits up in every state of *sequence*."""
    return _masks(_Raising(sequence))[1]


def toggled_bits(sequence):
    """Bits *sequence* raises at some times and not at others (heavy_04 work:
    128, 256, 512, 1024, ...); 0 when its mask never changes. Anything that
    listens to them needs state_at per frame, not the static union. 250
    1800 and 131 117 CFGs have such bits (scan 2026-12-10)."""
    return _masks(_Raising(sequence))[2]


def record(sequence):
    """What state_at needs of *sequence*, as plain data."""
    for kind in ("layers", "script"):
        if sequence.get(kind):
            return {kind: sequence[kind]}
    return {"length": sequence["length"], "looped": sequence.get("looped", True),
            "speed": sequence.get("speed", 1.0),
            "condition_windows": sequence["condition_windows"]}


def state_at(clock, seconds):
    """The bits up *seconds* of the viewer's clock into *clock*, a ``record``.
    A scripted actor that is out of sight raises none."""
    if clock.get("layers"):
        return functools.reduce(operator.or_, (state_at(layer, seconds)
                                               for layer in clock["layers"]))
    script = clock.get("script")
    if script is None:
        return raised_at(clock, seconds * clock.get("speed", 1.0))
    at = loop_clock(max(seconds, 0.0), script["length"], script["lead"])
    for begin, end, since, index in script["runs"]:
        if begin <= at < end:
            return state_at(script["clocks"][index], at - since)
    return 0


def steady(bits):
    """A state that has *bits* up all the time, as a sequence."""
    return {"conditions": bits, "length": 0.0, "looped": True, "speed": 1.0,
            "condition_windows": [{"bits": bits, "start": 0.0, "end": 0.0}]}


def period(clock):
    """Viewer seconds until *clock*, a ``record``, repeats; 0 when it never does."""
    if clock.get("layers"):
        return max(period(layer) for layer in clock["layers"])
    if clock.get("script"):
        return clock["script"]["length"]
    return clock.get("length", 0.0) / clock.get("speed", 1.0)


def scripted(sequence, runs, sequences, length, lead=0.0):
    """*sequence* (what the actor plays most) with the state of its whole script.

    *runs* are ``(begin, end, sequence id, since)`` in viewer seconds
    (actor_sounds.sequence_runs), *sequences* maps an id to the sequence its CFG
    plays under it, or None for none. ``conditions`` becomes the union over the
    script; the clips, id and flags stay those of *sequence*.
    """
    clocks, index_of, placed = [], {}, []
    union = 0
    for begin, end, number, since in runs:
        if number not in index_of:
            played = sequences.get(number)
            index_of[number] = len(clocks)
            union |= played["conditions"] if played else 0
            clocks.append(record(played) if played else
                          {"length": 0.0, "looped": True, "speed": 1.0,
                           "condition_windows": []})
        placed.append([begin, end, since, index_of[number]])
    if len(clocks) < 2 and all(since == 0.0 for *_run, since in runs):
        return sequence
    return dict(sequence, conditions=union, condition_windows=[],
                script={"runs": placed, "clocks": clocks, "length": length, "lead": lead})


def under(sequence, above):
    """*sequence* of a child file with the bits of its parent's *above* as well.

    Anno117.exe hands a FILE entry's state, mask included, to the child, which
    ORs its own bits into its copy (0x14232b8de, 0x1424c92b1): bits only go
    down. Anno1800.exe keeps one mask for a whole object (0x141ca60b1), so a
    child sees its parent's there too; that a parent and siblings also see a
    child's is not followed here. *above* None: nothing is known of a parent.
    *sequence* None: the child plays nothing itself and has its parent's state.
    """
    if above is None:
        return sequence
    if sequence is None:
        sequence = dict(steady(0), **PLAYS_NOTHING)
    both = sequence["conditions"] | above["conditions"]
    if both == sequence["conditions"] == always_bits(sequence):
        return sequence
    return dict(sequence, conditions=both, condition_windows=[], script=None,
                layers=[record(above), record(sequence)])


def summary(sequence):
    """*sequence*'s state alone, as plain data that ``under`` takes as above."""
    return {"conditions": sequence["conditions"], **record(sequence)}
