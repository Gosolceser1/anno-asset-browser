"""The viewer's exploded view: parts, pieces, spacing, motion and drawing data."""
import math
import os
import sys
import time
import unittest
from collections import Counter
from array import array
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import exploded_hand  # noqa: E402
import clicked_facts  # noqa: E402
import cut_edges  # noqa: E402
import exploded_card  # noqa: E402
import exploded_labels  # noqa: E402
import exploded_room  # noqa: E402
import exploded_layers  # noqa: E402
import exploded_layout  # noqa: E402
import exploded_motion  # noqa: E402
import exploded_names  # noqa: E402
import exploded_tool  # noqa: E402
import floor_order  # noqa: E402
import gl_exploded  # noqa: E402
import gl_viewer  # noqa: E402
import live_ground  # noqa: E402
import mesh_viewer  # noqa: E402
import model_parts  # noqa: E402
import part_facts  # noqa: E402
import part_titles  # noqa: E402
import seen_surface  # noqa: E402
import shared_geometry  # noqa: E402
import story_cuts  # noqa: E402
from triangle_faces import Listed  # noqa: E402
from exploded_layout import (  # noqa: E402
    DIRECTIONS, FLOOR_PLANS, LAID_OUT, LAYERS, OUTWARD, SIDEWAYS, UPWARD,
    Box, above_ground, box_around, spread)
from exploded_motion import FADED, Explosion, Glide  # noqa: E402
from name_outline import Outline  # noqa: E402


def cube(low, high):
    """The twelve triangles' worth of corners of a box, joined at its corners."""
    (a, b, c), (d, e, f) = low, high
    corners = [(x, y, z) for x in (a, d) for y in (b, e) for z in (c, f)]
    faces = ((0, 1, 3), (0, 3, 2), (4, 6, 7), (4, 7, 5), (0, 4, 5), (0, 5, 1),
             (2, 3, 7), (2, 7, 6), (0, 2, 6), (0, 6, 4), (1, 5, 7), (1, 7, 3))
    return [tuple(corners[k] for k in face) for face in faces]


def model(*placed, **fields):
    """A model of ``(placement, material, cubes)`` runs."""
    triangles, runs = [], []
    for placement, material, cubes in placed:
        start = len(triangles)
        for low, high in cubes:
            triangles += [(points, None, material) for points in cube(low, high)]
        runs.append((start, len(triangles) - start, placement))
    return SimpleNamespace(**{"triangles": triangles, "part_runs": runs, "part_hosts": {},
                              "skin": None, "vertex_skin": [], "shared_runs": [], **fields})


HOUSE = [((0, 0, 0), (4, 3, 4)), ((0, 3.01, 0), (4, 5, 4.5)), ((4, 0, 1), (6, 2, 3)),
         ((1, 1, -0.1), (1.2, 1.2, 0.05))]     # walls, roof, porch, a lamp on the wall
YARD = [((3, 0, 3), (7, 1, 7))]


def deepest(boxes):
    """How far any two of *boxes* reach into each other."""
    return max((min(min(a, b) - max(c, d) for a, b, c, d in zip(
        one.high, two.high, one.low, two.low))
        for number, one in enumerate(boxes) for two in boxes[:number]), default=0.0)


class PartsTests(unittest.TestCase):
    def test_a_house_goes_into_its_large_pieces(self):
        split = model_parts.split(model((1, 7, HOUSE)))
        self.assertEqual(split.parts, [[0, 1, 2]])
        # The lamp goes with the wall it hangs on.
        self.assertEqual(set(split.piece_of[36:48]), {split.piece_of[0]})

    def test_what_hangs_on_a_joint_belongs_to_its_host(self):
        placed = ((1, 7, HOUSE), (2, 7, YARD))
        self.assertEqual(len(model_parts.split(model(*placed)).parts), 2)
        self.assertEqual(len(model_parts.split(model(*placed, part_hosts={2: 1})).parts), 1)

    def test_hosts_that_carry_each_other_end(self):
        split = model_parts.split(
            model((1, 7, HOUSE), (2, 7, YARD), part_hosts={1: 2, 2: 1}))
        self.assertIsNotNone(split)

    def test_a_small_part_goes_with_the_nearest_piece(self):
        pot = [((5, 0, 0.9), (5.1, 0.1, 1.0))]
        split = model_parts.split(model((1, 7, HOUSE), (2, 7, pot)))
        porch = split.piece_of[24]
        self.assertEqual(set(split.piece_of[48:]), {porch})
        self.assertEqual(split.piece_at((5, 0.05, 0.95)), porch)

    def test_a_flame_stands_on_the_part_that_carries_it(self):
        split = model_parts.split(model((1, 7, HOUSE), (2, 7, YARD)))
        self.assertEqual(split.piece_at((0, 0, 0), placement=2), split.parts[1][0])

    def test_posed_parts_are_found_where_their_joints_put_them(self):
        away = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 50.0, 0, 0, 1]
        one = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]
        made = model((1, 7, HOUSE), (2, 7, YARD), skin=object())
        made.vertex_skin = ([((0, 0, 0, 0), (1.0, 0.0, 0.0, 0.0))] * (48 * 3)
                            + [((1, 0, 0, 0), (1.0, 0.0, 0.0, 0.0))] * (12 * 3))
        split = model_parts.split(made, [one, away])
        self.assertEqual(split.boxes[split.piece_of[48]].low, (53.0, 0.0, 3.0))

    def test_no_triangles_no_parts(self):
        self.assertIsNone(model_parts.split(model()))


class LayoutTests(unittest.TestCase):
    BOXES = [Box((0, 0, 0), (4, 3, 4)), Box((0, 2.5, 0), (4, 5, 4.5)), Box((3, 0, 1), (6, 2, 3)),
             Box((-1, 0, -1), (7, 0.1, 7)), Box((1, 1, 1), (2, 2, 2)), Box((1, 1, 1), (2, 2, 2))]

    def test_nothing_overlaps_in_any_direction(self):
        for direction in set(DIRECTIONS) - {FLOOR_PLANS, LAID_OUT}:     # see test_exploded_ways
            with self.subTest(direction):
                layout = spread(self.BOXES, direction)
                placed = [box.at(way) for box, way in zip(self.BOXES, layout.offsets)]
                self.assertGreater(deepest(self.BOXES), 0.0)
                self.assertLess(deepest(placed), 0.0)

    def test_parts_that_are_clear_of_each_other_stay(self):
        apart = [Box((0, 0, 0), (1, 1, 1)), Box((5, 0, 0), (6, 1, 1))]
        self.assertEqual(spread(apart, OUTWARD).offsets, [(0.0, 0.0, 0.0)] * 2)

    def test_upward_goes_up_and_the_lowest_stays(self):
        layout = spread(self.BOXES, UPWARD)
        self.assertEqual(layout.order[0], 3)
        self.assertTrue(all(x == z == 0.0 and y >= 0.0 for x, y, z in layout.offsets))

    def test_sideways_spreads_to_both_sides_alike(self):
        layout = spread(self.BOXES, SIDEWAYS)
        now = box_around(box.at(way) for box, way in zip(self.BOXES, layout.offsets))
        home = box_around(self.BOXES)
        self.assertAlmostEqual(now.high[0] - home.high[0], home.low[0] - now.low[0])

    def test_a_part_next_to_the_middle_does_not_go_into_the_ground(self):
        self.assertTrue(all(way[1] >= 0.0 for way in spread(self.BOXES[:3], OUTWARD).offsets))


    def test_the_ground_stays_below_what_stands_on_it(self):
        ground = [Box((-1, -0.1, -1), (9, 0.0, 9)), Box((0, 0.0, 0), (8, 0.05, 8))]
        boxes = [Box((0, -1, 0), (4, 6, 4)), *ground, Box((5, 0, 5), (7, 3, 7))]
        self.assertEqual(exploded_layers.ground_of(boxes), {1, 2})
        layout = above_ground(boxes, {1, 2})
        placed = [box.at(way) for box, way in zip(boxes, layout.offsets)]
        self.assertLess(deepest(placed), 0.0)
        self.assertEqual(layout.offsets[2], (0.0, 0.0, 0.0))
        self.assertLess(placed[1].high[1], placed[2].low[1])
        self.assertGreater(min(placed[0].low[1], placed[3].low[1]), placed[2].high[1])
        self.assertEqual(above_ground(boxes[:1], {0}), spread(boxes[:1], OUTWARD))

    def test_the_ground_beside_a_deep_foundation_is_ground(self):
        boxes = [Box((0, -5, 0), (4, 4, 4)), Box((-1, 0, -1), (9, 0.1, 9))]
        self.assertEqual(exploded_layers.ground_of(boxes), {1})

    def test_what_hangs_high_or_is_all_there_is_is_no_ground(self):
        house = Box((0, 0, 0), (4, 6, 4))
        self.assertEqual(exploded_layers.ground_of([house, Box((0, 5, 0), (4, 5.1, 4))]), set())


class FewNamesTests(unittest.TestCase):
    ROOM = (200, 400), 700, 300, (0, 0)
    WALL = (210, 390, 20, 280)      # left, right, top, bottom: it stands behind them all

    def names(self, going, before=(), always=(), right=()):
        starts = {key: ((ends[0], y), (ends[1], y)) for key, y, ends, _size in going}
        return set(exploded_labels.PartLabels(None, None)._arranged(
            None, dict(before), going, starts, self.ROOM, right, set(always), [self.WALL]))

    def test_only_what_can_stand_next_to_its_name_has_one(self):
        going = [(key, 150, (300, 390), (80, 20)) for key in "abcdef"]
        few = self.names(going)
        self.assertEqual(few, set("abc"))                   # the largest ones
        self.assertIn("f", self.names(going, always="f"))
        self.assertLess(len(self.names(going, always="f")), 5)
        spread_out = [(key, 40 * number + 20, (300, 390), (80, 20))
                      for number, key in enumerate("abcdef")]
        self.assertEqual(self.names(spread_out), set("abcdef"))

    def test_names_for_one_spot_stand_above_and_below_it(self):
        self.assertEqual(exploded_names.tops([(150, 20)] * 3, 8, 292, 4), [116, 140, 164])
        self.assertEqual(exploded_names.tops([(50, 20), (150, 20)], 8, 292, 4), [40, 140])
        self.assertEqual(exploded_names.tops([(0, 20)] * 2, 8, 292, 4), [8, 32])
        self.assertEqual(exploded_names.tops([(300, 20)] * 2, 8, 292, 4), [248, 272])

    def test_a_name_that_is_there_stays_a_little_longer(self):
        def found(shown):
            return exploded_names.chosen("ab", (), shown, lambda keys: dict.fromkeys(keys, 2.0))
        self.assertEqual((found(""), found("b")), ({"a"}, {"a", "b"}))

    def test_no_line_crosses_the_whole_model(self):
        going = [("wall", 100, (210, 390), (80, 20)), ("lamp", 200, (205, 215), (80, 20))]
        self.assertEqual(self.names(going, right={"lamp"}), {"wall"})
        self.assertEqual(self.names(going, right={"lamp"}, always=["lamp"]), {"wall", "lamp"})

    def test_the_marked_one_of_equal_parts_has_the_name(self):
        labels = exploded_labels.PartLabels(None, None)
        labels._text = lambda _explosion, _key: "barrel"
        boxes = SimpleNamespace(shown_things=(), named_boxes=lambda: [((0, None), None),
                                                                       ((1, None), None)])
        self.assertEqual([key for key, *_rest in labels._named(boxes)], [(0, None)])
        self.assertEqual([key for key, *_rest in labels._named(boxes, [(1, None)])], [(1, None)])

    def test_a_name_goes_only_when_its_line_would_cross_something(self):
        roof, wall = (60, 20), (60, 150)        # both end on the left half of 0..200
        starts = {"roof": ((10, 20), roof), "wall": ((10, 150), wall)}
        others = [(10, 60, 10, 30), (0, 200, 100, 190)]

        def far(shown=()):
            return exploded_names.across_the_model(
                {"roof", "wall"}, starts, (0, 200), shown, 12, others)
        self.assertEqual(far(), {"wall"})
        starts["wall"] = (10, 105), (60, 105)   # just below the edge: one shown stays
        self.assertEqual(far(), {"wall"})
        self.assertEqual(far({"wall"}), set())

    def test_a_floor_keeps_its_name_where_its_line_crosses_the_model(self):
        ends = {(0, 0): 150, (0, 1): 80}        # the second would cross the others
        starts = {key: ((10, y), (60, y)) for key, y in ends.items()}
        going = [(key, y, (10, 60), (40, 16)) for key, y in ends.items()]

        def named(floors):
            return set(exploded_labels.PartLabels(None, None)._arranged(
                object(), {}, going, starts, ((0, 200), 900, 400, (0, 0)), set(starts), (),
                [(0, 200, 10, 190)], floors=floors))
        self.assertEqual(named(frozenset()), {(0, 0)})
        self.assertEqual(named({(0, 0), (0, 1)}), {(0, 0), (0, 1)})

    def test_the_number_of_a_material_can_have_less_than_eight_digits(self):
        for said, reads in (("pbr_prlx_walls_a113f2f_3", "walls"),
                            ("pbr_fence_1cf71a_20", "fence"),
                            ("dcl_decal_deco_images_d84682aa_21", "decal deco images"),
                            ("wall_facade_01", "wall facade 01")):
            self.assertEqual(exploded_labels._readable(said), reads)

    def test_the_name_above_a_small_thing_stays_in_the_picture(self):
        above = exploded_names.above
        self.assertEqual(above(200, 100, (60, 20), (400, 300)), (170, 74))
        self.assertEqual(above(5, 10, (60, 20), (400, 300)), (0, 0))
        self.assertEqual(above(399, 900, (60, 20), (400, 300)), (340, 280))

    def test_long_names_are_cut_beside_the_model(self):
        self.assertEqual(exploded_names.shortened("barrel"), "barrel")
        cut = exploded_names.shortened("institution vehicle ambulance colony")
        self.assertEqual(cut, "institution vehicle am… colony")
        self.assertEqual(exploded_names.shortened("x" * 40), "x" * 29 + "…")


