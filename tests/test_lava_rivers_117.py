"""Anno 117's flowing lava: the tag documents, the rivers, their mesh and clock."""
import math
import os
import struct
import sys
import tempfile
import types
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import engine_runtime
import exe_instructions
import exe_interpreter
import file_db
import gl_lava_117
import lava_numbers_117
import lava_rivers_117
import lava_scene_117
import phase_effects_117

FLAGS = lava_rivers_117.Flags(lava=4, reverse=8, right_shore=1, start=2, end=4)
RIVER, VOLCANO = 1001608, 144835
LASTING = -9999.0
STEP = lava_rivers_117.VERTEX_FLOATS


def document(tree):
    """*tree* of (name, bytes or list) as a version 3 tag document."""
    nodes, values, out = {}, {}, bytearray()

    def write(children):
        for name, value in children:
            if isinstance(value, list):
                out.extend(struct.pack("<II", 0, nodes.setdefault(name, len(nodes) + 2)))
                write(value)
            else:
                out.extend(struct.pack("<II", len(value),
                                       values.setdefault(name, len(values) + 0x8001)))
                out.extend(value + bytes(-len(value) % 8))
        out.extend(bytes(8))

    def names(table):
        at = len(out)
        out.extend(struct.pack(f"<I{len(table)}H", len(table), *table.values()))
        out.extend(b"".join(name.encode() + b"\0" for name in table))
        return at
    write(tree)
    places = names(nodes), names(values)
    return bytes(out) + struct.pack("<IIIi", *places, 8, -3)


def river_object(points, flags=FLAGS.lava, **settings):
    curve = [("Point", [("p", struct.pack("<3f", *p)), ("w", struct.pack("<f", w)),
                        ("u0", struct.pack("<3f", *u))]) for p, w, u in points]
    return [("guid", struct.pack("<I", RIVER)),
            ("River", [("RenderFlags", struct.pack("<I", flags)),
                       *((name, struct.pack("<i", value)) for name, value in settings.items())]),
            ("BezierPath", [("Path", [("BezierCurve", curve)])])]


STRAIGHT = (((0.0, 5.0, 0.0), 2.0, (1.0, 2.0, 3.0)), ((0.0, 5.0, 10.0), 4.0, (3.0, 2.0, 1.0)))


def river(flags=FLAGS.lava, offset=0.0, points=STRAIGHT):
    return lava_rivers_117.River(flags, offset, 0, points)


class DocumentTests(unittest.TestCase):
    def test_reads_names_values_and_nesting(self):
        tree = [("A", [("x", b"abc"), ("B", [("y", b"12345678")])]), ("x", b"")]
        self.assertEqual(file_db.read(document(tree)), tree)
        self.assertEqual(file_db.at(tree, "A", "B", "y"), b"12345678")
        self.assertIsNone(file_db.at(tree, "A", "missing", "y"))

    def test_nodes_reach_into_documents_held_in_values(self):
        outer = [("Data", document([("Inner", [("z", b"found")])]))]
        self.assertTrue(any(node.get("z") == b"found" for node in file_db.nodes(outer)))

    def test_refuses_other_data(self):
        with self.assertRaises(ValueError):
            file_db.read(b"x" * 64)


class RiverTests(unittest.TestCase):
    def objects(self, *found):
        tree = [(f"Object{number}", node) for number, node in enumerate(found)]
        return lava_rivers_117._objects(tree, {RIVER}, {VOLCANO}, FLAGS)

    def test_only_lava_rivers_in_drawing_order(self):
        rivers, _places = self.objects(
            river_object(STRAIGHT, RenderOrder=2, LavaFlowOffset=-9999),
            river_object(STRAIGHT, flags=0), river_object(STRAIGHT[:1]),
            river_object(STRAIGHT, RenderOrder=1))
        self.assertEqual([(r.order, r.offset) for r in rivers], [(1, 0.0), (2, LASTING)])
        self.assertEqual(rivers[0].points, STRAIGHT)

    def test_place_of_the_volcano(self):
        _rivers, places = self.objects([("guid", struct.pack("<I", VOLCANO)),
                                        ("Position", struct.pack("<3f", 1, 2, 3))])
        self.assertEqual(places[VOLCANO], ((1.0, 2.0, 3.0), (0.0, 0.0, 0.0, 1.0)))

    def test_terrain_leaves_out_the_repeated_edge(self):
        heights = struct.pack("<9h", *range(9))
        ground = lava_rivers_117._terrain(document([("Terrain", [
            ("GridWidth", struct.pack("<I", 4)), ("UnitScale", struct.pack("<f", 0.5)),
            ("CoarseHeightMap", [("width", struct.pack("<I", 3)), ("map", heights)])])]))
        self.assertEqual((ground.size, ground.texels), (2.0, 2))
        self.assertEqual(struct.unpack("<4h", ground.heights), (0, 1, 3, 4))


