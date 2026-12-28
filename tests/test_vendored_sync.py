"""The Blender add-on ships copies of shared pure-Python modules; they must not drift.

The add-on cannot import from app/, so these files exist twice. A drifted copy
already shipped once: the add-on's glb_animation lacked the duplicate-keyframe
fix, so animated imports could give Blender invalid glTF (non-increasing times).
Edit the app/ copy, then copy it over the add-on one.
"""
import os
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ADDON = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg")
SHARED = ("glb_io.py", "glb_animation.py", "rdm_animation.py", "rdm_multimesh.py",
          "fc_codec.py", "node_program.py")


class VendoredSyncTests(unittest.TestCase):
    def test_addon_copies_match_app_modules(self):
        for name in SHARED:
            with self.subTest(module=name):
                with open(os.path.join(ROOT, "app", name), "rb") as fh:
                    app_copy = fh.read()
                with open(os.path.join(ADDON, name), "rb") as fh:
                    addon_copy = fh.read()
                self.assertEqual(app_copy, addon_copy,
                                 f"tools/blender-addons/io_annocfg/{name} differs from app/{name}")


if __name__ == "__main__":
    unittest.main()
