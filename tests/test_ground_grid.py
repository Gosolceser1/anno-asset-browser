"""The ground grid: what the user chose of it, where its lines are, and that the model hides
them."""
import ctypes
import math
import os
import random
import sys
import tkinter as tk
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import exploded_tool  # noqa: E402
import gl_ground_grid  # noqa: E402
import gl_hdr  # noqa: E402
import gl_viewer  # noqa: E402
import ground_grid  # noqa: E402
import ifo_markers  # noqa: E402
import mesh_viewer  # noqa: E402
import viewer_menu  # noqa: E402
from anno_rda_gui import THEMES  # noqa: E402
from ground_grid import CLEAR, OFF, QUIET, STEPS, Choice, Floor, Ground  # noqa: E402
from studio_lighting import StudioSettings  # noqa: E402

BACKGROUNDS = {name: tuple(int(theme["bg"][at:at + 2], 16) / 255 for at in (1, 3, 5))
               for name, theme in THEMES.items()}
SQUARE = ((-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0))


def corner(x, z):
    """One as the games write it: what is 0 is left out."""
    return "<Position>" + "".join(f"<{name}>{value}</{name}>" for name, value in (
        ("xf", x), ("zf", z)) if value) + "</Position>"


def plot_in(*outlines):
    """The plot of an .ifo file that has these BuildBlockers."""
    blockers = "".join("<BuildBlocker>" + "".join(corner(*point) for point in outline)
                       + "</BuildBlocker>" for outline in outlines)
    return ground_grid.plot_of(ifo_markers.parse_ifo(f"<Info>{blockers}</Info>"))


def seen_by(size=(320, 200), parallel=False, **camera):
    """The two matrices of a viewer's *camera* in a picture of *size*."""
    viewer = SimpleNamespace(**{
        "center": [0.0, 1.0, 0.0], "radius": 5.0, "yaw": 0.6, "pitch": 0.5, "zoom": 1.0,
        "pan": [0.0, 0.0], "perspective": SimpleNamespace(get=lambda: not parallel), **camera})
    window = SimpleNamespace(gl=SimpleNamespace(client_size=lambda: size))
    return gl_viewer.GLMeshRenderer._camera(window, viewer)[:2]


def pixel_of(point, proj, view, size):
    """Where a camera shows *point*, from the lower left corner; None behind the camera."""
    for matrix in (view, proj):
        point = [sum(matrix[row + 4 * k] * value for k, value in enumerate((*point, 1.0)[:4]))
                 for row in range(4)]
    if point[3] <= 1e-6:
        return None
    return [(point[axis] / point[3] + 1.0) / 2.0 * size[axis] for axis in (0, 1)]


class ChoiceTests(unittest.TestCase):
    def test_it_is_kept_in_the_settings_of_the_app(self):
        settings = {}
        first = Choice(settings)
        self.assertEqual((first.look, first.plot), (QUIET, True))
        first.choose(CLEAR, False)
        again = Choice(settings)
        self.assertEqual((again.look, again.plot), (CLEAR, False))

    def test_settings_that_make_no_sense_are_not_used(self):
        for look, plot in ((None, None), ("Loud", "no"), (["Off"], 0)):
            with self.subTest(look=look, plot=plot):
                choice = Choice({"ground_grid": look, "ground_plot": plot})
                self.assertEqual((choice.look, choice.plot), (QUIET, True))

    def test_its_key_brings_back_what_was_seen_last(self):
        choice = Choice({"ground_grid": CLEAR})
        self.assertEqual(choice.switched(), OFF)
        choice.choose(OFF, True)
        self.assertEqual(choice.switched(), CLEAR)
        self.assertEqual(Choice({"ground_grid": OFF}).switched(), QUIET)


