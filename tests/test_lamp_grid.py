"""Every lamp lights the scene, through cells that list the lamps near a point."""
import math
import pathlib
import random
import sys
import unittest
from unittest import mock

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "app"))

import lamp_grid  # noqa: E402
import lamp_rules_1800  # noqa: E402

GAME_CELLS = (32, 16, 16)


def listed(grid):
    """All lamps in its lists, one cell's after another's."""
    slots = [slot for pair in grid.pairs for slot in (pair & 0xFFFF, pair >> 16)]
    return slots[:grid.many]


def lamps_at(grid, point):
    """The lamps the shader tests at *point* (lamp_cell and listed_lamp)."""
    cells, lists = grid.packed()
    at = [min(max(math.floor((point[i] - grid.low[i]) * grid.scale[i]), 0), grid.counts[i] - 1)
          for i in range(3)]
    entry = cells[at[0] + grid.counts[0] * (at[1] + grid.counts[1] * at[2])]
    first, count = entry >> 16, entry & 0xFFFF
    return [lists[i >> 1] >> 16 if i & 1 else lists[i >> 1] & 0xFFFF
            for i in range(first, first + count)]


class GridTests(unittest.TestCase):
    def scene(self, count, size, reach, seed=1):
        pick = random.Random(seed)
        return [([pick.uniform(-side, side) for side in size], pick.uniform(*reach))
                for _ in range(count)]

    def assert_nothing_missing(self, spheres, grid, size, seed=2):
        pick = random.Random(seed)
        for _ in range(3000):
            point = [pick.uniform(-side, side) for side in size]
            near = {slot for slot, (at, reach) in enumerate(spheres)
                    if math.dist(at, point) <= reach}
            self.assertLessEqual(near, set(lamps_at(grid, point)))

    def test_no_lamp_in_reach_is_missing(self):
        for size in ((40, 8, 60), (5, 30, 5), (80, 1, 80)):
            spheres = self.scene(194, size, (0.5, 12.0))
            self.assert_nothing_missing(spheres, lamp_grid.Grid(spheres, GAME_CELLS), size)

    def test_cells_leave_out_far_lamps(self):
        spheres = self.scene(194, (60, 8, 60), (1.0, 6.0))
        grid = lamp_grid.Grid(spheres, GAME_CELLS)
        self.assertLess(grid.many / len(grid.cells), 20)

    def test_the_compiled_library_makes_the_same_blocks(self):
        for count, reach in ((0, (1.0, 2.0)), (1, (1.0, 2.0)), (194, (0.5, 9.0)),
                             (600, (20.0, 40.0))):
            spheres = self.scene(count, (40, 8, 60), reach, seed=count)
            spheres[1:2] = [None]
            with self.subTest(count=count):
                own = lamp_grid.Grid(spheres, GAME_CELLS)
                with mock.patch.object(lamp_grid.figure_steps, "library_calls", lambda: None):
                    wanted = lamp_grid.Grid(spheres, GAME_CELLS)
                self.assertEqual((own.counts, own.many), (wanted.counts, wanted.many))
                self.assertEqual(own.packed(), wanted.packed())

    def test_the_longest_side_gets_the_most_cells(self):
        grid = lamp_grid.Grid([((0, 0, -50), 1.0), ((0, 0, 50), 1.0)], GAME_CELLS)
        self.assertEqual(grid.counts, (16, 16, 32))

    def test_lists_that_do_not_fit_take_fewer_cells(self):
        spheres = self.scene(600, (10, 10, 10), (30.0, 40.0))
        grid = lamp_grid.Grid(spheres, GAME_CELLS)
        self.assertLessEqual(grid.many, lamp_grid.MAX_LISTED)
        self.assert_nothing_missing(spheres, grid, (10, 10, 10))

    def test_no_lamps(self):
        self.assertEqual(lamp_grid.Grid([None], GAME_CELLS).counts, (0, 0, 0))

    def test_cells_come_from_each_games_own_shader(self):
        for game in ("1800", "117"):
            with self.subTest(game=game), mock.patch.object(
                    lamp_grid.shader_sources, "source_constant",
                    side_effect=lambda g, path, pattern, name, parse: (g, name[-1])) as read:
                self.assertEqual(lamp_grid.cell_counts(game),
                                 ((game, "X"), (game, "Y"), (game, "Z")))
                self.assertEqual(read.call_count, 3)

    def test_unread_cells_test_every_lamp(self):
        with mock.patch.object(lamp_grid.shader_sources, "source_constant", return_value=None):
            self.assertEqual(lamp_grid.cell_counts("117"), (1, 1, 1))
        spheres = self.scene(20, (30, 5, 30), (1.0, 2.0))
        self.assertEqual(lamps_at(lamp_grid.Grid(spheres, (1, 1, 1)), (0, 0, 0)), list(range(20)))


