"""Details of the exploded view: plants, tall models, where names' lines end."""
import math
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))
sys.path.insert(0, str(Path(__file__).resolve().parent))

import cut_edges
import exploded_motion
import gl_exploded
import model_parts
import small_things
import surface_points
from exploded_layout import LAYERS, OUTWARD, Box, box_around
from test_exploded_view import model

CLUMPS = [((x, 0, z), (x + 1, 2, z + 1)) for x in (0, 3) for z in (0, 3)]
LEAVES = {5: {"plant_wind": True}}


class PlantTests(unittest.TestCase):
    def test_a_bush_among_other_things_stays_whole(self):
        field = model((1, 4, [((-1, -0.1, -1), (5, 0, 5))]), (2, 5, CLUMPS), material_info=LEAVES)
        self.assertEqual([len(own) for own in model_parts.split(field).parts], [1, 1])

    def test_a_bush_alone_can_be_taken_apart(self):
        bush = model((2, 5, CLUMPS), material_info=LEAVES)
        self.assertEqual(len(model_parts.split(bush).parts[0]), 4)

    def test_a_field_is_lifted_off_its_ground(self):
        field = model((1, 4, [((-1, -0.1, -1), (5, 0, 5))]), (2, 5, CLUMPS), material_info=LEAVES)
        way = exploded_motion.plan(model_parts.split(field), LAYERS)
        ground, plants = way.offsets(1.0)
        self.assertEqual(ground, (0.0, 0.0, 0.0))
        self.assertGreater(plants[1], 0.0)


class CutLineTests(unittest.TestCase):
    def test_leaves_in_a_cut_wall_get_no_line(self):
        wall = model((1, 4, [((0, 0, 0), (4, 6, 4))]), (1, 5, [((5, 2, 0), (6, 4, 1))]))
        split = SimpleNamespace(piece_of=[0] * len(wall.triangles),
                                stories={0: ([3.0], [0, 1])})
        every = len(cut_edges.of(wall, split)[0][0])
        wall.material_info = LEAVES
        self.assertEqual(len(cut_edges.of(wall, split)[0][0]), every - 8)


class TallTests(unittest.TestCase):
    LEGS = [((0, 0, 0), (0.1, 20, 1)), ((0.5, 0, 0), (0.6, 20, 1))]

    def test_a_tall_thin_model_opens_far_enough_to_be_seen(self):
        split = model_parts.split(model((1, 1, self.LEGS)))
        for direction in (OUTWARD, LAYERS):
            furthest = max(math.hypot(*way) for way in
                           exploded_motion.plan(split, direction).offsets(1.0))
            self.assertAlmostEqual(furthest, exploded_motion.LEAST_WAY * math.dist(
                (0, 0, 0), (0.6, 20, 1)))


