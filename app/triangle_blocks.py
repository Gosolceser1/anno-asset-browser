"""The triangles of a model in blocks, with the box each of them lies in.

Whoever wants what is near one place can leave out a whole block that is far away,
without a look at its triangles. The boxes are made once for a model.
"""
from __future__ import annotations

from itertools import chain
from typing import NamedTuple

import model_triangles
import shared_geometry

AT_ONCE = 320           # triangles in a block
MOST_JOINTS = 24        # more than these are not worth asking: the block is looked at


class Block(NamedTuple):
    """The triangles *start* .. *stop* and the box around them as the file has them."""
    start: int
    stop: int
    low: tuple
    high: tuple
    joints: frozenset   # what moves its corners
    plain: bool         # whether it has corners that nothing moves
    blended: bool       # whether more than one joint moves the same corner

    def is_near(self, low, high, bones, still):
        """Whether any of it can be in the box from *low* to *high* where the joints'
        matrices *bones* have put it; *still*: the joints that leave all as it is."""
        moving = self.joints - still
        if len(moving) > MOST_JOINTS:
            return True
        if ((self.plain or len(moving) < len(self.joints))
                and _touch(self.low, self.high, low, high)):
            return True
        boxes = [_moved(self.low, self.high, bones[joint]) for joint in moving]
        if self.blended and boxes:
            # A corner lies between the places where its joints would have it alone.
            if len(moving) < len(self.joints):
                boxes.append((self.low, self.high))
            lows, highs = zip(*boxes)
            boxes = [(tuple(map(min, zip(*lows))), tuple(map(max, zip(*highs))))]
        return any(_touch(*box, low, high) for box in boxes)


def _touch(low, high, other_low, other_high):
    return (low[0] <= other_high[0] and high[0] >= other_low[0]
            and low[1] <= other_high[1] and high[1] >= other_low[1]
            and low[2] <= other_high[2] and high[2] >= other_low[2])


def _moved(low, high, m):
    """The box around the box from *low* to *high* once the matrix *m* has moved it."""
    ends = [m[12 + i] + sum(min(a * m[4 * k + i], b * m[4 * k + i])
                            for k, (a, b) in enumerate(zip(low, high))) for i in range(3)]
    others = [m[12 + i] + sum(max(a * m[4 * k + i], b * m[4 * k + i])
                              for k, (a, b) in enumerate(zip(low, high))) for i in range(3)]
    return ends, others


def _block(model, skins, start, stop):
    corners = list(chain.from_iterable(t[0] for t in model.triangles[start:stop]))
    axes = list(zip(*corners))
    joints, plain, blended = set(), not skins, False
    if skins:
        records = shared_geometry.corner_skins(skins, start * 3, stop * 3)
        plain = len(records) < len(corners)
        for record in {r and (tuple(r[0]), tuple(r[1])) for r in records}:
            moved = {j for j, w in zip(*record) if w > 0.0} if record else ()
            joints.update(moved)
            blended = blended or len(moved) > 1
            plain = plain or not moved
    return Block(start, stop, tuple(map(min, axes)), tuple(map(max, axes)),
                 frozenset(joints), plain, blended)


def blocks(model):
    """The Blocks of *model*, one by one: made when they are first asked for."""
    skins = getattr(model, "vertex_skin", None)
    triangles = model_triangles.written_out(model)
    known = getattr(model, "_triangle_blocks", None)
    if known is None or known[0] is not triangles or known[1] is not skins:
        known = model._triangle_blocks = triangles, skins, []
    made = known[2]
    for number, start in enumerate(range(0, len(triangles), AT_ONCE)):
        if number == len(made):
            made.append(_block(model, skins, start, min(start + AT_ONCE, len(triangles))))
        yield made[number]
