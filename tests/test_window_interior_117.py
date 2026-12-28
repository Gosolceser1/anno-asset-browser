"""The rooms behind windows of Anno 117 (window_interior_117)."""
import re
import sys
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import gl_shader_versions  # noqa: E402
import gl_viewer  # noqa: E402
import package_glb  # noqa: E402
import window_interior_117 as rooms  # noqa: E402

MATERIAL = {"WINDOW_INTERIOR_ENABLED": "1", "NIGHT_GLOW_ENABLED": "1",
            "cNightGlowMap": "data/mask.psd", "cWindowInteriorDistance": "0.22",
            "cWindowInteriorScale": "2", "cWindowInteriorOffset.x": "0",
            "cWindowInteriorOffset.y": "0.4"}
SHADER = """
    const float DARKENING_MASK_MIP = 5;
    const float DARKENING_MASK_BOOST = 6.0;
    const float MIN_DARKENING_BRIGHTNESS = 0.25;
    const float TOPDOWN_WINDOW_SPOT_BRIGHTNESS = 0.75;
"""


def record(**changes):
    return rooms.record({**MATERIAL, **changes}.get)


class Record(unittest.TestCase):
    def test_reads_the_material(self):
        self.assertEqual(record(), {"distance": 0.22, "scale": 2.0, "offset": [0.0, 0.4],
                                    "mask": "data/mask.psd"})

    def test_both_switches_are_needed(self):
        for name in rooms.SWITCHES:
            self.assertIsNone(record(**{name: "0"}), name)

    def test_nothing_without_a_mask(self):
        self.assertIsNone(record(cNightGlowMap=""))

    def test_an_unreadable_number_is_reported_and_not_replaced(self):
        with mock.patch.object(rooms.debug_tools, "log") as log:
            self.assertIsNone(record(cWindowInteriorDistance=""))
        self.assertEqual(log.call_args.kwargs["code"], "NF-WINDOW-INTERIOR")


class OnlyAnno117(unittest.TestCase):
    def test_the_other_game_and_other_shaders_have_none(self):
        material = {"shader": 8, "window_interior": record()}
        self.assertIsNotNone(rooms.drawn("117", material))
        self.assertIsNone(rooms.drawn("1800", material))
        self.assertIsNone(rooms.drawn("117", {**material, "shader": 1}))


class Shader(unittest.TestCase):
    def test_numbers_come_from_the_shipped_text(self):
        def read(_game, _path, pattern, _name):
            found = re.search(pattern, self.text)
            return found and float(found.group(1))

        with mock.patch.object(rooms.shader_sources, "source_number", read):
            self.text = SHADER
            self.assertEqual(rooms.numbers(), rooms.Numbers(5.0, 6.0, 0.25, 0.75))
            self.text = SHADER.replace("DARKENING_MASK_BOOST", "OTHER")
            self.assertIsNone(rooms.numbers())

    def test_blended_ground_has_no_rooms(self):
        text = gl_viewer._FRAGMENT_SHADER
        self.assertNotIn("@WINDOW", text)
        self.assertIn("u_window_room", gl_shader_versions.source(
            text, gl_shader_versions.SURFACE))
        self.assertNotIn("u_window_room", gl_shader_versions.source(
            text, gl_shader_versions.GROUND))

    def test_a_missing_number_leaves_the_window_as_painted(self):
        gl = mock.Mock()
        places = {name: name for name in rooms.UNIFORMS}
        rooms.bind(gl, places, record(), None, [])
        gl.glUniform1i.assert_called_once_with("u_window_room", 0)
        gl.glUniform4f.assert_not_called()

    def test_the_darkest_window_shadow_wins(self):
        # functions_lighting_base.fxh of both games: min(shadow, SelfShadow).
        self.assertIn("shadow = min(shadow, self_shadow);", gl_viewer._FRAGMENT_SHADER)


class Package(unittest.TestCase):
    def test_a_package_moves_both_textures(self):
        self.assertIn(("windowInterior", ("wallTexture", "maskTexture")),
                      package_glb.ANNO_NESTED_TEXTURE_SLOTS)


if __name__ == "__main__":
    unittest.main()
