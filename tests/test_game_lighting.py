import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402
import game_lighting as gl  # noqa: E402

_clean = gl._clean
EGYPT_117 = "data/base/config/engine/ambientsettings/amb_egypt_01.xml"
PATH_1800 = "data/config/engine/ambientsettings/local/some_ambient.xml"

DOC_117 = """<AmbientArea><Name>amb_egypt_01</><Info><LightColor><x>4.197</><y>3.597429</><z>3.197714</></>
<MaxSunElevation>0.644444</><CamYRotOffset2>0</><AmbientLightFactor>1</><GroundColorAmbient><x>0.2</><y>0.2</><z>0.2</></>
<PhysicalAtmosphere><RayleighScattering><x>0.058</><y>0.135</><z>0.331</></></></>
<SunAO>0.099</><SpecOcclusionIntensity>1</><AOIntensity>0.9</>
<Exposure>0.28</><ToneMappingMaxLinear>0.7</><ToneMappingWhite>1.7</></>"""
LOCAL_1800 = """<AmbientArea><Info><GlobalName>Moderate_Global_03</><Time>0.5</>
<DiffuseVariance><r>1</><g>1</><b>1</><a>1</></><AmbientVariance><r>1</><g>1</><b>1</><a>1</></>
<LightDirection><x>-0.328436</><y>-0.629321</><z>0.704333</></></>
<SunAO>0.099</><SpecOcclusionIntensity>1</><AOIntensity>1</>
<Exposure>0.63</><ToneMappingMaxLinear>0.8</><ToneMappingWhite>1.3</></>"""
GLOBAL_1800 = """<GlobalAmbientInfo><AmbientGraph><size>2</><array><i><t>0</><c.r>0.5</><c.g>0.5</><c.b>0.5</><c.a>1</></>
<i><t>1</><c.r>0.5</><c.g>0.5</><c.b>0.5</><c.a>1</></></></><DiffuseGraph><size>2</><array>
<i><t>0</><c.r>1</><c.g>1</><c.b>1</><c.a>1</></><i><t>1</><c.r>1</><c.g>1</><c.b>1</><c.a>3</></></></></>"""


