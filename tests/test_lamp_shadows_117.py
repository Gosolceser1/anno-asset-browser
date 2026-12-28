"""Anno 117's lamp shadows: which lamp gets a map, where it lies, the shipped
shader parts, and on the graphics card whether a lamp reaches what it sees."""
import ctypes
import math
import pathlib
import random
import sys
import tkinter as tk
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "app"))

import gl_lamp_shadows_117  # noqa: E402
import gl_shader_versions  # noqa: E402
import gl_targets  # noqa: E402
import gl_viewer  # noqa: E402
import hlsl_glsl  # noqa: E402
import lamp_grid  # noqa: E402
import lamp_shadow_glsl_117 as glsl  # noqa: E402
import lamp_shadow_plan_117 as plan  # noqa: E402
import lamp_steps  # noqa: E402
import lamp_shadow_rules_117 as rules_117  # noqa: E402

# Stand-ins with the shipped files' names and shapes; the numbers are the tests'.
_FACES = (("-dir.z", "-dir.y", "dir.x"), ("dir.z", "-dir.y", "-dir.x"),
          ("dir.x", "dir.z", "dir.y"), ("dir.x", "-dir.z", "-dir.y"),
          ("dir.x", "-dir.y", "dir.z"), ("-dir.x", "-dir.y", "-dir.z"))
LIGHTING = """
uint GetCubemapProjection(float3 dir, out float2 suv, out float maxDir)
{
    maxDir = max(max(abs(dir.x), abs(dir.y)), abs(dir.z));
""" + "".join("    if (%s == maxDir) { suv = float2(%s, %s) / %s; return %d; }\n"
              % (away, x, y, away, face) for face, (x, y, away) in enumerate(_FACES)) + """
    return -1;
}
float ViewZToDepth(float z, float near, float far)
{
    const float q = near / (near - far);
    return q * (1 - far / z);
}
float SampleLocalShadowAtlas(in ShadowAtlasSlot slot, uint face, float2 suv, float cmp,
                             float sampleRadius, uint sampleCount, float rot)
{
    uint2 size;
    GET_TEXTURE2D_SIZE(cLocalShadowAtlas, size);
    const float2 start = slot.Offset + slot.Size.x * float2(face % 3, face / 3);
    float2 uv = start + slot.Size * (0.5 + 0.5 * suv), low = start + 0.5f / size;
    float sum = 0;
    for (uint i = 0; i < sampleCount; i++)
    {
        float2 at = uv + cShadowSampleOffsets[i].xy * sampleRadius / size;
        at = clamp(at, low, start + slot.Size - 0.5f / size);
        sum += SAMPLETEXTURE2D_CMP(cLocalShadowAtlas, cLinearClampCmpSampler, float4(at, cmp, 0.0));
    }
    return sum * rcp(float(sampleCount));
}
void Point()
{
    const uint sampleCount = 6u;
    const float sampleRadius = 1.5;
    const float sampleAngle = RandomFromPos(p);
    if (!SampleLocalShadowCube(light)) { continue; }
}
void Spot()
{
    const uint sampleCount = 4u;
    const float sampleRadius = 1.25;
    const float sampleAngle = RandomFromPos(p);
    shadowFac *= SampleLocalShadowAtlas(light);
}
"""
TEXTS = {
    rules_117.LIGHTING: LIGHTING,
    rules_117.LIGHTS: "#define LOCAL_SHADOW_NEAR_PLANE\t0.05\t/// near\n"
                      "struct ShadowAtlasSlot\n{\n\tfloat2 Offset;\n"
                      "\tfloat Size;\n\tfloat Fade;\n};\n",
    rules_117.RANDOM: "float RandomFromPos(float3 p3)\n{\n\treturn frac(p3.x);\n}\n",
    rules_117.CASTER: """
    float3 fromLight = positionWS - cLocalShadowLightPos;
    float lightDist = length(fromLight);
    float3 ldir = fromLight / lightDist;
    float zBias = 0.0005 + cLocalShadowBiasFactor * lightDist * (1 - dot(normalWS, -ldir));
    positionWS.xyz += ldir * zBias;
""",
}
NUMBERS = {"nearest": 5.0, "first": 1.0, "wide": 2.8, "narrowing": -2.5, "cell_share": 1 / 1024,
           "crowded": 0.2, "half": 0.5, "losses": 10.0, "roomy": 4.0, "per_second": 0.8}