class CardSideTests(unittest.TestCase):
    def test_what_would_stand_behind_the_card_is_named_on_the_right(self):
        def sent(taken, before=(), high=20):
            return exploded_labels.beside_the_card(
                {"roof": 50, "edge": 105, "wall": 250}, dict.fromkeys(
                    ("roof", "edge", "wall"), (80, high)), (200, 400), (700, 300, taken),
                dict(before))
        self.assertEqual(sent((150, 180)), {"wall"})                # the card starts at 112
        self.assertEqual(sent((150, 180), {"edge": (False, 1)}), {"wall", "edge"})
        self.assertEqual(sent((60, 180)), set())                    # it ends left of the names
        self.assertEqual(sent((150, 180), high=120), set())         # no place on the right
        layout = exploded_labels.layout_of(
            [("wall", 250, (200, 220), (80, 20))], (200, 400), None, {"wall"})
        self.assertEqual(layout, {"wall": (False, 0)})


class MotionTests(unittest.TestCase):
    def setUp(self):
        self.split = model_parts.split(model((1, 7, HOUSE), (2, 8, YARD)))
        self.explosion = Explosion(self.split)

    def run_for(self, seconds, start=0.0):
        for frame in range(round(seconds * 60)):
            self.explosion.step(start + frame / 60.0)

    def test_together_until_opened_and_again_after(self):
        still = [(0.0, 0.0, 0.0)] * 4
        self.run_for(0.5)
        self.assertEqual((self.explosion.version, self.explosion.offsets), (0, still))
        self.explosion.open_to(1.0)
        self.run_for(2.0)
        self.assertEqual(self.explosion.amount, 1.0)
        self.assertNotEqual(self.explosion.offsets, still)
        self.explosion.open_to(0.0)
        self.run_for(2.0, 5.0)
        self.assertFalse(any(map(any, self.explosion.offsets)))
        self.assertFalse(self.explosion.step(9.0))

    def test_first_the_parts_then_their_pieces(self):
        plan = self.explosion.plans[OUTWARD]
        house, yard = self.split.parts
        half = plan.offsets(plan.parts_apart)
        self.assertEqual(len({half[piece] for piece in house}), 1)
        self.assertNotEqual(half[house[0]], half[yard[0]])
        whole = plan.offsets(1.0)
        self.assertEqual(len({whole[piece] for piece in house}), len(house))

    def test_no_overlap_at_the_end_of_both_stages(self):
        whole = [box_around(self.split.boxes[piece] for piece in part)
                 for part in self.split.parts]
        for direction in set(DIRECTIONS) - {FLOOR_PLANS, LAID_OUT}:     # those have one stage
            plan = self.explosion.plans[direction]
            with self.subTest(direction):
                half, end = plan.offsets(plan.parts_apart), plan.offsets(1.0)
                self.assertLess(deepest([box.at(half[part[0]]) for box, part in zip(
                    whole, self.split.parts)]), 0.0)
                if direction != LAYERS:         # what is in one floor stays together
                    self.assertLess(deepest([box.at(way) for box, way in zip(
                        self.split.boxes, end)]), 0.0)

    def test_one_model_goes_straight_to_its_pieces(self):
        single = Explosion(model_parts.split(model((None, 7, HOUSE))))
        self.assertEqual(single.parts_apart, 1.0)
        self.assertTrue(any(map(any, single.plans[OUTWARD].offsets(0.4))))

    def test_the_outer_parts_leave_first(self):
        boxes = [Box((0, 0, 0), (1, 1, 1))] * 4
        split = model_parts.Split(array("H"), [[0], [1], [2], [3]], boxes, [])
        way = Explosion(split).plans[UPWARD].offsets(0.2)
        end = Explosion(split).plans[UPWARD].offsets(1.0)
        shares = [a[1] / b[1] for a, b in zip(way[1:], end[1:])]
        self.assertEqual(shares, sorted(shares))
        self.assertLess(shares[0], shares[-1])

    def test_the_glide_starts_softly_and_never_swings_past(self):
        glide, shown = Glide(), [0.0]
        glide.target = 1.0
        while glide.step(1 / 60.0):
            shown.append(glide.shown)
        steps = [b - a for a, b in zip(shown, shown[1:])]
        self.assertLess(steps[0], max(steps))
        self.assertTrue(all(step >= 0.0 for step in steps))
        self.assertLess(len(shown) / 60.0, 1.5)

    def test_a_new_direction_glides_too(self):
        self.explosion.open_to(1.0, at_once=True)
        before = self.explosion.offsets
        self.explosion.turn_to(UPWARD)
        self.explosion.step(0.0)
        self.assertEqual(self.explosion.offsets, before)
        self.run_for(1.0)
        self.assertEqual(self.explosion.offsets, self.explosion.plans[UPWARD].offsets(1.0))

    def test_lamps_and_flames_go_with_their_piece(self):
        lamp = {"pos": [6.5, 0.9, 6.5]}
        self.assertIs(self.explosion.carried([lamp])[0], lamp)
        self.explosion.open_to(1.0, at_once=True)
        yard = self.explosion.offsets[self.split.parts[1][0]]
        moved = self.explosion.carried([lamp])[0]
        self.assertEqual(moved["pos"], [a + b for a, b in zip(lamp["pos"], yard)])
        self.assertEqual(moved["_gate_key"], id(lamp))
        record = {"joint": {"placement": 2}}
        self.assertEqual(self.explosion.carry_effect(record, (0, 0, 0)), yard)

    def test_one_part_opens_alone_and_the_others_fade_in_place(self):
        house, yard = self.split.parts
        self.explosion.open_to(1.0, at_once=True)
        self.explosion.open_alone(0)
        self.run_for(1.0)
        self.assertEqual(self.explosion.offsets[yard[0]], (0.0, 0.0, 0.0))
        self.assertEqual(self.explosion.faded, [0.0] * len(house) + [FADED])
        self.assertTrue(any(any(self.explosion.offsets[piece]) for piece in house))
        self.assertEqual([key for key, _box in self.explosion.named_boxes() if key[0]], [])
        self.explosion.open_alone(None)
        self.run_for(1.0, 5.0)
        self.assertEqual(self.explosion.faded, [0.0] * 4)
        self.assertEqual(self.explosion.offsets, self.explosion.plans[OUTWARD].offsets(1.0))

    def test_one_part_can_be_open_alone_at_once(self):
        self.explosion.open_alone(0)
        self.explosion.open_to(1.0, at_once=True)
        offsets, faded = self.explosion.offsets, self.explosion.faded
        self.run_for(1.0)
        self.assertEqual((self.explosion.offsets, self.explosion.faded), (offsets, faded))
        self.assertTrue(any(any(offsets[piece]) for piece in self.split.parts[0]))
        self.assertEqual(faded[-1], FADED)

    def test_a_hand_moves_a_whole_part_until_the_parts_open(self):
        house, yard = self.split.parts
        self.explosion.open_to(self.explosion.parts_apart, at_once=True)
        self.assertEqual(self.explosion.held_with(house[1]), house)
        self.explosion.open_to(1.0, at_once=True)
        self.assertEqual(self.explosion.held_with(house[1]), [house[1]])

    def test_what_a_hand_moved_glides_back(self):
        home, version = self.explosion.grown(), self.explosion.version
        self.explosion.pull([1], (1.0, 0.0, 0.0))
        self.explosion.pull([1], (0.0, 2.0, 0.0))
        self.assertEqual(self.explosion.offsets[1], (1.0, 2.0, 0.0))
        self.assertGreater(self.explosion.version, version)
        self.assertEqual(self.explosion.grown(), home)      # the camera stays
        self.explosion.put_back()
        self.explosion.step(0.0)
        self.assertGreater(self.explosion.offsets[1][1], 1.9)
        self.run_for(1.0, 0.02)
        self.assertEqual(self.explosion.offsets[1], (0.0, 0.0, 0.0))
        self.assertFalse(self.explosion.step(9.0))

    def test_guide_lines_run_from_the_old_place_to_the_new_one(self):
        self.assertEqual(self.explosion.guides(), [])
        self.explosion.open_to(1.0, at_once=True)
        ends = [end for _start, end in self.explosion.guides()]
        for box in self.explosion.boxes():
            if not any(math.dist(box.middle, other.middle) < 1e-9
                       for other in self.split.boxes):
                self.assertLess(min(math.dist(end, box.middle) for end in ends), 1e-9)

    def test_the_open_model_is_larger_by_what_it_moved(self):
        self.assertEqual(self.explosion.grown(), ((0.0,) * 3, (0.0,) * 3))
        self.explosion.open_to(1.0, at_once=True)
        low, high = self.explosion.grown()
        now = box_around(box.at(way) for box, way in zip(self.split.boxes,
                                                         self.explosion.offsets))
        self.assertAlmostEqual(now.high[0], box_around(self.split.boxes).high[0] + high[0])
        self.assertTrue(all(value <= 0.0 for value in low))


class NumbersTests(unittest.TestCase):
    def test_corners_are_in_the_order_of_the_vertex_buffer(self):
        made = model((1, 8, YARD), (2, 7, YARD), (3, 8, YARD))
        found = gl_exploded.numbers(made, array("H", [0] * 12 + [1] * 12 + [2] * 12))
        self.assertEqual(list(found.corners[2::3]), [2.0] * 36 + [1.0] * 36 + [3.0] * 36)
        self.assertEqual(found.shares, {7: {1.0: 1.0}, 8: {0.0: 0.5, 2.0: 0.5}})

    def test_the_ground_shares_stay_as_they_are(self):
        made = model((1, 8, YARD), (2, 7, YARD))
        made.corner_grounds = array("f", [0.25] * 36 + [0.5] * 36)
        plain = live_ground.corner_buffer(made, [7, 8], [(0, 24)])
        found = gl_exploded.numbers(made, array("H", bytes(48)))
        self.assertEqual(found.corners[1::3], plain[1::2])
        self.assertEqual(set(found.corners[0::3]), {0.0})

    def test_copies_of_a_crowd_move_as_a_whole(self):
        runs = [shared_geometry.Run(0, 12, 0, 0), shared_geometry.Run(12, 12, 0, 3)]
        made = model((1, 7, YARD), (2, 7, YARD), shared_runs=runs, skin=object())
        made.vertex_skin = shared_geometry.CornerSkins()
        made.vertex_skin.extend([((0, 0, 0, 0), (1.0, 0.0, 0.0, 0.0))] * 36)
        made.vertex_skin.repeat(0, 36, 3)
        found = gl_exploded.numbers(made, array("H", [4] * 12 + [5] * 12))
        self.assertEqual(found.copies, {7: [5, 6]})       # from 1
        self.assertEqual(len(found.corners), 36 * live_ground.CORNER_FLOATS)
        still = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]
        split = model_parts.split(made, [still] * 4)
        self.assertTrue(all(len(part) == 1 for part in split.parts))


