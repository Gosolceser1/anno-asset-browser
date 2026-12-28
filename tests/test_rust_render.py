"""The renderer in Rust (rust/render) draws what gl_viewer draws.

The pictures are compared in one context, in a window that is never shown. That needs the
library which `cargo build --release -p anno_render --example beside_python` makes; without it
(ANNO_BESIDE_PYTHON: its path) only the shaders' texts are compared.
"""
import ctypes
import math
import os
import random
import struct
import sys
import tkinter as tk
import unittest
from array import array
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "app"))

from PIL import Image  # noqa: E402

import banding_1800  # noqa: E402
import gl_banding  # noqa: E402
import gl_bloom  # noqa: E402
import gl_color_grade  # noqa: E402
import gl_ground_grid  # noqa: E402
import gl_hdr  # noqa: E402
import gl_shader_versions  # noqa: E402
import gl_shadow_partitions  # noqa: E402
import gl_sun_shadow  # noqa: E402
import gl_targets  # noqa: E402
import gl_viewer  # noqa: E402
import lamp_grid  # noqa: E402
import shadow_partitions_117  # noqa: E402
import shadow_partitions_1800  # noqa: E402
import shadow_rules  # noqa: E402
import shared_geometry  # noqa: E402

SHADERS = ROOT / "rust" / "render" / "shaders"
BESIDE = Path(os.environ.get("ANNO_BESIDE_PYTHON", ROOT / "rust" / "target" / "release"
                             / "examples" / "beside_python.dll"))
ACROSS, DOWN = 320, 240
GL_ACTIVE_UNIFORMS = 0x8B86
GL_TEXTURE_BINDING_2D, GL_RGBA8 = 0x8069, 0x8058
# How it is read: smaller, larger, past the sides, the last size, seen from the side.
TEXTURE_SETTINGS = 0x2801, 0x2800, 0x2802, 0x2803, 0x813D, 0x84FE
TEXTURE_SIZE = 0x1000, 0x1001, 0x1003        # across, down, the format
INTS, FLOATS, UINTS4, MATRICES3, MATRICES4 = range(5)
KINDS = {                       # GLSL type -> what it is for rust/render, numbers of one
    0x1406: (FLOATS, 1), 0x8B50: (FLOATS, 2), 0x8B51: (FLOATS, 3), 0x8B52: (FLOATS, 4),
    0x1404: (INTS, 1), 0x8B53: (INTS, 2), 0x8B54: (INTS, 3), 0x8B56: (INTS, 1),
    0x8DC8: (UINTS4, 4), 0x8B5B: (MATRICES3, 9), 0x8B5C: (MATRICES4, 16)}

# The numbers of a game that every material has to bring: usual.rs knows none.
BRINGS = ("u_glass_reflectivity", "u_fade_range", "u_ripple_tiling", "u_ripple_speed",
          "u_ripple_mesh_intensity", "u_ripple_normal_intensity")

# Made up: the program reads a game's from its files.
RULES = shadow_rules.ShadowRules(
    bias_scale=2.0 ** -11, bias_power=0.5, slope_scale=0.5, slope_power=3.0, model_offset=0.25,
    plant_offset=0.0, depth_margin=8.0, samples=())
PUSH = RULES.caster_offset({})
HALF = 3.0              # of the scene that the shadow map covers
# How the map is cut, made up as well; the numbers go to Rust in this order.
CUT = {"map_size": 1024, "most": 4, "step": 0.25, "one": 1.0, "look_range": 1.25,
       "look_power": 2.0, "half": 0.5, "farthest": 200.0, "overlap": 1.25,
       "unused_split": 9999.0, "nearest": 1.0, "empty_depth": 1.0, "plane_limit": 0.0078125,
       "margin": 4.0}
CUTS = {
    1800: shadow_partitions_1800.PartitionRules1800(
        parts=4, **CUT, short_count=4, short_part=0, short_factor=0.75),
    # The last part begins in the middle of the heap: else no pixel asks it.
    117: shadow_partitions_117.PartitionRules117(
        parts=4, **{**CUT, "empty_depth": 0.0009765625}, volume_share=0.03125, volume_start=0.5,
        sky_fall=0.0625)}
