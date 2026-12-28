"""The landscape's stone on Anno 1800's rocks (terrain_stone_1800)."""
import os
import sys
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import gl_shader_versions  # noqa: E402
import gl_viewer  # noqa: E402
import material_params  # noqa: E402
import package_glb  # noqa: E402
import shader_sources  # noqa: E402
import terrain_stone_1800 as stone  # noqa: E402

SETTINGS = {
    "ENABLE_TERRAIN_MATERIAL": "1", "ENABLE_ARCTIC_SHADING": "0",
    "cTerrainTexRepetition": "3.5", "cSubSurfaceTiling": "4", "cSubSurfaceDistortion": "0.5",
    "cSubSurfaceDepth": "0.2", "cPropTerrainDiffuseTex": "stone.png",
    "cPropTerrainNormalTex": "bumps.png", "cPropArcticSpecTex": "own.png",
    "cPropTerrainArcticSpecTex": "snow.png", "cSubSurfaceTex": "ice.png"}


def record(**changes):
    return {"prop_type": "Terrain", "engine_settings": tuple({**SETTINGS, **changes}.items()),
            "texture_references": (("cPropTerrainDiffuseTex", "stone.png", "stone_0.dds"),)}


class Materials(unittest.TestCase):
    def test_the_file_decides_what_a_rock_wears(self):
        for terrain, arctic, variant, roles in (
                ("1", "0", 1, ["stone_diffuse", "stone_normal"]),
                ("0", "1", 2, ["stone_ice", "stone_spec"]),
                ("1", "1", 3, ["stone_diffuse", "stone_ice", "stone_normal", "stone_spec"])):
            with self.subTest(variant):
                made = stone.drawn("1800", record(ENABLE_TERRAIN_MATERIAL=terrain,
                                                  ENABLE_ARCTIC_SHADING=arctic))
                self.assertEqual((made["variant"], sorted(made["textures"])), (variant, roles))

    def test_the_spec_picture_is_the_landscapes_with_its_stone(self):
        def spec(terrain):
            return stone.drawn("1800", record(
                ENABLE_TERRAIN_MATERIAL=terrain, ENABLE_ARCTIC_SHADING="1"))["textures"]["stone_spec"]
        self.assertEqual((spec("1"), spec("0")), ("snow.png", "own.png"))

    def test_shipped_path_before_the_name_in_the_file(self):
        made = stone.drawn("1800", record())
        self.assertEqual(made["textures"]["stone_diffuse"], "stone_0.dds")
        self.assertEqual(made["numbers"], [3.5, 0.0, 0.0, 0.0])

    def test_nothing_else_wears_it(self):
        self.assertIsNone(stone.drawn("117", record()))
        self.assertIsNone(stone.drawn("1800", {**record(), "prop_type": "SimplePBR"}))
        self.assertIsNone(stone.drawn("1800", record(ENABLE_TERRAIN_MATERIAL="0")))

    def test_a_missing_setting_is_reported_and_not_replaced(self):
        incomplete = {**SETTINGS}
        del incomplete["cTerrainTexRepetition"]
        with mock.patch.object(stone.debug_tools, "log") as log:
            self.assertIsNone(stone.drawn("1800", {
                "prop_type": "Terrain", "engine_settings": tuple(incomplete.items())}))
        self.assertEqual(log.call_args.kwargs["code"], "NF-TERRAIN-STONE")

    def test_a_texture_that_does_not_load(self):
        made = stone.drawn("1800", record())
        self.assertEqual(stone.extras(made, lambda role, _path: len(role)), {
            "variant": 1, "numbers": [3.5, 0.0, 0.0, 0.0],
            "diffuseTexture": 13, "normalTexture": 12})
        with mock.patch.object(stone.debug_tools, "log"):
            self.assertIsNone(stone.extras(made, lambda role, _path: None))

    def test_its_pictures_are_renumbered_in_a_package(self):
        slots = dict(package_glb.ANNO_NESTED_TEXTURE_SLOTS)["terrainStone"]
        self.assertEqual(set(slots), {slot for slot, _uniform in stone.TEXTURES.values()})


class Shader(unittest.TestCase):
    def test_a_version_of_its_own(self):
        self.assertEqual(gl_shader_versions.version_for(0, 0, False, {"variant": 1}),
                         gl_shader_versions.STONE)
        self.assertEqual(gl_shader_versions.version_for(0, 0, True, {"variant": 1}),
                         gl_shader_versions.SURFACE)
        for version in gl_shader_versions.VERSIONS:
            text = gl_shader_versions.source(gl_viewer._FRAGMENT_SHADER, version)
            self.assertEqual("stone_surface(" in text, version == gl_shader_versions.STONE)

    def test_source_without_the_functions(self):
        """No rock is drawn with it, and the lack is said once."""
        with mock.patch.object(shader_sources, "source_text", return_value="void other() { }"), \
                mock.patch.dict(stone._made, clear=True), \
                mock.patch.object(stone.debug_tools, "log") as log:
            extra = {"terrainStone": {"variant": 1}}
            self.assertIsNone(stone.surface(extra, lambda _role: True))
            self.assertIsNone(stone.surface(extra, lambda _role: True))
            self.assertEqual(stone.scene("anything"), "")
        self.assertEqual(log.call_count, 1)

    def test_a_rock_without_its_pictures(self):
        self.assertIsNone(stone.surface({"terrainStone": {"variant": 1}}, lambda _role: False))
        self.assertIsNone(stone.surface({}, lambda _role: True))

    def test_only_the_branches_that_are_on(self):
        text = "a\n#ifdef ONE\nb\n#else\nc\n#endif\n#ifndef TWO\nd\n#endif\n"
        self.assertEqual(material_params.preprocessed(text, ("ONE",)).split(), ["a", "b", "d"])
        self.assertEqual(material_params.preprocessed(text, ("TWO",)).split(), ["a", "c"])


if __name__ == "__main__":
    unittest.main()
