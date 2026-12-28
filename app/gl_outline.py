"""The line around the selected part.

The part alone is drawn into a mask, and a full-screen pass draws a line where
the mask ends, over the finished picture. The part's own surface stays visible,
and the line also shows where something stands in front of it.
"""
from __future__ import annotations

import ctypes

from gl_targets import (GL_COLOR_BUFFER_BIT, GL_DEPTH_BUFFER_BIT, GL_FRAMEBUFFER, GL_RGBA8,
                        GL_TEXTURE_2D, RenderTarget)

GL_TEXTURE0 = 0x84C0
GL_TRIANGLES = 0x0004
GL_BLEND = 0x0BE2
GL_DEPTH_TEST = 0x0B71
GL_SRC_ALPHA = 0x0302
GL_ONE_MINUS_SRC_ALPHA = 0x0303
GL_ONE = 1

LINE_SHARE = 1.0 / 500.0         # line width as a share of the picture's height
NARROWEST, WIDEST = 2, 6         # pixels

FRAGMENT_SHADER = """
#version 330 core
uniform sampler2D u_mask;
uniform vec3 u_color;
uniform int u_width;
out vec4 frag;
void main() {
    ivec2 here = ivec2(gl_FragCoord.xy);
    ivec2 last = textureSize(u_mask, 0) - 1;
    if (texelFetch(u_mask, here, 0).a > 0.5) discard;
    float nearest = 1e6;
    for (int y = -u_width; y <= u_width; ++y)
        for (int x = -u_width; x <= u_width; ++x)
            if (texelFetch(u_mask, clamp(here + ivec2(x, y), ivec2(0), last), 0).a > 0.5)
                nearest = min(nearest, length(vec2(x, y)));
    float cover = clamp(float(u_width) + 0.5 - nearest, 0.0, 1.0);
    if (cover <= 0.0) discard;
    frag = vec4(u_color, cover);
}
"""


def line_width(height):
    """Pixels of the line in a picture *height* pixels high."""
    return max(NARROWEST, min(WIDEST, round(height * LINE_SHARE)))


class OutlinePass:
    def __init__(self, renderer):
        self.renderer = renderer
        self.gl = renderer.gl
        self.mask = RenderTarget(self.gl, GL_RGBA8)
        self.program = 0
        self.vao = ctypes.c_uint()
        self.failed = False

    def draw(self, target_fbo, width, height, draw_part, color):
        """Outline what *draw_part* draws; False when the driver refuses."""
        if self.failed or not self._ready(width, height):
            return False
        gl = self.gl
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self.mask.fbo)
        gl.glClearColor(0.0, 0.0, 0.0, 0.0)
        gl.glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT)
        draw_part()
        gl.glBindFramebuffer(GL_FRAMEBUFFER, target_fbo)
        gl.glUseProgram(self.program)
        gl.glBindVertexArray(self.vao)
        gl.glDisable(GL_DEPTH_TEST)
        gl.glEnable(GL_BLEND)
        gl.glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA,
                               GL_ONE, GL_ONE_MINUS_SRC_ALPHA)
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glBindTexture(GL_TEXTURE_2D, self.mask.colors[0])
        gl.glUniform1i(self._location("u_mask"), 0)
        gl.glUniform3f(self._location("u_color"), *color)
        gl.glUniform1i(self._location("u_width"), line_width(height))
        gl.glDrawArrays(GL_TRIANGLES, 0, 3)
        gl.glDisable(GL_BLEND)
        gl.glEnable(GL_DEPTH_TEST)
        return True

    def destroy(self):
        self.mask.release()
        if self.program:
            self.gl.glDeleteProgram(self.program)
            self.program = 0
        if self.vao.value:
            self.gl.glDeleteVertexArrays(1, ctypes.byref(self.vao))
            self.vao = ctypes.c_uint()

    def _ready(self, width, height):
        from gl_viewer import _dbg_viewer
        status = self.mask.ensure(width, height)
        if status:
            self.failed = True
            _dbg_viewer("selection outline refused", status=hex(status), level="WARN")
            return False
        if not self.program:
            from gl_hdr import COMPOSITE_VERTEX_SHADER
            try:
                self.program = self.renderer._build_program(
                    COMPOSITE_VERTEX_SHADER, FRAGMENT_SHADER, "selection outline")
            except Exception as exc:  # noqa: BLE001 - the part is then drawn as lines
                self.failed = True
                _dbg_viewer("selection outline program failed", error=str(exc), level="WARN")
                return False
            self.gl.glGenVertexArrays(1, ctypes.byref(self.vao))
        return True

    def _location(self, name):
        return self.gl.glGetUniformLocation(self.program, name.encode("ascii"))
