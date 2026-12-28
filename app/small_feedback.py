"""The small things round a big moment of a Show effect: lamps flicker before the building
breaks, and the hardest hits throw up the ground. The dust of every hit is floor_dust's; that of the
game's own collapse is not drawn, it is a halo of specks, but says how a haze goes there.

What is drawn is the open game's own. Anno 1800: the stones of its stone dust explosion. Anno
117 has none like that: the earth of its large impact is smoke that flies far out in a ring
and falls through the ground (measured in the file), so there only its bits fly (debris).
When it comes, where, how large and how much of it is the viewer's. Nothing trickles from the
joints: the games' sand and rubble pour like a waterfall.
"""
from __future__ import annotations

import math
from typing import NamedTuple

THROWN, CLOUD = "thrown", "cloud"
SOURCES = {
    "1800": {THROWN: (("data/graphics/effects/military/explosions/dust_explosion_stone.cfg",
                       "explosion_rocks_large"),),
             CLOUD: (("data/graphics/effects/feedback/collapse_smoke.cfg",
                      "dust_building_crumble_01"),)},
    "117": {CLOUD: (("data/base/graphics/library/effects/earth/collapsing_building_small_01.cfg",
                     "smoke_collapsing_small_01"),)},
}


class Hit(NamedTuple):
    """What a hit raises: for one from so *hard* on and up to *below*, both as shares of the
    show's hardest hit, at most so *many* at once, so many seconds *apart* and none within *near*
    of another, of the model's diagonal; *reaches* times as wide as what hit."""
    kind: str
    hard: float
    below: float
    many: int
    apart: float
    near: float
    reaches: float


HITS = (Hit(THROWN, 0.6, math.inf, 4, 0.1, 0.2, 1.3),)
# The viewer's own, as HITS is. Of the model's diagonal, at most, what a hit raises to one side:
LARGEST = 0.22
LIGHT = 0.03                    # so light a hit raises nothing, even as the hardest of the show
# Lamps flicker from so long before the first piece goes until so long after: each by itself,
# seldom and never dark, or the picture would flash.
FLICKERS, STEADY = 1.1, 0.5
# (seconds from one to the next, how much darker at most, how long one lasts). The lamps of Anno
# 1800 drop out like gas and electric light, the open flames of Anno 117 duck and come up again.
# While a building is put together its lamps are dark. They go on one by one, all in so many
# seconds before it is over; each takes so long: gas and electric light jump on after a try or
# two, a flame grows.
LAMPS_ON, TAKES = 1.6, {"1800": 0.3, "117": 0.55}
DIPS = {"1800": (0.45, 0.6, 0.12), "117": (0.6, 0.45, 0.42)}


class Small(NamedTuple):
    kind: str
    place: tuple        # where something hit
    room: float         # how far it reaches to each side
    turn: float
    starts: float
    pieces: tuple       # whose dust colour it has


def flicker(seconds, breaks, lamp, game="1800"):
    """How bright the lamp with the number *lamp* of that *game* is, 1 as ever, *seconds* into
    a show whose first piece goes at *breaks*."""
    since = seconds - (breaks - FLICKERS)
    if not 0.0 <= since <= FLICKERS + STEADY or seconds <= 0.0:
        return 1.0
    apart, darker, lasts = DIPS[game]
    dip, within = divmod(since + apart * _chance(lamp), apart)
    own = _chance(lamp + 7919 * (int(dip) + 1))
    begins = own * (apart - lasts)
    share = (within - begins) / lasts
    return 1.0 - darker * own * math.sin(math.pi * share) if 0.0 < share < 1.0 else 1.0


def goes_on(seconds, calm, lamp, game="1800"):
    """How bright the lamp with the number *lamp* of that *game* is, 0 to 1, *seconds* into a
    show that puts the building together and is over at *calm*."""
    takes = TAKES[game]
    since = seconds - (calm - LAMPS_ON + (LAMPS_ON - takes) * _chance(lamp))
    share = min(1.0, max(0.0, since / takes))
    if game == "1800" and 0.0 < share < 1.0:
        return 1.0 if share > 0.7 else 0.6 if share < 0.2 else 0.1
    return share * share * (3.0 - 2.0 * share)


def _chance(number):
    """0 to 1, always the same for the same *number*."""
    return (number * 2654435761 & 0xffffffff) / 0x100000000


def hardest(flight, pieces):
    """How hard the hardest hit of the *flight*'s *pieces* is, before all shuts again."""
    return max((hit.hard for piece in pieces
                for hit in flight.landings(piece, 0.0, flight.calm)), default=0.0)


def thrown(smalls, body, hit, strongest, diagonal, clock, chance):
    """The Smalls that *hit* (falling.Landing) of *body* raises; *strongest*: hardest."""
    found, hard = [], hit.hard / strongest if strongest else 0.0
    if hit.hard < LIGHT:
        return found
    for own in HITS:
        before = [small for small in smalls if small.kind == own.kind]
        if (own.hard <= hard < own.below and len(before) < own.many
                and not (before and clock - before[-1].starts < own.apart)
                and all(math.dist(small.place, hit.place) >= own.near * diagonal
                        for small in before)):
            found.append(Small(
                own.kind, hit.place, min(LARGEST * diagonal, own.reaches * max(hit.half)),
                chance.uniform(0.0, 2.0 * math.pi), clock, body.pieces))
    return found


def size(small, extents, own_scale):
    """How many times as large as its file says *small* is, whose effect reaches *extents* and is
    drawn *own_scale* times as large by the file: never larger than in the game."""
    return min(1.0, small.room / (max(extents[0], extents[2]) * own_scale))
