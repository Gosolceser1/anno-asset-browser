import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402

import prp_fields
from anno_asset_browser import AssetBrowser


class ClassifyTests(unittest.TestCase):
    def test_kinds_seen_on_a_1800_workshop_plant(self):
        fields = [
            ("cGlossinessFactor", "0.5"), ("Common", "Common"),
            ("EXCLUDE_FROM_SSR_ENABLED", "0"), ("cUseTerrainTinting", "1"),
            ("cOpacity", "1.000000"), ("cTexScrollSpeed", "0.000000"),
            ("PROP_TINT_ENABLED", "0"), ("cTranslucency", "0.35"),
            ("cSunLitSpot", "0"), ("cSunLitSpotSize", "4"),
        ]
        kinds = prp_fields.classify_fields(fields, shipped_fixtures.PROP_PLANT_TEMPLATE)
        self.assertEqual(kinds["rendered"], ("cGlossinessFactor", "cOpacity"))
        self.assertEqual(kinds["label"], ("Common",))
        self.assertEqual(kinds["scene"], ("EXCLUDE_FROM_SSR_ENABLED", "cUseTerrainTinting"))
        self.assertEqual(kinds["neutral"], ("PROP_TINT_ENABLED",))
        # Not declared by prop_plant.fx: the engine's reader never asks for them.
        self.assertEqual(kinds["ignored"], (
            "cSunLitSpot", "cSunLitSpotSize", "cTexScrollSpeed", "cTranslucency"))
        self.assertEqual(kinds["unmapped"], ())

    def test_switched_on_flag_and_non_neutral_value_stay_unmapped(self):
        self.assertEqual(prp_fields.classify("PROP_TINT_ENABLED", "1"), "unmapped")
        self.assertEqual(prp_fields.classify("cTexScrollSpeed", "0.2"), "unmapped")
        self.assertEqual(prp_fields.classify("cSunLitSpotSize", "4",
                                             {"cSunLitSpot": "1"}), "unmapped")

    def test_engine_unused_scalar_and_revive_distance_flag(self):
        # cAmbientOcclusion: absent from every shipped effect source (0 hits
        # in 156 1800 .fx/.fxh); sub_141ec99b0 reads only template entries,
        # so the engine never reads the PRP value (legacy exporter scalar).
        for value in ("1.000000", "0.486000", "0.991000", "0"):
            self.assertEqual(prp_fields.classify(
                "cAmbientOcclusion", value, template=shipped_fixtures.PROP_PLANT_TEMPLATE),
                             "ignored")
        # DisableReviveDistance: read by the material reader as material+0x70
        # bit 5, a world revive/culling-distance policy flag (no shader input).
        for value in ("0", "1"):
            self.assertEqual(prp_fields.classify("DisableReviveDistance", value),
                             "scene")
        kinds = prp_fields.classify_fields([
            ("cAmbientOcclusion", "0.486000"),
            ("DisableReviveDistance", "0"),
        ], shipped_fixtures.PROP_PLANT_TEMPLATE)
        self.assertEqual(kinds["ignored"], ("cAmbientOcclusion",))
        self.assertEqual(kinds["scene"], ("DisableReviveDistance",))
        self.assertEqual(kinds["unmapped"], ())

    def test_vertex_data_roles(self):
        self.assertEqual(prp_fields.vertex_data_role("Plant", {}), "plant wind weights")
        self.assertEqual(prp_fields.vertex_data_role(
            "", {"VERTEX_COLORED_TERRAIN_ADAPTION": "1"}), "terrain adaption weights")
        self.assertEqual(prp_fields.vertex_data_role("", {}, cloth=True), "cloth pin flags")
        self.assertEqual(prp_fields.vertex_data_role("SimplePBR", {}), "")

    def test_117_model_base_flags_give_evidence_based_roles(self):
        # forest_wood tree_strawberry_01_b.cfg: ShaderID 23,
        # ENABLE_CAM_DEPEND_ALPHA=1, terrain adaption/local pivots 0.
        self.assertEqual(prp_fields.vertex_data_role(
            "", {"ENABLE_CAM_DEPEND_ALPHA": "1"}, shader=23), "tree leaf mask")
        # 117 model_plant.fx without any vertex-colour define never declares
        # VSInModel.Color (model_base.fxh:29-38).
        self.assertEqual(prp_fields.vertex_data_role("", {}, shader=22),
                         "unused by material shader")
        # forest_wood hand_broom_01 / frame_saw_03: ShaderID 8, all flags 0.
        all_zero = {"VERTEX_COLORED_TERRAIN_ADAPTION": "0",
                    "VERTEX_COLORED_LOCAL_PIVOTS": "0",
                    "ENABLE_CAM_DEPEND_ALPHA": "0",
                    "PLANT_VERTEX_AO_ENABLED": "0",
                    "MATERIAL_BLEND_ENABLED": "0",
                    "VERTEX_COLOR_WIND_RIPPLES_ENABLED": "0"}
        self.assertEqual(prp_fields.vertex_data_role("", all_zero, shader=8),
                         "unused by material shader")
        # A 117 building material with terrain adaption and plant wind.
        self.assertEqual(prp_fields.vertex_data_role(
            "", {"VERTEX_COLORED_TERRAIN_ADAPTION": "1"}, shader=21,
            plant_wind={"effect": "grass", "leafMaskFromColor": True}),
            "terrain adaption weights + plant leaf mask")
        # PLANT_VERTEX_AO_ENABLED uses C4b alpha.
        self.assertEqual(prp_fields.vertex_data_role(
            "", {"PLANT_VERTEX_AO_ENABLED": "1"}, shader=22),
            "plant leaf mask + per-vertex AO")
        # River plants skip model_common.fxh's ENABLE_WIND_MOVEMENT branch, so
        # terrain adaption alone does not make C4b R a leaf mask (blue lotus).
        self.assertEqual(prp_fields.vertex_data_role(
            "", {"VERTEX_COLORED_TERRAIN_ADAPTION": "1",
                 "ENABLE_RIVER_PLANT": "1"}, shader=22),
            "terrain adaption weights")
        self.assertEqual(prp_fields.vertex_data_role(
            "", {"VERTEX_COLORED_TERRAIN_ADAPTION": "1",
                 "ENABLE_RIVER_PLANT": "1", "ENABLE_CAM_DEPEND_ALPHA": "1"}, shader=22),
            "terrain adaption weights + plant leaf mask")
        self.assertEqual(prp_fields.vertex_data_role(
            "", {"VERTEX_COLORED_TERRAIN_ADAPTION": "1",
                 "ENABLE_RIVER_PLANT": "1", "PLANT_VERTEX_AO_ENABLED": "1"}, shader=22),
            "terrain adaption weights + plant per-vertex AO")
        # Material blending / wind-ripple weights are drawn by the viewer.
        self.assertEqual(prp_fields.vertex_data_role(
            "", {"MATERIAL_BLEND_ENABLED": "1"}, shader=8),
            "material blend weights")
        self.assertEqual(prp_fields.vertex_data_role(
            "", {"VERTEX_COLOR_WIND_RIPPLES_ENABLED": "1",
                 "WIND_RIPPLES_ENABLED": "1"}, shader=8),
            "wind-ripple weights")
        # Vertex-colour ripple weight without the ripple effect: unused.
        self.assertEqual(prp_fields.vertex_data_role(
            "", {"VERTEX_COLOR_WIND_RIPPLES_ENABLED": "1",
                 "WIND_RIPPLES_ENABLED": "0"}, shader=8),
            "unused by material shader")