class GameLightingTests(unittest.TestCase):
    def setUp(self):
        shipped_fixtures.install_sources(self)

    def test_games_read_their_own_documents(self):
        self.assertEqual(gl.ambient_path("117", "amb_egypt_01"), EGYPT_117)
        self.assertEqual(gl.ambient_path("1800", "colony_02"),
                         "data/config/engine/ambientsettings/local/colony_02.xml")
        self.assertEqual(gl.ambient_path("1800", ""), "")
        self.assertEqual(gl.ambient_path("2070", "colony_02"), "")
        self.assertIsNone(gl.load("1800", lambda path: self.fail(path), ""))

    def test_117_without_a_bake_uses_light_colour_and_exposure(self):
        light = gl.lighting_117(_clean(DOC_117), "portrait_light_.xml")
        self.assertEqual(light["model"], 1)
        self.assertAlmostEqual(light["sun_col"][0], 4.197)
        self.assertAlmostEqual(light["exposure"], 0.28)
        self.assertEqual(light["ground"], (0.2, 0.2, 0.2))
        self.assertNotIn("sh", light)

    def test_117_sun_height_is_the_asin_of_max_sun_elevation(self):
        # MaxSunElevation is a sine (Anno117.exe 0x1422AF8F0): 40.1 deg.
        light = gl.lighting_117(_clean(DOC_117), "portrait_light_.xml")
        self.assertAlmostEqual(light["sun_dir"][1], 0.644444, places=5)
        self.assertAlmostEqual(sum(c * c for c in light["sun_dir"]), 1.0, places=5)

    def test_117_sun_azimuth_is_the_day_path_turn(self):
        # sky.rs DayPath at noon: azimuth = pi + CamYRotOffset2 + 3*pi/4.
        import math
        text = _clean(DOC_117)
        sun = gl.sun_direction_117(text)
        cos_elev = math.cos(math.asin(0.644444))
        self.assertAlmostEqual(sun[0], cos_elev * math.cos(7 * math.pi / 4), 5)
        self.assertAlmostEqual(sun[2], cos_elev * math.sin(7 * math.pi / 4), 5)
        # Shipped Roman preset: CamYRotOffset2 -2.443461.
        roman = gl.sun_direction_117(
            "<MaxSunElevation>0.644444</><CamYRotOffset2>-2.443461</>")
        az = math.pi - 2.443461 + 3 * math.pi / 4
        self.assertAlmostEqual(roman[0], cos_elev * math.cos(az), 5)
        self.assertAlmostEqual(roman[2], cos_elev * math.sin(az), 5)

    def test_1800_sun_path_at_noon_points_opposite_light_direction(self):
        # sky.rs Preset::sun_at at t=0.5 (noon): toward = -normalize(LightDirection).
        direction = (-0.328436, -0.629321, 0.704333)
        sun = gl.sun_direction_1800(direction, 0.5)
        for got, raw in zip(sun, direction):
            self.assertAlmostEqual(got, -raw, places=4)
        self.assertAlmostEqual(sun[1], 0.629321, places=3)
        # At a day time between 0.2 and 0.8 the sun moves along the engine's
        # quarter-turn arc and its elevation is capped at least 22.5 deg up.
        moved = gl.sun_direction_1800(direction, 0.45)
        self.assertNotAlmostEqual(moved[0], sun[0], places=3)
        self.assertGreaterEqual(moved[1], 0.382683 - 1e-4)  # sin(22.5 deg)

    def test_1800_scattering_sun_graph_feeds_the_water_highlight(self):
        docs = {**shipped_fixtures.SOURCES["1800"], PATH_1800: LOCAL_1800,
                gl.AMBIENT_1800_GLOBAL_DIR + "moderate_global_03.xml":
                    GLOBAL_1800 + "<SunColorGraph><size>2</><array>"
                    "<i><t>0</><c.r>0.5</><c.g>0.5</><c.b>0.5</><c.a>1</></>"
                    "<i><t>1</><c.r>1</><c.g>0.5</><c.b>0.25</><c.a>1</></>"
                    "</array></SunColorGraph>"}
        light = gl.load("1800", lambda p: docs.get(p, ""), PATH_1800)
        self.assertAlmostEqual(light["scattering_sun"][0], 0.75 ** 2.2, places=4)
        self.assertAlmostEqual(light["scattering_sun"][1], 0.5 ** 2.2, places=4)
        self.assertAlmostEqual(light["scattering_sun"][2], 0.375 ** 2.2, places=4)

    def test_117_regions_take_the_baked_atmosphere(self):
        # Egypt's SunStrength 50.7 makes its sun about 3.6x LightColor.
        light = gl.load("117", lambda p: DOC_117 if p == EGYPT_117 else "", EGYPT_117)
        self.assertGreater(light["sun_col"][0], 10.0)
        self.assertEqual(len(light["sh"]), 9)
        self.assertEqual(len(light["env"]), 3)
        self.assertAlmostEqual(light["sun_ao"], 0.099)
        self.assertAlmostEqual(light["ao_intensity"], 0.9)

    def test_env_terms_pass_through_up_horizon_and_down(self):
        up, horizon, down = (1.0, 0.8, 0.6), (0.5, 0.5, 0.5), (0.1, 0.2, 0.3)
        c0, c1, c6 = gl.env_from_hemisphere(up, horizon, down)
        for y, want in ((1.0, up), (0.0, horizon), (-1.0, down)):
            got = tuple(c0[k] + c1[k] * y + c6[k] * (3 * y * y - 1) for k in range(3))
            for g, w in zip(got, want):
                self.assertAlmostEqual(g, w)

    def test_1800_without_its_cubes_uses_the_engine_constant(self):
        docs = {**shipped_fixtures.SOURCES["1800"], PATH_1800: LOCAL_1800,
                gl.AMBIENT_1800_GLOBAL_DIR + "moderate_global_03.xml": GLOBAL_1800}
        light = gl.load("1800", lambda p: docs.get(p, ""), PATH_1800, read_bytes=lambda p: None)
        ambient = 0.5 ** 2.2
        self.assertAlmostEqual(light["sh"][0][0], ambient * 0.30, places=5)
        self.assertEqual(light["sky_source"], "EnvIrradiance constant")

    def test_cube_faces_of_an_rgba16f_dds(self):
        import struct
        header = bytearray(128)
        header[:4] = b"DDS "
        struct.pack_into("<3I", header, 12, 1, 1, 0)
        struct.pack_into("<I", header, 28, 1)
        struct.pack_into("<I", header, 84, 113)
        faces = b"".join(struct.pack("<4e", i / 10, 0.5, 1.0, 1.0) for i in range(6))
        got = gl.cube_faces_rgba16f(bytes(header) + faces)
        self.assertAlmostEqual(got[2][0], 0.2, places=3)
        self.assertEqual(len(got), 6)

    def test_1800_evaluates_graph_rgb_times_a_with_gamma(self):
        docs = {**shipped_fixtures.SOURCES["1800"], PATH_1800: LOCAL_1800,
                gl.AMBIENT_1800_GLOBAL_DIR + "moderate_global_03.xml": GLOBAL_1800}
        light = gl.load("1800", lambda p: docs.get(p, ""), PATH_1800)
        self.assertEqual(light["model"], 2)
        self.assertAlmostEqual(light["sun_col"][0], 2.0 ** 2.2, places=4)  # (1 * 2) ^ 2.2 at t = 0.5
        self.assertAlmostEqual(light["sky"][0], 0.5 ** 2.2, places=4)
        self.assertAlmostEqual(light["tm_max_linear"], 0.8)
        self.assertAlmostEqual(light["sun_dir"][1], 0.629321, places=3)


if __name__ == "__main__":
    unittest.main()
