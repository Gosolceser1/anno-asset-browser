"""Anno's packed normal maps reach Blender's Normal Map node as true XYZ normals.

model_common.fxh (Anno 1800 and 117):

    normalTS.xy = 2.0 * normalSample.xy - 1.0;
    normalTS.z  = sqrt(1.0 - saturate(dot(normalTS.xy, normalTS.xy)));

The normal map's blue channel is the glow mask and alpha is glossiness, so the
io_annocfg Blender template has to rebuild Z from the unbiased RG and encode it
back to 0..1 for Blender's tangent-space Normal Map node at full engine strength.
The old template squared the biased 0..1 RG (giving a too-small or negative Z)
and ran Normal Map at Strength 0.5, which flattened the normal detail in the
Blender viewport and in project GLB exports.

shader_node_templates.py runs inside Blender only; this test evaluates its
node graph through a small in-memory node/socket stand-in.
"""
import ast
import importlib.util
import math
import os
import sys
import types
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TEMPLATES = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg",
                         "shaders", "shader_node_templates.py")


def _load_module():
    package = types.ModuleType("anno_shaders")
    package.__path__ = [os.path.dirname(TEMPLATES)]
    with mock.patch.dict(sys.modules, {"anno_shaders": package}):
        return importlib.import_module("anno_shaders.shader_node_templates")


class _Sockets(list):
    def __init__(self, owner, kind, names=(), lazy=False):
        super().__init__()
        self.owner = owner
        self.kind = kind
        self.lazy = lazy
        for name in names:
            self.append(_Socket(owner, name, kind))

    def __getitem__(self, key):
        if isinstance(key, int):
            while len(self) <= key:
                self.append(_Socket(self.owner, f"in{len(self)}", self.kind))
            return list.__getitem__(self, key)
        for socket in self:
            if socket.name == key:
                return socket
        if self.lazy:
            socket = _Socket(self.owner, key, self.kind)
            self.append(socket)
            return socket
        raise KeyError(key)

    def get(self, key, default=None):
        try:
            return self[key]
        except KeyError:
            return default


class _Socket:
    def __init__(self, node, name, kind):
        self.node = node
        self.name = name
        self.kind = kind  # "in" or "out"
        self.default_value = 0.0
        self._source = None

    @property
    def links(self):
        return [types.SimpleNamespace(from_socket=self._source)] if self._source else []

    @property
    def is_linked(self):
        return self._source is not None


class _Location:
    x = 0.0
    y = 0.0


