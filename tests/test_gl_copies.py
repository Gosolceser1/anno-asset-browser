"""Copies of shared meshes: what the card is told, and when."""
import sys
import types
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import gl_copies  # noqa: E402

DRAWS = ("glDrawElementsInstanced", "glDrawElementsInstancedBaseInstance")
SETTINGS = ("glBindBuffer", "glEnableVertexAttribArray", "glVertexAttribDivisor",
            "glVertexAttribPointer")


def drawn(call):
    """Per draw: first corner, corners, instances, and the first instance where it is named."""
    return [((begins.value or 0) // 4, count, *more)
            for _mode, count, _kind, begins, *more in (one.args for one in call.mock_calls)]


class CopiesTests(unittest.TestCase):
    def card(self, named=True):
        return types.SimpleNamespace(
            **{name: mock.Mock() for name in SETTINGS + DRAWS[:1 + named]})

    def test_the_buffer_is_described_once_for_all_blocks(self):
        gl = self.card()
        copies = gl_copies.Copies(gl)
        copies.draw("model", (7, 4), 0, 10, 1, (0, 36))
        copies.draw("model", (7, 4), 40, 5, 1, (36, 12))
        gl.glVertexAttribPointer.assert_called_once()
        self.assertEqual(drawn(gl.glDrawElementsInstancedBaseInstance),
                         [(0, 36, 10, 0), (36, 12, 5, 10)])

    def test_another_buffer_or_repeat_is_described_again(self):
        gl = self.card()
        copies = gl_copies.Copies(gl)
        for array, source, times in (("model", (7, 4), 1), ("model", (8, 4), 1),
                                     ("model", (8, 4), 3), ("levels", (8, 4), 3),
                                     ("model", (8, 4), 3)):
            copies.draw(array, source, 0, 2, times, (0, 3))
        self.assertEqual(gl.glVertexAttribPointer.call_count, 4)
        self.assertEqual(drawn(gl.glDrawElementsInstancedBaseInstance)[-1][2], 2 * 3)

    def test_an_old_driver_is_told_the_place_of_every_block(self):
        gl = self.card(named=False)
        copies = gl_copies.Copies(gl)
        copies.draw("model", (7, 2), 0, 10, 1, (0, 36))
        copies.draw("model", (7, 2), 20, 5, 1, (36, 12))
        self.assertEqual([call.args[5].value or 0
                          for call in gl.glVertexAttribPointer.mock_calls], [0, 80])
        self.assertEqual(drawn(gl.glDrawElementsInstanced)[-1], (36, 12, 5))

    def test_leaving_makes_the_next_copies_start_anew(self):
        gl = self.card()
        copies = gl_copies.Copies(gl)
        self.assertFalse(copies.leave("model"))
        copies.draw("model", (7, 4), 0, 1, 1, (0, 3))
        self.assertTrue(copies.leave("model"))
        self.assertFalse(copies.leave("model"))
        copies.draw("model", (7, 4), 0, 1, 1, (0, 3))
        self.assertEqual(gl.glVertexAttribPointer.call_count, 2)


if __name__ == "__main__":
    unittest.main()