class StrengthTests(unittest.TestCase):
    def _floor(self, background, **changed):
        proj, view = seen_by()
        ground = Ground(**{"look": QUIET, "middle": (0, 0, 0), "radius": 5.0,
                           "plot": (SQUARE,), **changed})
        return ground.floor(background, proj, view, (320, 200))

    def test_lines_stand_out_alike_in_every_theme(self):
        for theme, background in BACKGROUNDS.items():
            for look, steps in STEPS.items():
                floor = self._floor(background, look=look)
                for name, wanted in steps._asdict().items():
                    line = self._mixed(background, floor.color, getattr(floor, name))
                    with self.subTest(theme=theme, look=look, line=name):
                        self.assertAlmostEqual(abs(self._light(line) - self._light(background)),
                                               wanted, delta=0.7)

    def test_the_shade_darkens_no_more_than_there_is_light(self):
        for theme, background in BACKGROUNDS.items():
            floor, light = self._floor(background), self._light(background)
            shaded = self._light([value * (1.0 - floor.shade) for value in background])
            with self.subTest(theme=theme):
                self.assertAlmostEqual(light - shaded, min(ground_grid.SHADE, light / 2),
                                       delta=0.7)

    def test_taken_apart_the_lines_step_back_and_the_plot_goes(self):
        closed, half, opened = (self._floor(BACKGROUNDS["dark"], opened=share)
                                for share in (0.0, 0.5, 1.0))
        self.assertAlmostEqual(opened.tile, closed.tile * ground_grid.APART)
        self.assertTrue(opened.tile < half.tile < closed.tile)
        self.assertAlmostEqual(half.plot, closed.plot / 2)
        self.assertEqual((opened.plot, opened.shade, opened.outlines), (0.0, 0.0, ()))
        self.assertEqual(opened.start, closed.start)        # the lines do not jump

    def test_a_model_that_flies_in_brings_its_shade(self):
        closed, building = self._floor((0.5,) * 3), self._floor((0.5,) * 3, there=0.25)
        self.assertAlmostEqual(building.shade, closed.shade / 4)
        self.assertEqual(building.plot, closed.plot)

    def test_without_its_marks_the_plot_still_sets_the_tiles(self):
        odd = tuple((x + 0.5, z) for x, z in SQUARE)
        floor = self._floor(BACKGROUNDS["dark"], plot=(odd,), marked=False)
        self.assertEqual((floor.start, floor.plot, floor.shade, floor.outlines),
                         ((-1.5, -2.0), 0.0, 0.0, ()))
        self.assertEqual(self._floor(BACKGROUNDS["dark"], plot=()).start, (0.0, 0.0))

    def test_it_reaches_around_the_model_and_its_plot(self):
        for radius, plot, reach in ((5.0, (SQUARE,), 14.0), (0.5, (), 3.0),
                                    (0.5, (((0, 0), (8, 0), (0, 6)),), 12.0)):
            with self.subTest(radius=radius, plot=plot):
                floor = self._floor(BACKGROUNDS["dark"], radius=radius, plot=plot)
                self.assertAlmostEqual(floor.reach, reach)

    def test_from_below_it_is_faint(self):
        for parallel in (False, True):
            above, below = (Ground(QUIET, (0, 0, 0), 5.0).floor(
                (0.1,) * 3, *seen_by(pitch=pitch, parallel=parallel), (320, 200))
                for pitch in (0.5, -0.5))
            with self.subTest(parallel=parallel):
                self.assertAlmostEqual(below.tile, above.tile * ground_grid.FROM_BELOW)

    @staticmethod
    def _mixed(color, other, share):
        return [a + (b - a) * share for a, b in zip(color, other)]

    @staticmethod
    def _light(color):
        return ground_grid.lightness(sum(
            value * part for value, part in zip(color, ground_grid.RED_GREEN_BLUE)))


