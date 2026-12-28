"""Anno 1800 cloth simulation in the viewer (app/cloth_1800.py, viewer_cloth.py).

The game moves CLOTH meshes with a CPU solver (CClothManager,
ANNO1800-04-RDM-MESH-SKELETON.md section 8); cloth.fx only reads the
simulated positions. The expected values below are the anno-editor port's
own (formats/src/cloth.rs tests) or worked by hand from the step formulas.
"""
import math
import os
import struct
import sys
import tempfile
import unittest
from unittest import mock
from array import array
from types import SimpleNamespace

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402

import cfg_text  # noqa: E402
import cloth  # noqa: E402
import cloth_1800  # noqa: E402
import cloth_colliders  # noqa: E402
import engine_runtime  # noqa: E402
import glb_io  # noqa: E402
import glb_materials  # noqa: E402
import mesh_viewer  # noqa: E402
import viewer_cloth  # noqa: E402

FRAME = 1.0 / 30.0


def grid(width, height, spacing, colour):
    """A width x height grid in the XY plane hanging from its top row."""
    positions = [(x * spacing, -y * spacing, 0.0) for y in range(height) for x in range(width)]
    colours = [colour(x, y) for y in range(height) for x in range(width)]
    triangles = []
    for y in range(height - 1):
        for x in range(width - 1):
            i = y * width + x
            triangles += [(i, i + width, i + 1), (i + 1, i + width, i + width + 1)]
    return positions, triangles, colours


def top_pinned(_x, y):
    return (128 if y == 0 else 0, 0, 0, 0)


HOLDS = {"margin_growth": 1.25, "most_margin": 0.3, "clear": 0.002}
HALF = math.sqrt(0.5)
# Turned, mirrored, twice as large and moved.
VIEW = (0.0, 2.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 5.0, -1.0, 3.0, 1.0)
SHAPES = (
    {"kind": "plane", "turn": (0, 0, HALF, HALF), "at": (-0.5, 0, 0), "scale": 1.0, "size": []},
    {"kind": "sphere", "turn": (0, 0, 0, 1), "at": (0.2, 0.1, 0), "scale": 0.7, "size": []},
    {"kind": "cylinder", "turn": (HALF, 0, 0, HALF), "at": (0.3, 0, 0), "scale": 0.5,
     "size": [2.0, 0.6]},
    {"kind": "box", "turn": (0, HALF, 0, HALF), "at": (0.1, 0.2, 0), "scale": 1.5,
     "size": [0.1, 0.2, 0.3]})


def in_view(point):
    x, y, z = point
    return [x * VIEW[axis] + y * VIEW[4 + axis] + z * VIEW[8 + axis] + VIEW[12 + axis]
            for axis in range(3)]


