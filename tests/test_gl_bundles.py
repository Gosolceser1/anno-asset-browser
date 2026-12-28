"""Shared meshes of a depth pass in one call: what the card is told to draw."""
import ctypes
import sys
import types
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import gl_bundles  # noqa: E402
import gl_copies  # noqa: E402

NAMES = ("glGenBuffers", "glDeleteBuffers", "glBindBuffer", "glEnableVertexAttribArray",
         "glVertexAttribDivisor", "glVertexAttribPointer", "glMultiDrawElementsIndirect",
         "glDrawElementsInstanced", "glDrawElementsInstancedBaseInstance")


class BundlesTests(unittest.TestCase):
    def setUp(self):
        self.sent = []

        def data(_target, size, pointer, _usage):
            self.sent += (ctypes.c_uint * (size // 4)).from_address(pointer.value)
        self.gl = types.SimpleNamespace(**{name: mock.Mock() for name in NAMES},
                                        glBufferData=data)

        def made(_count, handle):
            handle._obj.value = 9
        self.gl.glGenBuffers.side_effect = made

    def test_every_draw_stands_in_the_buffer_as_it_was_drawn_alone(self):
        draws = [gl_bundles.Draw("model", (7, 4), 40, 5, (36, 12)),
                 gl_bundles.Draw("model", (7, 4), 0, 10, (0, 36))]
        gl_bundles.Bundles(self.gl, [draws], 3)
        copies = gl_copies.Copies(self.gl)
        for draw in draws:
            copies.draw(draw.array, draw.source, draw.first, draw.copies, 3, draw.corners)
        alone = [call.args for call in self.gl.glDrawElementsInstancedBaseInstance.mock_calls]
        for number, (_mode, count, _kind, begins, instances, base) in enumerate(alone):
            self.assertEqual(self.sent[number * 5:number * 5 + 5],
                             [count, instances, (begins.value or 0) // 4, 0, base])

    def test_one_call_for_all_that_read_the_same_buffers(self):
        near, far = (gl_bundles.Draw(name, (7, 4), 8, 2, (0, 3)) for name in ("model", "far"))
        bundles, bound = gl_bundles.Bundles(self.gl, [[near, far, near], [far], []], 1), []
        copies = gl_copies.Copies(self.gl)
        for group in range(3):
            bundles.draw(group, copies, bound.append)
        self.assertEqual(bound, ["model", "far", "far"])
        self.assertEqual([(call.args[2].value or 0, call.args[3]) for call in
                          self.gl.glMultiDrawElementsIndirect.mock_calls],
                         [(0, 2), (40, 1), (60, 1)])
        self.assertEqual(self.gl.glVertexAttribPointer.call_count, 2)
        bundles.destroy()
        self.gl.glDeleteBuffers.assert_called_once()

    def test_nothing_to_draw_makes_no_buffer(self):
        gl_bundles.Bundles(self.gl, [[]], 1).destroy()
        self.gl.glGenBuffers.assert_not_called()


if __name__ == "__main__":
    unittest.main()
