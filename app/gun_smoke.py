"""The fire and smoke of the guns that shell a building in the exploded view (shelling.Gun).

Anno 1800: what its own large cannon blows out. Anno 117 has no powder: there the stone burns, and
its fire and smoke go with it. Which of the game's effects it is, is read from the game; how large
it is follows the gun, and that is the viewer's.
"""
from __future__ import annotations

import math
from typing import NamedTuple

import burn_fire

MUZZLE, BURNS = "muzzle", "burning shot"
SOURCES = {
    "1800": {MUZZLE: (("data/graphics/effects/military/shots/shot_cannon_01_large.cfg", ""),)},
    "117": {BURNS: (("data/base/graphics/library/effects/projectiles/"
                     "projectile_stone_big_burning_01.cfg", ""),)},
}
REACHES = 0.9           # of the gun's size: how far its fire and smoke reach
TRAILS = 5.0            # times half the thickness of a shot: the same for what burns
DUST = 0.45             # how hard the shot shakes dust out of the ground at the gun, 0 to 1


class Fired(NamedTuple):
    """One shot: the clock when it was fired, the *muzzle*, the *way* out of it, the gun's *size*."""
    starts: float
    muzzle: tuple
    way: tuple
    size: float


def fired(flight, before, now, clock):
    """The Fired after the second *before* of the *flight* and up to *now*."""
    gun = getattr(flight, "gun", None)
    muzzles = getattr(gun, "muzzles", None)
    if not muzzles:
        return []
    return [Fired(clock, muzzle, way, gun.size)
            for at, muzzle, way in zip(gun.fires, muzzles, gun.ways) if before < at <= now]


def placed(kinds, shots, flying, clock):
    """``[(an emitter's own, its place, how many times as large, its turn, since when)]`` for the
    Fired *shots* and what is *flying* (shots.Shot); *kinds* as burn_fire.loaded gives them."""
    found = []
    for shot in shots:
        found += _all(kinds.get(MUZZLE), shot.muzzle, REACHES * shot.size, shot.way, shot.starts)
    if kinds.get(BURNS):
        for shot in flying:
            found += _all(kinds[BURNS], shot.place, TRAILS * shot.thick, shot.way, -math.inf)
    return found


def _all(fires, place, room, way, starts):
    if not fires:
        return []
    reach = max(max(own.effect.extents) * own.record["ownScale"] for own in fires[0])
    turn = math.atan2(way[0], way[2])
    return [(own, place, room / max(reach, 1e-6) * own.record["ownScale"], turn, starts)
            for own in fires[0]]


def matrix(place, scale, turn):
    return burn_fire.placed(place, scale, turn)
