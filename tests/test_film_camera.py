"""The film camera of the exploded view: where it goes, and that the user's view comes back."""
import math
import sys
import unittest
from itertools import product
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import assembly  # noqa: E402
import disassembly  # noqa: E402
import film_camera  # noqa: E402
import film_shots  # noqa: E402
import shell_ride  # noqa: E402
import hologram  # noqa: E402
from exploded_layout import Box  # noqa: E402
from film_shots import Rig, Shot  # noqa: E402
from tests import test_inside_flight  # noqa: E402

EDGE = film_camera.PICTURE_EDGE
TOWER = film_camera.Stage(Box((-2, -1, -1), (2, 7, 3)), 0.0)
MARKET = film_camera.Stage(Box((-8, 0, -8), (8, 2, 8)), 0.0)
STILL = Rig(0.3, 0.9, 0.1)
RATE = 60


class Viewer(SimpleNamespace):
    """What it needs of a MeshViewer, with the camera of gl_viewer.perspective_camera."""
    WIDTH, HEIGHT = 1600, 900

    def __init__(self, flat=False, **more):
        super().__init__(**{**dict(
            yaw=0.65 + math.pi, pitch=0.38, zoom=1.2, _base_zoom=1.2, pan=[30.0, -20.0],
            center=[0.5, 3.0, 0.0], radius=4.0, drag=None, _has_interacted=False), **more})
        self.exploded = SimpleNamespace(turntable=SimpleNamespace(on=False))
        self.canvas = SimpleNamespace(winfo_width=lambda: self.WIDTH,
                                      winfo_height=lambda: self.HEIGHT)
        self._gl = SimpleNamespace(_camera=lambda _viewer: (
            [0.0] * 11 + [0.0 if flat else -1.0], None,
            1.0 / self.pixel() if flat else self.pixel()))

    def away(self):
        return self.radius * 3.1 / self.zoom

    def pixel(self):
        """How large one is at the centre."""
        return 2.0 * self.away() * EDGE / self.HEIGHT

    def view(self):
        return self.yaw, self.pitch, self.zoom, *self.pan

    def seen(self, point):
        """(across, up, how far away) of *point*: the first two are 1 at the picture's edges."""
        right, up, near = film_camera._along(
            [a - b for a, b in zip(point, self.center)], film_camera._axes(self.yaw, self.pitch))
        right += self.pan[0] * self.pixel()
        up -= self.pan[1] * self.pixel()
        far = self.away() - near
        return right / far / EDGE * self.HEIGHT / self.WIDTH, up / far / EDGE, far

    def eye(self):
        """How high the camera is."""
        axes = film_camera._axes(self.yaw, self.pitch)
        return self.center[1] + self.away() * axes[2][1] + self.pan[1] * self.pixel() * axes[1][1]


class Flight:
    """A show of *seconds*; the camera may go home at once when it is over."""

    def __init__(self, seconds):
        self.calm = seconds

    def told(self, seconds):
        return seconds / self.calm

    def ride(self, seconds, last):
        """Beside the gun until half of it is over, and evenly back: see shell_ride for the real
        one."""
        share = film_camera._ease(2.0 * seconds / self.calm - 1.0)
        gun = shell_ride.begins(TOWER.box, 0.0, (0.0, 1.0), (0.0, 0.0, 100.0), None)
        return [tuple(a + (b - a) * share for a, b in zip(*pair)) for pair in zip(gun, last)]


def play(film, shot, stage, seconds=5.0, waits=1.0, alone=False, now=0.0):
    """Yields the second at each frame until the camera is home again."""
    film.play(shot, stage, alone, now)
    for frame in range(1, 150 * RATE):
        at = frame / RATE
        flies = not alone and waits <= at < waits + seconds
        moves = film.step(Flight(seconds) if flies else None, at - waits, now + at)
        yield at
        if not moves:
            return
    raise AssertionError("it never came home")


ALL = {**film_shots.EFFECTS, **film_shots.HOLOGRAMS, **film_shots.ALONE}


