"""117 splat-map grounds (SPLAT_MAP_ENABLED) and multi-dye follow the game's
own shader source (data/shaders/include/model_common.fxh), from the CFG record
through the GLB extras to the viewer surface and its GLSL."""
import os
import re
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import cfg_text  # noqa: E402
import gl_viewer  # noqa: E402
import package_glb  # noqa: E402
from game_archive import GameArchive  # noqa: E402
from glb_materials import splat_textures  # noqa: E402
from mesh_viewer import GlbModel  # noqa: E402

HIPPODROME = """<SPLAT_MAP_ENABLED>1</SPLAT_MAP_ENABLED>
<cSplatTiling.x>0.1</cSplatTiling.x><cSplatTiling.y>0.2</cSplatTiling.y>
<cSplatTiling.z>0.3</cSplatTiling.z><cSplatTiling.w>0.4</cSplatTiling.w>
<cSplatWorldTiling>1</cSplatWorldTiling><cSplatMixAlbedo>1</cSplatMixAlbedo>
<cModelSplatMap>maps/ground_splat.tga</cModelSplatMap>
<SPLAT_RED_ENABLED>1</SPLAT_RED_ENABLED><cModelSplatDiffTexR>maps/brown_dirt_diff.psd</cModelSplatDiffTexR>
<SPLAT_GREEN_ENABLED>1</SPLAT_GREEN_ENABLED><cModelSplatDiffTexG>maps/red mud_diff.psd</cModelSplatDiffTexG>
<SPLAT_BLUE_ENABLED>0</SPLAT_BLUE_ENABLED><cModelSplatDiffTexB>maps/dusty_dirt_diff.psd</cModelSplatDiffTexB>
<SPLAT_ALPHA_ENABLED>1</SPLAT_ALPHA_ENABLED><cModelSplatDiffTexA>maps/tiling_diff.psd</cModelSplatDiffTexA>"""


class SplatRecordTests(unittest.TestCase):
    def test_enabled_layers_keep_their_channel_and_tiling(self):
        splat = cfg_text.splat_record(HIPPODROME)
        self.assertEqual(splat["map"], "maps/ground_splat.tga")
        self.assertEqual([(l["channel"], l["diffuse"], l["tiling"]) for l in splat["layers"]],
                         [(0, "maps/brown_dirt_diff.psd", 0.1),
                          (1, "maps/red mud_diff.psd", 0.2),
                          (3, "maps/tiling_diff.psd", 0.4)])
        self.assertTrue(splat["world_tiling"])
        self.assertTrue(splat["mix_albedo"])

    def test_material_without_splat_flag_has_none(self):
        self.assertIsNone(cfg_text.splat_record(HIPPODROME.replace(
            "<SPLAT_MAP_ENABLED>1<", "<SPLAT_MAP_ENABLED>0<")))

    def test_splat_without_any_enabled_layer_has_none(self):
        self.assertIsNone(cfg_text.splat_record(re.sub(
            r"(SPLAT_(?:RED|GREEN|ALPHA)_ENABLED>)1", r"\g<1>0", HIPPODROME)))

    def test_layers_keep_their_normal_maps_and_mix_normal(self):
        text = (HIPPODROME.replace(
            "<cModelSplatDiffTexR>maps/brown_dirt_diff.psd</cModelSplatDiffTexR>",
            "<cModelSplatDiffTexR>maps/brown_dirt_diff.psd</cModelSplatDiffTexR>"
            "<cModelSplatNormalTexR>maps/brown_dirt_norm.psd</cModelSplatNormalTexR>")
            + "<cSplatMixNormal>1</cSplatMixNormal>")
        splat = cfg_text.splat_record(text)
        self.assertEqual(splat["layers"][0]["normal"], "maps/brown_dirt_norm.psd")
        self.assertEqual(splat["layers"][1]["normal"], "")
        self.assertTrue(splat["mix_normal"])


