"""Draws of shared meshes that follow each other with the same settings, in one call.

A theatre's depth passes draw 900 meshes a frame, and each call costs Python and the driver
some microseconds. The card can read the numbers of many draws from a buffer itself
(glMultiDrawElementsIndirect, from OpenGL 4.3 on); they change only when the copies do. The
order of the draws does not matter to a depth picture, nor does it to the shaders which of
them it is.
"""
from __future__ import annotations

import ctypes
from array import array
from dataclasses import dataclass

import gl_corners

GL_TRIANGLES, GL_DRAW_INDIRECT_BUFFER, GL_STATIC_DRAW = 0x0004, 0x8F3F, 0x88E4
# Corners, instances, first in the list of corners, what is added to each, first instance.
COMMAND = 5
BYTES = 4 * COMMAND


@dataclass(frozen=True)
class Draw:
    """*copies* of the *corners* (first, count) of the vertex *array*. Their numbers begin at
    the float *first* of *source*: (buffer, floats per copy)."""
    array: str
    source: tuple
    first: int
    copies: int
    corners: tuple
    run: tuple = None       # whose first and copies change: gl_place_levels numbers(run)


class Following:
    """Draw commands of which some are of people who change their mesh."""

    def __init__(self, gl, times=1):
        self.gl, self._times = gl, times
        self._moving, self._version = [], None
        self.commands = array("I")

    def add(self, draw):
        first, count = draw.corners
        floats = draw.source[1] if draw.source else 1
        if draw.run is not None:
            self._moving.append((len(self.commands), draw.run, floats))
        self.commands.extend((count, draw.copies * self._times, first, 0,
                              draw.first // floats if draw.source else 0))

    def follow(self, levels, buffer):
        """Take over the numbers of the PlaceLevels *levels* into *buffer*."""
        if not self._moving or self._version == levels.version:
            return
        self._version, commands = levels.version, self.commands
        for at, run, floats in self._moving:
            first, copies = levels.numbers(run)
            commands[at + 1], commands[at + 4] = copies * self._times, first // floats
        gl = self.gl
        gl.glBindBuffer(GL_DRAW_INDIRECT_BUFFER, buffer)
        gl.glBufferSubData(GL_DRAW_INDIRECT_BUFFER, 0, len(commands) * commands.itemsize,
                           ctypes.c_void_p(commands.buffer_info()[0]))


class Bundles:
    """The draws of one pass, group by group."""

    def __init__(self, gl, groups, times):
        """*groups*: the Draws of each; every copy is drawn *times* times in a row."""
        self.gl, self._times = gl, times
        self._groups = []           # per group (array, source, its first command, how many)
        self._following = Following(gl, times)
        commands = self._following.commands
        for draws in groups:
            sorts = {}
            for draw in draws:
                sorts.setdefault((draw.array, draw.source), []).append(draw)
            own = []
            for (name, source), alike in sorts.items():
                own.append((name, source, len(commands) // COMMAND, len(alike)))
                for draw in alike:
                    self._following.add(draw)
            self._groups.append(own)
        self._buffer = ctypes.c_uint()
        if commands:
            gl.glGenBuffers(1, ctypes.byref(self._buffer))
            gl.glBindBuffer(GL_DRAW_INDIRECT_BUFFER, self._buffer.value)
            gl.glBufferData(GL_DRAW_INDIRECT_BUFFER, len(commands) * commands.itemsize,
                            ctypes.c_void_p(commands.buffer_info()[0]), GL_STATIC_DRAW)

    def follow(self, levels):
        """Draw people with the meshes that the PlaceLevels *levels* chose last."""
        self._following.follow(levels, self._buffer.value)

    def draw(self, number, copies, bind):
        """Draw the group *number*; *bind(array)* binds a vertex array, *copies* is the
        gl_copies.Copies of the renderer."""
        for name, source, first, count in self._groups[number]:
            bind(name)
            copies.read(name, source, self._times)
            self.gl.glBindBuffer(GL_DRAW_INDIRECT_BUFFER, self._buffer.value)
            self.gl.glMultiDrawElementsIndirect(
                GL_TRIANGLES, gl_corners.GL_UNSIGNED_INT, ctypes.c_void_p(first * BYTES), count, 0)

    def destroy(self):
        if self._buffer.value:
            self.gl.glDeleteBuffers(1, ctypes.byref(self._buffer))
            self._buffer = ctypes.c_uint()
