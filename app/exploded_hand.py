"""Moving a part of the exploded view by hand: Shift and drag.

What is held follows the mouse in the plane that faces the camera, at the depth
of the point that was grabbed. Let go on the move, it glides on (picked_up.Push).
"""
from __future__ import annotations

import time

LATEST = 0.4            # how much of the speed is that of the last move
HELD_STILL = 0.08       # seconds without a move: then it is put down, not pushed


class Hand:
    """The hand of one MeshViewer in its exploded view."""

    def __init__(self, viewer):
        self.viewer = viewer
        self._holds = None          # (pieces, world point, mouse x, mouse y)
        self._speed, self._at = (0.0, 0.0, 0.0), None

    def grab(self, x, y):
        """Take hold of what is drawn at (*x*, *y*), beside the model of the piece that was
        taken out; True when there is something."""
        viewer = self.viewer
        number, point = number_at(viewer, x, y), None
        if number is None:
            explosion = viewer.explosion
            number = min(explosion.lifted, default=None) if explosion is not None else None
            if number is None:
                return False
            point = explosion.middle_of(number)
        pieces = ([number] if number == viewer.exploded.clicked_thing
                  else viewer.explosion.held_with(number))
        self._holds = (pieces, point or viewer._gl.picked_point, x, y)
        self._speed, self._at = (0.0, 0.0, 0.0), time.perf_counter()
        return True

    def move(self, x, y):
        """Follow the mouse to (*x*, *y*); True while something is held."""
        if self._holds is None:
            return False
        pieces, point, old_x, old_y = self._holds
        projection, view, _scale = self.viewer._gl._camera(self.viewer)
        height = max(1, self.viewer.canvas.winfo_height())
        way = way_of(projection, view, point, x - old_x, y - old_y, height)
        self.viewer.explosion.pull(pieces, way)
        now = time.perf_counter()
        seconds, self._at = max(1.0e-3, now - self._at), now
        self._speed = tuple(old + LATEST * (moved / seconds - old)
                            for old, moved in zip(self._speed, way))
        self._holds = (pieces, tuple(a + b for a, b in zip(point, way)), x, y)
        return True

    def let_go(self):
        """True when something was held."""
        held, self._holds = self._holds, None
        explosion = self.viewer.explosion
        if held and explosion is not None and time.perf_counter() - self._at < HELD_STILL:
            explosion.push(held[0], self._speed)
        return held is not None


def number_at(viewer, x, y):
    """The number of the piece or small thing that is drawn at (*x*, *y*), or None."""
    return drawn_at(viewer, x, y)[0]


def drawn_at(viewer, x, y):
    """``number_at`` and the material there, both None where nothing is drawn."""
    if viewer._gl is None or viewer.explosion is None:
        return None, None
    material = viewer._gl.pick(viewer, x, y)
    return (None if material is None else viewer._gl.picked_piece), material


def way_of(projection, view, point, right, down, height):
    """The way in the world that moves *point* by *right* and *down* pixels in a
    picture *height* pixels high (both matrices column by column)."""
    depth = sum(view[2 + 4 * axis] * point[axis] for axis in range(3)) + view[14]
    # The fourth of the projected values: the depth, or 1 without perspective.
    size = projection[11] * depth + projection[15]
    pixel = 2.0 * size / (projection[5] * height)
    return tuple((view[4 * axis] * right - view[1 + 4 * axis] * down) * pixel
                 for axis in range(3))