class PlaceTests(unittest.TestCase):
    def test_every_pixel_finds_its_place_on_the_ground(self):
        dice, size = random.Random(5), (320, 200)
        checked = 0
        for number in range(400):
            radius, level = dice.uniform(0.2, 60.0), dice.uniform(-3.0, 3.0)
            proj, view = seen_by(
                size, parallel=bool(number % 2), radius=radius, yaw=dice.uniform(-4, 4),
                pitch=dice.uniform(-1.5, 1.5), zoom=dice.uniform(0.2, 5.0),
                center=[dice.uniform(-40, 40) for _axis in range(3)],
                pan=[dice.uniform(-90, 90) for _axis in range(2)])
            x, z = dice.uniform(-50, 50), dice.uniform(-50, 50)
            pixel = pixel_of((x, level, z), proj, view, size)
            if pixel is None:
                continue
            rows = ground_grid.pixel_to_ground(proj, view, size, level)
            found = [sum(a * b for a, b in zip(row, (*pixel, 1.0))) for row in rows]
            self.assertGreater(found[2], 0.0)
            self.assertLess(math.dist((x, z), [value / found[2] for value in found[:2]]), 1e-6)
            checked += 1
        self.assertGreater(checked, 250)

    def test_from_its_side_there_is_no_ground(self):
        for parallel, height in ((True, 1.0), (False, 0.0)):
            proj, view = seen_by(pitch=0.0, parallel=parallel, center=[0.0, height, 0.0])
            self.assertIsNone(ground_grid.pixel_to_ground(proj, view, (320, 200), 0.0))


class PlotTests(unittest.TestCase):
    """The BuildBlockers of the .ifo files, which both games write alike."""

    def test_anno_1800(self):
        # 3rd_party_05_kontor_v2: the building, and the quay that it stands on.
        house, quay = (((3, 4), (3, -4), (-3, -4), (-3, 4)),
                       ((10, 2), (10, -2), (-10, -2), (-10, 2)))
        self.assertEqual(plot_in(house, quay), (house, quay))

    def test_anno_117(self):
        # barley_field_ground_tri02_v1: half a tile field, cut from corner to corner.
        half = ((0, 0), (2, 0), (0, 2))
        self.assertEqual(plot_in(half), (half,))

    def test_corners_that_are_none_are_left_out(self):
        self.assertEqual(plot_in(((0, 0), (1, 0), (2, 0), (2, 2), (2, 2), (0, 2), (0, 0))),
                         (((0, 0), (2, 0), (2, 2), (0, 2)),))
        self.assertEqual(plot_in(((0, 0), (1, 0), (2, 0))), ())     # no ground at all

    def test_only_what_takes_ground_is_the_plot(self):
        markers = {"outlines": [{"kind": "FeedbackBlocker", "points": list(SQUARE)}]}
        for nothing in (None, {}, markers):
            self.assertEqual(ground_grid.plot_of(nothing), ())

    def test_one_with_too_many_corners_is_reported_and_left_out(self):
        round_one = [(math.cos(turn / 10), math.sin(turn / 10)) for turn in range(63)]
        with mock.patch.object(ground_grid.debug_tools, "log") as said:
            self.assertEqual(plot_in(round_one), ())
        said.assert_called_once()

    def test_all_outlines_are_closed(self):
        self.assertEqual(ground_grid.closed((((0, 0), (2, 0), (0, 2)),)), [
            (0, 0, 1.0), (2, 0, 0.0), (0, 2, 0.0), (0, 0, 0.0), (0.0, 0.0, 1.0)])
        self.assertEqual(ground_grid.closed(()), [])


