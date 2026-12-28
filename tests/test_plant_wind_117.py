"""Anno 117 vegetation wind in the viewer (app/plant_wind_117.py).

117 sways ShaderID 21-23 materials (model_grass/plant/tree.fx) with
functions_wind.fxh ComputeWind (:214) and river plants with
functions_vegetation.fxh ComputeRiverMovement (:68), then keeps 70 % of the
sway (model_common.fxh:283 wildfire lerp). The CPU reference transcribes those
lines; the GL tests compile the viewer's GLSL and read the moved vertices back.
"""
import io
import math
import os
import random
import struct
import sys
import unittest
from types import SimpleNamespace

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402

import gl_viewer  # noqa: E402
import plant_wind_117 as w117  # noqa: E402
import plant_wind_1800 as wind  # noqa: E402
import test_plant_wind_1800 as base  # noqa: E402

AMBIENT = (w117.WIND_DIRECTION, shipped_fixtures.WIND_STRENGTH)
ACACIA = {   # acacia_01.cfg Wind [ModelPlant], cdlc02
    "cWindRipplesMode": "3", "cGlobalWindHeightExponent": "1.5",
    "cGlobalWindMoveDistance": "0.2", "cGlobalWindFrequency": "0.2",
    "cGlobalWindDirectionalAdherence": "0.5", "cBranchWindMoveDistance": "0.03",
    "cLeafRipplesFrequency": "1", "cLeafRipplesMoveDistance": "0.2",
    "ENABLE_RIVER_PLANT": "0", "cMoveFrequency": "5", "cMoveAmount": "0.4",
    "VERTEX_COLORED_TERRAIN_ADAPTION": "0", "VERTEX_COLORED_LOCAL_PIVOTS": "0"}


def f32(value):
    return struct.unpack("f", struct.pack("f", value))[0]


def tree(**changes):
    return settings_of(23, {**ACACIA, **changes})


def settings_of(shader_id, fields):
    """Settings of a CFG material: authored *fields* over the shipped defaults."""
    return w117.material_settings("117", shader_id, shipped_fixtures.plant_record_117(**fields))


class Settings(unittest.TestCase):
    def test_shader_ids_and_game_gate(self):
        self.assertEqual(settings_of(21, {})["effect"], "grass")
        self.assertEqual(settings_of(22, {})["effect"], "plant")
        self.assertEqual(settings_of(23, {})["effect"], "tree")
        self.assertIsNone(w117.material_settings("117", 7, {}))       # water
        self.assertIsNone(w117.material_settings("1800", 22, {}))     # 1800 ids differ
        self.assertIsNone(w117.material_settings("117", None, {}))

    def test_authored_values_and_defaults(self):
        settings = tree()
        self.assertEqual((settings["heightExponent"], settings["branchDistance"],
                          settings["rippleFrequency"]), (1.5, 0.03, 1.0))
        # No Wind block: the ModelPlant .fxm declaration defaults.
        bare = settings_of(22, {})
        self.assertEqual([bare[key] for key in ("heightExponent", "moveDistance", "frequency",
                                                "adherence", "branchDistance",
                                                "rippleFrequency", "rippleDistance")],
                         [1.5, 0.2, 0.2, 0.5, 0.03, 1.0, 0.2])
        # Trees never author cWindColorBoost: ModelCommon declares 3.0.
        self.assertEqual(settings["colorBoost"], 3.0)
        self.assertEqual(tree(cWindColorBoost="2")["colorBoost"], 2.0)
        # Without the shipped schema nothing is typed in: no wind.
        self.assertIsNone(w117.material_settings("117", 22, {}))

    def test_leaf_mask_and_river_flags(self):
        # model_base.fxh:35: MODEL_TREE_SHADER reads the trunk/leaf mask on
        # every tree; plants and grass only with a vertex-colour flag (:29, :35).
        self.assertTrue(tree()["leafMaskFromColor"])
        plant = lambda **flags: settings_of(22, flags)
        self.assertFalse(plant()["leafMaskFromColor"])
        self.assertFalse(settings_of(21, {})["leafMaskFromColor"])
        for flag in ("VERTEX_COLORED_LOCAL_PIVOTS", "VERTEX_COLORED_TERRAIN_ADAPTION",
                     "ENABLE_CAM_DEPEND_ALPHA", "PLANT_VERTEX_AO_ENABLED",
                     "MATERIAL_BLEND_ENABLED", "VERTEX_COLOR_WIND_RIPPLES_ENABLED"):
            self.assertTrue(plant(**{flag: "1"})["leafMaskFromColor"], flag)
            self.assertFalse(plant(**{flag: "0"})["leafMaskFromColor"], flag)
        river = tree(ENABLE_RIVER_PLANT="1", cMoveFrequency="0.36", cMoveAmount="0.03")
        self.assertTrue(river["river"])
        self.assertEqual((river["riverFrequency"], river["riverAmount"]), (0.36, 0.03))

    def test_cfg_records_carry_the_wind_block(self):
        import cfg_text
        fields = "".join(f"<{name}>{value}</{name}>\n" for name, value in ACACIA.items())
        text = ("<Materials><Config><ConfigType>MATERIAL</ConfigType>\n<Name>acacia</Name>\n"
                "<ShaderID>23</ShaderID>\n<Wind [ModelPlant]>Wind [ModelPlant]</Wind [ModelPlant]>\n"
                + fields + "</Config>\n</Materials>")
        record = cfg_text.material_records(text)[0]
        self.assertEqual(record["shader"], 23)
        self.assertEqual(record["model_plant"]["cBranchWindMoveDistance"], "0.03")
        self.assertNotIn("cWindRipplesMode", record["model_plant"])   # unused by ComputeWind