class CameraTests(unittest.TestCase):
    def test_the_camera_backs_off_until_the_nearest_corner_fits(self):
        seen = [(1.0, 0.5, 0.0), (2.0, 1.0, 5.0), (3.0, 0.5, -4.0)]
        away = exploded_tool.distance_for(seen, 0.4)
        self.assertAlmostEqual(away, 10.0)      # 2.0 / 0.4 + 5.0
        self.assertAlmostEqual(exploded_tool.picture_size(seen, away), 0.4)


class HandAndNamesTests(unittest.TestCase):
    # A camera 10 away on the z axis: 45 degrees, a picture twice as wide as high.
    VIEW = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, -10, 1]
    ZOOM = 1.0 / math.tan(math.radians(22.5))
    PROJECTION = [ZOOM / 2, 0, 0, 0, 0, ZOOM, 0, 0, 0, 0, -1, -1, 0, 0, -1, 0]

    def test_what_is_held_stays_under_the_mouse(self):
        point = (1.0, 2.0, 3.0)
        way = exploded_hand.way_of(self.PROJECTION, self.VIEW, point, 40, -25, 500)
        before, after = (exploded_labels.screen_point(self.PROJECTION, self.VIEW, at, 1000, 500)
                         for at in (point, [a + b for a, b in zip(point, way)]))
        self.assertAlmostEqual(after[0] - before[0], 40.0)
        self.assertAlmostEqual(after[1] - before[1], -25.0)

    def test_nothing_is_named_behind_the_camera(self):
        self.assertIsNone(exploded_labels.screen_point(
            self.PROJECTION, self.VIEW, (0, 0, 11), 1000, 500))

    def test_names_stand_beside_the_model_and_not_on_each_other(self):
        wanted = [(number, 100 + number, (200, 400), (60, 16)) for number in range(5)]
        wanted += [("left", 100, (200, 230), (60, 16)), ("low", 298, (300, 400), (60, 16))]
        found = exploded_labels.beside(wanted, (200, 400), 700, 300)
        self.assertEqual(len(found), 7)
        self.assertLess(found.pop("left")[0] + 60, 200)
        self.assertTrue(all(left > 400 for left, _top in found.values()))
        tops = sorted(top for _left, top in found.values())
        self.assertTrue(all(b - a >= 16 for a, b in zip(tops, tops[1:])))
        self.assertLessEqual(tops[-1] + 16, 300)

    def test_pieces_with_one_name_are_named_once(self):
        labels = exploded_labels.PartLabels(None, None)
        labels.name(exploded_labels.Names([], [{"wall": 1}, {"wall": 1}, {"roof": 1}]))
        labels._text = lambda _explosion, key: ("wall", "wall", "roof")[key[1]]
        boxes = [((0, number), None) for number in range(3)]
        shown = labels._named(SimpleNamespace(shown_things=(), named_boxes=lambda: boxes))
        self.assertEqual([key for key, _box, _text in shown], [(0, 0), (0, 2)])

    def test_names_keep_clear_of_the_card(self):
        wanted = [(number, 280, (200, 230), (60, 16)) for number in range(3)]
        found = exploded_labels.beside(wanted, (200, 400), 700, 300, taken=(150, 120))
        self.assertTrue(all(top + 16 <= 180 for _left, top in found.values()))
        free = exploded_labels.beside(wanted, (200, 400), 700, 300, taken=(100, 120))
        self.assertTrue(any(top + 16 > 180 for _left, top in free.values()))

    def test_names_keep_their_side_and_order_while_parts_glide(self):
        # On the way "b" is over "a" and left of the middle; it goes right, below.
        now = [("a", 120, (300, 400), (60, 16)), ("b", 100, (200, 230), (60, 16))]
        then = [("a", 100, (300, 400), (60, 16)), ("b", 200, (320, 400), (60, 16))]
        found = exploded_labels.beside(now, (200, 400), 700, 300,
                                       layout=exploded_labels.layout_of(then, (200, 400)))
        self.assertGreater(found["b"][0], 400)
        self.assertGreater(found["b"][1], found["a"][1])

    def test_names_stay_where_they_are_while_it_is_a_close_call(self):
        def layout(middle, height, before=None):
            return exploded_labels.layout_of(
                [("a", 100, (300, 400), (60, 16)),
                 ("b", height, (middle - 10, middle + 10), (60, 16))], (200, 400), before)

        first = layout(266, 104)                            # the middle is at 270
        self.assertEqual(first, {"a": (False, 0), "b": (True, 1)})
        self.assertEqual(layout(274, 96, first), first)     # a little past it
        self.assertEqual(layout(274, 96), {"a": (False, 1), "b": (False, 0)})
        self.assertEqual(layout(300, 80, first), {"a": (False, 1), "b": (False, 0)})

    def test_lines_to_the_names_do_not_cross(self):
        # "b" is a little lower, but its line starts above that of "a".
        wanted = [("a", 100, (300, 400), (60, 16)), ("b", 104, (300, 340), (60, 16))]
        starts = {"a": ((300, 100), (400, 140)), "b": ((300, 104), (340, 90))}
        layout = exploded_labels.uncrossed(
            exploded_labels.layout_of(wanted, (200, 400)), wanted, starts,
            lambda layout: exploded_labels.beside(wanted, (200, 400), 700, 300, layout=layout))
        self.assertEqual(layout, {"a": (False, 1), "b": (False, 0)})

    def test_names_rest_while_nothing_moves(self):
        labels, group = exploded_labels.PartLabels(None, None), object()
        going = [("a", 100, (300, 400), (60, 16)), ("b", 200, (300, 400), (60, 16))]
        starts = {"a": ((300, 100), (400, 100)), "b": ((300, 200), (400, 200))}
        room = (200, 400), 700, 300, (0, 0)
        first = labels._arranged(group, {}, going, starts, room)
        self.assertEqual(first, {"a": (False, 0), "b": (False, 1)})
        other = {"a": (False, 1), "b": (False, 0)}
        self.assertIs(labels._arranged(group, other, going, starts, room), other)
        self.assertEqual(labels._arranged(group, other, going, starts, ((200, 401), *room[1:])),
                         first)

    def test_a_name_glides_to_another_place(self):
        labels = exploded_labels.PartLabels(None, None)
        labels._next = {"a": None}
        labels._gliding({"a": (10, 100)}, False, 5.0)
        self.assertEqual(labels._gliding({"a": (10, 200)}, True, 5.1), {"a": (10, 100)})
        self.assertTrue(labels.moving)
        half = labels._gliding({"a": (10, 200)}, False, 5.1 + exploded_labels.GLIDE / 2)
        self.assertEqual(half, {"a": (10, 150)})
        self.assertEqual(labels._gliding({"a": (10, 200)}, False, 6.0), {"a": (10, 200)})
        self.assertFalse(labels.moving)

    def test_a_name_belongs_to_its_part_and_what_is_in_it(self):
        self.assertTrue(exploded_labels._same((1, None), (1, 2)))
        self.assertTrue(exploded_labels._same((1, 2), (1, 2)))
        self.assertFalse(exploded_labels._same((1, 1), (1, 2)))
        self.assertFalse(exploded_labels._same((0, None), (1, None)))

    def test_the_goal_is_where_the_pieces_arrive(self):
        made = model((1, 7, HOUSE), (2, 8, YARD))
        explosion = Explosion(model_parts.split(made), OUTWARD)
        explosion.open_to(1.0)
        goal = explosion.goal()
        self.assertNotEqual(goal, explosion.offsets)
        explosion.pull([0], (1.0, 0.0, 0.0))
        self.assertAlmostEqual(explosion.goal()[0][0], goal[0][0] + 1.0)
        explosion.open_to(1.0, at_once=True)
        self.assertEqual(explosion.goal(), explosion.offsets)

    def test_a_double_click_on_a_name_opens_it_once(self):
        chosen = []
        labels = exploded_labels.PartLabels(None, chosen.append)
        for moment in (1000, 1064, 1300, 3000):
            labels._press((3, None), moment)
        self.assertEqual(chosen, [(3, None)] * 2)

    def test_parts_have_plain_names_and_ground_is_ground(self):
        info = {7: {"model_path": "house_01_02_lod0.rdm"}, 8: {"model_path": "house_01.rdm"}}
        plate = [((-3, -0.1, -3), (12, 0, 9))]
        made = model((1, 7, HOUSE), (2, 8, plate), material_info=info)
        split = model_parts.split(made)
        labels = exploded_labels.PartLabels(None, None)
        labels.name(exploded_labels.names_of(made, split))
        labels.call("house_01", "Farm")
        self.assertEqual({labels._text(Explosion(split), (part, None)) for part in (0, 1)},
                         {"Farm 2", "Farm"})

    def test_file_names_become_words(self):
        for file, wanted in (("tree_moderate_var01_01", "tree moderate"), ("pub_01", "Pub"),
                             ("pub_01_decal_detail01", "decal detail"), ("pub_01_03", "Pub 3"),
                             ("07", "07")):
            self.assertEqual(part_titles.title(file, "pub_01", "Pub"), wanted)
        self.assertEqual(part_titles.title("pub_01", "pub_01"), "pub")
        # The house itself has a shorter name than its CFG: residence_tier03_estate01.
        self.assertEqual(part_titles.title("pub", "pub_01", "The Pub"), "The Pub")
        self.assertEqual(part_titles.title("pu", "pub_01", "The Pub"), "pu")
        self.assertEqual(part_titles.title("old_ship_cloth_01", "old_03_ship"), "cloth")

    def test_which_one_of_several_and_how_it_was_made_are_no_names(self):
        for name, wanted in (("flower_decal_v02a", "flower decal"),
                             ("gorse_bush_01_a", "gorse bush"),
                             ("torch_daynight_01", "torch"), ("dirtyCanal", "dirty canal"),
                             ("1x1_ground", "1x1 ground"), ("tourism_f", "tourism f")):
            self.assertEqual(part_titles.words(name), wanted)
        for material, texture, wanted in (("wtr_lambert1", "sea_diff", "sea"),
                                          ("BATCH01", "", ""), ("02 - wood", "", "wood"),
                                          ("", "1x1_ground_diff_v6", "1x1 ground")):
            self.assertEqual(part_titles.surface(material, texture), wanted)
        self.assertEqual(part_titles.title("quay_04_02", "quay", "Quay"), "Quay 4-2")

    def test_a_thing_is_on_something_else(self):
        for title, places, wanted in (
                ("barrel", ("roof", "Pub"), "on roof of Pub"), ("barrel", ("Pub", ""), "on Pub"),
                ("platform", ("platform", "platform"), ""),
                ("Pub", ("Pub", "Pub"), "")):
            self.assertEqual(part_titles.on(title, places), wanted)

    def test_what_is_in_an_egyptian_building_need_not_say_so(self):
        self.assertEqual(part_titles.without_region("egypt small door", {"egypt"}), "small door")
        self.assertEqual(part_titles.without_region("egypt", {"egypt"}), "egypt")
        own = "heavy bronze", "Bronze Smelter", "egypt"
        self.assertEqual(part_titles.without_object("egypt bronze props", own), "props")

    def test_only_buildings_start_with_floors(self):
        for path, wanted in (("data/graphics/buildings/public/pub/pub.cfg", LAYERS),
                             ("data/base/graphics/egypt/buildings/x/x.cfg", LAYERS),
                             ("data/graphics/vehicle/clipper/clipper.cfg", OUTWARD),
                             ("a scene", LAYERS)):
            tool = exploded_tool.ExplodedTool(
                SimpleNamespace(model=SimpleNamespace(source_path=path)))
            self.assertEqual(tool._first_direction(), wanted, path)

    def test_the_goal_is_that_of_the_piece_that_is_alone(self):
        explosion = Explosion(model_parts.split(model((1, 7, HOUSE), (2, 8, YARD))), OUTWARD)
        explosion.open_to(1.0, at_once=True)
        part, unit = explosion.place_of(1)
        explosion.open_alone(part)
        self.assertTrue(any(map(any, explosion.goal())))
        explosion.open_alone(part, piece=1)
        self.assertFalse(any(map(any, explosion.goal())))

    def test_the_renderer_lets_go_of_the_old_model(self):
        moves = gl_exploded.PieceMoves(None)
        moves._only = ("a version", (1,)), ["a texture"]
        moves.forget()
        self.assertEqual(moves._only, (None, ["a texture"]))

    def test_a_start_is_above_the_ground_and_not_above_the_foundation(self):
        made = model((1, 7, [((0, -6, 0), (4, 1, 4)), ((0, 3, 0), (4, 5, 4))]))
        split = model_parts.split(made)
        names = exploded_labels.names_of(made, split)
        upper = [piece for piece, box in enumerate(split.boxes) if box.low[1] == 3]
        said = {line[0]: line[1] for line in part_facts.lines(made, split, names, upper)}
        self.assertEqual(said["Starts at"], "3.0 above the ground")

    def test_the_facts_of_a_part_are_measured_on_the_model(self):
        info = {7: {"material_name": "old_wall", "diffuse_path": "data/x/wall_diff.psd"},
                8: {"material_name": "soil", "terrain_decal": True}}
        made = model((1, 7, HOUSE), (2, 8, YARD), material_info=info)
        split = model_parts.split(made)
        names = exploded_labels.names_of(made, split)
        yard = [piece for piece in range(len(split.boxes)) if 8 in names.surface[piece]]
        said = {line[0]: line[1] for line in part_facts.lines(made, split, names, yard)}
        self.assertEqual((said["Materials"], said["Also"]), ("soil", "lies on the ground"))
        self.assertEqual(int(said["Triangles"].split()[0]), 12 * len(YARD))
        self.assertNotIn("Textures", said)
        self.assertNotIn("Starts at", said)

    def test_a_long_list_is_counted_and_copied_whole(self):
        self.assertEqual(part_facts._first(["wall", "", "wall", "roof"]),
                         ("wall, roof", "wall\nroof"))
        self.assertEqual(part_facts._first(["wall", "roof", "door"]),
                         ("3, mostly wall", "wall\nroof\ndoor"))

    def test_the_card_has_groups(self):
        gap = exploded_card.GAP
        self.assertEqual(exploded_card._groups([gap, ("a", "1"), gap, gap, ("b", "2"), gap]),
                         [[("a", "1")], [("b", "2")]])

    def test_an_object_without_a_name_has_a_plain_title(self):
        for name, wanted in (("residence tier04", "Residence tier 4"), ("pub", "Pub"),
                             ("07", "07"), ("", "")):
            self.assertEqual(part_titles.headline(name), wanted)

    def test_a_click_tells_the_files_of_what_is_under_it(self):
        info = {8: {"model_path": "data/x/barrel_01_lod0.rdm", "cfg_path": "data\\x\\pub.cfg",
                    "material_name": "&lt;wood&gt;", "shader_name": "default", "shader_id": 8,
                    "vertex_format": "P4h_T2h", "diffuse_path": "data/x/wood_diff.psd",
                    "prp_texture_references": (
                        ("cModelNormalTex", "data/x/wood_norm.psd", "data/x/wood_norm_0.dds"),
                        ("cHeightMap", "data/base/graphics/engine/default_height.png", ""),
                        ("cSeparateAOTex", "data/graphics/effects/default_model_mask.png", ""))}}
        made = model((1, 7, HOUSE), (2, 8, YARD), (3, 8, YARD), material_info=info)
        said = {line.label: line for line in clicked_facts.lines(made, 8)}
        self.assertEqual(said["Model"][1:], ("barrel_01_lod0.rdm", "data/x/barrel_01_lod0.rdm"))
        self.assertEqual(said["Placed by"].copied, "data/x/pub.cfg")
        self.assertEqual(said["Used here"].text, "2 times")
        self.assertEqual(said["Triangles"].text, str(12 * len(YARD)))
        self.assertEqual(said["Material"].text, "<wood>")
        self.assertEqual(said["Shader"].text, "default (ShaderID 8)")
        self.assertEqual(said["Textures"].text, "wood_diff.psd\nwood_norm_0.dds")
        self.assertEqual(clicked_facts.lines(made, 7), ())
        mesh = dict(line[:2] for line in clicked_facts.groups(made, 8, here=5)[1])
        self.assertEqual(mesh["Triangles"], f"5 of the model's {12 * len(YARD)}")

    def test_a_click_on_a_line_copies_the_whole_path(self):
        viewer = mock.Mock()
        exploded_card.Card(viewer)._copy("data/x/wood_diff.psd\ndata/x/wood_norm.psd")
        viewer.clipboard_append.assert_called_once_with(
            "data/x/wood_diff.psd\ndata/x/wood_norm.psd")
        viewer._flash_hint.assert_called_once_with("Copied: data/x/wood_diff.psd and 1 more")

    def test_a_surface_is_called_after_what_says_something(self):
        for material, texture, wanted in (
                ("old wall", "house_diff", "old wall"), ("Material #0", "x_diff", "x"),
                ("11 - Default", "props_01_diff", "props"), ("01", "keeper_diff_0", "keeper"),
                ("Standardmaterial", "", ""), ("Plant material 1", "bush_diff_0", "bush"),
                ("residence tier06 scholar 01", "", "residence tier06 scholar")):
            self.assertEqual(part_titles.surface(material, texture), wanted, material)

    def test_a_name_leaves_out_what_only_the_tools_need(self):
        for material, wanted in (("plnt ut tint oats flowers", "oats flowers"),
                                 ("tree tint tree cypress Mat", "tree cypress"),
                                 ("mining 01 mining cloth", "mining cloth")):
            self.assertEqual(part_titles.surface(material, ""), wanted)
        self.assertEqual(part_titles.surface("MAIN", "service_01_diff"), "service")

    def test_a_floor_does_not_repeat_the_name_of_its_object(self):
        own = "institution", "Vigiles", "Institution Roman Fire"
        for name, wanted in (("institution roman fire walls", "walls"), ("institution", ""),
                             ("main base", "base"), ("Vigiles building", ""),
                             ("roof institution", "roof institution")):
            self.assertEqual(part_titles.without_object(name, own), wanted)

    def test_a_floor_is_called_after_what_shows(self):
        inside = [((1, 1, 1 + k / 10), (3, 2, 1.05 + k / 10)) for k in range(0, 18, 2)]
        info = {7: {"material_name": "plaster"}, 8: {"material_name": "beams"}}
        made = model((1, 7, [((0, 0, 0), (4, 3, 4))]), (1, 8, inside), material_info=info)
        split = model_parts.split(made)
        names = exploded_labels.names_of(made, split)
        every = range(len(split.boxes))
        cells = sum((names.seen[piece] for piece in every), Counter())
        self.assertEqual(set(cells), {7})
        self.assertEqual(names.material_of(every), "plaster")

    def test_the_open_model_stands_between_the_card_and_the_names(self):
        tool = exploded_tool.ExplodedTool(mock.Mock(explosion=SimpleNamespace(
            amount=0.5, opens_to=1.0)))
        tool.card = mock.Mock(size=lambda: (300, 200))
        tool.labels = mock.Mock(room=lambda _explosion: 100)
        tool.viewer.canvas.winfo_width.return_value = 1000
        self.assertFalse(tool._make_room(True))
        self.assertEqual(tool._taken(), (150.0, 50.0))
        tool.viewer.explosion.amount = 0.0
        self.assertEqual(tool._taken(), (0.0, 0.0))

    def test_the_camera_glides_when_another_card_is_shown(self):
        room, seen = exploded_room.Room(), []
        room.step((300, 100), 1000, now=0.0)
        self.assertEqual(room.pixels(1000), (300.0, 100.0))     # nothing to come from
        for frame in range(1, 121):
            room.step((0, 100), 1000, now=frame / 60)
            seen.append(room.pixels(1000)[0])
        steps = [a - b for a, b in zip([300.0, *seen], seen)]
        self.assertLess(max(steps), 30.0)
        self.assertGreaterEqual(min(steps), 0.0)
        self.assertEqual(seen[-1], 0.0)
        room.step(None, 1000)
        room.step((200, 0), 1000, now=9.0)
        self.assertEqual(room.pixels(1000), (200.0, 0.0))       # it was closed between

    def test_a_prop_is_called_without_its_kit(self):
        for name, said in (("park prop tree", "tree"), ("building prop bush", "bush"),
                           ("agriculture props system 1x1 wagon", "wagon"),
                           ("gargoyle prop", "gargoyle"), ("park props system 1x1",) * 2,
                           ("props",) * 2, ("shingle roof",) * 2, ("propeller",) * 2):
            self.assertEqual(part_titles.out_of_kit(name), said)

    def test_what_has_no_words_of_its_own_is_called_as_in_the_file(self):
        self.assertEqual(part_titles.as_in_the_file("residence_tier04_01", "wall_diff"),
                         "residence_tier04_01")
        for tools in ("lambert2", "Material #12", ""):
            self.assertEqual(part_titles.as_in_the_file(tools, "wall_diff"), "wall")
        info = {7: {"model_path": "town/pub_01_lod0.rdm",
                    "material_name": "pub_01_decal_a1b2c3d4_12"},
                8: {"model_path": "town/pub_01_details.rdm", "material_name": "lambert2",
                    "diffuse_path": "maps/stuff_01_diff.psd"}}
        made = model((1, 7, HOUSE), (2, 8, YARD), material_info=info)
        split = model_parts.split(made)
        place = Explosion(split)
        labels = exploded_labels.PartLabels(None, None)
        labels.name(exploded_labels.names_of(made, split))
        labels.call("pub_01", "Pub")
        self.assertEqual(labels.title_of_piece(0, [0, 1, 2]), "pub_01_decal")
        self.assertEqual(labels.title_of_file("pub_01_details"), "pub_01_details")
        self.assertEqual({labels._text(place, (part, None)) for part in (0, 1)},
                         {"Pub", "stuff"})

    def test_names_of_lands_and_slips_of_the_pen(self):
        self.assertEqual(part_titles.without_land("tree moderate"), "tree")
        self.assertEqual(part_titles.without_land("barrel colony01"), "barrel")
        self.assertEqual(part_titles.without_land("colony"), "colony")
        self.assertTrue(part_titles.nearly("tawn hall", ("town hall",)))
        self.assertFalse(part_titles.nearly("town hall", ("town hall",)))
        self.assertFalse(part_titles.nearly("wall", ("hall",)))
        self.assertFalse(part_titles.nearly("tier1 roof", ("tier2 roof",)))
        self.assertEqual(part_titles.plain("tree beech g"), "tree beech")
        self.assertEqual(part_titles.plain("woodens"), "wood")
        self.assertEqual(part_titles.words("tier01_03diff"), part_titles.words("tier01"))

    def test_a_click_alone_moves_no_camera(self):
        tool = exploded_tool.ExplodedTool(mock.Mock(explosion=SimpleNamespace(
            amount=1.0, opens_to=1.0)))
        tool.viewer.canvas.winfo_width.return_value = 1000
        tool.card = mock.Mock(size=lambda: (300, 200))
        tool.labels = mock.Mock(room=lambda _explosion: 100)
        tool._make_room(True)
        tool.card = mock.Mock(size=lambda: (200, 200))
        self.assertFalse(tool._make_room(False))
        self.assertEqual(tool._taken(), (300.0, 100.0))

    def test_no_line_hangs_in_the_air_while_a_hologram_is_drawn(self):
        tool = exploded_tool.ExplodedTool(mock.MagicMock())
        tool._arranged_names, tool.shows = mock.Mock(return_value=()), mock.Mock(scan="a scan")
        self.assertEqual(tool.lines(), ((), (), (), ()))
        tool.viewer.explosion.guides.assert_not_called()

    def test_the_edges_of_cut_walls_are_not_drawn_while_the_pieces_fly(self):
        tool = exploded_tool.ExplodedTool(mock.MagicMock())
        tool.viewer.slicing.shape.return_value = None
        tool._arranged_names, tool.shows = mock.Mock(return_value=()), mock.Mock(scan=None)
        tool._films, tool._marked = False, set
        explosion = tool.viewer.explosion
        with mock.patch.object(exploded_tool.cut_edges, "lines", return_value=["an edge"]):
            for flies, edges in ((False, ["an edge"]), (True, ()), (False, ["an edge"])):
                explosion.flies = flies
                self.assertEqual(tool.lines()[2], edges)

    def test_a_card_that_comes_after_the_opening_covers_nothing(self):
        tool = exploded_tool.ExplodedTool(mock.Mock(explosion=SimpleNamespace(
            amount=1.0, opens_to=1.0, hangs=False)))
        tool.viewer.canvas.winfo_width.return_value = 1000
        tool.viewer.is_moving.return_value = False
        tool.card = mock.Mock(size=lambda: (0, 0))      # it waits for the pieces
        tool.labels = mock.Mock(room=lambda _explosion: 100, moving=False)
        tool.show_card = tool.show_tree = tool.turntable = tool.shows = mock.Mock()
        tool._draw = mock.Mock()
        tool._make_room(True)
        self.assertFalse(tool._make_room(False))
        tool.after_frame()
        tool._draw.assert_not_called()
        tool.card = mock.Mock(size=lambda: (300, 200))
        tool.after_frame()
        tool._draw.assert_called_once()                 # nothing else moves then
        self.assertTrue(tool._make_room(False))
        self.assertEqual(tool._beside, (300, 100))
        self.assertFalse(tool._card_has_come())

    def test_the_frame_leaves_out_small_things_that_hang_on_a_floor(self):
        flags = [((-9, 3, 1), (-8.8, 3.2, 1.1))]
        place = Explosion(model_parts.split(model((1, 7, HOUSE), (2, 8, flags))), LAYERS)
        place.open_to(1.0, at_once=True)
        self.assertGreaterEqual(place.box_of(0).low[0], 0.0)

    def test_a_full_column_leaves_out_the_smallest(self):
        wanted = [(number, 50, (200, 400), (60, 16)) for number in range(20)]
        found = exploded_labels.beside(wanted, (200, 400), 700, 100)
        self.assertEqual(set(found), set(range(len(found))))
        self.assertGreater(len(found), 2)

    def test_a_part_is_called_after_its_file_and_a_piece_after_its_material(self):
        info = {7: {"model_path": "data/x/house_lod0.rdm",
                    "material_name": "pbr_prlx_old_wall_6a4af10f_32"},
                8: {"model_path": "data/x/yard.rdm", "material_name": "soil"}}
        made = model((1, 7, HOUSE), (2, 8, YARD), material_info=info)
        names = exploded_labels.names_of(made, model_parts.split(made))
        self.assertEqual([names.file_of(own) for own in ([0, 1, 2], [3])], ["house", "yard"])
        self.assertEqual([names.material_of(own) for own in ([0, 1], [3])], ["old wall", "soil"])