class ColliderTests(unittest.TestCase):
    """What a cloth hangs on, in the space of the view (cloth_colliders)."""

    def test_a_placed_shape_pushes_where_the_cloth_s_own_does(self):
        points = [(x / 4 + 0.01, y / 4 + 0.02, z / 4 + 0.03)     # none right on a surface
                  for x in range(-5, 6) for y in range(-5, 6) for z in range(-5, 6)]
        for shape, own in zip(SHAPES, cloth_colliders.prepared(SHAPES, 0.35, 0.002)):
            placed, pushed = own.placed(VIEW), 0
            for point in points:
                if shape["kind"] == "box" and math.dist(point, own.nearest(*point)) < 1e-9:
                    continue        # in its middle: no way out, only rounding
                there, here = own.pushed(point), placed.pushed(in_view(point))
                if there is None:
                    self.assertIsNone(here)
                    continue
                pushed += 1
                for got, expected in zip(here, in_view(there)):
                    self.assertAlmostEqual(got, expected, places=9)
            self.assertTrue(0 < pushed < len(points), shape["kind"])

    def the_mesh(self):
        return cloth_1800.ClothMesh(*grid(3, 3, 0.5, top_pinned))

    def test_the_margin_is_that_of_the_cloth_s_own_size(self):
        with mock.patch.object(cloth_1800, "hold_numbers", return_value=HOLDS):
            shape, = cloth_1800._colliders(SHAPES[1:2], self.the_mesh(), VIEW)
        # Half the longest edge (0.5 placed, 0.25 of its own) is less than 0.3 x 1.25.
        edge = math.sqrt(max(self.the_mesh().rest_len2)) / 2.0
        self.assertAlmostEqual(shape.row()[1], (0.7 + 0.5 * edge) * 2.0)

    def test_without_the_exe_it_hangs_on_nothing(self):
        with mock.patch.object(cloth_1800, "hold_numbers", return_value=None):
            self.assertEqual(cloth_1800._colliders(SHAPES, self.the_mesh(), VIEW), ())

    def test_a_sail_stays_before_its_mast(self):
        mast = {"kind": "cylinder", "turn": (0, 0, 0, 1), "at": (0.5, -0.5, -0.1), "scale": 1.0,
                "size": [4.0, 0.05]}
        unmoved = (1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0)
        part = {"matrix": unmoved, "sim": {"gravity": 0.05, "colliders": [mast]}}
        with mock.patch.object(cloth_1800, "hold_numbers", return_value=HOLDS):
            free = cloth_1800.ClothState.placed(
                self.the_mesh(), dict(part, sim={"gravity": 0.05}), False)
            held = cloth_1800.ClothState.placed(self.the_mesh(), part, False)
        for state in (free, held):
            for _ in range(90):
                state.step(FRAME, (0.0, 0.0, -6.0))
        middle = 7                              # the free corner row, right before the mast
        self.assertLess(free.pos[middle][2], -0.1)
        self.assertGreater(held.pos[middle][2], -0.05)

    @unittest.skipUnless(
        engine_runtime.executable_path("1800", engine_runtime.installed_root("1800")),
        "Anno 1800 is not installed")
    def test_the_numbers_are_in_the_installed_exe(self):
        numbers = cloth_1800.hold_numbers()
        self.assertEqual(set(numbers), set(HOLDS))
        self.assertTrue(all(value > 0.0 for value in numbers.values()))


class VertexFlagTests(unittest.TestCase):
    def test_first_colour_bytes_become_flags(self):
        flags = cloth_1800.vertex_flags
        self.assertEqual(flags((128, 0, 0, 0)), cloth_1800.PINNED)
        self.assertEqual(flags((192, 0, 0, 0)), cloth_1800.PINNED)
        self.assertEqual(flags((64, 0, 0, 0)), 0)
        self.assertEqual(flags((255, 255, 255, 0)), cloth_1800.PINNED)
        self.assertEqual(flags((0, 0, 128, 0)), cloth_1800.ROPE_KEEP)
        self.assertEqual(flags((0, 0, 255, 0)), cloth_1800.ROPE_MERGE)
        self.assertEqual(flags((0, 32, 0, 0)) & cloth_1800.GROUP, 2 << 3)
        self.assertEqual(flags((0, 0, 0, 200)) & cloth_1800.TEAR, 200 << 7)

    def test_ribbons_become_ropes_and_seams_weld(self):
        positions = [(0, 0, 0), (1, 0, 0), (0, 0.01, 0), (1, 0.01, 0), (1, 0, 0), (1, -1, 0)]
        colours = [(128, 0, 128, 0), (0, 0, 128, 0), (0, 0, 255, 0), (0, 0, 255, 0),
                   (0, 0, 0, 0), (0, 0, 0, 0)]
        mesh = cloth_1800.ClothMesh(positions, [(0, 2, 1), (1, 2, 3), (4, 5, 0)], colours)
        self.assertEqual(mesh.lines, [(0, 1)])
        self.assertEqual(mesh.triangles, [(4, 5, 0)])
        self.assertEqual(len(mesh.rest), 3)
        self.assertEqual(mesh.vertex_particle, [0, 1, 0, 1, 1, 2])
        self.assertEqual(mesh.edges, [(0, 1), (0, 2), (1, 2)])
        self.assertEqual(mesh.pinned, [0])

    def test_mesh_without_colours_is_pinned_everywhere(self):
        positions, triangles, _ = grid(3, 3, 0.5, top_pinned)
        mesh = cloth_1800.ClothMesh(positions, triangles, None)
        self.assertEqual(len(mesh.pinned), len(mesh.rest))


