"""The wind ripples in the surface of cloth (cloth_ripples), both games."""
import os
import sys
import tempfile
import unittest
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import cloth_1800  # noqa: E402
import cloth_ripples  # noqa: E402
import mesh_viewer  # noqa: E402
import null_texture_117  # noqa: E402
import null_texture_1800  # noqa: E402
import shader_sources  # noqa: E402
import test_cloth_1800  # noqa: E402

# How the two games write it, with made-up numbers.
SHADERS = {
    "117": "output.RippleCoord.xy = p.xz * MATERIAL_CONSTANT(Cloth, cRippleTiling)"
           " + float2(cTimer.x, 0) * MATERIAL_CONSTANT(Cloth, cRippleSpeed) *  0.25;\n"
           "output.RippleCoord.zw = p.xz * MATERIAL_CONSTANT(Cloth, cRippleTiling)"
           " + float2(cTimer.x, 0) * MATERIAL_CONSTANT(Cloth, cRippleSpeed) * -0.125;\n",
    "1800": "output.RippleCoord.xy = p.xz * cRippleTiling"
            " + float2(cTimer.x, 0) * cRippleSpeed *  0.5;\n"
            "output.RippleCoord.zw = p.xz * cRippleTiling"
            " + float2(cTimer.x, 0) * cRippleSpeed * -0.75;\n",
}
TAGS = {"RIPPLES_ENABLED": "1", "cRippleTiling": "0.4", "cRippleSpeed": "2",
        "cRippleNormalIntensity": "1.5", "cClothRippleTex": "maps/ripple.psd"}
SCHEMA = SimpleNamespace(float_default=lambda material, name: {
    ("Cloth", "cRippleSpeed"): 3.0}.get((material, name)))


class RecordTests(unittest.TestCase):
    def record(self, game="117", text=None, **changed):
        tags = {**TAGS, **changed}
        with mock.patch.object(shader_sources, "source_text",
                               return_value=SHADERS[game] if text is None else text), \
                mock.patch.object(shader_sources, "_CONSTANT_CACHE", {}):
            return cloth_ripples.record(game, lambda name: tags.get(name, ""), SCHEMA)

    def test_each_game_reads_its_own_shader(self):
        self.assertEqual(self.record()["scroll"], [0.25, -0.125])
        self.assertEqual(self.record("1800")["scroll"], [0.5, -0.75])

    def test_values_come_from_the_cfg_then_from_the_declaration(self):
        self.assertEqual(self.record()["speed"], 2.0)
        self.assertEqual(self.record(cRippleSpeed="")["speed"], 3.0)
        self.assertIsNone(self.record(cRippleTiling=""))

    def test_none_when_switched_off_or_not_found(self):
        self.assertIsNone(self.record(RIPPLES_ENABLED="0"))
        self.assertIsNone(self.record(text=""))

    def test_each_game_samples_zeros_without_a_picture_by_its_own_rule(self):
        unnamed = {"cloth_ripple": self.record(cClothRippleTex="")}
        for rule, own, other in ((null_texture_117, "117", "1800"),
                                 (null_texture_1800, "1800", "117")):
            self.assertTrue(rule.cloth_ripples_on_nothing(own, unnamed))
            self.assertFalse(rule.cloth_ripples_on_nothing(other, unnamed))
            self.assertFalse(rule.cloth_ripples_on_nothing(
                own, {"cloth_ripple": self.record()}))


class PlaceTests(unittest.TestCase):
    def test_every_triangle_knows_the_place_of_its_cloth(self):
        read = mesh_viewer.GlbModel.__dict__["_add_primitive"]

        def with_ripple(model, *args, **kwargs):
            for info in model.material_info.values():
                info["cloth_ripple"] = {"tiling": 1.0}
            return read(model, *args, **kwargs)

        with tempfile.TemporaryDirectory() as folder, \
                mock.patch.object(mesh_viewer.GlbModel, "_add_primitive", with_ripple), \
                mock.patch.object(cloth_1800, "edge_limits", return_value=(0.3,)):
            path = os.path.join(folder, "banner.glb")
            test_cloth_1800.cloth_glb(path)
            model = mesh_viewer.GlbModel(path)
        self.assertGreater(len(model.triangles), 8)
        self.assertEqual(set(model.plant_wind), set(range(len(model.triangles))))
        corner, = {floats[at:at + 16] for floats in model.plant_wind.values()
                   for at in (0, 16, 32)}
        self.assertEqual(corner[:2], (1.0, 3.0))        # its place, X not mirrored
        self.assertEqual((corner[5], corner[6]), (cloth_ripples.MODE, -1.0))


if __name__ == "__main__":
    unittest.main()
