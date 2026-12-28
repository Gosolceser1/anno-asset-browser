import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(__file__)), "app"))

import debug_tools  # noqa: E402


class FakeImage:
    def __init__(self, size, color):
        from PIL import Image
        self._image = Image.new("RGB", size, color)
        self.size = size

    def convert(self, mode):
        return self._image.convert(mode)


class FakeModel:
    def __init__(self, normals=True):
        tri = ((0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0))
        uv = ((0, 0), (1, 0), (0, 1))
        self.triangles = [(tri, uv, 0), (tri, uv, 1)]
        n = ((0.0, 0.0, 1.0),) * 3
        self.triangle_normals = [n, n] if normals else [None, None]
        self.material_info = {
            0: {"material_name": "skin", "dye_mask_bound": True},
            1: {"material_name": "cloth"},
        }
        self.embedded_textures = {}
        self.skin = None


class ModelHealthTests(unittest.TestCase):
    def test_reports_untextured_dark_and_dye(self):
        textures = {0: FakeImage((64, 64), (0, 0, 0))}
        health = debug_tools.model_health(FakeModel(), textures)
        text = "\n".join(health["warnings"])
        self.assertIn("UNTEXTURED: cloth", text)
        self.assertIn("DARK_TEXTURE: skin", text)
        self.assertIn("LOW_RES_TEXTURE: skin", text)
        self.assertIn("PLAYER_DYE: skin", text)
        self.assertEqual(health["facts"]["normals_pct"], 100.0)

    def test_missing_normals_flagged(self):
        health = debug_tools.model_health(
            FakeModel(normals=False), {0: FakeImage((512, 512), (200, 180, 160)),
                                       1: FakeImage((512, 512), (200, 180, 160))})
        self.assertTrue(any(w.startswith("NO_NORMALS") for w in health["warnings"]))
        self.assertFalse(any(w.startswith("UNTEXTURED") for w in health["warnings"]))

    def test_water_and_glass_are_not_untextured(self):
        model = FakeModel()
        model.material_info[1]["shader_name"] = "Liquid"   # model_water.fx: no diffuse slot
        model.material_info[0]["shader_name"] = "glass"
        health = debug_tools.model_health(model, {})
        self.assertFalse(any(w.startswith("UNTEXTURED") for w in health["warnings"]))

    def test_degenerate_triangles_name_their_material(self):
        model = FakeModel()
        flat = ((0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (2.0, 0.0, 0.0))
        model.triangles += [(flat, ((0, 0),) * 3, 1)] * 2
        model.triangle_normals += [((0.0, 0.0, 1.0),) * 3] * 2
        health = debug_tools.model_health(model, {})
        self.assertIn("DEGENERATE: 2 zero-area triangles (most in: cloth 2)", health["warnings"])

    def test_clip_on_rigid_mesh_flagged(self):
        class Clip:
            tracks = []
        health = debug_tools.model_health(FakeModel(), {}, Clip())
        self.assertTrue(any(w.startswith("CLIP_MISMATCH") for w in health["warnings"]))


if __name__ == "__main__":
    unittest.main()
