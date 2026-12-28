"""Which 117 cloths show one simulation (cloth_sharing_117) and how each piece
of a shared one stands in its own place (cloth_117, viewer_cloth)."""
import os
import sys
import types
import unittest
from unittest import mock

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import cloth_1800  # noqa: E402
import cloth_sharing_117 as sharing  # noqa: E402
import engine_runtime  # noqa: E402
import viewer_cloth  # noqa: E402
from test_cloth_117 import COLOURS, POSITIONS, TRIANGLES, WithNumbers  # noqa: E402

LIMIT = 3       # made up, of the shipped kind
TEXT = ("<Clothes><Config><ConfigType>CLOTH</ConfigType><FileName>a.rdm</FileName>"
        "<UniqueSimulation>{}</UniqueSimulation></Config></Clothes>")


def placed(x, turned=False):
    side = (0, 0, -1, 0, 0, 1, 0, 0, 1, 0, 0, 0) if turned else (1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0)
    return [*side, x, 0, 0, 1]


def note(model, x=0.0, turned=False, game="117", **sim):
    """One more hanging square in *model*, as GlbModel notes it."""
    sim = {"game": game, "gravity": 0.05, "wind_strength": 1.0, "cfg": "flag.cfg",
           sharing.ENTRY: 9, **sim}
    corners = [vertex for triangle in TRIANGLES for vertex in triangle]
    start = len(model.triangles)
    model.triangles += [(((0, 0, 0),) * 3, None, 0)] * len(TRIANGLES)
    model.triangle_normals += [None] * len(TRIANGLES)
    viewer_cloth.note_part(
        model, material=0, sim=sim, triangle_start=start, corners=corners,
        positions=[(px + x, py, pz) for px, py, pz in POSITIONS], normals=None,
        indices=corners, colours=[[v / 255 for v in c] for c in COLOURS],
        matrix=placed(x, turned), own_positions=POSITIONS)


def model():
    return types.SimpleNamespace(cloth_parts=[], triangles=[], triangle_normals=[], skin=None,
                                 vertex_skin=[], corner_grounds=[], part_runs=[], mirror_x=False)