NOISE = shadow_partitions_117.Noise(
    (16, 8), bytes(random.Random(12).randrange(256) for _ in range(16 * 8)))

BEHIND = 0.25, 0.375, 0.5       # the colour where nothing is
NOISE_STRENGTH = 0.0625


class TextTests(unittest.TestCase):
    def test_both_programs_have_the_same_shaders(self):
        for name, text in (("scene.vert", gl_viewer._VERTEX_SHADER),
                           ("scene_skinned.vert", gl_viewer._SKINNED_VERTEX_SHADER),
                           ("scene.frag", gl_viewer._FRAGMENT_SHADER),
                           ("depth.vert", gl_viewer._SHADOW_VERTEX_SHADER),
                           ("depth_skinned.vert", gl_viewer._SKINNED_SHADOW_VERTEX_SHADER),
                           ("depth.frag", gl_viewer._SHADOW_FRAGMENT_SHADER),
                           ("screen.vert", gl_viewer._POST_VERTEX_SHADER),
                           ("finish.frag", finish_shader())):
            self.assertTrue(shader(name) == text,
                            f"{name} is not the text of gl_viewer: write it anew")


PIECES = {"@GROUND@": "ground", "@GRADE@": "grade", "@COLOR@": "color", "@HEAD@": "bloom_head",
          "@SCENE@": "bloom_scene"}      # in the shaders of Rust -> the file that takes its place


def shader(name):
    """A shader of Rust with its pieces in their places."""
    own = (SHADERS / name).read_text("utf-8")
    for mark, piece in PIECES.items():
        own = own.replace(mark, (SHADERS / f"{piece}.glsl").read_text("utf-8"))
    return own


def finish_shader():
    """The text that gl_hdr makes its programs of."""
    text = gl_hdr.COMPOSITE_FRAGMENT_SHADER
    for mark, part in (("@TONEMAP@", gl_viewer._TONEMAP_GLSL),
                       ("@COLOR_GRADE@", gl_color_grade.COLOR_GRADE_GLSL),
                       ("@BLOOM@", gl_bloom.APPLY_GLSL), ("@BANDING@", gl_banding.GLSL),
                       ("@GROUND@", gl_ground_grid.GLSL)):
        text = text.replace(mark, part)
    return text


def as_floats(numbers):
    """*numbers* with the digits that Rust is told: both programs start from the same."""
    return list(array("f", numbers))


def packed(numbers, kind):
    return struct.pack(f"<I{len(numbers)}{kind}", len(numbers), *numbers)