class _Node:
    def __init__(self, tree, bl_idname):
        self.tree = tree
        self.bl_idname = bl_idname
        self.name = bl_idname
        self.label = ""
        self.location = _Location()
        outputs = {
            "NodeGroupInput": ((), (
                "cNormal", "cMetallic", "Glossiness", "Gloss Factor",
                "cDiffuse", "cDiffuseMultiplier", "Alpha", "cDyeMask",
                "Multi Dye Tint R", "Multi Dye Tint G", "cHeight",
                "cEmissiveColor", "cNightGlow", "Alpha Test", "Ambient Occlusion",
                "On", "Intensity", "Falloff", "Tint"), False),
            "ShaderNodeNewGeometry": ((), ("Incoming",), False),
            "ShaderNodeVectorMath": (("Vector", "Vector"), ("Value",), False),
            "ShaderNodeGamma": (("Color", "Gamma"), ("Color",), False),
            "ShaderNodeMixRGB": (("Fac", "Color1", "Color2"), ("Color",), False),
            "NodeGroupOutput": ((), (), True),
            "ShaderNodeBsdfPrincipled": (
                ("Base Color", "Metallic", "Roughness", "Normal", "Alpha",
                 "Emission Color", "Emission Strength"), ("BSDF",), False),
            "ShaderNodeSeparateColor": (
                ("Color",), ("Red", "Green", "Blue", "Alpha"), False),
            "ShaderNodeCombineColor": (
                ("Red", "Green", "Blue", "Alpha"), ("Color",), False),
            "ShaderNodeNormalMap": (("Strength", "Color"), ("Normal",), False),
            "ShaderNodeBump": (
                ("Strength", "Distance", "Height", "Normal"), ("Normal",), False),
            "ShaderNodeMath": (("Value", "Value", "Value"), ("Value",), False),
            "ShaderNodeRGBToBW": (("Color",), ("Val",), False),
        }
        inputs, outputs, lazy = outputs.get(bl_idname, ((), (), False))
        self.inputs = _Sockets(self, "in", inputs, lazy=lazy)
        self.outputs = _Sockets(self, "out", outputs, lazy=lazy)
        self.operation = ""

    def evaluate(self, name):
        values = [self.tree.value(s) for s in self.inputs]
        if self.bl_idname == "NodeGroupInput":
            return self.outputs[name].default_value
        if self.bl_idname == "ShaderNodeSeparateColor":
            index = {"Red": 0, "Green": 1, "Blue": 2, "Alpha": 3}[name]
            return values[0][index]
        if self.bl_idname == "ShaderNodeCombineColor":
            return tuple(self.tree.value(self.inputs[n])
                         for n in ("Red", "Green", "Blue")) + (1.0,)
        if self.bl_idname == "ShaderNodeMath":
            a, b, c = values
            op = self.operation
            if op == "MULTIPLY_ADD":
                return a * b + c
            if op == "MULTIPLY":
                return a * b
            if op == "ADD":
                return a + b
            if op == "SUBTRACT":
                return a - b
            if op == "MAXIMUM":
                return max(a, b)
            if op in ("LESS_THAN", "GREATER_THAN"):
                return float(a < b if op == "LESS_THAN" else a > b)
            if op == "SQRT":
                return math.sqrt(a)
            if op == "POWER":
                return a ** b
            raise AssertionError(f"unhandled math op {op}")
        if self.bl_idname == "ShaderNodeNewGeometry":
            return self.outputs[name].default_value
        if self.bl_idname == "ShaderNodeGamma":
            return tuple(channel ** values[1] for channel in values[0])
        if self.bl_idname == "ShaderNodeVectorMath":
            return sum(a * b for a, b in zip(*values))
        if self.bl_idname == "ShaderNodeMixRGB":
            amount, first, second = values
            if isinstance(second, float):
                second = (second,) * 3
            if self.blend_type == "MULTIPLY":
                second = [a * b for a, b in zip(first, second)]
            return tuple(a + (b - a) * amount for a, b in zip(first, second))
        if self.bl_idname == "ShaderNodeNormalMap":
            return tuple(values[1])
        if self.bl_idname == "ShaderNodeBump":
            return self.tree.value(self.inputs["Normal"])
        if self.bl_idname == "ShaderNodeBsdfPrincipled":
            return None
        raise AssertionError(f"unhandled node {self.bl_idname}")


class _Links:
    def __init__(self, tree):
        self.tree = tree

    def new(self, input_socket, output_socket):
        # Template calls links.new(input_socket, output_socket) everywhere.
        input_socket._source = output_socket
        return True


class _Nodes(list):
    def __init__(self, tree):
        super().__init__()
        self.tree = tree

    def new(self, bl_idname):
        node = _Node(self.tree, bl_idname)
        self.append(node)
        return node


class _Tree:
    def __init__(self):
        self.nodes = _Nodes(self)
        self.links = _Links(self)

    def value(self, socket):
        if socket.kind == "in":
            if socket._source is not None:
                return self.value(socket._source)
            return socket.default_value
        return socket.node.evaluate(socket.name)