RULES = rules_117.ShadowRules(2.0, 0.25, 0.04, 0.8, 8, 3, 128, 4096, 0.05, (6, 1.5), (4, 1.25),
                              tuple((math.cos(k), math.sin(k)) for k in range(16)), NUMBERS)
SHADERS = rules_117.shader_parts(TEXTS)


class RuleTests(unittest.TestCase):
    def test_importance_falls_beyond_the_reach(self):
        self.assertEqual(RULES.importance(3.0, 10.0), 10.0)
        self.assertAlmostEqual(RULES.importance(60.0, 10.0), 10.0 / (50.0 * 0.04 + 1.0))

    def test_level_of_a_tile(self):
        self.assertEqual(RULES.level(20.0, 1.0), 0.0)
        self.assertAlmostEqual(RULES.level(2.5, 1.0), 2.0)
        self.assertAlmostEqual(RULES.level(2.5, 2.0), 1.0)
        self.assertEqual(RULES.level(0.0, 1.0), math.inf)
        self.assertEqual([RULES.tile_size(level) for level in range(3)], [512, 256, 128])

    def test_a_narrow_cone_needs_a_smaller_tile(self):
        self.assertAlmostEqual(RULES.level(2.5, 1.0, math.cos(1.5)), 2.0)
        self.assertAlmostEqual(RULES.level(2.5, 1.0, math.cos(0.775)), 2.5)
        self.assertAlmostEqual(RULES.level(2.5, 1.0, math.cos(0.1)), 3.0)

    def test_scale_follows_how_full_the_picture_is(self):
        self.assertEqual(RULES.wanted_scale(2.0, 0.4, 0), 2.0)
        self.assertEqual(RULES.wanted_scale(2.0, 0.0, 0), 0.5)
        self.assertEqual(RULES.wanted_scale(2.0, 1.0, 0), 4.0)
        self.assertAlmostEqual(RULES.wanted_scale(2.0, 0.4, 5), 1.25)
        self.assertGreater(RULES.wanted_scale(2.0, 0.0, 500), 0.0)

    def test_numbers_of_the_shipped_shaders(self):
        self.assertEqual(rules_117.shader_numbers(TEXTS), (0.05, (6, 1.5), (4, 1.25)))
        self.assertEqual(SHADERS.cube_axes[0], ((0, 0, -1), (0, -1, 0), (1, 0, 0)))
        self.assertEqual(SHADERS.cube_axes[3], ((1, 0, 0), (0, 0, -1), (0, -1, 0)))

    def test_a_missing_part_is_not_found(self):
        for path in TEXTS:
            texts = {**TEXTS, path: "nothing"}
            with self.subTest(path), self.assertRaises(hlsl_glsl.NotFound):
                rules_117.shader_parts(texts)
                rules_117.shader_numbers(texts)
        with mock.patch.object(rules_117, "_not_found") as told:
            self.assertIsNone(rules_117._read("nowhere", ((rules_117.LIGHTING, ""),)))
            told.assert_called_once()


def lamps(count, seed=1, reach=(4.0, 15.0), around=40.0):
    pick = random.Random(seed)
    return [(key, (pick.uniform(-around, around), 3.0, pick.uniform(-around, around)),
             pick.uniform(*reach), None if key % 4 else 0.8) for key in range(count)]


