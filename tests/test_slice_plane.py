"""The slicing plane: where it lies, what it leaves out, and its control."""
import os
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import burn_edge  # noqa: E402
import gl_slice  # noqa: E402
import hologram  # noqa: E402
import live_ground  # noqa: E402
import slice_plane  # noqa: E402
import slice_tool  # noqa: E402
from slice_hole import Hole, HoleCut  # noqa: E402
from slice_plane import ABOVE, FACING, FRONT, SIDE, Cut  # noqa: E402

LOW, HIGH = (-2.0, 0.0, -4.0), (2.0, 10.0, 4.0)


class PlaneTests(unittest.TestCase):
    def test_a_quarter_from_above_takes_the_highest_quarter(self):
        plane = Cut(amount=0.25).shape(LOW, HIGH)
        self.assertAlmostEqual(plane.left((0.0, 7.5, 0.0)), 0.0)
        self.assertLess(plane.left((0.0, 8.0, 0.0)), 0.0)
        self.assertGreater(plane.left((0.0, 7.0, 0.0)), 0.0)

    def test_nothing_is_cut_at_the_sliders_start_and_all_at_its_end(self):
        self.assertIsNone(Cut(amount=0.0).shape(LOW, HIGH))
        whole = Cut(amount=1.0).shape(LOW, HIGH)
        self.assertLess(whole.left((0.0, 0.1, 0.0)), 0.0)

    def test_a_standing_cut_opens_the_side_that_faces_the_camera(self):
        for x, away in ((0.6, 1.0), (-0.6, -1.0)):
            self.assertEqual(Cut().turned(SIDE, (x, 0.0, 0.8)).away[0], away)
        self.assertEqual(Cut().turned(FRONT, (0.6, 0.0, -0.8)).away[2], -1.0)
        self.assertEqual(Cut().turned(FACING, (0.6, 0.0, -0.8)).away, (0.6, 0.0, -0.8))
        self.assertEqual(Cut().turned(ABOVE, (0.0, -1.0, 0.0)).away[1], 1.0)

    def test_the_other_side_has_the_same_plane(self):
        cut = Cut(amount=0.3)
        one, other = cut.shape(LOW, HIGH), cut.flipped().shape(LOW, HIGH)
        for a, b in zip(one, other):
            self.assertAlmostEqual(a, -b)

    def test_its_outline_goes_once_around(self):
        lines = Cut(amount=0.5).shape(LOW, HIGH).outline(LOW, HIGH)
        self.assertEqual(len(lines), 4)
        self.assertTrue(all(before[1] == after[0] for before, after in zip(lines, lines[1:])))
        length = sum(sum((x - y) ** 2 for x, y in zip(a, b)) ** 0.5 for a, b in lines)
        self.assertAlmostEqual(length, 24.0)

    def test_lines_end_at_the_plane(self):
        plane = Cut(amount=0.5).shape(LOW, HIGH)
        rest = slice_plane.rest_of(plane, [((0, 0, 0), (0, 10, 0)), ((0, 6, 0), (0, 9, 0)),
                                           ((0, 9, 0), (0, 1, 0)), ((0, 1, 0), (0, 2, 0))])
        self.assertEqual([(a[1], b[1]) for a, b in rest], [(0, 5.0), (5.0, 1), (1, 2)])

    def test_a_box_ends_at_the_plane_or_is_gone(self):
        plane = Cut(amount=0.5).shape(LOW, HIGH)
        self.assertIsNone(plane.box_left((0, 6, 0), (1, 9, 1)))
        self.assertEqual(plane.box_left((0, 4, 0), (1, 9, 1)),
                         ((0, 4, 0), (1, 5.0, 1)))
        self.assertEqual(plane.box_left((0, 1, 0), (1, 2, 1)),
                         ((0, 1, 0), (1, 2, 1)))

    def test_lamps_and_smoke_go_with_what_they_stand_on(self):
        plane = Cut(amount=0.5).shape(LOW, HIGH)
        high, low = slice_plane.without_cut(plane, [{"pos": (0, 8, 0)}, {"pos": (0, 2, 0)}])
        self.assertEqual((high.get("off"), low.get("off")), (True, None))
        carry = slice_plane.carrying(plane, None)
        self.assertIsNone(carry({}, (0, 8, 0)))
        self.assertEqual(carry({}, (0, 2, 0)), (0.0, 0.0, 0.0))
        lifted = slice_plane.carrying(plane, lambda _record, _point: (0.0, 5.0, 0.0))
        self.assertIsNone(lifted({}, (0, 2, 0)))