class AddonNormalMapTests(unittest.TestCase):
    def setUp(self):
        self.module = _load_module()

    def _template(self):
        tree = _Tree()
        return tree, self.module.ShaderTemplate(tree)

    def _normal_map(self, red, green):
        tree, template = self._template()
        template.inputs["cNormal"].default_value = (red, green, 0.0, 1.0)
        template.add_normal("cNormal")
        node = next(n for n in tree.nodes if n.bl_idname == "ShaderNodeNormalMap")
        return tree, node

    def test_normal_map_runs_at_full_engine_strength(self):
        _tree, node = self._normal_map(0.65, 0.65)
        self.assertEqual(_tree.value(node.inputs["Strength"]), 1.0)

    def test_rebuilt_z_matches_the_engine_unbias_formula(self):
        for red, green in ((0.5, 0.5), (0.65, 0.65), (0.85, 0.35),
                           (0.2, 0.8), (1.0, 1.0)):
            tree, node = self._normal_map(red, green)
            color = tree.value(node.inputs["Color"])
            x, y = 2.0 * red - 1.0, 2.0 * green - 1.0
            z = math.sqrt(max(0.0, 1.0 - min(1.0, x * x + y * y)))
            self.assertAlmostEqual(color[0], red, places=6)
            # The games' green counts down the picture, Blender's up.
            self.assertAlmostEqual(color[1], 1.0 - green, places=6)
            self.assertAlmostEqual(color[2], 0.5 + 0.5 * z, places=6)
            # Blender's Normal Map node decodes 2 * color - 1: the decoded
            # direction is the engine's unit tangent-space normal.
            decoded = [2.0 * c - 1.0 for c in color[:3]]
            length = math.sqrt(sum(v * v for v in decoded))
            # The engine normalizes the transformed tangent-space normal
            # (normalize(MUL(normalTS, mtxTangent))), so compare directions.
            engine_length = math.sqrt(x * x + y * y + z * z)
            self.assertAlmostEqual(decoded[0] / length, x / engine_length, places=6)
            self.assertAlmostEqual(decoded[1] / length, -y / engine_length, places=6)
            self.assertAlmostEqual(decoded[2] / length, z / engine_length, places=6)

    def test_biased_rg_no_longer_produces_a_negative_z(self):
        # The old template computed sqrt(1 - R^2 - G^2) on biased RG and fed
        # it straight into Normal Map; at (0.65, 0.65) that was 0.393 -> z -0.21.
        _tree, node = self._normal_map(0.65, 0.65)
        color = _tree.value(node.inputs["Color"])
        self.assertGreater(color[2], 0.9)

    def test_gloss_factor_multiplies_gloss_before_roughness(self):
        tree, template = self._template()
        template.inputs["Glossiness"].default_value = 0.8
        template.inputs["Gloss Factor"].default_value = 0.5
        template.add_gloss("Glossiness")
        principled = next(n for n in tree.nodes
                          if n.bl_idname == "ShaderNodeBsdfPrincipled")
        # roughness = 1 - saturate(gloss * factor) = 1 - 0.4 = 0.6
        self.assertAlmostEqual(tree.value(principled.inputs["Roughness"]), 0.6)

    def test_gloss_without_a_gloss_factor_input_uses_gloss_only(self):
        tree, template = self._template()
        template.inputs = {
            "Glossiness": template.inputs["Glossiness"],
        }
        template.inputs["Glossiness"].default_value = 0.8
        template.add_gloss("Glossiness")
        principled = next(n for n in tree.nodes
                          if n.bl_idname == "ShaderNodeBsdfPrincipled")
        self.assertAlmostEqual(tree.value(principled.inputs["Roughness"]), 0.2)

    def test_metallic_uses_the_red_channel(self):
        tree, template = self._template()
        template.inputs["cMetallic"].default_value = (0.25, 0.75, 0.5, 1.0)
        template.add_metallic("cMetallic")
        principled = next(n for n in tree.nodes
                          if n.bl_idname == "ShaderNodeBsdfPrincipled")
        self.assertAlmostEqual(tree.value(principled.inputs["Metallic"]), 0.25)



