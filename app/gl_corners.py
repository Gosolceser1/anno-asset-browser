"""Each corner of a mesh that several triangles share, worked out once by the graphics card.

The vertex buffers here hold three corners for every triangle, so a corner that six triangles
share stands there six times, and the card moved it six times, in every shadow and depth pass
again. The game's meshes name their corners by number. So do the draws here: the buffers stay
as they are, and a list says for every corner which one is the first like it. What the card
has just worked out it takes again.
"""
from __future__ import annotations

import ctypes
from array import array

import figure_steps
import rust_library

GL_ELEMENT_ARRAY_BUFFER, GL_COPY_WRITE_BUFFER = 0x8893, 0x8F37
GL_UNSIGNED_INT, GL_STATIC_DRAW = 0x1405, 0x88E4
BYTES = 4               # of a number in the list
SECTION = 3 << 14       # corners.rs: a corner names none but earlier ones of its own section


def place(corner):
    """Where the draw of the triangles from *corner* on begins in the list."""
    return ctypes.c_void_p(BYTES * corner)


def first_like(count, streams):
    """For each of *count* corners the first of its section with the same numbers in all
    *streams*: buffers with as many bytes for every corner, None for one that is not there.
    Without the library every corner names itself."""
    streams = [memoryview(own).cast("B") for own in streams if own is not None and len(own)]
    first = array("I", bytes(BYTES * count))
    library = rust_library.load("picture", figure_steps.VERSION)
    if library is not None and count and streams:
        call = library.anno_picture_first_corners
        call.restype, call.argtypes = ctypes.c_int32, (
            ctypes.c_size_t, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_size_t, ctypes.c_void_p)
        held = [(ctypes.c_char * own.nbytes).from_buffer(own) for own in streams]
        starts = (ctypes.c_void_p * len(held))(*map(ctypes.addressof, held))
        sizes = (ctypes.c_size_t * len(held))(*(own.nbytes // count for own in streams))
        if (all(size * count == own.nbytes for size, own in zip(sizes, streams))
                and call(count, starts, sizes, len(held), first.buffer_info()[0])
                == rust_library.DONE):
            return first
    return array("I", range(count))


class Corners:
    """The list of one vertex array."""

    def __init__(self):
        self._buffer = 0
        self._first = array("I")
        self._loose = {}            # first corner -> how many from there name themselves

    def upload(self, gl, first):
        """Give the bound vertex array the list *first* (first_like)."""
        self._first, self._loose = first, {}
        if not self._buffer:
            handle = ctypes.c_uint()
            gl.glGenBuffers(1, ctypes.byref(handle))
            self._buffer = handle.value
        self._fill(gl, first)

    def divide(self, gl, numbers):
        """Corners that differ in *numbers*, a further buffer, are no longer one. The vertex
        array is bound."""
        self._fill(gl, first_like(len(self._first), (self._first, numbers)))

    def loosen(self, gl, first, count):
        """The *count* corners from *first* on are about to move, each for itself."""
        if self._loose.get(first, 0) >= count or not self._buffer:
            return
        self._loose[first] = count
        # Those behind them in the section may name one of them.
        end = min(len(self._first), -(-(first + count) // SECTION) * SECTION)
        own = array("I", range(first, end))
        self._first[first:end] = own
        # Not as the list of a vertex array: that would change the one that is bound.
        gl.glBindBuffer(GL_COPY_WRITE_BUFFER, self._buffer)
        gl.glBufferSubData(GL_COPY_WRITE_BUFFER, BYTES * first, BYTES * len(own),
                           ctypes.c_void_p(own.buffer_info()[0]))
        gl.glBindBuffer(GL_COPY_WRITE_BUFFER, 0)

    def _fill(self, gl, first):
        gl.glBindBuffer(GL_ELEMENT_ARRAY_BUFFER, self._buffer)
        gl.glBufferData(GL_ELEMENT_ARRAY_BUFFER, BYTES * len(first),
                        ctypes.c_void_p(first.buffer_info()[0]), GL_STATIC_DRAW)

    def destroy(self, gl):
        if self._buffer:
            gl.glDeleteBuffers(1, ctypes.byref(ctypes.c_uint(self._buffer)))
        self.__init__()
