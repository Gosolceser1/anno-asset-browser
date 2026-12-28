"""ShaderID 8 (model_pbr.fx) alpha-tests with no CFG flag, in both games.

The CDLC16 stage theatre's park trees are leaf cards on a plain default
material; drawn opaque they showed as dark squares. 117 model_pbr.fx defines
USE_ALPHA_REF too (model_common.fxh:535/595, MATERIAL_ALPHA_REF 0.3): its
grape-field vines (field_grapes.cfg, 77 % of the texels below 0.3) were solid
green quads. An explicit CFG alpha mode still wins.
"""
import json
import os
import struct
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import glb_materials  # noqa: E402
import package_glb  # noqa: E402
import shader_sources  # noqa: E402


_EFFECT_SOURCES = {
    "data/shaders/fx/model_pbr.fx": "#define USE_ALPHA_REF\n",
    "data/shaders/fx/model_icon.fx": "#define USE_ALPHA_REF\n",
    "data/shaders/fx/model_vertex_anim.fx": "#define USE_ALPHA_REF\n",
    "data/shaders/fx/model_vat2.fx": "#define USE_ALPHA_REF\n",
    "data/shaders/fx/model_vat3.fx": "#define USE_ALPHA_REF\n",
    "data/shaders/fx/model_grass.fx": "#define USE_ALPHA_REF\n",
    "data/shaders/fx/model_plant.fx": "#define USE_ALPHA_REF\n",
    "data/shaders/fx/model_tree.fx": "#define USE_ALPHA_REF\n",
    "data/shaders/fx/model_tree_experimental.fx": "#define USE_ALPHA_REF\n",
    "data/shaders/fx/model_terrain.fx": "#define USE_ALPHA_REF\n",
    # 1800 model_materials.fxh #define ALPHA_REF 0.3
    "data/shaders/include/model_materials.fxh": "#define ALPHA_REF\t0.3\n",
}


def _test_source(path):
    return _EFFECT_SOURCES.get(str(path).lower().replace("\\", "/"), "")


_COMPILED = (b"MATERIAL_ALPHA_REF" + b"\x00" * 6 + b"\x03\x00\x00\x00"
             + b"\x02\x80\x00\x00" + b"0.3" + b"\x00" * 8)


def _test_bytes(path):
    return _COMPILED if str(path).lower().endswith(".fxo") else b""


def setUpModule():
    shader_sources.install(
        _test_source, lambda: "test-fixture", read_bytes=_test_bytes,
        entries={"data/shaders/cache/windx12/test.fxo": None})


def tearDownModule():
    shader_sources.uninstall()


def patched_material(game, **extra):
    record = {"shader": 8, "name": "21 - Default", "color": None, "enabled": "1",
              "cutout": False, "texture_references": ()}
    record.update(extra)
    document = {
        "asset": {"version": "2.0"},
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "material": 0}]}],
        "materials": [{"pbrMetallicRoughness": {}}],
        "buffers": [{"byteLength": 0}],
    }
    blob = json.dumps(document, separators=(",", ":")).encode("utf-8")
    blob += b" " * ((-len(blob)) % 4)
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "m.glb"
        path.write_bytes(struct.pack("<III", 0x46546C67, 2, 20 + len(blob))
                         + struct.pack("<II", len(blob), 0x4E4F534A) + blob)
        glb_materials.patch_glb_materials(path, [record], model_path="m.rdm",
                                          cfg_path="m.cfg", game=game)
        return package_glb.glb_io.read_glb_file(str(path)).doc["materials"][0]


