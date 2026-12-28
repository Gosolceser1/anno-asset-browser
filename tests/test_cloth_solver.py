"""rust/cloth steps a cloth as Python does, number for number (cloth_solver), in both games."""
import math
import os
import random
import sys
import unittest
from array import array
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import cloth  # noqa: E402
import cloth_1800  # noqa: E402
import cloth_solver  # noqa: E402
import engine_runtime  # noqa: E402
from tests import test_cloth_117  # noqa: E402
from tests import test_cloth_1800  # noqa: E402
from tests.test_cloth_1800 import FRAME, grid, top_pinned  # noqa: E402

TURNED = [0.0, 0.0, -1.5, 0.0, 0.0, 1.5, 0.0, 0.0, 1.5, 0.0, 0.0, 0.0, 4.0, 2.0, -7.0, 1.0]
STRIDE = 8


def mesh():
    """A banner that does not hang quite straight, so that nothing cancels out."""
    chance = random.Random(4)
    positions, triangles, colours = grid(6, 7, 0.25, top_pinned)
    return cloth.ClothMesh([tuple(v + chance.uniform(-0.03, 0.03) for v in p)
                            for p in positions], triangles, colours)


def winds(steps):
    """The frame times and winds of some *steps*, among them a flight and a very long frame."""
    chance = random.Random(9)
    for number in range(steps):
        wind = chance.uniform(-2, 2), 0.0, chance.uniform(-2, 2)
        if 20 < number < 35:
            wind = cloth.Felt(wind, (0.4, 0.0, 0.1), (0.0, 3.0, number / 5), (0.0, -1.0, 0.0))
        yield (1.0 if number == 15 else FRAME * chance.uniform(0.5, 2.0)), wind


@unittest.skipUnless(cloth_solver.compiled(), "rust/cloth is not built")
class SameAsPythonTests(test_cloth_117.WithNumbers):
    def both(self, make):
        """The state that *make* gives: in the library, and in Python."""
        fast = make()
        with mock.patch.object(cloth_solver, "_library", return_value=None):
            slow = make()
        self.assertIsInstance(fast.solver, cloth_solver._Compiled)
        self.assertIsInstance(slow.solver, cloth_solver.Listed)
        return fast, slow

    def the_same(self, fast, slow, steps=60):
        chance = random.Random(2)
        count = len(fast.mesh.rest)
        corners = tuple(chance.randrange(2 * count) for _corner in range(300))
        for dt, wind in winds(steps):
            fast.step(dt, wind)
            slow.step(dt, wind)
            self.assertEqual(repr(fast.solver.particles()), repr(slow.solver.particles()))
            self.assertEqual(repr(fast.residual), repr(slow.residual))
            written = [array("f", bytes(4 * STRIDE * len(corners))) for _ in "ab"]
            for state, data in zip((fast, slow), written):
                state.show(corners, STRIDE, data)
            self.assertEqual(*(data.tobytes() for data in written))
        self.assertEqual(fast.resets, slow.resets)

    def test_1800(self):
        fast, slow = self.both(lambda: cloth_1800.ClothState(
            mesh(), cloth_1800.ClothParams(gravity=0.05, wind_strength=2.0)))
        self.the_same(fast, slow)
        self.assertNotEqual(fast.pos, fast.mesh.rest)

    def test_117_and_what_it_hangs_on(self):
        half = math.sqrt(0.5)
        shapes = [
            {"kind": "sphere", "turn": (0, 0, 0, 1), "at": (0.4, -0.6, 0.1), "scale": 0.3,
             "size": []},
            {"kind": "cylinder", "turn": (0, 0, half, half), "at": (0.5, -1.0, -0.1),
             "scale": 1.0, "size": [1.0, 0.15]},
            {"kind": "box", "turn": (0, half, 0, half), "at": (1.0, -1.2, 0.2), "scale": 0.5,
             "size": [0.3, 0.2, 0.4]},
            {"kind": "plane", "turn": (0, 0, 0, 1), "at": (0, -1.45, 0), "scale": 1.0,
             "size": []}]
        for number, own in enumerate(([], shapes[:1], shapes[1:2], shapes[2:3], shapes[3:],
                                      shapes)):
            with self.subTest(number=number):
                fast, slow = self.both(lambda own=own: test_cloth_117.cloth_117.ClothState(
                    mesh(), cloth.ClothParams(gravity=0.05), TURNED, colliders=own))
                self.the_same(fast, slow)

    def test_1800_and_what_it_hangs_on(self):
        shapes = test_cloth_1800.cloth_colliders.prepared(test_cloth_1800.SHAPES, 0.1, 0.002)
        unmoved = (1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 0, -1.0, 0, 1.0)
        for shape in shapes:
            with self.subTest(kind=shape.kind):
                own = [shape.placed(unmoved)]
                fast, slow = self.both(lambda own=own: cloth_1800.ClothState(
                    mesh(), cloth_1800.ClothParams(gravity=0.05), colliders=own))
                self.the_same(fast, slow)

    def test_one_that_breaks_begins_anew_in_both(self):
        box = {"kind": "box", "turn": (0, 0, 0, 1), "at": mesh().rest[20], "scale": 1.0,
               "size": [0.2, 0.2, 0.2]}
        fast, slow = self.both(lambda: test_cloth_117.cloth_117.ClothState(
            mesh(), cloth.ClothParams(), TURNED, colliders=[box]))
        for state in (fast, slow):
            for _ in range(9):
                state.step(FRAME)
        self.assertGreater(fast.resets, 0)
        self.assertEqual(fast.resets, slow.resets)

    def test_many_at_once_go_as_each_alone(self):
        def cloths():
            return [cloth_1800.ClothState(mesh(), cloth.ClothParams()) for _each in range(40)]
        together, alone = cloths(), cloths()
        for dt, wind in winds(30):
            cloth_solver.step_all([(own.solver, own.next_step(dt, wind)) for own in together])
            for own in alone:
                own.step(dt, wind)
        for own, other in zip(together, alone):
            self.assertEqual(own.pos, other.pos)
            self.assertEqual(own.residual, other.residual)

    def test_the_same_cloth_twice_at_once_is_refused(self):
        own = cloth_1800.ClothState(mesh(), cloth.ClothParams())
        before = own.pos
        with self.assertRaises(RuntimeError):
            cloth_solver.step_all([(own.solver, own.next_step(FRAME, (1.0, 0.0, 0.0)))] * 2)
        self.assertEqual(own.pos, before)

    def test_corners_that_do_not_fit_are_told(self):
        fast, _slow = self.both(lambda: cloth_1800.ClothState(mesh(), cloth_1800.ClothParams()))
        with self.assertRaises(RuntimeError):
            fast.show((0, 1, 10 ** 6), STRIDE, array("f", bytes(4 * 3 * STRIDE)))


class StepLimitTests(unittest.TestCase):
    def test_each_game_has_its_own_in_its_exe(self):
        for game, rules in (("1800", cloth_1800), ("117", test_cloth_117.cloth_117)):
            with self.subTest(game=game):
                if not engine_runtime.executable_path(game, engine_runtime.installed_root(game)):
                    self.skipTest(f"Anno {game} is not installed")
                self.assertGreater(rules.step_limit(), 0)


if __name__ == "__main__":
    unittest.main()
