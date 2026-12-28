"""The parts that another process finds are those that the viewer would find itself."""
import os
import subprocess
import sys
import unittest
from array import array
from functools import cached_property
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import model_triangles  # noqa: E402
import parts_worker  # noqa: E402
import shared_geometry  # noqa: E402
from exploded_layout import LAYERS  # noqa: E402

CUBE = [(x, y, z) for x in (0.0, 1.0) for y in (0.0, 1.0) for z in (0.0, 1.0)]
SIDES = [0, 1, 3, 0, 3, 2, 4, 6, 7, 4, 7, 5, 0, 4, 5, 0, 5, 1,
         2, 3, 7, 2, 7, 6, 0, 2, 6, 0, 6, 4, 1, 5, 7, 1, 7, 3]
HOUSE = (((0, 0, 0), (4, 3, 4)), ((0, 3.01, 0), (4, 5, 4.5)), ((4, 0, 1), (6, 2, 3)))
YARD = (((3, 0, 3), (7, 1, 7)),)
STILL = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]
AWAY = [*STILL[:12], 9.0, 0.0, 0.0, 1.0]


def model():
    """A house and a yard that is there twice, once on a joint of its own."""
    surface, skins, runs = model_triangles.Surface(), shared_geometry.CornerSkins(), []
    for placement, (cubes, joint) in enumerate(((HOUSE, 0), (YARD, 0)), 1):
        start = len(surface)
        for low, high in cubes:
            points = [[a + (b - a) * share for a, b, share in zip(low, high, corner)]
                      for corner in CUBE]
            vertices = model_triangles.Vertices([array("f", axis) for axis in zip(*points)])
            surface.add(model_triangles.Primitive(vertices, array("I", SIDES)), placement)
            skins.extend([((joint, 0, 0, 0), (1.0, 0.0, 0.0, 0.0))] * len(SIDES))
        runs.append((start, len(surface) - start, placement))
    start, count, _placement = runs[1]
    copy = len(surface)
    surface.repeat(start, 1)
    skins.repeat(start * 3, count * 3, 1)
    runs.append((copy, count, 3))
    made = parts_worker.Bare()
    made.surface, made.vertex_skin, made.part_runs = surface, skins, runs
    made.shared_runs = [shared_geometry.Run(start, count, start, 0),
                        shared_geometry.Run(copy, count, start, 1)]
    made.material_info = {1: {"model_path": "a/house.rdm"}, 2: {"model_path": "a/yard.rdm"}}
    made.part_hosts, made.skin = {}, object()
    return made


def plain(value):
    """*value* as lists and dictionaries, without what it only remembers."""
    if hasattr(value, "__dict__"):
        return type(value).__name__, {
            name: plain(own) for name, own in vars(value).items()
            if not isinstance(getattr(type(value), name, None), cached_property)}
    if isinstance(value, dict):
        return {name: plain(own) for name, own in value.items()}
    if isinstance(value, (list, tuple)):
        return [plain(own) for own in value]
    return value


class PartsWorkerTests(unittest.TestCase):
    def setUp(self):
        for name, value in (("LEAST", 1), ("AT_ONCE", 20)):
            patch = mock.patch.object(parts_worker, name, value)
            patch.start()
            self.addCleanup(patch.stop)

    def test_the_other_process_finds_the_same(self):
        for bones in (None, [STILL, AWAY]):
            with self.subTest(bones=bones is not None):
                failed, asked = mock.Mock(), model()
                with mock.patch.object(parts_worker, "found_in") as here:
                    beside = parts_worker.Search().find(asked, bones, LAYERS, 0.3, failed)
                failed.assert_not_called()
                here.assert_not_called()        # nothing of it was done in the viewer
                *own, areas = parts_worker.found_in(model(), bones, LAYERS, 0.3)
                self.assertEqual(len(beside), 4)
                self.assertEqual(plain(beside), plain(own))
                self.assertEqual(len(areas), 2)         # one mesh for each material
                self.assertEqual(vars(asked)["_texture_areas"], areas)
                self.assertGreaterEqual(len(own[0].split.parts), 2)

    def test_without_a_process_the_viewer_does_it(self):
        failed = mock.Mock()
        with mock.patch.object(parts_worker, "_started", side_effect=OSError("none")):
            found = parts_worker.Search().find(model(), None, LAYERS, 0.3, failed)
        failed.assert_called_once()
        self.assertEqual(plain(found), plain([*parts_worker.found_in(model(), None, LAYERS, 0.3)][:-1]))

    def test_what_fails_over_there_is_told_and_done_here(self):
        broken, failed = model(), mock.Mock()
        broken.part_hosts = 5
        with self.assertRaises(Exception):
            parts_worker.Search().find(broken, None, LAYERS, 0.3, failed)
        self.assertIn("Error", str(failed.call_args.args[0]))

    def test_a_small_model_needs_no_process(self):
        with mock.patch.object(parts_worker, "LEAST", 10_000), \
                mock.patch.object(parts_worker, "_started") as started:
            self.assertEqual(len(parts_worker.Search().find(model(), None, LAYERS, 0.3)), 4)
        started.assert_not_called()

    def test_who_does_not_wait_any_more_ends_the_process(self):
        search, process = parts_worker.Search(), mock.Mock()
        process.stdout.read.return_value = b""

        def started():
            search.stop()
            return process
        with mock.patch.object(parts_worker, "_started", side_effect=started), \
                mock.patch.object(parts_worker, "_told", return_value=()):
            self.assertIsNone(search.find(model(), None, LAYERS, 0.3))
        process.kill.assert_called()
        process.stdin.close.assert_called_once()
        process.stdout.close.assert_called_once()

    def test_a_model_without_blocks_is_done_here(self):
        with mock.patch.object(subprocess, "Popen") as popen:
            self.assertEqual(parts_worker.Search().find(
                SimpleNamespace(triangles=[], part_runs=[]), None, LAYERS, 0.3), [None])
        popen.assert_not_called()


if __name__ == "__main__":
    unittest.main()
