"""The cloth that another interpreter simulates (cloth_worker) moves as it did in the viewer."""
import os
import sys
import time
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import cloth_solver
import cloth_worker
import viewer_cloth
from tests import test_cloth_1800

FRAME = test_cloth_1800.FRAME


@unittest.skipIf(cloth_worker.InterpreterPoolExecutor is None, "Python 3.14 on")
class WorkerTests(test_cloth_1800.ViewerClothTests):
    """With all tests of the cloth in the viewer: they are about small cloths, stepped there."""

    def players(self):
        """(one that steps its cloth itself, one with a worker)"""
        without = mock.patch.object(cloth_solver, "_library", return_value=None)
        without.start()                 # with rust/cloth there is no need for a worker
        self.addCleanup(without.stop)
        test_cloth_1800.shipped_fixtures.ambient_wind(self)
        self.edge_limits(test_cloth_1800.EDGE_LIMITS)
        model, found = self.model(), []
        blocks = [{"material": 0, "start": 5, "count": len(model.triangles) * 3}]
        for least in (10 ** 9, 0):
            with mock.patch.object(cloth_worker, "LEAST_EDGES", least):
                player = viewer_cloth.ClothPlayer(model)
                player.place(model, blocks)
                found.append(player)
        return found

    @staticmethod
    def arrives(player):
        ends = time.monotonic() + 20.0
        while not player._worker._step.done() and time.monotonic() < ends:
            time.sleep(0.002)

    def test_the_same_corners_one_picture_later(self):
        own, beside = self.players()
        self.assertIsNone(own._worker)
        before = None
        for frame in range(12):
            self.arrives(beside)
            new = beside.advance(frame * FRAME)
            if frame > 1:
                self.assertTrue(new)
                self.assertEqual(beside.vertex_ranges(), before)
            own.advance(frame * FRAME)
            before = own.vertex_ranges()

    def test_a_picture_does_not_wait_for_it(self):
        _own, beside = self.players()
        self.arrives(beside)
        beside.advance(0.0)
        beside.advance(FRAME)
        busy = beside._worker
        with mock.patch.object(busy._step, "done", return_value=False):
            self.assertFalse(beside.advance(2 * FRAME))
            self.assertFalse(beside.advance(3 * FRAME))
        self.assertAlmostEqual(busy._waits, 2 * FRAME)      # the next step covers both


if __name__ == "__main__":
    unittest.main()