class ForceTests(unittest.TestCase):
    def state(self, **kwargs):
        positions, triangles, colours = grid(2, 2, 1.0, top_pinned)
        params = cloth_1800.ClothParams(gravity=0.05, wind_strength=2.0, **kwargs)
        return cloth_1800.ClothState(cloth_1800.ClothMesh(positions, triangles, colours),
                                     params, origin=(3.0, 0.0, 11.0))

    def test_global_wind_and_gravity_follow_the_step_formula(self):
        state = self.state()
        state.time = 1.25
        gravity, wind = state.forces(FRAME, (1.111, 0.0, 0.0))
        t = 1.25
        gust = 1.0 + 0.4 * abs(math.sin(3.0 + 0.8 * t)) ** 16 * math.sin(5.0 * t) ** 2
        wx = abs(math.sin(1.0 + 0.2 * t)) * 1.111 * 0.05 * gust * 2.0
        self.assertAlmostEqual(gravity[1], -0.05, places=12)
        self.assertAlmostEqual(wind[0], wx, places=12)
        self.assertEqual((wind[1], wind[2]), (0.0, 0.0))

    def test_long_frames_weaken_forces(self):
        state = self.state()
        self.assertAlmostEqual(state.forces(0.1, (0, 0, 0))[0][1], -0.05 * 0.2)
        # 66 ms: fade (0.066 - 0.1) / (-1/15) = 0.51 -> 0.51 + 0.49 * 0.2
        self.assertAlmostEqual(state.forces(0.066, (0, 0, 0))[0][1], -0.05 * 0.608)

    def test_local_wind_blows_along_its_direction_without_gravity(self):
        state = self.state(local_wind_direction=math.pi / 2, allow_local_wind=True)
        state.local_wind = True
        gravity, wind = state.forces(FRAME, (1.111, 0.0, 0.0))
        self.assertEqual(gravity, (0.0, 0.0, 0.0))
        self.assertAlmostEqual(wind[2], 0.2 * 2.0, places=12)  # gust 1 at t = 0
        self.assertAlmostEqual(wind[0], 0.0, places=12)

    def test_placement_scale_leaves_forces_alone(self):
        positions, triangles, colours = grid(2, 2, 1.0, top_pinned)
        state = cloth_1800.ClothState(
            cloth_1800.ClothMesh(positions, triangles, colours),
            cloth_1800.ClothParams(gravity=0.05),
            linear=((-0.8, 0, 0), (0, 0.8, 0), (0, 0, 0.8)))
        # sub_141c830a0 renormalises the rotated vectors: no scale.
        self.assertAlmostEqual(state.forces(FRAME, (0, 0, 0))[0][1], -0.05)

    def test_relaxation_pass_count_follows_the_lod_formula(self):
        # int(1.3 ** lod * 3 - 1) - 2 plain passes, then one measuring pass.
        self.assertEqual([cloth_1800.relax_passes(lod) for lod in range(4)], [1, 1, 3, 4])


