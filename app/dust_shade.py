"""The dust of the exploded view as the sun sees it, to give all of it one light and one shade.

A cloud that shades only itself has its own dark side, and many of them are a row of balls. So all
clouds are looked at together from the sun: how much dust lies on the way of its light, how far
away in the mean and how deep. From these three the graphics card knows how much of the sun is left
at any place in the dust, on the walls and on the ground (gl_dust_shade). The viewer's own way,
known as moment or variance shadow mapping of transparency, not the games'.
"""
from __future__ import annotations

import math
from typing import NamedTuple

FLOATS = 8              # of one cloud for the graphics card, see View.numbers
MARGIN = 1.04           # of the picture round what is in it
THINNEST = 1e-3         # what hides less than this throws no shade
MOST = 0.995            # what a cloud hides at most, or its thickness would have no end


class View(NamedTuple):
    """How the sun looks at the clouds. *matrix*: from the world to 0 to 1 across, up and away
    from the sun, column by column; *numbers*: FLOATS for each cloud: its middle there, half of
    its width across and up, half of its depth, how thick it is, and nothing twice."""
    matrix: tuple
    numbers: list


def _dot(one, other):
    return sum(a * b for a, b in zip(one, other))


def _axes(sun):
    """Across, up and away from the *sun*, each one long."""
    long = math.hypot(*sun) or 1.0
    away = tuple(-value / long for value in sun)
    side = (0.0, 0.0, 1.0) if abs(away[1]) > 0.9 else (0.0, 1.0, 0.0)
    across = (side[1] * away[2] - side[2] * away[1], side[2] * away[0] - side[0] * away[2],
              side[0] * away[1] - side[1] * away[0])
    long = math.hypot(*across)
    across = tuple(value / long for value in across)
    up = (away[1] * across[2] - away[2] * across[1], away[2] * across[0] - away[0] * across[2],
          away[0] * across[1] - away[1] * across[0])
    return across, up, away


def view(clouds, sun):
    """The View of *clouds*, each ``(place, half of its width, how much its middle hides)``, from
    the direction *sun*; None when there is nothing that throws a shade."""
    clouds = [cloud for cloud in clouds if cloud[1] > 0.0 and cloud[2] > THINNEST]
    if not clouds:
        return None
    axes = _axes(sun)
    places = [[_dot(place, axis) for axis in axes] for place, _half, _hides in clouds]
    first, size = [], []
    for axis in range(3):
        low = min(place[axis] - cloud[1] for place, cloud in zip(places, clouds))
        high = max(place[axis] + cloud[1] for place, cloud in zip(places, clouds))
        size.append((high - low) * MARGIN)
        first.append(0.5 * (low + high) - 0.5 * size[-1])
    matrix = [axes[row][column] / size[row] if row < 3 else 0.0
              for column in range(3) for row in range(4)]
    matrix += [-first[row] / size[row] for row in range(3)] + [1.0]
    numbers = []
    for place, (_place, half, hides) in zip(places, clouds):
        numbers += [(place[axis] - first[axis]) / size[axis] for axis in range(3)]
        numbers += [half / size[axis] for axis in range(3)]
        numbers += [-math.log(1.0 - min(MOST, hides)), 0.0]
    return View(tuple(matrix), numbers)


def before(thick, far, squared, at):
    """How much dust lies between the sun and a place *at* so far, when *thick* lies on the whole
    way, *far* and *squared* are the sums of thickness times distance and times its square: what
    gl_dust_shade's shaders do."""
    if thick < THINNEST:
        return 0.0
    mean = far / thick
    spread = math.sqrt(max(squared / thick - mean * mean, 1e-5))
    return thick / (1.0 + math.exp(-1.7 * (at - mean) / spread))
