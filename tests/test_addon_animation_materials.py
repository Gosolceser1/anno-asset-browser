"""An animation clip's posed copy of a model wears the model's materials, not the
glTF importer's untextured Material_N placeholders (white patches in Blender).
anno_objects.py needs Blender, so only the pure helper is compiled out."""
import ast
import os
import re
import types
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ANNO_OBJECTS = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg", "anno_objects.py")
HELPERS = ("_PLACEHOLDER_MATERIAL_RE", "share_model_materials")


def load_helper():
    with open(ANNO_OBJECTS, encoding="utf-8") as fh:
        tree = ast.parse(fh.read())
    body = [node for node in tree.body
            if (isinstance(node, ast.FunctionDef) and node.name in HELPERS)
            or (isinstance(node, ast.Assign) and getattr(node.targets[0], "id", "") in HELPERS)]
    namespace = {"re": re}
    exec(compile(ast.Module(body, []), ANNO_OBJECTS, "exec"), namespace)
    return namespace["share_model_materials"]


def material(name):
    return types.SimpleNamespace(name=name)


def mesh(*slot_names):
    return types.SimpleNamespace(data=types.SimpleNamespace(
        materials=[material(name) if name else None for name in slot_names]))


class ShareModelMaterialsTests(unittest.TestCase):
    def setUp(self):
        self.share = load_helper()
        self.model = [material("skin"), material("cloth"), material("hair")]

    def test_placeholder_slots_take_the_model_material_of_their_index(self):
        posed = mesh("Material_0.001", "Material_2.004", "Material_1")
        shared, placeholders = self.share(self.model, [posed])
        self.assertEqual([m.name for m in posed.data.materials], ["skin", "hair", "cloth"])
        self.assertEqual(shared, 3)
        self.assertEqual(sorted(p.name for p in placeholders),
                         ["Material_0.001", "Material_1", "Material_2.004"])

    def test_other_slots_and_out_of_range_indices_are_kept(self):
        posed = mesh("anno_glass", "Material_7", None, "Material_01x")
        shared, placeholders = self.share(self.model, [posed])
        self.assertEqual([m.name if m else None for m in posed.data.materials],
                         ["anno_glass", "Material_7", None, "Material_01x"])
        self.assertEqual((shared, placeholders), (0, []))

    def test_a_missing_model_material_leaves_the_slot_alone(self):
        posed = mesh("Material_1")
        shared, _placeholders = self.share([material("skin"), None], [posed])
        self.assertEqual(posed.data.materials[0].name, "Material_1")
        self.assertEqual(shared, 0)


if __name__ == "__main__":
    unittest.main()
