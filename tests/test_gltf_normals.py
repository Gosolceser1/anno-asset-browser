"""Converted GLBs give glTF tools standard normals and dielectric defaults.

Anno normal maps store only X/Y (B = glow, alpha = gloss). Bound unchanged in
glTF's normalTexture, B = 0 read as Z = -1 (normals into the surface), and a
premultiplied Pillow resize zeroed X/Y wherever gloss was 0. Blender then drew
roofs as grey environment reflections. Materials without a metal map kept
RDM4's metallicFactor 1 and imported as full metal.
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

from PIL import Image  # noqa: E402

import anno_asset_browser  # noqa: E402
import glb_materials  # noqa: E402
import package_glb  # noqa: E402


def png(image):
    out = io.BytesIO()
    image.save(out, "PNG")
    return out.getvalue()


def anno_normal(size=(4, 4), xy=(128, 128), gloss=0):
    return Image.new("RGBA", size, (*xy, 0, gloss))


def patch(records, loader, **options):
    document = {
        "asset": {"version": "2.0"},
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "material": 0}]}],
        "materials": [{"pbrMetallicRoughness": {"metallicFactor": 1.0}}],
        "buffers": [{"byteLength": 0}],
    }
    blob = json.dumps(document, separators=(",", ":")).encode("utf-8")
    blob += b" " * ((-len(blob)) % 4)
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "m.glb"
        path.write_bytes(struct.pack("<III", 0x46546C67, 2, 20 + len(blob))
                         + struct.pack("<II", len(blob), 0x4E4F534A) + blob)
        glb_materials.patch_glb_materials(path, records, model_path="m.rdm",
                                          cfg_path="m.cfg", texture_loader=loader,
                                          **options)
        glb = package_glb.glb_io.read_glb_file(str(path))
    return glb.doc, bytes(glb.binary)


def texture_image(doc, binary, index):
    view = doc["bufferViews"][doc["images"][doc["textures"][index]["source"]]["bufferView"]]
    start = view.get("byteOffset", 0)
    return Image.open(io.BytesIO(binary[start:start + view["byteLength"]]))


def record(**extra):
    base = {"shader": 8, "name": "roof", "color": None, "enabled": "1",
            "cutout": False, "texture_references": ()}
    base.update(extra)
    return base


class GltfNormalTests(unittest.TestCase):
    def test_flat_anno_normal_becomes_plus_z(self):
        out = Image.open(io.BytesIO(glb_materials.gltf_normal_png(png(anno_normal()))))
        self.assertEqual(out.mode, "RGB")
        red, green, blue = out.getpixel((0, 0))
        self.assertEqual((red, green), (128, 128))
        self.assertGreaterEqual(blue, 254)  # Z = +1, not B = 0 (into the surface)

    def test_tilted_normal_keeps_unit_length(self):
        out = Image.open(io.BytesIO(glb_materials.gltf_normal_png(
            png(anno_normal(xy=(218, 128))))))  # X ~ 0.71
        self.assertAlmostEqual(out.getpixel((0, 0))[2], 218, delta=2)  # Z ~ 0.70

    def test_patch_binds_standard_normal_and_keeps_anno_map_for_viewer(self):
        textures = {"n.psd": png(anno_normal(gloss=0))}
        rec = record(texture_references=(("cModelNormalTex", "n.psd", ""),))
        doc, binary = patch([rec], lambda raw, _cfg: textures[raw])
        material = doc["materials"][0]
        anno = material["extras"]["annoRda"]["annoNormalTexture"]
        self.assertNotEqual(material["normalTexture"]["index"], anno)
        self.assertGreaterEqual(
            texture_image(doc, binary, material["normalTexture"]["index"]).getpixel((0, 0))[2], 254)
        self.assertEqual(texture_image(doc, binary, anno).convert("RGBA").getpixel((0, 0)),
                         (128, 128, 0, 0))

    def test_a_viewer_only_scene_builds_no_standard_normal(self):
        rec = record(texture_references=(("cModelNormalTex", "n.psd", ""),))
        doc, _binary = patch([rec], lambda raw, _cfg: png(anno_normal()), standard_maps=False)
        material = doc["materials"][0]
        self.assertEqual(len(doc["images"]), 1)
        self.assertEqual(material["normalTexture"]["index"],
                         material["extras"]["annoRda"]["annoNormalTexture"])

    def test_no_metal_map_means_dielectric(self):
        doc, _binary = patch([record()], lambda raw, _cfg: b"")
        self.assertEqual(doc["materials"][0]["pbrMetallicRoughness"]["metallicFactor"], 0.0)

    def test_explicit_metallic_value_is_kept(self):
        doc, _binary = patch([record(metallic=0.6)], lambda raw, _cfg: b"")
        self.assertEqual(doc["materials"][0]["pbrMetallicRoughness"]["metallicFactor"], 0.6)

    def test_anno_normal_slot_is_remapped_on_merge(self):
        self.assertIn("annoNormalTexture", package_glb.ANNO_EXTRA_TEXTURE_SLOTS)


class DecodeKeepsAlphaDataTests(unittest.TestCase):
    def check(self, size):
        image = Image.new("RGBA", size, (128, 128, 0, 0))  # gloss 0 everywhere
        decoded = anno_asset_browser.decode_image(png(image), (1024, 1024), keep_alpha=True)
        self.assertNotEqual(decoded.size, size)  # it was resampled
        self.assertEqual(decoded.getpixel((decoded.width // 2, decoded.height // 2)),
                         (128, 128, 0, 0))

    def test_downscale_keeps_rgb_under_zero_alpha(self):
        self.check((2048, 2048))

    def test_upscale_keeps_rgb_under_zero_alpha(self):
        self.check((256, 256))


class DerivedMapSpeedTest(unittest.TestCase):
    """The faster derived-map path gives the same bytes as the old one."""

    def test_z_table_gives_the_per_texel_expression_for_every_pair(self):
        red = Image.frombytes("L", (256, 256), bytes(v for v in range(256) for _ in range(256)))
        green = Image.frombytes("L", (256, 256), bytes(range(256)) * 256)
        per_texel = glb_materials._normal_z(red, green).tobytes()
        self.assertEqual(bytes(glb_materials._normal_z_table()), per_texel)

    def test_normal_png_matches_the_per_texel_expression(self):
        import random
        rng = random.Random(7)
        size = (64, 48)
        source = Image.frombytes("RGBA", size, bytes(rng.randrange(256) for _ in range(size[0] * size[1] * 4)))
        built = Image.open(io.BytesIO(glb_materials.gltf_normal_png.__wrapped__(png(source))))
        red, green = source.getchannel("R"), source.getchannel("G")
        expected = Image.merge("RGB", (red, green, glb_materials._normal_z(red, green)))
        self.assertEqual(built.convert("RGB").tobytes(), expected.tobytes())

    def test_seeded_decode_is_used_and_equals_the_png(self):
        image = Image.new("RGBA", (8, 8), (10, 20, 30, 40))
        data = png(image)
        glb_materials.remember_decoded(data, image)
        shared = glb_materials._decoded_rgba(data)
        self.assertEqual(shared.tobytes(), Image.open(io.BytesIO(data)).convert("RGBA").tobytes())
        self.assertIs(glb_materials._decoded_rgba(data), shared)

    def test_derived_key_names_the_game(self):
        import shader_sources
        original = shader_sources.current_game
        try:
            shader_sources.current_game = lambda: "1800"
            first = glb_materials._derived_key("gltf_orm_png", (b"a",), {})
            shader_sources.current_game = lambda: "117"
            second = glb_materials._derived_key("gltf_orm_png", (b"a",), {})
        finally:
            shader_sources.current_game = original
        self.assertNotEqual(first, second)

    def test_a_map_bigger_than_half_the_cache_is_not_seeded(self):
        original = glb_materials.DERIVED_PNG_LIMIT
        glb_materials.clear_derived_caches()
        try:
            glb_materials.DERIVED_PNG_LIMIT = 8 * 8 * 4  # one 8x8 RGBA fills it
            image = Image.new("RGBA", (8, 8), (1, 2, 3, 4))
            glb_materials.remember_decoded(png(image), image)
            self.assertEqual(len(glb_materials._decoded), 0)
        finally:
            glb_materials.DERIVED_PNG_LIMIT = original
            glb_materials.clear_derived_caches()

    def test_digest_is_remembered_for_bytes_only(self):
        data = png(Image.new("RGB", (4, 4), (1, 2, 3)))
        import hashlib
        self.assertEqual(glb_materials._bytes_digest(data), hashlib.sha1(data).hexdigest())
        self.assertIn(id(data), glb_materials._digests)
        mutable = bytearray(data)
        glb_materials._bytes_digest(mutable)
        self.assertNotIn(id(mutable), glb_materials._digests)


if __name__ == "__main__":
    unittest.main()