class SplatTextureTests(unittest.TestCase):
    def _bind(self, available):
        added = []

        def loader(raw, _cfg):
            return b"png:" + raw.encode() if raw in available else b""

        def add_texture(png):
            added.append(png)
            return len(added) - 1

        splat = cfg_text.splat_record(HIPPODROME)
        return splat_textures(splat, loader, "data/x.cfg", add_texture, {}), added

    def test_every_loaded_layer_gets_a_texture_index(self):
        result, added = self._bind({"maps/ground_splat.tga", "maps/brown_dirt_diff.psd",
                                    "maps/red mud_diff.psd", "maps/tiling_diff.psd"})
        self.assertEqual(result["mapTexture"], 0)
        self.assertEqual([(l["channel"], l["texture"]) for l in result["layers"]],
                         [(0, 1), (1, 2), (3, 3)])
        self.assertEqual(len(added), 4)

    def test_missing_layer_is_left_out_so_its_channel_takes_no_weight(self):
        result, _added = self._bind({"maps/ground_splat.tga", "maps/brown_dirt_diff.psd"})
        self.assertEqual([l["channel"] for l in result["layers"]], [0])

    def test_missing_splat_map_keeps_the_plain_diffuse(self):
        result, added = self._bind({"maps/brown_dirt_diff.psd"})
        self.assertIsNone(result)
        self.assertEqual(added, [])

    def test_layer_normal_map_is_bound_and_mix_normal_kept(self):
        added = []

        def loader(raw, _cfg):
            return b"png:" + raw.encode() if raw.startswith("maps/") else b""

        def add_texture(png):
            added.append(png)
            return len(added) - 1

        text = (HIPPODROME.replace(
            "<cModelSplatDiffTexR>maps/brown_dirt_diff.psd</cModelSplatDiffTexR>",
            "<cModelSplatDiffTexR>maps/brown_dirt_diff.psd</cModelSplatDiffTexR>"
            "<cModelSplatNormalTexR>maps/brown_dirt_norm.psd</cModelSplatNormalTexR>")
            + "<cSplatMixNormal>1</cSplatMixNormal>")
        result = splat_textures(cfg_text.splat_record(text), loader, "data/x.cfg",
                                add_texture, {})
        self.assertTrue(result["mixNormal"])
        layer0 = next(l for l in result["layers"] if l["channel"] == 0)
        self.assertIn("normalTexture", layer0)
        self.assertEqual(added[layer0["normalTexture"]],
                         b"png:maps/brown_dirt_norm.psd")


class SplatPackageTests(unittest.TestCase):
    def test_package_merge_rebases_splat_texture_indices(self):
        material = {"extras": {"annoRda": {"splat": {
            "mapTexture": 0, "layers": [{"channel": 0, "texture": 1, "tiling": 0.1}]}}}}
        rebased = package_glb._rebase_material(material, 10)
        splat = rebased["extras"]["annoRda"]["splat"]
        self.assertEqual((splat["mapTexture"], splat["layers"][0]["texture"]), (10, 11))
        self.assertEqual(material["extras"]["annoRda"]["splat"]["mapTexture"], 0)

    def test_package_merge_rebases_splat_normal_texture_indices(self):
        material = {"extras": {"annoRda": {"splat": {
            "mapTexture": 0,
            "layers": [{"channel": 0, "texture": 1, "normalTexture": 2,
                        "tiling": 0.1}]}}}}
        rebased = package_glb._rebase_material(material, 10)
        layer = rebased["extras"]["annoRda"]["splat"]["layers"][0]
        self.assertEqual((layer["texture"], layer["normalTexture"]), (11, 12))
        self.assertEqual(material["extras"]["annoRda"]["splat"]["layers"][0]
                         ["normalTexture"], 2)