class ViewerTests(unittest.TestCase):
    """What the viewer says of the ground, and its menu and key."""

    def _viewer(self, look=QUIET, explosion=None):
        return SimpleNamespace(
            ground_grid=Choice({"ground_grid": look}), explosion=explosion, ground_height=0.5,
            plot=(SQUARE,), screen_scale=1.5, show_overlays=SimpleNamespace(get=lambda: False),
            exploded=SimpleNamespace(laid_out=lambda: ([1.0, 2.0, 3.0], 4.0)))

    def test_the_ground_of_a_frame(self):
        self.assertIsNone(ground_grid.of(self._viewer(OFF)))
        self.assertEqual(ground_grid.of(self._viewer(CLEAR)), Ground(
            CLEAR, (1.0, 2.0, 3.0), 4.0, level=0.5, plot=(SQUARE,), width=1.5))
        half = SimpleNamespace(amount=0.4, opens_to=0.8, flight=None)
        self.assertEqual(ground_grid.of(self._viewer(explosion=half)).opened, 0.5)
        flying = SimpleNamespace(amount=0.0, opens_to=1.0, flight="in", faded=[1.0, 1.0, 0.0, 1.0])
        ground = ground_grid.of(self._viewer(explosion=flying))
        self.assertEqual((ground.opened, ground.there), (0.0, 0.25))

    def test_it_reaches_under_a_model_that_is_taken_apart(self):
        tool = object.__new__(exploded_tool.ExplodedTool)
        tool.viewer = SimpleNamespace(scene_center=(9.0, 9.0, 9.0), scene_radius=9.0)
        tool._laid_out = None
        self.assertEqual(tool.laid_out(), ((9.0, 9.0, 9.0), 9.0))
        tool._laid_out = exploded_tool._reaching(
            ((0.0, 1.0, 0.0), 2.0), (-4.0, 0.0, -1.0), (2.0, 3.0, 1.0))
        self.assertEqual(tool.laid_out(), ([-1.0, 2.5, 0.0], 5.0))

    def test_its_menu(self):
        try:
            root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(str(exc))
        self.addCleanup(root.destroy)
        root.withdraw()
        for plot in (True, False):
            viewer = mock.Mock(selected_material=None, hidden_materials=set(), colors={})
            viewer.grid_look, viewer.show_plot = tk.StringVar(root, QUIET), tk.BooleanVar(root)
            menu = tk.Menu(root, tearoff=False)
            viewer_menu.fill_view(menu, viewer, levels=(), plays=False, markers=False,
                                  plot=plot, ground=False, apart=False, paint=lambda _menu: None)
            grid = menu.nametowidget(menu.entrycget("Ground grid", "menu"))
            labels = [grid.entrycget(at, "label") for at in range(grid.index("end") + 1)
                      if grid.type(at) != "separator"]
            self.assertEqual(labels, [OFF, QUIET, CLEAR] + ["Building plot"] * plot)
            for label in labels:
                viewer._on_grid.reset_mock()
                grid.invoke(label)
                viewer._on_grid.assert_called_once_with()
            self.assertEqual((viewer.grid_look.get(), viewer.show_plot.get()), (CLEAR, plot))

    def test_its_key(self):
        viewer = object.__new__(mesh_viewer.MeshViewer)
        look = ["unread"]
        viewer.ground_grid, viewer.render = Choice(), mock.Mock()
        viewer.grid_look = SimpleNamespace(get=lambda: look[0], set=lambda value: look.append(
            look.pop() and value))
        viewer.show_plot = SimpleNamespace(get=lambda: True)
        viewer._numpad_key = lambda _key, ctrl: False
        for wanted in (OFF, QUIET, OFF):
            viewer._key(SimpleNamespace(keysym="g", state=0))
            self.assertEqual((look, viewer.ground_grid.look), ([wanted], wanted))
        self.assertEqual(viewer.render.call_count, 3)


