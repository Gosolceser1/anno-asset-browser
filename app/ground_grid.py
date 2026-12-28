"""The ground grid: the floor the model stands on, a cell as large as a tile of the game.

It is a part of what is behind the model: each pixel that the model leaves free is traced
to the ground and shows the line there (gl_ground_grid). So no line can be over the model,
its paving, its glass or its smoke. Here is what the user chose of it (Choice), what is on
the ground in one frame (Ground) and what a camera sees of that (Floor).

The tiles begin where the building's plot does, the BuildBlockers of its .ifo: in both
games a tile is one unit, and a plot of an odd size begins at a half. Without a plot they
begin at the model's origin.
"""
from __future__ import annotations

import math
from dataclasses import dataclass
from typing import NamedTuple

import debug_tools

OFF, QUIET, CLEAR = LOOKS = ("Off", "Quiet", "Clear")
LOOK_SETTING, PLOT_SETTING = "ground_grid", "ground_plot"


class Steps(NamedTuple):
    """How far lines stand out from the background, in steps of lightness (CIE L*: black is
    0, white is 100): the same number looks the same on a dark and on a light one."""
    tile: float
    fifth: float            # each fifth of them
    plot: float             # the corners of the plot


STEPS = {QUIET: Steps(6.0, 12.5, 20.0), CLEAR: Steps(11.0, 21.0, 32.0)}
SHADE = 14.0                # how much darker the ground is at the foot of the model
ON_DARK, ON_LIGHT = (1.0, 1.0, 1.0), (0.0, 0.02, 0.06)      # what the lines are mixed with
RED_GREEN_BLUE = (0.2126, 0.7152, 0.0722)       # their shares in how light a colour looks

# The lines end at so many radii of the model, times as far as the plot, or tiles: the most
# of them.
REACH, PAST_PLOT, LEAST_REACH = 2.8, 1.5, 3.0
FROM_BELOW = 0.3            # of their strength is left when the ground is seen from below
APART = 0.65                # the same while the model is taken apart
SIDEWAYS = 1e-9             # flatter than this the ground is seen from its side
MOST_CORNERS = 64           # of a plot, that the shader takes; those of the games have 43


class Choice:
    """What the user wants to see of the grid. It is kept in *settings*, the app's own,
    which are saved when it closes."""

    def __init__(self, settings: dict | None = None):
        self._settings = {} if settings is None else settings
        look, plot = self._settings.get(LOOK_SETTING), self._settings.get(PLOT_SETTING)
        self.look = look if look in LOOKS else QUIET
        self.plot = plot if isinstance(plot, bool) else True    # whether the plot is marked
        self._seen = QUIET if self.look == OFF else self.look

    def choose(self, look: str, plot: bool) -> None:
        self.look, self.plot = look, plot
        if look != OFF:
            self._seen = look
        self._settings.update({LOOK_SETTING: look, PLOT_SETTING: plot})

    def switched(self) -> str:
        """The look after its key: off, or as it was seen last."""
        return self._seen if self.look == OFF else OFF


# -- the plot -----------------------------------------------------------------
def plot_of(markers) -> tuple:
    """The outlines of the ground that a building takes, each its corners (x, z), from
    ifo_markers.parse_ifo's *markers*; () without one."""
    outlines = tuple(corners for outline in (markers or {}).get("outlines", ())
                     if outline["kind"] == "BuildBlocker"
                     and len(corners := _corners(outline["points"])) > 2)
    if len(closed(outlines)) > MOST_CORNERS:
        debug_tools.log("viewer", "the plot has too many corners: it is not marked",
                        corners=len(closed(outlines)), most=MOST_CORNERS)
        return ()
    return outlines


def _corners(points):
    """*points* without those given twice in a row or lying on a straight side."""
    points = [point for point, after in zip(points, [*points[1:], *points[:1]])
              if point != after]
    found = []
    for at, (x, z) in enumerate(points):
        (ax, az), (bx, bz) = points[at - 1], points[(at + 1) % len(points)]
        if abs((x - ax) * (bz - az) - (z - az) * (bx - ax)) > 1e-6:
            found.append((x, z))
    return tuple(found)


def closed(outlines) -> list:
    """The corners of all *outlines* as (x, z, 1 where an outline begins), each ending where
    it began; one more beginning ends the list."""
    if not outlines:
        return []
    found = []
    for (x, z), *others in outlines:
        found += [(x, z, 1.0), *((*corner, 0.0) for corner in others), (x, z, 0.0)]
    return [*found, (0.0, 0.0, 1.0)]


# -- how light things look ----------------------------------------------------
def lightness(grey: float) -> float:
    """How light a *grey* of the screen (0 to 1) looks: CIE L*, 0 to 100."""
    light = grey / 12.92 if grey <= 0.04045 else ((grey + 0.055) / 1.055) ** 2.4
    return 903.3 * light if light <= 0.008856 else 116.0 * light ** (1 / 3) - 16.0


def grey_of(steps: float) -> float:
    """The grey of the screen that looks as light as *steps*."""
    light = steps / 903.3 if steps <= 8.0 else ((steps + 16.0) / 116.0) ** 3
    return 12.92 * light if light <= 0.0031308 else 1.055 * light ** (1 / 2.4) - 0.055


def share(grey: float, other: float, steps: float) -> float:
    """How much of the grey *other* has to be mixed into *grey* for it to look so many
    *steps* lighter, or darker when *other* is that."""
    wanted = lightness(grey) + math.copysign(steps, other - grey)
    return min(1.0, (grey_of(min(100.0, max(0.0, wanted))) - grey) / (other - grey))


