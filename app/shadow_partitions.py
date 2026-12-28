"""What both games' sun shadow maps have in common: cut over the view in parts.

CShadowManager cuts the view into one to four parts by distance, the more the
further the camera looks ahead. The compute passes of ``shadow.fx`` measure what
the frame really shows and fit one box of the shadow map around each part;
``functions_shadow.fxh`` reads them. PROVEN for each game on its own; its numbers
and what it does differently are in shadow_partitions_1800 and _117.
"""
from __future__ import annotations

import math
from dataclasses import dataclass


@dataclass(frozen=True)
class PartitionRules:
    """Every field was read; none is a default."""
    map_size: int
    most: int                # parts at most, of the quality level
    step: float
    one: float
    look_range: float
    look_power: float
    half: float
    parts: int               # room for parts in the shaders
    farthest: float          # no sun shadow beyond this distance
    overlap: float           # a part reaches this much into the next
    unused_split: float
    nearest: float
    empty_depth: float       # see nothing_at
    plane_limit: float
    margin: float            # depth added on both sides of a box

    volume = False           # the last part holds all of the view (Anno 117)
    zero_is_nothing = False  # csReduceZ also skips a depth of 0 (Anno 1800)
    sky_from = 0.0           # with volume: lines from here upwards reach its end

    def wanted(self, look_up, top_up):
        """How many parts the view asks for: *look_up* and *top_up* are the
        upward shares of its middle direction and of the picture's top edge."""
        ahead = (max(look_up, top_up) + self.one) / self.look_range
        ahead = min(max(ahead, 0.0), self.one) ** self.look_power
        return math.ceil(ahead / self.step)

    def count(self, look_up, top_up):
        """Parts used by a view."""
        return min(max(self.wanted(look_up, top_up), 1), self.most)

    def rectangles(self, count):
        """``(left, top, width, height)`` of each part in the map, in 0..1."""
        half, one = self.half, self.one
        if count == 1:
            return ((0.0, 0.0, one, one),)
        if count == 2:
            return tuple((0.0, index * half, one, half) for index in range(2))
        if count == 3:
            return ((0.0, 0.0, one, half), (0.0, half, half, half), (half, half, half, half))
        return tuple(((index & 1) * half, (index >> 1 & 1) * half, half, half)
                     for index in range(count))

    def held(self, nearest, farthest):
        """The distances the frame shows, within the game's limits."""
        return max(nearest, self.nearest), min(farthest, self.farthest)

    def splits(self, count, nearest, farthest):
        """Where each part ends (csCalculateSplits), for what the frame shows
        between *nearest* and *farthest*."""
        raise NotImplementedError

    def mixed(self, count):
        """Parts from this one on take over at once, without the overlap."""
        raise NotImplementedError

    def nothing_at(self, near, far):
        """Nothing was drawn where the depth (0 at *near*, 1 at *far*) is at
        least this."""
        raise NotImplementedError

    def corners(self, matrices):
        """World points that the last part holds besides what is seen."""
        return ()

    def box(self, low, high):
        """csCalculateShadowMatrices: a part's :class:`PartBox` around the
        light-space corners *low* and *high*, or None when it shows nothing."""
        low, high = [math.floor(v) for v in low], [math.ceil(v) for v in high]
        if high[0] <= low[0] or high[1] <= low[1] or high[2] < low[2]:
            return None
        return PartBox(low[0], high[0], low[1], high[1],
                       low[2] - self.margin, high[2] + self.margin)


@dataclass(frozen=True)
class PartBox:
    """One part's bounds in the light's view; near and far along the light."""
    left: float
    right: float
    bottom: float
    top: float
    near: float
    far: float

    @property
    def width(self):
        return self.right - self.left

    @property
    def height(self):
        return self.top - self.bottom

    def projection(self):
        """Column-major projection into the map as the game lays it out: the
        first row of the map is the top one, and the depth is 0..1 near..far."""
        width, height, depth = self.width, self.height, self.far - self.near
        return [2.0 / width, 0.0, 0.0, 0.0,
                0.0, -2.0 / height, 0.0, 0.0,
                0.0, 0.0, -2.0 / depth, 0.0,       # a view looks along -z
                -(self.right + self.left) / width, (self.top + self.bottom) / height,
                -(self.far + self.near) / depth, 1.0]


def light_up(travel):
    """The upward direction of the light's view (the same rule in both games)."""
    return (0.0, 1.0, 0.0) if travel[0] != 0.0 or travel[2] != 0.0 else (1.0, 0.0, 0.0)
