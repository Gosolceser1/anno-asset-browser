"""The versions of the scene shader: their text, and what they share."""
import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import gl_limits  # noqa: E402
import gl_shader_versions as versions  # noqa: E402
import gl_viewer  # noqa: E402

CARD_TEXTURES = 32      # one shader on current cards (test_gl_limits)


class Sources(unittest.TestCase):
    def test_parts_belong_to_their_version(self):
        text = ("both\n#ifdef GROUND\nground\n#else\nno ground\n#endif\n"
                "#ifdef WATER\nwater\n#endif\nend\n")
        self.assertEqual(versions.source(text, versions.GROUND), "both\nground\nend\n")
        self.assertEqual(versions.source(text, versions.WATER), "both\nno ground\nwater\nend\n")
        self.assertEqual(versions.source(text, versions.SURFACE), "both\nno ground\nend\n")

    def test_every_version_leaves_room_for_more_textures(self):
        for version in versions.VERSIONS:
            text = versions.source(gl_viewer._FRAGMENT_SHADER, version)
            with self.subTest(version):
                self.assertNotIn("#ifdef", text)
                self.assertLess(len(gl_limits.samplers(text)), CARD_TEXTURES)

    def test_a_declaration_or_a_comment_is_no_use(self):
        used = versions.used_names(["uniform int a; // a\nuniform int b;\nint c = b;"])
        self.assertIn("b", used)
        self.assertNotIn("a", used)


class Choice(unittest.TestCase):
    def test_version_of_a_material(self):
        for kind, has_splat, flat, version in (
                (0, 0, False, versions.SURFACE), (3, 1, False, versions.GROUND),
                (0, 1, True, versions.GROUND), (1, 0, False, versions.WATER),
                (1, 0, True, versions.SURFACE), (2, None, False, versions.SURFACE)):
            with self.subTest(kind=kind, has_splat=has_splat, flat=flat):
                self.assertEqual(versions.version_for(kind, has_splat, flat), version)


class Shared(unittest.TestCase):
    def setUp(self):
        self.sent = []
        self.gl = SimpleNamespace(
            glUniform1i=lambda place, *values: self.sent.append((int(place), values)))
        self.original = self.gl.glUniform1i
        self.shared = versions.SharedSettings()

    def record(self, place, value):
        with self.shared.recording(self.gl):
            self.gl.glUniform1i(versions.Location(place, "u_time"), value)
        self.assertIs(self.gl.glUniform1i, self.original)
        self.sent.clear()

    def test_reaches_another_program_once(self):
        """Also when the program it was set in has no such uniform."""
        self.record(-1, 5)
        self.shared.give(2, {"u_time": 7})
        self.shared.give(2, {"u_time": 7})
        self.assertEqual(self.sent, [(7, (5,))])

    def test_a_change_reaches_it_again(self):
        self.record(-1, 5)
        self.shared.give(2, {"u_time": 7})
        self.record(-1, 6)
        self.shared.give(2, {"u_time": 7})
        self.assertEqual(self.sent, [(7, (6,))])

    def test_a_program_without_it_is_left_alone(self):
        self.record(3, 5)
        self.shared.give(2, {"u_time": -1})
        self.shared.give(4, {})
        self.assertEqual(self.sent, [])


class Leftovers(unittest.TestCase):
    def test_lines_do_not_depend_on_the_block_drawn_last(self):
        """A ground decal's terrain hole cut the grid and the markers."""
        sent = {}
        gl = mock.Mock()
        gl.glUniform1i.side_effect = sent.__setitem__
        renderer = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
        renderer.gl, renderer._white = gl, 0
        renderer.loc = {name: name for name in gl_viewer._MAIN_UNIFORMS}
        renderer._set_lines()
        self.assertEqual((sent["u_cutout_on"], sent["u_kind"]), (0, 0))


if __name__ == "__main__":
    unittest.main()