class MeshTests(unittest.TestCase):
    def vertices(self, flags=FLAGS.lava):
        flat, patches = lava_rivers_117.strip(river(flags), 5, FLAGS)
        return [flat[at:at + STEP] for at in range(0, len(flat), STEP)], patches

    def test_pieces_shores_and_ends(self):
        vertices, patches = self.vertices()
        self.assertEqual((len(vertices), len(patches)), (2 * 6, 4 * 5))
        self.assertEqual([list(v[:3]) for v in vertices[:2]], [[1.0, 5.0, 0.0], [-1.0, 5.0, 0.0]])
        self.assertEqual(vertices[-1][15:17].tolist(), [10.0, 4.0])
        ends = [int(v[20]) for v in vertices]
        self.assertEqual(ends, [FLAGS.start, FLAGS.start | FLAGS.right_shore]
                         + [0, FLAGS.right_shore] * 4 + [FLAGS.end, FLAGS.end | FLAGS.right_shore])

    def test_reversed_river_starts_at_its_last_point(self):
        vertices, _patches = self.vertices(FLAGS.lava | FLAGS.reverse)
        self.assertEqual(vertices[0][2], 10.0)
        self.assertEqual([int(v[20]) & FLAGS.right_shore for v in vertices[:2]],
                         [FLAGS.right_shore, 0])

    def test_faces_look_up(self):
        for flags in (FLAGS.lava, FLAGS.lava | FLAGS.reverse):
            vertices, _patches = self.vertices(flags)
            for vertex in vertices:
                _x, up, _z = (2.0 * value - 1.0 for value in (vertex[5], vertex[4], vertex[3]))
                self.assertAlmostEqual(up, 1.0, places=2)


class SceneTests(unittest.TestCase):
    """Which scene an asset gets, with the island and the numbers given."""

    def setUp(self):
        self.lines = []
        tables = phase_effects_117.Tables()
        tables.volcanoes.add(VOLCANO)
        tables.rivers.add(RIVER)
        self.tables = tables
        self.finder = lava_scene_117.Finder([], None, None, tables)
        self.place((10.0, 0.0, 20.0), (0.0, 0.0, 0.0, 1.0))
        self.finder._numbers = types.SimpleNamespace(fields={"cLavaSpreadSpeed": 2.5})
        self.addCleanup(setattr, lava_rivers_117, "read_flags", lava_rivers_117.read_flags)
        lava_rivers_117.read_flags = lambda _read: FLAGS

    def place(self, position, turned):
        self.finder._islands = (lava_rivers_117.Island(
            "isle.a7m", (river(), river(offset=LASTING)), None, {VOLCANO: (position, turned)}),)

    def scene(self, guid, sequence=""):
        return self.finder.scene({guid}, sequence,
                                 lambda message, **fields: self.lines.append((message, fields)))

    def test_lava_breaks_out_with_its_phase(self):
        self.tables.phases[1] = phase_effects_117.Phase("Eruption", "Work Attack 1", 8.0,
                                                        480.0, "", 3.0)
        scene = self.scene(VOLCANO, "Work Attack 1")
        self.assertEqual(scene.lava_time(0.0), 5.0)
        self.assertEqual(scene.lava_time(2.0), 7.0)
        self.assertEqual(scene.origin, (10.0, 0.0, 20.0))

    def test_no_lava_runs_under_another_sequence(self):
        self.assertLess(self.scene(VOLCANO, "Work Idle 1").lava_time(3600.0), 0.0)

    def test_river_asset_shows_all_of_it(self):
        scene = self.scene(RIVER)
        self.assertGreater(2.5 * scene.lava_time(0.0), lava_rivers_117.length(river()))

    def test_turned_volcano_and_other_assets_get_none(self):
        self.place((0.0, 0.0, 0.0), (0.0, 0.7, 0.0, 0.7))
        self.assertIsNone(self.scene(VOLCANO))
        self.assertEqual(self.lines[-1][0], "flowing lava not drawn")

    def test_box_is_mirrored_as_the_models_are(self):
        box = lava_scene_117.box(self.scene(VOLCANO))
        self.assertEqual(box["center"], [10.0, 5.0, -15.0])
        self.assertEqual(box["extent"], [0.0, 0.0, 5.0])


class PhaseTests(unittest.TestCase):
    def test_only_a_phase_that_fades_lava_in_has_it(self):
        for config, seconds in (
                ("<HasLava>1</HasLava><FadesInLava>1</FadesInLava>"
                 "<FadeStartTime>3000</FadeStartTime>", 3.0),
                ("<HasLava>1</HasLava>", None), ("", None)):
            with self.subTest(config=config):
                tables = phase_effects_117.Tables()
                tables.add(1, "VolcanoPhase", None,
                           f"<Name>x</Name><VolcanoPhase><LavaConfig>{config}</LavaConfig>"
                           "</VolcanoPhase>")
                self.assertEqual(tables.phases[1].lava, seconds)


