"""Archers who light the burning hole: Shift+click while placing it.

A joke of the viewer's, played with the game's own files: Anno 117's archer, its
shooting sequence, its burning arrow and how that flies (archers_117,
arrow_flight_117). How many come, where they stand and which spots they hit is the
viewer's. Anno 1800 has no archers, so nobody comes there.
"""
from __future__ import annotations

import math
import random
import threading
import time
from typing import NamedTuple

import arrow_flight_117
import burn_edge
import figures
from package_glb import mul_mat4

STILL = figures.STILL.poses[0]       # the pose of an arrow
MANY = 5
APART = 1.3             # archers' heights from one to the next
CLEAR = 1.2             # the same between the first row and the building
STEEP = 1.35            # times the way at which the arrow would still rise when it hits
# They stand beside the way you look, not in it; the first where all can be seen.
ASIDES = [math.radians(turn) for turn in (38, -38, 60, -60, 20, -20, 85, -85, 110, -110)]
FARTHER = 0.93, 0.6     # a step of zooming out until they can be seen, and at most
ZOOMS = 0.5             # seconds for that
LATEST = 0.55           # seconds the last archer waits before drawing the bow
SPREAD = 0.45, 1.25     # of the hole's radius: how far beside its middle the others hit
GROUND = 0.0            # Anno 117 builds on this height; a foundation reaches below it
FACED = 0.35            # how directly they stand in front of the wall, 1 is straight
BLADE = 0.05            # of the hole's radius: how near its middle the wall is looked for
SAME_WALL = 0.5         # of its radius: how much nearer or farther the others may hit
NEARER = 1.0, 0.6, 0.3  # of that way, where there is no wall
DEEP = 0.45             # of its half length: how far an arrow sticks in the wall
COMES, GOES = 0.35, 0.8         # seconds in which they appear and vanish
STAYS = 1.5             # seconds after the hole is open
WORK = 0.004            # seconds a frame for finding the spots
AT_ONCE = 60            # triangles
WAITING = "The archers are on their way ..."
TOO_SMALL = "The archers only shoot at buildings."
NOBODY = "The archers did not come: the game's files for them were not found."


class Troop(NamedTuple):
    """What is loaded: the *archer* and the *arrow* (figures.Figure), the Clips
    *shoots* and *waits*, the second at which the arrow *leaves*, its place then
    (*bow*) and the way it points, *turned* (the angle), the archer's height *tall*,
    *speed* and *angle* of the shot, half the arrow's length, which end is its
    *tip* (1 or -1 on x), and the picture of the *earth* they stand on, None without."""
    archer: object
    arrow: object
    shoots: object
    waits: object
    leaves: float
    bow: tuple
    turned: float
    tall: float
    speed: float
    angle: float
    half: float
    tip: float
    earth: object = None


class Archer(NamedTuple):
    place: tuple
    turn: float         # around y
    draws: float        # seconds after the volley began
    flight: object      # arrow_flight_117.Flight


def _turned(point, turn):
    cos, sin = math.cos(turn), math.sin(turn)
    return (point[0] * cos + point[2] * sin, point[1], point[2] * cos - point[0] * sin)


def _stands(place, turn):
    cos, sin = math.cos(turn), math.sin(turn)
    return [cos, 0.0, -sin, 0.0, 0.0, 1.0, 0.0, 0.0, sin, 0.0, cos, 0.0, *place, 1.0]


def pointed(place, way, tip):
    """The matrix of an arrow at *place* whose *tip* (its end on x) looks along *way*."""
    x = [part * tip for part in way]
    flat = math.hypot(x[0], x[2]) or 1.0
    z = (-x[2] / flat, 0.0, x[0] / flat)
    y = (z[1] * x[2] - z[2] * x[1], z[2] * x[0] - z[0] * x[2], z[0] * x[1] - z[1] * x[0])
    return [*x, 0.0, *y, 0.0, *z, 0.0, *place, 1.0]


def leaves_box(point, way, low, high):
    """How far it is from *point* along the flat *way* out of the box."""
    far = math.inf
    for i in (0, 2):
        if abs(way[i]) > 1e-9:
            far = min(far, ((high if way[i] > 0.0 else low)[i] - point[i]) / way[i])
    return max(far, 0.0) if far < math.inf else 0.0