class StepTests(unittest.TestCase):
    def test_first_step_matches_the_hand_worked_formula(self):
        # Pins A, B; C hangs one metre below their middle.
        positions = [(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.5, -1.0, 0.0)]
        colours = [(128, 0, 0, 0), (128, 0, 0, 0), (0, 0, 0, 0)]
        mesh = cloth_1800.ClothMesh(positions, [(0, 1, 2)], colours)
        state = cloth_1800.ClothState(mesh, cloth_1800.ClothParams(gravity=0.3))
        state.step(FRAME, (0.0, 0.0, 0.0))
        # Verlet from rest: C drops by gravity * dt (a per-frame velocity).
        a, b, c = [0.0, 0.0], [1.0, 0.0], [0.5, -1.0 - 0.3 * FRAME]
        weight = 0.5 ** (30.0 * FRAME)
        for _ in range(cloth_1800.relax_passes()):  # 1 at LOD 0, applied
            moves = {0: [0.0, 0.0], 1: [0.0, 0.0], 2: [0.0, 0.0]}
            for (i, p), (j, q), rest2 in (((0, a), (1, b), 1.0), ((0, a), (2, c), 1.25),
                                          ((1, b), (2, c), 1.25)):
                d = (q[0] - p[0], q[1] - p[1])
                s = (0.5 - rest2 / (d[0] ** 2 + d[1] ** 2 + rest2)) * 0.5
                for k in range(2):
                    moves[i][k] += d[k] * s
                    moves[j][k] -= d[k] * s
            for index, point in ((0, a), (1, b), (2, c)):
                point[0] += moves[index][0] * weight
                point[1] += moves[index][1] * weight
        self.assertAlmostEqual(state.pos[2][1], c[1], places=12)
        self.assertAlmostEqual(state.pos[2][0], 0.5, places=12)
        self.assertGreater(c[1], -1.0 - 0.3 * FRAME)  # the edges pulled it back up
        self.assertEqual(state.pos[0], [0.0, 0.0, 0.0])  # pins lerp back to rest

    def test_a_banner_hangs_from_its_pins(self):
        mesh = cloth_1800.ClothMesh(*grid(4, 5, 0.25, top_pinned))
        self.assertEqual(len(mesh.pinned), 4)
        state = cloth_1800.ClothState(mesh, cloth_1800.ClothParams(gravity=0.05))
        for _ in range(90):
            state.step(FRAME)
        positions = state.vertex_positions()
        for x in range(4):
            self.assertLess(math.dist(positions[x], (x * 0.25, 0.0, 0.0)), 1e-6)
        bottom = positions[16][1]
        self.assertTrue(-cloth_1800.TETHER_SLACK - 1e-3 < bottom < -1.0, bottom)

    def test_wind_pushes_along_the_normal_only(self):
        mesh = cloth_1800.ClothMesh(*grid(4, 5, 0.25, top_pinned))
        params = cloth_1800.ClothParams(gravity=0.01, wind_strength=2.0)
        through = cloth_1800.ClothState(mesh, params)
        along = cloth_1800.ClothState(mesh, params)
        for _ in range(60):
            through.step(FRAME, (0.3, 0.0, 1.0))
            along.step(FRAME, (1.0, 0.0, 0.0))
        self.assertGreater(sum(p[2] for p in through.vertex_positions()[4:]), 0.01)
        self.assertLess(sum(abs(p[2]) for p in along.vertex_positions()), 1e-6)

    def test_on_a_piece_that_flies_it_trails_and_swings_on_when_that_stops(self):
        mesh = cloth_1800.ClothMesh(*grid(4, 5, 0.25, top_pinned))
        state = cloth_1800.ClothState(mesh, cloth_1800.ClothParams(gravity=0.05))
        still, down = (0.0, 0.0, 0.0), (0.0, -1.0, 0.0)

        def low(steps, felt):
            found = []
            for _ in range(steps):
                state.step(FRAME, felt)
                found.append(sum(p[2] for p in state.vertex_positions()[-4:]) / 4)
            return found
        self.assertLess(low(30, cloth.Felt(still, still, (0.0, 0.0, 8.0), down))[-1], -0.3)
        self.assertGreater(max(low(60, still)), 0.1)
        self.assertEqual(state.speed, still)
        self.assertEqual(state.resets, 0)

    def test_a_piece_that_stands_changes_nothing(self):
        states = [cloth_1800.ClothState(cloth_1800.ClothMesh(*grid(4, 5, 0.25, top_pinned)),
                                        cloth_1800.ClothParams(gravity=0.05)) for _ in "ab"]
        still, wind = (0.0, 0.0, 0.0), (0.3, 0.0, 1.0)
        for _ in range(30):
            states[0].step(FRAME, wind)
            states[1].step(FRAME, cloth.Felt(wind, still, still, (0.0, -1.0, 0.0)))
        self.assertEqual(*(state.vertex_positions() for state in states))

    def test_steps_are_deterministic_and_paused_clock_does_not_step(self):
        mesh = cloth_1800.ClothMesh(*grid(5, 5, 0.2, top_pinned))

        def run():
            state = cloth_1800.ClothState(mesh, cloth_1800.ClothParams(gravity=0.05))
            for k in range(50):
                state.step(FRAME * (1.0 + (k % 3) * 0.1), (1.111, 0.0, 0.4))
            return state.vertex_positions()

        self.assertEqual(run(), run())
        state = cloth_1800.ClothState(mesh, cloth_1800.ClothParams(gravity=0.05))
        state.step(0.0)
        self.assertEqual(state.time, 0.0)


CLIPPER_SAIL = """<Config><ConfigType>CLOTH</ConfigType>
<Transformer><Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType>
<Position.x>2.490685</Position.x><Scale>0.800000</Scale></Config></Transformer>
<Materials><Config><ConfigType>MATERIAL</ConfigType><ShaderID>0</ShaderID>
<cClothDiffuseTex>data/graphics/x_diff_0.dds</cClothDiffuseTex></Config></Materials>
<Name>player_logo</Name>
<FileName>data\\graphics\\vehicle\\clipper\\rdm\\clipper__sails_m01_01.rdm</FileName>
<UniqueSimulation>1</UniqueSimulation><AllowLocalWind>1</AllowLocalWind>
<LocalWindDirection>0.000000</LocalWindDirection><WindStrength>1.000000</WindStrength>
<Gravity>0.080000</Gravity><LineSize>1.000000</LineSize><CollisionIndex>0</CollisionIndex>
</Config>"""