class ShotsTests(unittest.TestCase):
    def test_every_effect_has_its_shot(self):
        self.assertEqual(film_shots.EFFECTS.keys(),
                         assembly.STYLES.keys() | disassembly.STYLES.keys())
        self.assertEqual(film_shots.HOLOGRAMS.keys(), hologram.STYLES.keys())

    def test_a_shot_alone_goes_to_what_is_worth_seeing_and_ends_on_all_of_it(self):
        top = (2.0, 8.5, 1.0)
        for name in ("Slowly closer, from below", "Past it, sideways"):
            ways = []
            for subject in (None, top):
                viewer = Viewer()
                film = film_camera.FilmCamera(viewer)
                seen = []
                for _at in play(film, film_shots.ALONE[name], TOWER, alone=True):
                    film._subject = subject
                    seen.append(math.dist(viewer.seen(top)[:2], (0.0, 0.0)))
                ways.append(seen)
            long = 15.0 * film_camera.effect_pace.longer(TOWER.box.diagonal) * RATE
            middle, end = round(0.55 * long), round(long) - 1
            self.assertLess(ways[1][middle], 0.6 * ways[0][middle], name)
            self.assertAlmostEqual(ways[1][end], ways[0][end], 1)

    def test_it_turns_calmly(self):
        """The user: "360 spin feels too fast", "turns of camera are too sharp and fast"."""
        for name, shot in ALL.items():
            if shot.rides:              # see RidingTests
                continue
            viewer, views = Viewer(), []
            seconds = 16.0 if name.startswith("Blown up, bullet time") else 8.0
            for _at in play(film_camera.FilmCamera(viewer), shot, TOWER, seconds, 1.5,
                            name not in film_shots.EFFECTS):
                views.append((viewer.yaw, viewer.pitch))
            for axis in (0, 1):
                turns = [math.degrees(math.remainder(b[axis] - a[axis], math.tau)) * RATE
                         for a, b in zip(views, views[1:])]
                self.assertLess(max(map(abs, turns)), 37.0, name)

    def test_the_view_of_the_user_comes_back_exactly(self):
        for name, shot in ALL.items():
            viewer = Viewer()
            before = viewer.view()
            for _at in play(film_camera.FilmCamera(viewer), shot, TOWER,
                            alone=name not in film_shots.EFFECTS):
                pass
            self.assertEqual(viewer.view()[:3], before[:3], name)
            for now, then in zip(viewer.pan, before[3:]):
                self.assertAlmostEqual(now, then, places=6)

    def test_it_never_looks_from_under_the_ground(self):
        for pitch in (-0.1, 0.38, 1.4):
            for stage in (TOWER, MARKET):
                for name, shot in ALL.items():
                    viewer = Viewer(pitch=pitch)
                    lowest = min(viewer.eye(), 0.0)
                    for _at in play(film_camera.FilmCamera(viewer), shot, stage,
                                    alone=name not in film_shots.EFFECTS):
                        self.assertGreaterEqual(viewer.eye(), lowest - 1e-6, (name, pitch))

    def test_it_moves_slowly_and_never_jumps(self):
        for name, shot in ALL.items():
            if shot.rides:              # its way is that of the shell: test_shelling
                continue
            viewer = Viewer()
            views = [(viewer.yaw, viewer.pitch, math.log(viewer.zoom))]
            for _at in play(film_camera.FilmCamera(viewer), shot, TOWER,
                            16.0 if "bullet time" in name else 5.0,
                            alone=name not in film_shots.EFFECTS):
                views.append((viewer.yaw, viewer.pitch, math.log(viewer.zoom)))
            turned = [math.remainder(b[0] - a[0], math.tau) * RATE
                      for a, b in zip(views, views[1:])]
            for speeds in (turned, *([(b[axis] - a[axis]) * RATE for a, b in zip(views, views[1:])]
                                     for axis in (1, 2))):
                self.assertLess(max(map(abs, speeds)), 1.3, name)
                self.assertLess(max(abs(b - a) for a, b in zip(speeds, speeds[1:])), 0.08, name)


