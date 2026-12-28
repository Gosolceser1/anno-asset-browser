"""Reading a small picture back from the graphics card without waiting for it.

A plain glReadPixels stands still until the card has drawn all that was asked for so
far, at night half of a frame. Here the card copies the picture into a buffer when it
gets there, and a fence tells when that is done: some frames later.
"""
from __future__ import annotations

import ctypes

from gl_targets import GL_FLOAT, GL_RGBA

GL_PIXEL_PACK_BUFFER, GL_STREAM_READ = 0x88EB, 0x88E1
GL_SYNC_GPU_COMMANDS_COMPLETE = 0x9117
GL_ALREADY_SIGNALED, GL_CONDITION_SATISFIED = 0x911A, 0x911C


class Readback:
    """One picture of floats at a time, *columns* x *rows* pixels of r, g, b, a."""

    def __init__(self, gl, columns, rows):
        self.gl, self._shape = gl, (columns, rows)
        self._data = (ctypes.c_float * (columns * rows * 4))()
        self._buffer = ctypes.c_uint()
        self._fence = None

    @property
    def under_way(self):
        return self._fence is not None

    def ask(self):
        """Have the picture of the current read framebuffer copied."""
        gl = self.gl
        self.forget()
        if not self._buffer.value:
            gl.glGenBuffers(1, ctypes.byref(self._buffer))
            gl.glBindBuffer(GL_PIXEL_PACK_BUFFER, self._buffer.value)
            gl.glBufferData(GL_PIXEL_PACK_BUFFER, ctypes.sizeof(self._data), None,
                            GL_STREAM_READ)
        gl.glBindBuffer(GL_PIXEL_PACK_BUFFER, self._buffer.value)
        gl.glReadPixels(0, 0, *self._shape, GL_RGBA, GL_FLOAT, None)
        gl.glBindBuffer(GL_PIXEL_PACK_BUFFER, 0)
        self._fence = gl.glFenceSync(GL_SYNC_GPU_COMMANDS_COMPLETE, 0)

    def answer(self):
        """The picture that was asked for, once; None as long as the card is not there."""
        if self._fence is None or self.gl.glClientWaitSync(self._fence, 0, 0) not in (
                GL_ALREADY_SIGNALED, GL_CONDITION_SATISFIED):
            return None
        gl = self.gl
        self.forget()
        gl.glBindBuffer(GL_PIXEL_PACK_BUFFER, self._buffer.value)
        gl.glGetBufferSubData(GL_PIXEL_PACK_BUFFER, 0, ctypes.sizeof(self._data), self._data)
        gl.glBindBuffer(GL_PIXEL_PACK_BUFFER, 0)
        return self._data

    def forget(self):
        """What was asked for is not wanted any more."""
        if self._fence is not None:
            self.gl.glDeleteSync(self._fence)
            self._fence = None

    def destroy(self):
        self.forget()
        if self._buffer.value:
            self.gl.glDeleteBuffers(1, ctypes.byref(self._buffer))
            self._buffer = ctypes.c_uint()