if __name__ == "__main__":
    unittest.main()


class LayersTests(unittest.TestCase):
    # Base, two floors with a trim between them, a bench, a roof over the walls.
    VILLA = [((0, -1, 0), (5, 0, 5)), ((0.2, 0, 0.2), (4.8, 2, 4.8)),
             ((0.2, 2.01, 0.2), (4.8, 4, 4.8)), ((0, 1.95, 0), (5, 2.05, 5)),
             ((0, 3.8, 0), (5, 5, 5))]

    def explosion(self, *placed):
        return Explosion(model_parts.split(model(*placed)), LAYERS)

    def test_a_villa_has_a_base_two_floors_and_a_roof(self):
        villa = self.explosion((1, 7, self.VILLA))
        floors = villa.way.group.units[0]
        lows = [min(villa.split.boxes[piece].low[1] for piece in floor) for floor in floors]
        self.assertEqual(len(floors), 4)
        self.assertEqual((lows[0], lows[1], lows[3]), (-1, 0, 3.8))

    def test_a_roof_comes_off_gables_that_reach_up_into_it(self):
        boxes = [Box((0, -1, 0), (4, 0, 4)), Box((0.1, 0, 0.1), (3.9, 4.9, 3.9)),
                 Box((-0.1, 2.4, -0.1), (4.1, 5, 4.1)), Box((0, 2.5, 4.2), (4, 4.9, 4.3))]
        house = exploded_layers.layered(model_parts.Split(array("H"), [[0, 1, 2, 3]], boxes, []))
        self.assertEqual(house.units, [[[0], [1], [2, 3]]])

    def test_floors_of_one_material_have_a_number_and_its_name(self):
        villa = self.explosion((1, 7, self.VILLA))
        labels = exploded_labels.PartLabels(None, None)
        material = exploded_labels.Counter({"01_building": 1})
        count = len(villa.split.boxes)
        labels.name(exploded_labels.Names(
            [exploded_labels.Counter({"building": 1})] * count, [material] * count,
            [{7: 1.0}] * count, exact={7: "01_building"}))
        self.assertEqual([labels._text(villa, (0, floor)) for floor in range(4)],
                         [f"{floor} · 01_building" for floor in (1, 2, 3, 4)])

    def test_no_two_floors_have_the_same_name(self):
        for names, wanted in (
                ([["wall"], ["trim", "roof"]], ["wall", "trim"]),
                ([["wall"], ["wall", "door"], ["wall"]], ["", "door", ""]),
                ([["wall"], ["trim"], ["wall", "trim"]], ["", "trim", ""]),
                ([[], ["roof"]], ["", "roof"])):
            self.assertEqual(floor_order.each_its_own(names), wanted)

    def test_ground_and_yard_are_no_floor(self):
        for name, number, wanted in (("ground", 0, False), ("ground", 2, False),
                                     ("beach house ground", 0, True), ("yard", 1, False),
                                     ("base", 0, True), ("base", 1, False), ("wall", 1, True)):
            self.assertEqual(part_titles.suits_floor(name, number), wanted, (name, number))

    def test_floors_are_named_as_they_lie_on_each_other(self):
        lands = {(0, 0): None, (0, 1): None, (1, None): floor_order.GROUND,
                 (2, None): floor_order.YARD, (3, None): None}
        seen = [(1, None), (0, 0), (3, None), (2, None), (0, 1)]    # as the camera has them
        layout = {key: (False, rank) for rank, key in enumerate(seen)}
        found = floor_order.in_order(layout, floor_order.stacked(lands, True))
        self.assertEqual(sorted(found, key=lambda key: found[key][1]),
                         [(3, None), (0, 1), (0, 0), (2, None), (1, None)])
        self.assertEqual(floor_order.in_order(layout, floor_order.stacked(lands, False)), layout)
        apart = {**layout, (0, 1): (True, 4)}               # the other column has its own
        self.assertTrue(floor_order.in_order(apart, floor_order.stacked(lands, True))[0, 1][0])

    def test_only_a_deep_foundation_is_named_under_the_yard(self):
        lands = {(0, 0): None, (0, 1): None, (2, None): floor_order.YARD}
        for middle, wanted in ((-4.0, [(0, 1), (2, None), (0, 0)]),
                               (0.2, [(0, 1), (0, 0), (2, None)])):
            heights = {(0, 0): (middle - 1, middle), (0, 1): (3, 4), (2, None): (0, 1)}
            above = floor_order.stacked(lands, True, heights)
            found = floor_order.in_order(
                {key: (False, rank) for rank, key in enumerate(lands)}, above)
            self.assertEqual(sorted(found, key=lambda key: found[key][1]), wanted)

    def test_a_fence_beside_a_field_is_no_ground(self):
        field, fence = Box((0, 0, 0), (4, 0, 9)), Box((5, 0, 0), (6, 0.25, 1))
        whole = box_around((field, fence))
        self.assertTrue(exploded_layers.is_ground(field, whole))
        self.assertFalse(exploded_layers.is_ground(fence, whole))
        self.assertTrue(exploded_layers.is_ground(fence, Box((0, 0, 0), (6, 4, 9))))

    def test_a_colour_or_a_map_is_no_name_where_the_texture_has_one(self):
        for material, texture, wanted in (
                ("yellow_01", "beach_house_ground_diff", "beach house ground"),
                ("light_beige_1", "", "light beige"), ("diff02", "stone_wall_diff", "stone wall"),
                ("red_brick", "wall_diff", "red brick"), ("material5dfd", "shovel_diff", "shovel"),
                ("g_hedge", "", "hedge"),
                ("post_adjust", "", "post"), ("post_no_adjust", "", "post")):
            self.assertEqual(part_titles.surface(material, texture), wanted)

    def test_a_name_does_not_repeat_the_folder_of_its_file(self):
        for name, folder, wanted in (
                ("production generic worker", "units/inhabitants/production/worker_01/rdm",
                 "generic worker"),
                ("production colony linen", "buildings/production/production_colony02_13/rdm",
                 "linen"),
                ("building deco tree colony", "props/building_deco_plants/rdm", "tree colony"),
                ("rock mountain dec", "props/rock_mountain/rdm", "rock mountain dec"),
                ("harbor crane", "buildings/harbor/rdm", "harbor crane"),
                ("hut", "buildings/hut/rdm", "hut")):
            self.assertEqual(part_titles.without_folder(
                name, f"data/graphics/{folder}/x_lod0.rdm"), wanted)

    def test_a_name_that_fits_anything_says_nothing(self):
        for name, wanted in (("props", True), ("Unique details", True), ("", True),
                             ("tier", True), ("parts", True),
                             ("complete", True), ("props wood", False), ("wall", False)):
            self.assertEqual(part_titles.fits_anything(name), wanted, name)

    def test_a_floor_has_a_name_that_suits_its_height(self):
        labels = exploded_labels.PartLabels(None, None)
        seen = [{1: 9}, {1: 9}, {2: 9, 3: 5}, {2: 9, 3: 4}, {3: 9}]
        names = {1: "stone socket", 2: "unique", 3: "plaster walls"}
        labels.name(exploded_labels.Names([], [exploded_labels.Counter()] * 5, seen=seen,
                                          names=names))
        self.assertEqual(labels._floor_names([[0], [0], [2], [3]]),
                         ["stone socket", "", "plaster walls", ""])

    def test_words_that_all_floors_start_with_say_nothing(self):
        labels = exploded_labels.PartLabels(None, None)
        labels.name(exploded_labels.Names(
            [], [exploded_labels.Counter()] * 3, seen=[{1: 9}, {2: 9}, {3: 9}],
            names={1: "epona socket", 2: "epona walls", 3: "epona roof"}))
        self.assertEqual(labels._floor_names([[0], [1], [2]]), ["socket", "walls", "roof"])
        # Two of a kind are told apart by the word that is left out here.
        self.assertEqual(part_titles.shared_start(["roof shingles", "roof beams"]), "")
        self.assertEqual(part_titles.shared_start(["wood", "wood wall", "wood roof"]), "")

    def test_small_things_go_past_each_other_not_around_the_ground(self):
        ground = Box((0, 0, 0), (4, 0.1, 9))
        barrels = [Box((1, 0, at), (2, 1, at + 1)) for at in (2, 3, 5)]
        boxes = [ground, *barrels]
        around = box_around(box.at(way) for box, way in zip(
            boxes, spread(boxes, SIDEWAYS).offsets))
        found = above_ground(boxes, {0}, direction=SIDEWAYS)
        above = box_around(box.at(way) for box, way in zip(boxes, found.offsets))
        self.assertLess(above.high[0] - above.low[0], around.high[0] - around.low[0])
        self.assertEqual(found.offsets[0], (0.0, 0.0, 0.0))
        self.assertTrue(all(box.at(way).low[1] > ground.high[1] for box, way in zip(
            barrels, found.offsets[1:])))

    def test_the_ground_stays_down_and_trees_stay_standing_on_it(self):
        ground = Box((0, 0, 0), (9, 0.1, 6))
        house = Box((2, -1, 1), (6, 3, 5))          # its foundation is below the ground
        roof = Box((2, 3, 1), (6, 4, 5))
        tree, palm = Box((1.5, 0, 2), (2.5, 5, 3)), Box((4, 3, 2), (5, 5, 3))
        boxes = [ground, house, roof, tree, palm]
        rooted = exploded_layers.rooted(boxes, {3, 4}, {0})
        self.assertEqual(rooted, {3})               # the other one is on a balcony
        for direction in (OUTWARD, UPWARD, SIDEWAYS, "Around", "Every way", "Spiral",
                          "Lengthways", "Diagonal"):
            laid = above_ground(boxes, {0}, direction=direction, rooted=rooted)
            self.assertEqual(laid.offsets[0], (0.0, 0.0, 0.0), direction)
            self.assertEqual(laid.offsets[3][1], 0.0, direction)
            self.assertGreater(laid.offsets[1][1], 1.0, direction)
            apart = [box.at(way) for box, way in zip(boxes, laid.offsets)][1:]
            for number, box in enumerate(apart):
                self.assertFalse(any(all(
                    low < high and other < end for low, high, other, end in zip(
                        box.low, near.high, near.low, box.high)) for near in apart[:number]))

    def test_a_row_goes_along_the_short_side_unless_it_stands_there_already(self):
        beams = [Box((0, 0, at), (2, 1, at + 6)) for at in (0, 1, 2)]
        self.assertEqual(exploded_layout.row_side(beams), 0)
        posts = [Box((0, 0, 3 * at), (1, 4, 3 * at + 1)) for at in range(4)]
        self.assertEqual(exploded_layout.row_side(posts), 2)
        # Every part of a model opens along the same side.
        flat = [(1, 1, [((0, 0, 0), (9, 1, 1)), ((0, 0.5, 0.2), (9, 1.5, 1.2))]),
                (2, 1, [((0, 2, 0), (1, 3, 5)), ((0.5, 2.5, 0), (1.5, 3.5, 5))])]
        plan = exploded_motion.plan(model_parts.split(model(*flat)), SIDEWAYS)
        axes = {axis for way in plan.inside + plan.apart for axis in range(3) if way[axis]}
        self.assertEqual(axes, {2})

    def test_of_many_guide_lines_only_those_of_what_is_named_are_left(self):
        def row_of(count):
            return Explosion(model_parts.split(model(*(
                (number, 1, [((3 * number, 0, 0), (3 * number + 2.9, 1, 1))])
                for number in range(count)))), SIDEWAYS)
        row = row_of(exploded_motion.MOST_LINES + 6)
        row.open_to(1.0, at_once=True)
        self.assertGreater(len(row.guides()), exploded_motion.MOST_LINES)
        self.assertEqual(len(row.guides({(0, None), (1, 0)})), 2)
        few = row_of(4)
        few.open_to(1.0, at_once=True)
        self.assertEqual(few.guides(set()), few.guides())

    def test_names_follow_the_outline_of_a_slanting_row(self):
        outline = Outline([(0, 300), (0, 280), (400, 20), (400, 0)])
        self.assertEqual(outline.reach(0, 0), (400, 400))
        left, right = outline.reach(140, 160)
        self.assertAlmostEqual(left, 171.4, 1)
        self.assertAlmostEqual(right, 228.6, 1)
        self.assertEqual(outline.reach(-50, -20), outline.reach(0, 0))
        wanted = [("low", 290, (0, 10), (60, 18)), ("high", 10, (390, 400), (60, 18))]
        found = exploded_labels.beside(wanted, (0, 400), 700, 300, outline=outline,
                                       layout={"low": (False, 1), "high": (False, 0)})
        self.assertLess(found["low"][0], 120)
        self.assertGreater(found["high"][0], 400)
        # Not over the card in the corner.
        found = exploded_labels.beside(wanted, (0, 400), 700, 300, (150, 90), outline=outline,
                                       layout={"low": (False, 1), "high": (False, 0)})
        self.assertGreaterEqual(found["low"][0], 150)

    def test_floors_go_straight_up_in_order_and_come_clear(self):
        villa = self.explosion((1, 7, self.VILLA))
        villa.open_to(1.0, at_once=True)
        self.assertTrue(all(way[0] == way[2] == 0.0 for way in villa.offsets))
        boxes = [box for _key, box in sorted(villa.named_boxes())]
        self.assertTrue(all(below.high[1] < above.low[1] + 0.06
                            for below, above in zip(boxes, boxes[1:])))

    def test_the_roof_leaves_first(self):
        villa = self.explosion((1, 7, self.VILLA))
        early, end = villa.way.offsets(0.25), villa.way.offsets(1.0)
        shares = [early[floor[0]][1] / end[floor[0]][1] for floor in villa.way.group.units[0][1:]]
        self.assertEqual(shares, sorted(shares))
        self.assertLess(shares[0], shares[-1])

    def test_small_parts_stay_with_the_floor_beside_them(self):
        villa = self.explosion((1, 7, self.VILLA), (2, 8, [((2, 2.1, 2), (2.6, 2.5, 2.6))]))
        self.assertEqual(len(villa.way.group.parts), 1)
        bench = villa.split.parts[1][0]
        villa.open_to(1.0, at_once=True)
        self.assertIn(bench, villa.way.group.units[0][2])

    def test_a_model_without_floors_opens_outward(self):
        stones = self.explosion((1, 7, [((0, 0, 0), (2, 2, 2)), ((2.02, 0, 0), (4, 2, 2))]))
        self.assertTrue(any(map(any, stones.way.offsets(1.0))))

    def test_a_double_click_goes_into_the_part_the_floor_and_back(self):
        shift = [(tuple(a + b for a, b in zip(low, (9, 0, 0))),
                  tuple(a + b for a, b in zip(high, (9, 0, 0)))) for low, high in self.VILLA]
        two = self.explosion((1, 7, self.VILLA), (2, 8, shift))
        self.assertEqual(two.next_alone((1, 2)), (1, None))
        two.open_alone(1)
        self.assertEqual(two.next_alone((1, 2)), (1, 2))
        two.open_alone(1, 2)
        two.open_to(1.0, at_once=True)
        two.step(0.0)
        for frame in range(60):
            two.step(frame / 60.0)
        shown = [piece for piece, faded in enumerate(two.faded) if not faded]
        self.assertEqual(shown, sorted(two.way.group.units[1][2]))
        self.assertEqual(two.next_alone((1, 2)), (1, None))
        self.assertEqual(two.next_alone(None), (1, None))
        two.open_alone(1)
        self.assertEqual(two.next_alone(None), (None, None))
        one = self.explosion((1, 7, self.VILLA))
        self.assertEqual(one.next_alone((0, 3)), (0, 3))


