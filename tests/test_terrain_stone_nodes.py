"""Anno 1800's rocks in Blender: shader source to steps (hlsl_nodes,
terrain_stone_nodes) and steps to nodes (node_program)."""
import json
import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import blender_shader_rules  # noqa: E402
import hlsl_nodes  # noqa: E402
import shader_sources  # noqa: E402
import terrain_stone_nodes as rocks  # noqa: E402
from hlsl_nodes import Shader, Value  # noqa: E402

with mock.patch.dict(sys.modules, {"bpy": SimpleNamespace()}):
    sys.modules.pop("node_program", None)
    import node_program  # noqa: E402

FUNCTIONS = """
float Twice(float x) { return x * 2; }
vec3 Twice(vec3 x) { return x * 3; }
void Swap(inout vec3 a, inout vec3 b) { vec3 c = a; a = b; b = c; }
"""


def worked_out(program, given):
    """The outputs of finished steps for *given* ``{(operation, name): number}``."""
    made = []

    def found(part):
        if isinstance(part, list) and len(part) == 2:
            return made[part[0]][part[1]]
        return part

    for operation, *arguments in program["steps"]:
        values = [found(argument) for argument in arguments]
        if operation in ("place", "setting"):
            made.append([given[values[0]]])
        elif operation == "separate":
            made.append(values[0])
        else:
            work = hlsl_nodes.NUMBERS.get(operation) or hlsl_nodes.TRIPLES[operation]
            made.append([work(*values)])
    return {name: found(ref) for name, ref in program["outputs"].items()}


def run(body, **given):
    """Works *body* through on unknown a, b (triples) and t (a number)."""
    shader = Shader(FUNCTIONS, {"Pair": {"one": "vec3", "two": "float"}}, {})
    unknown = {name: Value(3, shader.program.step("place", name)) for name in "ab"}
    unknown["t"] = Value(1, shader.program.step("setting", "t"))
    end = shader.run("{" + body + "}", unknown)
    program = shader.program.finished({"r": end["r"].v})
    values = {"a": [1.0, 2.0, 3.0], "b": [4.0, 5.0, 6.0], "t": 0.25, **given}
    return worked_out(json.loads(json.dumps(program)), values)["r"], program


class Steps(unittest.TestCase):
    def test_sums_and_letters(self):
        self.assertEqual(run("vec3 r = a * 2 + b.zyx;")[0], [8.0, 9.0, 10.0])
        self.assertEqual(run("vec3 r = a; r.x = 9; r.yz = b.xy;")[0], [9.0, 4.0, 5.0])
        self.assertEqual(run("float r = dot(a, b) - t;")[0], 31.75)
        self.assertEqual(run("vec3 r = 1 - a; r *= t;")[0], [0.0, -0.25, -0.5])

    def test_the_version_for_the_size(self):
        self.assertEqual(run("vec3 r = Twice(a);")[0], [3.0, 6.0, 9.0])
        self.assertEqual(run("float r = Twice(t);")[0], 0.5)

    def test_a_function_that_changes_what_it_got(self):
        self.assertEqual(run("Swap(a, b); vec3 r = a;")[0], [4.0, 5.0, 6.0])

    def test_a_struct_and_a_matrix(self):
        self.assertEqual(run("Pair p; p.one = b; p.two = t; vec3 r = p.one * p.two;")[0],
                         [1.0, 1.25, 1.5])
        text = "mat3 m; m[0] = a; m[1] = b; m[2] = a; "
        self.assertEqual(run(text + "vec3 r = MUL(vec3(1, 2, 0), m);")[0], [9.0, 12.0, 15.0])
        self.assertEqual(run(text + "vec3 r = MUL(m, vec3(1, 0, 0));")[0], [1.0, 4.0, 1.0])

    def test_a_question_only_the_drawing_can_answer(self):
        text = "vec3 r = a; if (t > 0.5) { r = b; }"
        self.assertEqual(run(text)[0], [1.0, 2.0, 3.0])
        self.assertEqual(run(text, t=0.75)[0], [4.0, 5.0, 6.0])

    def test_known_answers_and_unused_steps_are_left_out(self):
        _value, program = run("vec3 c = cross(a, b); vec3 r = a; if (!false_) { r = b; }"
                              .replace("!false_", "0 > 1"))
        self.assertEqual(program["steps"], [["place", "a"]])
        self.assertEqual(run("float r = mix(1, 3, 0.5) + saturate(7);")[1]["steps"], [])

    def test_an_unknown_word_is_not_guessed(self):
        with self.assertRaises(hlsl_nodes.NotFound):
            run("float r = Mystery(t);")
        with self.assertRaises(hlsl_nodes.NotFound):
            run("float r = t + cUnknown;")


class Programs(unittest.TestCase):
    def test_source_without_the_functions(self):
        with mock.patch.object(shader_sources, "source_text", return_value="void other() { }"), \
                mock.patch.dict(rocks._made, clear=True), \
                mock.patch.object(rocks.debug_tools, "log") as log:
            self.assertEqual(rocks.programs(), [])
            self.assertEqual(rocks.programs(), [])
            self.assertEqual(blender_shader_rules.rock_shaders("1800"), "")
        self.assertEqual(log.call_count, 1)

    def test_only_for_the_game_it_was_read_from(self):
        with mock.patch.object(rocks, "programs", return_value=[{"switches": []}]) as programs:
            self.assertEqual(blender_shader_rules.rock_shaders("117"), "")
            programs.assert_not_called()
            handed = json.loads(blender_shader_rules.rock_shaders("1800"))
        self.assertEqual(handed["programs"], [{"switches": []}])
        self.assertEqual(handed["textures"]["cSubSurfaceTex"], "iceTexture")
        self.assertEqual(handed["variants"]["1"], ["ENABLE_TERRAIN_MATERIAL"])

    def test_the_textures_a_rock_leaves_to_the_effect(self):
        program = {"switches": ["ENABLE_ARCTIC_SHADING"], "textures": ["own", "ice"],
                   "defaults": {"own": "own.png", "ice": "ice.png"}}
        text = "<Prop><Type>%s</><own>mine.psd</><ice></><ENABLE_ARCTIC_SHADING>%d</></>"
        with mock.patch.object(rocks, "programs", return_value=[program]):
            self.assertEqual(rocks.default_textures(text % ("Terrain", 1)), ["ice.png"])
            self.assertEqual(rocks.default_textures(text % ("Terrain", 0)), [])
            self.assertEqual(rocks.default_textures(text % ("Plant", 1)), [])


class Nodes(unittest.TestCase):
    def test_every_calculation_has_a_node(self):
        with open(node_program.__file__, encoding="utf-8") as file:
            text = file.read()
        for name in (*hlsl_nodes.NUMBERS, *hlsl_nodes.TRIPLES):
            self.assertTrue(name in node_program._MATH or name in node_program._VECTOR
                            or f'"{name}"' in text, name)

    def test_the_program_for_exactly_these_switches(self):
        programs = [{"switches": ["A"]}, {"switches": ["B"]}, {"switches": ["A", "B"]}]
        self.assertIs(node_program.chosen(programs, ["B", "A", "other"]), programs[2])
        self.assertIs(node_program.chosen(programs, ["B"]), programs[1])
        self.assertIsNone(node_program.chosen(programs, ["other"]))
        self.assertIsNone(node_program.chosen([], ["A"]))


if __name__ == "__main__":
    unittest.main()
