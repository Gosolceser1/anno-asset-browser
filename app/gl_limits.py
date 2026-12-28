"""What the viewer's shaders need from a graphics card, against what it offers.

The numbers needed are counted in the shader text and in the texture slots
handed out, so they follow every change of the shaders. The numbers offered
come from the driver.
"""
from __future__ import annotations

import ctypes
import re

GL_VERSION = 0x1F02
GL_RENDERER = 0x1F01
GL_MAX_TEXTURE_IMAGE_UNITS = 0x8872             # one fragment shader
GL_MAX_VERTEX_TEXTURE_IMAGE_UNITS = 0x8B4C      # one vertex shader
GL_MAX_COMBINED_TEXTURE_IMAGE_UNITS = 0x8B4D    # all slots together

_COMMENT = re.compile(r"//[^\n]*|/\*.*?\*/", re.S)
_SAMPLER = re.compile(r"\buniform\s+(?:(?:low|medium|high)p\s+)?([iu]?sampler\w+)\s+(\w+)")
_SHADER_VERSION = re.compile(r"^#version (\d)(\d)0", re.M)
_DRIVER_VERSION = re.compile(r"(\d+)\.(\d+)")


def samplers(source):
    """``{name: type}`` of the textures a GLSL *source* declares."""
    return {name: kind for kind, name in _SAMPLER.findall(_COMMENT.sub("", source))}


def shader_version(source):
    """The OpenGL version, ``(3, 3)``, that a shader's #version line asks for."""
    found = _SHADER_VERSION.search(source)
    return int(found[1]), int(found[2])


def driver_version(gl):
    """The OpenGL version of the current context; None when it gives none."""
    found = _DRIVER_VERSION.search(_text(gl, GL_VERSION))
    return (int(found[1]), int(found[2])) if found else None


def version_problem(gl, needed):
    """Why this driver is too old for OpenGL *needed*, or ""."""
    offered = driver_version(gl)
    if offered is None or offered >= needed:
        return ""
    return ("the 3D view needs OpenGL %d.%d, but this graphics driver (%s) offers %d.%d"
            % (*needed, _text(gl, GL_RENDERER) or "unknown", *offered))


class TextureLimits:
    """The driver's texture limits beside the main shader's needs.
    *fragments*: the versions of its fragment shader; the largest counts."""

    def __init__(self, gl, vertex, fragments, last_unit):
        self.rows = (
            ("textures in the main shader", max(len(samplers(text)) for text in fragments),
             _number(gl, GL_MAX_TEXTURE_IMAGE_UNITS)),
            ("textures in the vertex shader", len(samplers(vertex)),
             _number(gl, GL_MAX_VERTEX_TEXTURE_IMAGE_UNITS)),
            ("texture slots", last_unit + 1,
             _number(gl, GL_MAX_COMBINED_TEXTURE_IMAGE_UNITS)),
        )

    def report(self):
        """``{what: "needed of offered"}`` for the log."""
        return {what: f"{needed} of {offered}" for what, needed, offered in self.rows}

    def problem(self):
        """What this card has too few of, in words, or "". A limit the driver
        does not tell (0) is no reason to give up."""
        short = [f"{needed} {what} (it has {offered})"
                 for what, needed, offered in self.rows if 0 < offered < needed]
        return "the 3D view needs more than this graphics card offers: " + ", ".join(
            short) if short else ""


def _number(gl, name):
    value = ctypes.c_int(0)
    gl.glGetIntegerv(name, ctypes.byref(value))
    return value.value


def _text(gl, name):
    return (gl.glGetString(name) or b"").decode("utf-8", "replace")
