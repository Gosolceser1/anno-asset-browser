"""What houses of Anno 1800 break into in the exploded view: single stones, a broken piece of
wall, planks and girders, out of the game's own models of ruins and building material.

The game has no folder of them as Anno 117 has: its ``effects/debris`` are nearly black scraps
of machines. A stack of beams falls into its beams here, by what is joined corner to corner.
Which files, and how often each kind flies, is the viewer's choice; how large, see debris.
"""
from __future__ import annotations

import single_things

_STORE = "data/graphics/props/storage/"
STONE, PLANK, GIRDER = "stone", "plank", "girder"
SOURCES = (
    (STONE, "data/eoy21/graphics/buildings/storytelling/ruins/ruins_rubble_01.cfg"),
    (STONE, "data/graphics/buildings/3rd_party/3rd_party_03_kontor/"
            "3rd_party_03_wall_debris_01.cfg"),
    (PLANK, f"{_STORE}wooden_beams_staple_01.cfg"),
    (GIRDER, f"{_STORE}steel_beams_01.cfg"),
)
MOST = {STONE: 4, PLANK: 3, GIRDER: 1}      # different ones of each: so often they fly
THIN = 0.12             # of its length: what is thicker is a beam of the stack's inside,
#                         which has no ends


def pieces(stuff, model):
    """Up to MOST models of the single things of that *stuff* in *model*, a GlbModel."""
    found = sorted(single_things.joined(model.triangles), key=len, reverse=True)
    if stuff != STONE:
        found = [own for own in found if _thickness(own) <= THIN]
    step = max(1, len(found) // MOST[stuff])
    return [single_things.alone(model, own) for own in found[::step][:MOST[stuff]]]


def _thickness(triangles):
    """How thick a thing is in its middle side, as a share of its length."""
    corners = [corner for triangle in triangles for corner in triangle[0]]
    sides = sorted(max(corner[axis] for corner in corners) - min(corner[axis] for corner in corners)
                   for axis in range(3))
    return sides[1] / sides[2] if sides[2] else 1.0
