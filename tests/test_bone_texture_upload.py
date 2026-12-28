"""The bone palette texture is allocated once per size, then refilled in place.

set_bones runs every animation frame; it called glTexImage2D (reallocating the
RGBA32F storage and resetting its filters) on each one.
"""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import gl_viewer  # noqa: E402


class _FakeGL:
    def __init__(self):
        self.calls = []

    def __getattr__(self, name):
        def record(*args):
            self.calls.append(name)
            return 0
        return record


def _renderer():
    renderer = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
    renderer.gl = _FakeGL()
    renderer.program = 11
    renderer.skin_program = 22
    renderer.skin_loc = {"u_bone_tex": 1, "u_bone_count": 2}
    renderer.skin_shadow_program = 0
    renderer._bone_tex = 5
    return renderer


IDENTITY = list(gl_viewer.IDENTITY_MAT4)


class BoneTextureUploadTests(unittest.TestCase):
    def uploads(self, renderer, bones):
        renderer.gl.calls.clear()
        renderer.set_bones([IDENTITY] * bones)
        return [name for name in renderer.gl.calls
                if name in ("glTexImage2D", "glTexSubImage2D")]

    def test_same_size_frames_refill_in_place(self):
        renderer = _renderer()
        self.assertEqual(self.uploads(renderer, 33), ["glTexImage2D"])
        self.assertEqual(self.uploads(renderer, 33), ["glTexSubImage2D"])
        self.assertEqual(self.uploads(renderer, 33), ["glTexSubImage2D"])

    def test_new_size_reallocates(self):
        renderer = _renderer()
        self.uploads(renderer, 33)
        self.assertEqual(self.uploads(renderer, 34), ["glTexImage2D"])
        # Past 256 bones the palette is 1024 texels wide and grows by rows.
        self.assertEqual(self.uploads(renderer, 300), ["glTexImage2D"])
        self.assertEqual(self.uploads(renderer, 400), ["glTexSubImage2D"])


if __name__ == "__main__":
    unittest.main()
