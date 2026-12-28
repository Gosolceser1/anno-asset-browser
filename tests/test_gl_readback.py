"""app/gl_readback.py: a picture is read back without waiting for the card."""
import ctypes
import os
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
import gl_readback  # noqa: E402


class ReadbackTests(unittest.TestCase):
    def test_the_answer_comes_once_when_the_card_is_there(self):
        gl = mock.Mock()
        gl.glFenceSync.return_value = 77
        gl.glClientWaitSync.return_value = 0x911B       # not yet

        def fill(_target, _start, size, data):
            ctypes.memmove(data, (ctypes.c_float * 8)(*range(8)), size)
        gl.glGetBufferSubData.side_effect = fill
        read = gl_readback.Readback(gl, 2, 1)
        self.assertIsNone(read.answer())
        read.ask()
        self.assertTrue(read.under_way)
        self.assertIsNone(read.answer())
        gl.glGetBufferSubData.assert_not_called()
        gl.glClientWaitSync.return_value = gl_readback.GL_CONDITION_SATISFIED
        self.assertEqual(list(read.answer()), list(range(8)))
        self.assertFalse(read.under_way)
        self.assertIsNone(read.answer())
        gl.glDeleteSync.assert_called_once_with(77)


if __name__ == "__main__":
    unittest.main()