class SharingTests(WithNumbers):
    def setUp(self):
        super().setUp()
        patch = mock.patch.object(sharing, "limit", return_value=LIMIT)
        self.limit = patch.start()
        self.addCleanup(patch.stop)

    def leaders(self, count, **sim):
        shown = model()
        for x in range(count):
            note(shown, float(x), **sim)
        return viewer_cloth._leaders(viewer_cloth._cloths(shown.cloth_parts))

    def player(self, shown, frames=30):
        with mock.patch.object(viewer_cloth.cloth_117, "ambient_wind",
                               return_value=(3.0, 0.0, 1.0)):
            player = viewer_cloth.ClothPlayer(shown)
            for frame in range(frames + 1):
                player.advance(frame / 60)
        return player

    def test_the_entry_says_whether_it_is_shared(self):
        block = TEXT.format(0)[len("<Clothes>"):-len("</Clothes>")]
        self.assertEqual(sharing.entry(TEXT.format(0), block), {sharing.ENTRY: 9})
        own = TEXT.format(1)
        self.assertEqual(sharing.entry(own, own), {})
        self.assertEqual(sharing.entry("", ""), {})      # it does not say

    def test_pieces_after_the_limit_take_the_first_ones_in_turn(self):
        self.assertEqual(self.leaders(8), [0, 1, 2, 0, 1, 2, 0, 1])

    def test_unique_cloth_and_an_unread_limit_share_nothing(self):
        self.assertEqual(self.leaders(5, **{sharing.ENTRY: None}), [0, 1, 2, 3, 4])
        self.assertEqual(self.leaders(5, cfg=None), [0, 1, 2, 3, 4])
        self.limit.return_value = None
        self.assertEqual(self.leaders(5), [0, 1, 2, 3, 4])

    def test_every_entry_and_file_has_its_own(self):
        shown = model()
        for number in range(8):
            note(shown, float(number), cfg=f"{number % 2}.cfg")
        self.assertEqual(sharing.leaders(shown.cloth_parts), [0, 1, 2, 3, 4, 5, 0, 1])

    def test_another_mesh_is_never_moved_by_it(self):
        shown = model()
        for number in range(4):
            note(shown, float(number))
        shown.cloth_parts[3]["own_positions"] = [(0, 0, 0)] * 4
        self.assertEqual(sharing.leaders(shown.cloth_parts), [0, 1, 2, 3])

    def test_1800_shares_nothing(self):
        self.assertEqual(cloth_1800.leaders([None] * 5), [0, 1, 2, 3, 4])

    def test_a_shared_cloth_moves_alike_in_every_place(self):
        shown = model()
        for number in range(5):
            note(shown, 10.0 * number, turned=number == 3)
        runs = self.player(shown).runs
        self.assertEqual([run.steps for run in runs], [True, True, True, False, False])
        first, turned, moved = runs[0].state, runs[3].state, runs[4].state
        self.assertIs(turned.simulation, first)
        self.assertIs(moved.simulation, runs[1].state)
        swing = first.vertex_positions()[3]
        self.assertGreater(abs(swing[2]), 1e-5)
        x, y, z = turned.vertex_positions()[3]          # a quarter turn about y, 30 m away
        for got, expected in zip((x, y, z), (30.0 + swing[2], swing[1], -swing[0])):
            self.assertAlmostEqual(got, expected)
        nx, ny, nz = first.vertex_normals()[3]
        for got, expected in zip(turned.vertex_normals()[3], (nz, ny, -nx)):
            self.assertAlmostEqual(got, expected)

    def test_the_written_corners_are_the_moved_vertices(self):
        shown = model()
        for number in range(4):
            note(shown, 10.0 * number, turned=number == 3)
            # The model's normals point away from the triangles' at one vertex.
            shown.cloth_parts[-1]["normals"] = [(1, 0, 1), (1, 0, 1), (-1, 0, -1), (1, 0, 1)]
        for run in self.player(shown).runs:
            floats, stride = run.corner_floats(None), run.stride
            positions, normals = run.state.vertex_positions(), run.state.vertex_normals()
            self.assertIn(-1.0, run.normal_sign)
            for corner, vertex in enumerate(run.corners):
                at = corner * stride
                sign = run.normal_sign[vertex]
                for got, expected in zip(floats[at:at + 3], positions[vertex]):
                    self.assertAlmostEqual(got, expected, 5)
                for got, expected in zip(floats[at + 5:at + 8], normals[vertex]):
                    self.assertAlmostEqual(got, expected * sign, 5)

    def test_a_shared_simulation_runs_unturned(self):
        def leader(pieces):
            shown = model()
            for number in range(pieces):
                note(shown, turned=True)
                shown.cloth_parts[-1]["whole"] = list(TRIANGLES)     # not one cloth of many parts
            return self.player(shown).runs[0].state
        self.assertEqual(leader(3)._own((0.0, 0.0, 1.0)), (-1.0, 0.0, 0.0))
        self.assertEqual(leader(4)._own((0.0, 0.0, 1.0)), (0.0, 0.0, 1.0))

    def test_only_simulated_cloth_counts_for_the_step_budget(self):
        shown = model()
        for number in range(40):
            note(shown, float(number))
        rules = viewer_cloth.cloth_117
        finer = rules.ClothMesh(POSITIONS, TRIANGLES, COLOURS, rules.edge_limits()[:1])
        budget = LIMIT * len(finer.edges) * rules.counted_passes(1)
        with mock.patch.object(viewer_cloth, "_step_limit", return_value=budget):
            viewer_cloth.refine_parts(shown)
            shared = shown.cloth_parts[0]["mesh"].level
            self.limit.return_value = None
            viewer_cloth.refine_parts(shown)
        self.assertGreater(shared, shown.cloth_parts[0]["mesh"].level)


class InstalledGameTests(unittest.TestCase):
    def test_the_limit_is_read_from_the_exe(self):
        root = engine_runtime.installed_root("117")
        if not engine_runtime.executable_path("117", root):
            self.skipTest("Anno 117 is not installed")
        self.assertGreater(sharing.limit(), 0)


if __name__ == "__main__":
    unittest.main()
