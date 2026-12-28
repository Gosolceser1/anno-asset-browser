"""One soft cloud out of a game's own churning dust effect, to build all dust from (billows).

The effect puffs its particles out of one spot: there they are small, many and dense, and a cloud
made of it far away looks like a dot. A cloud that rolls over the ground has no such spot, so the
small ones are faded out here; how wide what is left looks, and how dense, is measured in it.
Particles, pictures and movement stay the game's. The shade that an effect throws on itself
is left out: each cloud had its own dark side, and many of them were a row of balls.
"""
from __future__ import annotations

import dataclasses
import math
from typing import NamedTuple

YOUNG, GROWN = 0.4, 0.75        # of the largest: a particle is not seen below, all there above
MOMENTS = 24                    # of the effect that are measured
DENSE = 0.96                    # what the middle of the thickest cloud hides of what is behind it
MOST = 1.0                      # a particle is never denser than all of it


class Cloud(NamedTuple):
    effect: object      # the particle_rdp.Rdp without its small particles
    half: float         # half of the width that one sees, in the effect's own size
    middle: tuple       # of what one sees
    denser: float       # how many times as dense as in the file it is at its thickest


def _seen(size, largest):
    share = min(1.0, max(0.0, (size / largest - YOUNG) / (GROWN - YOUNG)))
    return share * share * (3.0 - 2.0 * share)


def of(effect):
    """The Cloud of the particle_rdp.Rdp *effect*, None where nothing of it can be seen."""
    largest = max((scale[0] for scale in effect.scales), default=0.0)
    if largest <= 0.0:
        return None
    colors = [(*color[:3], color[3] * _seen(scale[0], largest))
              for color, scale in zip(effect.colors, effect.scales)]
    soft = dataclasses.replace(effect, colors=colors, self_occlusion=False, _texels=None,
                               _table=[], _quats=[])
    there = [own for moment in range(MOMENTS)
             for own in soft.frame(effect.duration * moment / MOMENTS) if own.color[3] > 0.0]
    whole = sum(own.color[3] for own in there)
    if whole <= 0.0:
        return None

    def mean(value):
        return sum(own.color[3] * value(own) for own in there) / whole
    middle = tuple(mean(lambda own, axis=axis: own.position[axis]) for axis in range(3))
    spread = math.sqrt(mean(lambda own: (own.position[0] - middle[0]) ** 2
                            + (own.position[2] - middle[2]) ** 2))
    wide = 0.5 * mean(lambda own: own.scale[0])
    # What lies before the middle, as if each particle thinned out evenly to its edge.
    before = sum(own.color[3] * max(0.0, 1.0 - math.dist(own.position, middle)
                                    / max(0.5 * own.scale[0], 1e-6)) for own in there) / MOMENTS
    densest = max(own.color[3] for own in there)
    denser = min(-math.log(1.0 - DENSE) / max(before, 1e-6), MOST / densest)
    return Cloud(soft, spread + 0.7 * wide, middle, denser)
