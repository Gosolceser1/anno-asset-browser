"""Boxes that hit each other on the card."""
import math
import os
import sys
import unittest
from array import array

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import rigid_bodies  # noqa: E402
import tumbling  # noqa: E402
from test_plant_wind_1800 import gl_host  # noqa: E402

UPRIGHT = (0.0, 0.0, 0.0, 1.0)
PULL = 0.95


class CollisionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.root, cls.renderer = gl_host()
        said = []
        cls.program = rigid_bodies.program_of(cls.renderer.gl, lambda *a, **k: said.append((a, k)))
        if not cls.program:
            raise unittest.SkipTest(str(said))

    @classmethod
    def tearDownClass(cls):
        cls.renderer.gl.glDeleteProgram(cls.program)
        cls.renderer.destroy()
        cls.root.destroy()

    def film(self, bodies, places, seconds=3.0):
        keys = array("f", [value for place in places for value in (*place, 0.0, *UPRIGHT)])
        return rigid_bodies.Bake(self.renderer.gl, self.program, bodies, keys, 0.0, PULL,
                                 seconds).finish()

    def test_a_box_falls_as_a_stone_does_and_lies_still(self):
        film = self.film([rigid_bodies.Body((.05, .05, .05), 1.0, 0.5)], [(0.0, 0.5, 0.0)])
        self.assertAlmostEqual(film.pose(0, 0.4)[0][1], 0.5, 5)
        self.assertAlmostEqual(film.pose(0, 1.0)[0][1], 0.5 - 0.5 * PULL * 0.25, 2)
        (x, y, z), turn = film.pose(0, 3.0)
        self.assertAlmostEqual(y, 0.05, 2)
        self.assertLess(math.hypot(x, z), 0.01)
        self.assertLess(math.dist(film.pose(0, 2.8)[0], (x, y, z)), 1e-3)
        lands = 0.5 + math.sqrt(2 * 0.45 / PULL)
        hits = film.hits(0, 0.3)
        self.assertAlmostEqual(hits[0][0], lands, 1)

    def test_the_first_use_leaves_no_error_and_the_program_as_it_was(self):
        self.renderer.gl.glGetError()
        rigid_bodies.use_once(self.renderer.gl, self.program)
        self.assertEqual(self.renderer.gl.glGetError(), 0)
        film = self.film([rigid_bodies.Body((.05, .05, .05), 1.0, 0.0)], [(0.0, 0.3, 0.0)])
        self.assertAlmostEqual(film.pose(0, 3.0)[0][1], 0.05, 2)

    def test_one_that_falls_on_another_lies_on_it_and_not_in_it(self):
        film = self.film([rigid_bodies.Body((.2, .05, .2), 4.0, 0.0),
                          rigid_bodies.Body((.05, .05, .05), 1.0, 0.0)],
                         [(0.0, 0.05, 0.0), (0.02, 0.4, 0.01)])
        self.assertGreater(film.pose(1, 3.0)[0][1], 0.135)
        lowest = min(film.pose(1, step / 60)[0][1] for step in range(180))
        self.assertGreater(lowest, 0.13)

    def test_one_that_flies_pushes_what_stands_free_and_stops_at_what_is_fixed(self):
        still = rigid_bodies.Body((.05, .05, .05), 1.0, 0.0)
        flies = still._replace(speed=(1.0, 0.0, 0.0))
        film = self.film([flies, still], [(0.0, 0.05, 0.0), (0.2, 0.05, 0.0)], 1.0)
        self.assertGreater(film.pose(1, 1.0)[0][0], 0.22)
        self.assertGreater(film.pose(1, 1.0)[0][0] - film.pose(0, 1.0)[0][0], 0.09)
        fixed = still._replace(free=math.inf)
        film = self.film([flies, fixed], [(0.0, 0.05, 0.0), (0.2, 0.05, 0.0)], 1.0)
        self.assertAlmostEqual(film.pose(1, 1.0)[0][0], 0.2, 6)
        self.assertLess(film.pose(0, 1.0)[0][0], 0.115)

    def test_a_wall_holds_together_until_it_hits_the_ground_and_breaks_there(self):
        wall = [rigid_bodies.Body((.1, .1, .02), 1.0, 0.0, spin=(0.0, 0.0, 0.8),
                                  beside=(-1, -1, -1, 1, -1, -1), bonds=1 << 3),
                rigid_bodies.Body((.1, .1, .02), 1.0, 0.0, spin=(0.0, 0.0, 0.8),
                                  speed=(0.0, 0.16, 0.0),
                                  beside=(0, -1, -1, -1, -1, -1), bonds=1 << 0)]
        film = self.film(wall, [(-0.1, 0.8, 0.0), (0.1, 0.8, 0.0)])

        def bent(seconds):
            one, two = film.pose(0, seconds)[1], film.pose(1, seconds)[1]
            return 2 * math.acos(min(1.0, abs(sum(a * b for a, b in zip(one, two)))))
        self.assertLess(max(bent(step / 60) for step in range(50)), 0.05)
        apart = math.dist(film.pose(0, 3.0)[0], film.pose(1, 3.0)[0])
        self.assertTrue(bent(3.0) > 0.05 or apart > 0.21, (bent(3.0), apart))

    def test_a_house_of_cards_comes_to_rest_without_anything_in_the_ground(self):
        bodies, places = [], []
        for floor in range(5):
            for x in (-0.12, 0.12):
                bodies.append(rigid_bodies.Body((.015, .05, .12), 1.0, 0.1))
                places.append((x, 0.05 + 0.12 * floor, 0.0))
            bodies.append(rigid_bodies.Body((.14, .01, .12), 2.0, 0.1, spin=(0.3, 0.0, 0.9)))
            places.append((0.0, 0.11 + 0.12 * floor, 0.0))
        film = self.film(bodies, places, 5.0)
        for number, body in enumerate(bodies):
            place, turn = film.pose(number, 5.0)
            half = max(abs(tumbling.turned([a * b for a, b in zip(body.half, corner)], turn)[1])
                       for corner in ((1, 1, 1), (-1, 1, 1), (1, 1, -1), (-1, 1, -1)))
            self.assertGreater(place[1] - half, -0.012)
            self.assertLess(math.dist(film.pose(number, 4.8)[0], place), 0.01)
            self.assertLess(math.hypot(place[0], place[2]), 1.0)


if __name__ == "__main__":
    unittest.main()
