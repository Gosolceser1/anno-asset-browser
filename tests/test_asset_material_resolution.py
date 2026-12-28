import queue
import json
import os
import struct
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))
import game_archive  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402

import anno_asset_browser as browser_module
import package_glb


class UnusedSpecularColourTests(unittest.TestCase):
    """No shipped shader reads cSpecularColor, so nothing carries it to the viewer."""

    CFG = """
<Config><ConfigType>MAIN</ConfigType>
  <Models><Config><ConfigType>MODEL</ConfigType>
    <Materials>
      <Config><ConfigType>MATERIAL</ConfigType>
        <Name>wet-decal</Name><ShaderID>1</ShaderID>
        <cSpecularColor.r>10.972</cSpecularColor.r>
        <cSpecularColor.g>10.972</cSpecularColor.g>
        <cSpecularColor.b>10.972</cSpecularColor.b>
      </Config>
      <Config><ConfigType>MATERIAL</ConfigType>
        <Name>matte</Name><ShaderID>8</ShaderID>
      </Config>
    </Materials>
    <FileName>data/base/graphics/example/rdm/decal_lod0.fbx</FileName>
  </Config></Models>
</Config>
"""
    RDM = "data/base/graphics/example/rdm/decal_lod0.rdm"

    def _patch(self, records):
        document = {"asset": {"version": "2.0"}, "materials": [{}, {}]}
        json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
        json_chunk += b" " * ((-len(json_chunk)) % 4)
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "specular.glb"
            path.write_bytes(
                struct.pack("<III", 0x46546C67, 2, 20 + len(json_chunk))
                + struct.pack("<II", len(json_chunk), 0x4E4F534A)
                + json_chunk
            )
            browser_module.AssetBrowser._patch_glb_materials(
                path, records, model_path=self.RDM, cfg_path="data/example.cfg")
            raw = path.read_bytes()
            length, _kind = struct.unpack_from("<II", raw, 12)
            return json.loads(raw[20:20 + length].rstrip(b" \0").decode("utf-8"))

    def test_cfg_colour_is_not_carried(self):
        records = browser_module.AssetBrowser._material_records(self.CFG, self.RDM)
        self.assertNotIn("specular", records[0])
        for material in self._patch(records)["materials"]:
            self.assertNotIn("specularColor", material["extras"]["annoRda"])

    def test_prp_colour_is_not_carried_nor_reported_as_missing(self):
        import xml.etree.ElementTree as ET

        browser = object.__new__(browser_module.AssetBrowser)
        browser._resolve_cfg_diffs = lambda _path, values: ["" for _ in values]
        material = ET.fromstring(
            "<Material>"
            "<cSpecularColor.r>10.972</cSpecularColor.r>"
            "<cSpecularColor.g>10.972</cSpecularColor.g>"
            "<cSpecularColor.b>10.972</cSpecularColor.b>"
            "</Material>")
        records, _diffs = browser._prop_material_records(
            "data/graphics/props/example.prp", [material], "Decal")
        self.assertNotIn("specular", records[0])
        self.assertIn("cSpecularColor.r", records[0]["ignored_prp_fields"])
        self.assertNotIn(
            "cSpecularColor.r", records[0]["uninterpreted_prp_fields"])


class DyeMaskWindRecordTests(unittest.TestCase):
    """DYE_MASK_ENABLED / WIND_RIPPLES_* are real shipped material fields."""

    CFG = """
<Config><ConfigType>MAIN</ConfigType>
  <Models><Config><ConfigType>MODEL</ConfigType>
    <Materials>
      <Config><ConfigType>MATERIAL</ConfigType>
        <Name>flag</Name><ShaderID>8</ShaderID>
        <DYE_MASK_ENABLED>1</DYE_MASK_ENABLED>
        <MULTI_DYE_ENABLED>0</MULTI_DYE_ENABLED>
        <cDyeMask>data/graphics/shared_textures/flags/flags_01_dye_mask.psd</cDyeMask>
        <WIND_RIPPLES_ENABLED>1</WIND_RIPPLES_ENABLED>
        <cWindRippleTiling>0.162</cWindRippleTiling>
        <cWindRippleSpeed>1.681</cWindRippleSpeed>
        <cWindRippleNormalIntensity>2.522</cWindRippleNormalIntensity>
        <cWindRippleMeshIntensity>0.010</cWindRippleMeshIntensity>
        <cWindRippleTex>data/graphics/effects/cloth/clothripple01_1404.psd</cWindRippleTex>
        <cSeparateAOTex>maps/flag_ao_0.dds</cSeparateAOTex>
      </Config>
      <Config><ConfigType>MATERIAL</ConfigType>
        <Name>palette-flag</Name><ShaderID>8</ShaderID>
        <DYE_MASK_ENABLED>1</DYE_MASK_ENABLED>
        <MULTI_DYE_ENABLED>1</MULTI_DYE_ENABLED>
        <cDyeMask>maps/palette.psd</cDyeMask>
      </Config>
    </Materials>
    <FileName>data/base/graphics/example/rdm/flag_lod0.fbx</FileName>
  </Config></Models>
</Config>
"""
    RDM = "data/base/graphics/example/rdm/flag_lod0.rdm"

    def test_cfg_records_read_dye_mask_and_wind_ripple(self):
        records = browser_module.AssetBrowser._material_records(self.CFG, self.RDM)
        flag = records[0]
        self.assertTrue(flag["dye_mask_enabled"])
        self.assertEqual(
            flag["dye_mask"],
            "data/graphics/shared_textures/flags/flags_01_dye_mask.psd")
        self.assertEqual(flag["wind_ripple"]["tiling"], 0.162)
        self.assertEqual(flag["wind_ripple"]["speed"], 1.681)
        self.assertEqual(flag["wind_ripple"]["normal_intensity"], 2.522)
        self.assertEqual(flag["wind_ripple"]["mesh_intensity"], 0.010)
        self.assertEqual(
            flag["wind_ripple"]["texture"],
            "data/graphics/effects/cloth/clothripple01_1404.psd")
        fields = {reference[0] for reference in flag["texture_references"]}
        self.assertIn("cDyeMask", fields)
        self.assertIn("cSeparateAOTex", fields)
        self.assertIn("cWindRippleTex", fields)

    def test_multi_dye_is_a_palette_material_not_a_single_colour(self):
        records = browser_module.AssetBrowser._material_records(self.CFG, self.RDM)
        palette = records[1]
        self.assertFalse(palette["dye_mask_enabled"])
        self.assertEqual(palette["dye_mask"], "")
        self.assertIsNone(palette["wind_ripple"])

    def _patched(self, records, texture_loader=None):
        document = {"asset": {"version": "2.0"}, "materials": [{}]}
        json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
        json_chunk += b" " * ((-len(json_chunk)) % 4)
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "dye.glb"
            path.write_bytes(
                struct.pack("<III", 0x46546C67, 2, 20 + len(json_chunk))
                + struct.pack("<II", len(json_chunk), 0x4E4F534A)
                + json_chunk)
            browser_module.AssetBrowser._patch_glb_materials(
                path, records, model_path=self.RDM, cfg_path="data/example.cfg",
                texture_loader=texture_loader)
            raw = path.read_bytes()
            length, _kind = struct.unpack_from("<II", raw, 12)
            return json.loads(raw[20:20 + length].rstrip(b" \0").decode("utf-8"))

    def test_patch_records_dye_mask_texture_and_wind_extras(self):
        from PIL import Image

        records = browser_module.AssetBrowser._material_records(self.CFG, self.RDM)[:1]
        stream = __import__("io").BytesIO()
        Image.new("RGBA", (4, 4), (128, 128, 128, 255)).save(stream, format="PNG")
        png = stream.getvalue()
        patched = self._patched(records, texture_loader=lambda *_args: png)
        material = patched["materials"][0]
        extra = material["extras"]["annoRda"]
        self.assertTrue(extra["dyeMaskEnabled"])
        self.assertEqual(
            extra["dyeMaskPath"],
            "data/graphics/shared_textures/flags/flags_01_dye_mask.psd")
        self.assertIsInstance(extra["dyeMaskTexture"], int)
        self.assertEqual(extra["windRipple"]["tiling"], 0.162)
        self.assertEqual(
            extra["windRipple"]["texture"],
            "data/graphics/effects/cloth/clothripple01_1404.psd")
        self.assertIn("dye", extra["boundMaterialTextures"])
        # The mask is a custom texture, not the glTF normal or MR slot.
        self.assertNotIn("normalTexture", material)
        self.assertIn(extra["dyeMaskTexture"], range(len(patched["textures"])))

    def test_patch_keeps_the_mask_path_when_the_texture_cannot_be_read(self):
        records = browser_module.AssetBrowser._material_records(self.CFG, self.RDM)[:1]
        patched = self._patched(records, texture_loader=lambda *_args: b"")
        extra = patched["materials"][0]["extras"]["annoRda"]
        self.assertTrue(extra["dyeMaskEnabled"])
        self.assertNotIn("dyeMaskTexture", extra)
        self.assertEqual(
            extra["dyeMaskPath"],
            "data/graphics/shared_textures/flags/flags_01_dye_mask.psd")

    @staticmethod
    def _write_glb(path, document):
        json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
        json_chunk += b" " * ((-len(json_chunk)) % 4)
        path.write_bytes(
            struct.pack("<III", 0x46546C67, 2, 20 + len(json_chunk))
            + struct.pack("<II", len(json_chunk), 0x4E4F534A)
            + json_chunk)

    def test_package_merge_rebases_the_custom_dye_texture_index(self):
        # A package merges several sub-GLBs; texture indices shift. The dye mask
        # index lives in extras (no glTF slot), so it has to be rebased too.
        first = {
            "asset": {"version": "2.0"},
            "materials": [{}],
            "images": [{"uri": "a.png"}, {"uri": "b.png"}],
            "textures": [{"source": 0}, {"source": 1}],
        }
        second = {
            "asset": {"version": "2.0"},
            "materials": [{"pbrMetallicRoughness": {},
                           "extras": {"annoRda": {"dyeMaskTexture": 0}}}],
            "images": [{"uri": "mask.png"}],
            "textures": [{"source": 0}],
        }
        with tempfile.TemporaryDirectory() as folder:
            path_a = Path(folder) / "a.glb"
            path_b = Path(folder) / "b.glb"
            target = Path(folder) / "merged.glb"
            self._write_glb(path_a, first)
            self._write_glb(path_b, second)
            with patch.object(package_glb, "_dbg",
                              lambda *_args, **_kwargs: None):
                package_glb.merge_glb_instances(
                    {"a": path_a, "b": path_b}, [], target)
            raw = target.read_bytes()
            length, _kind = struct.unpack_from("<II", raw, 12)
            merged = json.loads(raw[20:20 + length].rstrip(b" \0").decode("utf-8"))
        self.assertEqual(
            merged["materials"][1]["extras"]["annoRda"]["dyeMaskTexture"], 2)


