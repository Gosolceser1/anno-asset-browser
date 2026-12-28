"""Programs for the card are made once and kept (kept_programs)."""
import os
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import kept_programs  # noqa: E402
import rigid_bodies  # noqa: E402
from test_plant_wind_1800 import gl_host  # noqa: E402


class KeptTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.root, cls.renderer = gl_host()
        cls.gl = cls.renderer.gl

    @classmethod
    def tearDownClass(cls):
        cls.renderer.destroy()
        cls.root.destroy()

    def setUp(self):
        own = tempfile.TemporaryDirectory()
        self.addCleanup(own.cleanup)
        self.folder = own.name
        patch = mock.patch.object(kept_programs.sound_common, "browser_cache_dir",
                                  return_value=own.name)
        patch.start()
        self.addCleanup(patch.stop)

    def test_it_is_made_once_and_then_it_is_there(self):
        begun = rigid_bodies.begin_program(self.gl)
        if begun is None:
            self.skipTest("no compute shaders")
        self.assertNotEqual(begun[1], 0)
        self.assertTrue(rigid_bodies.program_of(self.gl, begun=begun))
        self.assertEqual(len(os.listdir(self.folder)), 1)
        program, shader = rigid_bodies.begin_program(self.gl)
        self.assertEqual(shader, 0)
        self.assertTrue(rigid_bodies.is_made(self.gl, (program, shader)))
        self.assertEqual(rigid_bodies.program_of(self.gl, begun=(program, shader)), program)

    def test_what_the_driver_refuses_is_made_anew(self):
        path = kept_programs.path_of(self.gl, rigid_bodies._text())
        for rubbish in (b"", b"abc", b"\x01\x02\x03\x04" + b"rubbish" * 50):
            with open(path, "wb") as file:
                file.write(rubbish)
            self.assertEqual(kept_programs.load(self.gl, rigid_bodies._text()), 0)

    def test_each_text_has_its_own_file_and_without_a_folder_there_is_none(self):
        self.assertNotEqual(kept_programs.path_of(self.gl, b"a"),
                            kept_programs.path_of(self.gl, b"b"))
        self.assertEqual(kept_programs.path_of(self.gl, b"a", ""), "")
        self.assertEqual(kept_programs.load(self.gl, b"a", ""), 0)


if __name__ == "__main__":
    unittest.main()
