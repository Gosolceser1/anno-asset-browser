"""The fifth to sixteenth bone of a vertex, for the models that have them.

The game skins with up to 16 bones per vertex (Anno 1800
``data/shaders/include/model_base.fxh``, Anno 117
``include/functions_skinning.fxh``; ``NUM_BONES_PER_VERTEX``). The main vertex
buffer holds the four heaviest of each corner; the others lie in a buffer of
their own, which only a model with such corners gets (kraken, portraits).
"""
from __future__ import annotations

import ctypes
from array import array
from itertools import chain
from operator import itemgetter

import model_triangles
import shared_geometry

FIRST_LOCATION = 10         # 10..15
SETS = 3                    # sets of four past the first
CORNER_FLOATS = SETS * 8    # joints and weights of each set

# influence(k): joint and weight k, the heaviest first. From k = 4 on a weight
# of 0 ends the list. Named inputs, not an array: NVIDIA's compiler fails on
# an input array indexed by a loop variable.
GLSL = """
layout(location = 10) in vec4 a_joints1;   // sets 1..3 (gl_influences)
layout(location = 11) in vec4 a_weights1;
layout(location = 12) in vec4 a_joints2;
layout(location = 13) in vec4 a_weights2;
layout(location = 14) in vec4 a_joints3;
layout(location = 15) in vec4 a_weights3;
vec2 influence(int k) {
    int at = k % 4;
    if (k < 4) return vec2(a_joints[at], a_weights[at]);
    if (k < 8) return vec2(a_joints1[at], a_weights1[at]);
    if (k < 12) return vec2(a_joints2[at], a_weights2[at]);
    return vec2(a_joints3[at], a_weights3[at]);
}
"""


def interleave(model, order, instanced=()):
    """The further influences of the corners gl_viewer.interleave_vertices
    writes, for the materials in *order*; None when no corner has any."""
    skins = getattr(model, "vertex_skin", None) or ()
    if getattr(model, "skin", None) is None or max(
            map(len, map(itemgetter(0), _records(model, skins))), default=0) <= 4:
        return None
    per_material = {material: array("f") for material in order}
    nothing = (0.0,) * CORNER_FLOATS
    for material, first, last in chain.from_iterable(
            model_triangles.between(model, *drawn)
            for drawn in shared_geometry.drawn_ranges(model, instanced)):
        out = per_material[material]
        for corner in range(first * 3, last * 3):
            joints, weights = skins[corner] if corner < len(skins) else ((), ())
            if len(joints) <= 4:
                out.extend(nothing)
                continue
            for start in range(4, 4 + SETS * 4, 4):
                for values in (joints, weights):
                    four = values[start:start + 4]
                    out.extend(four)
                    out.extend((0.0,) * (4 - len(four)))
    data = array("f")
    for material in order:
        data.extend(per_material[material])
    return data


def _records(model, skins):
    """Every joints and weights record of *model*, most of them once: a primitive has
    one for all its corners or one for each vertex, a repeated one those of its first."""
    surface = getattr(model, "surface", None)
    if surface is None:
        records = getattr(skins, "records", None)
        yield from records() if callable(records) else skins
        return
    for block, first, last in surface.between(0, len(surface)):
        if block.skin is None:
            yield from shared_geometry.corner_skins(skins, first * 3, last * 3)
        elif isinstance(block.skin, dict):
            yield from () if block.shift else block.skin.values()
        else:
            yield block.skin


class InfluenceBuffer:
    """The buffer of one renderer, read by the vertex array bound at upload."""

    def __init__(self):
        self._vbo = 0

    def upload(self, gl, data, array_buffer, usage, float_type):
        """Give the bound vertex array *data* (``interleave``; None: nothing)."""
        for location in range(FIRST_LOCATION, FIRST_LOCATION + SETS * 2):
            gl.glDisableVertexAttribArray(location)
        self.clear(gl)
        if data is None:
            return
        if not self._vbo:
            handle = ctypes.c_uint()
            gl.glGenBuffers(1, ctypes.byref(handle))
            self._vbo = handle.value
        gl.glBindBuffer(array_buffer, self._vbo)
        gl.glBufferData(array_buffer, len(data) * data.itemsize,
                        ctypes.c_void_p(data.buffer_info()[0]), usage)
        for step in range(SETS * 2):
            gl.glEnableVertexAttribArray(FIRST_LOCATION + step)
            gl.glVertexAttribPointer(FIRST_LOCATION + step, 4, float_type, 0,
                                     CORNER_FLOATS * 4, ctypes.c_void_p(step * 16))

    @staticmethod
    def clear(gl):
        """What a vertex array without this buffer reads: no influence."""
        for location in range(FIRST_LOCATION, FIRST_LOCATION + SETS * 2):
            gl.glVertexAttrib4f(location, 0.0, 0.0, 0.0, 0.0)