class PlanTests(unittest.TestCase):
    def cells(self, chosen, scene):
        cells = []
        for key, _place, _reach, cone in scene:
            if key in chosen.tiles:
                tile = chosen.tiles[key]
                across, down = plan.CUBE if cone is None else plan.CONE
                self.assertLessEqual(tile.x + across * tile.size, RULES.atlas)
                self.assertLessEqual(tile.y + down * tile.size, RULES.atlas)
                cells += [(x, y) for x in range(tile.x, tile.x + across * tile.size, 128)
                          for y in range(tile.y, tile.y + down * tile.size, 128)]
        return cells

    def test_maps_never_overlap(self):
        for count in (1, 26, 200, 600):
            scene, chosen = lamps(count), plan.Plan(RULES)
            chosen.settle(scene, (0.0, 20.0, 40.0))
            cells = self.cells(chosen, scene)
            self.assertTrue(cells)
            self.assertEqual(len(cells), len(set(cells)))

    def test_a_settled_plan_stays(self):
        for count in (1, 26, 200):
            scene, chosen = lamps(count), plan.Plan(RULES)
            self.assertTrue(chosen.settle(scene, (0.0, 20.0, 40.0)))
            before = dict(chosen.tiles)
            self.assertFalse(chosen.settle(scene, (0.0, 20.0, 40.0)))
            self.assertEqual(chosen.tiles, before)

    def test_the_most_important_lamps_get_maps(self):
        scene, chosen, eye = lamps(600), plan.Plan(RULES), (0.0, 20.0, 40.0)
        chosen.settle(scene, eye)
        self.assertLess(len(chosen.tiles), 600)
        worth = {key: RULES.importance(math.dist(eye, place), reach)
                 for key, place, reach, cone in scene if cone is None}
        have = [value for key, value in worth.items() if key in chosen.tiles]
        without = [value for key, value in worth.items() if key not in chosen.tiles]
        self.assertGreater(min(have) * 2.0, max(without) * 0.9)

    def test_a_lamp_that_went_out_gives_its_tiles_back(self):
        chosen = plan.Plan(RULES)
        chosen.settle(lamps(200), (0.0, 20.0, 40.0))
        chosen.settle([], (0.0, 20.0, 40.0))
        self.assertEqual(chosen.tiles, {})
        self.assertEqual(chosen.atlas.free, plan.Atlas(RULES).free)

    def test_small_tiles_leave_the_big_squares_whole(self):
        atlas = plan.Atlas(RULES)
        for _ in range(16):
            atlas.take(2, plan.CONE)
        self.assertEqual(len(atlas.free[0]), 63)
        self.assertEqual(atlas.free_share, 63 / 64)

    def test_no_room_takes_a_smaller_tile_and_counts_it(self):
        atlas = plan.Atlas(RULES)
        for _ in range(8 * 8):
            atlas.take(0, plan.CONE)
        self.assertEqual(atlas.losses, 0)
        self.assertIsNone(atlas.take(0, plan.CONE))
        self.assertEqual(atlas.losses, 4)


class SceneShaderTests(unittest.TestCase):
    def test_every_version_takes_the_lookup(self):
        for version in gl_shader_versions.VERSIONS:
            plain = gl_shader_versions.source(gl_viewer._FRAGMENT_SHADER, version)
            text = glsl.scene(plain, RULES, SHADERS)
            self.assertIn("lamp_shadow(p, at)", text)
            # Its map is one texture more, beside the occlusion picture.
            self.assertIn("sampler2D u_ssao", text)
            self.assertEqual(text.count("uniform sampler"), plain.count("uniform sampler") + 1)

    def test_the_map_reaches_the_lamps_row(self):
        lamp = {"pos": [1.0, 2.0, 3.0], "range": 2.0, "reach_117": 4.0, "type": 0,
                "diffuse": [1.0, 1.0, 1.0]}
        rows = lamp_steps.rows_of([lamp], "117", 0.0)
        self.assertEqual(list(lamp_grid._packed(rows, 0, (0.25, 0.5, 0.125)))[13:],
                         [0.25, 0.5, 0.125])
        self.assertEqual(list(lamp_grid._packed(rows, 0))[13:], [0.0] * 3)


class OtherGameTests(unittest.TestCase):
    def test_an_1800_lamp_gets_no_map(self):
        renderer = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
        lamp = {"castShadows": True}
        with mock.patch.object(renderer, "_lamp_shadow_pass", create=True) as made:
            renderer._update_lamp_shadows(None, [lamp], {id(lamp)}, "1800", 0.0)
            renderer._update_lamp_shadows(None, [{"castShadows": False}], set(), "117", 0.0)
        made.assert_not_called()
        self.assertEqual(renderer._lamp_maps, {})