class RoundTests(unittest.TestCase):
    """The user: "show 360 first and adjust camera to the front"; "360 spin feels too fast"."""
    SHOT = Shot(Rig(-0.2, 0.7), Rig(0.2, 0.8))

    def around(self, yaw, front, until=lambda at, film: False):
        viewer = Viewer()
        viewer.yaw = yaw
        film = film_camera.FilmCamera(viewer)
        film.play(self.SHOT, TOWER, False, 0.0, front, True)
        yaws, at = [yaw], 0.0
        while film.shows_round and not until(at, film):
            at += 1 / RATE
            film.step(None, 0.0, at)
            yaws.append(viewer.yaw)
            self.assertGreater(viewer.eye(), 0.0)
        return viewer, film, yaws, at

    def test_it_goes_once_around_calmly_and_ends_before_the_front(self):
        for yaw, front in ((0.0, 0.5), (3.7, -1.0), (0.7, 0.71), (-2.0, 2.0)):
            viewer, film, yaws, at = self.around(yaw, front)
            goes = [math.remainder(b - a, math.tau) for a, b in zip(yaws, yaws[1:])]
            turned = sum(goes)
            self.assertGreater(abs(turned), math.tau - 0.25)     # the shot goes on
            self.assertLess(abs(turned), 1.5 * math.tau)
            speeds = [math.degrees(way) * RATE for way in goes]
            self.assertLess(max(map(abs, speeds)), 32.0)
            self.assertLess(max(abs(b - a) for a, b in zip(speeds, speeds[1:])), 1.2)
            self.assertAlmostEqual(math.remainder(film.side - front, math.tau), 0.0)
            for step in range(3 * RATE):        # it goes on into its shot
                film.step(None, 0.0, at + step / RATE)
            self.assertTrue(film.there)
            self.assertAlmostEqual(math.remainder(viewer.yaw - front + 0.2, math.tau), 0.0, 2)

    def test_one_movement_goes_over_into_the_next(self):
        """The user: "make as smooth as possible transitions for movements and camera"."""
        for name in ("Blown up", "From the middle outwards", "Felled like a tree"):
            viewer = Viewer()
            film = film_camera.FilmCamera(viewer)
            film.play(film_shots.EFFECTS[name], TOWER, False, 0.0, 1.2, True)
            begins, at, moves, views = None, 0.0, True, []
            while moves:
                at += 1 / RATE
                if begins is None and film.there:
                    begins = at
                flies = begins is not None and at < begins + 6.0
                moves = film.step(Flight(6.0) if flies else None, at - (begins or at), at)
                views.append((viewer.yaw, viewer.pitch, math.log(viewer.zoom)))
            for axis in range(3):
                speeds = [math.remainder(b[axis] - a[axis], math.tau) * RATE
                          for a, b in zip(views, views[1:])]
                jerks = [abs(b - a) for a, b in zip(speeds, speeds[6:])]     # within 0.1 s
                hardest = max(range(len(jerks)), key=jerks.__getitem__)
                self.assertLess(jerks[hardest], 0.13, (name, axis, hardest / RATE, begins))

    def test_it_flies_through_what_is_open_from_above_without_a_stop(self):
        """The user: "these buildings have things inside to show too"."""
        inside = test_inside_flight.room(1.5, 1.2, 4.0, wall=0.0)
        for name, around in (("Blown up", True), ("Into it and through it", False)):
            for home, front in ((0.0, 0.5), (3.7, -1.0), (-2.0, 3.1)):
                viewer = Viewer()
                viewer.yaw = home
                film = film_camera.FilmCamera(viewer)
                film.play(ALL[name], TOWER._replace(room=inside), not around, 0.0, front, around)
                at, moves, eyes, yaws = 0.0, True, [], []
                while moves:
                    at += 1 / RATE
                    moves = film.step(None, 0.0, at)
                    if not film._next and film._shot is not None and not film._shot.inside:
                        film.go_home()
                    axes = film_camera._axes(viewer.yaw, viewer.pitch)[2]
                    eyes.append([a + viewer.away() * b for a, b in zip(viewer.center, axes)])
                    yaws.append(viewer.yaw)
                    self.assertLess(at, 90.0)
                self.assertLess(min(math.hypot(eye[0], eye[2]) for eye in eyes), 2.0)
                turns = [math.remainder(b - a, math.tau) * RATE for a, b in zip(yaws, yaws[1:])]
                fast = max(range(len(turns)), key=lambda at: abs(turns[at]))
                self.assertLess(abs(turns[fast]), 1.1, (name, home, fast / RATE))
                jerks = [abs(b - a) for a, b in zip(turns, turns[6:])]
                hard = max(range(len(jerks)), key=jerks.__getitem__)
                self.assertLess(jerks[hard], 0.25, (name, home, hard / RATE))
                self.assertAlmostEqual(math.remainder(viewer.yaw - home, math.tau), 0.0)

    def test_out_of_the_model_it_goes_over_into_the_effect_without_a_swing_or_a_pause(self):
        """The user: "make sure its doent have some kind of pauses"."""
        inside = test_inside_flight.room(1.5, 1.2, 4.0, wall=0.0)
        for name in ("Blown up", "Collapsing into a heap", "Felled like a tree"):
            viewer = Viewer()
            film = film_camera.FilmCamera(viewer)
            film.play(ALL[name], TOWER._replace(room=inside), False, 0.0, 0.5, True)
            at, out, places = 0.0, None, []
            while out is None or at < out + 2.5:
                at += 1 / RATE
                film.step(None, 0.0, at)
                if film._next:
                    continue
                if out is None:
                    out, begins = at, None
                if film.there and begins is None:
                    begins = at
                axes = film_camera._axes(viewer.yaw, viewer.pitch)
                eye = [a + viewer.away() * b for a, b in zip(viewer.center, axes[2])]
                places.append([sum((m - b) * c for m, b, c in zip((0, 3, 1), eye, way))
                               for way in axes])
            self.assertLess(begins - out, 0.7, name)
            for axis in (0, 1):         # the middle of the model in the picture
                own = [place[axis] / place[2] for place in places]
                steps = [b - a for a, b in zip(own, own[1:])]
                self.assertLess(max(map(abs, steps)) * RATE, 0.5, (name, axis))
                back = -math.copysign(1.0, own[-1] - own[0])
                self.assertLess(sum(max(0.0, back * step) for step in steps), 0.01, (name, axis))

    def test_a_key_or_click_goes_on_at_once(self):
        def touched(at, film):
            if at > 3.0:
                film.viewer._last_input = at
            return False
        viewer, film, _yaws, at = self.around(0.0, 1.0, touched)
        self.assertLess(at, 3.1)
        for step in range(3 * RATE):
            film.step(None, 0.0, at + step / RATE)
        self.assertTrue(film.there)
        self.assertAlmostEqual(math.remainder(viewer.yaw - 0.8, math.tau), 0.0, 2)

    def test_the_view_of_the_user_comes_back(self):
        viewer, film, _yaws, at = self.around(0.4, 2.0)
        film.go_home()
        while film.step(None, 0.0, at):
            at += 1 / RATE
        self.assertAlmostEqual(math.remainder(viewer.yaw - 0.4, math.tau), 0.0)


