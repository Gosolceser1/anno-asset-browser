"""Which lamps of Anno 117 get a shadow map, and where it lies in the picture.

The picture is cut into 8 x 8 squares, each into quarters, twice (0x14a8f63d0). A
lamp that shines all around takes 3 x 2 tiles side by side, a cone one; when the
wanted size is not to be had, a smaller one is (0x14247d4b0, 0x14a8f7ce0).

The game changes the scale of all importances a little every frame until the
picture is well filled. A still picture shows where that ends, so Plan.settle
takes such steps until the tiles stay as they are. INFERRED: the levels lost are
those of one frame (what sets the game's count back was not found).
"""
from __future__ import annotations

import math
from typing import NamedTuple

CUBE, CONE = (3, 2), (1, 1)
# Settling, not the game's: seconds a step stands for, the most steps, and how
# little the scale may still change.
_STEP, _MOST_STEPS, _SAME = 0.25, 60, 1e-3


class Tile(NamedTuple):
    level: int
    x: int              # texels
    y: int
    size: int


class Atlas:
    """The free tiles, by level: ``(column, row)`` in tiles of that level."""

    def __init__(self, rules):
        self.rules = rules
        across = rules.atlas // rules.tile_size(0)
        self.free = [set() for _ in range(rules.levels)]
        self.free[0] = {(x, y) for x in range(across) for y in range(across)}
        self.losses = 0

    def take(self, level, shape):
        """A Tile (the first of its *shape*) of *level* or a smaller one, or None."""
        for smaller in range(level, self.rules.levels):
            place = self._place(smaller, shape)
            if place is not None:
                self.losses += smaller - level
                size = self.rules.tile_size(smaller)
                return Tile(smaller, place[0] * size, place[1] * size, size)
        self.losses += self.rules.levels + 1 - level
        return None

    def _place(self, level, shape):
        # The smallest squares that hold it first: large ones stay whole.
        for source in range(level, -1, -1):
            for column, row in sorted(self.free[source], key=lambda at: (at[1], at[0])):
                corner = column << (level - source), row << (level - source)
                tiles = [(corner[0] + x, corner[1] + y)
                         for y in range(shape[1]) for x in range(shape[0])]
                if all(self._is_free(level, *tile) for tile in tiles):
                    for tile in tiles:
                        self._split(level, *tile)
                    return corner
        return None

    def _is_free(self, level, column, row):
        return any((column >> up, row >> up) in self.free[level - up]
                   for up in range(level + 1))

    def _split(self, level, column, row):
        """Take one tile; what is left of the square around it becomes smaller tiles."""
        up = next(up for up in range(level + 1)
                  if (column >> up, row >> up) in self.free[level - up])
        self.free[level - up].remove((column >> up, row >> up))
        for step in range(up, 0, -1):
            x, y = column >> step << 1, row >> step << 1
            self.free[level - step + 1] |= {(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)}
            self.free[level - step + 1].remove((column >> step - 1, row >> step - 1))

    def give(self, tile, shape):
        """Take back what take gave; four free quarters are a square again."""
        for y in range(shape[1]):
            for x in range(shape[0]):
                self._join(tile.level, tile.x // tile.size + x, tile.y // tile.size + y)

    def _join(self, level, column, row):
        self.free[level].add((column, row))
        x, y = column & ~1, row & ~1
        square = {(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)}
        if level and square <= self.free[level]:
            self.free[level] -= square
            self._join(level - 1, x >> 1, y >> 1)

    @property
    def free_share(self):
        """The game counts the two larger sizes only."""
        last = self.rules.levels - 1
        cells = sum(len(self.free[level]) << 2 * (last - level) for level in range(last))
        return cells * self.rules.numbers["cell_share"]


class Plan:
    """The tiles of one scene's lamps; a lamp keeps its tile while that is near
    the level it asks for."""

    def __init__(self, rules):
        self.rules = rules
        self.scale = rules.scale
        self.atlas = Atlas(rules)
        self.tiles = {}         # lamp key -> Tile
        self._shapes = {}       # lamp key -> shape of its tile

    def settle(self, lamps, eye):
        """Choose the tiles for *lamps*, ``(key, place, reach, cos_outer or
        None)`` each, seen from *eye*. True when a tile changed."""
        before = dict(self.tiles)
        ranked = sorted(((self.rules.importance(math.dist(eye, place), reach), key, cone)
                         for key, place, reach, cone in lamps), key=lambda item: -item[0])
        shapes = {key: CUBE if cone is None else CONE for _value, key, cone in ranked}
        for key in [key for key in self.tiles if shapes.get(key) != self._shapes[key]]:
            self._release(key)
        self._shapes = shapes
        kept = math.exp(-self.rules.numbers["per_second"] * _STEP)
        for _step in range(_MOST_STEPS):
            changed = self._step(ranked)
            target = self.rules.wanted_scale(self.scale, self.atlas.free_share,
                                             self.atlas.losses)
            scale = (1.0 - kept) * target + kept * self.scale
            still = not changed and abs(scale - self.scale) < _SAME * scale
            self.scale = scale
            if still:
                break
        return self.tiles != before

    def _step(self, ranked):
        """One frame of the game (0x14247ceb0): True when a tile changed."""
        self.atlas.losses = 0
        asking = []
        before = dict(self.tiles)
        for importance, key, cone in ranked:
            tile = self.tiles.get(key)
            if tile is None and importance <= self.rules.least:
                continue
            exact = self.rules.level(importance, self.scale, cone)
            if tile is not None and abs(exact - tile.level) < self.rules.keep:
                continue
            level = int(min(exact, self.rules.levels) + 0.5)
            if tile is not None:
                self._release(key)
            if level < self.rules.levels:
                asking.append((key, level))
        for key, level in asking:
            tile = self.atlas.take(level, self._shapes[key])
            if tile is not None:
                self.tiles[key] = tile
        return self.tiles != before

    def _release(self, key):
        self.atlas.give(self.tiles.pop(key), self._shapes[key])