@unittest.skipUnless(BESIDE.is_file(), "the library beside_python is not built")
class PictureTests(unittest.TestCase):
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
        cls.addClassCleanup(cls.root.destroy)
        cls.addClassCleanup(cls.renderer.destroy)
        gl, c = cls.renderer.gl, ctypes
        gl.client_size = lambda: (ACROSS, DOWN)     # the window has a rim
        gl._ext("glGetActiveUniform", None, c.c_uint, c.c_uint, c.c_int, c.c_void_p, c.c_void_p,
                c.c_void_p, c.c_char_p)
        for name in ("glGetUniformfv", "glGetUniformiv", "glGetUniformuiv"):
            gl._ext(name, None, c.c_uint, c.c_int, c.c_void_p)
        cls.library = c.CDLL(str(BESIDE))
        cls.library.beside_python_draw.argtypes = c.c_char_p, c.c_size_t
        cls.library.beside_python_draw.restype = c.c_int64
        cls.library.beside_python_texture.argtypes = (
            c.c_char_p, c.c_size_t, c.c_uint, c.c_uint, c.c_float)
        cls.library.beside_python_texture.restype = c.c_uint
        cls.library.beside_python_error.argtypes = c.c_char_p, c.c_size_t
        cls.library.beside_python_error.restype = c.c_size_t

    def settings(self):
        """All settings of the program in use, as the card has them: name -> packed."""
        gl, program, count = self.renderer.gl, self.renderer.program, ctypes.c_int()
        gl.glGetProgramiv(program, GL_ACTIVE_UNIFORMS, ctypes.byref(count))
        found = {}
        for number in range(count.value):
            length, size, kind = ctypes.c_int(), ctypes.c_int(), ctypes.c_uint()
            text = ctypes.create_string_buffer(256)
            gl.glGetActiveUniform(program, number, 256, ctypes.byref(length),
                                  ctypes.byref(size), ctypes.byref(kind), text)
            name = text.value.decode().removesuffix("[0]")
            place = gl.glGetUniformLocation(program, name.encode())
            if place < 0:
                continue        # in a block
            # A sampler of any sort is set to the number of a unit.
            what, parts = KINDS.get(kind.value, (INTS, 1))
            values = []
            for at in range(size.value):
                own = gl.glGetUniformLocation(program, f"{name}[{at}]".encode()) if (
                    size.value > 1) else place
                room = ((ctypes.c_float if what not in (INTS, UINTS4) else ctypes.c_uint
                         if what == UINTS4 else ctypes.c_int) * 16)()
                {INTS: gl.glGetUniformiv, UINTS4: gl.glGetUniformuiv}.get(
                    what, gl.glGetUniformfv)(program, own, room)
                values += room[:parts]
            letter = {INTS: "i", UINTS4: "I"}.get(what, "f")
            found[name] = (struct.pack("<I", len(name)) + name.encode()
                           + struct.pack("<II", what, parts) + packed(values, letter))
        return found

    def bound(self):
        """The unit and the texture of each that is bound, without the bones."""
        gl, found = self.renderer.gl, []
        for unit in range(gl_viewer.LAST_TEXTURE_UNIT + 1):
            gl.glActiveTexture(gl_viewer.GL_TEXTURE0 + unit)
            texture = ctypes.c_int()
            gl.glGetIntegerv(GL_TEXTURE_BINDING_2D, ctypes.byref(texture))
            if texture.value and unit not in (1, gl_viewer.BONE_TEXTURE_UNIT):
                found += (unit, texture.value)
        gl.glActiveTexture(gl_viewer.GL_TEXTURE0)
        return found

    @staticmethod
    def heap(count):
        """Triangles here and there in six materials: corners, texture places, normals."""
        chance = random.Random(3)
        triangles, normals = [], []
        for number in range(count):
            middle = [chance.uniform(-2.0, 2.0) for _ in range(3)]
            triangles.append((tuple(tuple(at + chance.uniform(-0.7, 0.7) for at in middle)
                                    for _corner in range(3)),
                              tuple((chance.random(), chance.random()) for _ in range(3)),
                              number * 6 // count))
            turn = chance.uniform(0.0, math.tau)
            normals.append(((math.sin(turn), math.cos(turn), 0.0),) * 3)
        return triangles, normals

    @staticmethod
    def model(triangles, normals, **others):
        return SimpleNamespace(**{
            "skin": None, "vertex_skin": (), "shared_runs": (), "triangle_normals": normals,
            "triangles": triangles, "materials": set(range(6)),
            "material_factors": {1: (1.0, 0.4, 0.3, 1.0), 4: (0.6, 1.0, 0.8, 0.5)},
            "material_alpha": {2: "MASK", 4: "BLEND"},
            "material_alpha_cutoffs": {2: 0.4}, "material_info": {3: {"double_sided": True}},
            **others})

    def picture(self, chance, size=16):
        image = Image.new("RGBA", (size, size))
        image.putdata([tuple(chance.randrange(256) for _ in range(4))
                       for _ in range(size * size)])
        return image

    def compare(self, model, bones=(), shadow=(), game=None, down=0.0, samples=None):
        """*down*: how far the camera looks downwards. *samples*: of a pixel, when light is made
        into colours in a pass of its own."""
        renderer, chance = self.renderer, random.Random(8)
        gl = renderer.gl
        renderer.upload(model)
        renderer.set_textures({at: self.picture(chance) for at in range(5)})
        renderer.set_material_maps(
            {"normal": {1: self.picture(chance), 4: self.picture(chance)},
             "metallic_roughness": {4: self.picture(chance)}},
            {1: {"has_normal": 1, "gloss": 0.6},
             3: {"uv_scroll": 0.3},
             4: {"has_normal": 1, "has_mr": 1, "gloss": 0.9},
             5: {"metallic": 0.8, "gloss": 0.7, "emissive": (0.1, 0.2, 0.0)}})
        renderer.scroll_seconds = 4.7
        renderer._hidden = frozenset()
        lamps = lamp_grid.LampGrid(gl)
        lamps.attach(renderer.program)
        self.addCleanup(lamps.destroy)
        target = gl_targets.RenderTarget(gl, GL_RGBA8)
        self.assertEqual(target.ensure(ACROSS, DOWN), 0)
        self.addCleanup(target.release)
        near, far, seen = 0.5, 50.0, 1.6
        proj = [seen * DOWN / ACROSS, 0.0, 0.0, 0.0, 0.0, seen, 0.0, 0.0,
                0.0, 0.0, (far + near) / (near - far), -1.0,
                0.0, 0.0, 2.0 * far * near / (near - far), 0.0]
        for game_light, turn in ((0, 0.0), (1, 2.5), (2, 4.0)):
            across, along = math.cos(turn), math.sin(turn)
            up, ahead = math.cos(down), math.sin(down)
            view = [across, ahead * along, up * along, 0.0, 0.0, up, -ahead, 0.0,
                    -along, ahead * across, up * across, 0.0, 0.1, 0.2, -6.0, 1.0]
            proj, view = as_floats(proj), as_floats(view)
            with self.subTest(game_light=game_light):
                if bones:       # Rust has put its own in their unit
                    renderer.set_bones(bones)
                gl.glUseProgram(renderer.program)
                light = self.lights(game_light)
                self.shine(gl, renderer.loc, light, view, proj)
                if shadow:
                    self.cast(shadow, light["u_sun_dir"], proj, view, game)
                theirs = self.drawn(target, lambda view=view, light=light: self.finished(
                    target, light, samples, lambda: self.by_python(view)))
                told = self.told(view, bones, proj, light, shadow, game, samples)
                self.spoil(gl)
                ours = self.drawn(target, lambda told=told: self.by_rust(told))
                self.assertEqual(gl.glGetError(), 0)
                self.assertGreater(len(set(struct.iter_unpack("4B", theirs))), 500)
                worst = max(map(abs, map(int.__sub__, theirs, ours)))
                self.assertEqual(worst, 0, f"largest difference {worst} of 255")

    @staticmethod
    def spoil(gl):
        """Leave the context as another part of a program could."""
        gl.glUseProgram(0)
        gl.glBindVertexArray(0)
        for number in range(9, 16):
            gl.glVertexAttrib4f(number, 1.0, 1.0, 1.0, 1.0)
        gl.glEnable(gl_viewer.GL_CULL_FACE)
        gl.glEnable(gl_viewer.GL_BLEND)
        gl.glEnable(gl_viewer.GL_POLYGON_OFFSET_FILL)

    def on_the_card(self, texture):
        """How *texture* is read and the pixels of all its sizes."""
        gl, found = self.renderer.gl, []
        gl.glActiveTexture(gl_viewer.GL_TEXTURE0)
        gl.glBindTexture(gl_viewer.GL_TEXTURE_2D, texture)
        for what in TEXTURE_SETTINGS:
            value = ctypes.c_float()
            gl.glGetTexParameterfv(gl_viewer.GL_TEXTURE_2D, what, ctypes.byref(value))
            found.append(value.value)
        for level in range(10):
            sizes = []
            for what in TEXTURE_SIZE:
                value = ctypes.c_int()
                gl.glGetTexLevelParameteriv(gl_viewer.GL_TEXTURE_2D, level, what,
                                            ctypes.byref(value))
                sizes.append(value.value)
            pixels = (ctypes.c_ubyte * (4 * sizes[0] * sizes[1]))()
            if sizes[0]:
                gl.glGetTexImage(gl_viewer.GL_TEXTURE_2D, level, 0x1908, 0x1401, pixels)
            found.append((sizes, bytes(pixels)))
        return found

    def test_the_same_textures(self):
        renderer, chance = self.renderer, random.Random(9)
        gl, c = renderer.gl, ctypes
        gl._core("glGetTexParameterfv", None, c.c_uint, c.c_uint, c.c_void_p)
        gl._core("glGetTexLevelParameteriv", None, c.c_uint, c.c_int, c.c_uint, c.c_void_p)
        gl._core("glGetTexImage", None, c.c_uint, c.c_int, c.c_uint, c.c_uint, c.c_void_p)
        limit = 8.0
        renderer.max_anisotropy = limit
        renderer.__dict__.pop("_max_anisotropy", None)
        plain = self.picture(chance)
        made = {"picture": (plain, plain.tobytes(), plain.size)}
        for name, levels in ((b"DXT1", 5), (b"DXT5", 3), (b"ATI2", 1)):
            header = bytearray(128)
            struct.pack_into("<4sI4xII", header, 0, b"DDS ", 124, 0, 0)
            struct.pack_into("<II", header, 12, 16, 16)
            struct.pack_into("<I", header, 28, levels)
            struct.pack_into("<I4s", header, 80, 4, name)
            count = sum(max(1, (16 >> level) // 4) ** 2 for level in range(levels))
            file = bytes(header) + chance.randbytes(count * (8 if name == b"DXT1" else 16))
            image = Image.new("RGBA", (16, 16))
            image.anno_dds = file
            made[f"{name}, {levels}"] = image, file, (0, 0)
        for name, (image, own, size) in made.items():
            with self.subTest(name):
                theirs = renderer._upload_texture(image)
                ours = self.library.beside_python_texture(own, len(own), *size, limit)
                self.assertNotIn(0, (theirs, ours))
                self.assertEqual(self.on_the_card(theirs), self.on_the_card(ours))
                self.assertEqual(gl.glGetError(), 0)
                gl.glDeleteTextures(2, (c.c_uint * 2)(theirs, ours))

    def test_the_same_picture_of_what_stands(self):
        triangles, normals = self.heap(240)
        self.compare(self.model(triangles, normals))

    def test_the_same_shadow_of_the_sun(self):
        for rows in ((), ((0.3, -0.2), (-0.5, 0.4), (0.1, 0.7))):
            with self.subTest(rows=len(rows)):
                triangles, normals = self.heap(240)
                self.compare(self.model(triangles, normals), shadow=(2.5, 9, rows))

    def test_the_same_shadow_cut_over_the_view(self):
        triangles, normals = self.heap(240)
        for game in CUTS:
            for alphas, down in (({2: "MASK", 4: "BLEND"}, 0.0), ({2: "MASK"}, 0.0),
                                 ({2: "MASK", 4: "BLEND"}, 0.75)):
                with self.subTest(game=game, see_through=4 in alphas, down=down):
                    self.compare(self.model(triangles, normals, material_alpha=alphas),
                                 shadow=(2.5, 9, ()), game=game, down=down)

    def test_the_same_colours_made_of_light(self):
        triangles, normals = self.heap(240)
        for samples in (0, 4, 8):
            with self.subTest(samples=samples):
                self.compare(self.model(triangles, normals), samples=samples)

    def test_the_same_picture_of_glass_and_decals(self):
        triangles, normals = self.heap(240)
        names = {kind: name for name, kind in gl_viewer.SHADER_KINDS.items()}
        self.compare(self.model(triangles, normals, material_info={
            2: {"shader_name": names[2]}, 5: {"shader_name": names[3]}}))

    def test_the_same_picture_over_moved_ground(self):
        triangles, normals = self.heap(240)
        chance = random.Random(5)
        self.compare(self.model(triangles, normals, corner_grounds=[
            chance.random() for _ in range(720)]))

    def test_the_same_picture_of_copies_on_bones(self):
        triangles, normals = self.heap(240)
        first, own = triangles[:40], normals[:40]       # material 0, three times
        triangles, normals = first * 3 + triangles[40:], own * 3 + normals[40:]
        chance = random.Random(6)
        records = []
        for corner in range(len(triangles) * 3):
            many = 4 if corner % 5 else 9
            weights = sorted((chance.random() for _ in range(many)), reverse=True)
            records.append((tuple(range(many)), tuple(at / sum(weights) for at in weights)))
        records[120:360] = records[:120] * 2
        skins = shared_geometry.CornerSkins()
        skins.extend(records[:120])
        skins.repeat(0, 120, 9)
        skins.repeat(0, 120, 18)
        skins.extend(records[360:])
        runs = [shared_geometry.Run(40 * at, 40, 0, 9 * at) for at in range(3)]
        bones = []
        for number in range(300):           # more than one row of the texture
            turn = 0.1 * number
            bones.append([math.cos(turn), 0.0, -math.sin(turn), 0.0, 0.0, 1.0, 0.0, 0.0,
                          math.sin(turn), 0.0, math.cos(turn), 0.0,
                          0.05 * number, 0.02 * number, 0.0, 1.0])
        own = self.model(triangles, normals, skin=object(), vertex_skin=skins, shared_runs=runs)
        self.compare(own, bones)
        self.compare(own, bones, (2.0, 7, ()))
        self.compare(own, bones, (2.0, 7, ()), 117)
        self.assertEqual([block["copies"] for block in self.renderer.blocks], [3] + [1] * 5)

    @staticmethod
    def lights(game_light):
        """The numbers of a light, made up: name in the shader -> numbers, in the order that
        rust/render/examples reads them."""
        chance = random.Random(game_light)
        across, up, along = (chance.uniform(0.2, 1.0) for _ in range(3))
        length = math.hypot(across, up, along)
        sun = as_floats((across / length, up / length, along / length))
        some = [round(chance.uniform(0.2, 1.0), 3) for _ in range(24)]
        glows = [1.0, 1.0] if not game_light else [0.7, 0.4]
        return {"u_game_light": [game_light],
                "u_sh": [0.5 / (1 + at) for at in range(27)],
                "u_sun_dir": sun, "u_sun_col": some[:3], "u_spec_col": some[3:6],
                "u_lgt_ambient": some[6:9], "u_water_sun": sun, "u_scatter_sun": some[9:12],
                "u_env": some[12:21], "u_sun_ao": some[21:22], "u_spec_occ": some[22:23],
                "u_ao_intensity": some[23:], "u_exposure": [1.5], "u_tm_max": [1.4],
                "u_tm_white": [1.3], "u_glow_brightness": glows[:1],
                "u_night_glow_brightness": glows[1:], "u_day_ratio": [0.6]}

    @staticmethod
    def shine(gl, loc, light, view, proj):
        """As in GLMeshRenderer.render."""
        gl.glUniformMatrix4fv(loc["u_proj"], 1, 0, (ctypes.c_float * 16)(*proj))
        gl.glUniformMatrix4fv(loc["u_view"], 1, 0, (ctypes.c_float * 16)(*view))
        gl.glUniform3f(loc["u_light"], *(
            sum(view[4 * k + row] * light["u_sun_dir"][k] for k in range(3)) for row in range(3)))
        gl.glUniform1f(loc["u_env_max_lod"], 8.0)
        gl.glUniform1i(loc["u_shadow_samples"], 1)
        for name, values in light.items():
            place = loc[name]
            if name == "u_game_light":
                gl.glUniform1i(place, *values)
            elif len(values) == 1:
                gl.glUniform1f(place, *values)
            else:
                gl.glUniform3fv(place, len(values) // 3, (ctypes.c_float * len(values))(*values))

    def cast(self, shadow, sun, proj, view, game):
        """Python's shadow map for the pictures that follow, and its settings."""
        renderer, gl = self.renderer, self.renderer.gl
        radius, samples, rows = shadow
        renderer._shadow_numbers = {gl_viewer.shader_sources.current_game(): RULES}
        renderer._camera = lambda _viewer: (proj, view, 1.0)
        renderer._sun_dir, renderer._shadow_key = tuple(sun), None
        gl.glBindVertexArray(renderer.vao)      # as in render: the test before may have left none
        parts = None
        if game:
            parts = gl_shadow_partitions.SunShadowParts(
                renderer, CUTS[game], NOISE, gl_viewer._POST_VERTEX_SHADER, print)
            self.addCleanup(parts.destroy)
        renderer._sun_parts = lambda _viewer, _light: parts
        renderer._update_shadow_map(SimpleNamespace(center=(0.0,) * 3, radius=HALF))
        self.assertTrue(renderer._sun_map)
        if game:
            self.assertIsNotNone(renderer._sun_frame)
            self.assertGreater(parts.frame.count, 1)
            self.assertGreater(sum(box is not None for box in parts.frame.boxes), 1)
        gl.glUseProgram(renderer.program)
        gl_sun_shadow.SunLook(
            renderer._sun_map, renderer._shadow_vp, renderer._shadow_bias,
            renderer._sun_frame, DOWN, ()).bind(
                gl, renderer.loc, 1, radius, samples, rows)

    @staticmethod
    def numbers_of(shadow, sun):
        """What rust/render/examples makes the same shadow of."""
        if not shadow:
            return ()
        radius, samples, rows = shadow
        return (RULES.bias_scale, RULES.bias_power, RULES.slope_power, RULES.depth_margin, *sun,
                HALF, radius, samples, *(at for row in rows for at in row))

    @staticmethod
    def cut_of(game):
        """How rust/render/examples is to cut the map; nothing: one box."""
        if not game:
            return ()
        rules = CUTS[game]
        own = ((rules.short_count, rules.short_part, rules.short_factor) if game == 1800 else
               (rules.volume_share, rules.volume_start, rules.sky_fall))
        return (ACROSS, DOWN, *NOISE.size, game, *(getattr(rules, name) for name in CUT), *own,
                *NOISE.texels)

    def drawn(self, target, draw):
        gl = self.renderer.gl
        gl.glBindFramebuffer(gl_viewer.GL_FRAMEBUFFER, target.fbo)
        gl.glViewport(0, 0, ACROSS, DOWN)
        gl.glDepthMask(1)
        gl.glClearColor(0.0, 0.0, 0.0, 0.0)
        gl.glClear(gl_viewer.GL_COLOR_BUFFER_BIT | gl_viewer.GL_DEPTH_BUFFER_BIT)
        draw()
        pixels = (ctypes.c_ubyte * (ACROSS * DOWN * 4))()
        gl.glReadPixels(0, 0, ACROSS, DOWN, 0x1908, 0x1401, pixels)
        gl.glBindFramebuffer(gl_viewer.GL_FRAMEBUFFER, 0)
        return bytes(pixels)

    def finished(self, target, light, samples, draw):
        """*draw* into light, and its colours into *target*, as in GLMeshRenderer.render."""
        if samples is None:
            draw()
            return
        renderer, gl = self.renderer, self.renderer.gl
        hdr = gl_hdr.HdrTarget(renderer)
        hdr.banding = gl_banding.BandingNoise(gl, banding_1800.Banding(
            NOISE.size, NOISE.texels, NOISE_STRENGTH))
        self.addCleanup(hdr.destroy)
        self.assertTrue(hdr.ensure(ACROSS, DOWN, samples))
        smooth = gl_targets.RenderTarget(gl, GL_RGBA8)
        self.addCleanup(smooth.release)
        self.assertEqual(smooth.ensure(ACROSS, DOWN, samples), 0)
        hdr.begin()
        gl.glUseProgram(renderer.program)
        gl.glUniform1i(renderer.loc["u_linear_out"], 1)
        draw()
        [exposure], [most], [white] = (light[name] for name in (
            "u_exposure", "u_tm_max", "u_tm_white"))
        hdr.composite(smooth.fbo, BEHIND, light["u_game_light"][0], (exposure, most, white))
        smooth.resolve(target.fbo)
        gl.glUseProgram(renderer.program)
        gl.glUniform1i(renderer.loc["u_linear_out"], 0)

    def by_python(self, view):
        renderer, gl = self.renderer, self.renderer.gl
        gl.glEnable(gl_viewer.GL_DEPTH_TEST)
        gl.glDepthFunc(gl_viewer.GL_LESS)
        gl.glDisable(gl_viewer.GL_BLEND)
        gl.glBindVertexArray(renderer.vao)
        renderer._blocks_of_frame = None
        renderer._table_refused = True      # one after the other, as Rust does
        solid, blended = renderer._frame_blocks(view)
        renderer._draw_parts("picture", solid)
        gl.glEnable(gl_viewer.GL_BLEND)     # as in render
        gl.glBlendFuncSeparate(gl_viewer.GL_SRC_ALPHA, gl_viewer.GL_ONE_MINUS_SRC_ALPHA,
                               gl_viewer.GL_ONE, gl_viewer.GL_ONE_MINUS_SRC_ALPHA)
        gl.glDepthMask(gl_viewer.GL_FALSE)
        renderer._draw_parts("picture", blended)
        gl.glDepthMask(gl_viewer.GL_TRUE)
        gl.glDisable(gl_viewer.GL_BLEND)

    def told(self, view, bones, proj, light, shadow, game, samples):
        """The model, its materials and the frame, as rust/render/examples reads them."""
        renderer = self.renderer
        ready = gl_viewer.upload_data(renderer.model)
        blocks, materials, copies = b"", b"", array("f")
        shown = [look for part in renderer._frame_blocks(view) for look in part]
        shown.sort(key=lambda look: look[1]["start"])
        renderer._begin_blocks("told")
        # Of a material without any looks, which rust/render/src/usual.rs has to know.
        renderer._apply_material(
            0, (1.0,) * 4, 0, renderer._white, -1.0, (0, 0, 0), 0.5)
        usual = self.settings()
        for number, (_depth, block, factor, mode, texture, cutoff) in enumerate(shown):
            material = block["material"]
            own = ready.shifts.get(material, ())
            first = len(copies) // 4
            for shift, share in zip(own[::2], own[1::2]):
                copies.extend((shift, share, 0.0, 0.0))
            blocks += struct.pack("<IIIII", number, block["start"], block["count"], first,
                                  len(own) // 2) + packed(block["centroid"] or (0.0,) * 3, "f")
            kind, cull = renderer._apply_material(
                material, factor, mode, texture, -1.0, (0, 0, 0), cutoff)
            surface = renderer._surface_for(material)
            materials += (struct.pack("<IIIIff", kind, mode, 0, cull,
                                      surface.get("uv_scroll", 0.0), PUSH if shadow else 0.0)
                          + packed(self.bound(), "I"))
            own = [value for name, value in self.settings().items()
                   if name in BRINGS or value != usual.get(name)]
            materials += struct.pack("<I", len(own)) + b"".join(own)
        count = struct.pack("<I", len(shown))
        return b"".join((
            struct.pack("<I", renderer.model.skin is not None),
            packed(ready.corners, "f"), packed(ready.first, "I"),
            packed(ready.grounds or (), "f"), packed(ready.influences or (), "f"),
            packed(copies, "f"), packed([at for bone in bones for at in bone], "f"),
            count, blocks, count, materials, packed(proj, "f"), packed(view, "f"),
            packed([number for own in light.values() for number in own], "f"),
            packed(self.numbers_of(shadow, light["u_sun_dir"]), "f"),
            packed(self.cut_of(game), "f"),
            packed(() if samples is None else (ACROSS, DOWN, samples, *BEHIND, NOISE_STRENGTH,
                                               *NOISE.size, *NOISE.texels), "f"),
            struct.pack("<f", renderer.scroll_seconds)))

    def by_rust(self, told):
        drawn = self.library.beside_python_draw(told, len(told))
        if drawn < 0:
            text = ctypes.create_string_buffer(4000)
            self.library.beside_python_error(text, 3999)
            self.fail(text.value.decode("utf-8", "replace"))
        self.assertEqual(drawn, 6)


if __name__ == "__main__":
    unittest.main()