ACROSS, DOWN = 64, 32
FULL_SCREEN = """#version 330 core
void main() { gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 4.0 - 1.0, 0.0, 1.0); }
"""
# One pixel for each direction from the lamp.
PROBE = """#version 330 core
uniform vec4 u_lamp[4];
@LOOKUP@
uniform float u_away;
out vec4 color;
void main() {
    vec2 at = gl_FragCoord.xy / vec2(64.0, 32.0);
    float up = at.y * 3.14159265, around = at.x * 6.2831853;
    vec3 dir = vec3(sin(up) * cos(around), cos(up), sin(up) * sin(around));
    color = vec4(vec3(lamp_shadow(u_lamp[0].xyz + dir * u_away, 0)), 1.0);
}
"""


def hits(origin, to, triangle):
    """Whether the way from *origin* to *to* crosses *triangle*."""
    def cross(a, b):
        return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])

    def dot(a, b):
        return sum(x * y for x, y in zip(a, b))

    def less(a, b):
        return tuple(x - y for x, y in zip(a, b))
    way, first, second = less(to, origin), less(triangle[1], triangle[0]), less(triangle[2],
                                                                                 triangle[0])
    across = cross(way, second)
    turn = dot(first, across)
    if abs(turn) < 1e-9:
        return False
    start = less(origin, triangle[0])
    u = dot(start, across) / turn
    side = cross(start, first)
    v = dot(way, side) / turn
    return u >= 0.0 and v >= 0.0 and u + v <= 1.0 and 0.0 < dot(second, side) / turn < 1.0


