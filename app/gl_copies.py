"""Draws the copies of shared meshes without describing them anew each time.

Every copy has a few numbers of its own (live_ground.LOCATION: joint shift, ground
share, piece, place). Which buffer they come from belongs to the vertex array, so
it is said once; a draw then only names its first copy. Drivers without that
(before OpenGL 4.2) are told the place in the buffer for every block.
"""
from __future__ import annotations

import ctypes

import gl_corners
from live_ground import LOCATION

GL_TRIANGLES, GL_ARRAY_BUFFER, GL_FLOAT = 0x0004, 0x8892, 0x1406


class Copies:
    """What the vertex arrays of one renderer read their copies from."""

    def __init__(self, gl):
        self.gl = gl
        self._named = getattr(gl, "glDrawElementsInstancedBaseInstance", None) is not None
        self._reads = {}        # vertex array -> (buffer, floats, times, first float)

    def draw(self, array, source, first, copies, times, corners):
        """Draw *copies*, each *times* times in a row, with *corners* (first, count)
        of the bound vertex *array*. They stand from float *first* on in *source*:
        (buffer, floats per copy)."""
        floats = source[1]
        base = first // floats if self._named else 0
        self.read(array, source, times, first - base * floats)
        begins, count = gl_corners.place(corners[0]), corners[1]
        if self._named:
            self.gl.glDrawElementsInstancedBaseInstance(
                GL_TRIANGLES, count, gl_corners.GL_UNSIGNED_INT, begins, copies * times, base)
        else:
            self.gl.glDrawElementsInstanced(
                GL_TRIANGLES, count, gl_corners.GL_UNSIGNED_INT, begins, copies * times)

    def read(self, array, source, times, first=0):
        """The bound vertex *array* reads its copies from *source* from now on, see draw."""
        reads = *source, times, first
        if self._reads.get(array) != reads:
            self._read(*reads)
            self._reads[array] = reads

    def _read(self, buffer, floats, times, first):
        gl = self.gl
        gl.glBindBuffer(GL_ARRAY_BUFFER, buffer)
        gl.glEnableVertexAttribArray(LOCATION)
        gl.glVertexAttribDivisor(LOCATION, times)
        gl.glVertexAttribPointer(LOCATION, floats, GL_FLOAT, 0, 4 * floats,
                                 ctypes.c_void_p(first * 4))

    def reading(self, array):
        """Whether vertex *array* reads copies now."""
        return array in self._reads

    def leave(self, array):
        """True when vertex *array* read copies and is about to read something else."""
        return self._reads.pop(array, None) is not None

    def forget(self):
        self._reads.clear()
