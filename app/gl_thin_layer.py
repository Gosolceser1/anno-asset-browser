"""Draws soft clouds that lie over each other in a smaller picture, which is then laid over the
scene: a hundred clouds of dust before a building cover a pixel many times.

Clouds have no fine lines, so it is not seen in them. It would be seen where a wall stands before
them: there each pixel of the scene takes from the small picture only what was drawn for something
as far away as itself. The viewer's own way (known as off-screen particles), not the games'.
"""
from __future__ import annotations

import ctypes

from gl_targets import GL_FRAMEBUFFER, GL_RGBA16F, GL_TEXTURE_2D, RenderTarget

SMALLER = 2             # pixels of the scene, across and down, for one of the small picture
ALIKE = 0.01            # distances that differ by less than this share are the same thing
FROM_DEPTH = 10, 14, 11, 15      # of the projection, as gl_particles.camera_uniforms
GL_TEXTURE0 = 0x84C0
GL_COLOR_BUFFER_BIT = 0x4000
GL_TRIANGLES = 0x0004
GL_BLEND = 0x0BE2
GL_DEPTH_TEST = 0x0B71
GL_ONE, GL_ONE_MINUS_SRC_ALPHA = 1, 0x0303

VERTEX = """
#version 330 core
void main() {
    vec2 corner = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}
"""
FRAGMENT = """
#version 330 core
uniform sampler2D u_thin;        // the small picture, its colours times how thick it is
uniform sampler2D u_behind;      // the scene's depth
uniform vec4 u_from_depth;       // as in gl_particles.SOFT_GLSL
layout(location = 0) out vec4 frag;
layout(location = 1) out vec4 cover;     // black, for gl_hdr.draw_covering
const float SMALLER = @SMALLER@;
float far_at(ivec2 place) {
    float there = texelFetch(u_behind, place, 0).r * 2.0 - 1.0;
    return (there * u_from_depth.w - u_from_depth.y) / (there * u_from_depth.z - u_from_depth.x);
}
void main() {
    vec2 place = gl_FragCoord.xy / SMALLER - 0.5;
    ivec2 first = ivec2(floor(place)), last = textureSize(u_thin, 0) - 1;
    ivec2 edge = textureSize(u_behind, 0) - 1;
    vec2 share = place - vec2(first);
    float own = far_at(ivec2(gl_FragCoord.xy));
    vec4 found = vec4(0.0);
    float whole = 0.0;
    for (int number = 0; number < 4; ++number) {
        ivec2 step = ivec2(number & 1, number >> 1);
        ivec2 there = clamp(first + step, ivec2(0), last);
        vec2 near = mix(1.0 - share, share, vec2(step));
        float differs = abs(far_at(min(ivec2((vec2(there) + 0.5) * SMALLER), edge)) - own) / own;
        float weight = (near.x * near.y + 1e-4) / (@ALIKE@ + differs);
        found += weight * texelFetch(u_thin, there, 0);
        whole += weight;
    }
    frag = found / whole;
    if (frag.a <= 0.0) discard;
    cover = vec4(0.0, 0.0, 0.0, frag.a);
}
""".replace("@SMALLER@", f"{SMALLER:.1f}").replace("@ALIKE@", repr(ALIKE))


def fits(batch):
    """Whether *batch* can be drawn there: it fades out by itself before what stands in front
    of it (nothing else hides it there) and covers what is behind it."""
    return bool(batch.soft) and not (batch.additive or batch.line or batch.refractive)


class ThinLayer:
    """The small picture and the program that lays it over the scene. To a ParticlePass it is
    what gl_hdr.HdrTarget is, for one ``over``."""

    smaller = SMALLER

    def __init__(self, renderer):
        self.renderer, self.gl = renderer, renderer.gl
        self.small = RenderTarget(self.gl, GL_RGBA16F, has_depth=False)
        self.program, self.loc = None, {}
        self.failed = False
        self.vao = ctypes.c_uint()
        self._hdr = self._behind = self._proj = None

    def ready(self, hdr, behind, proj):
        """Take what is drawn from now on, for the scene in *hdr* with the depth *behind* and
        the projection *proj*. False when the driver refuses it."""
        width, height, _samples = hdr.frame.shape
        size = [max(1, (side + SMALLER - 1) // SMALLER) for side in (width, height)]
        if not behind or self.failed or not self._made():
            return False
        self.failed = bool(self.small.ensure(*size))
        gl = self.gl
        if self.failed:
            gl.glBindFramebuffer(GL_FRAMEBUFFER, hdr.frame.fbo)
            return False
        self._hdr, self._behind, self._proj = hdr, behind, proj
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self.small.fbo)
        gl.glViewport(0, 0, *size)
        gl.glClearColor(0.0, 0.0, 0.0, 0.0)
        gl.glClear(GL_COLOR_BUFFER_BIT)
        return True

    def draw_covering(self):
        """Its only colours are bound since ``ready``."""

    def draw_to_scene(self):
        """All is drawn: lay it over the scene, which is bound again."""
        gl, hdr = self.gl, self._hdr
        width, height, _samples = hdr.frame.shape
        gl.glBindFramebuffer(GL_FRAMEBUFFER, hdr.frame.fbo)
        gl.glViewport(0, 0, width, height)
        hdr.draw_covering()
        gl.glDisable(GL_DEPTH_TEST)
        gl.glEnable(GL_BLEND)
        gl.glBlendFuncSeparate(GL_ONE, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ONE_MINUS_SRC_ALPHA)
        gl.glUseProgram(self.program)
        for unit, (name, texture) in enumerate((("u_thin", self.small.colors[0]),
                                                ("u_behind", self._behind))):
            gl.glActiveTexture(GL_TEXTURE0 + unit)
            gl.glBindTexture(GL_TEXTURE_2D, texture)
            gl.glUniform1i(self.loc[name], unit)
        gl.glUniform4f(self.loc["u_from_depth"], *(self._proj[at] for at in FROM_DEPTH))
        gl.glBindVertexArray(self.vao)
        gl.glDrawArrays(GL_TRIANGLES, 0, 3)
        gl.glEnable(GL_DEPTH_TEST)
        hdr.draw_to_scene()
        self._hdr = None

    def _made(self):
        if self.program is None:
            from gl_viewer import GLUnavailable
            gl = self.gl
            try:
                self.program = self.renderer._build_program(VERTEX, FRAGMENT, label="thin layer")
            except GLUnavailable:       # the driver's message is logged; drawn as all others
                self.failed = True
                return False
            self.loc = {name: gl.glGetUniformLocation(self.program, name.encode("ascii"))
                        for name in ("u_thin", "u_behind", "u_from_depth")}
            gl.glGenVertexArrays(1, ctypes.byref(self.vao))
        return True