class HoleTests(unittest.TestCase):
    HOLE = Hole((0.0, 5.0, 0.0), 2.0)

    def test_the_slider_makes_it_as_large_as_the_model(self):
        self.assertIsNone(HoleCut((0, 0, 0), 0.0).shape(LOW, HIGH))
        self.assertAlmostEqual(HoleCut((0, 0, 0), 1.0).shape(LOW, HIGH).radius, 180 ** 0.5)

    def test_flip_shows_what_is_in_it_alone(self):
        self.assertLess(self.HOLE.left((0.0, 6.0, 0.0)), 0.0)
        cut = HoleCut((0.0, 5.0, 0.0), 0.5).flipped()
        self.assertGreater(cut.shape(LOW, HIGH).left((0.0, 6.0, 0.0)), 0.0)
        self.assertFalse(cut.flipped().only)

    def test_a_line_through_it_is_left_at_both_ends(self):
        line = [((0.0, 0.0, 0.0), (0.0, 10.0, 0.0))]
        ends = [(round(a[1], 6), round(b[1], 6))
                for a, b in slice_plane.rest_of(self.HOLE, line)]
        self.assertEqual(ends, [(0, 3), (7, 10)])
        inside = slice_plane.rest_of(self.HOLE._replace(only=True), line)
        self.assertEqual([(round(a[1], 6), round(b[1], 6)) for a, b in inside], [(3, 7)])
        beside = [((5.0, 0.0, 0.0), (5.0, 10.0, 0.0))]
        self.assertEqual(slice_plane.rest_of(self.HOLE, beside), beside)

    def test_only_a_box_inside_it_is_gone(self):
        self.assertIsNone(self.HOLE.box_left((-1, 4, -1), (1, 6, 1)))
        self.assertEqual(self.HOLE.box_left((-1, 4, -1), (1, 9, 1)), ((-1, 4, -1), (1, 9, 1)))
        only = self.HOLE._replace(only=True)
        self.assertIsNone(only.box_left((3, 4, 0), (4, 6, 1)))
        self.assertEqual(only.box_left((0, 0, 0), (9, 9, 9)), ((0, 3, 0), (2, 7, 2)))

    def test_the_card_gets_it_as_a_ball_and_not_as_a_plane(self):
        sent = {}
        gl = SimpleNamespace(glUniform4f=lambda place, *values: sent.update({place: values}),
                             glUniform4fv=lambda place, _count, values:
                             sent.update({place: tuple(values)}))
        names = {name: name for name in live_ground.UNIFORMS}
        cut = gl_slice.Slice(gl)
        cut.follow(self.HOLE._replace(only=True))
        with cut.cutting():         # no clip distance: this gl has no glEnable
            cut.bind(names)
        self.assertEqual(sent, {"u_slice": gl_slice.NOTHING_CUT, "u_floor": (0.0,) * 4,
                                "u_hole": (0.0, 5.0, 0.0, -2.0),
                                "u_burn": gl_slice.NO_FIRE, "u_loose": (0.0,) * 96,
                                "u_scan": hologram.NONE.front, "u_scan_way": hologram.NONE.way,
                                "u_scan_look": hologram.NONE.look})
        fire = burn_edge.Burn.of(10.0, 2.0)
        cut.follow(self.HOLE._replace(burn=fire))
        cut.bind(names)
        self.assertEqual(sent["u_burn"], (*fire, cut.exposure))
        self.assertTrue(cut.burns)
        cut.follow(None)
        cut.bind(names)
        self.assertEqual(sent["u_hole"], gl_slice.NO_HOLE)