class GameRuleTests(unittest.TestCase):
    """The rules of the game's shaders that the Principled node does not know."""

    def setUp(self):
        self.tree = _Tree()
        self.template = _load_module().ShaderTemplate(self.tree)
        self.inputs = self.template.inputs

    def _result(self, name):
        return self.tree.value(self.template.bdsf.inputs[name])

    def _albedo(self, *color):
        self.inputs["cDiffuse"].default_value = color
        self.tree.links.new(self.template.bdsf.inputs["Base Color"], self.inputs["cDiffuse"])

    def test_alpha_is_cut_hard_at_the_limit(self):
        self.template.add_alpha_test("Alpha", "Alpha Test")
        for limit, alpha, expected in ((0.25, 0.2, 0.0), (0.25, 0.25, 1.0), (0.25, 0.6, 1.0),
                                       (0.0, 0.2, 0.2), (0.0, 0.0, 0.0)):
            with self.subTest(limit=limit, alpha=alpha):
                self.inputs["Alpha Test"].default_value = limit
                self.inputs["Alpha"].default_value = alpha
                self.assertAlmostEqual(self._result("Alpha"), expected)

    def test_occlusion_darkens_the_diffuse_part_only(self):
        self._albedo(0.8, 0.4, 0.2)
        self.template.add_occlusion("Ambient Occlusion", self.inputs["cMetallic"])
        self.inputs["Ambient Occlusion"].default_value = 0.25
        for metal, factor in ((0.0, 0.25), (0.5, 0.625), (1.0, 1.0)):
            with self.subTest(metal=metal):
                self.inputs["cMetallic"].default_value = metal
                for got, albedo in zip(self._result("Base Color"), (0.8, 0.4, 0.2)):
                    self.assertAlmostEqual(got, albedo * factor)

    def test_cfg_colours_are_made_linear_only_with_the_games_gamma(self):
        self.inputs["Tint"].default_value = (0.5, 2.0, 1.0)
        for text, expected in (("2.0", (0.25, 4.0, 1.0)), ("", (0.5, 2.0, 1.0))):
            with self.subTest(gamma=text), \
                    mock.patch.dict(os.environ, {"ANNO_RDA_COLOR_GAMMA": text}):
                self.assertEqual(
                    self.tree.value(self.template._linear(self.inputs["Tint"], (0, 0))),
                    expected)

    def test_sheen_is_the_games_formula(self):
        self._albedo(0.8, 0.4, 0.2)
        normal = types.SimpleNamespace(outputs={"Normal": self.inputs["cNormal"]})
        self.inputs["cNormal"].default_value = (0.0, 0.0, 1.0)
        self.template.add_sheen(normal, "On", "Intensity", "Falloff", "Tint")
        geometry = next(n for n in self.tree.nodes if n.bl_idname == "ShaderNodeNewGeometry")
        for key, value in (("Intensity", 0.5), ("Falloff", 3.0), ("Tint", (1.0, 0.0, 0.0))):
            self.inputs[key].default_value = value
        for on, facing in ((1.0, 1.0), (1.0, 0.25), (1.0, -0.5), (0.0, 0.25)):
            with self.subTest(on=on, facing=facing):
                self.inputs["On"].default_value = on
                geometry.outputs["Incoming"].default_value = (0.0, 0.0, facing)
                amount = on * 0.5 * (1.0 - max(facing, 0.0)) ** 3.0
                for got, albedo, tint in zip(self._result("Base Color"), (0.8, 0.4, 0.2),
                                             (1.0, 0.0, 0.0)):
                    self.assertAlmostEqual(got, albedo + (tint - albedo) * amount)

    def test_export_knows_every_preview_only_node(self):
        self._albedo(0.8, 0.4, 0.2)
        normal = types.SimpleNamespace(outputs={"Normal": self.inputs["cNormal"]})
        self.template.add_alpha_test("Alpha", "Alpha Test")
        self.template.add_sheen(normal, "On", "Intensity", "Falloff", "Tint")
        self.template.add_occlusion("Ambient Occlusion", self.inputs["cMetallic"])
        with open(os.path.join(ROOT, "app", "blender_project.py"), encoding="utf-8") as fh:
            tree = ast.parse(fh.read())
        known = next(ast.literal_eval(node.value) for node in tree.body
                     if isinstance(node, ast.Assign)
                     and node.targets[0].id == "PREVIEW_ONLY_INPUTS")
        named = {node.name: node for node in self.tree.nodes if node.name.startswith("Anno")}
        self.assertEqual(set(named), set(known))
        self.inputs["Alpha"].default_value = 0.2
        self.inputs["Alpha Test"].default_value = 0.25
        self.inputs["Ambient Occlusion"].default_value = 0.5
        for name, index in known.items():
            named[name].inputs[index]._source = None
        self.assertAlmostEqual(self._result("Alpha"), 0.2)
        for got, albedo in zip(self._result("Base Color"), (0.8, 0.4, 0.2)):
            self.assertAlmostEqual(got, albedo)


if __name__ == "__main__":
    unittest.main()
