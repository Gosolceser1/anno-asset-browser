"""Work that keeps the graphics card busy, so that what follows it can be timed.

The card's clock tells when a pass was done, not whether the card worked all the while: it may
have stood idle because Python had not asked for the next draw yet. So a picture whose time on
the card is measured gets a long, empty task in front. Python asks for the whole picture while
the card is still at that; then it draws the picture in one go, without a gap.
"""
from __future__ import annotations

import ctypes

GL_COMPUTE_SHADER, GL_COMPILE_STATUS, GL_LINK_STATUS = 0x91B9, 0x8B81, 0x8B82
GL_SHADER_STORAGE_BUFFER, GL_STREAM_COPY = 0x90D2, 0x88E2
GL_CURRENT_PROGRAM, GL_ALL_BARRIER_BITS = 0x8B8D, 0xFFFFFFFF
BINDING = 7             # gl_least_alpha and gl_material_table have the lower ones
FIRST = 200_000         # turns of the loop, until the card's clock has told how long they take
MOST = 0.25             # seconds of it at once: Windows restarts a driver after two

SHADER = """
#version 430
layout(local_size_x = 64) in;
layout(std430, binding = %d) buffer Out { float found[64]; };
uniform int u_turns;
void main() {
    float value = float(gl_LocalInvocationID.x + 1u);
    for (int turn = 0; turn < u_turns; ++turn)
        value = fract(sin(value + float(turn)) * 43758.5453);
    found[gl_LocalInvocationID.x] = value;
}
""" % BINDING


class CardBusy:
    """Empty work for the card that draws with *gl* (gl_viewer._GL)."""

    def __init__(self, gl):
        self.gl = gl
        self._program = None        # 0: this driver cannot
        self._buffer = ctypes.c_uint()
        self._a_second = None       # turns of the loop
        self._turns = 0             # of the last one
        self.works = False          # whether this driver has done such a task

    def fill(self, seconds):
        """Ask for about *seconds* of work; False when this driver has no such task. It leaves
        everything as it was but the time."""
        if not self._ready():
            return False
        gl, program = self.gl, ctypes.c_int()
        gl.glGetIntegerv(GL_CURRENT_PROGRAM, ctypes.byref(program))
        self._turns = (FIRST if self._a_second is None
                       else max(1, int(min(seconds, MOST) * self._a_second)))
        gl.glUseProgram(self._program)
        gl.glUniform1i(self._where, self._turns)
        gl.glBindBufferBase(GL_SHADER_STORAGE_BUFFER, BINDING, self._buffer.value)
        gl.glDispatchCompute(1, 1, 1)
        gl.glMemoryBarrier(GL_ALL_BARRIER_BITS)     # what follows begins when it is over
        gl.glUseProgram(program.value)
        self.works = True
        return True

    def took(self, seconds):
        """The last one was *seconds* long, by the card's clock."""
        if seconds > 0.0 and self._turns:
            self._a_second = self._turns / seconds

    def destroy(self):
        if self._program:
            self.gl.glDeleteProgram(self._program)
            self.gl.glDeleteBuffers(1, ctypes.byref(self._buffer))
        self._program, self._buffer = None, ctypes.c_uint()

    def _ready(self):
        if self._program is None:
            self._program = self._build() or 0
        return bool(self._program)

    def _build(self):
        gl, number = self.gl, ctypes.c_uint
        for name, *kinds in (("glDispatchCompute", number, number, number),
                             ("glMemoryBarrier", number)):
            if getattr(gl, name, None) is None:
                gl._ext_optional(name, None, *kinds)
            if getattr(gl, name, None) is None:
                return None
        status, program = ctypes.c_int(), gl.glCreateProgram()
        shader = gl.glCreateShader(GL_COMPUTE_SHADER)
        text = ctypes.c_char_p(SHADER.strip().encode("ascii"))
        gl.glShaderSource(shader, 1, ctypes.byref(text), None)
        gl.glCompileShader(shader)
        gl.glGetShaderiv(shader, GL_COMPILE_STATUS, ctypes.byref(status))
        if status.value:
            gl.glAttachShader(program, shader)
            gl.glLinkProgram(program)
            gl.glGetProgramiv(program, GL_LINK_STATUS, ctypes.byref(status))
        gl.glDeleteShader(shader)
        if not status.value:
            gl.glDeleteProgram(program)
            return None
        self._where = gl.glGetUniformLocation(program, b"u_turns")
        gl.glGenBuffers(1, ctypes.byref(self._buffer))
        gl.glBindBuffer(GL_SHADER_STORAGE_BUFFER, self._buffer.value)
        gl.glBufferData(GL_SHADER_STORAGE_BUFFER, 64 * 4, None, GL_STREAM_COPY)
        gl.glBindBuffer(GL_SHADER_STORAGE_BUFFER, 0)
        return program
