"""The smallest alpha of a texture: whether an alpha test can cut a hole at all.

Every material of a building of Anno 117 may have holes, and nearly none has: the theatre has
91 of them. For its shadow each needed its own picture bound, for a test that always passes.
What passes everywhere is drawn like a solid wall, all of it in one call (depth_groups).

The graphics card looks through all texels of all sizes of the picture itself, as it unpacks
them, so nothing is guessed from the file. Between texels it only mixes, which never gives
less than the smallest. Without compute shaders (OpenGL 4.3) no texture is called whole.
"""
from __future__ import annotations

import ctypes

GL_COMPUTE_SHADER, GL_COMPILE_STATUS, GL_LINK_STATUS = 0x91B9, 0x8B81, 0x8B82
GL_SHADER_STORAGE_BUFFER, GL_STREAM_READ = 0x90D2, 0x88E1
GL_BUFFER_UPDATE_BARRIER_BIT = 0x0200
GL_TEXTURE_2D, GL_TEXTURE0 = 0x0DE1, 0x84C0
GL_TEXTURE_WIDTH, GL_TEXTURE_HEIGHT = 0x1000, 0x1001
SIDE = 64               # texels a side that one work group looks at
LEVELS = 16
SPARE = 2.0 / 255.0     # for the rounding of the card's mixing

SHADER = """
#version 430
layout(local_size_x = 8, local_size_y = 8) in;
layout(std430, binding = 0) buffer Least { uint least[]; };
uniform sampler2D u_tex;
uniform int u_level;
uniform int u_slot;
void main() {
    ivec2 size = textureSize(u_tex, u_level);
    ivec2 from = ivec2(gl_GlobalInvocationID.xy) * 8;
    float found = 1.0;
    for (int y = from.y; y < min(from.y + 8, size.y); ++y)
        for (int x = from.x; x < min(from.x + 8, size.x); ++x)
            found = min(found, texelFetch(u_tex, ivec2(x, y), u_level).a);
    atomicMin(least[u_slot], uint(clamp(found, 0.0, 1.0) * 65535.0));
}
"""


class LeastAlpha:
    """Measures the textures of one renderer, each once."""

    def __init__(self, gl, log=None):
        self.gl, self._log = gl, log or (lambda *_args, **_fields: None)
        self._found = {}            # texture -> its smallest alpha, 0..1
        self._program = None        # 0: this driver cannot

    def forget(self):
        """The textures are gone, and others may get their names."""
        self._found = {}

    def cuts(self, texture, factor, limit):
        """Whether a test for alpha * *factor* >= *limit* fails anywhere in *texture*, or
        may: what was not measured counts so."""
        return self._found.get(texture, 0.0) * factor - SPARE < limit

    def measure(self, textures):
        """Look through those of *textures* that are new; True when it changed the current
        program and the texture that is bound."""
        new = sorted(set(textures) - self._found.keys())
        if not new or not self._ready():
            return False
        gl = self.gl
        least = (ctypes.c_uint * len(new))(*[0xFFFFFFFF] * len(new))
        buffer, side = ctypes.c_uint(), ctypes.c_int()
        gl.glGenBuffers(1, ctypes.byref(buffer))
        gl.glBindBuffer(GL_SHADER_STORAGE_BUFFER, buffer.value)
        gl.glBufferData(GL_SHADER_STORAGE_BUFFER, ctypes.sizeof(least), least, GL_STREAM_READ)
        gl.glBindBufferBase(GL_SHADER_STORAGE_BUFFER, 0, buffer.value)
        gl.glUseProgram(self._program)
        gl.glActiveTexture(GL_TEXTURE0)
        tex, at_level, slot = (gl.glGetUniformLocation(self._program, name)
                               for name in (b"u_tex", b"u_level", b"u_slot"))
        gl.glUniform1i(tex, 0)
        for number, texture in enumerate(new):
            gl.glBindTexture(GL_TEXTURE_2D, texture)
            gl.glUniform1i(slot, number)
            for level in range(LEVELS):
                sides = []
                for what in (GL_TEXTURE_WIDTH, GL_TEXTURE_HEIGHT):
                    side.value = 0
                    gl.glGetTexLevelParameteriv(GL_TEXTURE_2D, level, what, ctypes.byref(side))
                    sides.append(side.value)
                if not all(sides):
                    break
                gl.glUniform1i(at_level, level)
                gl.glDispatchCompute(*(-(-long // SIDE) for long in sides), 1)
        gl.glMemoryBarrier(GL_BUFFER_UPDATE_BARRIER_BIT)
        gl.glGetBufferSubData(GL_SHADER_STORAGE_BUFFER, 0, ctypes.sizeof(least), least)
        gl.glBindBufferBase(GL_SHADER_STORAGE_BUFFER, 0, 0)
        gl.glBindBuffer(GL_SHADER_STORAGE_BUFFER, 0)
        gl.glDeleteBuffers(1, ctypes.byref(buffer))
        # A texture without a single texel was not measured.
        self._found.update((texture, 0.0 if value == 0xFFFFFFFF else value / 65535.0)
                           for texture, value in zip(new, least))
        self._log("smallest alpha measured", textures=len(new),
                  whole=sum(value == 65535 for value in least))
        return True

    def _ready(self):
        """Build the program, once."""
        if self._program is not None:
            return bool(self._program)
        gl, number, whole = self.gl, ctypes.c_uint, ctypes.POINTER(ctypes.c_int)
        self._program = 0
        if getattr(gl, "glGetTexLevelParameteriv", None) is None:
            gl._core("glGetTexLevelParameteriv", None, number, ctypes.c_int, number, whole)
        for name, *kinds in (("glDispatchCompute", number, number, number),
                             ("glMemoryBarrier", number)):
            if getattr(gl, name, None) is None:
                gl._ext_optional(name, None, *kinds)
            if getattr(gl, name, None) is None:
                self._log("no compute shaders: every texture may have holes", level="WARN")
                return False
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
            self._log("the driver rejects the alpha measuring: every texture may have holes",
                      level="WARN")
            return False
        self._program = program
        return True

    def destroy(self):
        if self._program:
            self.gl.glDeleteProgram(self._program)
        self._program, self._found = None, {}
