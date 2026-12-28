"""How Python calls the graphics driver.

ctypes lets go of Python's lock (the GIL) around every call. A frame makes thousands of
calls that take under a microsecond, and at each of them a loading thread could take the
lock and keep the picture waiting for it. So the short ones keep it; it is given away
only by those that may take long: uploads, reading back and building shaders.
"""
from __future__ import annotations

import ctypes
import struct

_LONG = ("glTexImage", "glTexSubImage", "glCompressedTex", "glBufferData", "glGenerateMipmap",
         "glReadPixels", "glCompileShader", "glLinkProgram", "glGetShaderiv", "glGetProgramiv",
         "glFlush", "glFinish")
# The two kinds of call are one and the same only in a 64-bit program.
_SAME_CALLS = struct.calcsize("P") == 8


def takes_long(name):
    return name.startswith(_LONG)


def bound(name, address, restype, argtypes):
    """The driver's function *name* at *address* for Python."""
    kind = ctypes.PYFUNCTYPE if _SAME_CALLS and not takes_long(name) else ctypes.WINFUNCTYPE
    return kind(restype, *argtypes)(address)