def _flat(way):
    """*way* over the ground, of length 1; None when it goes up or down."""
    long, whole = math.hypot(way[0], way[2]), math.hypot(*way)
    return (way[0] / long, 0.0, way[2] / long) if whole and long > 0.05 * whole else None


def faces(triangles, target, toward):
    """Where the wall at *target* looks, over the ground, on the side of the camera;
    None for a roof or floor or when none of *triangles* is there."""
    best, facing = math.inf, None
    for found in triangles:
        away = _hit(found[0], target, toward) if found is not None else None
        if away is None or abs(away) >= best:
            continue
        a, b, c = found[0]
        u, v = [q - p for p, q in zip(a, b)], [q - p for p, q in zip(a, c)]
        best, facing = abs(away), (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2],
                                   u[0] * v[1] - u[1] * v[0])
    if facing is None or abs(facing[1]) > math.hypot(facing[0], facing[2]):
        return None
    sign = 1.0 if sum(x * y for x, y in zip(facing, toward)) >= 0.0 else -1.0
    return _flat([sign * part for part in facing])


def sides(toward, wall):
    """The ASIDES from which they see a wall that looks to *wall* (faces)."""
    flat = _flat(toward) or (0.0, 0.0, 1.0)
    found = [aside for aside in ASIDES if wall is None or sum(
        x * y for x, y in zip(_turned(flat, aside), wall)) >= FACED]
    return found or ASIDES


def line_up(troop, target, toward, low, high, aside=ASIDES[0]):
    """The Archers who shoot at *target*, *aside* of the way *toward* the camera and
    outside the building's box *low* to *high*."""
    way = _turned(_flat(toward) or (0.0, 0.0, 1.0), aside)
    beside = (way[2], 0.0, -way[0])
    ground = max(low[1], GROUND) if high[1] > GROUND else low[1]
    height = target[1] - ground - troop.bow[1]
    far = max(leaves_box(target, way, low, high) + CLEAR * troop.tall,
              STEEP * arrow_flight_117.reaches(height, troop.angle))
    chance, found = random.Random(5), []
    for number in range(MANY):
        row = (number + 1) // 2 * (1 if number % 2 else -1)
        back = far + troop.tall * (0.5 * (number % 2) + chance.uniform(0.0, 0.25))
        aside = row * APART * troop.tall
        place = (target[0] + way[0] * back + beside[0] * aside, ground,
                 target[2] + way[2] * back + beside[2] * aside)
        draws = COMES + (chance.uniform(0.1, LATEST) if number else 0.0)
        found.append(_aimed(troop, Archer(place, 0.0, draws, None), target))
    return found


def _aimed(troop, archer, target):
    """*archer* turned to *target*, with the way of the arrow."""
    way = target[0] - archer.place[0], target[2] - archer.place[2]
    turn = math.atan2(-way[1], way[0]) - troop.turned
    start = tuple(a + b for a, b in zip(archer.place, _turned(troop.bow, turn)))
    return archer._replace(turn=turn, flight=arrow_flight_117.Flight(
        start, target, troop.speed, troop.angle))


def _hit(corners, start, way):
    """How far along *way* from *start* the triangle *corners* is hit, or None."""
    a, b, c = corners
    u, v = [q - p for p, q in zip(a, b)], [q - p for p, q in zip(a, c)]
    p = (way[1] * v[2] - way[2] * v[1], way[2] * v[0] - way[0] * v[2],
         way[0] * v[1] - way[1] * v[0])
    under = sum(x * y for x, y in zip(u, p))
    if abs(under) < 1e-12:
        return None
    s = [x - y for x, y in zip(start, a)]
    first = sum(x * y for x, y in zip(s, p)) / under
    if not 0.0 <= first <= 1.0:
        return None
    q = (s[1] * u[2] - s[2] * u[1], s[2] * u[0] - s[0] * u[2], s[0] * u[1] - s[1] * u[0])
    second = sum(x * y for x, y in zip(way, q)) / under
    if second < 0.0 or first + second > 1.0:
        return None
    return sum(x * y for x, y in zip(v, q)) / under