class StoriesTests(unittest.TestCase):
    """Walls in one mesh are cut where a ledge goes all round."""

    # Walls from 0 to 4 with a ledge at 2, joined into one mesh by its corners.
    WALLS = (cube((0, 0, 0), (4, 2, 4)) + cube((0, 2, 0), (4, 4, 4)))

    def made(self, triangles):
        return SimpleNamespace(triangles=[(tuple(corners), None, 1) for corners in triangles],
                               part_runs=[(0, len(triangles), 7)], part_hosts={})

    def test_small_bits_above_a_cut_are_a_floor_of_their_own(self):
        # A roof of nothing but posts: no large piece is up there, and it stayed below.
        posts = [corners for x in (0, 1, 2, 3) for corners in
                 cube((x, 4.2, 0), (x + 0.2, 5.5, 0.2))]
        with mock.patch.object(model_parts, "_cuts", return_value=[4.1]):
            split = model_parts.split(self.made([*self.WALLS, *posts]))
        above = {*split.piece_of[len(self.WALLS):]}
        self.assertEqual(len(above), 1)
        self.assertTrue(above.isdisjoint(split.piece_of[:len(self.WALLS)]))
        box = split.boxes[above.pop()]
        self.assertEqual((box.low, box.high), ((0, 4.2, 0), (3.2, 5.5, 0.2)))

    def test_bushes_do_not_name_the_floor_they_stand_on(self):
        def names(*plants):
            return exploded_labels.Names([], [{}], names={1: "bushes", 2: "walls", 3: ""},
                                         seen=[{1: 90, 2: 10, 3: 500}],
                                         plants=frozenset(plants))
        self.assertEqual(names().material_of([0]), "bushes")
        self.assertEqual(names(1).material_of([0]), "walls")
        self.assertEqual(names(1, 2).material_of([0]), "bushes")

    def test_the_roof_of_a_hut_does_not_name_the_lowest_floor(self):
        def names(**seen):
            called = {1: "thatch roof layers", 2: "walls"}
            return exploded_labels.Names([], [{}], names=called, seen=[
                {number: seen[name] for number, name in ((1, "roof"), (2, "walls"))
                 if name in seen}])
        self.assertEqual(names(roof=90, walls=10).material_of([0]), "thatch roof layers")
        self.assertEqual(names(roof=90, walls=10).material_of([0], lowest=True), "walls")
        self.assertEqual(names(roof=90).material_of([0], lowest=True), "thatch roof layers")

    def test_a_floor_does_not_repeat_the_words_of_its_building(self):
        own = ("residence colony02 tier02 estate04", "Elder Residence")
        self.assertEqual(part_titles.without_object("residence tier2 roof", own), "roof")
        self.assertEqual(part_titles.without_object(        # one of them has an s
            "governor villa left wing", ("governors villa",)), "left wing")
        self.assertEqual(part_titles.without_object("residence tier2", own), "")
        self.assertEqual(part_titles.without_object("residence colony t", own), "")
        self.assertEqual(part_titles.without_object("wood planks", ("wood cutter",)),
                         "wood planks")
        self.assertEqual(part_titles.plain("Roof"), "roof")
        for name, wanted in (("wooden", "wood"), ("wooden beams", "wooden beams"),
                             ("box texture", "box"), ("kit", "kit")):
            self.assertEqual(part_titles.plain(name), wanted)
        self.assertEqual(part_titles.on("water", ("Brewery", "")), "on Brewery")
        self.assertEqual(part_titles.on("Brewery", ("Brewery",)), "")

    def test_what_shows_does_not_depend_on_small_triangles_being_skipped(self):
        # One large face, and before it many that are smaller than a cell.
        face = [((0, 0, 0), (96, 0, 0), (0, 96, 0))]
        dust = [((x + 0.1, 1.1, 5), (x + 0.3, 1.1, 5), (x + 0.1, 1.3, 5)) for x in range(20)]
        dots = [((x + 0.4, 3.4, 5), (x + 0.8, 3.4, 5), (x + 0.4, 3.8, 5)) for x in range(20)]
        box = Box((0, 0, 0), (96, 96, 5))
        found = seen_surface.seen(face + dust + dots, [(0, 1)] * 1 + [(0, 2)] * 20 + [(0, 3)] * 20,
                                  box, 1)[0]
        self.assertEqual(found[2], 0)
        self.assertEqual(found[3], 20)

    def test_the_open_menu_begins_the_work_and_the_view_takes_it_over(self):
        viewer = mock.Mock(explosion=None, _destroyed=False, _gl_failed=False, yaw=0.0,
                           model=model((1, 7, HOUSE), (2, 8, YARD)))
        viewer.bones_now.return_value = None
        viewer.posed_lights.return_value = [{"pos": (1.0, 1.0, 1.0)}]
        tool = exploded_tool.ExplodedTool(viewer)
        tool.expect()
        worker = tool._worker
        worker.join(20)
        self.assertIsNone(tool._wait)                   # nobody waits for it yet
        self.assertIsNone(viewer.explosion)
        tool.expect()
        self.assertIs(tool._worker, worker)             # nor is it done twice
        with mock.patch.object(tool, "_use") as use:
            tool._prepare()
        use.assert_called_once()
        self.assertEqual(len(use.call_args.args[0].split.parts), 2)

    def test_a_search_that_fails_says_so_instead_of_waiting_on(self):
        viewer = mock.Mock(explosion=None, _destroyed=False, _gl_failed=False, yaw=0.0)
        viewer.bones_now.return_value = None
        tool = exploded_tool.ExplodedTool(viewer)
        with mock.patch("parts_worker.model_parts.split", side_effect=ValueError("broken")), \
                mock.patch("exploded_tool.debug_tools.log") as log:
            tool.expect()
            tool._worker.join(20)
        self.assertIn("broken", log.call_args.kwargs["error"])
        tool._prepare()
        viewer._flash_hint.assert_called_once_with(exploded_tool.FAILED)

    def test_the_picture_does_not_slow_down_while_the_parts_are_found(self):
        viewer = SimpleNamespace(exploded=SimpleNamespace(_wait="after#1"))
        self.assertLessEqual(mesh_viewer.MeshViewer._next_tick_delay(viewer, 33), 34)

    def test_bushes_and_benches_are_no_floor(self):
        house = [Box((0, 0, 0), (4, 2, 4)), Box((0, 2, 0), (4, 4, 4))]
        bushes = [Box((x, -0.3, 4), (x + 1, 0.2, 5)) for x in range(3)]
        base = [Box((0, -1, 0), (4, 0.2, 4))]

        def floors(*boxes):
            split = model_parts.Split([], [list(range(len(boxes)))], list(boxes), [])
            return [own for own, _box in exploded_layers._floors(split, range(len(boxes)))]
        self.assertEqual(floors(*bushes, *house), [[0, 1, 2, 3], [4]])
        self.assertEqual(floors(*base, *house), [[0], [1], [2]])

    def test_a_small_tower_does_not_hang_into_the_floor_below(self):
        boxes = [Box((0, 0, 0), (9, 3, 9)), Box((0, 3, 0), (9, 6, 9)),
                 Box((1, 1.8, 1), (4.5, 6.2, 4.5))]
        for parts in ([[0, 1, 2]], [[0, 1], [2]]):      # of one part, and by itself
            group = exploded_layers.layered(model_parts.Split([], parts, boxes, []))
            self.assertEqual(group.units[0], [[0], [1, 2]])
            self.assertEqual([box.low[1] for box in group.boxes[0]], [0, 1.8])
        lift = exploded_layers.stack(group.boxes[0]).offsets[1][1]
        self.assertGreater(lift + 1.8, 3.0)

    def test_a_tree_is_no_building(self):
        house, trunk = Box((0, 0, 0), (4, 3, 4)), Box((5, 0, 0), (5.3, 3, 0.3))
        crown, roof_tree = Box((3, 3, -1), (8, 6, 3)), Box((0, 3, 0), (4, 6, 4))

        def layered(plants, boxes, parts):
            return exploded_layers.layered(
                model_parts.Split([], parts, boxes, [], plants=frozenset(plants)))
        parts = [[0], [1, 2]]
        self.assertEqual(layered([], [house, trunk, crown], parts).ground, frozenset())
        group = layered([1], [house, trunk, crown], parts)
        self.assertEqual((group.units, group.ground), ([[[0]], [[1, 2]]], frozenset({1})))
        alone = layered([0, 1], [house, trunk, crown], parts)
        self.assertEqual(alone.ground, frozenset())
        self.assertEqual(alone.units, [[[1, 2]], [[0]]])        # nor has it floors
        # One on a roof goes with the roof.
        self.assertEqual(layered([1], [house, roof_tree], [[0], [1]]).units, [[[0, 1]]])

    def test_a_texture_for_many_props_names_nothing(self):
        said = part_titles.surface("SimplePBR material 1", "prop_atlas_2k_diff")
        self.assertTrue(part_titles.fits_anything(said), said)
        self.assertEqual(part_titles.surface("door_atlas_noble_diff", ""), "door noble")
        self.assertEqual(part_titles.surface("atlas", ""), "")
        self.assertEqual(part_titles.words("residence_colony02_t2_01"), "residence colony t2")

    def test_a_texture_is_called_without_its_kind(self):
        self.assertEqual(part_titles.surface("", "t_public_roman_library_trim_diff"),
                         "public roman library trim")
        self.assertEqual(part_titles.surface("", "tent_canvas_diff"), "tent canvas")
        self.assertEqual(part_titles.surface("T_Public_Library_Trim", ""), "public library trim")
        self.assertEqual(part_titles.surface("m airship transport big", ""),
                         "airship transport big")

    def test_a_repeated_mesh_does_not_keep_a_ship_together(self):
        def face(x, size):
            return ((x, 0, 0), (x + size, 0, 0), (x, size, 0)), None, 1
        runs = [(0, 1, None), (1, 1, None), (2, 1, None), (3, 1, None)]
        repeated = [SimpleNamespace(start=2, source=2, count=1, shift=0, repeats=False,
                                    places=None),
                    SimpleNamespace(start=3, source=2, count=1, shift=0, repeats=True,
                                    places=None)]
        ship = SimpleNamespace(
            triangles=[face(0, 8), face(10, 8), face(20, 1), face(20, 1)],
            part_runs=runs, shared_runs=repeated, vertex_skin=None)
        found = model_parts.split(ship)
        self.assertEqual(len(found.parts[0]), 2)
        self.assertEqual(list(found.piece_of), [0, 1, 1, 1])

    def test_a_model_that_is_put_away_is_measured_as_it_lies_in_its_file(self):
        points = ((0, 0, 0), (4, 0, 0), (0, 3, 0))
        guard = SimpleNamespace(triangles=[(points, None, 1)], part_runs=[(0, 1, None)],
                                vertex_skin=[((0,), (1.0,))] * 3)
        found = model_parts.split(guard, [[0.0] * 16])
        self.assertEqual(found.boxes[0].high, (4, 3, 0))

    def test_a_building_without_floors_opens_on_its_ground(self):
        hall = [((0, 0, 0), (4, 4, 4)), ((5, 0, 0), (9, 4, 4))]
        ground = [((-2, 0, -2), (12, 0.1, 8))]
        split = model_parts.split(model((1, 7, hall), (2, 8, ground),
                                        (3, 9, [((4.4, 0.2, 5), (5.4, 1.2, 6))])))
        plan = Explosion(split, LAYERS).way
        self.assertFalse(plan.floors)
        moved = plan.offsets(1.0)
        flat = split.parts[1][0]
        self.assertEqual(moved[flat], (0.0, 0.0, 0.0))
        halls, small = split.parts[0], split.parts[2][0]
        self.assertTrue(all(any(moved[piece]) for piece in halls))
        self.assertEqual((moved[small][0], moved[small][2]), (0.0, 0.0))   # yard: up only

    def test_a_tower_beside_a_hall_is_a_building(self):
        hall, tower = Box((0, 0, 0), (10, 4, 10)), Box((12, 0, 0), (16, 9, 4))
        shed = Box((12, 0, 0), (16, 3, 4))
        self.assertFalse(exploded_layers._is_small(tower, hall))
        self.assertTrue(exploded_layers._is_small(shed, hall))

    def test_seats_near_the_ground_do_not_hide_the_roof(self):
        def slope(low, high):
            edge = (0, low, 4), (4, high, 0)
            return ((0, low, 0), *edge), ((4, high, 4), *edge[::-1])

        walls = [side for x in (0, 4) for side in (
            ((x, 0, 0), (x, 8, 0), (x, 8, 4)), ((x, 0, 0), (x, 8, 4), (x, 0, 4)))]
        walls += [tuple((z, y, x) for x, y, z in side) for side in walls]
        box = box_around([Box((0, 0, 0), (4, 10, 4))])
        seats, roof = slope(1, 3), slope(8, 10)
        self.assertEqual(story_cuts.heights([*walls, *roof], box, [2.0]), [8])
        self.assertEqual(story_cuts.heights([*walls, *seats, *roof], box, [2.0]), [8])
        # What is left above the last floor is no more than a roof, but there are few
        # stories: the level edge that goes round where it meets the walls is a cut too.
        found = story_cuts.heights([*walls, *seats, *roof], box, [2.0, 6.0])
        self.assertEqual([round(cut, 6) for cut in found], [8.0])

    def test_a_house_with_few_stories_is_cut_along_level_edges(self):
        def ring(low, high, size=4.0):
            around = (0, 0), (size, 0), (size, size), (0, size), (0, 0)
            for (a, b), (c, d) in zip(around, around[1:]):
                yield (a, low, b), (c, low, d), (c, high, d)
                yield (a, low, b), (c, high, d), (a, high, b)

        box = box_around([Box((0, 0, 0), (4, 10, 4))])
        plain, belts = [*ring(0, 10)], [*ring(0, 3), *ring(3, 7), *ring(7, 10)]
        self.assertEqual(story_cuts.heights(plain, box), [])
        found = story_cuts.heights(belts, box)
        self.assertEqual([round(cut, 6) for cut in found], [3.0, 7.0])
        # Not at a sill that is on one side only, and not when there are enough already.
        sill = [corners for corners in ring(3, 5) if all(corner[2] == 0 for corner in corners)]
        self.assertEqual(story_cuts.heights([*plain, *sill], box), [])
        self.assertEqual(story_cuts.heights(belts, box, [1.2, 5.0, 8.5, 6.0]), [])

    def test_a_tower_on_a_wide_base_is_measured_by_its_own_width(self):
        def ring(low, high, size):
            around = (0, 0), (size, 0), (size, size), (0, size), (0, 0)
            for (a, b), (c, d) in zip(around, around[1:]):
                yield (a, low, b), (c, low, d), (c, high, d)
                yield (a, low, b), (c, high, d), (a, high, b)

        sizes = Listed([*ring(0, 1, 20.0), *ring(1, 10, 4.0)]).sizes(1, 0.0, 1.0)
        self.assertEqual((sizes[0], sizes[5]), ((20.0, 20.0), (4.0, 4.0)))
        tower = [*ring(0, 2, 20.0), *ring(2, 6, 4.0), *ring(6, 9, 4.0), *ring(9, 12, 4.0)]
        found = story_cuts.heights(tower, box_around([Box((0, 0, 0), (20, 12, 20))]))
        self.assertTrue({6.0, 9.0} <= {round(cut, 6) for cut in found}, found)

    def test_a_statue_stays_with_the_small_base_it_stands_on(self):
        base, statue = Box((0, 0, 0), (1, 2, 1)), Box((0.2, 2, 0.2), (0.8, 4, 0.8))
        bits = [(base, [0], 0), (statue, [1], 1)]
        self.assertEqual(model_parts._on_a_base(bits, [2.0], 0.1, 20.0), {1: 0})
        self.assertEqual(model_parts._on_a_base(bits, [], 0.1, 20.0), {})
        # Not when it touches something of its own floor too, like a wall beside it.
        wall = Box((0.8, 2, 0), (1.5, 5, 1)), [2], 2
        self.assertNotIn(1, model_parts._on_a_base([*bits, wall], [2.0], 0.1, 20.0))

    def test_a_ledge_all_round_is_a_cut(self):
        found = story_cuts.heights(self.WALLS, box_around([Box((0, 0, 0), (4, 4, 4))]))
        self.assertEqual(len(found), 1)
        self.assertAlmostEqual(found[0], 2.0, delta=0.1)

    def test_no_cut_beside_a_floor_line_or_without_walls(self):
        box = Box((0, 0, 0), (4, 4, 4))
        self.assertEqual(story_cuts.heights(self.WALLS, box, [2.3]), [])
        flat = [corners for corners in self.WALLS if len({point[1] for point in corners}) == 1]
        self.assertEqual(story_cuts.heights(flat, box), [])

    def test_a_cut_wall_opens_as_floors_of_one_mesh(self):
        split = model_parts.split(self.made(self.WALLS))
        (cuts, stories), = split.stories.values()
        self.assertEqual(split.parts, [stories])
        self.assertEqual([split.story_at(stories[0], height) for height in (1, 3)], stories)
        opened = Explosion(split, LAYERS)
        opened.open_to(1.0, at_once=True)
        below, above = (split.boxes[piece].at(opened.offsets[piece]) for piece in stories)
        self.assertGreater(above.low[1], below.high[1])
        self.assertEqual(split.boxes[stories[0]].high[1], cuts[0])

    def test_the_card_gets_each_story_with_its_ends_and_move(self):
        opened = Explosion(model_parts.split(self.made(self.WALLS)), LAYERS)
        opened.open_to(1.0, at_once=True)
        ((cut,), stories), = opened.split.stories.values()
        for number, ends in enumerate(((-gl_exploded.FAR, cut), (cut, gl_exploded.FAR))):
            texels = gl_exploded._texels(opened, number)
            own = texels[8 * (stories[0] + 1):8 * (stories[0] + 2)]
            for got, wanted in zip(own[4:6], ends):
                self.assertAlmostEqual(got / wanted, 1.0, places=5)
            self.assertAlmostEqual(own[1], opened.offsets[stories[number]][1], places=5)
            self.assertEqual(own[6], stories[number] + 1)
        self.assertGreater(texels[4], texels[5])        # lines and other pieces: drawn once