class MaterialRecordTests(unittest.TestCase):
    def cfg(self):
        return f"<Clothes>{CLIPPER_SAIL}</Clothes>"

    def test_cloth_block_fields_reach_the_material_record(self):
        records = cfg_text.material_records(
            self.cfg(), "data/graphics/vehicle/clipper/rdm/clipper__sails_m01_01.rdm")
        self.assertEqual(records[0]["cloth_sim"], {
            "gravity": 0.08, "wind_strength": 1.0, "local_wind_direction": 0.0,
            "allow_local_wind": True, "colliders": []})

    def test_model_block_has_no_cloth_record(self):
        cfg = ("<Models><Config><ConfigType>MODEL</ConfigType><Materials><Config>"
               "<ShaderID>8</ShaderID></Config></Materials><FileName>a.rdm</FileName>"
               "</Config></Models>")
        self.assertIsNone(cfg_text.material_records(cfg, "a.rdm")[0]["cloth_sim"])

    def written(self, game):
        records = cfg_text.material_records(
            self.cfg(), "data/graphics/vehicle/clipper/rdm/clipper__sails_m01_01.rdm")
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "m.glb")
            glb_io.write_glb_file(path, {"asset": {"version": "2.0"},
                                         "materials": [{"name": "m"}]}, b"")
            glb_materials.patch_glb_materials(path, records, cfg_path="data/x.cfg", game=game)
            return glb_io.read_glb_file(path).doc["materials"][0]["extras"]["annoRda"]

    def test_cloth_is_simulated_by_the_rules_of_its_game(self):
        for game in ("1800", "117"):
            sim = self.written(game)["clothSim"]
            self.assertEqual((sim["gravity"], sim["game"]), (0.08, game))
        self.assertNotIn("clothSim", self.written(""))

    def test_cloth_c4b_stream_is_named_as_pin_flags(self):
        # The viewer said "C4b vertex data kept, engine use unknown" on sails.
        records = cfg_text.material_records(
            self.cfg(), "data/graphics/vehicle/clipper/rdm/clipper__sails_m01_01.rdm")
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "sail.glb")
            cloth_glb(path)
            glb_materials.patch_glb_materials(path, records, cfg_path="data/x.cfg",
                                              game="1800")
            extra = glb_io.read_glb_file(path).doc["materials"][0]["extras"]["annoRda"]
        self.assertEqual(extra["vertexDataRole"], "cloth pin flags")