class Volley:
    """One volley at *target*, the middle of the hole, which gets *radius* large."""

    def __init__(self, troop, target, radius, archers):
        self.troop, self.target, self.radius = troop, target, radius
        self.archers = archers
        first = self.archers[0]
        self.hits = first.draws + troop.leaves + first.flight.seconds
        self._search = None

    def seek(self, triangles):
        """Look for spots on the wall for the others among *triangles*
        (burn_points.triangles_near), a little in every work()."""
        self._search = self._aim(triangles)

    def work(self):
        until = time.perf_counter() + WORK
        while self._search is not None and time.perf_counter() < until:
            if next(self._search, "done") == "done":
                self._search = None

    def _aim(self, triangles):
        """Give all but the first a spot of their own; those who find none, his. The
        first one looks for all: the outer ones see the wall too much from the side."""
        chance, rays = random.Random(9), []
        way = self.archers[0].flight.at(self.archers[0].flight.seconds)[1]
        long = math.hypot(way[0], way[2]) or 1.0
        beside, up = (-way[2] / long, 0.0, way[0] / long), (0.0, 1.0, 0.0)
        for number in range(1, len(self.archers)):
            turn = math.tau * number / (len(self.archers) - 1) + chance.uniform(-0.5, 0.5)
            wide = self.radius * chance.uniform(*SPREAD)
            for share in NEARER:
                spot = tuple(t + wide * share * (b * math.cos(turn) + u * math.sin(turn))
                             for t, b, u in zip(self.target, beside, up))
                rays.append((number, spot))
        best = {}
        for count, found in enumerate(triangles):
            if count % AT_ONCE == 0 or found is None:
                yield
            if found is None:
                continue
            corners, bottom, top = found[:3]
            for ray, (_number, spot) in enumerate(rays):
                away = _hit(corners, spot, way)
                if away is None or abs(away) > SAME_WALL * self.radius:
                    continue
                place = tuple(p + w * away for p, w in zip(spot, way))
                if bottom <= place[1] <= top and abs(away) < best.get(ray, (math.inf,))[0]:
                    best[ray] = abs(away), place
        for number, archer in enumerate(self.archers[1:], 1):
            spots = [best[ray][1] for ray, item in enumerate(rays)
                     if item[0] == number and ray in best]
            if spots:
                self.archers[number] = _aimed(self.troop, archer, spots[0])

    def ends(self):
        """The second at which the last archer has gone."""
        return self.hits + burn_edge.SECONDS + STAYS + GOES

    def shown(self, seconds):
        """0 to 1: how much of the archers there is."""
        return max(0.0, min(1.0, seconds / COMES, (self.ends() - seconds) / GOES))

    def archers_at(self, seconds):
        """``(matrix, pose)`` of every archer."""
        if self.shown(seconds) <= 0.0:
            return []
        troop, found = self.troop, []
        for archer in self.archers:
            since = seconds - archer.draws
            if since < troop.shoots.seconds:
                pose = troop.shoots.at(max(since, 0.0))
            else:
                pose = troop.waits.at(since - troop.shoots.seconds)
            found.append((_stands(archer.place, archer.turn), pose))
        return found

    def arrows_at(self, seconds, gone=0.0):
        """``(middle, the way it points, seconds in the wall or None, number)`` of every
        arrow in the air or in the wall. *gone*: how far the hole has burned open."""
        found = []
        for number, archer in enumerate(self.archers):
            since = seconds - archer.draws - self.troop.leaves
            if since < 0.0:
                continue
            place, way = archer.flight.at(since)
            sticks = since - archer.flight.seconds
            if sticks >= 0.0 and math.dist(archer.flight.target, self.target) < gone:
                continue        # its wall has burned away
            # The place is the tip's: it is what hits.
            back = self.troop.half * ((1.0 - DEEP) if sticks >= 0.0 else 1.0)
            middle = tuple(p - w * back for p, w in zip(place, way))
            found.append((middle, way, sticks if sticks >= 0.0 else None, number))
        return found


