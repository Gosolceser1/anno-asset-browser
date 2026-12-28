"""Anno 1800 plant wind in the viewer (app/plant_wind_1800.py).

The game sways Plant and Grass props in the vertex shader: ComputeWind
(functions.fxh:728-762) from prop_plant.fx:461-468 and
prop_terrain_object.fxh:350-362, ComputeFieldWind (functions_prop.fxh:230-301)
for FARM_FIELD_WIND. The CPU reference transcribes those lines; the GL test
compiles the viewer's GLSL term and reads the moved positions back.
"""
import ctypes
import math
import os
import random
import sys
import unittest
from types import SimpleNamespace

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402

import gl_viewer  # noqa: E402
import moved_air  # noqa: E402
import shards  # noqa: E402
import plant_wind_1800 as wind  # noqa: E402

IDENTITY = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]


def placement(x, z, scale_y=1.0, mirror=False):
    """Column-major placement at (x, 0, z), with the viewer's X mirror."""
    matrix = list(IDENTITY)
    matrix[5] = scale_y
    matrix[12], matrix[14] = x, z
    if mirror:
        matrix[0], matrix[12] = -1.0, -x
    return matrix


class ComputeWindReference(unittest.TestCase):
    """wind_offset against values worked by hand from functions.fxh:728."""

    def setUp(self):
        shipped_fixtures.ambient_wind(self)

    def test_root_vertices_only_jitter(self):
        # intensity = saturate(0 / 3.5)^1.5 = 0: no swing, no lean; leaf 0.
        moved = wind.wind_offset((1.0, 0.0, 2.0), 0.0, (3.0, 4.0), (0.0, 1.0, 0.0),
                                 leaf=0.0, trunk=0.25, seconds=1.7)
        self.assertEqual(moved, (1.0, 0.0, 2.0))

    def test_lean_and_swing_at_full_height(self):
        # positionOS.y >= 3.5: intensity 1. Centre (0, 0): rand = 0, so the
        # local direction is normalize((1, 0) + (-0.5, -0.5)) and the swing
        # phase is plain t.
        seconds, trunk = 2.0, 0.25
        x, y, z = 10.0, 4.0, -3.0
        gust = max(0.0, min(1.0, math.sin(seconds * 0.4 - x * 0.01)))
        strength = shipped_fixtures.WIND_STRENGTH + gust ** 1.5 * 4.0
        along = trunk * 0.15 * (math.sin(seconds) * max(0.5, strength) + strength)
        local = (0.5 / math.hypot(0.5, 0.5), -0.5 / math.hypot(0.5, 0.5))
        moved = wind.wind_offset((x, y, z), 4.0, (0.0, 0.0), (0.0, 1.0, 0.0),
                                 leaf=0.0, trunk=trunk, seconds=seconds)
        self.assertAlmostEqual(moved[0], x + local[0] * along, places=12)
        self.assertAlmostEqual(moved[2], z + local[1] * along, places=12)
        self.assertAlmostEqual(moved[1], y - abs(along) * 0.15, places=12)

    def test_field_wind_steady_term_without_gust(self):
        # No noise (0.5 everywhere): size 15, so a gust line covers cur < 13.5.
        # x = z = 30 at t = 0: posValue 42.43 -> cur 10.43 < 13.5 is inside
        # the line; pick t so cur lands outside instead (cur = 15).
        pos_value = 60.0 / math.sqrt(2.0)
        seconds = (pos_value - 15.0) / 4.0
        (mx, my, mz), boost = wind.field_wind_offset(
            (30.0, 2.0, 30.0), 3.5, 1.0, 3.0, seconds)
        steady = math.sin(seconds * 7.0) * shipped_fixtures.WIND_STRENGTH * 0.15
        self.assertAlmostEqual(mx, 30.0 + steady, places=9)
        self.assertAlmostEqual(mz, 30.0, places=12)
        self.assertAlmostEqual(my, 2.0 - abs(steady) * 0.15, places=9)
        self.assertAlmostEqual(boost, 1.0 + abs(steady) * 3.0, places=9)


