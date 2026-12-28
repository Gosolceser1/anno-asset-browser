"""What a game does with its finished light in Rust (rust/render: finish.rs, grade.rs, sharpen.rs,
the three of bloom) is what Python draws: colour tables, bloom with lens flare, sharpening. The
library and the hidden window are those of test_rust_render; the numbers are made up."""
import ctypes
import random
import struct
import unittest
from types import SimpleNamespace

import test_rust_render as beside  # puts app/ on the path
from test_rust_render import ACROSS, DOWN, GL_RGBA8

import bloom_117  # noqa: E402
import bloom_1800  # noqa: E402
import color_grade_117  # noqa: E402
import color_table_1800  # noqa: E402
import dds_mips  # noqa: E402
import eye_adaptation_117  # noqa: E402
import gl_bloom  # noqa: E402
import gl_color_grade  # noqa: E402
import gl_hdr  # noqa: E402
import gl_sharpen  # noqa: E402
import gl_targets  # noqa: E402
import sharpen_117  # noqa: E402

DRAW = ctypes.CFUNCTYPE(None)
FILES = {"1800 bright": "bloom_1800_bright", "1800 blur": "bloom_1800_blur",
         "117 highlight": "bloom_117_highlight", "117 down": "bloom_117_down",
         "117 up": "bloom_117_up", "117 flare": "bloom_117_flare",
         "117 flare blur": "bloom_117_flare_blur"}

# Triangles anywhere, each in one light: some very bright, some see-through, some of water.
VERTEX = """#version 330 core
flat out vec4 light;
flat out vec4 glows;
uniform float u_seed;
float some(float at) { return fract(sin(at * 12.9898 + u_seed) * 43758.5453); }
void main() {
    float own = float(gl_VertexID / 3) * 17.0, corner = float(gl_VertexID) * 1.37;
    vec2 middle = vec2(some(own), some(own + 1.0)) * 2.0 - 1.0;
    vec2 away = vec2(some(corner + 0.5), some(corner + 0.7)) - 0.5;
    float bright = some(own + 2.0) < 0.2 ? 12.0 : 1.0;
    float cover = some(own + 3.0) < 0.2 ? 0.5 : 1.0;
    light = vec4(vec3(some(own + 4.0), some(own + 5.0), some(own + 6.0)) * bright * cover, cover);
    glows = some(own + 7.0) < 0.2 ? vec4(some(own + 8.0), 0.2, 0.0, 0.0)
          : vec4(0.0, 0.0, 0.0, some(own + 9.0) < 0.2 ? 1.0 : 0.0);
    gl_Position = vec4(middle + away * 0.9, some(own + 10.0), 1.0);
}
"""
FRAGMENT = """#version 330 core
flat in vec4 light;
flat in vec4 glows;
layout(location = 0) out vec4 scene;
layout(location = 1) out vec4 glow;
void main() { scene = light; glow = glows; }
"""


class ShaderTests(unittest.TestCase):
    def test_both_programs_have_the_same_shaders(self):
        texts = {f"{own}.frag": gl_bloom._SOURCES[name].replace(
            "@GRADE@", gl_color_grade.COLOR_GRADE_GLSL) for name, own in FILES.items()}
        texts["sharpen.frag"] = gl_sharpen.SHARPEN_FRAGMENT_SHADER
        texts["sharpen_edges.frag"] = gl_sharpen.EDGE_FRAGMENT_SHADER
        for name, text in texts.items():
            text = text.replace("@COLOR@", gl_sharpen.COLOR_GLSL)
            self.assertEqual(beside.shader(name).split(), text.split(), name)
        self.assertEqual(gl_bloom.MOST_SAMPLES, 16)


class ExtrasTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        beside.PictureTests.setUpClass.__func__(cls)
        c = ctypes
        own = cls.library.beside_python_extras
        own.argtypes = (c.c_char_p, c.c_size_t) * 3 + (DRAW,)
        own.restype = c.c_int64
        cls.program = cls.renderer._build_program(VERTEX, FRAGMENT, "test light")

    drawn = beside.PictureTests.drawn
    spoil = staticmethod(beside.PictureTests.spoil)

    def test_the_same_picture_in_the_light_of_a_game(self):
        chance = random.Random(8)
        pictures = set()
        for number in range(48):
            game = 117 if number % 2 else 1800
            has = [chance.random() < 0.7 for _ in range(4)]
            samples = (0, 4, 8)[number // 2 % 3]
            with self.subTest(number=number, game=game, table_bloom_sharp_eye=has, samples=samples):
                pictures.add(self.compare(chance, game, *has, samples))
        self.assertEqual(len(pictures), 48)

    def paint(self, seed):
        gl = self.renderer.gl

        def draw():
            gl.glDrawBuffers(2, (ctypes.c_uint * 2)(0x8CE0, 0x8CE1))
            gl.glDisable(0x0B44)
            gl.glDisable(0x0BE2)
            gl.glEnable(0x0B71)
            gl.glUseProgram(self.program)
            gl.glUniform1f(gl.glGetUniformLocation(self.program, b"u_seed"), seed)
            gl.glBindVertexArray(self.renderer.vao)
            gl.glDrawArrays(4, 0, 3 * 60)
        return draw

    def compare(self, chance, game, has_table, has_bloom, is_sharp, has_eye,
                samples):
        gl = self.renderer.gl
        target = gl_targets.RenderTarget(gl, GL_RGBA8)
        self.addCleanup(target.release)
        self.assertEqual(target.ensure(ACROSS, DOWN), 0)
        background = tuple(chance.uniform(0.0, 0.3) for _ in range(3))
        tone = beside.as_floats(
            chance.uniform(*own) for own in ((0.6, 1.4), (0.5, 0.9), (1.5, 4.0)))
        table = make_table(chance, game) if has_table else None
        bloom = (make_bloom_117 if game == 117 else make_bloom_1800)(chance) if has_bloom else None
        sharpen = (sharpen_117.SharpenSettings(-chance.uniform(0.1, 0.2), 200.0, 0.1)
                   if is_sharp and game == 117 else None)
        dirt = make_dirt(chance) if bloom and game == 117 else b""
        paint = self.paint(chance.uniform(0.0, 6.0))
        eye = SimpleNamespace(
            darkest=-6.0, brightest=4.0, skip_dark=0.2, skip_bright=0.9, least=1.0,
            most=chance.uniform(2.0, 6.0), speed_up=1.0, speed_down=0.8,
            goal=chance.uniform(0.2, 2.0)) if has_eye and game == 117 else None
        theirs = self.drawn(target, lambda: self.by_python(
            target, game, background, tone, table, bloom, sharpen, dirt, samples, paint, eye))
        self.spoil(gl)
        told = [ACROSS, DOWN, samples, *background, game, *tone]
        told += [1, *vars(eye).values()] if eye else [0]
        told += ([table.size, getattr(table, "white_point", 0.0), getattr(table, "weight", 0.0)]
                 if table else [0, 0, 0])
        told += [1, *sharpen] if sharpen else [0]
        told += [1, *flat(bloom, game)] if bloom else [0]
        told = struct.pack(f"<{len(told)}d", *told)
        texels = table.texels if table else b""

        def by_rust():
            if self.library.beside_python_extras(told, len(told) // 8, texels, len(texels),
                                                 dirt, len(dirt), DRAW(paint)) != 1:
                text = ctypes.create_string_buffer(4000)
                self.library.beside_python_error(text, 3999)
                self.fail(text.value.decode("utf-8", "replace"))
        ours = self.drawn(target, by_rust)
        self.assertEqual(gl.glGetError(), 0)
        worst = max(map(abs, map(int.__sub__, theirs, ours)))
        self.assertEqual(worst, 0, f"largest difference {worst} of 255")
        return theirs

    def by_python(self, target, game, background, tone, table, bloom, sharpen, dirt, samples,
                  paint, eye):
        """As in GLMeshRenderer.render."""
        renderer, gl = self.renderer, self.renderer.gl
        hdr = gl_hdr.HdrTarget(renderer)
        smooth = gl_targets.RenderTarget(gl, GL_RGBA8)
        grade = gl_color_grade.ColorGrade(gl, table) if table else None
        sharpen = gl_sharpen.SharpenPass(renderer, sharpen) if sharpen else None
        for one in (hdr.destroy, smooth.release, grade and grade.destroy,
                    sharpen and sharpen.destroy):
            if one:
                self.addCleanup(one)
        self.assertTrue(hdr.ensure(ACROSS, DOWN, samples))
        self.assertEqual(smooth.ensure(ACROSS, DOWN, samples), 0)
        if dirt:
            hdr.bloom.dirt = renderer._upload_compressed_dds(dds_mips.parse_compressed_dds(dirt))
        hdr.begin(mark_water=sharpen is not None)
        paint()
        bright = eye_adaptation_117.wanted(hdr.scene_colours(), eye, eye.most) if eye else 1.0
        tone = tone[0] * bright, *tone[1:]
        hdr.composite(smooth.fbo if samples else target.fbo, background, 1 if game == 117 else 2,
                      tone, sharpen=sharpen, grade=grade, bloom=bloom, brightened=bright)
        self.assertFalse(hdr.bloom.failed or (sharpen and sharpen.failed))
        if samples:
            smooth.resolve(target.fbo)


def flat(bloom, game):
    """The numbers in the order in which rust/render/examples reads them; lists begin with their
    length."""
    if game == 1800:
        return [*bloom[:4], len(bloom.steps), *bloom.steps, len(bloom.weights), *bloom.weights,
                *(at for one in bloom.passes for at in one), *bloom.factors]
    samples = [at for one in bloom.samples for at in one]
    blur = [at for one in bloom.flare.blur for at in one]
    return [*bloom[:7], len(samples), *samples, *bloom.flare[:-1], len(blur), *blur]


def make_table(chance, game):
    size = 8
    if game == 1800:
        return color_table_1800.ColorTable(size, chance.uniform(0.4, 1.0),
                                           chance.randbytes(size ** 3 * 3))
    numbers = [chance.uniform(0.0, 2.0) for _ in range(size ** 3 * 3)]
    return color_grade_117.ColorTable(size, 200.0, struct.pack(f"<{len(numbers)}e", *numbers))


def make_bloom_1800(chance):
    steps = (1.0, 3.0, 5.0)
    return bloom_1800.Bloom(
        chance.uniform(0.3, 1.0), chance.uniform(0.5, 1.5), chance.choice((0.0, 0.3)), 16.0, steps,
        (1.0, 0.3, 0.1, 0.05), ((1.0, 0.0, 1.0), (0.0, 1.0, 1.0), (1.0, 0.0, 2.0), (0.0, 1.0, 2.0)),
        (0.9, 0.6, 0.3))


def make_bloom_117(chance):
    samples = tuple((float(x), float(y), 1.0 / 9.0) for y in (-1, 0, 1) for x in (-1, 0, 1))
    flare = bloom_117.Flare(
        0.3, 0.5, 0.35, 1.1, 0.3, 2.5, chance.choice((1, 2, 9)), 4,
        bloom_117.blur_table(6, 2.5, -0.5))
    return bloom_117.Bloom(chance.uniform(0.5, 2.0), 0.4, 1.2, 1.5, chance.uniform(0.3, 0.7),
                           chance.uniform(0.2, 0.8), 3, samples, flare)


def make_dirt(chance):
    """A DXT1 picture of 16 x 16 with all its sizes."""
    header = bytearray(128)
    struct.pack_into("<4sI4xII", header, 0, b"DDS ", 124, 16, 16)
    struct.pack_into("<I", header, 28, 5)
    struct.pack_into("<I4s", header, 80, 4, b"DXT1")
    return bytes(header) + chance.randbytes((16 + 4 + 1 + 1 + 1) * 8)


if __name__ == "__main__":
    unittest.main()
