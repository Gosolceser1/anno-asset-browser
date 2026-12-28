"""The guns that fire at the building of one viewer in the Show menu: they are loaded beside the
drawing when they are first wanted, together with the points on the walls that shots can meet
(targets), and stand far away from the building while it is shelled.
"""
from __future__ import annotations

import math
import threading

import gun_ground
import shelling
import targets

COMES, GOES = 0.6, 4.0  # seconds until they are there, and how much of the way back they are
                        # gone after, as one part of it
TUMBLES, SPINS = 9.0, 26.0      # halves of its thickness that a shell flies for each radian


class GunCrew:
    """The guns of one MeshViewer. ``gun``: the artillery.Artillery, None without."""

    def __init__(self, viewer):
        self.viewer = viewer
        self.gun = None
        self._loading, self._asked = False, None    # the model whose gun was asked for
        self._points = None, None       # the split, and its points on the walls
        self._came = None               # when they were first drawn
        self.lies = None                # the gun_ground.Lies under what was drawn last

    def load(self, split, triangles):
        """Get all for the *split* (model_parts.Split) of these *triangles*, once."""
        loader = getattr(self.viewer.model, "load_artillery", None)
        wants_gun = loader is not None and self._asked is not self.viewer.model
        if self._loading or not wants_gun and self._points[0] is split:
            return
        self._loading, self._asked = True, self.viewer.model

        def work():
            try:
                if self._points[0] is not split:
                    self._points = split, targets.on_walls(split, triangles)
                if wants_gun:
                    self.gun = loader()
            finally:
                self._loading = False
        threading.Thread(target=work, name="artillery", daemon=True).start()

    @property
    def waits(self):
        """Whether something is still being loaded."""
        return self._loading

    def points(self, split):
        """The points on the walls of *split*, None when they are not known."""
        return self._points[1] if self._points[0] is split else None

    def places(self, whole, ground, toward):
        """Where the guns stand, all that there can be: none comes later into the picture."""
        size = self.gun.size if self.gun else 0.0
        return [shelling.gun_place(whole, ground, toward, number, size)
                for number in range(shelling.SMALL + 1)]

    def drawn(self, whole, ground, toward, flight, flown, now):
        """``[(figure, [(matrix, pose)], how much of it shows)]`` at the moment *now* (seconds);
        *flight*: None before the effect has begun, or it has *flown* so long."""
        self.lies = None
        if self.gun is None:
            return []
        if self._came is None:
            self._came = now
        shown = min(1.0, (now - self._came) / COMES)
        fires, played = (), 0.0
        if flight is not None:
            fires, played = flight.fires, flight.moment(flown)
            shown *= max(0.0, 1.0 - GOES * flight.gone_home(flown))
        if shown <= 0.0:
            return []
        away = tuple(-value for value in toward)
        # All of them, so that the card has them before they are first seen.
        together = {id(part.figure): (part.figure, [])
                    for part in (*self.gun.waits, *self.gun.fires)}
        stand = []
        for number, place in enumerate(self.places(whole, ground, toward)):
            since = played - fires[number] + self.gun.leaves if number < len(fires) else -1.0
            if since < 0.0:             # not all of them do the same at the same time
                since = -1.0e4 + now - self._came + 1.7 * number
            matrix = self.gun.stands(place, away)
            stand.append(matrix)
            for figure, pose in self.gun.posed(since):
                together[id(figure)][1].append((matrix, pose))
        drawn = [(figure, stands, shown) for figure, stands in together.values()]
        self.lies = gun_ground.Lies(self.gun.ground, self.gun.size, tuple(stand), shown,
                                    tuple(drawn))
        return drawn

    def left(self):
        """They are not wanted any more."""
        self._came = None


def shells(gun, flying):
    """What gl_figures draws for the shots.Shots *flying* of the artillery.Artillery *gun*."""
    shell, stands = gun.shell, []
    for shot in flying:
        size = shot.thick / shell.thick
        stands.append((placed(shell, shot, size), shell.pose))
    return [(shell.figure, stands, 1.0)]


def placed(shell, shot, size):
    """The matrix that puts the artillery.Shell where *shot* is, *size* times as large, its tip
    ahead. A round one tumbles as it flies, the other one spins about its way."""
    turn = shot.flown / (TUMBLES if shell.round else SPINS) / max(shot.thick, 1e-9)
    ahead = shot.way
    flat = (ahead[0] ** 2 + ahead[2] ** 2) ** 0.5 or 1.0
    side = ahead[2] / flat, 0.0, -ahead[0] / flat
    up = (ahead[1] * side[2], ahead[2] * side[0] - ahead[0] * side[2], -ahead[1] * side[0])
    c, s = math.cos(turn), math.sin(turn)
    if shell.round:         # over its side
        ahead, up = ([a * c + b * s for a, b in zip(ahead, up)],
                     [b * c - a * s for a, b in zip(ahead, up)])
    else:
        side, up = ([a * c + b * s for a, b in zip(side, up)],
                    [b * c - a * s for a, b in zip(side, up)])
    x = [shell.tip * size * value for value in ahead]
    y, z = ([size * value for value in axis] for axis in (up, side))
    z = [-shell.tip * value for value in z]
    # Its tip is where the shot is, and it is behind that.
    middle = [a - 0.5 * shell.long * size * b for a, b in zip(shot.place, shot.way)]
    place = [m - sum(axis[i] * at for axis, at in zip((x, y, z), shell.middle))
             for i, m in enumerate(middle)]
    return (*x, 0.0, *y, 0.0, *z, 0.0, *place, 1.0)