class MaterialSettings(unittest.TestCase):
    def test_types_and_fields(self):
        self.assertIsNone(wind.material_settings("SimplePBR", {}))
        # The PRP reader merges the shipped prop_plant.fx template first.
        self.assertEqual(wind.material_settings("Plant", shipped_fixtures.PROP_PLANT_TEMPLATE),
                         {"effect": "plant", "farmField": False, "colorBoost": 3.0,
                          "diffuseTint": True, "vertexTint": None})
        self.assertEqual(
            wind.material_settings("Plant", {"FARM_FIELD_WIND": "1", "cWindColorBoost": "8.0"}),
            {"effect": "plant", "farmField": True, "colorBoost": 8.0,
             "diffuseTint": True, "vertexTint": None})
        self.assertEqual(wind.material_settings("Grass", {"FARM_FIELD_WIND": "0"})["effect"],
                         "grass")
        # prop_decal_detail.fx runs the grass wind and has no field branch.
        detail = wind.material_settings("Decal Detail", {"FARM_FIELD_WIND": "1"})
        self.assertEqual(detail["effect"], "decal detail")
        self.assertFalse(detail["farmField"])
        self.assertEqual(wind._mode(detail), wind.MODE_GRASS)
        self.assertIsNone(wind.material_settings("Terrain", {}))

    def test_only_1800_materials_carry_it(self):
        # 117 plants use other effects (plant_wind_117); glb_materials gates
        # this record on 1800 and a 117 PRP-type material gets none.
        with open(os.path.join(ROOT, "app", "glb_materials.py"), encoding="utf-8") as handle:
            source = handle.read()
        self.assertIn('if str(game) == "1800"\n', source)
        material = _patched_material("Plant", "117", (1.0, 1.0, 1.0))
        self.assertNotIn("plantWind", material.get("extras", {}).get("annoRda", {}))


    def test_only_plants_use_the_diffuse_colour(self):
        # prop_plant.fx:578 tints foliage by cDiffuseColor; grass
        # (prop_terrain_object.fxh:423) and decal detail (:289) never read it.
        self.assertTrue(wind.material_settings("Plant", {})["diffuseTint"])
        self.assertFalse(wind.material_settings("Grass", {})["diffuseTint"])
        self.assertFalse(wind.material_settings("Decal Detail", {})["diffuseTint"])

    def test_grass_material_drops_the_diffuse_colour(self):
        for prop_type, game, expected in (("Grass", "1800", [1.0, 1.0, 1.0, 1.0]),
                                          ("Plant", "1800", [1.2, 1.1, 1.0, 1.0]),
                                          ("Grass", "117", [1.2, 1.1, 1.0, 1.0])):
            factor = _patched_factor(prop_type, game, (1.2, 1.1, 1.0))
            self.assertEqual(factor, expected, (prop_type, game))

    def test_tint_map_record_uses_the_game_texture_size(self):
        import io
        from PIL import Image, PngImagePlugin
        info = PngImagePlugin.PngInfo()
        info.add_text("annoSourceSize", "256x256")
        stream = io.BytesIO()
        Image.new("RGBA", (1024, 1024), (128, 128, 128, 255)).save(stream, "PNG", pnginfo=info)
        settings = (("PROP_TINT_ENABLED", "1"), ("cPropTintTiling", "5.39"),
                    ("cPropTintIntensity", "0.54"), ("cPropTintTex", "field_noise_01.psd"))
        material = _patched_material("Plant", "1800", (1.0, 1.0, 1.0), settings,
                                     loader=lambda raw, cfg: stream.getvalue())
        tint = material["extras"]["annoRda"]["plantWind"]["propTint"]
        self.assertEqual(tint["size"], [256, 256])
        self.assertEqual((tint["tiling"], tint["intensity"]), (5.39, 0.54))
        self.assertIsInstance(tint["texture"], int)

    def test_package_merge_rebases_wind_and_water_maps(self):
        import package_glb
        material = {"extras": {"annoRda": {
            "plantWind": {"noiseTexture": 1, "propTint": {"texture": 2, "size": [256, 256]}},
            "water": {"flowTexture": 0, "foamTexture": 3, "noiseTexture": 4},
            "alphaFade": {"alphaTexture": 0, "heightTexture": 1}}}}
        extra = package_glb._rebase_material(material, 10)["extras"]["annoRda"]
        self.assertEqual(extra["plantWind"]["noiseTexture"], 11)
        self.assertEqual(extra["plantWind"]["propTint"]["texture"], 12)
        self.assertEqual(extra["plantWind"]["propTint"]["size"], [256, 256])
        self.assertEqual(extra["water"], {"flowTexture": 10, "foamTexture": 13, "noiseTexture": 14})
        self.assertEqual(extra["alphaFade"], {"alphaTexture": 10, "heightTexture": 11})
        self.assertEqual(material["extras"]["annoRda"]["water"]["flowTexture"], 0)  # copy

    def test_cached_glbs_follow_this_module(self):
        # glb_materials stores material_settings' record in the GLB: a change
        # here must invalidate converted GLBs like a glb_materials change.
        import anno_asset_browser
        self.assertIn("plant_wind_1800.py", anno_asset_browser.CONVERSION_MODULES)


