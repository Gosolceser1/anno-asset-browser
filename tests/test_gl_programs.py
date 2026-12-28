"""Shader programs made beside the drawing."""
import os
import sys
import time
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))
sys.path.insert(0, os.path.dirname(__file__))

import gl_name_tags  # noqa: E402
import gl_programs  # noqa: E402
import gl_shader_versions  # noqa: E402
import gl_viewer  # noqa: E402
import test_gpu_poses  # noqa: E402

VERTEX = "#version 330 core\nvoid main() { gl_Position = vec4(0.0); }\n"
FRAGMENT = "#version 330 core\nout vec4 o_color;\nvoid main() { o_color = vec4(%s); }\n"


class ProgramTests(test_gpu_poses.GpuPoseTests):
    def setUp(self):
        self.gl = self.renderer.gl
        if not gl_programs.can(self.gl):
            self.skipTest("this driver makes no programs beside the drawing")

    def done(self, begun):
        until = time.perf_counter() + 20.0
        while not gl_programs.is_made(self.gl, begun):
            self.assertLess(time.perf_counter(), until)
            time.sleep(0.005)

    def test_one_that_was_begun_is_taken_when_it_is_done(self):
        begun = gl_programs.begin(self.gl, VERTEX, FRAGMENT % "1.0")
        self.done(begun)
        with mock.patch.object(self.renderer, "_compile", side_effect=AssertionError):
            program = self.renderer._build_program(VERTEX, FRAGMENT % "1.0", "a test", begun)
        self.assertEqual(program, begun[0])
        self.gl.glDeleteProgram(program)
        self.assertEqual(self.gl.glGetError(), 0)

    def test_the_names_find_their_program_made(self):
        names = gl_name_tags.NameTags(self.renderer)
        names.begin()
        self.done(names._begun)
        with mock.patch.object(self.renderer, "_compile", side_effect=AssertionError):
            names._ready()
        self.assertTrue(names.program)
        names.destroy()
        waiting = gl_name_tags.NameTags(self.renderer)
        waiting.begin()
        waiting.destroy()                       # before there was a name
        self.assertEqual(self.gl.glGetError(), 0)

    def test_one_with_a_mistake_is_refused_as_usual(self):
        begun = gl_programs.begin(self.gl, VERTEX, FRAGMENT % "no_such_name")
        self.done(begun)
        with self.assertRaises(gl_viewer.GLUnavailable):
            self.renderer._build_program(VERTEX, FRAGMENT % "no_such_name", "a test", begun)

    def test_a_version_of_the_scene_shader_comes_without_a_stop(self):
        renderer, version = self.renderer, gl_shader_versions.STONE
        key = renderer._version_key(version)
        renderer._other_versions.pop(key, None)
        with mock.patch.object(gl_programs, "is_made", return_value=False):
            self.assertFalse(renderer._version_made(version))
            begun = renderer._begun_versions[key]
            self.assertFalse(renderer._version_made(version))
            self.assertIs(renderer._begun_versions[key], begun)     # begun once
        self.done(begun)
        self.assertTrue(renderer._version_made(version))
        renderer._use_version(version)
        self.assertEqual(renderer.program, begun[0])
        self.assertEqual(renderer._begun_versions, {})
        renderer._use_version()

    def test_where_the_driver_cannot_it_is_built_at_once(self):
        with mock.patch.object(gl_programs, "can", return_value=False):
            self.assertTrue(self.renderer._version_made("a version nobody has built"))
        self.assertEqual(self.renderer._begun_versions, {})


# Only the tests of this module: those of the base class run in its own.
for _name in [name for name in dir(test_gpu_poses.GpuPoseTests) if name.startswith("test_")]:
    setattr(ProgramTests, _name, None)


if __name__ == "__main__":
    unittest.main()
