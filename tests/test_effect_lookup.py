"""Engine effect lookup: ShaderID -> .fx path read from the installed exe.

Anno 1800's executable is the same build as the Old project (SHA-256
C323FD6B...); the installed Anno 117 executable is a newer build than the
Old project copy, so the 117 tables are decoded from the installed file.
"""
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import effect_lookup  # noqa: E402
import engine_runtime  # noqa: E402


class CfgEffectClassTests(unittest.TestCase):
    def test_owner_section_selects_effect_class(self):
        import cfg_text
        cfg = (
            "<Config><ConfigType>MAIN</ConfigType>"
            "<Clothes><Config><ConfigType>CLOTH</ConfigType><FileName>c.rdm</FileName>"
            "<Materials><Config><ConfigType>MATERIAL</ConfigType>"
            "<ShaderID>0</ShaderID></Config></Materials></Config></Clothes>"
            "<Decals><Config><ConfigType>DECAL</ConfigType>"
            "<Materials><Config><ConfigType>MATERIAL</ConfigType>"
            "<ShaderID>2</ShaderID><cDiffuseOpacity>0.5</cDiffuseOpacity>"
            "</Config></Materials></Config></Decals>"
            "<Models><Config><ConfigType>MODEL</ConfigType><FileName>m.rdm</FileName>"
            "<Materials><Config><ConfigType>MATERIAL</ConfigType>"
            "<ShaderID>2</ShaderID></Config></Materials></Config></Models>"
            "</Config>")
        model = cfg_text.material_records(cfg, "m.rdm")
        self.assertEqual(len(model), 1)
        self.assertEqual(model[0]["effect_class"], "model")
        self.assertEqual(model[0]["shader"], 2)
        decal = cfg_text.material_records(cfg)
        self.assertEqual(decal[0]["effect_class"], "cloth")
        self.assertEqual(cfg_text.effect_class_at(cfg, cfg.index("<ShaderID>2") + 9),
                         "decal")
        billboard = ("<Billboards><Config><ConfigType>BILLBOARD</ConfigType>"
                     "<Materials><Config><ConfigType>MATERIAL</ConfigType>"
                     "<ShaderID>0</ShaderID></Config></Materials></Config></Billboards>")
        self.assertEqual(cfg_text.effect_class_at(billboard, billboard.index("<ShaderID>")),
                         "billboard")