class VertexData(unittest.TestCase):
    def model(self, mirror):
        model = SimpleNamespace(mirror_x=mirror, triangles=[])
        positions = [(0.0, 0.0, 0.0), (0.0, 5.0, 0.0), (1.0, 5.0, 0.0)]
        model.triangles = [((None, None, None), None, 1), ((None, None, None), None, 0)]
        wind.note_triangles(model, settings={"effect": "plant", "colorBoost": 3.0},
                            triangle_start=0, corners=[0, 1, 2],
                            positions=positions,
                            attributes=[(0.0,) * 4, (1.0, 0, 0, 0), (0.5, 0, 0, 0)],
                            matrix=placement(7.0, -2.0, scale_y=2.0, mirror=mirror))
        return model

    def test_corner_layout_and_mirror(self):
        model = self.model(mirror=True)
        floats = model.plant_wind[0]
        # The viewer placed the plant at x = -7: the game centre is +7.
        self.assertEqual(floats[:12], (7.0, -2.0, 0.0, 0.0, 2.0, 1.0, -1.0, 3.0,
                                       1.0, 1.0, 1.0, 0.0))     # no tint map: neutral
        self.assertEqual(floats[12:16], (0.0,) * 4)             # a_wind3: 117 only
        corner = wind.FLOATS_PER_CORNER
        self.assertEqual(floats[corner + 2:corner + 4], (5.0, 1.0))

    def test_block_order_follows_the_renderer(self):
        model = self.model(mirror=False)
        data = wind.vertex_data(model, [{"material": 0, "count": 3},
                                        {"material": 1, "count": 3}])
        self.assertEqual(len(data), 2 * 3 * wind.FLOATS_PER_CORNER)
        per_block = 3 * wind.FLOATS_PER_CORNER
        self.assertEqual(list(data[:per_block]), [0.0] * per_block)       # material 0: no wind
        self.assertEqual(data[per_block + 5], float(wind.MODE_PLANT))     # material 1: the plant

    def test_prop_tint_formula(self):
        # prop_plant.fx:491-505: uv = xz / size * tiling, v flipped,
        # tint = lerp(1, sample, intensity). A 1 x 2 map: top row 0.2, bottom 0.6.
        texture = (1, 2, [[(0.2, 0.2, 0.2, 1.0)], [(0.6, 0.6, 0.6, 1.0)]])
        # z = 0.5 m of a 2 m map -> v = 1 - 0.25 = 0.75 -> fy 1.0: the bottom row.
        tint = wind.prop_tint(texture, (1, 2), 1.0, 0.5, 0.0, 0.5)
        for channel in tint:
            self.assertAlmostEqual(channel, 1.0 + (0.6 - 1.0) * 0.5)
        # z = 0.75 m -> v = 0.625 -> fy 0.75: 25 % top, 75 % bottom.
        mixed = 0.25 * 0.2 + 0.75 * 0.6
        self.assertAlmostEqual(wind.prop_tint(texture, (1, 2), 1.0, 1.0, 0.0, 0.75)[0], mixed)
        # Tiling 2 halves the metres per repeat: z = 0.375 reads like z = 0.75.
        self.assertAlmostEqual(wind.prop_tint(texture, (1, 2), 2.0, 1.0, 0.0, 0.375)[0], mixed)

    def test_prop_tint_source(self):
        settings = {"PROP_TINT_ENABLED": "1", "cPropTintTiling": "5.39",
                    "cPropTintIntensity": "0.54",
                    "cPropTintTex": "data/graphics/shared_textures/noises/field_noise_01.psd"}
        self.assertEqual(wind.prop_tint_source(settings),
                         {"path": settings["cPropTintTex"], "tiling": 5.39, "intensity": 0.54})
        self.assertIsNone(wind.prop_tint_source({**settings, "PROP_TINT_ENABLED": "0"}))
        self.assertIsNone(wind.prop_tint_source({"PROP_TINT_ENABLED": "1"}))

    def test_tint_map_fills_the_corners_after_decoding(self):
        from PIL import Image
        image = Image.new("RGBA", (2, 2))
        image.putdata([(0, 0, 0, 255), (255, 255, 255, 255), (51, 102, 153, 255), (0, 0, 0, 255)])
        tint = {"texture": 4, "size": [2, 2], "tiling": 1.0, "intensity": 0.5}
        model = SimpleNamespace(mirror_x=True, triangles=[((None,) * 3, None, 3)])
        wind.note_triangles(model, settings={"effect": "plant", "colorBoost": 3.0,
                                             "propTint": tint},
                            triangle_start=0, corners=[0, 1, 2],
                            positions=[(0.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 2.0, 0.0)],
                            attributes=None, matrix=placement(0.5, 0.5, mirror=True))
        self.assertEqual(model.plant_wind[0][8:12], (1.0, 1.0, 1.0, 0.0))  # until decoded
        wind.apply_prop_tints(model, {3: image})
        # Drawn at viewer x -0.5, game x +0.5 -> u 0.25; z 0.5 -> v 0.75: the centre
        # of texel (0, 1) = (0.2, 0.4, 0.6), mixed halfway towards 1.
        corner = model.plant_wind[0][8:11]
        expected = [1.0 + (c / 255.0 - 1.0) * 0.5 for c in (51, 102, 153)]
        for got, want in zip(corner, expected):
            self.assertAlmostEqual(got, want, places=5)
        self.assertNotIn("plant_tint_pending", model.__dict__)

    def test_release_deletes_the_buffer_once(self):
        deleted = []
        gl = SimpleNamespace(glDeleteBuffers=lambda count, handle: deleted.append(count))
        state = wind.WindState()
        state.vbo, state.enabled = 9, True
        state.release(gl)
        state.release(gl)
        self.assertEqual(deleted, [1])
        self.assertFalse(state.enabled)

    def test_shaders_declare_the_uniforms(self):
        for source in (gl_viewer._VERTEX_SHADER, gl_viewer._SKINNED_VERTEX_SHADER,
                       gl_viewer._SHADOW_VERTEX_SHADER,
                       gl_viewer._SKINNED_SHADOW_VERTEX_SHADER):
            self.assertIn("plant_wind(", source.split("void main()")[1])
            for name in wind.UNIFORMS:
                self.assertRegex(source, rf" {name}(\[\d+\])?;")


