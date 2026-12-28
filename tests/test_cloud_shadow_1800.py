"""Anno 1800's cloud shadows: numbers, drift, light, and that 117 has none."""
import pathlib
import sys
import types
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "app"))

import cloud_shadow_1800 as clouds  # noqa: E402
import game_lighting  # noqa: E402
import gl_cloud_shadow_1800  # noqa: E402
import gl_viewer  # noqa: E402
import mesh_viewer  # noqa: E402
import shader_sources  # noqa: E402

# The shipped text with other numbers, so none can come from the app.
SHADER = """
float CalculateCloudShadowNoise(in float3 positionWS)
{
	float cloudShadowNoise  = SAMPLETEXTURE2D_LOD(cCloudTex, cLinearWrapSampler, positionWS.xz * 0.5  * cCloudShadows.x - cCloudShadowsDeltas.xy, 0).a * 0.25;
		  cloudShadowNoise += SAMPLETEXTURE2D_LOD(cCloudTex, cLinearWrapSampler, positionWS.xz * 0.125 * cCloudShadows.x - cCloudShadowsDeltas.zw, 0).a * 0.75;
	return cloudShadowNoise;
}
float CalculateCloudShadow(in float cloudShadowNoise, float invert)
{
	return saturate(AbsPow(invert - saturate(lerp(1.0, cloudShadowNoise, 2.0 * cCloudShadows.z)), (3.0 + cInvertCloudShadows) * cCloudShadows.w));
}
float CalculateInverseCloudShadowFac(in float cloudShadowNoise)
{
	return 1.0 + CalculateCloudShadow(cloudShadowNoise, cInvertCloudShadows) * (1.0 - cInvertCloudShadows) * (4.0 + cCloudShadows.w);
}
"""
PARAMS = (2.0, 3.0, 0.5, 0.25)      # scale, speed, density, intensity


class Exe:
    """An exe whose numbers are the last byte of the instruction's address."""
    missing = None

    def rip_float(self, address, _form, name):
        return None if name == self.missing else 1.0 if name.startswith("cInv") else address & 0xFF

    def zeroed(self, _address, _form, name):
        return None if name == self.missing else 0

    def wide_string(self, _address, name):
        return None if name == self.missing else "picture.dds"


def rules(text=SHADER, missing=None):
    exe = Exe()
    exe.missing = missing
    shader_sources._CACHE.clear()
    return clouds.load_rules(lambda _path: text, exe)


class RuleTests(unittest.TestCase):
    def test_numbers_come_from_the_shader_and_the_exe(self):
        found = rules()
        self.assertEqual((found.scales, found.weights), ((0.5, 0.125), (0.25, 0.75)))
        self.assertEqual((found.density, found.power, found.brighter), (2.0, 3.0, 4.0))
        self.assertEqual(found.drift, (0x08, 0x26, 0x11, 0x1D))     # x, y, z, w
        self.assertEqual((found.unturned, found.turned), (1.0, 0.0))

    def test_anything_missing_means_no_clouds(self):
        self.assertIsNone(rules(SHADER.replace("AbsPow", "Other")))
        for name in ("cloud shadow picture", "CloudShadowDrift.w", "cInvertCloudShadows"):
            self.assertIsNone(rules(missing=name), name)
        self.assertIsNone(clouds.of_ambient(None, PARAMS, rules=rules()))
        self.assertIsNone(clouds.of_ambient(0.0, None, rules=rules()))


