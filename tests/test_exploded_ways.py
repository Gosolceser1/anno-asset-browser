"""The directions around, every way, spiral, rows, floor plans and laid out."""
import math
import os
import random
import sys
import unittest
from itertools import product
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import gl_viewer  # noqa: E402
from exploded_labels import on_screen  # noqa: E402
from exploded_layout import (  # noqa: E402
    AROUND, DIAGONAL, DIRECTIONS, EVERY_WAY, FLOOR_PLANS, LAID_OUT, LAYERS, LENGTHWAYS,
    SIDEWAYS, SPIRAL, Box, box_around, spread, travel)
from exploded_motion import Explosion  # noqa: E402
from exploded_tool import FILLS, FILLS_ACROSS, ExplodedTool  # noqa: E402
from mesh_viewer import camera_distance  # noqa: E402
from model_parts import Split  # noqa: E402
from small_things import Things  # noqa: E402

# A house of three floors on its yard, with a shed on that.
FLOORS = [Box((0, 0, 0), (10, 3, 8)), Box((0, 3, 0), (10, 6, 8)), Box((-1, 6, -1), (11, 9, 9))]
YARD, SHED = Box((-5, -0.1, -5), (20, 0, 15)), Box((14, 0, 2), (16, 2, 4))
CROSS = [Box((0, 0, 0), (2, 2, 2)), Box((2, 0, 0), (4, 2, 2)), Box((-2, 0, 0), (0, 2, 2)),
         Box((0, 0, 2), (2, 2, 4)), Box((0, 2, 0), (2, 4, 2)), Box((0, -2, 0), (2, 0, 2))]


def house():
    return Split([0], [[0, 1, 2], [3], [4]], [*FLOORS, YARD, SHED], [])


def overlapping(boxes):
    return [(a, b) for b in range(len(boxes)) for a in range(b) if all(
        low < end - 1e-6 and start < high - 1e-6 for low, high, start, end in zip(
            boxes[a].low, boxes[a].high, boxes[b].low, boxes[b].high))]


def opened(direction, split=None):
    explosion = Explosion(split or house(), direction)
    explosion.open_to(1.0, at_once=True)
    return explosion


class WayTests(unittest.TestCase):
    def test_nothing_overlaps_once_open(self):
        for direction in DIRECTIONS:
            with self.subTest(direction):
                self.assertEqual(overlapping(opened(direction).boxes()), [])

    def test_around_stays_level_and_every_way_goes_down_too(self):
        level, ball = (spread(CROSS, way).offsets for way in (AROUND, EVERY_WAY))
        self.assertEqual([way[1] for way in level[1:4]], [0.0] * 3)
        self.assertGreater(level[1][0], 0.0)
        self.assertLess(level[2][0], 0.0)
        self.assertLess(ball[5][1], 0.0)
        self.assertGreater(ball[4][1], 0.0)

    def test_the_spiral_turns_and_rises(self):
        posts = [Box((0, at, 0), (4, at + 1, 4)) for at in range(6)]
        placed = [box.at(way) for box, way in zip(posts, spread(posts, SPIRAL).offsets)]
        self.assertEqual(placed[0], posts[0])
        self.assertEqual([box.low[1] for box in placed], sorted(box.low[1] for box in placed))
        turns = [math.atan2(box.middle[2] - 2, box.middle[0] - 2) for box in placed[1:]]
        self.assertGreater(len({round(turn, 2) for turn in turns}), 3)

    def test_lengthways_is_across_sideways_and_diagonal_goes_up_too(self):
        def axes(direction):
            return {axis for way in spread(CROSS, direction).offsets
                    for axis in range(3) if abs(way[axis]) > 1e-9}
        side, long = axes(SIDEWAYS), axes(LENGTHWAYS)
        self.assertEqual(side | long, {0, 2})
        self.assertEqual((len(side), len(long)), (1, 1))
        self.assertEqual(axes(DIAGONAL), {0, 1})


def by_steps(box, way, placed, gap):
    """``travel`` written plainly: on past all it touches, until it touches nothing."""
    slack, length = 1e-6 * (1.0 + gap), 0.0
    while True:
        here = box.at(tuple(length * value for value in way))
        touches = [other for other in placed if all(
            low < far + gap - slack and high > near - gap + slack for low, high, near, far
            in zip(here.low, here.high, other.low, other.high))]
        if not touches:
            return length
        length = max(min(((far + gap - low) if value > 0 else (near - gap - high)) / value
                         for value, low, high, near, far in zip(
                             way, box.low, box.high, other.low, other.high) if value)
                     for other in touches)


