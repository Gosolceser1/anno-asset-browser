import io
import os
import sys
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402
import glb_io  # noqa: E402
import glb_materials  # noqa: E402
from PIL import Image  # noqa: E402


def _normal_png():
    """A flat normal map whose blue (glow) channel is lit at one texel only."""
    image = Image.new("RGBA", (8, 8), (128, 128, 0, 200))
    image.putpixel((0, 0), (128, 128, 255, 200))
    out = io.BytesIO()
    image.save(out, "PNG")
    return out.getvalue()

def _record(**extra):
    rec = {"name": "prop", "shader": -1, "enabled": "1", "diffuse": "", "color": (1.0, 1.0, 1.0),
           "cutout": False, "alpha_mode": "", "alpha_cutoff": None, "double_sided": None,
           "material_source": "PRP", "prop_type": "SimplePBR", "vertex_format": "",
           "prp_settings": (), "uninterpreted_prp_fields": (), "texture_references": (),
           "emissive": (2.0, 2.0, 2.0)}
    rec.update(extra); return rec

def _patch(record, loader=None):
    doc = {"asset": {"version": "2.0"}, "buffers": [{"byteLength": 0}],
           "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "material": 0}]}],
           "materials": [{"pbrMetallicRoughness": {}}]}
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "m.glb")
        glb_io.write_glb_file(path, doc, b"")
        glb_materials.patch_glb_materials(path, [record], model_path="m.rdm", cfg_path="m.prp",
                                          texture_loader=loader)
        g = glb_io.read_glb_file(path)
    return g.doc, g.binary

class GlowMask(unittest.TestCase):
    def test_glow_without_any_mask_does_not_light_the_whole_surface(self):
        doc, _ = _patch(_record())
        self.assertNotIn("emissiveFactor", doc["materials"][0])

    def test_glow_is_masked_by_the_normal_map_blue_channel(self):
        shipped_fixtures.install_sources(self)
        rec = _record(texture_references=(("cModelNormalTex", "n.psd", "n_0.dds"),))
        doc, binary = _patch(rec, loader=lambda path, cfg: _normal_png())
        mat = doc["materials"][0]
        info = mat["extras"]["annoRda"]
        self.assertEqual(mat["emissiveFactor"], [1.0, 1.0, 1.0])
        self.assertEqual(mat["emissiveTexture"]["index"], info["glowMaskTexture"])
        image = doc["images"][doc["textures"][info["glowMaskTexture"]]["source"]]
        view = doc["bufferViews"][image["bufferView"]]
        mask = Image.open(io.BytesIO(binary[view["byteOffset"]:view["byteOffset"] + view["byteLength"]]))
        self.assertEqual(mask.convert("L").getpixel((0, 0)), 255)
        self.assertEqual(mask.convert("L").getpixel((4, 4)), 0)

if __name__ == "__main__":
    unittest.main()
