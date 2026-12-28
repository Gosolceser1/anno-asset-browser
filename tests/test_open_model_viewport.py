"""Every way the app opens Blender raises its viewport texture filter to 16x."""
import importlib.util
import os
import sys
import types
import unittest
from unittest import mock

APP = os.path.join(os.path.dirname(os.path.abspath(__file__)), os.pardir, "app")


def _load(system):
    bpy = types.SimpleNamespace(context=types.SimpleNamespace(
        preferences=types.SimpleNamespace(system=system)))
    spec = importlib.util.spec_from_file_location(
        "blender_viewport_under_test", os.path.join(APP, "blender_viewport.py"))
    module = importlib.util.module_from_spec(spec)
    with mock.patch.dict(sys.modules, {"bpy": bpy}):
        spec.loader.exec_module(module)
    return module


class SharpenViewportTexturesTest(unittest.TestCase):
    def test_raises_default_filter_to_16x_and_logs_once(self):
        system = types.SimpleNamespace(anisotropic_filter="FILTER_2")
        log = mock.Mock()
        module = _load(system)
        module.sharpen_textures(log)
        module.sharpen_textures(log)
        self.assertEqual(system.anisotropic_filter, "FILTER_16")
        log.assert_called_once_with("viewport anisotropic filtering raised",
                                    previous="FILTER_2", current="FILTER_16")

    def test_new_models_and_reopened_projects_both_ask_for_it(self):
        for script in ("open_model.py", "open_project.py"):
            with self.subTest(script=script), \
                    open(os.path.join(APP, script), encoding="utf-8") as fh:
                self.assertEqual(fh.read().count("\nblender_viewport.sharpen_textures("), 1)


if __name__ == "__main__":
    unittest.main()