# -- the ground of one frame --------------------------------------------------
class Floor(NamedTuple):
    """The ground as one camera sees it: what the shaders draw (gl_ground_grid)."""
    from_pixel: tuple           # pixel_to_ground
    middle: tuple               # (x, z) that the lines fade away from
    reach: float                # where they end, in tiles from there
    width: float                # of a line, in pixels
    color: tuple                # what the lines are mixed with, and how much of it:
    tile: float
    fifth: float
    plot: float
    shade: float                # how much of the light is gone at the foot of the model
    start: tuple                # (x, z) where a tile begins
    outlines: tuple             # plot_of
    axes: bool                  # whether the model's own axes are shown


@dataclass(frozen=True)
class Ground:
    """The ground under the model in one frame."""
    look: str                   # QUIET or CLEAR
    middle: tuple               # of the model (x, y, z)
    radius: float               # of the model
    level: float = 0.0          # the height of the ground
    plot: tuple = ()            # plot_of
    marked: bool = True         # whether the plot is marked
    opened: float = 0.0         # how far the model is taken apart, 0 to 1
    there: float = 1.0          # how much of it is there: its pieces fly in
    width: float = 1.0          # of a line, in pixels
    axes: bool = False          # the model's own axes, X red and Z green

    def floor(self, background, proj, view, size) -> Floor | None:
        """What a camera sees of it in a picture of *size* pixels on *background*; None
        when it looks at the ground from its side."""
        from_pixel = pixel_to_ground(proj, view, size, self.level)
        if from_pixel is None:
            return None
        grey = sum(value * part for value, part in zip(background, RED_GREEN_BLUE))
        color = ON_DARK if lightness(grey) < 50.0 else ON_LIGHT
        other = sum(value * part for value, part in zip(color, RED_GREEN_BLUE))
        seen = 1.0 if _from_above(proj, view, self.level) else FROM_BELOW
        lines = seen * (1.0 + (APART - 1.0) * self.opened)
        marks = seen * (1.0 - self.opened) * self.marked * bool(self.plot)
        tile, fifth, plot = (share(grey, other, steps) for steps in STEPS[self.look])
        corners = [corner for outline in self.plot for corner in outline]
        middle = self.middle[0], self.middle[2]
        reach = max(LEAST_REACH, REACH * self.radius,
                    *(PAST_PLOT * math.dist(middle, corner) for corner in corners))
        return Floor(
            from_pixel, middle, reach, self.width, color,
            tile=tile * lines, fifth=fifth * lines, plot=plot * marks,
            shade=_shade(grey) * marks * self.there,
            start=tuple(map(min, zip(*corners))) if corners else (0.0, 0.0),
            outlines=self.plot if marks else (), axes=self.axes)


def _shade(grey):
    """The share of the light of *grey* that is gone at the foot of the model."""
    steps = lightness(grey)
    return 1.0 - grey_of(steps - min(SHADE, steps / 2)) / grey if grey > 0.0 else 0.0


def _from_above(proj, view, level):
    """Whether a camera (4x4 matrices, column by column) looks down on the ground."""
    if proj[11] == 0.0:             # a parallel view: the way it looks
        return view[6] > 0.0
    return -(view[4] * view[12] + view[5] * view[13] + view[6] * view[14]) > level


def pixel_to_ground(proj, view, size, level):
    """Three rows that give (X, Z, W) for the (x, y, 1) of a pixel, counted from the lower
    left corner of a picture of *size*: it shows the ground at X / W, Z / W where W is above
    0. None when the ground, at the height *level*, is seen from its side."""
    seen = [[sum(proj[row + 4 * k] * view[k + 4 * column] for k in range(4))
             for column in range(4)] for row in (0, 1, 3)]
    # What the matrices do to a point (X, Z, 1) of the ground; backwards it is the answer.
    (a, b, c), (d, e, f), (g, h, i) = ((x, z, y * level + one) for x, y, z, one in seen)
    first = e * i - f * h, f * g - d * i, d * h - e * g
    whole = a * first[0] + b * first[1] + c * first[2]
    if abs(whole) <= SIDEWAYS * math.hypot(a, b, c) * math.hypot(d, e, f) * math.hypot(g, h, i):
        return None
    width, height = size
    return tuple((x * 2.0 / width / whole, y * 2.0 / height / whole, (one - x - y) / whole)
                 for x, y, one in ((first[0], c * h - b * i, b * f - c * e),
                                   (first[1], a * i - c * g, c * d - a * f),
                                   (first[2], b * g - a * h, a * e - b * d)))


def of(viewer) -> Ground | None:
    """The ground of the next frame of *viewer* (mesh_viewer.MeshViewer); None: no grid."""
    choice = viewer.ground_grid
    if choice.look == OFF:
        return None
    middle, radius = viewer.exploded.laid_out()
    explosion, opened, there = viewer.explosion, 0.0, 1.0
    if explosion is not None:
        opened = min(1.0, explosion.amount / explosion.opens_to)
        if explosion.flight is not None:
            there = 1.0 - sum(explosion.faded) / len(explosion.faded)
    return Ground(choice.look, tuple(middle), radius, viewer.ground_height, viewer.plot,
                  choice.plot, opened, there, viewer.screen_scale,
                  bool(viewer.show_overlays.get()))
