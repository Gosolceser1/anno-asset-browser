"""Blender previews keep an untextured material's own alpha (water 0.45,
clipped cutout volumes 0) and read BLEND materials whose cutoff is None."""
import os
import sys
import types
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import blender_preview_utils  # noqa: E402


class _Socket:
    def __init__(self, value=1.0):
        self.links = []
        self.default_value = value


class _Principled:
    type = "BSDF_PRINCIPLED"

    def __init__(self, alpha):
        self.inputs = {"Alpha": _Socket(alpha), "Base Color": _Socket()}


class _Material:
    def __init__(self, name, extras, alpha):
        self.name = name
        self.node_tree = types.SimpleNamespace(
            nodes=[_Principled(alpha)], links=types.SimpleNamespace(remove=None))
        self.surface_render_method = "UNSET"
        self._data = {"annoRda": extras}

    def get(self, key, default=None):
        return self._data.get(key, default)

    def alpha(self):
        return self.node_tree.nodes[0].inputs["Alpha"].default_value


class AlphaContractTests(unittest.TestCase):
    def test_untextured_water_keeps_its_alpha_and_blends(self):
        water = _Material("anno_liquid", {"alphaMode": "BLEND", "alphaCutoff": None}, 0.45)
        self.assertEqual(blender_preview_utils.configure_anno_material_alpha(water), "BLEND")
        self.assertEqual(water.surface_render_method, "BLENDED")
        self.assertAlmostEqual(water.alpha(), 0.45)

    def test_clipped_cutout_volume_stays_invisible(self):
        volume = _Material("anno_cutout", {"alphaMode": "MASK", "alphaCutoff": 0.5}, 0.0)
        self.assertEqual(blender_preview_utils.configure_anno_material_alpha(volume), "MASK")
        self.assertEqual(volume.alpha(), 0.0)

    def test_opaque_material_is_forced_opaque(self):
        wall = _Material("anno_default", {"alphaMode": "OPAQUE", "alphaCutoff": None}, 0.3)
        self.assertEqual(blender_preview_utils.configure_anno_material_alpha(wall), "OPAQUE")
        self.assertEqual(wall.alpha(), 1.0)


if __name__ == "__main__":
    unittest.main()