class ComputeWindReference(unittest.TestCase):
    """wind_offset against values worked by hand from functions_wind.fxh."""

    def setUp(self):
        shipped_fixtures.ambient_wind(self)

    def test_flat_textures_give_no_gust(self):
        self.assertEqual(w117.gust_strength((3.0, 1.0, -7.0), (2.0, 0.0)), 1.0)

    def test_the_pivot_vertex_stays_put(self):
        # p == trunk: the ripple and bend directions are zero and the branch
        # move is undone by the length-preserving step around the trunk.
        moved, _boost = w117.wind_offset((4.0, 0.0, -2.0), 0.0, (4.0, -2.0), 1.0, tree(), 3.3)
        for got, want in zip(moved, (4.0, 0.0, -2.0)):
            self.assertAlmostEqual(got, want, places=12)

    def test_trunk_bend_by_hand(self):
        # A vertex straight above the pivot, leaf mask 0: only the global bend.
        settings, seconds, height = tree(), 2.5, 6.0
        rest = (10.0, height, 3.0)
        adherence = settings["adherence"]
        bend = (max(0.0, height - 0.25 / adherence) * adherence) ** settings["heightExponent"]
        waves = (math.sin(2 * math.pi * settings["frequency"] * (10.0 + seconds)),
                 math.sin(2 * math.pi * settings["frequency"] * (3.0 + seconds * 0.8)))
        move = (settings["moveDistance"] * (waves[0] + waves[1] ** 2) + 0.1 / adherence) * bend
        push = min(1.0, shipped_fixtures.WIND_STRENGTH * 0.25) * move           # gust 1, wind (1, 0)
        scale = height / math.hypot(push, height)
        bent = (10.0 + push * scale, height * scale, 3.0)
        want = tuple(b * 0.7 + r * 0.3 for b, r in zip(bent, rest))
        moved, boost = w117.wind_offset(rest, height, (10.0, 3.0), 0.0, settings, seconds)
        for got, expected in zip(moved, want):
            self.assertAlmostEqual(got, expected, places=12)
        self.assertEqual(boost, 1.0)
        self.assertGreater(moved[0] - rest[0], 0.1)        # the tree leans downwind

    def test_sway_keeps_70_percent(self):
        # model_common.fxh:283 lerp(wind, rest, saturate(0 + 0.3)).
        rest = (1.0, 4.0, 0.5)
        settings = tree(cLeafRipplesMoveDistance="0")
        moved, _ = w117.wind_offset(rest, 4.0, (0.0, 0.0), 1.0, settings, 7.0)
        full = tuple((m - 0.3 * r) / 0.7 for m, r in zip(moved, rest))
        trunk = (0.0, 0.0, 0.0)
        # Branch (:178) and bend (:162) keep the distance to the trunk; the
        # leaf ripple before them is the only step that changes it.
        self.assertAlmostEqual(math.dist(full, trunk), math.dist(rest, trunk), places=9)

    def test_river_movement_by_hand(self):
        # functions_vegetation.fxh:68: flow +x, side movement along -z.
        frequency, amount, seconds, mask = 0.5, 0.04, 3.0, 1.0
        position = (2.0, 0.3, 1.0)
        offset = 2.0 * frequency
        side = (math.sin((seconds + offset) * frequency)
                + math.sin((seconds * 0.8127687481 + offset) * frequency) ** 2) * amount * mask
        self.assertEqual(w117.river_offset(position, (1.0, 0.0), mask, frequency, amount, seconds),
                         (2.0, 0.3, 1.0 - side))

    def test_tea_rand_known_values(self):
        # One TEA round (functions.fxh:1046) on 32-bit unsigned words.
        mask = 0xFFFFFFFF
        v0, v1 = 0, 0
        v0 = (v0 + ((((v1 << 4) + 0xA341316C) ^ (v1 + 0x9E3779B9) ^ ((v1 >> 5) + 0xC8013EA4)) & mask)) & mask
        v1 = (v1 + ((((v0 << 4) + 0xAD90777D) ^ (v0 + 0x9E3779B9) ^ ((v0 >> 5) + 0x7E95761E)) & mask)) & mask
        self.assertEqual(w117.tea_rand(0, 0), v1)
        self.assertEqual(w117.tea_rand(-1, 5), w117.tea_rand(0xFFFFFFFF, 5))


