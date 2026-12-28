"""How the buildings of a game break, fall and are put together: what the effects ask that must
not be the same for a Roman temple and a brick house (manner_117, manner_1800).

What a game's own files say is read from them: how the pieces fly in the film of falling debris
that it ships is measured here, in lengths of the scene. The rest is the viewer's choice, by what
the houses are built of.
"""
from __future__ import annotations

import math
import statistics
from typing import NamedTuple

import debug_tools

RISES = 0.25            # of the highest rise: a piece that rises less does not say how hard
                        # things fall in that film


class Throw(NamedTuple):
    """How a piece is thrown off: *up* and *out*, lengths a second, and its *spin*, radians."""
    up: float
    out: float
    spin: float


class Manner(NamedTuple):
    """``throws``: the Throws of a blast, the weakest first, none for the viewer's own;
    ``floor_by_floor``: seconds after which the next floor gives in, None: all at once;
    ``chunks``: into how many a piece breaks at the most, and ``slim``: how many times as long
    as wide those are; ``cracked``: the share of their bonds that a blast breaks; ``bends``
    (radians), ``tears`` (of the thinnest side) and ``shatters`` (lengths a second): what the
    others stand; ``rubs``: stone on stone or timber on brick; ``hops``: of the viewer's own
    hop, how far something hops that has hit its place; ``swings``: radians that what is
    carried swings on its rope; ``unhurried``: times as long between two pieces."""
    name: str = ""
    throws: tuple = ()
    floor_by_floor: float | None = None
    chunks: int = 7
    slim: float = 1.0
    cracked: float = 0.5
    bends: float = 0.045
    tears: float = 0.10
    shatters: float = 0.3
    rubs: float = 0.5
    hops: float = 1.0
    swings: float = 0.0
    unhurried: float = 1.0

    def throw(self, light):
        """The Throw of what is so *light*, 0 to 1; None where the game shows none."""
        if not self.throws:
            return None
        return self.throws[min(len(self.throws) - 1, int(light * len(self.throws)))]


PLAIN = Manner()


def throws(flights, falls):
    """The Throws of the pieces of a film, *flights*: ``[(second, place, quaternion), ...]`` of
    each until it is on the ground or out of sight; *falls*: lengths a second and second that
    things fall in the effects."""
    risen = []
    for flight in flights:
        begins, place = flight[0][:2]
        top = max(flight, key=lambda moment: moment[1][1])
        risen.append((top[1][1] - place[1], top[0] - begins))
    highest = max((rise for rise, _seconds in risen), default=0.0)
    pulls = [2.0 * rise / seconds ** 2 for rise, seconds in risen
             if seconds > 0.0 and rise > RISES * highest]
    if not pulls:
        return ()
    pull = statistics.median(pulls)
    length = pull / falls               # what counts as one length there
    found = []
    for flight, (rise, _seconds) in zip(flights, risen):
        (begins, place, turn), (ends, last, _last_turn) = flight[0], flight[-1]
        lasts = max(ends - begins, 1e-6)
        angle = sum(_between(a[2], b[2]) for a, b in zip(flight, flight[1:]))
        found.append(Throw(math.sqrt(2.0 * pull * max(0.0, rise)) / length,
                           math.hypot(last[0] - place[0], last[2] - place[2]) / lasts / length,
                           angle / lasts))
    return tuple(sorted(found))


def _between(a, b):
    """The angle between two quaternions."""
    return 2.0 * math.acos(min(1.0, abs(sum(p * q for p, q in zip(a, b)))
                               / (math.hypot(*a) * math.hypot(*b) or 1.0)))


def not_found(what, **fields):
    """A file of the game does not say *what*: it is told, and the viewer's own is used."""
    debug_tools.log("effects", f"the game's {what} is not found", level="WARN",
                    code="NF-EFFECT-MANNER", **fields)