class LampGridTests(unittest.TestCase):
    def setUp(self):
        gl = mock.MagicMock()
        self.grid = lamp_grid.LampGrid(gl)
        self.sent = {}
        self.grid._upload = lambda block, data: self.sent.__setitem__(block, list(data))
        counts = mock.patch.object(lamp_grid, "cell_counts", return_value=GAME_CELLS)
        counts.start()
        self.addCleanup(counts.stop)
        rules = mock.patch.object(lamp_rules_1800, "read", return_value=lamp_rules_1800.LampRules(
            2.0, 3.0, 0.5, 0.01, 2.0))
        rules.start()
        self.addCleanup(rules.stop)
        self.lamps = [{"pos": [float(i), 0.0, 0.0], "range": 2.0, "diffuse": [1.0, 1.0, 1.0]}
                      for i in range(40)]
        self.model = object()

    def update(self, lit=None, height=0.0):
        self.sent.clear()
        lit = {id(lamp) for lamp in self.lamps} if lit is None else lit
        self.grid.update(self.model, self.lamps, lit, "1800", 0.0, height)

    def lamp(self, slot):
        return self.sent[0][slot * 16:slot * 16 + 8]

    def test_more_than_sixteen_lamps_shine(self):
        self.update()
        self.assertEqual(self.lamp(39), [39.0, 0.0, 0.0, 2.0, 3.0, 3.0, 3.0, 2.0])

    def test_an_unlit_lamp_has_no_reach(self):
        self.update({id(self.lamps[3])})
        self.assertEqual(self.lamp(2), [0.0] * 8)
        self.assertEqual(self.lamp(3)[3], 2.0)

    def test_cells_are_made_once(self):
        self.update()
        self.assertIn(1, self.sent)
        self.update()
        self.assertEqual(list(self.sent), [0])
        self.update(height=1.0)
        self.assertIn(1, self.sent)

    def test_cells_are_larger_only_while_all_lamps_are_carried(self):
        self.update()
        whole = len(self.grid.grid.cells)
        for height in (1.0, 2.0):
            self.update(height=height)
            self.assertLess(len(self.grid.grid.cells), whole)
        self.update(height=2.0)
        self.assertEqual(len(self.grid.grid.cells), whole)

    def test_lamps_that_hang_in_the_air_keep_their_cells_for_a_while(self):
        self.update()
        self.update(height=1.0)
        self.update(height=2.0)
        near = [{**lamp, "pos": [lamp["pos"][0], 0.4, 0.0]} for lamp in self.lamps]
        far = [{**lamp, "pos": [lamp["pos"][0], 0.6, 0.0]} for lamp in self.lamps]
        self.lamps = near
        self.update(height=3.0)
        self.assertEqual(list(self.sent), [0])          # their new places alone
        self.assertAlmostEqual(self.lamp(3)[1], 0.4, 5)
        self.lamps = far
        self.update(height=4.0)
        self.assertIn(1, self.sent)
        self.update(height=4.0)                         # they stand: the exact cells, and
        self.assertEqual(self.grid._loose, set())       # none counts as moving by itself

    def test_a_moving_lamp_is_tested_everywhere(self):
        self.update()
        self.lamps[7] = {**self.lamps[7], "pos": [7.0, 5.0, 0.0]}
        self.update()
        self.assertEqual(self.lamp(0)[:3], [7.0, 5.0, 0.0])
        self.assertNotIn(0, listed(self.grid.grid))
        self.lamps[7] = {**self.lamps[7], "pos": [7.0, 6.0, 0.0]}
        self.update()
        self.assertEqual(list(self.sent), [0])
        self.assertEqual(self.lamp(0)[:3], [7.0, 6.0, 0.0])

    def test_a_swinging_lamp_keeps_its_cells(self):
        self.lamps[0]["animate"] = {"offset": [3.0, 0.0, 4.0], "speed": 1.0}
        self.update()
        self.assertAlmostEqual(self.grid.grid.low[2], -7.0)

    def test_too_many_lamps_are_counted(self):
        self.lamps = self.lamps[:1] * (lamp_grid.MAX_LAMPS + 5)
        self.update()
        self.assertEqual(self.grid.dropped, 5)


if __name__ == "__main__":
    unittest.main()