class LightTests(unittest.TestCase):
    def test_flag_0_darkens_under_clouds(self):
        found = clouds.of_ambient(0.0, PARAMS, rules=rules())
        self.assertEqual(found.form, (1.0, 1.0, 1.0, 0.0))
        self.assertEqual(clouds.sun_share(found, 0.0), (1.0, 1.0))
        self.assertEqual(clouds.sun_share(found, 0.75), (0.25, 1.0))

    def test_flag_1_brightens_and_never_darkens(self):
        found = clouds.of_ambient(1.0, PARAMS, rules=rules())
        self.assertEqual(found.form, (1.0, 0.0, 0.75, 4.25))
        self.assertEqual(clouds.sun_share(found, 0.0), (1.0, 1.0))
        self.assertEqual(clouds.sun_share(found, 1.0), (2.0, 5.25))

    def test_each_copy_drifts_with_the_wind_and_wraps(self):
        found = clouds.of_ambient(0.0, PARAMS, rules=rules())._replace(drift=(0.5, 0.25, 0.125, 1.0))
        self.assertEqual(clouds.moved(found, (0.0, 0.0)), (0.0,) * 4)
        self.assertEqual(clouds.moved(found, (0.5, 0.25)), (0.25, 0.0625, 0.0625, 0.25))
        self.assertEqual(clouds.moved(found, (3.0, 0.0)), (0.5, 0.0, 0.375, 0.0))


class DrawTests(unittest.TestCase):
    def bind(self, light_clouds, way=(1.0, 0.0), data=b"dds"):
        set_ = {}
        gl = types.SimpleNamespace(
            glUniform1i=lambda place, value: set_.__setitem__(place, value),
            glUniform4f=lambda place, *values: set_.__setitem__(place, values),
            glActiveTexture=lambda _unit: None, glBindTexture=lambda *_: None)
        held = gl_cloud_shadow_1800.CloudShadow(gl, lambda _data: 7, lambda *_a, **_k: None)
        places = {name: name for name in gl_cloud_shadow_1800.UNIFORMS}
        held.bind(places, 39, light_clouds, lambda _path: data, way)
        return set_

    def test_only_with_clouds_a_picture_and_wind(self):
        found = clouds.of_ambient(0.0, PARAMS, rules=rules())
        self.assertEqual(self.bind(found)["u_cloud_on"], 1)
        self.assertEqual(self.bind(None)["u_cloud_on"], 0)      # Anno 117, studio light
        self.assertEqual(self.bind(found, data=None)["u_cloud_on"], 0)
        self.assertEqual(self.bind(found, way=None)["u_cloud_on"], 0)

    def test_the_shader_has_them_and_their_own_slot(self):
        self.assertIn("vec2 cloud_shadow(vec3 world)", gl_viewer._FRAGMENT_SHADER)
        others = [value for name, value in vars(gl_viewer).items()
                  if name.endswith("_UNIT") and name not in ("CLOUD_UNIT", "LAST_TEXTURE_UNIT")]
        self.assertNotIn(gl_viewer.CLOUD_UNIT, others)
        self.assertGreaterEqual(gl_viewer.LAST_TEXTURE_UNIT, gl_viewer.CLOUD_UNIT)

    def test_117_documents_are_never_asked(self):
        light = game_lighting.load("117", lambda _path: "", "x.xml")
        self.assertIsNone(light)
        source = (ROOT / "app" / "game_lighting.py").read_text(encoding="utf-8")
        before_1800 = source[source.index('if game == "117":\n        light = _with'):
                             source.index('if game == "1800":\n        gpath')]
        self.assertNotIn("cloud", before_1800)


class PlayTests(unittest.TestCase):
    def view(self, world, light):
        return types.SimpleNamespace(studio_world=types.SimpleNamespace(get=lambda: world),
                                     lighting_now=lambda: light)

    def test_clouds_play_in_the_games_light_only(self):
        light = {"clouds": clouds.of_ambient(0.0, PARAMS, rules=rules())}
        drifts = mesh_viewer.MeshViewer._has_cloud_drift
        self.assertTrue(drifts(self.view("Game", light)))
        self.assertFalse(drifts(self.view("Studio", light)))
        self.assertFalse(drifts(self.view("Game", {"clouds": None})))
        self.assertFalse(drifts(self.view("Game", None)))


if __name__ == "__main__":
    unittest.main()