class SmallThingTests(unittest.TestCase):
    """A room with a basket (woven of two bits) and a tablet on its front wall."""
    BASKET = [((1, 1, 6), (1.5, 1.5, 6.3)), ((1.05, 1.05, 6.05), (1.45, 1.45, 6.3))]
    TABLET = ((4, 1, 6), (4.4, 1.3, 6.2))
    ROOM = [((0, 0, 0), (6, 3, 6)), ((0, 3.1, 0), (6, 5, 6))]

    def setUp(self):
        self.model = model((1, 1, self.ROOM), (1, 2, [*self.BASKET, self.TABLET]))
        self.split = model_parts.split(self.model)
        self.explosion = exploded_motion.Explosion(self.split, OUTWARD)
        self.explosion.open_to(1.0, at_once=True)
        self.basket, self.tablet = (self.split.things.numbers[at] for at in (24, 48))

    def settle(self):
        for moment in range(200):
            self.explosion.step(moment * 0.05)

    def test_each_has_a_number_and_belongs_to_its_wall(self):
        things = self.split.things
        self.assertEqual((len(self.split.boxes), len(things.hosts)), (2, 2))
        self.assertEqual(things.triangles_of(self.basket), list(range(24, 48)))
        for number in {*things.numbers, 999}:       # looked up, not searched for each time
            self.assertEqual(things.triangles_of(number), [
                at for at, own in enumerate(things.numbers) if own == number])
        self.assertEqual({things.piece_of(self.basket), things.piece_of(self.tablet)}, {0})
        self.assertEqual(self.split.piece_of[24], 0)

    def test_a_double_click_shows_it_alone_and_leads_back_over_its_wall(self):
        inside = self.explosion.next_inside(self.basket)
        self.assertEqual(inside, (0, 0, None, self.basket))
        self.explosion.open_alone(*inside)
        self.settle()
        self.assertEqual(set(self.explosion.faded), {exploded_motion.FADED})
        texels = gl_exploded._texels(self.explosion, 0)
        self.assertEqual(texels[self.basket * 8 + 11], 0.0)
        self.assertAlmostEqual(texels[self.tablet * 8 + 11], exploded_motion.FADED, 5)
        self.assertTrue(self.explosion.back_inside())
        self.assertEqual((self.explosion.part, self.explosion.unit), (0, 0))
        self.assertFalse(self.explosion.back_inside())

    def test_they_come_off_a_wall_that_is_alone_and_go_back(self):
        self.explosion.open_alone(0, 0)
        self.settle()
        for thing in (self.basket, self.tablet):
            x, y, z = self.explosion.offset_of(thing)
            self.assertEqual((x, y), (0.0, 0.0))
            self.assertAlmostEqual(z, small_things.WAY_OFF * self.split.boxes[0].diagonal)
        self.explosion.open_alone(None)
        self.settle()
        self.assertFalse(any(map(any, self.explosion.things_moved.values())))

    def test_a_name_keeps_clear_of_what_goes_with_its_part(self):
        self.settle()
        key, goal = (self.explosion.place_of(0)[0], None), self.explosion.goal()
        reach, things = self.explosion.reach_named(key, goal), self.explosion.split.things
        its = [self.explosion.box_named(key, goal), *(
            self.explosion.thing_box(thing) for thing in things.on(0))]
        self.assertEqual(box_around([reach, *its]), reach)
        self.assertNotEqual(reach, its[0])

    def test_the_camera_holds_all_that_comes_off_a_wall_that_is_alone(self):
        self.explosion.open_alone(0, 0)
        self.settle()
        held = box_around(self.explosion.arranged_boxes())
        shown = [self.explosion.piece_box(0), *map(
            self.explosion.thing_box, (self.basket, self.tablet))]
        self.assertGreater(box_around(shown).high[2], self.explosion.piece_box(0).high[2])
        self.assertEqual(box_around([held, *shown]), held)

    def test_floors_open_before_what_is_on_them(self):
        layers = exploded_motion.Explosion(self.split, LAYERS)
        layers.open_to(1.0, at_once=True)
        self.assertIsNone(layers.next_inside(self.basket))

    def test_a_hand_moves_one_that_came_off(self):
        self.explosion.open_alone(0, 0)
        self.settle()
        self.assertEqual(self.explosion.held_with(self.basket), [self.basket])
        before = self.explosion.offset_of(self.basket)
        self.explosion.pull([self.basket], (0.0, 2.0, 0.0))
        self.assertAlmostEqual(self.explosion.offset_of(self.basket)[1], before[1] + 2.0)
        self.assertEqual(self.explosion.offset_of(self.tablet)[1], before[1])


class TouchTests(unittest.TestCase):
    def test_a_line_ends_on_the_surface_and_not_beside_it(self):
        # Two posts in opposite corners: the middles of all sides of the box
        # around them are in the air.
        posts = model((1, 1, [((0, 0, 0), (1, 4, 1)), ((9, 0, 9), (10, 4, 10))]))
        split = model_parts.split(posts)
        points = surface_points.points_of(posts, split)
        still = [(0.0, 0.0, 0.0)] * len(split.boxes)
        around = Box((0, 0, 0), (10, 4, 10))
        for side in surface_points.sides(around):
            x, y, z = surface_points.nearest(side, range(len(split.boxes)), points, still, around)
            self.assertTrue(0 <= y <= 4)
            self.assertTrue(max(x, z) <= 1 or min(x, z) >= 9, (x, z))

    def test_it_goes_with_the_piece_and_keeps_its_side_without_one(self):
        points, box = [((1.0, 1.0, 1.0),)], Box((4, 0, 0), (6, 2, 2))
        self.assertEqual(surface_points.nearest((6, 1, 1), [0], points, [(4.0, 0.0, 0.0)], box),
                         (5.0, 1.0, 1.0))
        self.assertEqual(surface_points.nearest((6, 1, 1), [0], points, [(9.0, 0.0, 0.0)], box),
                         (6, 1, 1))


if __name__ == "__main__":
    unittest.main()