def cloth_glb(path, mirror=True, game="1800", materials=1, copies=1, rope=False, spacing=0.5):
    """A 3x3 banner GLB as the pipeline writes it: clothSim + _ANNO_C4B_0.

    Its rows are shared out among the *materials*, top row first."""
    positions, triangles, colours = grid(3, 3, spacing, top_pinned)
    if rope:            # the lower row becomes a ribbon: vertices 3-5 keep, 6-8 merge
        colours = [(c[0], c[1], (0, 127, 255)[i // 3], c[3]) for i, c in enumerate(colours)]
    binary = bytearray()
    views, accessors = [], []

    def add(data, component, kind, count, normalized=False):
        views.append({"buffer": 0, "byteOffset": len(binary), "byteLength": len(data)})
        accessors.append({"bufferView": len(views) - 1, "componentType": component,
                          "type": kind, "count": count,
                          **({"normalized": True} if normalized else {})})
        binary.extend(data)
        binary.extend(b"\0" * (-len(binary) % 4))
        return len(accessors) - 1

    position = add(struct.pack(f"<{len(positions) * 3}f", *sum(positions, ())), 5126,
                   "VEC3", len(positions))
    normal = add(struct.pack(f"<{len(positions) * 3}f", *((0.0, 0.0, -1.0) * len(positions))),
                 5126, "VEC3", len(positions))
    uv = add(struct.pack(f"<{len(positions) * 2}f", *((0.25, 0.75) * len(positions))),
             5126, "VEC2", len(positions))
    colour = add(bytes(sum(colours, ())), 5121, "VEC4", len(positions), normalized=True)
    share, primitives = len(triangles) // materials, []
    for material in range(materials):
        flat = sum(triangles[material * share:(material + 1) * share], ())
        index = add(struct.pack(f"<{len(flat)}H", *flat), 5123, "SCALAR", len(flat))
        primitives.append({"attributes": {
            "POSITION": position, "NORMAL": normal, "TEXCOORD_0": uv,
            "_ANNO_C4B_0": colour}, "indices": index, "material": material})
    nodes = [{"mesh": 0, "translation": [1.0, 2.0, 3.0]} for _copy in range(copies)]
    if mirror:
        nodes.append({"scale": [-1.0, 1.0, 1.0], "children": list(range(copies)),
                      "extras": {"annoRdaMirrorX": True}})
    doc = {
        "asset": {"version": "2.0"}, "scene": 0,
        "scenes": [{"nodes": [len(nodes) - 1]}], "nodes": nodes,
        "meshes": [{"primitives": primitives}],
        "materials": [{"name": f"anno_cloth{material}", "doubleSided": True, "extras": {"annoRda": {
            "cloth": True, "clothSim": {"game": game, "gravity": 0.05, "wind_strength": 1.0,
                                        "local_wind_direction": 0.0,
                                        "allow_local_wind": True}}}}
                      for material in range(materials)],
        "buffers": [{"byteLength": len(binary)}],
        "bufferViews": views, "accessors": accessors,
    }
    glb_io.write_glb_file(path, doc, bytes(binary))


EDGE_LIMITS = (0.5, 0.35, 0.2)    # three made-up levels


class RefinedClothTests(unittest.TestCase):
    def test_every_edge_is_split_below_the_limit(self):
        positions, triangles, colours = grid(3, 3, 0.5, top_pinned)
        mesh = cloth_1800.ClothMesh(positions, triangles, colours, EDGE_LIMITS)
        self.assertEqual(mesh.level, 3)
        self.assertLessEqual(max(mesh.rest_len2) ** 0.5, 0.2 + 1e-6)
        self.assertEqual(mesh.rest[:9], [tuple(p) for p in positions])
        area = sum(math.dist(a, b) * math.dist(a, c) / 2 * abs(math.sin(math.acos(
            max(-1.0, min(1.0, sum((q - p) * (r - p) for p, q, r in zip(a, b, c))
                          / math.dist(a, b) / math.dist(a, c))))))
                   for a, b, c in ([mesh.rest[i] for i in f] for f in mesh.faces))
        self.assertAlmostEqual(area, 1.0, places=5)  # the same 1 x 1 m sheet

    def test_midpoints_are_pinned_only_between_neighbouring_groups(self):
        positions, triangles, _colours = grid(2, 2, 1.0, top_pinned)

        def pins(groups):
            colours = [(128, group << 4, 0, 0) if i < 2 else (0, 0, 0, 0)
                       for i, group in enumerate((*groups, 0, 0))]
            mesh = cloth_1800.ClothMesh(positions, triangles, colours, (0.9,))
            return sum(mesh.rest[i][1] == 0.0 for i in mesh.pinned)

        self.assertEqual(pins((1, 1)), 2)
        self.assertEqual(pins((1, 2)), 3)
        self.assertEqual(pins((1, 3)), 2)

    def test_a_rope_keeps_its_place_when_split(self):
        # The merged side (b2 255) comes first; the kept side holds the rope.
        positions = [(0.1, 0, 0), (0.1, -1, 0), (0, 0, 0), (0, -1, 0)]
        colours = [(128, 0, 255, 0), (0, 0, 255, 0), (128, 0, 128, 0), (0, 0, 128, 0)]
        triangles = [(0, 1, 2), (1, 3, 2)]
        coarse = cloth_1800.ClothMesh(positions, triangles, colours)
        fine = cloth_1800.ClothMesh(positions, triangles, colours, (0.5, 0.3))
        self.assertTrue(coarse.lines)
        self.assertGreater(len(fine.rest), len(coarse.rest))
        self.assertEqual({p[0] for p in fine.rest}, {p[0] for p in coarse.rest})

    def test_split_seam_stays_welded(self):
        # Two quads whose shared side has its own vertices in each quad.
        positions = [(0, 0, 0), (1, 0, 0), (0, -1, 0), (1, -1, 0),
                     (1, 0, 0), (2, 0, 0), (1, -1, 0), (2, -1, 0)]
        triangles = [(0, 1, 2), (1, 3, 2), (4, 5, 6), (5, 7, 6)]
        colours = [(128, 0, 0, 0) if p[1] == 0 else (0, 0, 0, 0) for p in positions]
        mesh = cloth_1800.ClothMesh(positions, triangles, colours, (0.5, 0.3))
        seam = [p for p in mesh.rest if p[0] == 1]
        self.assertGreater(len(seam), 2)
        self.assertEqual(len(seam), len(set(seam)))


class ViewerClothTests(unittest.TestCase):
    def setUp(self):
        self.edge_limits(())

    def edge_limits(self, limits):
        patch = mock.patch.object(cloth_1800, "edge_limits",
                                  return_value=limits)
        patch.start()
        self.addCleanup(patch.stop)

    def test_refined_part_draws_and_moves_its_finer_triangles(self):
        shipped_fixtures.ambient_wind(self)
        self.edge_limits(EDGE_LIMITS)
        model = self.model()
        part = model.cloth_parts[0]
        self.assertGreater(len(model.triangles), 8)
        self.assertEqual(len(part["corners"]), len(model.triangles) * 3)
        self.assertEqual(len(model.triangle_normals), len(model.triangles))
        self.assertEqual({tuple(uv[0]) for _p, uv, _m in model.triangles}, {(0.25, 0.75)})

        def facings(triangles):
            return {(b[0] - a[0]) * (c[1] - a[1]) > (b[1] - a[1]) * (c[0] - a[0])
                    for (a, b, c), _uv, _material in triangles}

        self.edge_limits(())
        self.assertEqual(facings(model.triangles), facings(self.model().triangles))
        player = viewer_cloth.ClothPlayer(model)
        player.place(model, [{"material": 0, "start": 5, "count": len(part["corners"])}])
        for frame in range(31):
            player.advance(frame * FRAME)
        (offset, floats), = player.vertex_ranges()
        self.assertEqual((offset, len(floats)), (5, len(part["corners"]) * 8))
        rest = [p for tri in model.triangles for p in tri[0]]
        moved = max(math.dist(floats[k * 8:k * 8 + 3], p) for k, p in enumerate(rest))
        self.assertTrue(1e-3 < moved < 1.0, moved)

    def test_step_budget_lowers_the_level(self):
        self.edge_limits(EDGE_LIMITS)
        with mock.patch.object(viewer_cloth, "_step_limit", return_value=120):
            level = self.model().cloth_parts[0]["mesh"].level
        self.assertEqual(level, 1)

    def test_two_materials_of_a_mesh_are_one_cloth(self):
        # Only the first one has pins: alone the second fell out of sight.
        shipped_fixtures.ambient_wind(self)
        for limits in ((), EDGE_LIMITS):
            self.edge_limits(limits)
            whole, model = self.model(), self.model(materials=2)
            first, second = model.cloth_parts
            self.assertIs(first["mesh"], second["mesh"])
            self.assertEqual(first["mesh"].edges, whole.cloth_parts[0]["mesh"].edges)
            self.assertEqual(sorted(t[0] for t in model.triangles),
                             sorted(t[0] for t in whole.triangles))
            self.assertEqual(sum(t[2] == 1 for t in model.triangles) * 2, len(model.triangles))
            player, alone = (viewer_cloth.ClothPlayer(m) for m in (model, whole))
            self.assertIs(player.runs[0].state, player.runs[1].state)
            for frame in range(31):
                player.advance(frame * FRAME)
                alone.advance(frame * FRAME)
            self.assertEqual(player.runs[1].state.pos, alone.runs[0].state.pos)

    def test_two_cloths_in_one_place_stay_two(self):
        model = self.model(materials=2, copies=2)
        player = viewer_cloth.ClothPlayer(model)
        self.assertEqual([run.steps for run in player.runs], [True, False, True, False])

    def model(self, **shape):
        folder = tempfile.mkdtemp()
        self.addCleanup(lambda: [os.remove(os.path.join(folder, f)) for f in os.listdir(folder)]
                        and os.rmdir(folder))
        path = os.path.join(folder, "banner.glb")
        cloth_glb(path, **shape)
        return mesh_viewer.GlbModel(path)

    def test_a_cloth_gets_its_places_unrounded(self):
        # The longest edge is split first; rounding made equally long ones differ (117
        # celtic_townhall).
        with mock.patch.object(viewer_cloth, "note_part", wraps=viewer_cloth.note_part) as noted:
            self.model(mirror=False, spacing=0.1)
        single = array("f", sum(grid(3, 3, 0.1, top_pinned)[0], ()))
        exact = [(x + 1.0, y + 2.0, z + 3.0)
                 for x, y, z in zip(single[0::3], single[1::3], single[2::3])]
        self.assertEqual(list(map(tuple, noted.call_args.kwargs["positions"])), exact)
        self.assertNotEqual(list(array("f", sum(exact, ()))), list(sum(exact, ())))

    def test_glb_cloth_primitive_becomes_a_simulated_part(self):
        model = self.model()
        self.assertTrue(model.mirror_x)
        self.assertEqual(len(model.cloth_parts), 1)
        part = model.cloth_parts[0]
        self.assertEqual(len(part["corners"]), 8 * 3)
        self.assertEqual(part["colours"][0], (128, 0, 0, 0))
        self.assertEqual(part["sim"]["gravity"], 0.05)

    def test_wind_recorded_after_the_player_is_built_still_blows(self):
        # The renderer records the ambient wind when it draws; a player built
        # before that kept zero wind for good and its sails hung still.
        shipped_fixtures.ambient_wind(self, None)
        player = viewer_cloth.ClothPlayer(self.model())
        self.assertEqual(player.runs[0].wind, (0.0, 0.0, 0.0))
        shipped_fixtures.ambient_wind(self)
        self.assertEqual(player.runs[0].wind, (-1.111, 0.0, 0.0))

    def test_player_rewrites_its_vbo_range_with_moved_corners(self):
        shipped_fixtures.ambient_wind(self)
        model = self.model()
        player = viewer_cloth.ClothPlayer(model)
        self.assertTrue(player)
        self.assertEqual(player.runs[0].wind, (-1.111, 0.0, 0.0))  # 1800 X mirror
        player.place(model, [{"material": 0, "start": 5, "count": 24}])
        self.assertFalse(player.advance(0.0))  # first call only starts the clock
        for frame in range(1, 31):
            player.advance(frame * FRAME)
        (offset, floats), = player.vertex_ranges()
        self.assertEqual(offset, 5)
        self.assertEqual(len(floats), 24 * 8)
        rest = [p for tri in model.triangles for p in tri[0]]
        moved = max(math.dist(floats[k * 8:k * 8 + 3], rest[k]) for k in range(24))
        self.assertGreater(moved, 1e-3)
        pinned_corner = model.cloth_parts[0]["corners"].index(0)
        self.assertLess(math.dist(floats[pinned_corner * 8:pinned_corner * 8 + 3],
                                  rest[pinned_corner]), 1e-6)
        self.assertEqual(tuple(floats[3:5]), (0.25, 0.75))
        # Normals face like the GLB's after the mirror (0, 0, -1 -> world).
        stored = model.triangle_normals[0][0]
        normal = floats[5:8]
        self.assertGreater(sum(a * b for a, b in zip(normal, stored)), 0.9)

    def test_viewer_steps_cloth_on_its_clock_and_uploads(self):
        model = self.model()
        uploads = []
        gl = SimpleNamespace(blocks=[{"material": 0, "start": 0, "count": 24}],
                             update_cloth=uploads.append)
        viewer = SimpleNamespace(model=model, _gl=gl, _anim_time=0.0)
        viewer._has_cloth = lambda: mesh_viewer.MeshViewer._has_cloth(viewer)
        step = mesh_viewer.MeshViewer._step_cloth
        step(viewer)
        viewer._anim_time = FRAME
        step(viewer)
        step(viewer)  # paused clock: nothing new to upload
        self.assertEqual(len(uploads), 1)
        self.assertIsInstance(uploads[0][0][1], array)

    def test_failed_step_stops_cloth_not_playback(self):
        def broken(_ranges):
            raise OSError("driver lost")

        gl = SimpleNamespace(blocks=[{"material": 0, "start": 0, "count": 24}],
                             update_cloth=broken)
        viewer = SimpleNamespace(model=self.model(), _gl=gl, _anim_time=0.0)
        viewer._has_cloth = lambda: mesh_viewer.MeshViewer._has_cloth(viewer)
        mesh_viewer.MeshViewer._step_cloth(viewer)
        viewer._anim_time = FRAME
        mesh_viewer.MeshViewer._step_cloth(viewer)  # must not raise
        self.assertFalse(viewer._has_cloth())


if __name__ == "__main__":
    unittest.main()
