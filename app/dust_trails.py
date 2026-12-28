"""The dust that a broken piece draws behind it while it flies or falls: mortar and plaster run out
of its broken edges, the most at first. It is what joins the dust where something breaks to the dust
where it hits. The viewer's own; how each cloud goes is the open game's (billows)."""
from __future__ import annotations

import math

import billows

FAST = 0.1              # of the model's diagonal in a second: what is slower draws nothing
STEP = 0.75             # of the size of a cloud: so far apart they lie on the way
LEAVES = 1.1            # seconds until a third of what runs out of a piece is left
LEAST = 0.12            # with less than this of it there is none
SIZE = 0.06             # of the model's diagonal, half of the width for a piece as large as that
DRAWN = 0.12            # seconds that a cloud still goes along with its piece
LASTS, THICK = 0.55, 0.5       # as in billows.Kind
BEFORE = 0.6            # of billows.COMES: it is there when the piece has just gone from there


class Trails:
    """What the pieces of one flight have left behind so far."""

    def __init__(self):
        self._were = {}         # piece -> (where it was last, how far since its last cloud)
        self._broke = {}        # piece -> the clock when it began to move

    def shed(self, bodies, explosion, diagonal, clock, seconds, like, chance):
        """The Billows, which go *like* that Course, that the *bodies* draw behind them in these
        *seconds* of a flight in which they are taken apart, each with its body."""
        found = []
        for body in bodies:
            piece = body.pieces[0]
            place = body.box.at(explosion.offsets[piece])
            before, gone = self._were.get(piece, (place.middle, 0.0))
            way = tuple(b - a for a, b in zip(before, place.middle))
            far = math.hypot(*way)
            if seconds <= 0.0 or far < FAST * diagonal * seconds or explosion.faded[piece] > 0.5:
                self._were[piece] = place.middle, gone
                continue
            left = math.exp(-(clock - self._broke.setdefault(piece, clock)) / LEAVES)
            size = SIZE * diagonal * math.sqrt(min(1.0, body.box.diagonal / diagonal))
            gone += far
            if left >= LEAST and gone >= STEP * size:
                gone = 0.0
                found.append((body, self._cloud(place, way, far, seconds, size, left, clock,
                                                like, chance)))
            self._were[piece] = place.middle, gone
        return found

    @staticmethod
    def _cloud(place, way, far, seconds, size, left, clock, like, chance):
        half = [0.5 * (high - low) for low, high in zip(place.low, place.high)]
        # Where the piece comes from, somewhere on that side of it.
        behind = [middle - step / far * 0.6 * own + chance.uniform(-0.5, 0.5) * own
                  for middle, step, own in zip(place.middle, way, half)]
        out = way[0] / seconds * DRAWN, way[2] / seconds * DRAWN
        return billows.Billow(
            tuple(behind), out, size * chance.uniform(*billows.UNEVEN), like,
            clock - BEFORE * billows.COMES, like.lasts * LASTS * chance.uniform(*billows.UNEVEN),
            THICK * left, chance.uniform(0.0, math.tau), chance.randrange(1 << 20), ())