class TravelTests(unittest.TestCase):
    def test_the_quick_search_finds_the_same_place_as_step_by_step(self):
        slant = math.sqrt(0.5)
        ways = [(1.0, 0.0, 0.0), (-1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, -1.0, 0.0),
                (0.0, 0.0, 1.0), (0.0, 0.0, -1.0), (slant, slant, 0.0), (0.0, slant, -slant),
                (0.48, 0.6, 0.64)]
        rows = moved = 0
        for seed in range(60):
            rnd = random.Random(seed)
            whole = seed % 2        # corners on whole numbers: many boxes just touch

            def box():
                low = [rnd.uniform(0, 20) for _axis in range(3)]
                size = [rnd.uniform(0.1, 9) for _axis in range(3)]
                if whole:
                    low, size = [float(int(at)) for at in low], [1.0 + int(at) for at in size]
                return Box(tuple(low), tuple(a + b for a, b in zip(low, size)))

            placed, mover = [box() for _number in range(rnd.randint(1, 40))], box()
            for way in ways:
                for gap in (0.0, 0.5):
                    with self.subTest(seed=seed, way=way, gap=gap):
                        length = travel(mover, way, placed, gap)
                        self.assertAlmostEqual(length, by_steps(mover, way, placed, gap), 9)
                        rows, moved = rows + 1, moved + (length > 0.0)
        self.assertGreater(moved, rows // 4)


class BesideTests(unittest.TestCase):
    def test_the_upper_floors_stand_on_the_ground_beside_all_of_the_model(self):
        plans = opened(FLOOR_PLANS)
        boxes, home = plans.boxes(), box_around(plans.split.boxes)
        self.assertEqual([boxes[0], boxes[3], boxes[4]], [FLOORS[0], YARD, SHED])
        for floor in boxes[1:3]:
            self.assertAlmostEqual(floor.low[1], 0.0)
            self.assertGreater(floor.low[0], home.high[0])
        self.assertEqual([len(own) for own in plans.way.group.units][0], 3)
        self.assertEqual(plans.opens_to, 1.0)

    def test_floors_and_steps_go_to_the_right_in_the_picture(self):
        for yaw in (0.3, 1.4, 3.0, -1.4):
            for direction in (FLOOR_PLANS, DIAGONAL):
                with self.subTest((yaw, direction)):
                    explosion = opened(LAYERS)
                    explosion.turn_to(direction, yaw)
                    explosion.open_to(1.0, at_once=True)
                    now = 1.0
                    for _frame in range(40):
                        explosion.step(now)
                        now += 0.04
                    boxes = explosion.boxes()
                    self.assertEqual(overlapping(boxes), [])
                    low, high = (boxes[number].middle for number in (0, 2))
                    across = ((high[0] - low[0]) * math.cos(yaw)
                              - (high[2] - low[2]) * math.sin(yaw))
                    self.assertGreater(across, 1.0)

    def test_the_next_view_keeps_the_row_where_it_was_though_the_camera_turned(self):
        def tool(yaw, explosion=None):
            viewer = mock.Mock(explosion=explosion, _destroyed=False, _gl_failed=False,
                               _gl=None, yaw=yaw,
                               model=mock.Mock(particle_effects=None, anno_lights=None))
            viewer.bones_now.return_value = None
            made = ExplodedTool(viewer)
            made.control = made.frame = mock.Mock()
            return made
        first = tool(0.3, Explosion(house()))
        first.turn(FLOOR_PLANS)
        there = first.viewer.explosion.plans[FLOOR_PLANS].inside
        first.viewer.yaw = 2.0                          # turned, then another LOD
        second = tool(2.0)
        with mock.patch("exploded_tool.parts_worker.Search.find",
                        return_value=[mock.Mock(), mock.Mock(), mock.Mock(), {}]) as find:
            second.restore(first.state())
            second._worker.join(20)
        self.assertIs(second._found[0], find.return_value[0])
        self.assertEqual(find.call_args.args[2:4], (FLOOR_PLANS, 0.3))
        self.assertEqual(Explosion(house(), FLOOR_PLANS, yaw=0.3).way.inside, there)
        self.assertNotEqual(Explosion(house(), FLOOR_PLANS, yaw=2.0).way.inside, there)

    def test_in_rows_a_piece_has_room_for_the_rocks_that_go_with_it(self):
        walls = [Box((x, 0, 0), (x + 3, 3, 9)) for x in range(0, 24, 3)]
        far_rock, flag = Box((14, 0, 2), (17, 2, 5)), Box((4, -6, 4), (5, 2, 5))
        split = Split([0], [[number] for number in range(len(walls))], walls, [],
                      things=Things([], len(walls), hosts=[0, 1], boxes=[far_rock, flag]))
        rows, alone = opened(LAID_OUT, split), opened(LAID_OUT, Split(
            [0], split.parts, walls, []))
        rock = rows.thing_box(len(walls))
        self.assertEqual(overlapping([*rows.boxes(), rock]), [])
        # Its hanging flag does not lift the wall off the ground.
        self.assertEqual([box.low[1] for box in rows.boxes()],
                         [box.low[1] for box in alone.boxes()])

    def test_a_model_without_floors_is_laid_out_instead(self):
        flat = Split([0], [[0], [1]], [Box((0, 0, 0), (4, 4, 4)), Box((5, 0, 0), (9, 4, 4))], [])
        self.assertFalse(opened(FLOOR_PLANS, flat).way.plans)

    def test_every_piece_is_laid_out_on_one_level_above_the_ground(self):
        boxes = opened(LAID_OUT).boxes()
        self.assertEqual(boxes[3], YARD)
        lows = {round(box.low[1], 6) for number, box in enumerate(boxes) if number != 3}
        self.assertEqual(len(lows), 1)
        self.assertGreater(lows.pop(), YARD.high[1])

    def test_what_is_only_ground_is_laid_out_too(self):
        flat = [Box((0, 0, 0), (9, 0.1, 9)), Box((0, 0.05, 0), (9, 0.15, 9))]
        self.assertEqual(overlapping(opened(LAID_OUT, Split([0], [[0], [1]], flat, [])).boxes()), [])

    def test_a_new_direction_is_worked_out_when_it_is_chosen_and_closes_again(self):
        explosion = opened(LAYERS)
        self.assertNotIn(SPIRAL, explosion.plans)
        now = 1.0
        for direction in DIRECTIONS:
            explosion.turn_to(direction)
            explosion.guides()
            explosion.named_boxes()
            for _frame in range(40):
                explosion.step(now)
                now += 0.04
            self.assertEqual(explosion.offsets, list(explosion.goal()))
        explosion.open_to(0.0)
        for _frame in range(80):
            explosion.step(now)
            now += 0.04
        self.assertFalse(any(map(any, explosion.offsets)))


class CameraTests(unittest.TestCase):
    """The open model stays in what the card and the names leave free of the picture."""
    WIDTH, HEIGHT = 1800, 820
    HALLS = [Box((x, 0, 0), (x + 5, 4, 40)) for x in range(0, 30, 5)]
    ROCK = Box((1, -3, 75), (5, 2, 80))         # it goes with the first hall

    def seen_by(self, direction, yaw, taken, amount=1.0):
        """The tool that has framed the halls, open by *amount*, *taken* pixels being left
        and right."""
        explosion = Explosion(Split(
            [0], [[k] for k in range(len(self.HALLS))], self.HALLS, [],
            things=Things([], len(self.HALLS), hosts=[0], boxes=[self.ROCK])),
            direction, yaw=yaw)
        explosion.open_to(amount, at_once=True)
        home = box_around([*self.HALLS, self.ROCK])
        radius = 0.5 * max(high - low for low, high in zip(home.low, home.high))
        viewer = SimpleNamespace(
            explosion=explosion, yaw=yaw, pitch=0.4, zoom=1.0, radius=radius, pan=[0.0, 0.0],
            center=list(home.middle), scene_center=list(home.middle), scene_radius=radius,
            _projection_bounds=None, perspective=mock.Mock(),
            framing_distance=lambda size: camera_distance(size, 1.0),
            canvas=mock.Mock(**{"winfo_width.return_value": self.WIDTH,
                                "winfo_height.return_value": self.HEIGHT}))
        with mock.patch.object(ExplodedTool, "__init__", lambda _self: None):
            tool = ExplodedTool()
        tool.viewer, tool._taken = viewer, lambda: taken
        tool.framed(True)
        return tool

    def test_no_corner_leaves_the_picture_or_goes_under_the_card(self):
        for taken in ((0, 0), (577, 130), (100, 600)):
            for direction, yaw in product(DIRECTIONS, (0.65, 1.4, -1.2)):
                with self.subTest((taken, direction, yaw)):
                    viewer = self.seen_by(direction, yaw, taken).viewer
                    projection, view, _size = gl_viewer.perspective_camera(
                        viewer, self.WIDTH, self.HEIGHT)
                    place = on_screen(projection, view, self.WIDTH, self.HEIGHT)
                    explosion = viewer.explosion
                    spots = [place(corner)
                             for box in (*explosion.boxes(), explosion.thing_box(len(self.HALLS)))
                             for corner in product(*zip(box.low, box.high))]
                    across, down = zip(*(spot[:2] for spot in spots))
                    self.assertGreaterEqual(min(across), taken[0])
                    self.assertLessEqual(max(across), self.WIDTH - taken[1])
                    self.assertGreaterEqual(min(down), 0)
                    self.assertLessEqual(max(down), self.HEIGHT)

    def test_it_stands_in_the_middle_of_what_is_free_and_fills_it(self):
        free = self.WIDTH - 577 - 130
        for direction, yaw in product(DIRECTIONS, (0.65, 1.4, -1.2)):
            with self.subTest((direction, yaw)):
                viewer = self.seen_by(direction, yaw, (577, 130)).viewer
                projection, view, _size = gl_viewer.perspective_camera(
                    viewer, self.WIDTH, self.HEIGHT)
                place = on_screen(projection, view, self.WIDTH, self.HEIGHT)
                across, up = zip(*(place(corner) for box in viewer.explosion.arranged_boxes()
                                   for corner in product(*zip(box.low, box.high))))
                self.assertAlmostEqual(min(across) - 577, free - (max(across) - 577), delta=1)
                self.assertAlmostEqual(min(up), self.HEIGHT - max(up), delta=1)
                self.assertAlmostEqual(1.0, max(
                    (max(across) - min(across)) / (free * FILLS_ACROSS),
                    (max(up) - min(up)) / (self.HEIGHT * FILLS)), 2)

    def test_the_picture_does_not_jump_as_the_opening_begins(self):
        for direction, yaw in product(DIRECTIONS, (1.4, 1.4 + math.pi)):
            with self.subTest((direction, yaw)):
                shift, grown, _aside = self.seen_by(direction, yaw, (0, 0), 1e-3)._framing
                self.assertLess(math.hypot(*shift), 0.2)
                self.assertAlmostEqual(grown, 1.0, 2)

    def test_depth_and_shadows_reach_the_rock_too(self):
        for direction in DIRECTIONS[1:]:        # in Layers it bursts off its wall
            with self.subTest(direction):
                viewer = self.seen_by(direction, 1.4, (0, 0)).viewer
                rock = viewer.explosion.thing_box(len(self.HALLS))
                for low, high, middle in zip(rock.low, rock.high, viewer.scene_center):
                    self.assertLessEqual(max(middle - low, high - middle),
                                         viewer.scene_radius + 1e-6)

    def test_the_ground_lies_under_all_that_is_laid_out(self):
        for direction in DIRECTIONS:
            with self.subTest(direction):
                tool = self.seen_by(direction, 1.4, (0, 0))
                middle, radius = tool.laid_out()
                for box in tool.viewer.explosion.arranged_boxes():
                    for low, high, at in zip(box.low, box.high, middle):
                        self.assertLessEqual(max(at - low, high - at), radius + 1e-6)

    def test_without_perspective_a_step_aside_moves_all_alike(self):
        tool = self.seen_by(SIDEWAYS, 1.4, (577, 130))
        self.assertGreater(tool._steps_aside(), 0.0)
        tool.viewer.perspective.get.return_value = False
        self.assertEqual(tool._steps_aside(), 0.0)


if __name__ == "__main__":
    unittest.main()