class VertexData(unittest.TestCase):
    def setUp(self):
        shipped_fixtures.ambient_wind(self)

    def test_corner_layout(self):
        model = SimpleNamespace(mirror_x=False, triangles=[((None,) * 3, None, 0)])
        settings = tree(VERTEX_COLORED_LOCAL_PIVOTS="1", cWindColorBoost="3")
        wind.note_triangles(model, settings=settings, triangle_start=0, corners=[0, 1, 2],
                            positions=[(0.0, 0.0, 0.0), (0.0, 5.0, 0.0), (1.0, 2.0, 0.0)],
                            attributes=[(0.0,) * 4, (1.0, 0, 0, 0), (0.25, 0, 0, 0)],
                            matrix=base.placement(7.0, -2.0, scale_y=2.0))
        floats = model.plant_wind[0]
        self.assertEqual(len(floats), 3 * wind.FLOATS_PER_CORNER)
        second = floats[16:32]
        self.assertEqual(second, (7.0, -2.0, 10.0, 1.0,             # y scaled by 2, leaf
                                  1.5, float(w117.MODE_WIND), 1.0, 3.0,
                                  0.2, 0.2, 0.5, 0.03, 1.0, 0.2, 1.0, 0.0))
        self.assertEqual(floats[32 + 3], 0.25)
        self.assertEqual(floats[32 + 14], 0.25)                      # a_wind3.z leaf mask

    def test_leaf_mask_is_one_without_vertex_colour_flags(self):
        model = SimpleNamespace(mirror_x=False, triangles=[((None,) * 3, None, 0)])
        plant = settings_of(22, {})
        wind.note_triangles(model, settings=plant, triangle_start=0, corners=[0, 1, 2],
                            positions=[(0.0, 1.0, 0.0)] * 3, attributes=[(0.2, 0, 0, 0)] * 3,
                            matrix=base.IDENTITY)
        self.assertEqual(model.plant_wind[0][3], 1.0)

    def test_tree_bark_takes_its_mask_from_the_colour(self):
        # Bark has R = 0: no ripple or branch sway, so the trunk does not twist.
        model = SimpleNamespace(mirror_x=False, triangles=[((None,) * 3, None, 0)])
        wind.note_triangles(model, settings=tree(), triangle_start=0, corners=[0, 1, 2],
                            positions=[(0.0, 1.0, 0.0)] * 3,
                            attributes=[(0.0, 0, 0, 0), (1.0, 0, 0, 0), (0.5, 0, 0, 0)],
                            matrix=base.IDENTITY)
        self.assertEqual([model.plant_wind[0][16 * c + 3] for c in range(3)], [0.0, 1.0, 0.5])

    def test_bark_base_stays_put(self):
        # Leaf mask 0 below the bend's start (height < 0.25 / adherence): rest.
        settings = tree()
        rest = (1.3, 0.2, -0.4)
        moved, _ = w117.wind_offset(rest, 0.2, (1.0, -0.5), 0.0, settings, 3.7)
        for got, want in zip(moved, rest):
            self.assertAlmostEqual(got, want, places=12)

    def test_river_direction_follows_the_placement(self):
        # Rotated 90 degrees about y: local +x points to world -z.
        matrix = list(base.IDENTITY)
        matrix[0], matrix[2], matrix[8], matrix[10] = 0.0, -1.0, 1.0, 0.0
        model = SimpleNamespace(mirror_x=False, triangles=[((None,) * 3, None, 0)])
        wind.note_triangles(model, settings=tree(ENABLE_RIVER_PLANT="1"), triangle_start=0,
                            corners=[0, 1, 2], positions=[(0.3, 0.4, 0.0)] * 3,
                            attributes=None, matrix=matrix)
        floats = model.plant_wind[0][:16]
        self.assertEqual(floats[:3], (0.0, -1.0, 0.5))                # length(posOS) = 0.5
        self.assertEqual(floats[5], float(w117.MODE_RIVER))
        self.assertEqual(floats[8:10], (5.0, 0.4))

    def test_river_direction_under_the_package_mirror(self):
        # Packages draw under the Anno1800MirrorX root S: the viewer matrix is
        # S M. A game placement M rotated so +x points to (0.6, 0.8) must flow
        # along (0.6, 0.8) after the mirror is undone (the game's own axis).
        game_x_axis = (0.6, 0.0, 0.8)
        matrix = list(base.IDENTITY)
        matrix[0], matrix[1], matrix[2] = -game_x_axis[0], game_x_axis[1], game_x_axis[2]
        matrix[8], matrix[10] = 0.8, -0.6
        model = SimpleNamespace(mirror_x=True, triangles=[((None,) * 3, None, 0)])
        wind.note_triangles(model, settings=tree(ENABLE_RIVER_PLANT="1"), triangle_start=0,
                            corners=[0, 1, 2], positions=[(0.3, 0.4, 0.0)] * 3,
                            attributes=None, matrix=matrix)
        floats = model.plant_wind[0]
        self.assertAlmostEqual(floats[0], 0.6)
        self.assertAlmostEqual(floats[1], 0.8)
        self.assertEqual(floats[6], -1.0)

    def test_model_wind_picks_the_game(self):
        plants_117 = SimpleNamespace(material_info={0: {"plant_wind": {"game": "117"}}})
        plants_1800 = SimpleNamespace(material_info={0: {"plant_wind": {"effect": "plant"}}})
        self.assertEqual(wind.model_wind(plants_117), AMBIENT)
        self.assertEqual(wind.model_wind(plants_1800), (wind.WIND_DIRECTION, shipped_fixtures.WIND_STRENGTH))