class NumberTests(unittest.TestCase):
    HEADER = "cbuffer cbInlandWaterGlobal { float2 a; float3 b; float cLavaX; float4 c; float d; }"

    def test_layout_follows_the_packing_of_hlsl(self):
        self.assertEqual(lava_numbers_117.layout(self.HEADER), {
            "a": (0, 2), "b": (16, 3), "cLavaX": (28, 1), "c": (32, 4), "d": (48, 1)})

    def test_not_found_is_reported_and_gives_nothing(self):
        lines = []
        with tempfile.TemporaryDirectory() as folder:
            found = lava_numbers_117.load(lambda _path: "", lambda message, **fields:
                                          lines.append(message), install_root=folder)
        self.assertIsNone(found)
        self.assertEqual(lines[-1], "flowing lava numbers NOT FOUND")

    def test_numbers_of_the_installed_game(self):
        """Read from the player's own Anno117.exe; no value is written here."""
        root = engine_runtime.installed_root(lava_numbers_117.GAME, None)
        executable = engine_runtime.GameExecutable.open(
            engine_runtime.executable_path(lava_numbers_117.GAME, root) if root else "")
        if executable is None:
            self.skipTest("Anno 117 is not installed")
        self.assertGreater(lava_numbers_117._most_speed(executable), 0.0)
        self.assertGreater(lava_numbers_117._pieces(executable), 0)
        read = lava_numbers_117._constructed(executable, lava_numbers_117._constructor(executable))
        self.assertTrue(any(read(0, 256)))


class InstructionTests(unittest.TestCase):
    """The interpreter on a few bytes of code laid out in an exe made here."""

    def run_code(self, code):
        memory = exe_interpreter.Memory(self.exe(code))
        machine = exe_interpreter.Processor(memory)
        block = memory.new_block()
        machine.registers[exe_interpreter.RCX] = block
        machine.push(exe_interpreter.RETURNED)
        machine.address = 0x140001000
        while machine.address != exe_interpreter.RETURNED:
            machine.step()
        return machine, memory, block

    def exe(self, code):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        path = os.path.join(folder.name, "small.exe")
        header = bytearray(0x400)
        header[:2] = b"MZ"
        struct.pack_into("<I", header, 0x3C, 0x80)
        header[0x80:0x84] = b"PE\0\0"
        struct.pack_into("<HH", header, 0x84, 0x8664, 1)
        struct.pack_into("<H", header, 0x94, 0xF0)
        struct.pack_into("<H", header, 0x98, 0x20B)
        struct.pack_into("<Q", header, 0x98 + 24, 0x140000000)
        section = struct.pack("<8s8I", b".text", 0x1000, 0x1000, 0x400, 0x400, 0, 0, 0, 0x60000020)
        header[0x188:0x188 + len(section)] = section
        with open(path, "wb") as file:
            file.write(bytes(header) + code.ljust(0x400, b"\xCC"))
        executable = engine_runtime.GameExecutable.open(path)
        self.addCleanup(executable.close)
        return executable

    def test_loop_and_store(self):
        # xor eax,eax; mov edx,5; add eax,edx; dec edx; jnz -6; mov [rcx+8],eax; ret
        machine, memory, block = self.run_code(bytes.fromhex(
            "31c0" "ba05000000" "01d0" "ffca" "75fa" "894108" "c3"))
        self.assertEqual(machine.registers[exe_interpreter.RAX], 15)
        self.assertEqual(struct.unpack("<I", memory.read(block + 8, 4))[0], 15)

    def test_an_instruction_it_does_not_know_stops_it(self):
        with self.assertRaises(exe_interpreter.Unknown):
            self.run_code(bytes.fromhex("0f0b"))

    def test_find_gives_every_place(self):
        executable = self.exe(bytes.fromhex("b801000000" "b802000000" "c3"))
        self.assertEqual(exe_instructions.find(executable, "b8??000000"), [
            (0x140001000, bytes.fromhex("b801000000")),
            (0x140001005, bytes.fromhex("b802000000"))])


class PictureTests(unittest.TestCase):
    def test_flow_picture_covers_whole_metres(self):
        flat, _patches = lava_rivers_117.strip(
            river(points=(((-1.5, 0.0, 0.5), 1.0, (0,) * 3), ((-1.5, 0.0, 7.2), 1.0, (0,) * 3))),
            5, FLAGS)
        self.assertEqual(gl_lava_117._cluster([flat]), {"origin": [-2, 0], "size": [1, 8]})
        self.assertTrue(all(map(math.isfinite, flat)))


if __name__ == "__main__":
    unittest.main()
