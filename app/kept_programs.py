"""Programs for the graphics card that its driver has made once: they are kept in a file, for
making one again holds the picture up for a quarter of a second, although the driver can do it
beside the drawing. Each is kept for its own text and driver; of another one the driver refuses it.
"""
from __future__ import annotations

import ctypes
import hashlib
import os
import struct

import sound_common

GL_LINK_STATUS, GL_PROGRAM_BINARY_LENGTH = 0x8B82, 0x8741
GL_VENDOR, GL_RENDERER, GL_VERSION = 0x1F00, 0x1F01, 0x1F02
LARGEST = 1 << 26       # bytes: no program is so large


def _able(gl):
    number, whole, there = ctypes.c_uint, ctypes.c_int, ctypes.c_void_p
    for name, *kinds in (("glGetProgramBinary", number, whole, there, there, there),
                         ("glProgramBinary", number, number, there, whole)):
        if getattr(gl, name, None) is None:
            gl._ext_optional(name, None, *kinds)
        if getattr(gl, name, None) is None:
            return False
    return True


def path_of(gl, text, folder=None):
    """The file for the program with that *text* (bytes) and this driver, "" without a folder."""
    folder = sound_common.browser_cache_dir() if folder is None else folder
    if not folder:
        return ""
    own = hashlib.sha256(text)
    for name in (GL_VENDOR, GL_RENDERER, GL_VERSION):
        own.update(b"\0" + (gl.glGetString(name) or b""))
    return os.path.join(folder, f"program-{own.hexdigest()[:40]}.bin")


def load(gl, text, folder=None):
    """The program that was kept, 0 without one."""
    if not _able(gl):
        return 0
    try:
        with open(path_of(gl, text, folder), "rb") as file:
            data = file.read(LARGEST)
    except OSError:
        return 0
    if len(data) <= 4:
        return 0
    program, status = gl.glCreateProgram(), ctypes.c_int()
    gl.glProgramBinary(program, struct.unpack("<I", data[:4])[0], data[4:], len(data) - 4)
    gl.glGetError()                     # that it is refused is no error of the picture
    gl.glGetProgramiv(program, GL_LINK_STATUS, ctypes.byref(status))
    if status.value:
        return program
    gl.glDeleteProgram(program)
    return 0


def keep(gl, text, program, folder=None):
    """Keep the *program* that was made from *text*; whether that went well."""
    if not program or not _able(gl):
        return False
    size, got, kind = ctypes.c_int(), ctypes.c_int(), ctypes.c_uint()
    gl.glGetProgramiv(program, GL_PROGRAM_BINARY_LENGTH, ctypes.byref(size))
    if not 0 < size.value < LARGEST:
        return False
    data = ctypes.create_string_buffer(size.value)
    gl.glGetProgramBinary(program, size.value, ctypes.byref(got), ctypes.byref(kind), data)
    if gl.glGetError() or not got.value:
        return False
    path = path_of(gl, text, folder)
    if not path:
        return False
    beside = f"{path}.{os.getpid()}.tmp"
    try:
        with open(beside, "wb") as file:
            file.write(struct.pack("<I", kind.value) + data.raw[:got.value])
        os.replace(beside, path)
    except OSError:
        return False
    return True
