"""How something heavy comes down and comes to rest: it flies as a stone does, turns over
meanwhile, slides a bit where it has hit, and lies on its broad side; and what a Landing is.

A look of the viewer, not something the games do. Its lengths are the model's own.
"""
from __future__ import annotations

import math
from typing import NamedTuple

import tumbling
from exploded_layout import Box

UPRIGHT = (0.0, 1.0, 0.0)
UNTURNED = (0.0, 0.0, 0.0, 1.0)
FLIES = 0.86            # of its way over the ground: the rest of it slides
LEAST = 0.3             # seconds even the shortest fall takes
STAYS = 0.85            # of its height: what would not get lower than that does not tip over
TOWARDS = 0.02          # of its diagonal: so much counts to which side it falls


class Landing(NamedTuple):
    """Something hits what is under it: *at* which second, how *hard* (0 to 1, its weight),
    the *place* in the middle under it, *half* of its width and depth as it lies, and how
    *dusty* that is, 1 for as much as such a weight raises; *way*: the unit way that came from
    which has hit it like a shell, None for what falls."""
    at: float
    hard: float
    place: tuple
    half: tuple
    dusty: float = 1.0
    way: tuple | None = None


def landing(box, at, hard, ground, dusty=1.0):
    """The Landing of *box* where it stands; what reaches into the *ground* hits that."""
    x, _y, z = box.middle
    wide, _high, deep = halves(box, UNTURNED)
    return Landing(at, hard, (x, max(box.low[1], ground), z), (wide, deep), dusty)


def halves(box, turn):
    """Half of how wide, high and deep *box* is with the quaternion *turn*."""
    x, y, z, w = turn
    rows = ((1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - w * z), 2.0 * (x * z + w * y)),
            (2.0 * (x * y + w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - w * x)),
            (2.0 * (x * z - w * y), 2.0 * (y * z + w * x), 1.0 - 2.0 * (x * x + y * y)))
    sizes = [high - low for low, high in zip(box.low, box.high)]
    return tuple(0.5 * sum(abs(share) * size for share, size in zip(row, sizes)) for row in rows)


_QUARTERS = [0.5 * math.pi * number for number in range(4)]
# All turns of a box after which its sides are level and upright again.
_SQUARE = [tumbling.then(tumbling.about(UPRIGHT, turned), tumbling.about(axis, tipped))
           for turned in _QUARTERS for axis in ((1.0, 0.0, 0.0), (0.0, 0.0, 1.0))
           for tipped in _QUARTERS]


def squared(turn):
    """The one of these that is the nearest to the quaternion *turn*."""
    return max(_SQUARE, key=lambda one: abs(sum(a * b for a, b in zip(one, turn))))


def over_ground(box, ground):
    """*box* without what is under the *ground*: a wall on a deep foundation is not high."""
    if not box.low[1] < ground < box.high[1]:
        return box
    return Box((box.low[0], ground, box.low[2]), box.high)


def rest(box, turn, out, askew):
    """``(the quaternion, how high its middle is over what it lies on)`` of what is in *box*
    at rest: on its broad side. *turn*: the quaternion it comes with; *out*: the unit way
    (x, z) it tips over, if it does; *askew*: radians about the upright."""
    turn, found = squared(turn), []
    for x, z in ((0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)):
        tips = x or z
        own = tumbling.then(turn, tumbling.about((z, 0.0, -x), 0.5 * math.pi)) if tips else turn
        half = halves(box, own)[1]
        worse = half * (1.0 if tips else STAYS) - TOWARDS * box.diagonal * (x * out[0] + z * out[1])
        found.append((worse, half, own))
    _worse, half, own = min(found)
    return tumbling.then(own, tumbling.about(UPRIGHT, askew)), half


class Turning:
    """From the quaternion *turn* to *rests*, the shorter way round, and *over* whole turns more."""

    def __init__(self, turn, rests, over=0):
        self._turn = turn
        between = tumbling.then(tuple(-value for value in turn[:3]) + (turn[3],), rests)
        if between[3] < 0.0:
            between = tuple(-value for value in between)
        self._axis, angle = tumbling.axis_angle(between)
        self._angle = angle + math.tau * over

    def at(self, share):
        """The quaternion after that *share* of it."""
        return tumbling.then(self._turn, tumbling.about(self._axis, self._angle * share))


class Fall:
    """From *start* to *end*, both ways off a place, thrown *up* so fast, while *pull* draws it
    down. It has the quaternion *turn* first and *rests* when it hits, *over* whole turns
    later. ``lasts``: seconds until it hits; ``ends``: until it lies still."""

    def __init__(self, start, turn, end, rests, pull, up=0.0, over=0):
        self._start, self._end, self._pull = start, end, pull
        down = end[1] - start[1]
        self.lasts = max(LEAST, (up + math.sqrt(max(0.0, up * up - 2.0 * pull * down))) / pull)
        self._up = down / self.lasts + 0.5 * pull * self.lasts
        self._slides = 2.0 * (1.0 - FLIES) / FLIES * self.lasts     # it slows down evenly
        self.ends = self.lasts + self._slides
        self._turning = Turning(turn, rests, over)

    @property
    def top(self):
        """Seconds until it is the highest."""
        return min(self.lasts, max(0.0, self._up / self._pull))

    def at(self, gone):
        """``(its way, its quaternion)`` *gone* seconds after it was let go."""
        share = min(1.0, gone / self.lasts)
        slid = min(1.0, max(0.0, (gone - self.lasts) / self._slides))
        going = FLIES * share + (1.0 - FLIES) * slid * (2.0 - slid)
        (x, y, z), (to_x, to_y, to_z) = self._start, self._end
        high = y + self._up * gone - 0.5 * self._pull * gone * gone if share < 1.0 else to_y
        return (x + (to_x - x) * going, high, z + (to_z - z) * going), self._turning.at(share)
