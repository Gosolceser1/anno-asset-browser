"""Converted GLBs carry a glTF-standard metallic-roughness texture, not Anno's raw metal map.

Anno's metal map is greyscale (metallic = luma, AO = alpha). Bound unchanged in
glTF's metallicRoughnessTexture its green channel read as roughness ~0, so
Blender and other glTF tools drew wood piles and planks as mirrors.
"""
import io
import json
import os
import struct
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402

from PIL import Image  # noqa: E402

import cfg_text  # noqa: E402
import glb_materials  # noqa: E402
import package_glb  # noqa: E402

CFG = """<Config><Models><Config><ConfigType>MODEL</ConfigType>
<FileName>data/x/rdm/pile.rdm</FileName>
<Materials><Config><ConfigType>MATERIAL</ConfigType><Name>wood</Name><ShaderID>8</ShaderID>
<cModelDiffTex>data/x/maps/pile_diff.psd</cModelDiffTex>
<cModelNormTex>data/x/maps/pile_norm.psd</cModelNormTex>
<cModelMetallicTex>data/x/maps/pile_metal.psd</cModelMetallicTex>
</Config></Materials></Config></Models></Config>"""


def png(mode, size, color):
    out = io.BytesIO()
    Image.new(mode, size, color).save(out, "PNG")
    return out.getvalue()


def gradient_alpha_png(size=(8, 8)):
    image = Image.new("RGBA", size, (128, 128, 255, 0))
    for x in range(size[0]):
        for y in range(size[1]):
            image.putpixel((x, y), (128, 128, 255, x * 32))
    out = io.BytesIO()
    image.save(out, "PNG")
    return out.getvalue()


def channels(png_bytes):
    return Image.open(io.BytesIO(png_bytes)).convert("RGB")


class OrmTextureTests(unittest.TestCase):
    def setUp(self):
        shipped_fixtures.install_sources(self)

    def test_metal_luma_becomes_blue_and_ao_alpha_becomes_red(self):
        metal = png("RGBA", (4, 4), (10, 10, 10, 200))
        orm = channels(glb_materials.gltf_orm_png(metal, gloss=0.25))
        red, green, blue = orm.getpixel((0, 0))
        self.assertEqual(red, 200)  # AO from the metal alpha
        self.assertEqual(blue, 10)  # metallic from the luma
        self.assertEqual(green, round(255 * 0.75))  # roughness = 1 - glossiness

    def test_metallic_uses_the_red_channel(self):
        metal = png("RGBA", (4, 4), (10, 120, 240, 255))
        orm = channels(glb_materials.gltf_orm_png(metal, gloss=0.25))
        self.assertEqual(orm.getpixel((0, 0))[2], 10)

    def test_dark_greyscale_map_is_not_a_mirror(self):
        metal = png("RGBA", (4, 4), (0, 0, 0, 255))
        _red, green, _blue = channels(glb_materials.gltf_orm_png(metal)).getpixel((1, 1))
        self.assertEqual(green, 255)  # no glossiness: fully rough, not roughness 0

    def test_gloss_from_the_normal_alpha_when_it_varies(self):
        metal = png("RGBA", (8, 8), (0, 0, 0, 255))
        orm = channels(glb_materials.gltf_orm_png(metal, gradient_alpha_png(), gloss=0.0))
        greens = [orm.getpixel((x, 4))[1] for x in range(8)]
        self.assertEqual(greens[0], 255)  # alpha 0: no gloss
        self.assertLess(greens[-1], greens[0])  # glossier to the right
        self.assertGreaterEqual(min(greens), round(255 * glb_materials.min_roughness()))


class PatchedMaterialTests(unittest.TestCase):
    def setUp(self):
        shipped_fixtures.install_sources(self)

    def patched(self, **options):
        records = cfg_text.material_records(CFG, "data/x/rdm/pile.rdm")
        maps = {"metal": png("RGBA", (8, 8), (20, 20, 20, 255)),
                "norm": gradient_alpha_png(),
                "diff": png("RGBA", (8, 8), (90, 60, 30, 255))}

        def loader(path, _cfg):
            return next(data for key, data in maps.items() if key in path)

        document = {"asset": {"version": "2.0"}, "materials": [{}]}
        chunk = json.dumps(document).encode()
        chunk += b" " * ((-len(chunk)) % 4)
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "pile.glb"
            path.write_bytes(struct.pack("<III", 0x46546C67, 2, 20 + len(chunk))
                             + struct.pack("<II", len(chunk), 0x4E4F534A) + chunk)
            glb_materials.patch_glb_materials(
                path, records, model_path="data/x/rdm/pile.rdm", cfg_path="data/x/pile.cfg",
                texture_loader=loader, **options)
            raw = path.read_bytes()
        length, _kind = struct.unpack_from("<II", raw, 12)
        return json.loads(raw[20:20 + length])

    def test_standard_slot_holds_an_orm_texture_and_the_viewer_keeps_the_anno_map(self):
        material = self.patched()["materials"][0]
        extra = material["extras"]["annoRda"]
        pbr = material["pbrMetallicRoughness"]
        self.assertIn("metal", extra["boundMaterialTextures"])
        self.assertIsInstance(extra["annoMetalTexture"], int)
        self.assertNotEqual(pbr["metallicRoughnessTexture"]["index"], extra["annoMetalTexture"])
        self.assertEqual(pbr["roughnessFactor"], 1.0)
        self.assertEqual(material["occlusionTexture"]["index"],
                         pbr["metallicRoughnessTexture"]["index"])
        self.assertEqual(material["occlusionTexture"]["strength"], 1.0)
        self.assertTrue(extra["occlusionFromMetal"])

    def test_a_viewer_only_scene_builds_no_orm_map(self):
        full, own = self.patched(), self.patched(standard_maps=False)
        self.assertEqual(len(full["images"]) - len(own["images"]), 1)
        material = own["materials"][0]
        extra = material["extras"]["annoRda"]
        self.assertEqual(material["pbrMetallicRoughness"]["metallicRoughnessTexture"]["index"],
                         extra["annoMetalTexture"])
        self.assertTrue(extra["occlusionFromMetal"])
        self.assertEqual(material["pbrMetallicRoughness"]["roughnessFactor"], 1.0)

    def test_engine_orm_factors_match_the_shader(self):
        # InitPbr AO is full strength; D_GGX clamps roughness at 0.01.
        self.assertEqual(glb_materials.metal_ao_strength(), 1.0)
        self.assertEqual(glb_materials.min_roughness(), 0.01)

    def test_package_merge_rebases_the_anno_metal_index(self):
        material = {"extras": {"annoRda": {"annoMetalTexture": 3, "dyeMaskTexture": 1}}}
        rebased = package_glb._rebase_material(material, 10)
        self.assertEqual(rebased["extras"]["annoRda"]["annoMetalTexture"], 13)
        self.assertEqual(rebased["extras"]["annoRda"]["dyeMaskTexture"], 11)


if __name__ == "__main__":
    unittest.main()