class MaterialCaveatTests(unittest.TestCase):
    def test_known_role_is_a_note_and_unknown_a_caveat(self):
        infos = [
            {"preserved_vertex_color_attributes": ("_ANNO_C4B_0",),
             "vertex_data_role": "plant wind weights"},
            {"preserved_vertex_color_attributes": ("_ANNO_C4B_0",),
             "vertex_data_role": ""},
            {"uninterpreted_prp_fields": ("cTranslucency",)},
        ]
        caveats = AssetBrowser._material_caveats(infos, ["_ANNO_C4B_0"], [])
        labels = [label for label, _text in caveats]
        self.assertEqual(labels, ["note", "visual caveat", "material caveat"])
        self.assertIn("plant wind weights", caveats[0][1])
        self.assertIn("1 material(s)", caveats[1][1])
        self.assertIn("not drawn: cTranslucency", caveats[2][1])

    def test_known_undrawn_role_is_a_specific_visual_caveat(self):
        infos = [{"preserved_vertex_color_attributes": ("_ANNO_C4B_0",),
                  "vertex_data_role": "tree leaf mask"},
                 {"preserved_vertex_color_attributes": ("_ANNO_C4B_0",),
                  "vertex_data_role": "material blend weights (not drawn)"}]
        caveats = AssetBrowser._material_caveats(infos, ["_ANNO_C4B_0"], [])
        self.assertEqual([label for label, _text in caveats],
                         ["note", "visual caveat"])
        self.assertIn("tree leaf mask", caveats[0][1])
        self.assertIn("material blend weights (not drawn)", caveats[1][1])
        self.assertIn("1 material(s)", caveats[1][1])
        self.assertNotIn("engine use unknown", caveats[1][1])

    def test_guid_2878_forest_wood_roles_are_a_note_not_a_caveat(self):
        # Production Forest Roman Wood material roles: tree leaf mask and
        # ShaderID 8 materials whose C4b stream no model_base define reads.
        infos = [{"preserved_vertex_color_attributes": ("_ANNO_C4B_0",),
                  "vertex_data_role": "terrain adaption weights"},
                 {"preserved_vertex_color_attributes": ("_ANNO_C4B_0",),
                  "vertex_data_role": "tree leaf mask"},
                 {"preserved_vertex_color_attributes": ("_ANNO_C4B_0",),
                  "vertex_data_role": "unused by material shader"},
                 {"preserved_vertex_color_attributes": ("_ANNO_C4B_0",),
                  "vertex_data_role": "unused by material shader"}]
        caveats = AssetBrowser._material_caveats(infos, ["_ANNO_C4B_0"], [])
        self.assertEqual([label for label, _text in caveats], ["note"])
        for role in ("tree leaf mask", "unused by material shader"):
            self.assertIn(role, caveats[0][1])

    def test_nothing_to_report(self):
        self.assertEqual(AssetBrowser._material_caveats([{}], [], []), [])

    def test_scene_and_engine_ignored_settings_are_not_caveats(self):
        infos = [{"uninterpreted_prp_fields": (),
                  "scene_prp_fields": ("DisableReviveDistance",),
                  "ignored_prp_fields": ("cAmbientOcclusion",),
                  "disable_revive_distance": False}]
        self.assertEqual(AssetBrowser._material_caveats(infos, [], []), [])


if __name__ == "__main__":
    unittest.main()
