"""Shader programs that the driver makes beside the drawing, on threads of its own.

To ask for anything of a program that is not done would wait for it: that is a stop of the
picture. So one is begun, asked now and then whether it is done, and used from then on.
"""
from __future__ import annotations

import ctypes

GL_VERTEX_SHADER, GL_FRAGMENT_SHADER = 0x8B31, 0x8B30
GL_COMPLETION_STATUS = 0x91B1
AS_MANY_AS_IT_LIKES = 0xFFFFFFFF


def can(gl):
    """Whether the driver of *gl* does so and tells when it is done."""
    if "makes_programs_beside" not in gl.__dict__:
        name = "glMaxShaderCompilerThreadsKHR"
        if getattr(gl, name, None) is None:
            gl._ext_optional(name, None, ctypes.c_uint)
        threads = getattr(gl, name, None)
        if threads is not None:         # NVIDIA's waits at the first question without it
            threads(AS_MANY_AS_IT_LIKES)
        gl.makes_programs_beside = threads is not None
    return gl.makes_programs_beside


def begin(gl, vertex, fragment):
    """``(program, vertex shader, fragment shader)`` that the driver works on from now on."""
    program, shaders = gl.glCreateProgram(), []
    for kind, source in ((GL_VERTEX_SHADER, vertex), (GL_FRAGMENT_SHADER, fragment)):
        shader, text = gl.glCreateShader(kind), source.encode("utf-8")
        pointer, length = ctypes.c_char_p(text), ctypes.c_int(len(text))
        gl.glShaderSource(shader, 1, ctypes.byref(pointer), ctypes.byref(length))
        gl.glCompileShader(shader)
        gl.glAttachShader(program, shader)
        shaders.append(shader)
    gl.glLinkProgram(program)
    return program, *shaders


def is_made(gl, begun):
    """Whether the driver is done with it, well or not."""
    done = ctypes.c_int(1)
    gl.glGetProgramiv(begun[0], GL_COMPLETION_STATUS, ctypes.byref(done))
    return bool(done.value)


def forget(gl, begun):
    """Nobody wants it any more."""
    program, *shaders = begun
    gl.glDeleteProgram(program)
    for shader in shaders:
        gl.glDeleteShader(shader)
