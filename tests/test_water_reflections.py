"""What water mirrors of the scene: each game's numbers, and where its passes
find the mirrored place, against the mirror law worked out here."""
import ctypes
import os
import sys
import tkinter as tk
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import engine_runtime  # noqa: E402
import gl_viewer  # noqa: E402
import gl_water_reflections  # noqa: E402
import shader_sources  # noqa: E402
import water_reflections_117  # noqa: E402
import water_reflections_1800  # noqa: E402
from gl_targets import GL_FRAMEBUFFER, GL_RGBA16F, RenderTarget  # noqa: E402

SHADERS_1800 = {
    water_reflections_1800._WATER: """
        void psOther() { float gloss = 0.1; }
        void psScreenSpaceReflect(in VSOutModel input) {
            float gloss = 0.9;
            float viewAngleFac = AbsPow(1.0 - min(0.5, abs(dot(a, n))), 2);
            //float4 ssr = ComputeScreenSpaceReflection(r, p, o, b, viewAngleFac, 60, 3, 2, 1.02, 0.1);
            float4 ssr = ComputeScreenSpaceReflection(r, p, o, b, viewAngleFac, 30, 2, 1.0, 1.02, 0.5);
            float glossAlpha = AbsPow(gloss, 1.0 / 16);
            totalBlurIntensity = lerp(4 * (1 - gloss) * totalBlurIntensity, 0.0, gloss); }""",
    water_reflections_1800._TRACE: """
        startOffset += 0.5 * offsetFactor * (1.0 - viewAngleFac);
        float depthDiff = AbsPow(samplePositionPS.z, 32) - AbsPow(depthPS, 32);
        if (depthDiff >= 0.001) { if (depthDiff > 0.03 * viewAngleFac) { continue; }
        float2 reflectionIntensity = pow(saturate(abs(texCoord * 2 - 1)), 2);
        reflectionIntensity = AbsPow(reflectionIntensity, 6);
        sampleIntensity = AbsPow(sampleIntensity, 6);
        float b0 = (1.0 - bilin.x) * (1.0 - bilin.y) + 0.05;""",
    water_reflections_1800._SMOOTH: """
        float blurIntensity = 0.01 + blurIntensitySum / numSamples;
        blurIntensity = 0.2 + 0.8 * blurIntensity;
        aaOffset.x = (cScreenReflectFrameCounter)	   & 1;
        aaOffset.y = (cScreenReflectFrameCounter >> 1) & 1;
        const int ke = 6;
        float2 texCoordOffset = float2(x, 0) * AbsPow(blurIntensity, 2) * 4;""",
    water_reflections_1800._LIGHT: """
        float4 ssr = GetScreenSpaceReflection(baseInput.PixelPos + N.xz * 120.0, float3(0, 1, 0));
        float normalAlpha = AbsPow(normalDifference, 128);""",
}
SHADERS_117 = {
    water_reflections_117._SSR: """
        bool FFX_DNSR_Reflections_NeedsFullResTracing(float roughness) { return roughness <= 0.01; }
        uint hiZMaxLevel = uint(max(max(log2(ssrSize.x), log2(ssrSize.y)) - 4, 1u));
        int most_detailed_mip = 1u;
        const uint maxTraversalInterSections = 128;
        screen_uv_space_ray_origin += 0.05 * screen_space_ray_direction;
        if (lr > 5) { reflRadiance *= (5 / lr); }
        confidence *= LinearStep(cSSRRoughnessThreshold, cSSRRoughnessThreshold - 0.1, roughness);
        u.x = clamp(u.x, 0.05, 0.95);""",
    water_reflections_117._MARCH: """
        bool allowBehind = mostDetailed && (surface_z > 1.02 * position.z);
        float2 uv_offset = 0.005 * exp2(most_detailed_mip) / screen_size;
        if(all(manhattan_dist < (2 / screen_size))) { return 0; }
        float2 fov = 0.05 * float2(screen_size.y / screen_size.x, 1);
        float vignette = pow(border.x * border.y, 0.5);
        1 - smoothstep(0.8 * depth_buffer_thickness, depth_buffer_thickness, distance);""",
}


def numbers(module, shaders):
    found = {}
    for cache in (shader_sources._CONSTANT_CACHE, shader_sources._CACHE):
        cache.clear()       # they do not tell one *shaders* from another
    for name, (path, pattern, *group) in module._NUMBERS.items():
        found[name] = shader_sources.source_number(
            module.GAME, path, pattern, name, read=shaders.get, group=(group or [1])[0], flags=16)
    return found


