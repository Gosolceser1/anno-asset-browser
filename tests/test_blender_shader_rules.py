"""Shader rules on their way from the installed game to the Blender add-on."""
import importlib.util
import json
import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import blender_shader_rules  # noqa: E402


def _load_addon_module():
    path = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg", "shaders", "game_rules.py")
    spec = importlib.util.spec_from_file_location("game_rules_under_test", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class HandOverTests(unittest.TestCase):
    TABLE = {8: SimpleNamespace(path="cuts"), 6: SimpleNamespace(path="blends")}

    def _environment(self, lookup, limit, gamma):
        rules = blender_shader_rules
        with mock.patch.object(rules.effect_lookup, "load_lookup", return_value=lookup), \
                mock.patch.object(rules.shader_sources, "effect_uses_alpha_ref",
                                  side_effect=lambda _game, path: path == "cuts"), \
                mock.patch.object(rules.shader_sources, "alpha_ref_value", return_value=limit), \
                mock.patch.object(rules.game_lighting, "gamma_value", return_value=gamma):
            return rules.environment("117")

    def test_the_addon_gets_what_the_app_read(self):
        lookup = SimpleNamespace(table=lambda _name: self.TABLE)
        addon = _load_addon_module()
        with mock.patch.dict(os.environ, self._environment(lookup, 0.25, 2.5)):
            self.assertEqual(addon.alpha_limit("8"), 0.25)
            self.assertEqual(addon.alpha_limit("6"), 0.0)
            self.assertEqual(addon.color_gamma(), 2.5)

    def test_nothing_is_made_up_when_the_game_cannot_be_read(self):
        lookup = SimpleNamespace(table=lambda _name: self.TABLE)
        for found, limit in ((None, 0.25), (lookup, None)):
            env = self._environment(found, limit, None)
            self.assertEqual(json.loads(env[blender_shader_rules.ALPHA_TEST_ENV]), {})
            self.assertEqual(env[blender_shader_rules.COLOR_GAMMA_ENV], "")

    def test_the_addon_works_without_the_app(self):
        addon = _load_addon_module()
        with mock.patch.dict(os.environ):
            for name in (addon.ALPHA_TEST_ENV, addon.COLOR_GAMMA_ENV):
                os.environ.pop(name, None)
            self.assertEqual(addon.alpha_limit("8"), 0.0)
            with self.assertLogs("GameRules", "WARNING"):
                self.assertIsNone(addon.color_gamma())
            os.environ[addon.ALPHA_TEST_ENV] = "{broken"
            with self.assertLogs("GameRules", "WARNING"):
                self.assertEqual(addon.alpha_limit("8"), 0.0)


if __name__ == "__main__":
    unittest.main()