class Materials(unittest.TestCase):
    def patched(self, shader, model_plant, loader=None):
        import tempfile, glb_io, glb_materials
        record = {"name": "acacia", "shader": shader, "enabled": "1", "diffuse": "",
                  "color": (0.8, 0.9, 1.0), "cutout": False, "vertex_format": "",
                  "texture_references": (), "model_plant": model_plant}
        doc = {"asset": {"version": "2.0"}, "buffers": [{"byteLength": 0}],
               "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "material": 0}]}],
               "materials": [{"pbrMetallicRoughness": {}}]}
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "m.glb")
            glb_io.write_glb_file(path, doc, b"")
            glb_materials.patch_glb_materials(path, [record], model_path="m.rdm",
                                              cfg_path="m.cfg", game="117",
                                              texture_loader=loader)
            return glb_io.read_glb_file(path).doc["materials"][0]

    def test_tree_material_gets_wind_and_engine_maps(self):
        from PIL import Image
        stream = io.BytesIO()
        Image.new("RGBA", (4, 4), (128, 128, 128, 255)).save(stream, "PNG")
        loaded = []

        def loader(raw, cfg):
            loaded.append(raw)
            return stream.getvalue()

        material = self.patched(23, shipped_fixtures.plant_record_117(**ACACIA), loader)
        record = material["extras"]["annoRda"]["plantWind"]
        self.assertEqual((record["game"], record["effect"]), ("117", "tree"))
        self.assertIsInstance(record["noiseTexture"], int)
        self.assertIsInstance(record["gustTexture"], int)
        self.assertIn(w117.GUST_TEXTURE, loaded)
        self.assertIn("data/base/graphics/engine/noise/noise01_0.dds", loaded)
        # model_common.fxh:731 keeps cDiffuseColor on every 117 plant.
        factor = material["pbrMetallicRoughness"]["baseColorFactor"]
        self.assertEqual([round(v, 6) for v in factor[:3]], [0.8, 0.9, 1.0])

    def test_other_shaders_get_no_wind(self):
        material = self.patched(1, ACACIA)
        self.assertNotIn("plantWind", material.get("extras", {}).get("annoRda", {}))

    def test_package_merge_rebases_the_gust_map(self):
        import package_glb
        material = {"extras": {"annoRda": {"plantWind": {"noiseTexture": 1, "gustTexture": 2}}}}
        extra = package_glb._rebase_material(material, 10)["extras"]["annoRda"]
        self.assertEqual(extra["plantWind"], {"noiseTexture": 11, "gustTexture": 12})

    def test_cached_glbs_follow_this_module(self):
        import anno_asset_browser
        self.assertIn("plant_wind_117.py", anno_asset_browser.CONVERSION_MODULES)


