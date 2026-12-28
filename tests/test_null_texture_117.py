"""Anno 117 draws a material without a colour texture from the engine's zeroed slot 0.

The coal buckets of "Production Military Roman Weapons" (GUID 3170) switch
DIFFUSE_ENABLED on and name no cModelDiffTex. They were drawn white.
"""
import io
import os
import sys
import unittest

from PIL import Image

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import cfg_text  # noqa: E402
import glb_materials  # noqa: E402
import null_texture_117  # noqa: E402

CFG = ("<Config><ConfigType>MATERIAL</ConfigType><Name>coal</Name><ShaderID>8</ShaderID>"
       "<DIFFUSE_ENABLED>{enabled}</DIFFUSE_ENABLED>{texture}</Config>")
NAMED = "<cModelDiffTex>data/maps/coal_diff.psd</cModelDiffTex>"


def _record(enabled="1", texture=""):
    return cfg_text.material_records(
        "<Materials>" + CFG.format(enabled=enabled, texture=texture) + "</Materials>")[0]


def _patched(game, *records):
    """The patched document and the textures' own bytes, in glTF texture order."""
    doc = {"materials": [{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}}
                         for _ in records],
           "textures": [{"source": 0}], "images": [{"bufferView": 0}],
           "bufferViews": [{"buffer": 0, "byteOffset": 0, "byteLength": 4}],
           "buffers": [{"byteLength": 4}]}
    doc, binary = glb_materials.patch_glb_document(
        doc, b"old!", list(records), texture_loader=lambda *_args, **_kwargs: b"", game=game)
    return doc, binary


def _colour_picture(doc, binary, material):
    index = doc["materials"][material]["pbrMetallicRoughness"]["baseColorTexture"]["index"]
    view = doc["bufferViews"][doc["images"][doc["textures"][index]["source"]]["bufferView"]]
    return binary[view["byteOffset"]:view["byteOffset"] + view["byteLength"]]


class NullTexture117Tests(unittest.TestCase):
    def test_the_default_texel_is_zero_in_colour_and_alpha(self):
        with Image.open(io.BytesIO(null_texture_117.picture())) as image:
            self.assertEqual(image.convert("RGBA").getpixel((0, 0)), (0, 0, 0, 0))

    def test_117_binds_the_zeroed_texel(self):
        doc, binary = _patched("117", _record())
        self.assertEqual(_colour_picture(doc, binary, 0), null_texture_117.picture())

    def test_materials_share_one_texel(self):
        doc, _binary = _patched("117", _record(), _record())
        self.assertEqual(len(doc["textures"]), 2)

    def test_a_named_texture_without_a_file_is_zeros_too(self):
        for game, shipped, zeros in (("117", False, True), ("117", True, False),
                                     ("1800", False, False)):
            record = _record(texture=NAMED)
            null_texture_117.mark(game, [record], lambda _record, answer=shipped: answer)
            doc, binary = _patched(game, record)
            self.assertEqual(_colour_picture(doc, binary, 0),
                             null_texture_117.picture() if zeros else b"old!")

    def test_117_keeps_a_material_that_switches_its_texture_off(self):
        doc, binary = _patched("117", _record(enabled="0"))
        self.assertEqual(_colour_picture(doc, binary, 0), b"old!")

    def test_1800_is_unchanged(self):
        doc, binary = _patched("1800", _record())
        self.assertEqual(_colour_picture(doc, binary, 0), b"old!")


if __name__ == "__main__":
    unittest.main()