class NumberTests(unittest.TestCase):
    def setUp(self):
        self.addCleanup(shader_sources._CONSTANT_CACHE.clear)
        self.addCleanup(shader_sources._CACHE.clear)

    def test_every_number_of_anno_1800(self):
        found = numbers(water_reflections_1800, SHADERS_1800)
        self.assertEqual([found[n] for n in ("STEPS", "STEP_SIZE", "START", "STEP_POWER", "SKIP")],
                         [30.0, 2.0, 1.0, 1.02, 0.5])
        self.assertEqual((found["GLOSS"], found["RIPPLE_SHIFT"], found["RIPPLE_POWER"]),
                         (0.9, 120.0, 128.0))
        self.assertNotIn(None, found.values())

    def test_every_number_of_anno_117(self):
        found = numbers(water_reflections_117, SHADERS_117)
        self.assertEqual((found["STEPS"], found["BRIGHTEST"], found["NOISE_HIGH"]),
                         (128.0, 5.0, 0.95))
        self.assertNotIn(None, found.values())

    def test_each_game_reads_its_own_shaders_only(self):
        for module, other in ((water_reflections_1800, SHADERS_117),
                              (water_reflections_117, SHADERS_1800)):
            self.assertEqual(set(numbers(module, other).values()), {None})

    def test_a_missing_number_leaves_the_sky(self):
        for module in (water_reflections_1800, water_reflections_117):
            with mock.patch.object(module.shader_sources, "source_number", return_value=None):
                self.assertIsNone(module.rules())
                self.assertIsNone(gl_water_reflections.open_pass(None, module.GAME))

    def test_the_installed_games_give_their_own_settings(self):
        for game, read, wanted in (
                ("1800", water_reflections_1800.target_size, (0.5, 0.5)),
                ("117", water_reflections_117.engine_settings, (0.325, 5.0, 0))):
            with self.subTest(game=game):
                if not engine_runtime.executable_path(game, engine_runtime.installed_root(game)):
                    self.skipTest(f"Anno {game} is not installed")
                for got, value in zip(read(), wanted, strict=True):
                    self.assertAlmostEqual(got, value, places=6)

    def test_an_exe_without_the_instructions_gives_no_reflections(self):
        unknown = mock.Mock()
        unknown.immediate_float.return_value = unknown.rip_float.return_value = None
        with (mock.patch.object(engine_runtime, "open_reader", return_value=unknown),
              mock.patch.dict(water_reflections_1800._SIZES, clear=True)):
            self.assertEqual(water_reflections_1800.target_size(), (None, None))
        with (mock.patch.object(water_reflections_117.exe_instructions, "read_all",
                                return_value=None),
              mock.patch.dict(water_reflections_117._SETTINGS, clear=True)):
            self.assertIsNone(water_reflections_117.engine_settings())

    def test_no_other_game_has_passes(self):
        self.assertIsNone(gl_water_reflections.open_pass(None, "2070"))
        self.assertIsNone(gl_water_reflections.open_pass(None, None))


# A pool at height 0 reaches from the eye to a wall. The wall's red is its
# height over TOP, so a mirrored colour tells which height was found.
EYE, WALL, TOP = (0.0, 3.0, 8.0), -4.0, 20.0
NEAR, FAR, SIZE = 0.5, 100.0, 128
PROJ = (1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, -(FAR + NEAR) / (FAR - NEAR), -1.0,
        0, 0, -2 * FAR * NEAR / (FAR - NEAR), 0)
VIEW = (1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, -EYE[0], -EYE[1], -EYE[2], 1.0)
SCENE_SHADER = f"""#version 330 core
in vec2 v_uv;
uniform int u_what;         // 0 wall, 1 pool for Anno 1800, 2 pool for Anno 117
uniform float u_roughness;
out vec4 o;
void main() {{
    vec3 ray = vec3(v_uv * 2.0 - 1.0, -1.0);
    vec3 eye = vec3({EYE[0]}, {EYE[1]}, {EYE[2]});
    float t = u_what == 0 ? ({WALL} - eye.z) / ray.z : -eye.y / ray.y;
    vec3 at = eye + ray * t;
    if (t <= 0.0 || at.z < {WALL} - 0.001 || at.y < -0.001) discard;
    float depth = ({FAR} / ({FAR} - {NEAR})) * (1.0 - {NEAR} / t);
    gl_FragDepth = depth;
    vec3 d = fwidth(at);
    o = u_what == 0 ? vec4(at.y / {TOP}, 0.25, 0.0, 1.0)
      : u_what == 1 ? vec4(at - eye, d.x + d.y + d.z) : vec4(0.5, 1.0, 0.5, u_roughness);
}}
"""


class MirrorTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        try:
            cls.root = tk.Tk()
        except tk.TclError as exc:
            raise unittest.SkipTest(str(exc)) from exc
        cls.root.withdraw()
        canvas = tk.Canvas(cls.root, width=8, height=8)
        canvas.pack()
        cls.root.update()
        try:
            cls.renderer = gl_viewer.GLMeshRenderer(canvas)
        except gl_viewer.GLUnavailable as exc:
            cls.root.destroy()
            raise unittest.SkipTest(str(exc)) from exc
        cls.addClassCleanup(cls.root.destroy)
        cls.addClassCleanup(cls.renderer.destroy)
        gl, cls.scene = cls.renderer.gl, RenderTarget(cls.renderer.gl, GL_RGBA16F)
        cls.scene.ensure(SIZE, SIZE)

    def mirrored(self, passes, what, roughness=0.0):
        """{(x, y): (r, g, b, a)} of the drawn result, counted from below."""
        gl = self.renderer.gl
        self.addCleanup(passes.destroy)

        def draw(kind):
            passes.draw_full_screen("scene", SCENE_SHADER, (),
                                    (("u_what", kind), ("u_roughness", roughness)))
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self.scene.fbo)
        gl.glViewport(0, 0, SIZE, SIZE)
        gl.glDisable(gl_water_reflections.GL_BLEND)
        gl.glEnable(gl_water_reflections.GL_DEPTH_TEST)
        gl.glDepthMask(1)
        gl.glClearColor(0.0, 0.0, 0.0, 0.0)
        gl.glClear(0x4100)
        gl.glBindVertexArray(self.renderer.vao)
        draw(0)
        frame = gl_water_reflections.Frame((SIZE, SIZE), PROJ, VIEW, self.scene.depth,
                                           self.scene.colors[0], self.renderer.vao)
        self.assertTrue(passes.update(frame, lambda: draw(what)))
        width, height = passes.result.shape[:2]
        pixels = (ctypes.c_float * (width * height * 4))()
        gl.glBindFramebuffer(GL_FRAMEBUFFER, passes.result.fbo)
        gl.glReadPixels(0, 0, width, height, 0x1908, 0x1406, pixels)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
        self.assertEqual(gl.glGetError(), 0)
        return {(at % width, at // width): tuple(pixels[at * 4:at * 4 + 4])
                for at in range(width * height)}, height

    @staticmethod
    def wall_height(share_up):
        """Height the mirror law finds from the picture height *share_up*
        (0 bottom, 1 top) of a pool pixel; None off the pool."""
        down = 1.0 - 2.0 * share_up
        if down <= 0.0:
            return None
        z = EYE[2] - EYE[1] / down
        return EYE[1] * (z - WALL) / (EYE[2] - z) if z > WALL else None

    def assert_mirrors(self, pixels, height, within):
        checked = 0
        for y in range(height):
            wanted = self.wall_height((y + 0.5) / height)
            red, green, _blue, sure = pixels[height // 2, y]
            if wanted is None or sure < 0.1:
                continue
            # Anno 1800's coarse steps miss at places, and its smoothing mixes
            # those black misses in: the wall's even green tells how many.
            self.assertAlmostEqual(red / green * 0.25 * TOP, wanted, delta=within)
            checked += 1
        self.assertGreater(checked, height // 8)
        return checked

    def pass_117(self, downscale=0):
        return water_reflections_117.Reflections(self.renderer, water_reflections_117.Rules(
            numbers(water_reflections_117, SHADERS_117), 0.6, 1.0, downscale))

    def pass_1800(self):
        return water_reflections_1800.Reflections(self.renderer, water_reflections_1800.Rules(
            numbers(water_reflections_1800, SHADERS_1800), (NEAR, FAR), 0.5, 0.5))

    def test_anno_117_finds_the_mirrored_height(self):
        self.assert_mirrors(*self.mirrored(self.pass_117(), 2), within=0.05)

    def test_anno_117_at_half_size(self):
        self.assert_mirrors(*self.mirrored(self.pass_117(downscale=1), 2), within=0.1)

    def test_anno_1800_finds_the_mirrored_height(self):
        self.assert_mirrors(*self.mirrored(self.pass_1800(), 1), within=0.6)

    def test_still_water_mirrors_straight_up_the_screen(self):
        # A level camera over flat water: no ray moves sideways at all.
        pixels, height = self.mirrored(self.pass_117(), 2)
        for x in range(height // 8, height - height // 8):
            self.assertGreater(pixels[x, height // 6][3], 0.99)

    def test_anno_1800_marks_where_there_is_no_water(self):
        pixels, height = self.mirrored(self.pass_1800(), 1)
        self.assertEqual(pixels[height // 2, height - 1][3], -1.0)
        self.assertGreaterEqual(pixels[height // 2, 2][3], 0.0)

    def test_anno_117_rough_water_mirrors_nothing(self):
        pixels, _height = self.mirrored(self.pass_117(), 2, roughness=0.7)
        self.assertEqual(max(pixel[3] for pixel in pixels.values()), 0.0)

    def test_a_refused_shader_leaves_the_sky(self):
        passes = self.pass_117()
        frame = gl_water_reflections.Frame((SIZE, SIZE), PROJ, VIEW, 0, 0, self.renderer.vao)
        with mock.patch.object(self.renderer, "_build_program",
                               side_effect=gl_viewer.GLUnavailable("refused")):
            self.assertEqual(passes.update(frame, lambda: None), 0)
        self.assertEqual(passes.update(frame, self.fail), 0)
        passes.destroy()


if __name__ == "__main__":
    unittest.main()