class RidingTests(unittest.TestCase):
    def test_with_a_real_shelling_it_never_turns_sharply_nor_jumps(self):
        shot = film_shots.EFFECTS[disassembly.SHELLED]
        for yaw in (0.0, 0.7, 3.0, -2.5):
            viewer = Viewer()
            viewer.yaw = yaw
            film = film_camera.FilmCamera(viewer)
            film.play(shot, TOWER, False, 0.0)
            boxes = [Box((-2, 0, -2), (2, 4, 2)), Box((-2, 4, -2), (2, 7, 2))]
            flight = disassembly.Disassembly(
                boxes, TOWER.box, [[0], [1]], frozenset(), disassembly.SHELLED,
                toward=(math.sin(film.side), math.cos(film.side)))
            starts, ways, moves, frame = shot.comes + 0.2, [], True, 0
            while moves and frame < 60 * RATE:
                frame += 1
                at = frame / RATE - starts
                plays = 0.0 <= at < flight.seconds
                moves = film.step(flight if plays else None, max(0.0, at), frame / RATE)
                ways.append(film_camera._axes(viewer.yaw, viewer.pitch)[2])
            turns = [math.degrees(math.dist(a, b)) * RATE for a, b in zip(ways, ways[1:])]
            fast = max(range(len(turns)), key=turns.__getitem__)
            self.assertLess(turns[fast], 60.0, (yaw, fast / RATE - starts))
            self.assertFalse(moves)

    def test_it_waits_beside_the_gun_and_does_not_go_back_there(self):
        viewer = Viewer()
        film = film_camera.FilmCamera(viewer)
        shot = next(shot for shot in ALL.values() if shot.rides)
        aways, places = [], (0.0, 3.0, 0.0)
        for at in play(film, shot, TOWER, seconds=8.0, waits=shot.comes + 0.5):
            aways.append((at, abs(viewer.seen(places)[2])))
        gun = [away for at, away in aways if abs(at - shot.comes - 0.4) < 0.1]
        self.assertGreater(min(gun), 90.0)
        self.assertLess(max(away for at, away in aways if at > shot.comes + 8.4), 60.0)


