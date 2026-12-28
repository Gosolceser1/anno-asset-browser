"""Which calls to the graphics driver let other threads run."""
import ctypes
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import gl_calls  # noqa: E402


class CallTests(unittest.TestCase):
    def test_only_calls_that_may_take_long_let_others_run(self):
        for name in ("glReadPixels", "glTexImage2D", "glBufferData", "glLinkProgram"):
            self.assertTrue(gl_calls.takes_long(name), name)
        for name in ("glUniform1i", "glDrawArrays", "glBindTexture", "glBufferSubData"):
            self.assertFalse(gl_calls.takes_long(name), name)

    def test_both_kinds_call_the_same_function(self):
        double = ctypes.CFUNCTYPE(ctypes.c_int, ctypes.c_int)(lambda value: 2 * value)
        address = ctypes.cast(double, ctypes.c_void_p).value
        for name in ("glUniform1i", "glReadPixels"):
            self.assertEqual(gl_calls.bound(name, address, ctypes.c_int, [ctypes.c_int])(21), 42)


if __name__ == "__main__":
    unittest.main()
