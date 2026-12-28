"""CFG lights import as small, short-range bulbs, not Blender's 1000 W default
(anno_objects.py needs Blender, so only the pure helper is compiled out)."""
import ast
import os
import types
import unittest
import xml.etree.ElementTree as ET

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ANNO_OBJECTS = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg", "anno_objects.py")
HELPERS = ("LIGHT_WATTS_PER_SQUARE_METRE", "LIGHT_BULB_RADIUS", "configure_light_falloff")


def load_helper():
    with open(ANNO_OBJECTS, encoding="utf-8") as fh:
        tree = ast.parse(fh.read())
    body = [node for node in tree.body
            if (isinstance(node, ast.FunctionDef) and node.name in HELPERS)
            or (isinstance(node, ast.Assign) and getattr(node.targets[0], "id", "") in HELPERS)]
    namespace = {}
    exec(compile(ast.Module(body, []), ANNO_OBJECTS, "exec"), namespace)
    return namespace["configure_light_falloff"]


def street_lamp(extra=""):
    return ET.fromstring(
        "<Config><Diffuse.a>0.7</Diffuse.a><Range>1.3</Range>" + extra + "</Config>")


class LightFalloffTests(unittest.TestCase):
    def setUp(self):
        self.configure = load_helper()

    def test_street_lamp_is_a_small_short_range_bulb(self):
        light = types.SimpleNamespace(energy=1000.0, shadow_soft_size=1.0,
                                      use_custom_distance=False, cutoff_distance=40.0)
        self.configure(light, street_lamp())
        self.assertAlmostEqual(light.energy, 25.0 * 1.3 * 1.3 * 0.7, places=4)
        self.assertLess(light.energy, 100.0)
        self.assertEqual(light.shadow_soft_size, 0.05)
        self.assertTrue(light.use_custom_distance)
        self.assertAlmostEqual(light.cutoff_distance, 1.3)

    def test_missing_or_bad_fields_fall_back_without_raising(self):
        light = types.SimpleNamespace(energy=1000.0, shadow_soft_size=1.0)
        self.configure(light, ET.fromstring("<Config><Range>x</Range></Config>"))
        self.assertAlmostEqual(light.energy, 25.0)
        self.assertFalse(hasattr(light, "cutoff_distance"))


if __name__ == "__main__":
    unittest.main()