# --- GL readback -----------------------------------------------------------

def _patched_factor(prop_type, game, color):
    """baseColorFactor glb_materials writes for one PRP material record."""
    material = _patched_material(prop_type, game, color)
    return [round(v, 6) for v in material["pbrMetallicRoughness"]["baseColorFactor"]]


def _patched_material(prop_type, game, color, settings=(), loader=None):
    """The glTF material glb_materials writes for one PRP material record."""
    import tempfile, glb_io, glb_materials
    record = {"name": "prop", "shader": -1, "enabled": "1", "diffuse": "", "color": color,
              "cutout": False, "alpha_mode": "", "alpha_cutoff": None, "double_sided": None,
              "material_source": "PRP", "prop_type": prop_type, "vertex_format": "",
              "prp_settings": settings, "uninterpreted_prp_fields": (), "texture_references": ()}
    doc = {"asset": {"version": "2.0"}, "buffers": [{"byteLength": 0}],
           "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "material": 0}]}],
           "materials": [{"pbrMetallicRoughness": {}}]}
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "m.glb")
        glb_io.write_glb_file(path, doc, b"")
        glb_materials.patch_glb_materials(path, [record], model_path="m.rdm",
                                          cfg_path="m.prp", game=game, texture_loader=loader)
        return glb_io.read_glb_file(path).doc["materials"][0]


_HARNESS_VS = """#version 330 core
layout(location = 0) in vec3 a_pos;
layout(location = 4) in vec3 a_normal;
""" + wind.GLSL + """
uniform int u_count;
flat out vec4 v_out;
void main() {
    v_out = vec4(plant_wind(a_pos, a_normal), @W@);
    gl_Position = vec4((float(gl_VertexID) + 0.5) / float(u_count) * 2.0 - 1.0, 0.0, 0.0, 1.0);
}
"""
_HARNESS_FS = """#version 330 core
flat in vec4 v_out;
out vec4 frag;
void main() { frag = v_out; }
"""
GL_POINTS = 0x0000


def _noise_texture(size=32):
    """A wrapping, smooth RGBA8 noise stand-in for cNoiseTex2.

    GPUs filter with a few bits of bilinear weight; between neighbours this
    close that costs < 1e-3 here, while a high-contrast random texture put
    1-3 % of the gust (filter precision, not formula) into the comparison.
    """
    rows = []
    for y in range(size):
        row = []
        for x in range(size):
            row.append(tuple(
                int(round(127.5 + 110.0 * math.sin(2.0 * math.pi * (x * (1 + c % 2) + y * (2 - c % 2))
                                                   / size + c)))
                for c in range(4)))
        rows.append(row)
    texels = [[tuple(c / 255.0 for c in texel) for texel in row] for row in rows]
    return rows, (size, size, texels)


def gl_host():
    """(Tk root, GLMeshRenderer) for a GL readback, or unittest.SkipTest."""
    if sys.platform != "win32":
        raise unittest.SkipTest("the viewer's GL host is Windows-only")
    try:
        import tkinter as tk
        root = tk.Tk()
    except Exception as exc:  # noqa: BLE001 - no display
        raise unittest.SkipTest(f"no Tk display: {exc}")
    root.withdraw()
    canvas = tk.Canvas(root, width=8, height=8)
    canvas.pack()
    root.update()
    try:
        return root, gl_viewer.GLMeshRenderer(canvas)
    except gl_viewer.GLUnavailable as exc:
        root.destroy()
        raise unittest.SkipTest(f"no OpenGL 3.3: {exc}")


def _upload_rgba(gl, rows, texture_filter):
    """A wrapping RGBA8 GL texture of *rows* (lists of 0-255 RGBA tuples)."""
    size = len(rows)
    pixels = bytes(c for row in rows for texel in row for c in texel)
    handle = ctypes.c_uint()
    gl.glGenTextures(1, ctypes.byref(handle))
    gl.glBindTexture(gl_viewer.GL_TEXTURE_2D, handle.value)
    gl.glTexImage2D(gl_viewer.GL_TEXTURE_2D, 0, gl_viewer.GL_RGBA8, len(rows[0]), size, 0,
                    gl_viewer.GL_RGBA, gl_viewer.GL_UNSIGNED_BYTE, pixels)
    for name, value in ((gl_viewer.GL_TEXTURE_MIN_FILTER, texture_filter),
                        (gl_viewer.GL_TEXTURE_MAG_FILTER, texture_filter),
                        (gl_viewer.GL_TEXTURE_WRAP_S, gl_viewer.GL_REPEAT),
                        (gl_viewer.GL_TEXTURE_WRAP_T, gl_viewer.GL_REPEAT)):
        gl.glTexParameteri(gl_viewer.GL_TEXTURE_2D, name, value)
    return handle.value


