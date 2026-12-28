"""How each floor of the Layers view bursts into its pieces, like a firework: the floors go
up, and there the pieces fly off them to all sides.

The game's files have many windows, doors, columns, plants and trims as pieces of their
own. The tiny ones stay on their wall or roof, or it would look like confetti, and so do the
people of a crowd. The others
fly: those on the outside out, those inside rather up, or they would go through the
walls. How far they fly, and what is outside, is the viewer's choice, not a game rule.
"""
from __future__ import annotations

import math
from dataclasses import dataclass, field
from itertools import product

from exploded_layout import Box, box_around

OUTSIDE = 0.8           # of the way from the middle of a floor to its walls
OUT = 0.85              # of the side of a square as large as floor and building: how far they fly,
UNEVEN = 0.35           # and by how much of that they differ, or it would look like a grid
UP = 0.3                # of OUT: how far up or down go those at the top or foot of a floor,
LOFT = 0.55             # and how far up all of the roof do, the lower floors less: a ball
INSIDE_UP, INSIDE_OUT = 0.35, 0.4       # of OUT: how those inside fly,
ROOF_OUT = 1.1          # and how much of it more those of the roof: no wall is in their way
FURTHER = 0.6           # of OUT: how far a window flies on from its wall, which flies too
CONFETTI = 0.06         # of the building's diagonal: what is smaller stays on what it is on
ROOM = 0.45             # of OUT: between houses side by side; more, and each blast looks small
GOLDEN = 0.618034       # spreads the numbers evenly
# To every side and corner: the camera only looks at what is furthest out in these.
SIDES = tuple(way for way in product((-1, 0, 1), repeat=3) if any(way))
# On the slider, in shares of its way: the floors are up at LIFTED. The roof bursts from
# BURSTS on, the lowest floor LAST later, and all fly until its end.
LIFTED, BURSTS, LAST = 0.45, 0.45, 0.2
BANG = 1.4              # the power by which they slow down on it


@dataclass(frozen=True)
class Fronts:
    """*ways*: piece -> its way off its floor; *things*: small thing -> (its piece, its
    way off that); *reach*: for each part, the boxes of its floors with room for all that;
    *clouds*: ``(the piece that stays, [(box, its whole way)])`` of each floor: what is or ends
    up furthest out to each side of all that flies off it; *rides*: tiny piece -> the large
    one that it flies along with."""
    ways: dict = field(default_factory=dict)
    things: dict = field(default_factory=dict)
    reach: list = field(default_factory=list)
    clouds: list = field(default_factory=list)
    rides: dict = field(default_factory=dict)

    def lifted(self, amount):
        """How far the floors are up with the slider at *amount*: before the pieces fly."""
        return min(1.0, amount / LIFTED) if self.ways or self.things else amount


def share_at(amount, wait):
    """The share of their way of the pieces of a floor that waits *wait* (0: the roof, 1:
    the lowest), with the slider at *amount*."""
    starts = BURSTS + LAST * wait
    share = min(1.0, max(0.0, (amount - starts) / (1.0 - starts)))
    return 1.0 - (1.0 - share) ** BANG


def of(split, group):
    """The Fronts of the floors of *group* (exploded_layers.Grouping)."""
    ways, things, reach, clouds, on, rides = {}, {}, [], [], {}, {}
    if split.things is not None:
        for number, piece in enumerate(split.things.hosts, split.things.first):
            on.setdefault(piece, []).append(number)
    for part, units in enumerate(group.units):
        reach.append([])
        if part in group.ground:
            continue
        building = box_around(group.boxes[part])
        house, tiny = _side(building), CONFETTI * building.diagonal
        for floor, unit in enumerate(units):
            loft = LOFT * floor / max(1, len(units) - 1)
            ring = group.boxes[part][floor]
            length = OUT * 0.5 * (_side(ring) + house)
            before = len(ways) + len(things)
            # The largest piece stays, or nothing would show where the floor was.
            stays = max(unit, key=lambda piece: _area(split.boxes[piece]))
            large = [piece for piece in unit
                     if piece == stays or split.boxes[piece].diagonal >= tiny]
            for piece in large:
                if piece != stays:
                    ways[piece] = _way(split.boxes[piece], ring, length, piece, loft)
            for piece in unit:
                if piece not in ways and piece != stays:
                    beside = min(large, key=lambda other: _gap(
                        split.boxes[piece], split.boxes[other]))
                    if beside in ways:
                        ways[piece], rides[piece] = ways[beside], beside
                far = length * FURTHER if piece in ways else length     # it goes on from there
                for thing in on.get(piece, ()):
                    box = split.things.box_of(thing)
                    if box.diagonal >= tiny and thing not in split.crowd:
                        things[thing] = piece, _way(box, ring, far, thing, loft)
            flies = len(ways) + len(things) > before
            if flies:
                clouds.append((stays, _outermost(list(_flown(split, unit, on, ways, things)))))
            wide = ROOM * length if flies else 0.0
            reach[-1].append(Box((ring.low[0] - wide, ring.low[1], ring.low[2] - wide),
                                 (ring.high[0] + wide, ring.high[1], ring.high[2] + wide)))
    return Fronts(ways, things, reach, clouds, rides)


def _flown(split, unit, on, ways, things):
    """``(box, its whole way)`` of the pieces of *unit* and of what is *on* them."""
    for piece in unit:
        first = ways.get(piece, (0.0, 0.0, 0.0))
        yield split.boxes[piece], first
        for thing in on.get(piece, ()):
            yield split.things.box_of(thing), tuple(
                a + b for a, b in zip(first, things[thing][1])) if thing in things else first


def _outermost(flown):
    """Those of *flown* that are furthest out to one of the SIDES, at home or in the end."""
    found = set()
    for boxes in ([box for box, _way in flown], [box.at(way) for box, way in flown]):
        corners = [(box.low, box.high) for box in boxes]
        found |= {max(range(len(flown)), key=lambda number: sum(
            side * corners[number][side > 0][axis] for axis, side in enumerate(sides)))
            for sides in SIDES}
    return [flown[number] for number in sorted(found)]


def _gap(small, large):
    """How far apart the two boxes are; the smaller of two large ones that it touches first."""
    return (math.hypot(*(max(a - d, c - b, 0.0) for a, b, c, d in zip(
        small.low, small.high, large.low, large.high))), large.diagonal)


def _side(box):
    """The side of a square on the ground that is as large as *box*."""
    return math.sqrt(_area(box))


def _way(box, ring, length, number, loft):
    """The way of what is in *box* off the floor in *ring*, up by *loft* of it too (0: the
    lowest floor). *number* settles how much further or nearer than the others it flies."""
    across, high, deep = (
        (at - middle) / max(1e-6, 0.5 * (top - low))
        for at, middle, low, top in zip(box.middle, ring.middle, ring.low, ring.high))
    far = math.hypot(across, deep)
    length *= 1.0 + UNEVEN * (2.0 * (number * GOLDEN % 1.0) - 1.0)
    out, up = length, length * UP * min(1.0, max(-1.0, high))
    if max(abs(across), abs(deep)) < OUTSIDE:
        out = length * far * (INSIDE_OUT + ROOF_OUT * loft / LOFT)
        up = length * INSIDE_UP
    up = up + length * loft if loft else max(0.0, up)       # nothing flies into the ground
    share = out / far if far else 0.0
    return across * share, up, deep * share


def _area(box):
    return (box.high[0] - box.low[0]) * (box.high[2] - box.low[2])