class BurningTests(unittest.TestCase):
    def test_it_opens_from_almost_nothing_to_its_whole_size(self):
        shares = [burn_edge.opened(burn_edge.SECONDS * step / 10) for step in range(12)]
        self.assertEqual(shares, sorted(shares))
        self.assertGreater(shares[0], 0.0)
        self.assertEqual(shares[-2:], [1.0, 1.0])

    def test_a_small_hole_keeps_its_shape(self):
        for radius in (0.01, 0.5, 5.0):
            fire = burn_edge.Burn.of(10.0, radius)
            self.assertLess(fire.ragged, radius)
            self.assertLessEqual(fire.charred, radius)

    def test_the_wall_chars_before_it_opens_and_never_grows_back(self):
        hole = HoleCut((0, 0, 0), 0.5, burns=True)
        steps = [hole.shape(LOW, HIGH, burn_edge.opened(burn_edge.SECONDS * step / 40))
                 for step in range(41)]
        self.assertGreater(steps[0].burn.charred, 5 * steps[0].radius)
        for before, after in zip(steps, steps[1:]):
            for wave in (-1.0, 0.0, 1.0):       # the edge there: as large as the hole gets
                self.assertGreaterEqual(after.radius - wave * after.burn.ragged,
                                        before.radius - wave * before.burn.ragged)

    def test_the_embers_cool_once_the_flames_are_out(self):
        out = burn_edge.SECONDS + 1.0
        glows = [burn_edge.glow(seconds, out, 10.0, 0.0)
                 for seconds in (0.0, burn_edge.SECONDS, out, out + burn_edge.COOLING, 99.0)]
        self.assertEqual([glow.light for glow in glows], [0.0, 1.0, 0.0, 0.0, 0.0])
        self.assertEqual(glows[1].heat, 1.0)
        self.assertGreater(glows[2].heat, burn_edge.DULL)
        self.assertAlmostEqual(glows[3].heat, burn_edge.DULL)
        self.assertEqual(glows[3], glows[4])        # nothing left to draw again

    def test_only_a_burning_hole_has_fire(self):
        self.assertIsNone(HoleCut((0, 0, 0), 0.5).shape(LOW, HIGH).burn)
        whole = HoleCut((0, 0, 0), 0.5, burns=True).shape(LOW, HIGH)
        half = HoleCut((0, 0, 0), 0.5, burns=True).shape(LOW, HIGH, 0.5)
        self.assertIsNotNone(whole.burn)
        self.assertAlmostEqual(half.radius * 2, whole.radius)


class PlacingTests(unittest.TestCase):
    def setUp(self):
        self.said, self.point = [], (1.0, 2.0, 3.0)
        test = self

        class Renderer:
            picked_point = property(lambda _self: test.point)

            def pick_uncut(self, _viewer, _x, _y):
                return None if test.point is None else 4

        viewer = SimpleNamespace(
            show_slice=SimpleNamespace(get=lambda: True), explosion=None, _gl=Renderer(),
            model=SimpleNamespace(),
            whole_extent=lambda: (LOW, HIGH, 0, 0), _flash_hint=self.said.append,
            _schedule_drag_render=lambda: None, toward_camera=lambda: (0.0, 0.0, 1.0),
            canvas=SimpleNamespace(winfo_width=lambda: 100, winfo_height=lambda: 100,
                                   configure=lambda cursor: None))
        self.tool = slice_tool.SliceTool(viewer)
        self.tool.frame = object()
        self.tool.slider = SimpleNamespace(get=lambda: 0.0, configure=lambda value: None)

    @staticmethod
    def click(state=0):
        return SimpleNamespace(x=5, y=5, state=state)

    def test_the_first_click_places_it_and_the_next_ones_choose_parts_again(self):
        self.assertFalse(self.tool.clicked(self.click()))       # a plane: not its business
        self.tool.turn(slice_tool.HOLE)
        self.assertEqual(self.tool.cut.centre, (1.0, 2.0, 3.0))
        self.point = (0.0, 1.0, 0.0)
        self.assertTrue(self.tool.clicked(self.click()))
        self.assertEqual(self.tool.cut.centre, (0.0, 1.0, 0.0))
        self.assertTrue(self.tool.clicked(self.click(), again=True))    # a double click
        self.assertFalse(self.tool.clicked(self.click()))
        self.point = (0.0, 2.0, 0.0)
        self.assertTrue(self.tool.clicked(self.click(slice_tool.CTRL)))
        self.assertEqual(self.tool.cut.centre, (0.0, 2.0, 0.0))

    def test_a_click_beside_the_model_says_so_and_waits_for_the_next(self):
        self.tool.turn(slice_tool.HOLE)
        before, self.point = self.tool.cut, None
        self.assertTrue(self.tool.clicked(self.click()))
        self.assertEqual((self.tool.cut, self.said[-1]), (before, slice_tool.MISSED))
        self.point = (0.0, 1.0, 0.0)
        self.assertTrue(self.tool.clicked(self.click()))

    def test_fire_keeps_the_place_of_the_round_hole_and_draws_until_it_is_open(self):
        drawn = []
        self.tool.viewer._schedule_drag_render = lambda: drawn.append(1)
        self.tool.turn(slice_tool.HOLE)
        centre = self.tool.cut.centre
        self.point = (0.0, 1.0, 0.0)
        self.tool.turn(slice_tool.BURNING)
        self.assertEqual((self.tool.cut.centre, self.tool.cut.burns), (centre, True))
        self.tool.before_frame()
        small = self.tool.shape().radius
        del drawn[:]
        self.tool.after_frame()
        self.assertEqual(drawn, [1])
        self.tool._lit -= slice_tool.COLD
        self.tool.before_frame()
        self.tool.after_frame()
        self.assertEqual(drawn, [1])
        self.assertGreater(self.tool.shape().radius, small)
        self.tool.turn(slice_tool.HOLE)
        self.assertFalse(self.tool.cut.burns)

    def test_the_next_view_burns_on_and_gets_nothing_back_that_burned(self):
        self.tool.turn(slice_tool.BURNING)
        self.tool._lit = 5.0
        self.tool._loose = self.tool.cut, ("the crane",)
        chosen = SimpleNamespace(get=lambda: slice_tool.BURNING, set=lambda name: None)
        self.tool.directions = chosen
        state, old = self.tool.state(), self.tool
        self.setUp()
        self.tool.directions = chosen
        self.tool.shown = lambda: None
        self.tool.viewer.show_slice.set = lambda on: None
        self.tool.restore(state)
        self.assertIsNot(self.tool, old)
        self.assertEqual((self.tool.cut, self.tool._lit, self.tool._loose),
                         (old.cut, 5.0, (old.cut, ("the crane",))))

    def test_another_direction_makes_it_a_plane_again(self):
        self.tool.turn(slice_tool.HOLE)
        self.tool.turn(FRONT)
        self.assertEqual(self.tool.cut, Cut((0.0, 0.0, 1.0), slice_tool.FIRST_AMOUNT))
        self.assertFalse(self.tool.clicked(self.click()))