def gl_readback(test, renderer, corners, seconds, noise_rows=None,
                noise_filter=gl_viewer.GL_LINEAR, w="g_wind_boost", enabled=True,
                gust_rows=None, ambient=None, ripple=None, air=moved_air.STILL, more=""):
    """Moved (x, y, z, w) of each corner = (pos, normal, wind0, wind1
    [, wind2 [, wind3]]) through the viewer's GLSL; w is ``g_wind_boost``
    unless another GLSL expression is named. *ambient* overrides
    WindState.wind ((direction, strength)); *air*: the moved_air.Air of a blast;
    *more*: GLSL before the harness."""
    r = renderer
    gl = r.gl
    gl.make_current()
    program = r._build_program(_HARNESS_VS.replace("@W@", w).replace(
        "uniform int u_count;", more + "uniform int u_count;"), _HARNESS_FS,
                               "plant wind harness")
    count = len(corners)
    floats = []
    for position, normal, wind0, wind1, *extra in corners:
        floats += (list(position) + [0.0, 0.0] + list(normal) + list(wind0) + list(wind1)
                   + list(extra[0] if extra else (1.0, 1.0, 1.0, 0.0))
                   + list(extra[1] if len(extra) > 1 else (0.0,) * 4))
    data = (ctypes.c_float * len(floats))(*floats)
    vao, vbo = ctypes.c_uint(), ctypes.c_uint()
    gl.glGenVertexArrays(1, ctypes.byref(vao))
    gl.glBindVertexArray(vao)
    gl.glGenBuffers(1, ctypes.byref(vbo))
    gl.glBindBuffer(gl_viewer.GL_ARRAY_BUFFER, vbo)
    gl.glBufferData(gl_viewer.GL_ARRAY_BUFFER, ctypes.sizeof(data), data,
                    gl_viewer.GL_STATIC_DRAW)
    stride = 24 * 4
    for location, size, offset in ((0, 3, 0), (4, 3, 20), (5, 4, 32), (6, 4, 48), (7, 4, 64),
                                   (8, 4, 80)):
        gl.glEnableVertexAttribArray(location)
        gl.glVertexAttribPointer(location, size, gl_viewer.GL_FLOAT, 0, stride,
                                 ctypes.c_void_p(offset))
    noise = _upload_rgba(gl, noise_rows, noise_filter) if noise_rows is not None else 0
    gust = _upload_rgba(gl, gust_rows, noise_filter) if gust_rows is not None else 0
    ripple_tex = (_upload_rgba(gl, ripple["rows"], gl_viewer.GL_NEAREST)
                  if ripple is not None else 0)
    target, fbo = ctypes.c_uint(), ctypes.c_uint()
    gl.glGenTextures(1, ctypes.byref(target))
    gl.glBindTexture(gl_viewer.GL_TEXTURE_2D, target)
    gl.glTexImage2D(gl_viewer.GL_TEXTURE_2D, 0, gl_viewer.GL_RGBA32F, count, 1, 0,
                    gl_viewer.GL_RGBA, gl_viewer.GL_FLOAT, None)
    gl.glTexParameteri(gl_viewer.GL_TEXTURE_2D, gl_viewer.GL_TEXTURE_MIN_FILTER,
                       gl_viewer.GL_NEAREST)
    gl.glGenFramebuffers(1, ctypes.byref(fbo))
    gl.glBindFramebuffer(gl_viewer.GL_FRAMEBUFFER, fbo)
    gl.glFramebufferTexture2D(gl_viewer.GL_FRAMEBUFFER, gl_viewer.GL_COLOR_ATTACHMENT0,
                              gl_viewer.GL_TEXTURE_2D, target, 0)
    gl.glViewport(0, 0, count, 1)
    gl.glDisable(gl_viewer.GL_DEPTH_TEST)
    gl.glUseProgram(program)
    state = wind.WindState()
    state.enabled, state.seconds, state.air = enabled, seconds, air
    state.noise_texture, state.gust_texture = noise, gust
    state.wind = ambient or (wind.WIND_DIRECTION, wind.ambient_wind_strength())
    state.way = tuple(along * (state.wind[1] or 0.0) * seconds for along in state.wind[0])
    loc = {name: gl.glGetUniformLocation(program, name.encode()) for name in wind.UNIFORMS}
    state.bind(gl, loc, gl_viewer.GL_TEXTURE_2D, gl_viewer.GL_TEXTURE0, r._white)
    if ripple is not None:
        gl.glUniform1i(loc["u_ripple_on"], 1)
        gl.glUniform1f(loc["u_ripple_tiling"], ripple["tiling"])
        gl.glUniform1f(loc["u_ripple_speed"], ripple["speed"])
        gl.glUniform1f(loc["u_ripple_mesh_intensity"], ripple["mesh_intensity"])
        gl.glUniform1f(loc["u_ripple_normal_intensity"], ripple["normal_intensity"])
        gl.glUniform1i(loc["u_ripple_vertex_color"], ripple["vertex_color"])
        gl.glActiveTexture(gl_viewer.GL_TEXTURE0 + gl_viewer.WIND_RIPPLE_UNIT)
        gl.glBindTexture(gl_viewer.GL_TEXTURE_2D, ripple_tex)
        gl.glUniform1i(loc["u_wind_ripple"], gl_viewer.WIND_RIPPLE_UNIT)
    else:
        gl.glUniform1i(loc["u_ripple_on"], 0)
    gl.glUniform1i(gl.glGetUniformLocation(program, b"u_count"), count)
    gl.glDrawArrays(GL_POINTS, 0, count)
    out = (ctypes.c_float * (4 * count))()
    gl.glReadPixels(0, 0, count, 1, gl_viewer.GL_RGBA, gl_viewer.GL_FLOAT, out)
    gl.glBindFramebuffer(gl_viewer.GL_FRAMEBUFFER, 0)
    gl.glEnable(gl_viewer.GL_DEPTH_TEST)
    gl.glDeleteProgram(program)
    for handle in (noise, gust, ripple_tex, target.value):
        if handle:
            gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(handle)))
    gl.glDeleteFramebuffers(1, ctypes.byref(fbo))
    gl.glDeleteBuffers(1, ctypes.byref(vbo))
    gl.glDeleteVertexArrays(1, ctypes.byref(vao))
    test.assertEqual(gl.glGetError(), 0)
    return [tuple(out[i * 4:i * 4 + 4]) for i in range(count)]