class CfgMaterialResolutionTests(unittest.TestCase):
    def setUp(self):
        self.cfg_path = "data/base/graphics/example/plant.cfg"
        self.rdm_path = "data/base/graphics/example/rdm/plant_lod0.rdm"
        self.text = """
<Config><ConfigType>MAIN</ConfigType>
  <Models><Config><ConfigType>MODEL</ConfigType>
    <Materials>
      <Config><ConfigType>MATERIAL</ConfigType>
        <Name>leaves</Name><ShaderID>22</ShaderID>
        <DIFFUSE_ENABLED>1</DIFFUSE_ENABLED>
        <cModelDiffTex>data/base/graphics/example/maps/plant_diff.psd</cModelDiffTex>
        <cDiffuseColor.r>0.8</cDiffuseColor.r>
        <cDiffuseColor.g>0.7</cDiffuseColor.g>
        <cDiffuseColor.b>0.6</cDiffuseColor.b>
      </Config>
      <Config><ConfigType>MATERIAL</ConfigType>
        <Name>water-cutout</Name><ShaderID>5</ShaderID>
        <CUT_OUT_WATER>1</CUT_OUT_WATER>
      </Config>
    </Materials>
    <FileName>data/base/graphics/example/rdm/plant_lod0.fbx</FileName>
  </Config></Models>
</Config>
"""

    def _browser(self, text=None):
        browser = object.__new__(browser_module.AssetBrowser)
        browser._read_entry = lambda _path: self.text if text is None else text
        return browser

    def test_same_stem_fbx_owner_matches_rdm_materials(self):
        browser = self._browser()
        records = browser_module.AssetBrowser._material_records_for(
            browser, self.cfg_path, self.rdm_path)

        self.assertEqual(len(records), 2)
        self.assertEqual(records[0]["name"], "leaves")
        self.assertEqual(records[0]["shader"], 22)
        self.assertEqual(
            records[0]["diffuse"],
            "data/base/graphics/example/maps/plant_diff.psd")
        self.assertEqual(records[0]["color"], (0.8, 0.7, 0.6))

    def test_material_lodinfos_maps_rdm_groups_to_cfg_materials(self):
        cfg_path = "data/base/graphics/example/bush.cfg"
        lod0_path = "data/base/graphics/example/rdm/bush_lod0.rdm"
        lod1_path = "data/base/graphics/example/rdm/bush_lod1.rdm"
        lod2_path = "data/base/graphics/example/rdm/bush_lod2.rdm"
        cfg_text = """
        <Config><Models><Config><ConfigType>MODEL</ConfigType>
          <FileName>data/base/graphics/example/rdm/bush_lod0.fbx</FileName>
          <MaterialLODInfos>
            <i><Indices><i>0</i><i>1</i></Indices></i>
            <i><Indices>
              <i>
                1
              </i>
            </Indices></i>
            <i><Indices><i>0</i><i>1</i><i>1</i></Indices></i>
          </MaterialLODInfos>
          <Materials>
            <Config><ConfigType>MATERIAL</ConfigType>
              <Name>leaves</Name><ShaderID>22</ShaderID>
              <DIFFUSE_ENABLED>1</DIFFUSE_ENABLED>
              <cModelDiffTex>data/base/graphics/example/maps/leaves.dds</cModelDiffTex>
              <cDiffuseColor.r>0.8</cDiffuseColor.r>
              <cDiffuseColor.g>0.7</cDiffuseColor.g>
              <cDiffuseColor.b>0.6</cDiffuseColor.b>
            </Config>
            <Config><ConfigType>MATERIAL</ConfigType>
              <Name>bark</Name><ShaderID>8</ShaderID>
              <DIFFUSE_ENABLED>1</DIFFUSE_ENABLED>
              <cModelDiffTex>data/base/graphics/example/maps/bark.dds</cModelDiffTex>
              <cDiffuseColor.r>0.3</cDiffuseColor.r>
              <cDiffuseColor.g>0.2</cDiffuseColor.g>
              <cDiffuseColor.b>0.1</cDiffuseColor.b>
            </Config>
          </Materials>
        </Config></Models></Config>
        """

        lod0_records = browser_module.AssetBrowser._material_records(
            cfg_text, lod0_path)
        lod1_records = browser_module.AssetBrowser._material_records(
            cfg_text, lod1_path)
        lod2_records = browser_module.AssetBrowser._material_records(
            cfg_text, lod2_path)

        self.assertEqual(
            [record["name"] for record in lod0_records], ["leaves", "bark"])
        self.assertEqual(
            [(record["rdm_material_index"], record["cfg_material_index"],
              record["material_lod"]) for record in lod0_records],
            [(0, 0, 0), (1, 1, 0)])
        self.assertEqual(len(lod1_records), 1)
        self.assertEqual(lod1_records[0]["name"], "bark")
        self.assertEqual(lod1_records[0]["diffuse"],
                         "data/base/graphics/example/maps/bark.dds")
        self.assertEqual(lod1_records[0]["shader"], 8)
        self.assertEqual(lod1_records[0]["color"], (0.3, 0.2, 0.1))
        self.assertEqual(
            (lod1_records[0]["rdm_material_index"],
             lod1_records[0]["cfg_material_index"],
             lod1_records[0]["material_lod"]),
            (0, 1, 1))
        self.assertEqual(
            [record["name"] for record in lod2_records],
            ["leaves", "bark", "bark"])
        self.assertEqual(
            [record["cfg_material_index"] for record in lod2_records],
            [0, 1, 1])
        self.assertEqual(
            browser_module.AssetBrowser._diffuses_from_cfg(
                cfg_text, lod1_path),
            ["data/base/graphics/example/maps/bark.dds"])

        document = {
            "asset": {"version": "2.0"},
            "materials": [{}],
        }
        json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
        json_chunk += b" " * ((-len(json_chunk)) % 4)
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "lod1-material.glb"
            path.write_bytes(
                struct.pack("<III", 0x46546C67, 2, 20 + len(json_chunk))
                + struct.pack("<II", len(json_chunk), 0x4E4F534A)
                + json_chunk
            )
            browser_module.AssetBrowser._patch_glb_materials(
                path, lod1_records, model_path=lod1_path, cfg_path=cfg_path)
            raw = path.read_bytes()
            length, kind = struct.unpack_from("<II", raw, 12)
            self.assertEqual(kind, 0x4E4F534A)
            patched = json.loads(
                raw[20:20 + length].rstrip(b" \0").decode("utf-8"))

        extra = patched["materials"][0]["extras"]["annoRda"]
        self.assertEqual(extra["materialName"], "bark")
        self.assertEqual(extra["rdmMaterialIndex"], 0)
        self.assertEqual(extra["cfgMaterialIndex"], 1)
        self.assertEqual(extra["materialLod"], 1)

        browser = object.__new__(browser_module.AssetBrowser)
        browser.mesh_viewer = SimpleNamespace(model=SimpleNamespace(
            material_info={0: {
                "material_name": "bark",
                "rdm_material_index": 0,
                "cfg_material_index": 1,
                "material_lod": 1,
            }}))
        hints = []
        browser.action_hint = SimpleNamespace(configure=lambda **options: hints.append(options))
        with patch.object(browser_module, "_dbg",
                          lambda *_args, **_kwargs: None):
            browser._mesh_part(0)
        self.assertEqual(hints[0]["text"], "Selected: bark")
        self.assertIn("RDM group 1 → CFG material 2 (LOD 1)", hints[0]["detail"])

    def test_exact_sibling_cfg_materials_restore_diffuse_color(self):
        owner_cfg = (
            "data/cdlc05/graphics/buildings/ornamental/canal/"
            "irrigation_channel_long_01.cfg")
        requested = (
            "data/cdlc05/graphics/buildings/ornamental/canal/rdm/"
            "irrigation_channel_long_01_lod0.rdm")
        sibling_cfg = (
            "data/dlc06/graphics/effects/street/irrigation_system_01/"
            "irrigation_channel_long_01.cfg")
        resolved = (
            "data/dlc06/graphics/effects/street/irrigation_system_01/rdm/"
            "irrigation_channel_long_01_lod0.rdm")
        owner_text = f"""
        <Config><Models><Config><ConfigType>MODEL</ConfigType>
          <FileName>{requested}</FileName>
        </Config></Models></Config>
        """
        sibling_text = f"""
        <Config><Models><Config><ConfigType>MODEL</ConfigType>
          <Materials><Config><ConfigType>MATERIAL</ConfigType>
            <Name>canal timber</Name><ShaderID>18</ShaderID>
            <cDiffuseColor.r>0.552941</cDiffuseColor.r>
            <cDiffuseColor.g>0.470588</cDiffuseColor.g>
            <cDiffuseColor.b>0.345098</cDiffuseColor.b>
          </Config></Materials>
          <FileName>{resolved}</FileName>
        </Config></Models></Config>
        """
        browser = self._browser()
        browser.app = SimpleNamespace(game="1800")
        browser.entries = {
            owner_cfg.lower(): ("data20.rda", object()),
            sibling_cfg.lower(): ("data16.rda", object()),
        }
        texts = {
            owner_cfg.lower(): owner_text,
            sibling_cfg.lower(): sibling_text,
        }
        browser._read_entry = lambda path: texts.get(path.lower(), "")

        with patch.object(browser_module, "_dbg", lambda *_args, **_kwargs: None):
            records = browser_module.AssetBrowser._material_records_for(
                browser, owner_cfg, resolved)

        self.assertEqual(len(records), 1)
        self.assertEqual(records[0]["shader"], 18)
        self.assertEqual(records[0]["color"], (0.552941, 0.470588, 0.345098))
        self.assertEqual(records[0]["material_source_cfg"], sibling_cfg.lower())

        document = {
            "asset": {"version": "2.0"},
            "meshes": [{
                "primitives": [{
                    "attributes": {"POSITION": 0},
                    "material": 0,
                }],
            }],
            "materials": [{
                "pbrMetallicRoughness": {
                    "baseColorTexture": {"index": 0},
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                },
            }],
        }
        json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
        json_chunk += b" " * ((-len(json_chunk)) % 4)
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "sibling-material.glb"
            path.write_bytes(
                struct.pack("<III", 0x46546C67, 2, 20 + len(json_chunk))
                + struct.pack("<II", len(json_chunk), 0x4E4F534A)
                + json_chunk
            )
            browser_module.AssetBrowser._patch_glb_materials(
                path, records, model_path=resolved, cfg_path=owner_cfg)
            raw = path.read_bytes()
            length, kind = struct.unpack_from("<II", raw, 12)
            self.assertEqual(kind, 0x4E4F534A)
            patched = json.loads(
                raw[20:20 + length].rstrip(b" \0").decode("utf-8"))

        material = patched["materials"][0]
        self.assertEqual(
            material["pbrMetallicRoughness"]["baseColorFactor"],
            [0.552941, 0.470588, 0.345098, 1.0])
        self.assertEqual(
            material["extras"]["annoRda"]["materialSourceCfg"],
            sibling_cfg.lower())

    def test_ambiguous_exact_sibling_material_cfgs_are_not_guessed(self):
        owner_cfg = "data/cdlc05/graphics/example/model.cfg"
        requested = "data/cdlc05/graphics/example/rdm/shared_lod0.rdm"
        cfg_dir = "data/dlc06/graphics/example"
        resolved = f"{cfg_dir}/rdm/shared_lod0.rdm"
        sibling_paths = (
            f"{cfg_dir}/model_a.cfg",
            f"{cfg_dir}/model_b.cfg",
        )
        owner_text = f"<Config><FileName>{requested}</FileName></Config>"
        texts = {owner_cfg.lower(): owner_text}
        entries = {owner_cfg.lower(): ("data20.rda", object())}
        for index, sibling in enumerate(sibling_paths, 1):
            entries[sibling.lower()] = ("data16.rda", object())
            texts[sibling.lower()] = f"""
            <Config><Models><Config><ConfigType>MODEL</ConfigType>
              <Materials><Config><ShaderID>18</ShaderID>
                <cDiffuseColor.r>{index / 10}</cDiffuseColor.r>
                <cDiffuseColor.g>0.5</cDiffuseColor.g>
                <cDiffuseColor.b>0.25</cDiffuseColor.b>
              </Config></Materials>
              <FileName>{resolved}</FileName>
            </Config></Models></Config>
            """
        browser = self._browser()
        browser.app = SimpleNamespace(game="1800")
        browser.entries = entries
        browser._read_entry = lambda path: texts.get(path.lower(), "")

        with patch.object(browser_module, "_dbg", lambda *_args, **_kwargs: None):
            records = browser_module.AssetBrowser._material_records_for(
                browser, owner_cfg, resolved)

        self.assertEqual(records, [])

    def test_sibling_cfg_relocation_requires_matching_model_paths_and_transforms(self):
        owner_cfg = "data/cdlc05/graphics/example/model.cfg"
        requested = "data/cdlc05/graphics/example/rdm/part_lod0.rdm"
        sibling_cfg = "data/dlc06/graphics/example/model.cfg"
        resolved = "data/dlc06/graphics/example/rdm/part_lod0.rdm"

        def cfg(path, scale="1"):
            return f"""
            <Config><Models><Config><ConfigType>MODEL</ConfigType>
              <FileName>{path}</FileName><Scale>{scale}</Scale>
            </Config></Models></Config>
            """

        texts = {
            owner_cfg: cfg(requested),
            sibling_cfg: cfg(resolved),
        }
        browser = self._browser()
        browser.app = SimpleNamespace(game="1800")
        browser.entries = {sibling_cfg: ("data16.rda", object())}
        browser._read_entry = lambda path: texts.get(path.lower(), "")

        evidence = browser_module.AssetBrowser._verified_sibling_cfg_relocation(
            browser, owner_cfg, requested, resolved, source_text=texts[owner_cfg])
        self.assertEqual(evidence, sibling_cfg)

        texts[sibling_cfg] = cfg(resolved, scale="1.1")
        evidence = browser_module.AssetBrowser._verified_sibling_cfg_relocation(
            browser, owner_cfg, requested, resolved, source_text=texts[owner_cfg])
        self.assertEqual(evidence, "")

    def test_cutout_flags_are_preserved_without_inventing_a_diffuse(self):
        records = browser_module.AssetBrowser._material_records(
            self.text, rdm_path=self.rdm_path)

        self.assertEqual(records[1]["shader"], 5)
        self.assertTrue(records[1]["cutout"])
        self.assertEqual(records[1]["diffuse"], "")

    def test_prp_plant_fields_are_preserved_with_resolved_mesh_and_diffuse(self):
        prp_path = (
            "data/graphics/props/terrain_props/vegetation/water/"
            "underwater_plant_03.prp")
        rdm_path = (
            "data/graphics/props/terrain_props/vegetation/water/rdm/"
            "plant_underwater_moderate_03_lod0.rdm")
        texture_path = (
            "data/graphics/props/terrain_props/vegetation/water/maps/"
            "plants_underwater_moderate_01.psd")
        raw = f"""
        <Prop><Type>Plant</>
          <VertexFormat>P4h_N4b_G4b_B4b_T2h_C4b_C4b</>
          <MeshFileName>{rdm_path}</>
          <Materials><Material>
            <DIFFUSE_ENABLED>1</>
            <cPropDiffuseTex>{texture_path}</>
            <cDiffuseColor.r>0.933333</>
            <cDiffuseColor.g>1.000000</>
            <cDiffuseColor.b>0.558333</>
            <NORMAL_MAP_ENABLED>0</>
            <cPropNormalTex>data/graphics/effects/default_model_normal.png</>
            <cEmissiveColor.r>1.200000</>
            <DOUBLE_SIDED>1</>
            <cAlphaRef>0.459000</>
            <cShadowAlphaRef>0.300000</>
            <cUseTerrainTinting>1</>
            <cTerrainTintIntensity>0.800000</>
          </></>
        </Prop>
        """.encode()
        browser = object.__new__(browser_module.AssetBrowser)
        browser.entries = {
            prp_path.lower(): ("data8.rda", object()),
            rdm_path.lower(): ("data8.rda", object()),
        }
        browser._read_bytes = lambda *_args: raw
        browser._prop_asset_cache = {}
        browser._prop_mesh_status = {}
        browser._active_preview_trace = "prp-plant-fields"
        browser.filedb = ""
        browser._pick_ref = lambda target, _ext, with_confidence=False: (
            (target, "") if with_confidence else target)
        browser._resolve_cfg_diffs = lambda _path, diffs: [
            "data/graphics/props/terrain_props/vegetation/water/maps/"
            "plants_underwater_moderate_01_0.dds"
            for _diffuse in diffs]

        with patch.object(browser_module, "_dbg", lambda *_args, **_kwargs: None):
            assets = browser._prop_assets(prp_path)

        self.assertEqual(len(assets), 1)
        mesh, diffuse_paths, records = assets[0]
        self.assertEqual(mesh, rdm_path)
        self.assertEqual(
            diffuse_paths,
            ("data/graphics/props/terrain_props/vegetation/water/maps/"
             "plants_underwater_moderate_01_0.dds",))
        self.assertEqual(len(records), 1)
        self.assertEqual(records[0]["prop_type"], "Plant")
        self.assertEqual(
            records[0]["vertex_format"], "P4h_N4b_G4b_B4b_T2h_C4b_C4b")
        self.assertEqual(records[0]["alpha_mode"], "MASK")
        self.assertEqual(records[0]["alpha_cutoff"], 0.459)
        self.assertEqual(records[0]["color"], (0.933333, 1.0, 0.558333))
        self.assertTrue(records[0]["double_sided"])
        self.assertIn(("cUseTerrainTinting", "1"), records[0]["prp_settings"])
        self.assertNotIn("cPropNormalTex", records[0]["uninterpreted_prp_fields"])
        self.assertNotIn("cEmissiveColor.r", records[0]["uninterpreted_prp_fields"])
        self.assertIn(
            ("cPropNormalTex", "data/graphics/effects/default_model_normal.png",
             "data/graphics/props/terrain_props/vegetation/water/maps/"
             "plants_underwater_moderate_01_0.dds"),
            records[0]["texture_references"])

    def test_engine_ignored_and_revive_distance_prp_fields(self):
        # electricity_02 (Gas Power Plant, GUID 117547) props carry
        # cAmbientOcclusion (legacy exporter scalar, absent from all shipped
        # effect templates -> engine never reads it) and DisableReviveDistance
        # (read by the material reader as material+0x70 bit 5, a world
        # revive/culling-distance flag: scene only, not a caveat).
        import xml.etree.ElementTree as ET

        import prop_assets

        def records_of(prp, material):
            return prop_assets.prop_material_records(
                prp, [material], "SimplePBR",
                resolve_refs=lambda _path, values: ["" for _ in values],
                schema=shipped_fixtures.SCHEMA_1800_PROPS,
                effect_path=shipped_fixtures.PROP_SIMPLE_PBR)

        material = ET.fromstring(
            "<Material><cAmbientOcclusion>0.486000</cAmbientOcclusion>"
            "<DisableReviveDistance>1</DisableReviveDistance></Material>")
        records, _paths = records_of(
            "data/graphics/props/lamps/electric_wall_lamp_01.prp", material)
        record = records[0]
        self.assertEqual(record["uninterpreted_prp_fields"], ())
        self.assertEqual(record["ignored_prp_fields"], ("cAmbientOcclusion",))
        self.assertEqual(record["scene_prp_fields"], ("DisableReviveDistance",))
        self.assertTrue(record["disable_revive_distance"])
        off = ET.fromstring(
            "<Material><cAmbientOcclusion>0.991000</cAmbientOcclusion>"
            "<DisableReviveDistance>0</DisableReviveDistance></Material>")
        records, _paths = records_of(
            "data/dlc03/graphics/props/storage/gas_bottle_01.prp", off)
        self.assertEqual(records[0]["uninterpreted_prp_fields"], ())
        self.assertFalse(records[0]["disable_revive_distance"])

    def test_force_alpha_blend_overrides_alpha_test_for_prp_material(self):
        import xml.etree.ElementTree as ET

        browser = object.__new__(browser_module.AssetBrowser)
        browser._resolve_cfg_diffs = lambda _path, values: ["" for _ in values]
        material = ET.fromstring(
            "<Material><FORCE_ALPHA_BLEND>1</FORCE_ALPHA_BLEND>"
            "<cAlphaRef>0.3</cAlphaRef></Material>")

        records, _diffuse_paths = browser._prop_material_records(
            "data/graphics/props/example.prp", [material], "SimplePBR")

        self.assertEqual(records[0]["alpha_mode"], "BLEND")
        self.assertEqual(records[0]["alpha_cutoff"], 0.3)
        self.assertTrue(records[0]["force_alpha_blend"])
        self.assertIn(("FORCE_ALPHA_BLEND", "1"), records[0]["prp_settings"])
        self.assertNotIn(
            "FORCE_ALPHA_BLEND", records[0]["uninterpreted_prp_fields"])

    def test_decal_prop_always_alpha_blends(self):
        # prop_decal.fx: PREMULT_ALPHA_BLEND_STATES. 1800 water decal boards
        # (99 % transparent textures) were drawn as solid squares.
        import xml.etree.ElementTree as ET

        browser = object.__new__(browser_module.AssetBrowser)
        browser._resolve_cfg_diffs = lambda _path, values: ["" for _ in values]
        material = ET.fromstring("<Material><cAlphaRef>0.3</cAlphaRef></Material>")
        decal, _paths = browser._prop_material_records(
            "data/graphics/props/water_decals/boards.prp", [material], "Decal")
        plant, _paths = browser._prop_material_records(
            "data/graphics/props/example.prp", [material], "Plant")
        self.assertEqual(decal[0]["alpha_mode"], "BLEND")
        self.assertEqual(plant[0]["alpha_mode"], "MASK")

    def test_decal_detail_plant_and_grass_cut_out(self):
        # prop_decal_detail.fx psDecalDetail: AlphaTest(alpha, cAlphaRef), and
        # Plant/Grass -> Cutout(cAlphaRef or 0.5) (anno-editor parse_prop).
        import xml.etree.ElementTree as ET

        browser = object.__new__(browser_module.AssetBrowser)
        browser._resolve_cfg_diffs = lambda _path, values: ["" for _ in values]
        bare = ET.fromstring("<Material/>")
        keyed = ET.fromstring("<Material><cAlphaRef>0.153</cAlphaRef></Material>")
        detail, _paths = browser._prop_material_records(
            "data/graphics/props/example.prp", [keyed], "Decal Detail")
        self.assertEqual((detail[0]["alpha_mode"], detail[0]["alpha_cutoff"]),
                         ("MASK", 0.153))
        for kind in ("Plant", "Grass"):
            records, _paths = browser._prop_material_records(
                "data/graphics/props/example.prp", [bare], kind)
            self.assertEqual((records[0]["alpha_mode"], records[0]["alpha_cutoff"]),
                             ("MASK", 0.5), kind)
        explicit = ET.fromstring("<Material><cAlphaRef>0.4</cAlphaRef></Material>")
        records, _paths = browser._prop_material_records(
            "data/graphics/props/example.prp", [explicit], "Plant")
        self.assertEqual((records[0]["alpha_mode"], records[0]["alpha_cutoff"]),
                         ("MASK", 0.4))

    def test_simple_pbr_prop_alpha_tests_at_the_shader_constant(self):
        # prop_simple_pbr.fx: AlphaTest(diffuse.a, ALPHA_REF), ALPHA_REF 0.3,
        # unless FORCE_ALPHA_BLEND. The props were drawn opaque.
        import xml.etree.ElementTree as ET

        browser = object.__new__(browser_module.AssetBrowser)
        browser._resolve_cfg_diffs = lambda _path, values: ["" for _ in values]
        shipped_fixtures.install_sources(self)
        plain = ET.fromstring("<Material><cAlphaRef>0.6</cAlphaRef></Material>")
        records, _paths = browser._prop_material_records(
            "data/graphics/props/example.prp", [plain], "SimplePBR")
        self.assertEqual((records[0]["alpha_mode"], records[0]["alpha_cutoff"]), ("MASK", 0.3))
        bare = ET.fromstring("<Material/>")
        records, _paths = browser._prop_material_records(
            "data/graphics/props/example.prp", [bare], "SimplePBR")
        self.assertEqual(records[0]["alpha_mode"], "MASK")

    def test_binary_prp_decode_uses_installed_filedbreader_arguments(self):
        prp_path = "data/graphics/props/example/plant.prp"
        rdm_path = "data/graphics/props/example/plant.rdm"
        xml = f"""<Prop><Type>Plant</Type>
          <MeshFileName>{rdm_path}</MeshFileName>
          <Materials><Material><cAlphaRef>0.4</cAlphaRef>
          <DOUBLE_SIDED>1</DOUBLE_SIDED></Material></Materials>
        </Prop>"""
        browser = object.__new__(browser_module.AssetBrowser)
        browser.entries = {
            prp_path.lower(): ("props.rda", object()),
            rdm_path.lower(): ("props.rda", object()),
        }
        browser._read_bytes = lambda *_args: b"binary PRP fixture"
        browser._prop_asset_cache = {}
        browser._prop_mesh_status = {}
        browser._active_preview_trace = "binary-prp-args"
        browser.filedb = "FileDBReader"
        browser._pick_ref = lambda target, _ext, with_confidence=False: (
            (target, "") if with_confidence else target)
        browser._resolve_cfg_diffs = lambda _path, diffs: ["" for _ in diffs]

        def fake_run(command, **_kwargs):
            self.assertEqual(command[1:], [
                "fctohex", "-y", "-f", command[-1]])
            self.assertNotIn("-d", command)
            Path(command[-1]).with_suffix(".xml").write_text(xml, encoding="utf-8")
            return SimpleNamespace(returncode=0, stdout="", stderr="")

        with patch.object(browser_module.subprocess, "run", side_effect=fake_run):
            assets = browser._prop_assets(prp_path)

        self.assertEqual(len(assets), 1)
        self.assertEqual(assets[0][0], rdm_path)
        self.assertEqual(assets[0][2][0]["alpha_cutoff"], 0.4)
        self.assertTrue(assets[0][2][0]["double_sided"])

    def test_patched_glb_marks_cutout_material_for_blender_previews(self):
        records = browser_module.AssetBrowser._material_records(
            self.text, rdm_path=self.rdm_path)
        document = {
            "asset": {"version": "2.0"},
            "materials": [{}, {}],
        }
        json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
        json_chunk += b" " * ((-len(json_chunk)) % 4)

        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "cutout.glb"
            path.write_bytes(
                struct.pack("<III", 0x46546C67, 2, 20 + len(json_chunk))
                + struct.pack("<II", len(json_chunk), 0x4E4F534A)
                + json_chunk
            )
            browser_module.AssetBrowser._patch_glb_materials(
                path, records, model_path=self.rdm_path, cfg_path=self.cfg_path)

            raw = path.read_bytes()
            length, kind = struct.unpack_from("<II", raw, 12)
            self.assertEqual(kind, 0x4E4F534A)
            patched = json.loads(raw[20:20 + length].rstrip(b" \0").decode("utf-8"))

        cutout = patched["materials"][1]
        self.assertEqual(cutout["name"], "anno_cutout")
        self.assertTrue(cutout["extras"]["annoRda"]["cutout"])
        self.assertNotIn(
            "baseColorTexture", cutout["pbrMetallicRoughness"])
        # Clipped for any glTF importer: a manual Blender import drew the
        # opaque white volume over the model.
        self.assertEqual(cutout["alphaMode"], "MASK")
        self.assertEqual(cutout["pbrMetallicRoughness"]["baseColorFactor"][3], 0.0)
        self.assertEqual(cutout["extras"]["annoRda"]["alphaMode"], "MASK")

    def test_anno1800_mirror_wraps_active_glb_roots_once(self):
        document = {
            "scene": 0,
            "scenes": [{"nodes": [0, 1]}],
            "nodes": [{"mesh": 0}, {"mesh": 1}],
        }

        self.assertTrue(
            package_glb.apply_anno_1800_mesh_mirror(document))
        self.assertEqual(document["scenes"][0]["nodes"], [2])
        self.assertEqual(document["nodes"][2]["scale"], [-1.0, 1.0, 1.0])
        self.assertEqual(document["nodes"][2]["children"], [0, 1])
        self.assertTrue(document["nodes"][2]["extras"]["annoRdaMirrorX"])
        self.assertFalse(
            package_glb.apply_anno_1800_mesh_mirror(document))
        self.assertEqual(len(document["nodes"]), 3)

    def test_patched_prp_glb_material_uses_source_alpha_color_and_sidedness(self):
        record = {
            "name": "Plant material 1",
            "shader": -1,
            "enabled": "1",
            "diffuse": "data/graphics/props/vegetation/plants.dds",
            "color": (0.933333, 1.0, 0.558333),
            "cutout": False,
            "alpha_mode": "MASK",
            "alpha_cutoff": 0.459,
            "double_sided": True,
            "material_source": "PRP",
            "prop_type": "Plant",
            "vertex_format": "P4h_N4b_G4b_B4b_T2h_C4b_C4b",
            "prp_settings": (("cUseTerrainTinting", "1"),),
            "uninterpreted_prp_fields": (
                "NORMAL_MAP_ENABLED", "cModelNormalTex"),
            "texture_references": ((
                "cModelNormalTex", "normal.psd", "normal_0.dds"),),
        }
        document = {
            "asset": {"version": "2.0"},
            "meshes": [{
                "primitives": [{
                    "attributes": {"POSITION": 0, "TEXCOORD_0": 1},
                    "material": 0,
                }],
            }],
            "materials": [{
                "pbrMetallicRoughness": {
                    "baseColorTexture": {"index": 0},
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                },
            }],
        }
        json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
        json_chunk += b" " * ((-len(json_chunk)) % 4)
        bin_chunk = b"\x00" * 4
        total = 12 + 8 + len(json_chunk) + 8 + len(bin_chunk)

        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "plant.glb"
            path.write_bytes(
                struct.pack("<III", 0x46546C67, 2, total)
                + struct.pack("<II", len(json_chunk), 0x4E4F534A)
                + json_chunk
                + struct.pack("<II", len(bin_chunk), 0x004E4942)
                + bin_chunk
            )
            browser_module.AssetBrowser._patch_glb_materials(
                path, [record], model_path=self.rdm_path, cfg_path=self.cfg_path)

            raw = path.read_bytes()
            offset = 12
            patched = None
            while offset + 8 <= len(raw):
                length, kind = struct.unpack_from("<II", raw, offset)
                offset += 8
                chunk = raw[offset:offset + length]
                offset += length
                if kind == 0x4E4F534A:
                    patched = json.loads(chunk.rstrip(b" \0").decode("utf-8"))

        material = patched["materials"][0]
        self.assertEqual(material["alphaMode"], "MASK")
        self.assertEqual(material["alphaCutoff"], 0.459)
        self.assertTrue(material["doubleSided"])
        self.assertEqual(material["name"], "anno_prop_plant")
        self.assertEqual(
            material["pbrMetallicRoughness"]["baseColorFactor"],
            [0.933333, 1.0, 0.558333, 1.0])
        extra = material["extras"]["annoRda"]
        self.assertEqual(extra["materialSource"], "PRP")
        self.assertEqual(extra["propType"], "Plant")
        self.assertEqual(
            extra["missingVertexColorStreams"], [0, 1])
        self.assertEqual(extra["preservedVertexColorAttributes"], [])
        self.assertEqual(extra["vertexColorMapping"], "unknown")
        self.assertEqual(extra["prpSettings"]["cUseTerrainTinting"], "1")
        self.assertEqual(extra["uninterpretedPrpFields"], [
            "NORMAL_MAP_ENABLED", "cModelNormalTex"])
        self.assertEqual(extra["prpTextureReferences"], [[
            "cModelNormalTex", "normal.psd", "normal_0.dds"]])

    def test_patched_force_alpha_blend_removes_mask_cutoff(self):
        record = {
            "name": "slime",
            "shader": -1,
            "enabled": "1",
            "diffuse": "",
            "color": (1.0, 1.0, 1.0),
            "cutout": False,
            "alpha_mode": "BLEND",
            "alpha_cutoff": 0.3,
            "force_alpha_blend": True,
            "double_sided": None,
            "material_source": "PRP",
            "prop_type": "SimplePBR",
            "prp_settings": (("FORCE_ALPHA_BLEND", "1"),),
        }
        document = {
            "asset": {"version": "2.0"},
            "meshes": [{
                "primitives": [{
                    "attributes": {"POSITION": 0},
                    "material": 0,
                }],
            }],
            "materials": [{
                "alphaMode": "MASK",
                "alphaCutoff": 0.3,
                "pbrMetallicRoughness": {},
            }],
        }
        json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
        json_chunk += b" " * ((-len(json_chunk)) % 4)

        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "force-blend.glb"
            path.write_bytes(
                struct.pack("<III", 0x46546C67, 2, 20 + len(json_chunk))
                + struct.pack("<II", len(json_chunk), 0x4E4F534A)
                + json_chunk
            )
            browser_module.AssetBrowser._patch_glb_materials(
                path, [record], model_path=self.rdm_path, cfg_path=self.cfg_path)

            raw = path.read_bytes()
            length, kind = struct.unpack_from("<II", raw, 12)
            self.assertEqual(kind, 0x4E4F534A)
            patched = json.loads(raw[20:20 + length].rstrip(b" \0").decode("utf-8"))

        material = patched["materials"][0]
        self.assertEqual(material["alphaMode"], "BLEND")
        self.assertNotIn("alphaCutoff", material)
        extra = material["extras"]["annoRda"]
        self.assertEqual(extra["alphaMode"], "BLEND")
        self.assertIsNone(extra["alphaCutoff"])
        self.assertTrue(extra["forceAlphaBlend"])

    def test_unrelated_rdm_does_not_borrow_this_cfg_materials(self):
        browser = self._browser()
        records = browser_module.AssetBrowser._material_records_for(
            browser, self.cfg_path, "data/base/graphics/example/rdm/other_lod0.rdm")

        self.assertEqual(records, [])

    def test_unique_basename_fallback_is_marked_unverified(self):
        browser = self._browser()
        browser.entries = {"data/base/graphics/library/tree/tree.cfg": object()}
        browser._basename_index = None
        browser._pick_cache = {}
        browser._pick_resolution = {}

        with patch.object(browser_module, "debug_tools", None):
            picked, confidence = browser._pick_ref(
                "data/graphics/old/tree/tree.cfg", "cfg", with_confidence=True)

        self.assertEqual(picked, "data/base/graphics/library/tree/tree.cfg")
        self.assertIn("unique basename", confidence)

    def test_exact_path_is_confirmed_without_fallback_confidence(self):
        browser = self._browser()
        browser.entries = {"data/base/graphics/example/plant.cfg": object()}
        browser._pick_cache = {}
        browser._pick_resolution = {}

        picked, confidence = browser._pick_ref(
            "data/base/graphics/example/plant.cfg", "cfg", with_confidence=True)

        self.assertEqual(picked, "data/base/graphics/example/plant.cfg")
        self.assertEqual(confidence, "")

    def test_a_slash_style_difference_is_not_a_fallback(self):
        # The basename rule can find the referenced file itself when the
        # reference differs only in slash style or case; that is an exact
        # reference, not a guess (117 animation references hit this).
        browser = self._browser()
        archive = browser.archive
        archive.pick_resolution = {}

        with patch.object(browser_module, "debug_tools", None):
            picked = archive._mark_unverified_pick(
                "data\\base\\graphics\\example\\tree.cfg", "cfg",
                "data/base/graphics/example/tree.cfg", "closest-folder basename match")

        self.assertEqual(picked, "data/base/graphics/example/tree.cfg")
        self.assertEqual(archive.pick_resolution, {})

    def test_unique_name_token_fallback_is_marked_unverified(self):
        browser = self._browser()
        browser.entries = {
            "data/base/graphics/library/gardens/garden03_x000_v1.rdm": object(),
        }
        browser._basename_index = None
        browser._pick_cache = {}
        browser._pick_resolution = {}

        with patch.object(browser_module, "debug_tools", None):
            picked, confidence = browser._pick_ref(
                "data/graphics/props/gardens/x000_v1.fbx", "fbx", with_confidence=True)

        self.assertEqual(picked, "data/base/graphics/library/gardens/garden03_x000_v1.rdm")
        self.assertIn("name-token", confidence)

    def test_model_reference_never_takes_the_cfg_bfg_companion(self):
        # 117 garden03_x000_v1.cfg names rdm/x000_v1.rdm, which does not ship;
        # the name match was its own FileDB companion .bfg ("UNSUPPORTED BFG").
        browser = self._browser()
        browser.entries = {
            "data/base/graphics/library/gardens/garden03_x000_v1.bfg": object(),
        }
        browser._basename_index = None
        browser._pick_cache = {}
        browser._pick_resolution = {}

        with patch.object(browser_module, "debug_tools", None):
            for target, ext in (("data/graphics/props/gardens/x000_v1.fbx", "fbx"),
                                ("data/graphics/props/gardens/rdm/x000_v1.rdm", "rdm")):
                picked, _confidence = browser._pick_ref(target, ext, with_confidence=True)
                self.assertEqual(picked, "")

    def test_renamed_file_without_shared_folder_is_rejected(self):
        # arena_01 must not load training_dummy_arena_01 from an unrelated kit.
        browser = self._browser()
        browser.entries = {
            "data/base/graphics/library/kits/camp/training_dummy_arena_01.cfg": object(),
        }
        browser._basename_index = None
        browser._pick_cache = {}
        browser._pick_resolution = {}

        with patch.object(browser_module, "debug_tools", None):
            picked = browser._pick_ref(
                "data/base/graphics/celtic/public/arena/arena_01.cfg", "cfg")

        self.assertEqual(picked, "")

    def test_ambiguous_basename_fallback_is_rejected(self):
        browser = self._browser()
        browser.entries = {
            "data/base/graphics/roman/tree.cfg": object(),
            "data/base/graphics/celtic/tree.cfg": object(),
        }
        browser._basename_index = None
        browser._pick_cache = {}
        browser._pick_resolution = {}

        with patch.object(browser_module, "debug_tools", None):
            picked, confidence = browser._pick_ref(
                "data/old/tree/tree.cfg", "cfg", with_confidence=True)

        self.assertEqual(picked, "")
        self.assertIn("ambiguous", confidence)

    def test_texture_root_alias_fallback_is_marked_unverified(self):
        browser = self._browser()
        browser.entries = {"data/base/graphics/example/maps/leaf.dds": object()}
        browser._basename_index = None
        browser._pick_cache = {}
        browser._pick_resolution = {}

        with patch.object(browser_module, "debug_tools", None):
            picked, confidence = browser._pick_ref(
                "data/graphics/example/maps/leaf.psd", "psd",
                with_confidence=True)

        self.assertEqual(picked, "data/base/graphics/example/maps/leaf.dds")
        self.assertIn("root path alias", confidence)

    def test_known_texture_quality_and_fbx_model_companions_are_confirmed(self):
        browser = self._browser()
        texture_target = "data/base/graphics/example/maps/leaf.psd"
        model_target = "data/base/graphics/example/rdm/leaf.fbx"
        browser.entries = {
            "data/base/graphics/example/maps/leaf_0.dds": object(),
            "data/base/graphics/example/rdm/leaf.rdm": object(),
        }
        browser._pick_cache = {}
        browser._pick_resolution = {}

        with patch.object(browser_module, "debug_tools", None):
            texture_pick = browser._pick_ref(
                texture_target, "psd", with_confidence=True)
            model_pick = browser._pick_ref(
                model_target, "fbx", with_confidence=True)

        self.assertEqual(
            texture_pick,
            ("data/base/graphics/example/maps/leaf_0.dds", ""),
        )
        self.assertEqual(
            model_pick,
            ("data/base/graphics/example/rdm/leaf.rdm", ""),
        )

    def test_package_merge_counts_gltf_texture_objects_not_images(self):
        source_doc = {
            "asset": {"version": "2.0"},
            "scene": 0,
            "scenes": [{"nodes": []}],
            "nodes": [],
            "images": [{"uri": "shared.png"}],
            "textures": [{"source": 0}, {"source": 0}],
        }

        with tempfile.TemporaryDirectory() as folder:
            source = Path(folder) / "source.glb"
            target = Path(folder) / "merged.glb"
            json_chunk = json.dumps(source_doc, separators=(",", ":")).encode("utf-8")
            json_chunk += b" " * ((-len(json_chunk)) % 4)
            source.write_bytes(
                struct.pack("<III", 0x46546C67, 2, 20 + len(json_chunk))
                + struct.pack("<II", len(json_chunk), 0x4E4F534A)
                + json_chunk
            )

            with patch.object(package_glb, "_dbg", lambda *_args, **_kwargs: None):
                _, texture_count = package_glb.merge_glb_instances(
                    {"part": source}, [], target)

            offset = 12
            output_doc = None
            raw = target.read_bytes()
            while offset + 8 <= len(raw):
                length, kind = struct.unpack_from("<II", raw, offset)
                offset += 8
                chunk = raw[offset:offset + length]
                offset += length
                if kind == 0x4E4F534A:
                    output_doc = json.loads(chunk.rstrip(b" \0").decode("utf-8"))

            self.assertEqual(texture_count, 2)
            self.assertEqual(len(output_doc["textures"]), 2)
            self.assertEqual(len(output_doc["images"]), 1)

    def test_reader_close_failure_is_logged_with_archive_context(self):
        class BrokenReader:
            def close(self):
                raise OSError("close failed")

        with patch.object(game_archive, "_dbg_exception") as log_exception:
            browser_module._close_archive_reader(
                BrokenReader(),
                action="close stale reader",
                archive="base.rda",
                path="C:/game/maindata/base.rda",
            )

        log_exception.assert_called_once()
        args, fields = log_exception.call_args
        self.assertEqual(args[0], "scan")
        self.assertIsInstance(args[1], OSError)
        self.assertEqual(fields["action"], "close stale reader")
        self.assertEqual(fields["archive"], "base.rda")
        self.assertEqual(fields["path"], "C:/game/maindata/base.rda")

    def test_preview_summary_calls_fallback_resolutions_unverified(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.current_cfg_path = self.cfg_path
        browser._dep_reports = {
            self.cfg_path.lower(): {
                "instances": 2, "unique": 1, "missing": 0,
                "unsupported": 0, "unverified": 1,
            },
        }
        model = type("FakeModel", (), {"triangles": [object()]})()

        summary = browser._mesh_preview_summary(
            self.cfg_path, model, {0: object(), 1: object()})

        self.assertIn("2 textured materials", summary)
        self.assertIn("1 unverified", summary)

    def test_partial_preview_summary_keeps_full_dependency_counts_visible(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.current_cfg_path = self.cfg_path
        browser._dep_reports = {
            self.cfg_path.lower(): {
                "instances": 48, "unique": 25, "placed": 47,
                "missing": 0, "unsupported": 0, "unverified": 1,
                "partial": True, "convert_failed": 1, "failed_models": 1,
            },
        }
        model = type("FakeModel", (), {"triangles": [object()]})()

        summary = browser._mesh_preview_summary(
            self.cfg_path, model, {0: object(), 1: object()})

        self.assertIn("PARTIAL 47/48 placed", summary)
        self.assertIn("deps 48 parts / 25 unique", summary)
        self.assertIn("0 missing", summary)
        self.assertIn("0 unsupported", summary)
        self.assertIn("1 model conversion failure", summary)
        self.assertIn("1 unverified", summary)

    def test_preview_summary_flags_c4b_streams_with_unknown_role(self):
        cfg_path = self.cfg_path
        browser = object.__new__(browser_module.AssetBrowser)
        browser.current_cfg_path = cfg_path
        browser._dep_reports = {
            cfg_path.lower(): {
                "instances": 24, "unique": 16, "missing": 0, "unsupported": 0,
            },
        }
        model = SimpleNamespace(
            triangles=[object()],
            material_info={
                0: {
                    "preserved_vertex_color_attributes": (
                        "_ANNO_C4B_0", "_ANNO_C4B_1"),
                    "vertex_color_mapping": "unknown",
                },
            },
        )

        summary = browser._mesh_preview_summary(cfg_path, model, {})

        self.assertIn(
            "visual caveat: C4b vertex data on 1 material(s), engine use unknown",
            summary)
        self.assertIn("24 parts / 16 unique", summary)

    def test_preview_summary_reports_c4b_streams_that_were_not_preserved(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.current_cfg_path = self.cfg_path
        browser._dep_reports = {}
        model = SimpleNamespace(
            triangles=[object()],
            material_info={
                0: {"missing_vertex_color_streams": (0, 1)},
            },
        )

        summary = browser._mesh_preview_summary(self.cfg_path, model, {})

        self.assertIn("RDM4 omitted source C4b stream(s): 0, 1", summary)

    def test_dependency_details_list_existing_cfg_sidecar_companions(self):
        cfg_path = "data/base/graphics/example/building.cfg"
        cfg_text = "<Config><ConfigType>MAIN</ConfigType></Config>"
        entries = {
            cfg_path.lower(): (
                "graphics.rda",
                SimpleNamespace(path=cfg_path, raw_size=len(cfg_text))),
        }
        for suffix, size in (
                (".ifo", 11), (".fc", 12), (".bfg", 13), (".prp", 14)):
            path = cfg_path[:-4] + suffix
            entries[path.lower()] = (
                "graphics.rda",
                SimpleNamespace(path=path, raw_size=size))

        browser = object.__new__(browser_module.AssetBrowser)
        browser.app = SimpleNamespace(game="117")
        browser.entries = entries
        browser.archive_paths = {"graphics.rda": "unused"}
        browser.current_cfg_path = cfg_path
        browser.deep_var = SimpleNamespace(get=lambda: False)
        browser.preview_token = 0
        browser._active_preview_trace = "sidecar-test"
        browser._dep_reports = {}
        browser._last_dep_trace = []
        browser._last_package_components = []
        browser._last_package_components_cfg = ""
        browser.queue = queue.Queue()
        browser.status_var = SimpleNamespace(set=lambda _value: None)
        browser.mesh_viewer = None
        browser._show_cfg_bar = lambda **_kwargs: None
        browser._set_preview_title = lambda *_args, **_kwargs: None
        browser._show_message = lambda *_args, **_kwargs: None
        browser._read_entry = lambda _path: cfg_text
        browser._asset_guid_metadata_for_cfgs = (
            lambda *_args, **_kwargs: ({}, "unsupported", "", ""))
        browser._asset_guid_text_lines = lambda *_args, **_kwargs: []

        class ImmediateThread:
            def __init__(self, target, daemon=True):
                self.target = target

            def start(self):
                self.target()

        with (
            patch.object(browser_module.threading, "Thread", ImmediateThread),
            patch.object(browser_module, "_dbg", lambda *_args, **_kwargs: None),
            patch.object(browser_module, "_dbg_exception", lambda *_args, **_kwargs: None),
        ):
            browser._preview_cfg_deps()

        event = browser.queue.get_nowait()
        self.assertEqual(event[0], "text")
        summary = event[3]
        self.assertIn("Resolved files: 5", summary)
        self.assertIn("[sidecar .ifo]", summary)
        self.assertIn("[sidecar .fc]", summary)
        self.assertIn("[sidecar .bfg]", summary)
        self.assertIn("[sidecar .prp]", summary)

    def test_dependency_formatter_styles_sections_fields_and_failures(self):
        class FakeText:
            def __init__(self):
                self.configured = {}
                self.applied = []

            def tag_configure(self, tag, **options):
                self.configured[tag] = options

            def tag_add(self, tag, *indices):
                self.applied.append((tag, indices))

        report = "\n".join((
            "Dependency summary for: data/example/building.cfg",
            "Scope: direct cfg references only",
            "Resolved files: 2   |   Total size: 12 bytes",
            "Resolved entries (2):",
            "  [model] data/example/model.rdm",
            "      Archive: graphics.rda  ·  Size: 10 B",
            "Package build status: PARTIAL",
            "Package reference outcomes (1 rows):",
            "[convert] data/example/model.rdm",
            "  Outcome: CONVERT FAILED: RuntimeError: injected failure",
            "Modder component/placement inventory (1 rows):",
            "#001 [model]",
            "    Conversion status: FAILED: RuntimeError: injected failure",
        ))
        widget = FakeText()

        browser_module.AssetBrowser._format_dependency_text(widget, report)

        tags = {tag for tag, _indices in widget.applied}
        self.assertIn("dep_title", tags)
        self.assertIn("dep_heading", tags)
        self.assertIn("dep_meta", tags)
        self.assertIn("dep_field", tags)
        self.assertIn("dep_component", tags)
        self.assertIn("dep_error", tags)
        self.assertEqual(widget.configured["dep_error"]["foreground"], "#f38ba8")

    def test_engine_default_texture_is_hidden_from_thumbnails_but_kept_in_dependencies(self):
        cfg_path = "data/base/graphics/example/building.cfg"
        model_path = "data/base/graphics/example/rdm/building.rdm"
        default_texture = (
            "data/base/graphics/engine/default_model_diffuse_0.dds")
        cfg_text = f"""
        <Config><Models><Config><ConfigType>MODEL</ConfigType>
          <FileName>{model_path}</FileName>
        </Config></Models><Materials><Config><ConfigType>MATERIAL</ConfigType>
          <cModelDiffTex>{default_texture}</cModelDiffTex>
        </Config></Materials></Config>
        """
        entries = {
            path.lower(): (
                "graphics.rda",
                SimpleNamespace(path=path, raw_size=len(path)))
            for path in (cfg_path, model_path, default_texture)
        }
        browser = object.__new__(browser_module.AssetBrowser)
        browser.app = SimpleNamespace(game="117")
        browser.entries = entries
        browser.archive_paths = {"graphics.rda": "unused"}
        browser.current_cfg_path = cfg_path
        browser.deep_var = SimpleNamespace(get=lambda: False)
        browser.preview_token = 5
        browser._active_preview_trace = "placeholder-dependency-test"
        browser.queue = queue.Queue()
        browser.status_var = SimpleNamespace(set=lambda _value: None)
        browser._dep_reports = {}
        browser._last_dep_trace = []
        browser._last_dep_counts = {}
        browser._last_package_components = []
        browser._last_package_components_cfg = ""
        browser._last_package_placements = []
        browser._last_package_placements_cfg = ""
        browser._show_cfg_bar = lambda **_kwargs: None
        browser._set_preview_title = lambda *_args, **_kwargs: None
        browser._show_message = lambda *_args, **_kwargs: None
        browser._read_bytes = lambda *_args: cfg_text.encode()
        browser._read_entry = lambda _path: cfg_text
        browser._pick_ref = lambda target, _ext, with_confidence=False: (
            (target.lower(), "") if target.lower() in entries else (None, ""))
        browser._best_lod = lambda path: path
        browser._asset_guid_metadata_for_cfgs = lambda cfgs, **_kwargs: (
            {path: [] for path in cfgs}, "ready", "assets.xml", "config.rda")
        browser._asset_guid_text_lines = lambda *_args, **_kwargs: []

        class ImmediateThread:
            def __init__(self, target, daemon=True):
                self.target = target

            def start(self):
                self.target()

        with (
            patch.object(browser_module.threading, "Thread", ImmediateThread),
            patch.object(browser_module, "_dbg", lambda *_args, **_kwargs: None),
            patch.object(browser_module, "_dbg_exception", lambda *_args, **_kwargs: None),
        ):
            browser._load_cfg(
                5, cfg_path, "graphics.rda", entries[cfg_path.lower()][1], deep=False)
            cfg_meta = browser.queue.get_nowait()
            browser._preview_cfg_deps()
            dependency_text = browser.queue.get_nowait()

        self.assertEqual(cfg_meta[0], "cfg_meta")
        self.assertEqual(cfg_meta[3], 0)
        self.assertIn("1 engine-default references filtered from thumbnails",
                      cfg_meta[4])
        self.assertTrue(browser_module.is_engine_placeholder(default_texture))
        self.assertEqual(dependency_text[0], "text")
        self.assertIn(default_texture, dependency_text[3])
        self.assertIn("Resolved files: 3", dependency_text[3])

    def test_dependency_detail_read_failure_is_logged_with_cfg_and_trace(self):
        cfg_path = "data/base/graphics/example/building.cfg"
        browser = object.__new__(browser_module.AssetBrowser)
        browser.app = SimpleNamespace(game="117")
        browser.entries = {
            cfg_path.lower(): (
                "example.rda", SimpleNamespace(path=cfg_path, raw_size=10)),
        }
        browser.archive_paths = {"example.rda": "unused"}
        browser.current_cfg_path = cfg_path
        browser.deep_var = SimpleNamespace(get=lambda: False)
        browser.preview_token = 7
        browser._active_preview_trace = "dependency-trace-test"
        browser._dep_reports = {}
        browser._last_dep_trace = []
        browser._last_package_components_cfg = ""
        browser.mesh_viewer = None
        browser.queue = queue.Queue()
        browser.status_var = SimpleNamespace(set=lambda _value: None)
        browser._show_cfg_bar = lambda **_kwargs: None
        browser._set_preview_title = lambda *_args, **_kwargs: None
        browser._show_message = lambda *_args, **_kwargs: None

        def fail_read(_path):
            raise OSError("injected cfg read failure")

        browser._read_entry = fail_read

        class ImmediateThread:
            def __init__(self, target, daemon=True):
                self.target = target

            def start(self):
                self.target()

        with (
            patch.object(browser_module.threading, "Thread", ImmediateThread),
            patch.object(browser_module, "_dbg", lambda *_args, **_kwargs: None),
            patch.object(browser_module, "_dbg_exception") as log_exception,
        ):
            browser._preview_cfg_deps()

        event = browser.queue.get_nowait()
        self.assertEqual(event[0], "text")
        self.assertIn("dependency scan failed: injected cfg read failure", event[4])
        log_exception.assert_called_once()
        args, fields = log_exception.call_args
        self.assertEqual(args[0], "deps")
        self.assertIsInstance(args[1], OSError)
        self.assertEqual(fields["trace_id"], "dependency-trace-test")
        self.assertEqual(fields["cfg"], cfg_path)
        self.assertEqual(fields["stage"], "dependency details")

    def test_cfg_axis_scale_is_read_and_multiplied_by_nonuniform_scale(self):
        block = """
        <Scale>2</Scale>
        <Scale.x>0.5</Scale.x>
        <Scale.y>0.75</Scale.y>
        <Scale.z>1.25</Scale.z>
        <NonUniformScale.x>2</NonUniformScale.x>
        <NonUniformScale.y>1</NonUniformScale.y>
        <NonUniformScale.z>0.5</NonUniformScale.z>
        """

        transform = package_glb.orient_components(block)

        self.assertEqual(transform["uniform_scale"], 2.0)
        self.assertEqual(transform["scale_components"], (0.5, 0.75, 1.25))
        self.assertEqual(transform["nonuniform_scale"], (2.0, 1.0, 0.5))
        self.assertEqual(transform["scale"], (1.0, 0.75, 0.625))
        self.assertTrue(transform["explicit_scale"])

    def test_package_component_inventory_preserves_cfg_transform_and_source(self):
        cfg_path = "data/base/graphics/example/building.cfg"
        rdm_path = "data/base/graphics/example/rdm/main.rdm"
        cfg_text = """
        <Config>
          <Models><Config><ConfigType>MODEL</ConfigType>
            <FileName>data/base/graphics/example/rdm/main.rdm</FileName>
            <Position.x>1.25</Position.x><Position.y>-2</Position.y><Position.z>3</Position.z>
            <Rotation.x>0</Rotation.x><Rotation.y>0</Rotation.y>
            <Rotation.z>0</Rotation.z><Rotation.w>1</Rotation.w>
            <Scale>2</Scale>
            <NonUniformScale.x>1</NonUniformScale.x>
            <NonUniformScale.y>0.5</NonUniformScale.y>
            <NonUniformScale.z>1</NonUniformScale.z>
          </Config></Models>
        </Config>
        """
        browser = object.__new__(browser_module.AssetBrowser)
        browser.entries = {rdm_path.lower(): ("example.rda", object())}
        browser._read_entry = lambda path: cfg_text if path == cfg_path else ""
        browser._pick_ref = lambda target, _ext, **_kwargs: (target, "")
        browser._dep_reports = {}

        with patch.object(browser_module, "_dbg"):
            instances = browser._collect_cfg_package_nodes(cfg_path)

        self.assertEqual(len(instances), 1)
        self.assertEqual(instances[0][0], rdm_path)
        component = browser._last_package_components[0]
        self.assertEqual(component["kind"], "model")
        self.assertEqual(component["source_cfg"], cfg_path)
        self.assertEqual(component["resolved_path"], rdm_path)
        self.assertEqual(component["placement_index"], 1)
        self.assertEqual(component["local_transform"]["position"], (1.25, -2.0, 3.0))
        self.assertEqual(component["local_transform"]["scale"], (2.0, 1.0, 2.0))
        self.assertEqual(component["world_position"], (1.25, -2.0, 3.0))

    def test_blender_reference_resolves_117_studio_absolute_data_and_shared_paths(self):
        cfg_path = "data/base/graphics/example/building.cfg"
        data_ref = (
            r"D:\Projects\Anno8\Game\data\base\graphics\library\props\cart.cfg")
        shared_ref = (
            r"D:\Projects\Anno8\Game\shared\base\graphics\library\props\cart.rdm")

        self.assertEqual(
            browser_module.core._resolve_blender_ref(cfg_path, data_ref),
            "data/base/graphics/library/props/cart.cfg")
        self.assertEqual(
            browser_module.core._resolve_blender_ref(cfg_path, shared_ref),
            "shared/base/graphics/library/props/cart.rdm")

    def test_matching_sibling_cfg_verifies_relocated_rdm_in_package_inventory(self):
        cfg_path = "data/cdlc05/graphics/example/model.cfg"
        requested = "data/cdlc05/graphics/example/rdm/part_lod0.rdm"
        sibling_cfg = "data/dlc06/graphics/example/model.cfg"
        resolved = "data/dlc06/graphics/example/rdm/part_lod0.rdm"
        owner_text = f"""
        <Config><Models><Config><ConfigType>MODEL</ConfigType>
          <FileName>{requested}</FileName>
          <Position.x>1</Position.x><Position.y>0</Position.y><Position.z>0</Position.z>
          <Rotation.x>0</Rotation.x><Rotation.y>0</Rotation.y>
          <Rotation.z>0</Rotation.z><Rotation.w>1</Rotation.w>
          <Scale>1</Scale>
        </Config></Models></Config>
        """
        sibling_text = owner_text.replace(requested, resolved)
        texts = {
            cfg_path.lower(): owner_text,
            sibling_cfg.lower(): sibling_text,
        }
        browser = object.__new__(browser_module.AssetBrowser)
        browser.app = SimpleNamespace(game="1800")
        browser.entries = {
            cfg_path.lower(): ("data20.rda", object()),
            sibling_cfg.lower(): ("data16.rda", object()),
            resolved.lower(): ("data16.rda", object()),
        }
        browser._read_entry = lambda path: texts.get(path.lower(), "")
        browser._pick_cache = {}
        browser._pick_resolution = {}
        browser._basename_index = None
        browser._basename_rows = []
        browser._dep_reports = {}

        with patch.object(browser_module, "_dbg", lambda *_args, **_kwargs: None):
            instances = browser._collect_cfg_package_nodes(cfg_path)

        self.assertEqual(len(instances), 1)
        component = browser._last_package_components[0]
        self.assertTrue(
            component["resolution_status"].startswith(
                "VERIFIED sibling CFG relocation"))
        self.assertEqual(
            component["resolution_evidence_cfg"], sibling_cfg.lower())
        self.assertEqual(component["resolved_path"], resolved)
        self.assertEqual(browser._last_dep_counts["unverified"], 0)

    def test_anno117_package_walk_uses_shared_cfg_copy_but_1800_does_not(self):
        data_cfg = "data/base/graphics/example/building.cfg"
        shared_cfg = "shared/base/graphics/example/building.cfg"
        data_rdm = "data/base/graphics/example/rdm/raw_lod0.rdm"
        shared_rdm = "shared/base/graphics/example/rdm/baked_lod0.rdm"
        texts = {
            data_cfg: (
                f"<Config><Models><Config><ConfigType>MODEL</ConfigType>"
                f"<FileName>{data_rdm}</FileName></Config></Models></Config>"),
            shared_cfg: (
                f"<Config><Models><Config><ConfigType>MODEL</ConfigType>"
                f"<FileName>{shared_rdm}</FileName></Config></Models></Config>"),
        }
        entries = {
            data_cfg: ("data0.rda", object()),
            shared_cfg: ("shared_configs.rda", object()),
            data_rdm: ("data0.rda", object()),
            shared_rdm: ("shared_configs.rda", object()),
        }

        def browser_for(game):
            browser = object.__new__(browser_module.AssetBrowser)
            browser.app = SimpleNamespace(game=game)
            browser.entries = entries
            browser._read_entry = lambda path: texts.get(path.lower(), "")
            browser._pick_cache = {}
            browser._pick_resolution = {}
            browser._basename_index = None
            browser._basename_rows = []
            browser._dep_reports = {}
            return browser

        with patch.object(browser_module, "_dbg", lambda *_args, **_kwargs: None):
            anno117 = browser_for("117")
            instances = browser_module.AssetBrowser._collect_cfg_package_nodes(
                anno117, data_cfg)
            self.assertEqual([instance[0] for instance in instances], [shared_rdm])
            self.assertEqual(
                anno117._last_package_components[0]["source_cfg"], shared_cfg)
            self.assertTrue(any(
                kind == "resolver" and "shared/ copy" in status
                for kind, _target, _depth, status in anno117._last_dep_trace))
            self.assertEqual(anno117._last_dep_counts["unverified"], 0)

            anno1800 = browser_for("1800")
            instances = browser_module.AssetBrowser._collect_cfg_package_nodes(
                anno1800, data_cfg)
            self.assertEqual([instance[0] for instance in instances], [data_rdm])
            self.assertEqual(
                anno1800._last_package_components[0]["source_cfg"], data_cfg)
            self.assertFalse(any(
                kind == "resolver" and "shared/ copy" in status
                for kind, _target, _depth, status in anno1800._last_dep_trace))

    def test_nested_anno117_file_records_the_shared_cfg_it_loads(self):
        root_cfg = "data/base/graphics/example/root.cfg"
        child_cfg = "data/base/graphics/example/child.cfg"
        shared_child = "shared/base/graphics/example/child.cfg"
        raw_rdm = "data/base/graphics/example/rdm/child_lod0.rdm"
        shared_rdm = "shared/base/graphics/example/rdm/child_lod0.rdm"
        texts = {
            root_cfg: f"""
            <Config><Files><Config><ConfigType>FILE</ConfigType>
              <FileName>{child_cfg}</FileName>
            </Config></Files></Config>
            """,
            child_cfg: f"""
            <Config><Models><Config><ConfigType>MODEL</ConfigType>
              <FileName>{raw_rdm}</FileName>
            </Config></Models></Config>
            """,
            shared_child: f"""
            <Config><Models><Config><ConfigType>MODEL</ConfigType>
              <FileName>{shared_rdm}</FileName>
            </Config></Models></Config>
            """,
        }
        entries = {
            path.lower(): ("data0.rda", object())
            for path in (root_cfg, child_cfg, shared_child, raw_rdm, shared_rdm)
        }
        browser = object.__new__(browser_module.AssetBrowser)
        browser.app = SimpleNamespace(game="117")
        browser.entries = entries
        browser._read_entry = lambda path: texts.get(path.lower(), "")
        browser._pick_cache = {}
        browser._pick_resolution = {}
        browser._basename_index = None
        browser._basename_rows = []
        browser._dep_reports = {}

        with patch.object(browser_module, "_dbg", lambda *_args, **_kwargs: None):
            instances = browser_module.AssetBrowser._collect_cfg_package_nodes(
                browser, root_cfg)

        self.assertEqual([instance[0] for instance in instances], [shared_rdm])
        file_component = next(
            item for item in browser._last_package_components
            if item["kind"] == "file")
        self.assertEqual(file_component["requested_path"], child_cfg)
        self.assertEqual(file_component["resolved_path"], shared_child)
        self.assertEqual(
            file_component["resolution_evidence_cfg"], shared_child)
        model_component = next(
            item for item in browser._last_package_components
            if item["kind"] == "model")
        self.assertEqual(model_component["source_cfg"], shared_child)

    def test_anno1800_package_preview_rolls_for_each_variation_propcontainer(self):
        cfg_path = "data/graphics/buildings/example/variation.cfg"
        first_path = "data/graphics/props/variation/first.rdm"
        alternate_path = "data/graphics/props/variation/alternate.rdm"
        ordinary_path = "data/graphics/props/variation/ordinary.rdm"
        cfg_text = f"""
        <Config><PropContainers>
          <Config><ConfigType>PROPCONTAINER</ConfigType>
            <VariationEnabled>1</VariationEnabled>
            <VariationProbability>30</VariationProbability>
            <Props><Config><ConfigType>PROP</ConfigType>
              <FileName>{first_path}</FileName>
            </Config></Props>
          </Config>
          <Config><ConfigType>PROPCONTAINER</ConfigType>
            <VariationEnabled>1</VariationEnabled>
            <VariationProbability>70</VariationProbability>
            <Props><Config><ConfigType>PROP</ConfigType>
              <FileName>{alternate_path}</FileName>
            </Config></Props>
          </Config>
          <Config><ConfigType>PROPCONTAINER</ConfigType>
            <VariationEnabled>0</VariationEnabled>
            <Props><Config><ConfigType>PROP</ConfigType>
              <FileName>{ordinary_path}</FileName>
            </Config></Props>
          </Config>
        </PropContainers></Config>
        """
        browser = object.__new__(browser_module.AssetBrowser)
        browser.app = SimpleNamespace(game="1800")
        browser.entries = {
            path.lower(): ("data20.rda", object())
            for path in (cfg_path, first_path, alternate_path, ordinary_path)
        }
        browser._read_entry = lambda path: (
            cfg_text if path.lower() == cfg_path.lower() else "")
        browser._pick_ref = lambda target, _ext, with_confidence=False: (
            (target, "") if with_confidence else target)
        browser._dep_reports = {}

        with (patch.object(browser_module, "_dbg", lambda *_args, **_kwargs: None),
              patch.object(browser_module.model_random.PropVariations, "pick",
                           lambda _self, _cfg, probability, _props:
                           0 if probability == 30 else None)):
            instances = browser._collect_cfg_package_nodes(cfg_path)

        self.assertEqual(
            [instance[0] for instance in instances],
            [first_path, ordinary_path])
        alternate = next(
            component for component in browser._last_package_components
            if component["requested_path"] == alternate_path)
        self.assertIn("the roll shows none of them", alternate["resolution_status"])
        self.assertEqual(alternate["resolved_path"], "")
        self.assertEqual(alternate["world_position"], (0.0, 0.0, 0.0))
        self.assertEqual(browser._last_dep_counts["missing"], 0)
        self.assertTrue(any(
            kind == "prop variation" and "VariationProbability=70" in status
            for kind, _target, _depth, status in browser._last_dep_trace))

    def test_anno117_package_walk_does_not_apply_1800_prop_variation_rule(self):
        cfg_path = "data/base/graphics/example/variation.cfg"
        first_path = "data/base/graphics/props/variation/first.rdm"
        alternate_path = "data/base/graphics/props/variation/alternate.rdm"
        cfg_text = f"""
        <Config><PropContainers>
          <Config><ConfigType>PROPCONTAINER</ConfigType>
            <VariationEnabled>1</VariationEnabled>
            <Props><Config><ConfigType>PROP</ConfigType>
              <FileName>{first_path}</FileName>
            </Config></Props>
          </Config>
          <Config><ConfigType>PROPCONTAINER</ConfigType>
            <VariationEnabled>1</VariationEnabled>
            <Props><Config><ConfigType>PROP</ConfigType>
              <FileName>{alternate_path}</FileName>
            </Config></Props>
          </Config>
        </PropContainers></Config>
        """
        browser = object.__new__(browser_module.AssetBrowser)
        browser.app = SimpleNamespace(game="117")
        browser.entries = {
            path.lower(): ("data0.rda", object())
            for path in (cfg_path, first_path, alternate_path)
        }
        browser._read_entry = lambda path: (
            cfg_text if path.lower() == cfg_path.lower() else "")
        browser._pick_ref = lambda target, _ext, with_confidence=False: (
            (target, "") if with_confidence else target)
        browser._dep_reports = {}

        with patch.object(browser_module, "_dbg", lambda *_args, **_kwargs: None):
            instances = browser._collect_cfg_package_nodes(cfg_path)

        self.assertEqual(
            [instance[0] for instance in instances],
            [first_path, alternate_path])
        self.assertFalse(any(
            kind == "prop variation"
            for kind, _target, _depth, _status in browser._last_dep_trace))

    def test_saved_dependency_report_includes_package_counts_and_placements(self):
        cfg_path = "data/cdlc05/graphics/buildings/example.cfg"
        model_path = "data/cdlc05/graphics/buildings/rdm/main.rdm"
        prop_path = "data/graphics/props/decoration/rdm/flower.rdm"
        prop_source = "data/graphics/props/decoration/flower.prp"
        counts = {
            "instances": 2, "placed": 2, "unique": 2,
            "missing": 0, "unsupported": 0,
        }
        browser = object.__new__(browser_module.AssetBrowser)
        browser.current_cfg_path = cfg_path
        browser._last_dep_counts = counts
        browser._last_dep_trace = [("model", model_path, 0, "converted")]
        browser._dep_reports = {cfg_path.lower(): counts}
        browser._last_package_components_cfg = cfg_path.lower()
        browser._last_package_components = [
            {
                "kind": "model",
                "placement_index": 1,
                "resolution_status": model_path,
                "conversion_status": "converted",
                "source_cfg": cfg_path,
                "resolution_evidence_cfg": (
                    "data/dlc06/graphics/buildings/irrigation_channel_long_01.cfg"),
                "requested_path": model_path,
                "resolved_path": model_path,
                "local_transform": {
                    "position": (0.0, 1.25, 2.0),
                    "rotation": (0.0, 0.0, 0.0, 1.0),
                    "scale": (1.0, 1.0, 1.0),
                },
                "world_position": (0.0, 1.25, 2.0),
            },
            {
                "kind": "prop_mesh",
                "placement_index": 2,
                "resolution_status": "resolved from PRP",
                "conversion_status": "converted",
                "source_cfg": cfg_path,
                "requested_path": prop_path,
                "resolved_path": prop_path,
                "source_prop": prop_source,
                "diffuse_paths": ("data/graphics/props/maps/flower.dds",),
                "prop_materials": ({
                    "prop_type": "Plant",
                    "alpha_mode": "MASK",
                    "alpha_cutoff": 0.459,
                    "double_sided": True,
                    "color": (0.933333, 1.0, 0.558333),
                    "vertex_format": "P4h_N4b_G4b_B4b_T2h_C4b_C4b",
                    "prp_settings": (("cUseTerrainTinting", "1"),),
                    "uninterpreted_prp_fields": (
                        "NORMAL_MAP_ENABLED", "cModelNormalTex", "cEmissiveColor.r"),
                    "texture_references": ((
                        "cModelNormalTex",
                        "data/graphics/props/maps/flower_normal.psd",
                        "data/graphics/props/maps/flower_normal_0.dds",
                    ),),
                },),
            },
        ]
        browser.entries = {
            model_path.lower(): ("data20.rda", object()),
            prop_path.lower(): ("data20.rda", object()),
        }

        with tempfile.TemporaryDirectory() as folder:
            with (
                patch.object(browser_module, "ROOT", folder),
                patch.object(browser_module, "_dbg", lambda *_args, **_kwargs: None),
            ):
                report_path = browser.write_dependency_report()
            report = Path(report_path).read_text(encoding="utf-8")

        self.assertIn(
            "package counts (parts / unique / missing / unsupported): 2 / 2 / 0 / 0",
            report)
        self.assertIn(
            "package component/placement inventory (2 rows; repeated placements preserved):",
            report)
        self.assertIn("#001 model", report)
        self.assertIn("#002 prop_mesh", report)
        self.assertIn("Conversion status: converted", report)
        self.assertIn("Winning archive: data20.rda", report)
        self.assertIn(
            "Resolution evidence CFG: "
            "data/dlc06/graphics/buildings/irrigation_channel_long_01.cfg",
            report)
        self.assertIn("Local position: (0, 1.25, 2)", report)
        self.assertIn(f"Source PRP: {prop_source}", report)
        self.assertIn("Diffuse textures: data/graphics/props/maps/flower.dds", report)
        self.assertIn(
            "PRP material 1 · type=Plant · alpha=MASK · alpha_cutoff=0.459 · "
            "double_sided=True",
            report)
        self.assertIn("PRP cUseTerrainTinting: 1", report)
        self.assertIn(
            "PRP settings not drawn: NORMAL_MAP_ENABLED, cModelNormalTex, "
            "cEmissiveColor.r",
            report)
        self.assertIn(
            "PRP texture cModelNormalTex: "
            "data/graphics/props/maps/flower_normal.psd -> "
            "data/graphics/props/maps/flower_normal_0.dds "
            "[resolved, not bound by preview]",
            report)
        self.assertIn("vertex_format=P4h_N4b_G4b_B4b_T2h_C4b_C4b", report)

    def test_saved_dependency_report_does_not_leak_another_cfg_inventory(self):
        cfg_path = "data/graphics/buildings/current.cfg"
        stale_cfg = "data/graphics/buildings/previous.cfg"
        stale_model = "data/graphics/buildings/rdm/previous.rdm"
        browser = object.__new__(browser_module.AssetBrowser)
        browser.current_cfg_path = cfg_path
        browser._last_dep_counts = {
            "instances": 48, "unique": 25, "missing": 0, "unsupported": 0,
        }
        browser._last_dep_trace = [("model", stale_model, 0, "converted")]
        browser._dep_reports = {}
        browser._last_package_components_cfg = stale_cfg
        browser._last_package_components = [{
            "kind": "model",
            "placement_index": 1,
            "requested_path": stale_model,
            "resolved_path": stale_model,
            "resolution_status": stale_model,
            "conversion_status": "converted",
        }]
        browser.entries = {}

        with tempfile.TemporaryDirectory() as folder:
            with (
                patch.object(browser_module, "ROOT", folder),
                patch.object(browser_module, "_dbg", lambda *_args, **_kwargs: None),
            ):
                report_path = browser.write_dependency_report()
            report = Path(report_path).read_text(encoding="utf-8")

        self.assertIn("counts: not recorded for this CFG", report)
        self.assertIn("package counts: no package build recorded for this CFG", report)
        self.assertIn("package component/placement inventory: unavailable for this CFG",
                      report)
        self.assertNotIn(stale_model, report)

    def test_package_component_inventory_keeps_missing_and_unsupported_models(self):
        cfg_path = "data/example/building.cfg"
        missing_path = "data/example/rdm/missing.rdm"
        unsupported_path = "data/example/rdm/unsupported.rdm"
        text = f"""
        <Config><Models>
          <Config><ConfigType>MODEL</ConfigType><FileName>{missing_path}</FileName></Config>
          <Config><ConfigType>MODEL</ConfigType><FileName>{unsupported_path}</FileName></Config>
        </Models></Config>
        """
        browser = object.__new__(browser_module.AssetBrowser)
        browser.entries = {}
        browser._read_entry = lambda path: text if path == cfg_path else ""
        browser._pick_ref = lambda target, _ext, **_kwargs: (
            ("data/example/rdm/unsupported.bfg", "unique name-token match")
            if target == unsupported_path else ("", "ambiguous basename match"))
        browser._dep_reports = {}

        with patch.object(browser_module, "_dbg"):
            instances = browser._collect_cfg_package_nodes(cfg_path)

        self.assertEqual(instances, [])
        by_requested = {
            component["requested_path"]: component
            for component in browser._last_package_components
        }
        self.assertEqual(
            by_requested[missing_path]["resolution_status"], "MISSING")
        self.assertEqual(
            by_requested[unsupported_path]["resolution_status"], "UNSUPPORTED BFG")
        self.assertEqual(browser._last_dep_counts["missing"], 1)
        self.assertEqual(browser._last_dep_counts["unsupported"], 1)
        self.assertTrue(any(
            row[0] == "resolver" and "ambiguous" in row[3]
            for row in browser._last_dep_trace
        ))

    def test_temporary_browser_cleanup_failure_is_logged(self):
        with tempfile.TemporaryDirectory() as folder:
            target = Path(folder) / "staging"
            target.mkdir()
            with (
                patch.object(browser_module.shutil, "rmtree",
                             side_effect=OSError("directory is busy")),
                patch.object(browser_module, "_dbg_exception") as log_exception,
            ):
                browser_module._remove_browser_temp(
                    target, action="remove failed staging directory", trace_id="trace-1")

        log_exception.assert_called_once()
        args, fields = log_exception.call_args
        self.assertEqual(args[0], "cleanup")
        self.assertIsInstance(args[1], OSError)
        self.assertEqual(fields["action"], "remove failed staging directory")
        self.assertEqual(fields["path"], target)
        self.assertEqual(fields["trace_id"], "trace-1")


class ModelChunkExactMatchTests(unittest.TestCase):
    """Exact filename match wins over an earlier stem-only (.fbx) sibling."""

    def test_exact_rdm_block_wins_over_earlier_fbx_block(self):
        cfg = (
            "<Config><Models>"
            "<Config><ConfigType>MODEL</ConfigType>"
            "<Materials><Config><ConfigType>MATERIAL</ConfigType>"
            "<cModelDiffTex>maps/ship_destruction_diff.psd</cModelDiffTex>"
            "<GLOW_ENABLED>1</GLOW_ENABLED></Config></Materials>"
            "<FileName>data/ship/rdm/ship_01.fbx</FileName></Config>"
            "<Config><ConfigType>MODEL</ConfigType>"
            "<Materials><Config><ConfigType>MATERIAL</ConfigType>"
            "<cModelDiffTex>maps/ship_diff.psd</cModelDiffTex>"
            "<GLOW_ENABLED>0</GLOW_ENABLED></Config></Materials>"
            "<FileName>data/ship/rdm/ship_01.rdm</FileName></Config>"
            "</Models></Config>"
        )
        import cfg_text
        recs = cfg_text.material_records(cfg, "data/ship/rdm/ship_01.rdm")
        self.assertEqual(recs[0]["diffuse"], "maps/ship_diff.psd")
        self.assertIsNone(recs[0].get("glow"))


if __name__ == "__main__":
    unittest.main()