class DefaultShaderAlphaTestTests(unittest.TestCase):
    def test_1800_default_material_is_alpha_tested_at_alpha_ref(self):
        material = patched_material("1800")
        self.assertEqual(material["alphaMode"], "MASK")
        self.assertEqual(material["alphaCutoff"], 0.3)
        self.assertEqual(material["extras"]["annoRda"]["alphaMode"], "MASK")

    def test_117_default_material_is_alpha_tested_at_material_alpha_ref(self):
        material = patched_material("117")
        self.assertEqual(material["alphaMode"], "MASK")
        self.assertEqual(material["alphaCutoff"], 0.3)

    def test_117_diffuse_disabled_material_stays_opaque(self):
        self.assertNotEqual(patched_material("117", enabled="0").get("alphaMode"), "MASK")

    def test_1800_icon_is_alpha_tested(self):
        # 1800 model_icon.fx defines USE_ALPHA_REF too.
        material = patched_material("1800", shader=14)
        self.assertEqual((material["alphaMode"], material["alphaCutoff"]), ("MASK", 0.3))

    def test_1800_shaders_without_alpha_ref_keep_their_mode(self):
        self.assertNotEqual(patched_material("1800", shader=18).get("alphaMode"), "MASK")
        self.assertEqual(patched_material("1800", shader=6)["alphaMode"], "BLEND")

    def test_117_alpha_ref_shaders_cut_at_material_alpha_ref(self):
        # 14 model_icon, 20 model_vat2, 24 (pbr/icon/terrain groups), 21-23
        # model_grass/plant/tree.fx all define USE_ALPHA_REF.
        for shader in (14, 20, 21, 22, 23, 24):
            material = patched_material("117", shader=shader)
            self.assertEqual(material["alphaMode"], "MASK", shader)
            self.assertEqual(material["alphaCutoff"], 0.3, shader)

    def test_117_shaders_without_alpha_ref_keep_their_mode(self):
        # 12 model_hair.fx (blends only with ALPHA_BLEND_ENABLED), 19/26 and
        # 11 model_skin.fx define no USE_ALPHA_REF.
        self.assertNotEqual(patched_material("117", shader=11).get("alphaMode"), "MASK")
        self.assertNotEqual(patched_material("117", shader=12).get("alphaMode"), "MASK")
        self.assertEqual(patched_material("117", shader=26)["alphaMode"], "BLEND")
        self.assertEqual(patched_material("117", shader=12, alpha_mode="BLEND")["alphaMode"], "BLEND")

    def test_117_terrain_decal_blends_at_its_diffuse_opacity(self):
        # 117 ShaderID 2 is [TerrainDecal] (terrain_baking.fx psBakeDecal):
        # alpha = diffuse.a * cDiffuseOpacity, colour saturate(diffuse * colour).
        material = patched_material("117", shader=2, effect_class="decal",
                                    diffuse_opacity="0.3",
                                    color=(1.5, 0.5, 1.0))
        self.assertEqual(material["name"], "anno_decal")
        self.assertEqual(material["alphaMode"], "BLEND")
        self.assertEqual(material["pbrMetallicRoughness"]["baseColorFactor"], [1.0, 0.5, 1.0, 0.3])
        self.assertEqual(material["extras"]["annoRda"]["shaderName"], "decal")
        stamp = patched_material("117", shader=2, effect_class="decal",
                                 diffuse_opacity="0")
        self.assertEqual(stamp["pbrMetallicRoughness"]["baseColorFactor"][3], 0.0)
        self.assertEqual(patched_material(
            "117", shader=2, effect_class="decal"
        )["pbrMetallicRoughness"]["baseColorFactor"][3], 1.0)

    def test_1800_shader_two_stays_glass(self):
        self.assertEqual(patched_material("1800", shader=2)["name"], "anno_glass")

    def test_117_model_shader_two_is_glass_and_decal_two_is_terrain(self):
        # The installed exe maps ShaderID 2 to model_glass.fx in the MODEL
        # table (0x146bf6700) and to decal_terrain.fx in the DECAL table
        # (0x146bf63f0); the owner class selects the table.
        self.assertEqual(patched_material("117", shader=2)["name"], "anno_glass")
        self.assertEqual(patched_material(
            "117", shader=2, effect_class="decal")["name"], "anno_decal")

    def test_117_explicit_cfg_alpha_mode_wins(self):
        self.assertEqual(patched_material("117", shader=20, alpha_mode="BLEND")["alphaMode"], "BLEND")

    def test_explicit_cfg_alpha_mode_wins(self):
        material = patched_material("1800", alpha_mode="BLEND")
        self.assertEqual(material["alphaMode"], "BLEND")

    def test_diffuse_disabled_material_stays_opaque(self):
        # DIFFUSE_ENABLED=0 samples a constant opaque 0.5: nothing to test.
        self.assertNotEqual(patched_material("1800", enabled="0").get("alphaMode"), "MASK")


if __name__ == "__main__":
    unittest.main()
