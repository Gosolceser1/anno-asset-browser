"""What comes off the walls of each floor in the Layers view."""
import math
import sys
import unittest
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "app"))

import exploded_motion  # noqa: E402
import floor_fronts  # noqa: E402
import floors_rise  # noqa: E402
import model_parts  # noqa: E402
from exploded_layout import LAYERS, OUTWARD, box_around  # noqa: E402
from exploded_motion import Explosion  # noqa: E402
from exploded_tool import distance_for, picture_middle, picture_size  # noqa: E402
from tests.test_exploded_view import model  # noqa: E402

HOUSE = [((0, 0, 0), (4, 2, 4)), ((0, 2.01, 0), (4, 4, 4))]
LAMP = ((2.0, 3.0, 4.05), (2.3, 3.4, 4.2))
COLUMN = ((1.0, 2.2, 4.0), (1.2, 3.6, 4.2))
STATUE = ((1.9, 2.2, 1.9), (2.1, 3.6, 2.1))


def opened(*more):
    split = model_parts.split(model((1, 7, [*HOUSE, LAMP]), *more))
    return Explosion(split, LAYERS)


class FloorFrontsTests(unittest.TestCase):
    def setUp(self):
        self.place = opened((2, 8, [COLUMN]), (3, 9, [STATUE]))
        boxes = self.place.split.boxes
        self.column = next(piece for piece in self.place.way.fronts.ways
                           if boxes[piece].low[2] == COLUMN[0][2])
        self.statue = next(piece for piece in self.place.way.fronts.ways
                           if boxes[piece].low[2] == STATUE[0][2])

    def test_what_is_outside_flies_out_what_is_inside_up_and_the_walls_stay(self):
        fronts = self.place.way.fronts.ways
        self.assertEqual(set(fronts), {self.column, self.statue})
        _across, up, out = fronts[self.column]
        self.assertGreater(out, up)
        across, up, out = fronts[self.statue]
        self.assertGreater(up, math.hypot(across, out))

    def test_the_camera_holds_what_bursts_off_a_house_that_is_alone(self):
        self.place = opened((2, 8, [COLUMN]), (3, 9, [STATUE]), (4, 5, [((9, 0, 0), (13, 3, 4))]))
        self.place.open_to(1.0, at_once=True)
        self.place.open_alone(0)
        for moment in range(200):
            self.place.step(moment * 0.05)
        held, boxes = box_around(self.place.arranged_boxes()), self.place.boxes()
        flying = [boxes[piece] for piece in self.place.way.fronts.ways]
        self.assertGreater(box_around(flying).diagonal, 0.0)
        self.assertEqual(box_around([held, *flying]), held)

    def test_nothing_flies_into_the_ground(self):
        low = ((1.0, 0.1, 4.0), (1.2, 0.5, 4.2))
        fronts = opened((2, 8, [low])).way.fronts.ways
        self.assertTrue(fronts)
        self.assertGreaterEqual(min(way[1] for way in fronts.values()), 0.0)

    def test_a_lamp_flies_on_from_a_wall_that_flies(self):
        wall = ((0.5, 2.2, 4.2), (3.5, 3.8, 4.4))
        lamp = ((2.0, 3.0, 4.45), (2.3, 3.4, 4.6))
        place = opened((2, 8, [wall, lamp]))
        fronts, things = place.way.fronts, place.split.things
        thing = next(number for number in fronts.things
                     if things.box_of(number).low[2] == lamp[0][2])
        host, way = fronts.things[thing]
        self.assertIn(host, fronts.ways)
        self.assertGreater(way[2], 0.0)

    def test_tiny_bits_stay_on_their_wall_and_are_no_confetti(self):
        wall = ((0.5, 2.2, 4.2), (3.5, 3.8, 4.4))
        bits = [((x, 3.0, 4.45), (x + 0.1, 3.1, 4.55)) for x in (1.0, 2.0, 3.0)]
        place = opened((2, 8, [wall, *bits]))
        fronts, things = place.way.fronts, place.split.things
        self.assertFalse([number for number in fronts.things
                          if things.box_of(number).diagonal < 0.3])
        self.assertEqual(len({fronts.ways[piece] for piece in fronts.ways
                              if place.split.boxes[piece].low[2] > 4.1}), 1)

    def test_the_floor_leaves_first(self):
        ways = [self.place.way.offsets(amount)[self.column] for amount in (0.0, 0.3, 1.0)]
        self.assertEqual(ways[0], (0.0, 0.0, 0.0))
        self.assertEqual(ways[1][2], 0.0)
        self.assertGreater(ways[1][1], 0.0)
        self.assertGreater(ways[2][2], 0.0)

    def test_each_step_of_the_slider_moves_a_little(self):
        ways = [self.place.way.offsets(step / 100.0) for step in range(101)]
        most = max(math.dist(way, (0.0, 0.0, 0.0)) for way in ways[-1])
        self.assertGreater(ways[10][self.column][1], 0.0)
        for old, new in zip(ways, ways[1:]):
            moved = [math.dist(a, b) for a, b in zip(old, new)]
            self.assertLess(max(moved), 0.06 * most)

    def test_the_camera_has_room_for_all_that_flies(self):
        self.place.open_to(1.0, at_once=True)
        room = box_around(self.place.arranged_boxes())
        for thing in self.place.way.fronts.things:
            box = self.place.thing_box(thing)
            self.assertTrue(all(a <= b + 1e-6 for a, b in zip(room.low, box.low)))
            self.assertTrue(all(a >= b - 1e-6 for a, b in zip(room.high, box.high)))

    def test_a_floor_is_up_before_its_pieces_fly(self):
        for wait in (0.0, 0.5, 1.0):
            starts = floor_fronts.BURSTS + floor_fronts.LAST * wait
            self.assertAlmostEqual(floor_fronts.share_at(starts, wait), 0.0)
            up = exploded_motion._started(self.place.way.fronts.lifted(starts), wait)
            self.assertGreater(up, 0.99)
        self.assertEqual(floor_fronts.share_at(1.0, 1.0), 1.0)

    def test_other_directions_have_none(self):
        self.place.turn_to(OUTWARD)
        self.assertEqual(self.place.way.fronts, floor_fronts.Fronts())

    def test_opening_ends_where_the_slider_does_and_closing_ends_at_home(self):
        rise, fall = floors_rise.Rise(3, False), floors_rise.Fall(3, False)
        self.assertEqual([rise.front(wait) for wait in (0.0, 1.0)], [0.0, 0.0])
        self.assertEqual([fall.front(wait) for wait in (0.0, 1.0)], [1.0, 1.0])
        rise.step(rise.seconds)
        fall.step(fall.seconds)
        for wait in (0.0, 0.5, 1.0):
            self.assertAlmostEqual(rise.front(wait), 1.0)
            self.assertAlmostEqual(fall.front(wait), 0.0)

    def test_fronts_are_back_before_their_floor_hits(self):
        fall = floors_rise.Fall(2, False)
        fall.step(floors_rise.DOWN * floors_rise.HITS * 0.9)
        self.assertEqual(fall.front(1.0), 0.0)
        self.assertGreater(fall.floor(1.0), 0.0)

    def test_the_name_of_a_floor_stays_at_its_walls(self):
        self.place.open_to(1.0, at_once=True)
        part, unit = self.place.place_of(self.column)
        ring = self.place.way.group.boxes[part][unit]
        self.assertAlmostEqual(self.place.box_of(part, unit).high[2], ring.high[2])

    def test_a_light_goes_with_the_thing_it_is_on(self):
        split = self.place.split
        thing, (piece, _way) = next(iter(self.place.way.fronts.things.items()))
        self.place.open_to(1.0, at_once=True)
        way = self.place.carry("lamp", split.things.box_of(thing).middle)
        self.assertNotEqual(way, self.place.offsets[piece])

    def test_the_camera_is_told_of_the_outermost_of_all_that_flies(self):
        self.place.open_to(1.0, at_once=True)
        told = box_around(self.place.arranged_boxes())
        things, offsets = self.place.split.things, self.place.offsets
        every = [box.at(way) for box, way in zip(self.place.split.boxes, offsets)]
        every += [things.box_of(thing).at(tuple(a + b for a, b in zip(offsets[piece], way)))
                  for thing, (piece, way) in self.place.way.fronts.things.items()]
        for mine, all_of_them in ((told.low, box_around(every).low),
                                  (told.high, box_around(every).high)):
            for a, b in zip(mine, all_of_them):
                self.assertAlmostEqual(a, b)

    def test_the_picture_is_filled_from_edge_to_edge(self):
        some = [(-1.0, -4.0, 2.0), (3.0, 1.0, -1.0), (0.0, 2.0, 0.0)]
        flat = [(x, 1.0, nearer) for x, _y, nearer in some]
        # A long hall that points at the camera, and a rock beside its far end.
        hall = [*product((-2.0, 2.0), (0.0, 3.0), (20.0, -20.0)), (20.0, 0.0, -18.0)]
        for seen in (some, flat, hall, [(5.0, 1.0, 3.0), (5.0, 1.0, -3.0)]):
            with self.subTest(seen):
                across, up = picture_middle(seen, 0.4)
                moved = [(x - across, y - up, nearer) for x, y, nearer in seen]
                away = distance_for(moved, 0.4)
                shown = [[one[side] / max(1e-6, away - one[2]) for one in moved]
                         for side in (0, 1)]
                for side in shown:
                    self.assertAlmostEqual(max(side), -min(side))
                if seen[0][0] != seen[1][0]:        # not one behind the other
                    self.assertAlmostEqual(max(map(max, shown)), 0.4)
                    self.assertAlmostEqual(picture_size(moved, away), 0.4)


if __name__ == "__main__":
    unittest.main()