class SplatSurfaceTests(unittest.TestCase):
    @staticmethod
    def _surface(extra, maps):
        document = {"materials": [{"pbrMetallicRoughness": {},
                                   "extras": {"annoRda": extra}}]}
        return GlbModel._material_surfaces(document, maps)[0]

    def test_loaded_layers_enable_their_channels(self):
        extra = {"splat": {"mapTexture": 0, "worldTiling": True, "mixAlbedo": True,
                           "layers": [{"channel": 0, "texture": 1, "tiling": 0.1},
                                      {"channel": 3, "texture": 2, "tiling": 0.4}]}}
        maps = {"splat_map": {0: object()}, "splat_r": {0: object()}, "splat_a": {0: object()}}
        surface = self._surface(extra, maps)
        self.assertEqual(surface["has_splat"], 1)
        self.assertEqual(surface["splat_enabled"], (1.0, 0.0, 0.0, 1.0))
        self.assertEqual(surface["splat_tiling"], (0.1, 1.0, 1.0, 0.4))
        self.assertEqual((surface["splat_world"], surface["splat_mix"]), (1, 1))

    def test_without_the_splat_map_image_the_ground_is_plain(self):
        extra = {"splat": {"mapTexture": 0, "layers": [{"channel": 0, "texture": 1}]}}
        self.assertNotIn("has_splat", self._surface(extra, {"splat_r": {0: object()}}))

    def test_layer_normals_and_mix_normal_reach_the_surface(self):
        extra = {"splat": {
            "mapTexture": 0, "worldTiling": True, "mixNormal": True,
            "layers": [{"channel": 0, "texture": 1, "normalTexture": 3, "tiling": 0.1},
                       {"channel": 1, "texture": 2, "normalTexture": 4, "tiling": 0.2}]}}
        maps = {"splat_map": {0: object()}, "splat_r": {0: object()},
                "splat_g": {0: object()}, "splat_n_r": {0: object()},
                "splat_n_g": {0: object()}}
        surface = self._surface(extra, maps)
        self.assertEqual(surface["splat_normal_enabled"], (1.0, 1.0, 0.0, 0.0))
        self.assertEqual(surface["splat_mix_normal"], 1)


class MultiDyeSurfaceTests(unittest.TestCase):
    def test_raw_palette_colours_and_channel_count_reach_the_renderer(self):
        document = {"materials": [{"pbrMetallicRoughness": {}, "extras": {"annoRda": {
            "multiDyeColors": [[0.88, 0.56, 0.54], [0.54, 0.36, 0.19], [0.1, 0.1, 0.1]]}}}]}
        surface = GlbModel._material_surfaces(document, {"dye": {0: object()}})[0]
        self.assertEqual(surface["has_dye"], 2)
        self.assertEqual(surface["dye_channels"], 2)  # the engine has no third channel
        self.assertEqual((surface["dye"], surface["dye2"]),
                         ((0.88, 0.56, 0.54), (0.54, 0.36, 0.19)))

    def test_channel_count_never_exceeds_the_engines_two(self):
        self.assertEqual(cfg_text._channel_count("3"), 2)


class ShaderSourceTests(unittest.TestCase):
    """The GLSL mirrors model_common.fxh; guard the formulas against drift."""

    def test_splat_uniforms_are_declared_and_listed(self):
        for name in ("u_has_splat", "u_splat_map", "u_splat_r", "u_splat_a",
                     "u_splat_n_r", "u_splat_n_a", "u_splat_normal_enabled",
                     "u_splat_mix_normal",
                     "u_splat_enabled", "u_splat_tiling", "u_splat_world", "u_splat_mix",
                     "u_dye_channels"):
            self.assertIn(name, gl_viewer._MAIN_UNIFORMS)
            self.assertRegex(gl_viewer._FRAGMENT_SHADER, r"uniform \w+ " + name + ";")

    def test_splat_normals_follow_get_splat_map_shading(self):
        source = gl_viewer._FRAGMENT_SHADER
        for text in (
                "n_acc += n * weights.r; g_acc += nr.a * weights.r;",
                "splat_normal_ts.y = -splat_normal_ts.y;",
                "splat_normal_ts = vec3(dot(sn_ws, tbn[0]),",
                "normal_ts = normalize(vec3(splat_normal_ts.xy + normal_ts.xy,",
                "gloss = splat_gloss;"):
            self.assertIn(text, source)

    def test_splat_tint_uses_the_linear_diffuse(self):
        self.assertIn("splat_albedo * (2.0 * albedo.r)", gl_viewer._FRAGMENT_SHADER)
        self.assertIn("pow(weights, 8.0 * sharpness)", gl_viewer._FRAGMENT_SHADER)

    def test_multi_dye_multiplies_the_linear_albedo_by_the_raw_palette(self):
        self.assertIn("vec3 dye_tint = mix(vec3(1.0), palette, coverage);",
                      gl_viewer._FRAGMENT_SHADER)
        self.assertIn("albedo *= dye_tint;", gl_viewer._FRAGMENT_SHADER)
        self.assertIn("glow_color *= dye_tint;", gl_viewer._FRAGMENT_SHADER)
        self.assertNotIn("u_dye3", gl_viewer._FRAGMENT_SHADER)