class DrawnTests(unittest.TestCase):
    LAMP = (0.5, 1.5, -0.25)

    @classmethod
    def setUpClass(cls):
        try:
            cls.root = tk.Tk()
        except tk.TclError as exc:
            raise unittest.SkipTest(str(exc)) from exc
        cls.root.withdraw()
        canvas = tk.Canvas(cls.root, width=ACROSS, height=DOWN)
        canvas.pack()
        cls.root.update()
        try:
            cls.renderer = gl_viewer.GLMeshRenderer(canvas)
        except gl_viewer.GLUnavailable as exc:
            cls.root.destroy()
            raise unittest.SkipTest(str(exc)) from exc
        pick = random.Random(7)
        cls.triangles = []
        for _ in range(60):
            middle = [pick.uniform(-3.0, 3.0) + at for at in cls.LAMP]
            if math.dist(middle, cls.LAMP) > 2.4:
                cls.triangles.append(tuple(tuple(at + pick.uniform(-1.3, 1.3) for at in middle)
                                           for _corner in range(3)))

    @classmethod
    def tearDownClass(cls):
        cls.renderer.destroy()
        cls.root.destroy()

    def model(self, skinned=False):
        return SimpleNamespace(
            skin=object() if skinned else None, vertex_skin=(), shared_runs=(),
            triangle_normals=[((0.0, 1.0, 0.0),) * 3] * len(self.triangles),
            triangles=[(corners, None, k % 3) for k, corners in enumerate(self.triangles)],
            materials={0, 1, 2}, material_info={})

    def shadows(self):
        shadows = gl_lamp_shadows_117.LampShadowPass(self.renderer, RULES, SHADERS, {
            False: (gl_viewer._SHADOW_VERTEX_SHADER, "position", "a_normal",
                    gl_viewer._SHADOW_FRAGMENT_SHADER),
            True: (gl_viewer._SKINNED_SHADOW_VERTEX_SHADER, "v_world", "normal",
                   gl_viewer._SHADOW_FRAGMENT_SHADER)}, print)
        self.addCleanup(shadows.destroy)
        return shadows

    def seen(self, shadows, lamp, maps):
        """What the lookup says for each direction, 6 metres away."""
        gl = self.renderer.gl
        target = gl_targets.RenderTarget(gl, gl_targets.GL_RGBA8)
        self.assertEqual(target.ensure(ACROSS, DOWN), 0)
        text = PROBE.replace("@LOOKUP@", glsl.lookup(RULES, SHADERS))
        program = self.renderer._build_program(FULL_SCREEN, text, "lamp shadow probe")
        gl.glUseProgram(program)
        gl.glActiveTexture(gl_viewer.GL_TEXTURE0)
        gl.glBindTexture(gl_viewer.GL_TEXTURE_2D, shadows.atlas.value)
        gl.glUniform1i(gl.glGetUniformLocation(program, b"u_lamp_atlas"), 0)
        rows = lamp_grid._packed(
            lamp_steps.rows_of([lamp], "117", 0.0), 0, maps[id(lamp)])
        gl.glUniform4fv(gl.glGetUniformLocation(program, b"u_lamp"), 4,
                        (ctypes.c_float * 16)(*rows))
        gl.glUniform1f(gl.glGetUniformLocation(program, b"u_away"), 6.0)
        gl.glBindFramebuffer(gl_viewer.GL_FRAMEBUFFER, target.fbo)
        gl.glViewport(0, 0, ACROSS, DOWN)
        gl.glDisable(gl_viewer.GL_DEPTH_TEST)
        gl.glDrawArrays(gl_viewer.GL_TRIANGLES, 0, 3)
        pixels = (ctypes.c_ubyte * (ACROSS * DOWN * 4))()
        gl.glReadPixels(0, 0, ACROSS, DOWN, 0x1908, 0x1401, pixels)
        gl.glBindFramebuffer(gl_viewer.GL_FRAMEBUFFER, 0)
        target.release()
        gl.glDeleteProgram(program)
        self.assertEqual(gl.glGetError(), 0)
        return [pixels[4 * k] / 255.0 for k in range(ACROSS * DOWN)]

    def compare(self, lamp, skinned=False, inside=lambda way: True):
        lamp = {"pos": list(self.LAMP), "castShadows": True, "reach_117": 12.0, "range": 12.0,
                "diffuse": [1.0, 1.0, 1.0], **lamp}
        self.renderer.upload(self.model(skinned))
        self.renderer._hidden = frozenset()
        if skinned:
            self.renderer.set_bones([[1.0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]] * 4)
        shadows = self.shadows()
        with mock.patch("scene_markers.light_reach", return_value=12.0):
            maps = shadows.update([lamp], {id(lamp)}, 0.0, self.LAMP, 0)
            self.assertEqual(shadows.maps_drawn, 1)
            shown = self.seen(shadows, lamp, maps)
            shadows.update([lamp], {id(lamp)}, 0.0, self.LAMP, 0)
            self.assertEqual(shadows.maps_drawn, 0)     # nothing moved
            shadows.update([lamp], {id(lamp)}, 0.0, self.LAMP, 1)
            self.assertEqual(shadows.maps_drawn, 1)
        right = dark = checked = 0
        for k, value in enumerate(shown):
            up = (k // ACROSS + 0.5) / DOWN * math.pi
            around = (k % ACROSS + 0.5) / ACROSS * 2.0 * math.pi
            way = (math.sin(up) * math.cos(around), math.cos(up), math.sin(up) * math.sin(around))
            if not inside(way):
                continue
            to = tuple(a + 6.0 * b for a, b in zip(self.LAMP, way))
            covered = any(hits(self.LAMP, to, corners) for corners in self.triangles)
            checked, dark = checked + 1, dark + covered
            right += (value < 0.5) == covered
        self.assertTrue(0.1 < dark / checked < 0.9, dark / checked)
        self.assertGreater(right / checked, 0.985)

    def test_every_version_of_the_scene_shader_builds(self):
        gl = self.renderer.gl
        with mock.patch.object(rules_117, "read", return_value=(RULES, SHADERS)):
            for skinned in (False, True):
                for version in gl_shader_versions.VERSIONS:
                    with self.subTest(skinned=skinned, version=version):
                        program, _loc = self.renderer._build_version(
                            skinned, version, gl_viewer.LAMP_SHADOWS)
                        self.assertGreaterEqual(
                            gl.glGetUniformLocation(program, b"u_lamp_atlas"), 0)
                        gl.glDeleteProgram(program)

    def test_a_rejected_shader_costs_only_the_shadows(self):
        lamp = {"pos": [0.0, 1.0, 0.0], "castShadows": True, "type": 0}
        for step in ("caster_program", "_build_version"):
            shadows = self.shadows()
            self.renderer._lamp_shadows = shadows
            self.renderer._other_versions = {}
            self.renderer.blocks = ()
            broken = shadows if step == "caster_program" else self.renderer
            with self.subTest(step), mock.patch("scene_markers.light_reach", return_value=12.0), \
                    mock.patch.object(self.renderer, "_camera", return_value=(0, 0, 1.0)), \
                    mock.patch("gl_light_volumes.Camera", return_value=mock.Mock(eye=self.LAMP)), \
                    mock.patch.object(broken, step, side_effect=gl_viewer.GLUnavailable("no")):
                self.renderer._update_lamp_shadows(None, [lamp], {id(lamp)}, "117", 0.0)
            self.assertTrue(shadows.failed)
            self.assertEqual(self.renderer._lamp_maps, {})
            self.assertFalse(self.renderer._lamps_shadowed)
            self.assertFalse(self.renderer.lamp_shadows_behind)

    def test_a_lamp_without_a_map_shines_everywhere(self):
        """So the program that reads the maps draws the same picture as the plain one."""
        lamp = {"pos": list(self.LAMP), "castShadows": True, "reach_117": 12.0, "range": 12.0,
                "diffuse": [1.0, 1.0, 1.0], "type": 0}
        nothing = SimpleNamespace(atlas=SimpleNamespace(value=0))
        with mock.patch("scene_markers.light_reach", return_value=12.0):
            shown = self.seen(nothing, lamp, {id(lamp): lamp_grid.NO_MAP})
        self.assertEqual(set(shown), {1.0})

    def test_the_programs_stay_while_the_lamps_are_off(self):
        lamp = {"pos": [0.0, 1.0, 0.0], "castShadows": True, "type": 0}
        shadows = mock.Mock(behind=False, atlas=mock.Mock(value=0))
        shadows.update.return_value = {id(lamp): object()}
        renderer = self.renderer
        with mock.patch.object(renderer, "_lamp_shadow_pass", return_value=shadows), \
                mock.patch.object(renderer, "_camera", return_value=(0, 0, 1.0)), \
                mock.patch("gl_light_volumes.Camera", return_value=mock.Mock(eye=self.LAMP)), \
                mock.patch.object(renderer, "_use_version"), \
                mock.patch.object(renderer, "_prepare_versions") as prepared:
            renderer._lamps_shadowed = False
            self.addCleanup(setattr, renderer, "_lamps_shadowed", False)
            for lit in ({id(lamp)}, set(), {id(lamp)}):
                renderer._update_lamp_shadows(None, [lamp], lit, "117", 0.0)
                self.assertTrue(renderer._lamps_shadowed)
                self.assertEqual(bool(renderer._lamp_maps), bool(lit))
        prepared.assert_called_once()

    def test_moving_things_are_followed_a_few_lamps_a_frame(self):
        self.renderer.upload(self.model())
        self.renderer._hidden = frozenset()
        shadows = self.shadows()
        some = [{"pos": [float(k), 1.0, 0.0], "castShadows": True, "type": 0} for k in range(4)]
        lit = {id(lamp) for lamp in some}
        with mock.patch("scene_markers.light_reach", return_value=12.0):
            drawn = []
            for stamp in (0, 1, 2, 3, 4, 5, 5):
                shadows.update(some, lit, 0.0, self.LAMP, stamp)
                drawn.append((shadows.maps_drawn, shadows.behind))
        # New maps at once; then one cube a frame (8 faces) while things move; when
        # they rest, whatever is left.
        self.assertEqual(drawn, [(4, False)] + [(1, True)] * 5 + [(3, False)])

    def test_a_lamp_reaches_what_it_sees_all_around(self):
        self.compare({"type": 0})

    def test_a_skinned_model_casts(self):
        # Bound to no bone: the shader leaves such corners where they are.
        self.compare({"type": 0}, skinned=True)

    def test_a_cone_reaches_what_it_sees(self):
        aim = (0.36, 0.48, 0.8)
        for sign in (1.0, -1.0):
            away = tuple(sign * value for value in aim)
            with self.subTest(sign), mock.patch(
                    "scene_markers.light_spot",
                    return_value=(tuple(-value for value in away), math.cos(0.9), 2.0)):
                self.compare({"type": 2}, inside=lambda way, away=away: sum(
                    a * b for a, b in zip(way, away)) > math.cos(0.85))


if __name__ == "__main__":
    unittest.main()