def _sight(viewer):
    """Whether a place is in *viewer*'s picture, not quite at its edge."""
    proj, view = viewer._gl._camera(viewer)[:2]
    whole = mul_mat4(proj, view)

    def sees(place):
        x, y, _z, w = (sum(whole[4 * i + row] * part for i, part in enumerate((*place, 1.0)))
                       for row in range(4))
        return w > 0.0 and abs(x) < 0.95 * w and abs(y) < 0.95 * w
    return sees


class Archers:
    """The archers of one viewer: they are loaded when they are first called."""

    def __init__(self, viewer):
        self.viewer = viewer
        self.volley = None
        self._began = None          # when the volley did, time.perf_counter()
        self._troop = None
        self._loading = self._failed = False
        self._target = None         # what they are called for and wait to shoot at
        self._zoom = None           # the viewer's zoom (before, with them in the picture)

    @property
    def can_come(self):
        """Whether the open game has them."""
        return getattr(self.viewer.model, "load_archers", None) is not None

    def call(self, target):
        """Let them shoot at *target*."""
        self.dismiss()
        self._target = target
        if self._troop is None:
            self.viewer._flash_hint(WAITING)
            self._load()

    def dismiss(self):
        self.volley = self._began = self._target = None

    def _load(self):
        if self._loading:
            return
        self._loading, self._failed = True, False
        loader = self.viewer.model.load_archers

        def work():
            self._troop = loader()
            self._failed, self._loading = self._troop is None, False
        threading.Thread(target=work, name="archers", daemon=True).start()

    def step(self, hole, low, high, triangles):
        """Go on to now: the time (time.perf_counter) at which the first arrow hits;
        None while they are waited for and when nobody comes. *triangles(reach)*:
        burn_points.triangles_near the middle of the *hole*."""
        if self._target is not None and self._failed:
            self.viewer._flash_hint(NOBODY)
            self.dismiss()
        if (self._target is not None and self._troop is not None
                and high[1] - low[1] < self._troop.tall):
            self.viewer._flash_hint(TOO_SMALL)      # people and animals, too
            self.dismiss()
        if self._target is not None and self._troop is not None:
            self.volley = Volley(self._troop, self._target, hole.radius,
                                 self._in_sight(low, high, faces(
                                     triangles(BLADE * hole.radius), self._target,
                                     self.viewer.toward_camera())))
            self.volley.seek(triangles(2.0 * hole.radius))
            self._target, self._began = None, time.perf_counter()
        if self.volley is None:
            return None
        self.volley.work()
        if self._zoom is not None:
            before, after = self._zoom
            share = min(self.seconds / ZOOMS, 1.0)
            self.viewer.zoom = before + (after - before) * share * share * (3.0 - 2.0 * share)
            if share == 1.0:
                self._zoom = None
        return self._began + self.volley.hits

    def _in_sight(self, low, high, wall):
        """The Archers on the first side of the *wall* where the picture has them all;
        it moves away a little where no side has."""
        viewer, tall, toward = self.viewer, self._troop.tall, self.viewer.toward_camera()
        rows = [line_up(self._troop, self._target, toward, low, high, aside)
                for aside in sides(toward, wall)]
        before = zoom = viewer.zoom
        best, archers, closest = -1, rows[0], before
        while zoom >= before * FARTHER[1] and best < MANY:
            viewer.zoom = zoom
            sees = _sight(viewer)
            for row in rows:
                seen = sum(sees(archer.place) and sees(
                    (archer.place[0], archer.place[1] + tall, archer.place[2]))
                    for archer in row)
                if seen > best:
                    best, archers, closest = seen, row, zoom
            zoom *= FARTHER[0]
        viewer.zoom = before
        self._zoom = (before, closest) if closest != before else None
        return archers

    @property
    def waits(self):
        """Whether they were called and have not begun."""
        return self._target is not None

    @property
    def seconds(self):
        return time.perf_counter() - self._began if self._began is not None else 0.0

    @property
    def busy(self):
        """Whether the picture has to go on because of them."""
        return self.waits or (self.volley is not None and self.seconds < self.volley.ends())