class SpaceInNameTests(unittest.TestCase):
    def _archive(self, *paths):
        return GameArchive({p: ("base.rda", p) for p in paths}, game_source=lambda: "117")

    def test_space_becomes_underscore(self):
        archive = self._archive("data/maps/red_mud_diff_0.dds")
        self.assertEqual(archive.pick_ref("data/maps/red mud_diff.psd", "psd"),
                         "data/maps/red_mud_diff_0.dds")

    def test_space_beside_an_underscore_is_dropped(self):
        archive = self._archive("data/maps/egypt_material_49_statue_06_diff_0.dds")
        self.assertEqual(archive.pick_ref("data/maps/egypt_material _49_statue_06_diff.tga", "tga"),
                         "data/maps/egypt_material_49_statue_06_diff_0.dds")

    def test_space_in_a_folder_name_does_not_recurse(self):
        archive = self._archive("data/maps/grass_02_norm_0.dds")
        target = "data/cdlc12/test_data/dummy/laura/cdlc12_for data/maps/grass_02_norm.psd"
        picked = archive.pick_ref(target, "psd")  # was RecursionError
        self.assertIn(picked, ("", "data/maps/grass_02_norm_0.dds"))

    def test_the_pick_is_reported_with_its_rule(self):
        archive = self._archive("data/maps/red_mud_diff_0.dds")
        _picked, reason = archive.pick_ref("data/maps/red mud_diff.psd", "psd",
                                           with_confidence=True)
        self.assertEqual(reason, "space in source name")


class SiblingCultureTests(unittest.TestCase):
    FORUM = "data/base/graphics/roman_celtic/buildings/public/forum/maps/trims_diff.tga"
    SHIPPED = "data/base/graphics/roman/buildings/public/forum/maps/trims_diff_0.dds"

    @staticmethod
    def _archive(*paths, game="117"):
        return GameArchive({p: ("base.rda", p) for p in paths}, game_source=lambda: game)

    def test_mixed_culture_reference_uses_the_parent_culture_folder(self):
        picked, reason = self._archive(self.SHIPPED).pick_ref(
            self.FORUM, "tga", with_confidence=True)
        self.assertEqual((picked, reason), (self.SHIPPED, "sibling culture folder"))

    def test_two_cultures_shipping_it_is_not_guessed_by_culture(self):
        celtic = self.SHIPPED.replace("/roman/", "/celtic/")
        _picked, reason = self._archive(self.SHIPPED, celtic).pick_ref(
            self.FORUM, "tga", with_confidence=True)
        self.assertNotEqual(reason, "sibling culture folder")

    def test_1800_never_swaps_culture_folders(self):
        _picked, reason = self._archive(self.SHIPPED, game="1800").pick_ref(
            self.FORUM, "tga", with_confidence=True)
        self.assertNotEqual(reason, "sibling culture folder")


if __name__ == "__main__":
    unittest.main()