class CardTests(unittest.TestCase):
    def test_the_card_cuts_only_while_meshes_are_drawn_and_there_is_a_plane(self):
        calls = []
        gl = SimpleNamespace(glEnable=lambda what: calls.append(("on", what)),
                             glDisable=lambda what: calls.append(("off", what)))
        cut = gl_slice.Slice(gl)
        with cut.cutting():
            self.assertEqual(calls, [])
        self.assertTrue(cut.follow((0.0, -1.0, 0.0, 5.0)))
        self.assertFalse(cut.follow((0.0, -1.0, 0.0, 5.0)))
        clip = gl_slice.GL_CLIP_DISTANCE0 + live_ground.SLICE_CLIP
        with cut.cutting():
            self.assertEqual(calls, [("on", clip)])
        self.assertEqual(calls[-1], ("off", clip))

    def test_what_sinks_into_the_ground_is_cut_there_with_or_without_a_slice(self):
        on, sent = set(), {}
        cut = gl_slice.Slice(SimpleNamespace(
            glEnable=on.add, glDisable=on.remove,
            glUniform4f=lambda place, *values: sent.update({place: values}),
            glUniform4fv=lambda *_any: None))
        names = {name: name for name in live_ground.UNIFORMS}
        slices, floor = (gl_slice.GL_CLIP_DISTANCE0 + clip
                         for clip in (live_ground.SLICE_CLIP, live_ground.FLOOR_CLIP))
        self.assertFalse(cut.cuts)
        cut.floor = 0.0                 # a height as any other
        self.assertTrue(cut.cuts)
        cut.bind(names)
        self.assertEqual(sent["u_floor"], (0.0, 1.0, 0.0, 0.0))
        for shape, clips in ((None, {floor}), ((0.0, -1.0, 0.0, 5.0), {slices, floor})):
            cut.follow(shape)
            with cut.cutting():
                self.assertEqual(on, clips)
            self.assertEqual(on, set())
        with cut.whole(names):
            self.assertEqual(sent["u_floor"][1], 0.0)
        self.assertEqual((cut.floor, sent["u_floor"][1]), (0.0, 1.0))

    def test_every_cut_of_the_card_has_a_place_of_its_own(self):
        clips = live_ground.SLICE_CLIP, live_ground.FLOOR_CLIP
        self.assertEqual(sorted({0, 1, 2, 3, *live_ground.STORY_CLIPS, *clips}),
                         list(range(8)))                # every card has at least eight
        for clip in clips:
            self.assertIn(f"gl_ClipDistance[{clip}] =", live_ground.GLSL)


class ToolTests(unittest.TestCase):
    def test_off_it_cuts_nothing_and_on_it_follows_the_open_model(self):
        shown = [False]
        viewer = SimpleNamespace(show_slice=SimpleNamespace(get=lambda: shown[0]),
                                 explosion=None, whole_extent=lambda: (LOW, HIGH, 0, 0))
        tool = slice_tool.SliceTool(viewer)
        tool.frame = object()
        self.assertEqual((tool.shape(), tool.outline(), tool.state()), (None, (), None))
        shown[0] = True
        self.assertAlmostEqual(tool.shape()[3], 5.0)
        box = SimpleNamespace(low=LOW, high=(2.0, 30.0, 4.0))
        viewer.explosion = SimpleNamespace(boxes=lambda: [box])
        self.assertAlmostEqual(tool.shape()[3], 15.0)


if __name__ == "__main__":
    unittest.main()