class GLReadback(unittest.TestCase):
    """The viewer's GLSL moves vertices exactly as the CPU reference."""

    def setUp(self):
        shipped_fixtures.ambient_wind(self)

    @classmethod
    def setUpClass(cls):
        cls.root, cls.renderer = gl_host()

    @classmethod
    def tearDownClass(cls):
        cls.renderer.destroy()
        cls.root.destroy()

    def test_viewer_programs_compile_with_wind(self):
        renderer = self.renderer
        self.assertTrue(renderer.program and renderer.shadow_program)
        renderer._build_skin_program()
        self.assertTrue(renderer.skin_program)
        for name in wind.UNIFORMS[:3]:
            self.assertGreaterEqual(renderer._base_loc[name], 0, name)
            self.assertGreaterEqual(renderer.shadow_loc[name], 0, name)

    def readback(self, corners, seconds, noise_rows=None, noise_filter=gl_viewer.GL_LINEAR,
                 w="g_wind_boost", enabled=True, ripple=None):
        return gl_readback(self, self.renderer, corners, seconds, noise_rows, noise_filter,
                           w=w, enabled=enabled, ripple=ripple)

    def test_mode6_carries_c4b_without_sway(self):
        # Non-plant 117/1800 materials (material blend, wind ripple) use mode
        # 6: C4b R/A and the mirror sign reach the fragment, position is not
        # moved unless WIND_RIPPLES_ENABLED is on.
        corners = [
            ((3.0, 1.0, 4.0), (0.0, 1.0, 0.0), (0.0, 0.0, 2.0, 0.25),
             (1.0, 6.0, -1.0, 0.0), (1.0, 1.0, 1.0, 0.0), (0.0, 0.0, 0.25, 0.6)),
            ((3.0, 1.0, 4.0), (0.0, 1.0, 0.0), (0.0, 0.0, 0.0, 1.0),
             (1.0, 6.0, 1.0, 0.0), (1.0, 1.0, 1.0, 0.0), (0.0, 0.0, 1.0, 0.2)),
        ]
        got = self.readback(
            corners, 2.0, w="v_color_leaf + 10.0 * v_color_alpha + 100.0 * v_wind_mirror")
        self.assertEqual(got[0][:3], (3.0, 1.0, 4.0))
        self.assertAlmostEqual(got[0][3], 0.25 + 6.0 - 100.0, places=5)
        self.assertEqual(got[1][:3], (3.0, 1.0, 4.0))
        self.assertAlmostEqual(got[1][3], 1.0 + 2.0 + 100.0, places=5)

    def test_wind_ripple_vertex_offset_matches_functions_environment(self):
        # functions_environment.fxh ApplyWindRipplesVS: offset = product of
        # the two green channels (in -1..1), damped by LinearStep(0, 0.3,
        # positionOS.y), along the wind direction x mesh intensity x
        # min(windStrength, 1.5).  117 scales windStrength by C4b.a when
        # VERTEX_COLOR_WIND_RIPPLES_ENABLED is on.  A 1x1 g=1 texture gives
        # offset 1.
        rows = [[(255, 255, 255, 255)]]
        ripple = {"rows": rows, "tiling": 0.5, "speed": 2.0,
                  "mesh_intensity": 0.4, "normal_intensity": 0.2,
                  "vertex_color": 1}
        corners = [
            # game x = viewer x * mirror = 3 * -1 = -3
            ((3.0, 1.0, 4.0), (0.0, 1.0, 0.0), (0.0, 0.0, 0.2, 1.0),
             (1.0, 6.0, -1.0, 0.0), (1.0, 1.0, 1.0, 0.0), (0.0, 0.0, 1.0, 0.5)),
            # ground fade at 0.15 / 0.3 = 0.5
            ((3.0, 1.0, 4.0), (0.0, 1.0, 0.0), (0.0, 0.0, 0.15, 1.0),
             (1.0, 6.0, -1.0, 0.0), (1.0, 1.0, 1.0, 0.0), (0.0, 0.0, 1.0, 1.0)),
        ]
        got = self.readback(corners, 2.0, ripple=ripple)
        first = shipped_fixtures.WIND_STRENGTH * 0.5
        # LinearStep(0, 0.3, 0.2) = 2/3; viewer x = game x * mirror.
        delta = 0.4 * min(first, 1.5) * (0.2 / 0.3) * (-1.0)
        self.assertAlmostEqual(got[0][0], 3.0 + delta, places=4)
        self.assertAlmostEqual(got[0][1], 1.0, places=5)
        self.assertAlmostEqual(got[0][2], 4.0, places=5)
        second = shipped_fixtures.WIND_STRENGTH * 1.0
        delta2 = 0.4 * min(second, 1.5) * 0.5 * (-1.0)
        self.assertAlmostEqual(got[1][0], 3.0 + delta2, places=4)
        self.assertAlmostEqual(got[1][2], 4.0, places=5)

    def test_diffuse_colour_multiplies_linear_albedo(self):
        # model_common.fxh:325/385: Albedo = GammaToLinear(tex) * cDiffuseColor.
        # Multiplying before the decode raised the factor to the power 2.2
        # (1.18 drew as 1.44; DIFFUSE_ENABLED=0's 0.5 as 0.22).
        source = gl_viewer._FRAGMENT_SHADER
        self.assertIn("vec3 raw_diffuse = pow(max(tex.rgb, vec3(0.0)), vec3(2.2));", source)
        self.assertIn("vec3 albedo = raw_diffuse * tint * v_wind_boost;", source)
        self.assertIn("v_wind_tint.a > 0.0 ? u_factor.rgb * v_wind_tint.rgb : vec3(1.0)", source)
        self.assertNotIn("pow(max(c.rgb", source)

    def test_tint_mask_is_the_foliage_on_plants_only(self):
        # The fragment shader tints by cDiffuseColor where v_wind_tint > 0:
        # 1 off plants, the foliage mask on them, with the sway on or off.
        corners = [((0.0, 1.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0, foliage), (1.0, mode, 1.0, 3.0))
                   for mode, foliage in ((0, 0.0), (1, 0.0), (1, 0.7), (3, 0.25))]
        for enabled in (True, False):
            tints = [round(v[3], 5) for v in self.readback(corners, 2.0, w="v_wind_tint.a",
                                                         enabled=enabled)]
            self.assertEqual(tints, [1.0, 0.0, 0.7, 0.25], enabled)

    def test_tint_colour_reaches_the_fragment(self):
        tint = (0.7, 0.85, 1.1, 0.0)
        corners = [((0.0, 1.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0, 0.6), (1.0, mode, 1.0, 3.0), tint)
                   for mode in (1, 0)]
        out = self.readback(corners, 1.0, w="v_wind_tint.r")
        self.assertAlmostEqual(out[0][3], 0.7, places=5)
        self.assertAlmostEqual(out[1][3], 1.0, places=5)   # no plant: neutral
        out = self.readback(corners, 1.0, w="v_wind_tint.b")
        self.assertAlmostEqual(out[0][3], 1.1, places=5)

    def corners(self, rng, mode, mirror):
        result = []
        for _ in range(24):
            game = (rng.uniform(-40, 40), rng.uniform(0, 6), rng.uniform(-40, 40))
            normal = (rng.uniform(-1, 1), rng.uniform(-1, 1), rng.uniform(-1, 1))
            length = math.sqrt(sum(c * c for c in normal))
            normal = tuple(c / length for c in normal)
            # Small centres keep Rand's sin argument where float32 and
            # double agree (the hash itself is precision-dependent).
            centre = (rng.uniform(-0.05, 0.05), rng.uniform(-0.05, 0.05))
            pos_os_y, foliage, scale_y = rng.uniform(0, 5), rng.random(), rng.uniform(0.5, 1.5)
            viewer = (game[0] * mirror,) + game[1:]
            viewer_normal = (normal[0] * mirror,) + normal[1:]
            result.append((viewer, viewer_normal, (centre[0], centre[1], pos_os_y, foliage),
                           (scale_y, float(mode), mirror, 3.0), game, normal))
        return result

    def expected(self, corner, seconds, noise=None, sampler=wind.sample_bilinear):
        _viewer, _n, wind0, wind1, game, normal = corner
        centre, pos_os_y, foliage = wind0[:2], wind0[2], wind0[3]
        scale_y, mode, mirror, boost_factor = wind1
        boost = 1.0
        if mode == wind.MODE_FIELD:
            moved, boost = wind.field_wind_offset(game, pos_os_y, scale_y, boost_factor,
                                                  seconds, noise, sampler=sampler)
        elif mode == wind.MODE_GRASS:
            moved = wind.wind_offset(game, pos_os_y, centre, (1.0, 0.0, 0.0),
                                     0.05 * scale_y * pos_os_y, 0.4 * scale_y * 8.0, seconds)
        else:
            moved = wind.wind_offset(game, pos_os_y, centre, normal,
                                     0.06 * scale_y * foliage, 0.25 * scale_y, seconds)
        return (moved[0] * mirror, moved[1], moved[2], boost)

    def check(self, mode, mirror, seconds, noise_rows=None, noise=None, tolerance=2e-4,
              nearest=False):
        rng = random.Random(mode * 10 + int(mirror > 0))
        corners = self.corners(rng, mode, mirror)
        got = self.readback([c[:4] for c in corners], seconds, noise_rows,
                            gl_viewer.GL_NEAREST if nearest else gl_viewer.GL_LINEAR)
        sampler = wind.sample_nearest if nearest else wind.sample_bilinear
        worst = 0.0
        moved = 0.0
        for corner, value in zip(corners, got):
            want = self.expected(corner, seconds, noise, sampler)
            worst = max(worst, max(abs(a - b) for a, b in zip(want, value)))
            moved = max(moved, max(abs(a - b) for a, b in zip(want[:3], corner[0])))
        self.assertLess(worst, tolerance, f"mode {mode} mirror {mirror}: GL vs CPU {worst}")
        self.assertGreater(moved, 1e-3, "the reference must actually move vertices")
        return worst

    def test_plant_matches_reference(self):
        for mirror in (1.0, -1.0):
            for seconds in (1.3, 12.25, 47.9):
                self.check(wind.MODE_PLANT, mirror, seconds)

    def test_the_waves_of_a_blast_blow_as_they_do_for_cloth(self):
        air = moved_air.Air((moved_air.Wave(1.0, -2.0, 0.35, 16.0),
                             moved_air.Wave(-4.0, 3.0, 0.9, 7.0)), 12.0)
        corners = [c[:4] for c in self.corners(random.Random(5), wind.MODE_FIELD, -1.0)]
        ambient = (0.6, 0.8), 0.5
        for axis, name in enumerate("xy"):
            got = gl_readback(self, self.renderer, corners, 2.0, ambient=ambient, air=air,
                              w=f"g_wind.{name} * g_wind.z")
            for corner, value in zip(corners, got):
                (x, _y, z), blown = corner[0], ambient[0][axis] * ambient[1]
                self.assertAlmostEqual(value[3], blown + air.push(-x, z)[axis], 3)

    def test_the_waves_carry_smoke_by_its_age(self):
        air = moved_air.Air((moved_air.Wave(1.0, -2.0, 0.6, 16.0),
                             moved_air.Wave(-4.0, 3.0, 1.4, 7.0)), 12.0)
        corners = [c[:4] for c in self.corners(random.Random(6), wind.MODE_NONE, 1.0)]
        for age in (0.1, 0.5, 9.0):
            for axis, name in enumerate("xy"):
                got = gl_readback(self, self.renderer, corners, 2.0, air=air,
                                  more=moved_air.DRIFT_GLSL, w=f"wave_drift(a_pos.xz, {age}).{name}")
                for corner, value in zip(corners, got):
                    x, _y, z = corner[0]
                    self.assertAlmostEqual(value[3], air.drift(x, z, age)[axis], 3)

    def test_the_seeds_of_a_broken_wall_are_the_same_on_the_card(self):
        glsl = shards.GLSL.replace("flat in", "uniform").replace("in vec3 v_in", "uniform vec3 v_in")
        corners = [c[:4] for c in self.corners(random.Random(6), wind.MODE_NONE, 1.0)][:2]
        for chunk in range(7):
            for axis in range(3):
                got = gl_readback(self, self.renderer, corners, 2.0, more=glsl,
                                  w=f"cell_chance({chunk}, {axis})")
                self.assertAlmostEqual(got[0][3], shards.by_chance(0, chunk, axis), 5)

    def test_grass_matches_reference(self):
        self.check(wind.MODE_GRASS, -1.0, 3.7)
        self.check(wind.MODE_GRASS, 1.0, 20.1)

    def test_field_wind_matches_reference(self):
        rows, noise = _noise_texture()
        for seconds in (0.4, 2.6, 9.1):
            # Nearest texels: the formula alone, no filtering in the way.
            self.check(wind.MODE_FIELD, -1.0, seconds, rows, noise, tolerance=2e-4,
                       nearest=True)
            self.check(wind.MODE_FIELD, 1.0, seconds, rows, noise, tolerance=2e-4,
                       nearest=True)

    def test_field_wind_with_filtered_noise(self):
        # The viewer samples linearly like the game; GPUs keep only a few
        # bits of bilinear weight, measured here at < 1 % of a 2 m gust.
        rows, noise = _noise_texture()
        for seconds in (0.4, 2.6, 9.1):
            self.check(wind.MODE_FIELD, -1.0, seconds, rows, noise, tolerance=0.03)


if __name__ == "__main__":
    unittest.main()
