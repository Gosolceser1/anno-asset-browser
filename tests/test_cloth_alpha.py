"""Cloth (ShaderID 0) alpha-tests like the engine's cloth.fx.

1800 cloth.fx: AlphaTest(diffuse.a, cAlphaRef); 117 cloth.fx: AlphaTest at
MATERIAL_ALPHA_REF (0.3). Flags and clothlines (60 % cut-out texels) were
drawn as solid sheets.
"""
import os
import sys
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import cfg_text
import glb_io
import shader_sources
from glb_materials import cloth_alpha_ref, patch_glb_materials

_COMPILED = (b"MATERIAL_ALPHA_REF" + b"\x00" * 6 + b"\x03\x00\x00\x00"
             + b"\x02\x80\x00\x00" + b"0.3" + b"\x00" * 8)


def setUpModule():
    shader_sources.install(
        lambda path: "", lambda: "cloth-test",
        read_bytes=lambda path: _COMPILED if str(path).endswith(".fxo") else b"",
        entries={"data/shaders/cache/windx12/test.fxo": None})


def tearDownModule():
    shader_sources.uninstall()


def _written(game, alpha_ref=""):
    field = f"<cAlphaRef>{alpha_ref}</cAlphaRef>" if alpha_ref else ""
    cfg = ("<Clothes><Config><ConfigType>CLOTH</ConfigType>"
           "<Materials><Config><ConfigType>MATERIAL</ConfigType><Name>cloth</Name>"
           f"<ShaderID>0</ShaderID>{field}</Config></Materials>"
           "</Config></Clothes>")
    records = cfg_text.material_records(cfg)
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "m.glb")
        glb_io.write_glb_file(path, {"asset": {"version": "2.0"},
                                     "materials": [{"name": "m"}]}, b"")
        patch_glb_materials(path, records, cfg_path="data/x.cfg", game=game)
        return glb_io.read_glb_file(path).doc["materials"][0]


class ClothAlphaTests(unittest.TestCase):
    def test_1800_cuts_at_the_material_alpha_ref(self):
        material = _written("1800", "0.166667")
        self.assertEqual(material["alphaMode"], "MASK")
        self.assertAlmostEqual(material["alphaCutoff"], 0.166667)

    def test_1800_without_alpha_ref_stays_opaque(self):
        self.assertNotEqual(_written("1800").get("alphaMode"), "MASK")
        self.assertIsNone(cloth_alpha_ref("1800", "0"))

    def test_117_cuts_at_the_engine_constant(self):
        material = _written("117")
        self.assertEqual((material["alphaMode"], material["alphaCutoff"]), ("MASK", 0.3))


if __name__ == "__main__":
    unittest.main()