def _gust_rows(size=16):
    """A smooth wrapping stand-in for cWindTex (R channel)."""
    rows = []
    for y in range(size):
        rows.append([tuple(int(round(127.5 + 120 * math.sin(2 * math.pi * (x + 2 * y) / size
                                                              + c))) for c in range(4))
                     for x in range(size)])
    return rows, (size, size, [[tuple(c / 255.0 for c in t) for t in row] for row in rows])


class GLReadback(unittest.TestCase):
    """The viewer's GLSL moves 117 vertices as the CPU reference does."""

    def setUp(self):
        shipped_fixtures.ambient_wind(self)

    @classmethod
    def setUpClass(cls):
        cls.root, cls.renderer = base.gl_host()

    @classmethod
    def tearDownClass(cls):
        cls.renderer.destroy()
        cls.root.destroy()

    def read(self, corners, seconds, w="g_wind_boost", textures=False, nearest=True):
        noise_rows = gust_rows = None
        if textures:
            noise_rows, _ = base._noise_texture()
            gust_rows, _ = _gust_rows()
        return base.gl_readback(self, self.renderer, corners, seconds, noise_rows,
                                gl_viewer.GL_NEAREST if nearest else gl_viewer.GL_LINEAR,
                                w=w, gust_rows=gust_rows, ambient=AMBIENT)

    def test_tea_rand_matches(self):
        pairs = [(0, 0), (1234, -5678), (-1, 1), (8000000, 3), (-4567890, 765432)]
        corners = [((0.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0,) * 4, (0.0,) * 4, (1.0,) * 4,
                    (0.0, 0.0, float(a), float(b))) for a, b in pairs]
        got = self.read(corners, 0.0,
                        w="float(wind117_tea(uint(int(a_wind3.z)), uint(int(a_wind3.w))))")
        for (a, b), value in zip(pairs, got):
            self.assertEqual(value[3], f32(float(w117.tea_rand(a, b))), (a, b))

    def corners(self, rng, settings, count=24, mirror=1.0):
        result = []
        for _ in range(count):
            centre = (round(rng.uniform(-30, 30), 2), round(rng.uniform(-30, 30), 2))
            local = (rng.uniform(-3, 3), rng.uniform(0, 9), rng.uniform(-3, 3))
            game = tuple(f32(v) for v in (centre[0] + local[0], local[1], centre[1] + local[2]))
            leaf = f32(rng.random())
            floats = w117.corner_floats(settings, centre=centre, scale_y=1.0,
                                        position=local, color_r=leaf,
                                        river_direction=(0.6, 0.8), mirror=mirror)
            floats = tuple(f32(v) for v in floats)
            viewer = (game[0] * mirror,) + game[1:]
            result.append((viewer, (0.0, 1.0, 0.0), floats[0:4], floats[4:8], floats[8:12],
                           floats[12:16], game))
        return result

    def expected(self, corner, settings, seconds, noise=None, gust=None):
        _viewer, _n, wind0, wind1, wind2, _wind3, game = corner
        mirror = wind1[2]
        if settings.get("river"):
            moved = w117.river_offset(game, wind0[:2], wind0[2], wind2[0], wind2[1], seconds)
            boost = 1.0
        else:
            moved, boost = w117.wind_offset(game, wind0[2], wind0[:2], wind0[3], settings,
                                            seconds, noise, gust, wind.sample_nearest)
        return (moved[0] * mirror, moved[1], moved[2], boost)

    def compare(self, settings, seconds, tolerance, textures=False, mirror=1.0):
        rng = random.Random(int(seconds * 100))
        corners = self.corners(rng, settings, mirror=mirror)
        got = self.read([c[:6] for c in corners], seconds, textures=textures)
        noise = base._noise_texture()[1] if textures else None
        gust = _gust_rows()[1] if textures else None
        worst = moved = 0.0
        for corner, value in zip(corners, got):
            want = self.expected(corner, settings, seconds, noise, gust)
            worst = max(worst, max(abs(a - b) for a, b in zip(want, value)))
            moved = max(moved, max(abs(a - b) for a, b in zip(want[:3], corner[0])))
        self.assertLess(worst, tolerance, f"GL vs CPU {worst}")
        self.assertGreater(moved, 1e-2, "the reference must actually move vertices")
        return worst

    def test_wind_matches_reference_without_ripples(self):
        settings = tree(cLeafRipplesMoveDistance="0", VERTEX_COLORED_LOCAL_PIVOTS="1")
        for seconds in (0.7, 5.5, 31.25):
            self.compare(settings, seconds, 2e-4)

    def test_mirrored_packages(self):
        # Every package (117 too) draws under the Anno1800MirrorX root.
        self.compare(tree(cLeafRipplesMoveDistance="0"), 6.1, 2e-4, mirror=-1.0)
        self.compare(tree(ENABLE_RIVER_PLANT="1", cMoveAmount="0.04"), 2.2, 2e-4, mirror=-1.0)

    def test_wind_with_gust_textures(self):
        settings = tree(cLeafRipplesMoveDistance="0", cWindColorBoost="3",
                        cBranchWindMoveDistance="0.2")
        for seconds in (1.1, 9.4):
            self.compare(settings, seconds, 2e-4, textures=True)

    def test_wind_with_leaf_ripples(self):
        # The ripple phase is TeaRand / 10000 + t, up to ~4e5: float32 sin
        # there is the game's GPU behaviour, not the formula, so the bound is
        # the ripple amplitude (0.01 * 0.2 m, twice).
        self.compare(tree(), 4.2, 2 * 0.01 * 0.2 + 2e-4)

    def test_river_matches_reference(self):
        settings = tree(ENABLE_RIVER_PLANT="1", cMoveFrequency="1.16", cMoveAmount="0.04")
        for seconds in (0.3, 8.8):
            self.compare(settings, seconds, 2e-4)

    def test_117_modes_leave_the_diffuse_colour_alone(self):
        corners = [((0.0, 1.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0, 0.0),
                    (1.0, float(mode), 1.0, 0.0), (0.2, 0.2, 0.2, 0.0)) for mode in (4, 5)]
        for value in self.read(corners, 1.0, w="v_wind_tint.a + v_wind_tint.r"):
            self.assertEqual(value[3], 2.0)

    def test_c4b_leaf_mask_and_alpha_reach_the_fragment_varyings(self):
        # a_wind3.z = effective C4b R leaf mask, a_wind3.w = raw C4b A
        # (plant vertex AO / blend / ripple weight).
        corners = [
            ((0.0, 1.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0, 0.0),
             (1.0, float(w117.MODE_WIND), 1.0, 0.0), (0.2, 0.2, 0.2, 0.0),
             (0.0, 0.0, 0.25, 0.6)),
            ((0.0, 1.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0, 0.0),
             (1.0, float(w117.MODE_RIVER), 1.0, 0.0), (0.2, 0.2, 0.2, 0.0),
             (0.0, 0.0, 1.0, 0.0)),
        ]
        got = self.read(corners, 0.0, w="v_color_leaf + 10.0 * v_color_alpha")
        self.assertAlmostEqual(got[0][3], 6.25, places=5)
        self.assertAlmostEqual(got[1][3], 1.0, places=5)

    def test_leaf_mask_defaults_to_one_without_vertex_colours(self):
        # A tree/plant without the C4b attribute still has leafMask 1.0
        # (corner_floats), so cam-dep alpha and wind see the same mask.
        settings = tree(ENABLE_CAM_DEPEND_ALPHA="1")
        floats = w117.corner_floats(
            settings, centre=(0.0, 0.0), scale_y=1.0, position=(1.0, 2.0, 3.0),
            color_r=None, river_direction=(1.0, 0.0), mirror=1.0, color_a=0.4)
        self.assertEqual((floats[3], floats[14], floats[15]), (1.0, 1.0, 0.4))


if __name__ == "__main__":
    unittest.main()