class EffectLookupTests(unittest.TestCase):
    def test_117_model_table_matches_installed_exe(self):
        lookup = effect_lookup.load_lookup("117")
        self.assertIsNotNone(lookup)
        model = lookup.table("model")
        self.assertEqual(len(model), 25)
        self.assertEqual(model[2].effect, "model_glass.fx")
        self.assertEqual(model[2].label, "Glass")
        self.assertEqual(model[8].effect, "model_pbr.fx")
        self.assertEqual(model[18].effect, "model_lowpoly.fx")
        self.assertEqual(model[18].label, "Low-Poly")
        self.assertEqual(model[19].effect, "model_street.fx")
        self.assertEqual(model[20].effect, "model_vat2.fx")
        self.assertEqual(model[24].effect, "model_terrain.fx")
        self.assertEqual(model[24].label, "Terrain")
        self.assertEqual(model[25].effect, "model_vat3.fx")
        self.assertEqual(model[26].effect, "model_ocean_decal.fx")
        self.assertEqual(model[26].label, "Ocean Decal")
        self.assertEqual(model[32].effect, "model_tech_artist_04.fx")
        self.assertNotIn(1, model)

    def test_117_decal_and_cloth_classes(self):
        lookup = effect_lookup.load_lookup("117")
        self.assertIsNotNone(lookup)
        decal = lookup.table("decal")
        self.assertEqual(sorted(decal), [1, 2])
        self.assertEqual(decal[1].effect, "decal_pbr.fx")
        self.assertEqual(decal[2].effect, "decal_terrain.fx")
        self.assertEqual(decal[2].label, "Terrain-Baked")
        cloth = lookup.constant("cloth")
        self.assertIsNotNone(cloth)
        self.assertEqual(cloth.effect, "cloth.fx")
        # Cloth is a constant function: every ShaderID resolves to cloth.fx.
        self.assertEqual(lookup.resolve(1234, "cloth").effect, "cloth.fx")
        # ShaderID 2 exists in both MODEL and DECAL tables with different
        # effects; the owner class selects the table.
        self.assertEqual(lookup.resolve(2, "model").effect, "model_glass.fx")
        self.assertEqual(lookup.resolve(2, "decal").effect, "decal_terrain.fx")

    def test_1800_tables_and_material_call_slot(self):
        lookup = effect_lookup.load_lookup("1800")
        self.assertIsNotNone(lookup)
        model = lookup.table("model")
        self.assertEqual(len(model), 14)
        self.assertEqual(model[2].effect, "model_glass.fx")
        self.assertEqual(model[8].effect, "model_pbr.fx")
        self.assertEqual(model[15].effect, "model_video.fx")
        self.assertEqual(model[16].effect, "model_planet.fx")
        self.assertEqual(model[17].effect, "model_planet_water.fx")
        self.assertEqual(model[18].effect, "model_lowpoly.fx")
        self.assertEqual(model[19].effect, "model_impostor.fx")
        self.assertEqual(model[20].effect, "model_vertex_anim.fx")
        decal = lookup.table("decal")
        self.assertEqual(sorted(decal), [1, 2])
        self.assertEqual(decal[2].effect, "decal_terrain.fx")
        self.assertEqual(lookup.constant("cloth").effect, "cloth.fx")
        self.assertEqual(lookup.constant("billboard").effect, "billboard.fx")
        executable = lookup.executable
        self.assertEqual(
            effect_lookup.verify_material_effect_call(
                "1800", executable), 0x00A8)
        self.assertIsNone(effect_lookup.verify_material_effect_call(
            "117", executable))

    def test_1800_prop_type_effect_table(self):
        lookup = effect_lookup.load_lookup("1800")
        self.assertIsNotNone(lookup)
        self.assertEqual(lookup.prop_effects, {
            "simplepbr": "data/shaders/fx/prop_simple_pbr.fx",
            "plant": "data/shaders/fx/prop_plant.fx",
            "grass": "data/shaders/fx/prop_grass.fx",
            "pebble": "data/shaders/fx/prop_pebble.fx",
            "arctic": "data/shaders/fx/prop_simple_pbr.fx",
            "decal": "data/shaders/fx/prop_decal.fx",
            "terrain": "data/shaders/fx/prop_terrain.fx",
            "decal detail": "data/shaders/fx/prop_decal_detail.fx",
            "impostor": "data/shaders/fx/prop_impostor.fx",
        })
        self.assertEqual(effect_lookup.prop_effect("1800", "Decal Detail"),
                         "data/shaders/fx/prop_decal_detail.fx")
        self.assertEqual(effect_lookup.prop_effect("1800", "missing"), "")
        self.assertEqual(effect_lookup.prop_effect("117", "Plant"), "")

    def test_decoded_paths_are_wide_effect_paths(self):
        for game in ("117", "1800"):
            lookup = effect_lookup.load_lookup(game)
            self.assertIsNotNone(lookup, game)
            for effect_class in ("model", "decal"):
                for entry in lookup.table(effect_class).values():
                    self.assertTrue(entry.path.lower().startswith(
                        "data/shaders/fx/"), entry.path)
                    self.assertTrue(entry.path.lower().endswith(".fx"),
                                    entry.path)

    def test_missing_executable_reports_not_found(self):
        self.assertIsNone(effect_lookup.decode_lookup("117", None))
        lookup = effect_lookup.EffectLookup("117", None, {}, {})
        self.assertIsNone(lookup.resolve(8, "model"))
        self.assertEqual(lookup.effect(8, "model"), "")


if __name__ == "__main__":
    unittest.main()