class PlacesTests(unittest.TestCase):
    """What the Layers view does with a place of several parts."""
    HOUSE = [((0, 0, 0), (4, 2, 4)), ((0, 2.01, 0), (4, 4, 4))]

    def test_ground_stays_and_buildings_move_level(self):
        ground = [((-2, -0.1, -2), (14, 0, 6))]
        shed = [((3.5, 0, 0), (9, 3, 4))]
        place = Explosion(model_parts.split(model((1, 7, ground), (2, 8, self.HOUSE),
                                                  (3, 9, shed))), LAYERS)
        place.open_to(place.parts_apart, at_once=True)
        self.assertEqual(place.offsets[0], (0.0, 0.0, 0.0))
        self.assertTrue(any(map(any, place.offsets)))
        self.assertTrue(all(offset[1] == 0.0 for offset in place.offsets))

    def test_a_tower_through_two_floors_is_cut_where_the_upper_one_starts(self):
        tower = ((4.01, 0, 0), (5.2, 4, 1.2))
        split = model_parts.split(model((1, 7, [*self.HOUSE, tower])))
        ((cuts, stories),) = split.stories.values()
        self.assertEqual(cuts, [2.01])
        opened = Explosion(split, LAYERS)
        opened.open_to(1.0, at_once=True)
        lower, upper = opened.way.group.units[0]
        self.assertTrue(stories[0] in lower and stories[1] in upper)
        boxes = opened.boxes()
        self.assertGreater(min(boxes[piece].low[1] for piece in upper),
                           max(boxes[piece].high[1] for piece in lower))

    def test_small_posts_through_two_floors_stay_whole_and_fly_off(self):
        for thick in (0.1, 0.005):      # the thin ones are strips
            posts = [((at, 1.5, 4.0), (at + thick, 2.6, 4.0 + thick)) for at in (0.5, 3.0)]
            split = model_parts.split(model((1, 7, [*self.HOUSE, *posts])))
            self.assertEqual(split.stories, {})
            flying = Explosion(split, LAYERS).way.fronts.things
            found = [split.things.box_of(thing) for thing in flying]
            self.assertEqual(sorted((round(box.low[0], 3), box.low[1], box.high[1])
                                    for box in found), [(0.5, 1.5, 2.6), (3.0, 1.5, 2.6)])

    def test_a_part_on_the_ground_area_of_a_building_is_one_with_it(self):
        stilts = [((1, -2, 1), (3, 0.2, 3))]
        place = Explosion(model_parts.split(model((1, 7, self.HOUSE), (2, 8, stilts))), LAYERS)
        self.assertEqual(place.way.group.units, [[[2], [0], [1]]])

    def test_the_yard_of_a_building_stays(self):
        pole, sign = [((6, -0.5, 1), (6.2, 4, 1.2))], [((1, 2.5, 4.1), (1.1, 6, 4.2))]
        place = Explosion(model_parts.split(model((1, 7, self.HOUSE), (2, 8, pole),
                                                  (3, 9, sign))), LAYERS)
        place.open_to(1.0, at_once=True)
        self.assertEqual(place.offsets[2], (0.0, 0.0, 0.0))
        self.assertIn(3, place.way.group.units[0][1])           # it hangs on the upper floor
        self.assertGreater(place.offsets[1][1], 0.0)
        self.assertEqual(set(place.held_with(1)), {1, 3})       # the floor, not the building
        self.assertEqual({key for key, _box in place.named_boxes()}, {(0, 0), (0, 1), (1, None)})
        labels = exploded_labels.PartLabels(None, None)
        for files, wanted in (({"pole": 1}, "pole"), ({"pole": 1, "tree": 2}, "tree")):
            labels.name(exploded_labels.Names(
                [Counter(), Counter(), Counter(files), Counter()], []))
            self.assertEqual(labels._text(place, (1, None)), wanted)

    def test_only_open_cuts_of_the_view_have_an_edge(self):
        wall = SimpleNamespace(triangles=[
            (((0, 0, 0), (4, 0, 0), (0, 4, 0)), None, 7),       # goes through both cuts
            (((0, 0, 0), (4, 0, 0), (0, 0, 4)), None, 7)])      # lies on the ground
        made = SimpleNamespace(piece_of=[0, 0], stories={0: ([1.0, 2.0], [0, 1, 2])},
                               boxes=[Box((0, 0, 0), (4, 1, 4)), Box((0, 1, 0), (4, 2, 4)),
                                      Box((0, 2, 0), (4, 4, 4))])
        edges = cut_edges.of(wall, made)
        self.assertEqual({x for ends in edges[0][0] for x, _z in ends}, {0.0, 3.0})
        self.assertEqual({x for ends in edges[0][1] for x, _z in ends}, {0.0, 2.0})
        still = (0.0, 0.0, 0.0)
        now = SimpleNamespace(split=made, offsets=[still] * 3, faded=[0.0] * 3)
        self.assertEqual(cut_edges.lines(edges, now), [])
        now.offsets = [still, still, (0.0, 5.0, 0.0)]
        heights = {round(point[1], 2) for line in cut_edges.lines(edges, now) for point in line}
        self.assertEqual(heights, {2.0, 7.0})
        now.faded = [0.85, 0.85, 0.0]
        self.assertEqual(len(cut_edges.lines(edges, now)), 1)
        self.assertIn("cut by", part_facts.origin(made, [1])[1])
        self.assertIn("not cut", part_facts.origin(made, [3])[1])

    def test_only_what_was_clicked_is_outlined(self):
        viewer = SimpleNamespace(explosion=Explosion(
            model_parts.split(model((1, 7, self.HOUSE))), LAYERS), selected_material=7)
        tool = exploded_tool.ExplodedTool(viewer)
        self.assertIsNone(tool.chosen_pieces())
        tool._clicked, tool._material = (0, 1), 7
        self.assertEqual(tool.chosen_pieces(), {1})
        viewer.selected_material = 8                    # chosen in the parts list
        self.assertIsNone(tool.chosen_pieces())

    def test_the_outline_is_drawn_with_a_table_of_its_own(self):
        gl, names = mock.Mock(), iter(range(1, 9))
        gl.glGenTextures.side_effect = lambda _count, made: setattr(made._obj, "value", next(names))
        moves = gl_exploded.PieceMoves(gl)
        explosion = Explosion(model_parts.split(model((1, 7, self.HOUSE))), LAYERS)
        moves.follow(explosion)

        def bound():
            return gl.glBindTexture.call_args.args[1]

        with moves.only(frozenset({1})):
            inside = bound()
            self.assertNotIn(inside, moves._textures)
        self.assertEqual(bound(), moves._textures[0])   # the picture's own again
        with moves.only(None):
            self.assertEqual(bound(), moves._textures[0])

    def test_the_mouse_shows_what_a_click_would_tell_about(self):
        explosion = Explosion(model_parts.split(model((1, 7, self.HOUSE))), LAYERS)
        later, yes = [], mock.Mock(get=lambda: True)
        viewer = mock.Mock(explosion=explosion, show_exploded=yes, show_part_names=yes,
                           _destroyed=False, after=lambda _ms, look: later.append(look))
        viewer._gl.pick.return_value, viewer._gl.picked_piece = 7, 1
        hover = exploded_tool.ExplodedTool(viewer).hover
        hover.moved(SimpleNamespace(x=5, y=5, state=0))
        self.assertEqual(later, [])                     # it is still together
        explosion.open_to(1.0, at_once=True)
        hover.moved(SimpleNamespace(x=5, y=5, state=0x100))
        self.assertEqual(later, [])                     # the mouse turns the model
        hover.moved(SimpleNamespace(x=5, y=5, state=0))
        self.assertEqual(hover.lines(), ())
        later.pop()()
        self.assertEqual(len(hover.lines()), 12)
        hover.left()
        self.assertEqual(hover.lines(), ())

    def test_escape_goes_back_step_by_step(self):
        split = model_parts.split(model((1, 7, self.HOUSE)))
        said = []
        viewer = SimpleNamespace(explosion=None, show_exploded=mock.Mock(get=lambda: True),
                                 select_material=said.append)
        tool = exploded_tool.ExplodedTool(viewer)
        tool.show_card = tool.choose = lambda *_args: None
        self.assertFalse(tool.go_back())
        viewer.explosion = Explosion(split, LAYERS)
        self.assertFalse(tool.go_back())
        tool._clicked = 0, 1
        self.assertEqual(len(tool._frame_of(0, 1)), 12)
        self.assertTrue(tool.go_back())
        self.assertEqual((tool._clicked, said), (None, [None]))
        viewer.explosion.open_alone(0, 1)
        self.assertTrue(tool.go_back())
        self.assertIsNone(viewer.explosion.part)
        self.assertFalse(tool.go_back())

    def test_a_tower_has_floors_of_its_own(self):
        hall, tower = Box((0, 0, 0), (6, 2, 6)), Box((1, 2, 1), (3.5, 4, 3.5))
        top, mast = Box((1, 4, 1), (3.5, 5, 3.5)), Box((2, 5, 2), (2.1, 6, 2.1))
        self.assertEqual(exploded_layers.floor_lines([hall, tower, top, mast])[0], [0, 2, 4])

    def test_a_click_after_the_names_still_finds_the_model(self):
        renderer = object.__new__(gl_viewer.GLMeshRenderer)
        renderer.gl, renderer.vao, renderer._post_vao = mock.Mock(), 5, 9
        renderer._name_tags = mock.Mock(draw=lambda _tags, vao, _width, _height:
                                        renderer.gl.glBindVertexArray(vao))
        renderer.name_tags = [("roof", (0, 0))]
        renderer._draw_name_tags(100, 50)
        self.assertEqual(renderer.gl.glBindVertexArray.call_args, mock.call(5))

    def test_height_counts_from_the_ground(self):
        cellar, roof = Box((0, -3, 0), (4, 2, 4)), Box((0, 2, 0), (4, 2.2, 4))
        self.assertEqual(exploded_layers.rise(box_around((cellar, roof))), 2.2)
        self.assertEqual(exploded_layers.floor_lines([cellar, roof])[0], [-3, 2])

    def test_a_part_of_small_bits_only_is_cut_as_a_whole(self):
        bricks = [((x, y, z), (x + 0.96, y + 0.96, z + 0.96)) for x in range(6)
                  for y in range(6) for z in range(6) if x in (0, 5) or z in (0, 5)]
        with mock.patch.object(story_cuts, "heights", return_value=[3.0]):
            split = model_parts.split(model((1, 7, bricks)))
        self.assertEqual(split.parts, [[0, 1]])
        self.assertEqual([box.low[1] for box in split.boxes], [0, 3])

    def test_a_mesh_that_is_placed_again_counts_like_one_of_its_own(self):
        placed = ((1, 7, HOUSE), (2, 8, YARD), (3, 7, HOUSE), (4, 8, YARD))
        whole = model(*placed)
        copied = model(*placed, shared_runs=[
            shared_geometry.Run(0, 48, 0, 0), shared_geometry.Run(48, 12, 48, 0),
            shared_geometry.Run(60, 48, 0, 1), shared_geometry.Run(108, 12, 48, 1)])
        # A crowd: each person is one piece, the yards are another.
        split = model_parts.Split(array("H", [0] * 48 + [1] * 12 + [2] * 48 + [1] * 12),
                                  [[0], [1], [2]], [Box((0, 0, -0.1), (7, 5, 7))] * 3, [])
        one, two = (exploded_labels.names_of(made, split) for made in (whole, copied))
        for name in ("files", "materials", "triangles", "names", "seen", "plants"):
            self.assertEqual(getattr(one, name), getattr(two, name), name)
        for own, other in zip(one.surface, two.surface):
            self.assertEqual(own.keys(), other.keys())
            for material, area in own.items():
                self.assertAlmostEqual(area, other[material])

    def test_a_piece_on_one_joint_is_measured_like_one_on_several(self):
        turned = [0, 0, -1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 50.0, 0, 0, 1]
        one = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]
        # Joint 2 stands where joint 1 does, so both skins mean the same place.
        found = []
        for other in (1, 2):
            made = model((1, 7, HOUSE), skin=object())
            made.vertex_skin = [((joint, 0, 0, 0), (1.0, 0.0, 0.0, 0.0))
                                for _corner in range(48) for joint in (1, other, 1)]
            found.append(model_parts.split(made, [one, turned, turned]))
        for name in ("piece_of", "parts", "boxes", "stories"):
            self.assertEqual(getattr(found[0], name), getattr(found[1], name), name)
