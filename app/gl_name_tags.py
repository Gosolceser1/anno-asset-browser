"""Draws name tags (name_tag) over the finished 3D picture."""
from __future__ import annotations

import ctypes

import gl_programs
from gl_uniforms import Locations

GL_TEXTURE_2D, GL_TEXTURE0 = 0x0DE1, 0x84C0
GL_RGBA8, GL_BGRA, GL_UNSIGNED_BYTE = 0x8058, 0x80E1, 0x1401
GL_MIN_FILTER, GL_MAG_FILTER, GL_NEAREST = 0x2801, 0x2800, 0x2600
GL_DEPTH_TEST, GL_BLEND, GL_FRAMEBUFFER = 0x0B71, 0x0BE2, 0x8D40
GL_FRONT_AND_BACK, GL_FILL, GL_TRIANGLE_STRIP = 0x0408, 0x1B02, 0x0005

_VERTEX = """#version 330 core
uniform vec4 u_place;       // left, top, width, height in pixels from the top left
uniform vec2 u_picture;
out vec2 v_at;
void main() {
    v_at = vec2(gl_VertexID & 1, gl_VertexID >> 1);
    vec2 at = (u_place.xy + v_at * u_place.zw) / u_picture;
    gl_Position = vec4(at.x * 2.0 - 1.0, 1.0 - at.y * 2.0, 0.0, 1.0);
}
"""
_FRAGMENT = """#version 330 core
uniform sampler2D u_tag;
in vec2 v_at;
layout(location = 0) out vec4 o_color;
void main() { o_color = vec4(texture(u_tag, v_at).rgb, 1.0); }
"""


class NameTags:
    def __init__(self, renderer):
        self.renderer, self.gl = renderer, renderer.gl
        self.program = self.loc = self._begun = None
        self.textures = {}          # Tag -> texture, of those in the last frame

    def begin(self):
        """Have the driver make the program beside the drawing, before there is a name."""
        if self.program is None and self._begun is None and gl_programs.can(self.gl):
            self._begun = gl_programs.begin(self.gl, _VERTEX, _FRAGMENT)

    def _ready(self):
        if self.program is None:
            begun, self._begun = self._begun, None
            self.program = self.renderer._build_program(_VERTEX, _FRAGMENT, "name tags",
                                                        begun=begun)
            self.loc = Locations(self.gl, self.program)

    def draw(self, placed, vao, width, height):
        """*placed*: ``(tag, (left, top))`` of each."""
        self._ready()
        gl = self.gl
        gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
        gl.glViewport(0, 0, width, height)
        gl.glDisable(GL_DEPTH_TEST)
        gl.glDisable(GL_BLEND)
        gl.glPolygonMode(GL_FRONT_AND_BACK, GL_FILL)
        gl.glUseProgram(self.program)
        gl.glBindVertexArray(vao)
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glUniform1i(self.loc["u_tag"], 0)
        gl.glUniform2f(self.loc["u_picture"], width, height)
        for tag, (left, top) in placed:
            gl.glBindTexture(GL_TEXTURE_2D, self._texture(tag))
            gl.glUniform4f(self.loc["u_place"], left, top, *tag.size)
            gl.glDrawArrays(GL_TRIANGLE_STRIP, 0, 4)
        gl.glBindTexture(GL_TEXTURE_2D, 0)
        gl.glEnable(GL_DEPTH_TEST)
        self.keep({tag for tag, _place in placed})

    def _texture(self, tag):
        if tag in self.textures:
            return self.textures[tag]
        gl, name = self.gl, ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(name))
        gl.glBindTexture(GL_TEXTURE_2D, name.value)
        gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, *tag.size, 0, GL_BGRA, GL_UNSIGNED_BYTE,
                        tag.pixels)
        for which in (GL_MIN_FILTER, GL_MAG_FILTER):
            gl.glTexParameteri(GL_TEXTURE_2D, which, GL_NEAREST)
        self.textures[tag] = name.value
        return name.value

    def keep(self, tags=()):
        """Give back the textures of all other tags."""
        for tag in self.textures.keys() - set(tags):
            self.gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(self.textures.pop(tag))))

    def destroy(self):
        self.keep()
        if self._begun is not None:
            gl_programs.forget(self.gl, self._begun)
        if self.program is not None:
            self.gl.glDeleteProgram(self.program)