class FilmCameraTests(unittest.TestCase):
    def filmed(self, shot, stage=TOWER, at=6.5, viewer=None, **how):
        """The viewer and its film camera at the second *at* of *shot*."""
        viewer = viewer or Viewer()
        film = film_camera.FilmCamera(viewer)
        for now in play(film, shot, stage, seconds=20.0, **how):
            if now >= at:
                return viewer, film

    def test_it_stands_low_and_looks_at_the_model(self):
        for flat in (False, True):
            viewer, _film = self.filmed(Shot(Rig(0.0, 1.0), Rig(0.0, 1.0)), viewer=Viewer(flat))
            across, up, far = viewer.seen((0.0, 3.0, 1.0))      # the middle of the box
            self.assertAlmostEqual(across, 0.0)
            self.assertAlmostEqual(up, 0.0)
            self.assertLess(viewer.pitch, 0.0)
            self.assertAlmostEqual(viewer.eye(), film_camera.EYES * 7.0)
            self.assertGreater(far, 8.0)

    def test_a_deep_foundation_does_not_fill_the_picture(self):
        deep = film_camera.Stage(Box((-2, -20, -2), (2, 7, 2)), 0.0, (
            Box((-2, -20, -2), (2, -1.5, 2)), Box((-2, -20, -2), (2, 7, 2))))
        seen = deep.over_ground()
        self.assertAlmostEqual(seen.box.low[1], -film_camera.DEEP * 7.0)
        self.assertEqual((len(seen.boxes), seen.box.high), (1, deep.box.high))
        self.assertEqual(TOWER.over_ground().box, TOWER.box)

    def test_what_is_flat_is_seen_from_above(self):
        viewer, _film = self.filmed(Shot(Rig(0.0, 1.0), Rig(0.0, 1.0)), MARKET)
        self.assertGreater(viewer.pitch, 0.15)
        self.assertLess(viewer.pitch, 0.38)

    def test_all_of_the_model_stays_in_the_picture(self):
        for zoom in (0.3, 1.2, 20.0):           # however near the user is
            for stage in (TOWER, MARKET):
                for shot in (Shot(Rig(-0.6, 1.0), Rig(0.9, 0.5)), Shot(Rig(), Rig(math.tau, 1.0))):
                    viewer = Viewer(zoom=zoom)
                    most = 0.0
                    for at in play(film_camera.FilmCamera(viewer), shot, stage, seconds=6.0):
                        if shot.comes <= at <= 7.0:
                            most = max(most, *(abs(side) for corner in stage.corners()
                                               for side in viewer.seen([a + b for a, b in zip(
                                                   corner, stage.box.middle)])[:2]))
                    self.assertLess(most, film_camera.FILLS + 0.02)
                    self.assertGreater(most, film_camera.FILLS - 0.15)

    def test_an_open_model_fills_the_picture_with_its_pieces_not_with_the_box_around_them(self):
        ball = [Box(*(tuple(round(4.0 * at + 5.0 * high, 3) + half for at, high in zip(
            film_camera._axes(around, up)[2], (0.0, 1.0, 0.0))) for half in (-0.2, 0.2)))
                for around in (0.0, 1.0, 2.0, 3.0, 4.0, 5.0) for up in (-1.2, -0.6, 0.0, 0.6, 1.2)]
        around = Box.of([end for box in ball for end in (box.low, box.high)])
        far = []
        for boxes in (tuple(ball), ()):
            stage = film_camera.Stage(around, 0.0, boxes)
            viewer, _film = self.filmed(Shot(Rig(), Rig()), stage)
            seen = [viewer.seen(corner) for box in ball for corner in product(*zip(box.low, box.high))]
            self.assertLess(max(abs(side) for one in seen for side in one[:2]),
                            film_camera.FILLS + 0.04)
            far.append(viewer.away())
        self.assertLess(far[0], 0.85 * far[1])

    def test_it_looks_up_from_the_foot_to_the_top(self):
        viewer, _film = self.filmed(Shot(Rig(looks=-1.0), Rig(looks=1.0)), at=2.9, waits=3.0)
        self.assertAlmostEqual(viewer.seen((0.0, 0.0, 1.0))[1], 0.0)
        viewer, _film = self.filmed(Shot(Rig(looks=1.0), Rig(looks=1.0)))
        self.assertAlmostEqual(viewer.seen((0.0, 7.0, 1.0))[1], 0.0)

    def test_it_stands_straight_before_the_nearest_side(self):
        shot = film_shots.ALONE["Straight from the front"]
        for yaw, side in ((0.65 + math.pi, math.pi), (1.2, 0.5 * math.pi), (-0.2, 0.0)):
            viewer, _film = self.filmed(shot, viewer=Viewer(yaw=yaw), alone=True)
            self.assertAlmostEqual(viewer.yaw, side)

    def test_it_waits_at_the_beginning_until_the_pieces_fly(self):
        film = film_camera.FilmCamera(viewer := Viewer())
        film.play(Shot(STILL, Rig()), TOWER, now=0.0)
        self.assertFalse(film.there)
        for frame in range(1, 4 * RATE):
            film.step(None, 0.0, frame / RATE)
        self.assertTrue(film.there)
        self.assertAlmostEqual(viewer.yaw, 0.65 + math.pi + STILL.around)
        self.assertAlmostEqual(film.side, 0.65 + math.pi + 0.5 * STILL.around)

    def test_whoever_moves_the_camera_has_it(self):
        def turn(viewer):
            viewer.yaw += 0.1

        def zoom(viewer):
            viewer.zoom, viewer._has_interacted = viewer.zoom * 1.12, True

        def drag(viewer):
            viewer.drag, viewer._dragging = (5, 5, 3), True

        for takes in (turn, zoom, drag):
            viewer, film = self.filmed(Shot(STILL, STILL), at=3.0)
            takes(viewer)
            left = viewer.view()
            self.assertFalse(film.step(Flight(20.0), 2.1, 3.1))
            self.assertFalse(film.step(None, 0.0, 9.0))
            self.assertEqual(viewer.view(), left)
            self.assertTrue(film.there)         # what waited for it need not wait any longer

    def test_a_click_does_not_take_it(self):
        viewer, film = self.filmed(Shot(STILL, STILL), at=3.0)
        viewer.drag, viewer._dragging = (5, 5, 1), False
        self.assertTrue(film.step(Flight(20.0), 2.1, 3.1))

    def test_a_window_of_another_size_does_not_take_it(self):
        viewer, film = self.filmed(Shot(STILL, STILL), at=3.0)
        viewer.zoom = viewer._base_zoom = 0.9           # the model framed anew
        self.assertTrue(film.step(Flight(20.0), 2.1, 3.1))
        film.go_home()
        for frame in range(1, 4 * RATE):
            film.step(None, 0.0, 3.1 + frame / RATE)
        self.assertEqual((viewer.yaw, viewer.pitch, viewer.zoom), (0.65 + math.pi, 0.38, 0.9))

    def test_an_open_model_may_close_meanwhile(self):
        viewer = Viewer()
        film = film_camera.FilmCamera(viewer)
        film.play(Shot(Rig(), Rig()), TOWER, now=0.0)
        for frame in range(1, 3 * RATE):
            if frame <= RATE:               # exploded_tool._frame_camera does this
                viewer.radius -= 0.5 / RATE
                viewer.center[1] -= 1.0 / RATE
                viewer.pan[0] -= 90.0 / RATE
            film.step(None, 0.0, frame / RATE)
        for side in viewer.seen((0.0, 3.0, 1.0))[:2]:
            self.assertAlmostEqual(side, 0.0)
        film.leave()
        self.assertAlmostEqual(viewer.pan[0], -60.0)
        self.assertAlmostEqual(viewer.pan[1], -20.0)

    def test_the_bump_of_the_picture_stays_out_of_it(self):
        viewer, film = self.filmed(Shot(STILL, STILL), at=3.0)
        viewer.pan[1] += 7.0
        film.go_home()
        for frame in range(1, 4 * RATE):
            film.step(None, 0.0, 3.0 + frame / RATE)
        self.assertAlmostEqual(viewer.pan[1], -13.0)

    def test_a_show_that_is_broken_off_ends_it(self):
        viewer, film = self.filmed(Shot(STILL, STILL), at=3.0)
        moves = [film.step(None, 0.0, 3.0 + frame / RATE) for frame in range(1, 4 * RATE)]
        self.assertEqual(moves.index(False) // RATE, 3)     # it stands a moment, then goes home
        self.assertEqual(viewer.view()[:3], Viewer().view()[:3])

    def test_the_next_shot_begins_where_the_last_one_is(self):
        viewer, film = self.filmed(Shot(Rig(), Rig(math.tau, 1.0)), at=15.0)
        left = viewer.view()
        film.play(Shot(STILL, STILL), TOWER, now=15.0)
        film.step(Flight(9.0), 0.0, 15.0 + 1.0 / RATE)
        for now, then in zip(viewer.view()[1:], left[1:]):
            self.assertAlmostEqual(now, then, delta=1.0)     # it still has its speed
        self.assertAlmostEqual(math.remainder(viewer.yaw - left[0], math.tau), 0.0, places=1)
        for frame in range(1, 14 * RATE):
            film.step(None, 0.0, 15.0 + frame / RATE)
        self.assertEqual(viewer.view()[:3], Viewer().view()[:3])

    def test_it_gives_the_view_back_at_once_when_somebody_wants_to_know_it(self):
        viewer, film = self.filmed(Shot(STILL, STILL), at=3.0)
        film.leave()
        self.assertEqual(viewer.view()[:3], Viewer().view()[:3])
        self.assertAlmostEqual(viewer.pan[0], 30.0)
        self.assertFalse(film.step(None, 0.0, 3.1))
        film.leave()

    def test_the_turntable_goes_first(self):
        viewer = Viewer()
        viewer.exploded.turntable.on = True
        film = film_camera.FilmCamera(viewer)
        film.play(Shot(STILL, STILL), TOWER, now=0.0)
        self.assertFalse(film.step(None, 0.0, 1.0))
        self.assertTrue(film.there)
        self.assertIsNone(film.away)

    def test_a_hand_that_holds_it_sways_a_little(self):
        still, held = ([self.filmed(Shot(STILL, STILL, sways), at=0.5 * at)[0].pan[1]
                        for at in range(4, 20)] for sways in (0.0, 1.0))
        self.assertAlmostEqual(min(still), max(still))
        high = film_camera.SWAYS * Viewer.HEIGHT
        self.assertGreater(max(held) - min(held), high)
        self.assertLess(max(abs(way - still[0]) for way in held), 2.0 * high)


if __name__ == "__main__":
    unittest.main()
