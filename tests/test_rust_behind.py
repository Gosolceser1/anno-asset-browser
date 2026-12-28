"""What is behind the model in Rust (rust/render: behind.rs, ground.rs, studio.rs) is what Python
draws. The library and the hidden window are those of test_rust_render."""
import ctypes
import math
import random
import struct
import unittest

import test_rust_render as beside  # puts app/ on the path
from test_rust_render import ACROSS, DOWN, GL_RGBA8, SHADERS

import gl_ground_grid  # noqa: E402
import gl_hdr  # noqa: E402
import gl_studio_background  # noqa: E402
import gl_studio_blur  # noqa: E402
import gl_targets  # noqa: E402
import ground_grid  # noqa: E402
import studio_lighting  # noqa: E402
from studio_worlds import WORLDS  # noqa: E402

PLOTS = (((-2.0, -1.5), (3.0, -1.5), (3.0, 2.5), (-2.0, 2.5)),
         ((4.0, 0.0), (6.0, 0.0), (6.0, 3.0), (5.0, 3.0), (5.0, 1.0), (4.0, 1.0)))


class ShaderTests(unittest.TestCase):
    def test_both_programs_have_the_same_shaders(self):
        for name, text in (("ground.glsl", gl_ground_grid.GLSL),
                           ("behind.vert", gl_studio_background.VERTEX_SHADER),
                           ("behind.frag", gl_studio_background.FRAGMENT_SHADER),
                           ("blur.frag", gl_studio_blur.FRAGMENT_SHADER)):
            own = ((SHADERS / name).read_text("utf-8") if name == "ground.glsl"
                   else beside.shader(name))
            self.assertEqual(own.strip(), text.strip(), name)


class BehindTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        beside.PictureTests.setUpClass.__func__(cls)
        cls.library.beside_python_behind.argtypes = ctypes.c_void_p, ctypes.c_size_t
        cls.library.beside_python_behind.restype = ctypes.c_int64

    drawn = beside.PictureTests.drawn
    spoil = staticmethod(beside.PictureTests.spoil)

    def test_the_same_picture_of_the_world_and_the_ground(self):
        chance = random.Random(4)
        pictures = set()
        for number, name in enumerate([*WORLDS] * 5):
            settings = studio_lighting.StudioSettings(
                chance.uniform(-3.0, 3.0), chance.uniform(0.3, 2.0),
                chance.choice((0.0, 0.0, 0.4, 1.0)), chance.choice((0.0, 0.3, 0.6, 0.95)),
                chance.random() < 0.6)
            background = tuple(chance.uniform(*chance.choice(((0.0, 0.2), (0.7, 1.0))))
                               for _ in range(3))
            ground = ground_grid.Ground(
                chance.choice((ground_grid.QUIET, ground_grid.CLEAR)),
                (chance.uniform(-1, 1), 1.0, chance.uniform(-1, 1)), chance.uniform(1.0, 6.0),
                chance.choice((0.0, -0.4)), chance.choice((PLOTS, PLOTS[:1], ())),
                chance.random() < 0.8, chance.choice((0.0, 0.0, 0.5, 1.0)),
                chance.choice((1.0, 0.5)), chance.choice((1.0, 1.5)), chance.random() < 0.5)
            with self.subTest(world=name, number=number, settings=settings, ground=ground):
                pictures.add(self.compare(name, settings, background, ground, camera(chance),
                                          chance.choice((0, 4))))
        self.assertEqual(len(pictures), 40)

    def compare(self, name, settings, background, ground, matrices, samples):
        renderer, gl = self.renderer, self.renderer.gl
        target = gl_targets.RenderTarget(gl, GL_RGBA8)
        self.addCleanup(target.release)
        self.assertEqual(target.ensure(ACROSS, DOWN), 0)
        proj, view = matrices
        theirs = self.drawn(target, lambda: self.by_python(
            target, name, settings, background, ground, matrices, samples))
        plot = ground.plot
        told = [ACROSS, DOWN, samples, *background, *proj, *view, [*WORLDS].index(name),
                settings.rotation, settings.strength, settings.opacity, settings.blur,
                settings.world_space, ground.look == ground_grid.CLEAR, *ground.middle,
                ground.radius, ground.level, ground.marked, ground.opened, ground.there,
                ground.width, ground.axes, len(plot)]
        for outline in plot:
            told += [len(outline), *(at for corner in outline for at in corner)]
        told = struct.pack(f"<{len(told)}d", *told)
        self.spoil(gl)

        def by_rust():
            if self.library.beside_python_behind(told, len(told) // 8) != 1:
                text = ctypes.create_string_buffer(4000)
                self.library.beside_python_error(text, 3999)
                self.fail(text.value.decode("utf-8", "replace"))
        ours = self.drawn(target, by_rust)
        self.assertEqual(gl.glGetError(), 0)
        worst = max(map(abs, map(int.__sub__, theirs, ours)))
        self.assertEqual(worst, 0, f"largest difference {worst} of 255")
        return theirs

    def by_python(self, target, name, settings, background, ground, matrices, samples):
        """As in GLMeshRenderer.render, without a model."""
        renderer, gl = self.renderer, self.renderer.gl
        hdr = gl_hdr.HdrTarget(renderer)
        own = gl_studio_background.StudioBackground(renderer)
        smooth = gl_targets.RenderTarget(gl, GL_RGBA8)
        for one in (hdr.destroy, own.destroy, smooth.release):
            self.addCleanup(one)
        self.assertTrue(hdr.ensure(ACROSS, DOWN, samples))
        self.assertEqual(smooth.ensure(ACROSS, DOWN, samples), 0)
        floor = ground.floor(background, *matrices, (ACROSS, DOWN))
        hdr.begin()
        self.assertTrue(own.ready(name, settings.strength))
        own.draw(studio_lighting.studio_light(name, settings, matrices[1]), settings,
                 *matrices, floor)
        hdr.composite(smooth.fbo if samples else target.fbo, background, 0, (1.0, 1.0, 1.0),
                      ground=floor)
        if samples:
            smooth.resolve(target.fbo)


def camera(chance):
    """The two matrices of a camera round the middle, a parallel one now and then."""
    turn, tilt = chance.uniform(0.0, math.tau), chance.choice((-0.3, 0.15, 0.5, 1.2))
    s, c, u, a = math.sin(turn), math.cos(turn), math.cos(tilt), math.sin(tilt)
    view = [c, a * s, -u * s, 0.0, 0.0, u, a, 0.0, s, -a * c, u * c, 0.0,
            0.1, 0.2, -chance.uniform(5.0, 20.0), 1.0]
    near, far, seen = 0.5, 80.0, 1.6
    if chance.random() < 0.25:
        proj = [0.2, 0.0, 0.0, 0.0, 0.0, 0.2 * ACROSS / DOWN, 0.0, 0.0,
                0.0, 0.0, -2.0 / (far - near), 0.0, 0.0, 0.0, -(far + near) / (far - near), 1.0]
    else:
        proj = [seen * DOWN / ACROSS, 0.0, 0.0, 0.0, 0.0, seen, 0.0, 0.0,
                0.0, 0.0, (far + near) / (near - far), -1.0,
                0.0, 0.0, 2.0 * far * near / (near - far), 0.0]
    return proj, view


if __name__ == "__main__":
    unittest.main()