class DrawnTests(unittest.TestCase):
    """Draws real pictures and reads their pixels."""

    SIZE = 256
    TILE = 24           # pixels
    BLACK, GREY = (0.0,) * 3, (0.5,) * 3

    @classmethod
    def setUpClass(cls):
        try:
            cls.root = tk.Tk()
        except tk.TclError as exc:
            raise unittest.SkipTest(str(exc)) from exc
        cls.addClassCleanup(cls.root.destroy)
        canvas = tk.Canvas(cls.root, width=cls.SIZE, height=cls.SIZE, highlightthickness=0)
        canvas.pack()
        cls.root.update()
        try:
            cls.renderer = gl_viewer.GLMeshRenderer(canvas)
        except gl_viewer.GLUnavailable as exc:
            raise unittest.SkipTest(str(exc)) from exc
        cls.addClassCleanup(cls.renderer.destroy)

    def _flat(self, pixels=TILE, **changed):
        """The ground from straight above, so many *pixels* a tile: the model's origin is in
        the middle of the picture, and a line of the grid in the middle of its pixels."""
        half = (self.SIZE / 2 + 0.5) / pixels
        return Floor(((1 / pixels, 0.0, -half), (0.0, 1 / pixels, -half), (0.0, 0.0, 1.0)),
                     middle=(0.0, 0.0), reach=1e6, width=1.0, color=(1.0,) * 3, tile=0.2,
                     fifth=0.5, plot=0.8, shade=0.0, start=(0.0, 0.0), outlines=(),
                     axes=False)._replace(**changed)

    def _target(self):
        target = gl_hdr.HdrTarget(self.renderer)
        self.addCleanup(target.destroy)
        self.assertTrue(target.ensure(self.SIZE, self.SIZE))
        self.renderer.gl.glViewport(0, 0, self.SIZE, self.SIZE)
        return target

    def _read(self, fbo):
        """What the frame *fbo* shows at (x, y), its red, green and blue."""
        gl, size = self.renderer.gl, self.SIZE
        data = (ctypes.c_float * (size * size * 3))()
        gl.glBindFramebuffer(0x8D40, fbo)
        gl.glReadBuffer(0x8CE0 if fbo else 0x0405)
        gl.glReadPixels(0, 0, size, size, 0x1907, 0x1406, data)
        gl.glBindFramebuffer(0x8D40, 0)
        self.assertEqual(gl.glGetError(), 0)
        return lambda x, y: tuple(data[3 * (y * size + x):3 * (y * size + x) + 3])

    def _ground(self, floor, background=BLACK):
        """The ground alone. *at*: its red at a place on the ground."""
        shown = self._target()
        shown.begin()
        ground = gl_ground_grid.GroundPass(self.renderer)
        self.addCleanup(ground.destroy)
        ground.draw(background, floor)
        pixel = self._read(shown.frame.fbo)
        tile = 1 / floor.from_pixel[0][0]
        return lambda x, z: pixel(round(self.SIZE / 2 + x * tile),
                                  round(self.SIZE / 2 + z * tile))[0]

    def test_a_line_is_where_a_tile_begins_and_each_fifth_is_stronger(self):
        at = self._ground(self._flat())
        for x in (-4, -3, -2, -1, 1, 2, 3, 4):
            self.assertAlmostEqual(at(x, 0.5), 0.2, delta=0.01)
        for x in (-5, 0, 5):
            self.assertGreater(at(x, 0.5), 0.35)
            self.assertAlmostEqual(at(0.5, x), at(x, 0.5), delta=0.01)
        for x in (-4.5, -0.25, 0.5, 3.75):
            self.assertEqual(at(x, 0.5), 0.0)

    def test_the_tiles_begin_with_the_plot(self):
        at = self._ground(self._flat(start=(0.5, 0.0)))
        self.assertAlmostEqual(at(1.5, 0.5), 0.2, delta=0.01)
        self.assertEqual(at(1.0, 0.5), 0.0)
        self.assertGreater(at(0.5, 0.5), at(1.5, 0.5))

    def test_lines_that_come_close_leave_the_picture_to_each_fifth(self):
        at = self._ground(self._flat(4))
        self.assertEqual({at(x, 2.5) for x in range(-30, 30) if x % 5}, {0.0})
        self.assertGreater(at(5, 2.5), 0.1)
        self.assertGreater(at(25, 2.5), at(5, 2.5))

    def test_lines_are_as_wide_as_the_screen_is_scaled(self):
        thin, wide = (self._ground(self._flat(48, width=width)) for width in (1.0, 2.0))
        beside = 1.0 + 1 / 48                       # the next pixel
        self.assertEqual(thin(beside, 0.5), 0.0)
        self.assertAlmostEqual(wide(beside, 0.5), wide(1, 0.5) / 2, delta=0.01)
        # And they come too close as early: 24 pixels at twice the scale are like 12.
        close, wide = self._ground(self._flat(12)), self._ground(self._flat(24, width=2.0))
        self.assertTrue(0.02 < close(1, 0.5) < 0.1)
        self.assertAlmostEqual(wide(1, 0.5), close(1, 0.5), delta=0.01)

    def test_it_fades_out_before_it_ends(self):
        at = self._ground(self._flat(reach=5.0))
        strengths = [at(x, 0.5) for x in (1, 2, 3, 4)]
        self.assertEqual(strengths, sorted(strengths, reverse=True))
        self.assertAlmostEqual(strengths[0], 0.2, delta=0.01)
        self.assertLess(strengths[3], 0.04)
        self.assertEqual(at(5, 0.5), 0.0)

    def _outlined(self, *outlines, background=BLACK, **changed):
        """The plot, and next to nothing of the lines."""
        return self._ground(self._flat(16, outlines=outlines, tile=0.0, fifth=1e-6, **changed),
                            background)

    def test_the_plot_is_marked_most_of_all_at_its_corners(self):
        at = self._outlined(SQUARE)
        for x, z in SQUARE:
            self.assertAlmostEqual(at(x, z), 0.8, delta=0.01)
        self.assertAlmostEqual(at(2, 0), 0.8 * 0.45, delta=0.01)
        self.assertLess(max(at(0, 0), at(3, 0), at(2.5, 2)), 1e-4)

    def test_what_lies_inside_the_plot_is_no_edge_of_it(self):
        house, quay = (((3, 4), (3, -4), (-3, -4), (-3, 4)),
                       ((7, 2), (7, -2), (-7, -2), (-7, 2)))
        for outlines in ((house, quay), (quay, house)):
            at = self._outlined(*outlines)
            self.assertLess(max(at(3, 0), at(0, 2)), 1e-4)
            self.assertGreater(min(at(3, 3), at(5, 2), at(7, 0)), 0.3)
        self.assertGreater(self._outlined(quay, quay)(5, 2), 0.3)     # the same one twice

    def test_the_foot_of_the_model_is_shaded(self):
        at = self._outlined(SQUARE, shade=0.4, plot=0.0, background=self.GREY)
        self.assertAlmostEqual(at(0, 0), 0.3, delta=0.01)
        self.assertAlmostEqual(at(4, 0), 0.5, delta=0.01)
        self.assertTrue(at(1.5, 0) < at(2.0, 0) < at(2.5, 0))

    def test_the_axes_of_the_model_are_shown_with_its_markers(self):
        floor = self._flat(start=(0.5, 0.5))
        for shown in (False, True):
            at = self._ground(floor._replace(axes=shown))
            for value, wanted in ((at(1.0, 0), 0.62), (at(0, 1.0), 0.36)):
                self.assertAlmostEqual(value, wanted * shown, delta=0.01)

    def _frame(self, body):
        """A light buffer that holds what *body* writes to ``scene``."""
        gl, target = self.renderer.gl, self._target()
        program = self.renderer._build_program(
            gl_hdr.COMPOSITE_VERTEX_SHADER, f"\n#version 330 core\nout vec4 scene;\n"
            f"void main() {{ float x = gl_FragCoord.x; {body} }}\n", "test frame")
        self.addCleanup(gl.glDeleteProgram, program)
        target.begin()
        gl.glDisable(0x0B71)
        gl.glDisable(0x0BE2)
        gl.glUseProgram(program)
        gl.glBindVertexArray(target.vao)
        gl.glDrawArrays(4, 0, 3)
        return target

    def test_the_model_its_glass_and_its_smoke_hide_the_lines(self):
        # From the left: no model, a wall, something that covers half of what is behind it.
        frame = self._frame("scene = x < 80.0 ? vec4(0.0) : x < 170.0 ? vec4(vec3(0.2), 1.0)"
                            " : vec4(vec3(0.1), 0.5);")
        line = self.SIZE // 2 + self.TILE       # the row of pixels that one goes along
        for light in (0, 1, 2):         # a studio's, Anno 117's and Anno 1800's
            pictures = []
            for floor in (None, self._flat()):
                shown = self._target()
                shown.begin()
                frame.composite(shown.frame.fbo, self.GREY, light, (1.0, 1.0, 1.0), ground=floor)
                pictures.append(self._read(shown.frame.fbo))
            (free, wall, half), (lined, lined_wall, lined_half) = (
                [picture(x, line)[0] for x in (40, 125, 200)] for picture in pictures)
            with self.subTest(light=light):
                self.assertAlmostEqual(free, 0.5, delta=0.01)
                self.assertAlmostEqual(lined, 0.6, delta=0.01)      # 0.2 of the way to white
                self.assertEqual(lined_wall, wall)
                self.assertAlmostEqual(lined_half - half, 0.05, delta=0.02)
                self.assertEqual(*(picture(40, line + 5) for picture in pictures))

    def _picture(self, ground, pitch=0.6, **frame):
        """The window after a whole frame that shows no more than the ground."""
        renderer = self.renderer
        viewer = SimpleNamespace(
            center=(0.0, 0.0, 0.0), radius=5.0, yaw=0.7, pitch=pitch, zoom=1.0, pan=[0.0, 0.0],
            perspective=SimpleNamespace(get=lambda: True), hidden_materials=(),
            selected_material=None)
        renderer.model, renderer.background = SimpleNamespace(), BACKGROUNDS["dark"]
        renderer.ground = ground
        read = []
        with mock.patch.object(renderer.gl, "swap", lambda: read.append(self._read(0))):
            renderer.render(viewer, **frame)
        return [read[0](x, y)[1] for x in range(0, self.SIZE, 3) for y in range(0, self.SIZE, 5)]

    def test_every_kind_of_frame_shows_the_same_ground(self):
        ground = Ground(CLEAR, (0.0, 0.0, 0.0), 5.0, plot=(SQUARE,))
        wanted = self._picture(ground)
        self.assertGreater(max(wanted) - min(wanted), 0.15)
        self.addCleanup(setattr, self.renderer, "edge_smoothing", True)
        for name, smooth, frame in (("no smoothing", False, {}),
                                    ("wireframe", True, {"wireframe": True})):
            self.renderer.edge_smoothing = smooth
            with self.subTest(name):
                self.assertLess(max(abs(a - b) for a, b in zip(
                    wanted, self._picture(ground, **frame))), 0.012)

    def test_there_is_no_ground_above_the_horizon(self):
        seen = self._picture(Ground(CLEAR, (0.0, 0.0, 0.0), 50.0), pitch=0.1)
        rows = [seen[row::len(range(0, self.SIZE, 5))] for row in range(len(range(0, self.SIZE, 5)))]
        lined = [max(row) - min(row) > 0.01 for row in rows]
        horizon = self.SIZE / 2 * (1.0 + math.tan(0.1) / math.tan(math.radians(22.5)))
        self.assertTrue(any(lined[:int(horizon / 5)]))
        self.assertFalse(any(lined[math.ceil(horizon / 5):]))

    def test_without_the_grid_there_is_only_the_background(self):
        for frame in ({}, {"wireframe": True}):
            self.assertLess(max(abs(value - BACKGROUNDS["dark"][1])
                                for value in self._picture(None, **frame)), 0.005)

    def test_it_lies_on_the_picture_of_a_studio(self):
        settings = StudioSettings(opacity=1.0, blur=0.0)
        plain, lined = (self._picture(ground, world="forest", settings=settings) for ground in (
            None, Ground(CLEAR, (0.0, 0.0, 0.0), 5.0)))
        darker = sum(b < 0.8 * a for a, b in zip(plain, lined))
        same = sum(abs(a - b) < 0.01 for a, b in zip(plain, lined))
        self.assertGreater(darker, 40)
        self.assertGreater(same, len(plain) // 2)


if __name__ == "__main__":
    unittest.main()
