"""The table with what each draw of particles needs lies in memory as the shaders read it."""
import ctypes
import os
import re
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))
sys.path.insert(0, os.path.dirname(__file__))

import gl_particle_lines  # noqa: E402
import gl_particle_rows  # noqa: E402
import gl_particles  # noqa: E402
import gl_refraction  # noqa: E402
import test_gpu_poses  # noqa: E402

GL_UNIFORM_OFFSET = 0x8A3B


def offsets():
    """Name -> where its value begins in a packed row."""
    found, at = {}, 0
    for kind, name in gl_particle_rows.FIELDS:
        found[name], at = at, at + 4 * gl_particle_rows._SIZES[kind]
    return found, at


class SourceTests(unittest.TestCase):
    def test_no_value_of_a_row_is_left_as_a_uniform(self):
        names = {name for _kind, name in gl_particle_rows.FIELDS}
        for game in ("1800", "117"):
            for text in (gl_particles.VERTEX_SHADER, gl_particles.FRAGMENT_SHADER,
                         gl_particle_lines.VERTEX_SHADER, gl_particle_lines.fragment_source(),
                         gl_refraction.FRAGMENT_SHADER):
                source = gl_particle_rows.source(gl_particles.game_source(text, game))
                left = set(re.findall(r"^uniform \w+ (\w+)", source, re.M))
                self.assertFalse(left & names)
                self.assertLess(source.index("#version"), source.index("layout(std140)"))
                self.assertEqual(source.count(gl_particle_rows.BLOCK), 1)

    def test_a_row_is_as_long_as_its_fields(self):
        self.assertEqual(offsets()[1], gl_particle_rows.ROW.size)


class DriverTests(test_gpu_poses.GpuPoseTests):
    def test_the_driver_puts_each_value_where_the_row_has_it(self):
        gl = self.renderer.gl
        library = ctypes.WinDLL("opengl32")
        address = library.wglGetProcAddress
        address.restype, address.argtypes = ctypes.c_void_p, (ctypes.c_char_p,)

        def call(name, *takes):
            return ctypes.WINFUNCTYPE(None, *takes)(address(name))

        uints = ctypes.POINTER(ctypes.c_uint)
        indices = call(b"glGetUniformIndices", ctypes.c_uint, ctypes.c_int,
                       ctypes.POINTER(ctypes.c_char_p), uints)
        told = call(b"glGetActiveUniformsiv", ctypes.c_uint, ctypes.c_int, uints,
                    ctypes.c_uint, ctypes.POINTER(ctypes.c_int))
        ours, size = offsets()
        particles = gl_particles.ParticlePass(self.renderer)
        for game in ("1800", "117"):
            self.assertTrue(particles._ensure_program(game))
            for name, where in ours.items():
                index, offset = ctypes.c_uint(), ctypes.c_int()
                for asked in (name, name + "[0]"):
                    indices(particles.program, 1, ctypes.byref(ctypes.c_char_p(asked.encode())),
                            ctypes.byref(index))
                    if index.value != 0xFFFFFFFF:
                        break
                self.assertNotEqual(index.value, 0xFFFFFFFF, name)
                told(particles.program, 1, ctypes.byref(index), GL_UNIFORM_OFFSET,
                     ctypes.byref(offset))
                self.assertEqual(offset.value, where, name)
        self.assertEqual(gl.glGetError(), 0)
        self.assertEqual(size % 16, 0)


# Only the tests of this module: those of the base class run in its own.
for _name in [name for name in dir(test_gpu_poses.GpuPoseTests) if name.startswith("test_")]:
    setattr(DriverTests, _name, None)


if __name__ == "__main__":
    unittest.main()
