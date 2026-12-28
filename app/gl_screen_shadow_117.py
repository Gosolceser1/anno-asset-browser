"""OpenGL side of Anno 117's contact shadows (screen_shadow_117).

Runs after the corner darkening and reads the depth that pass has drawn: the
game too gives both the same picture (0x1472e1a70 +0x560). The scene shader mixes
the result into the sun's light.
"""
from __future__ import annotations

import ctypes

import hlsl_glsl
import screen_shadow_117
from gl_ambient_occlusion import GL_BLEND, GL_DEPTH_TEST, GL_FALSE, GL_FILL, \
    GL_FRONT_AND_BACK, GL_R8, GL_TEXTURE0, GL_TRIANGLES
from gl_targets import GL_FRAMEBUFFER, GL_TEXTURE_2D, RenderTarget
from gl_uniforms import Locations


class ContactShadowPass:
    """Makes the contact shadow texture of a frame, or none."""

    def __init__(self, renderer, screen_vertex_shader, log):
        self.renderer, self.gl, self.log = renderer, renderer.gl, log
        self.target = RenderTarget(self.gl, GL_R8, has_depth=False)     # RWTEX_FORMAT("r8")
        self.rules = None
        self.program = self.loc = None
        self.taken = {}                 # (effect, alpha) -> receives
        self._make(screen_vertex_shader)

    def _make(self, vertex):
        from gl_viewer import GLUnavailable
        found = screen_shadow_117.rules()
        if found is None:
            return
        try:
            if not screen_shadow_117.combines():
                raise hlsl_glsl.NotFound("how the light uses them")
            self.program = self.renderer._build_program(
                vertex, screen_shadow_117.fragment_source(), "contact shadows")
        except (hlsl_glsl.NotFound, GLUnavailable) as exc:
            self.log("contact shadows are off", level="WARN", reason=str(exc)[:600])
            return
        self.loc = Locations(self.gl, self.program)
        self.rules = found
        self.log("contact shadows ready", game=screen_shadow_117.GAME, reach=found.reach,
                 steps=found.steps, thickness=found.thickness, share=found.share)

    def receives(self, info, alpha):
        key = ((info or {}).get("shader_effect"), alpha)
        if key not in self.taken:
            self.taken[key] = screen_shadow_117.receives(info, alpha)
        return self.taken[key]

    def draw(self, depth, near_plane, proj, view, to_sun, width, height):
        """The frame's texture; 0 when it cannot be made. *depth*: the scene's,
        drawn with *proj*; *near_plane*: the game camera's."""
        if self.rules is None or not depth or proj[15] != 0.0:
            return 0
        if self.target.ensure(width, height):
            self.log("contact shadows are off: a render target was refused", level="WARN")
            self.rules = None
            return 0
        gl, loc = self.gl, self.loc
        gl.glDisable(GL_BLEND)
        gl.glDisable(GL_DEPTH_TEST)
        gl.glPolygonMode(GL_FRONT_AND_BACK, GL_FILL)
        gl.glBindVertexArray(self.renderer._post_vao)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self.target.fbo)
        gl.glViewport(0, 0, width, height)
        gl.glUseProgram(self.program)
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glBindTexture(GL_TEXTURE_2D, depth)
        gl.glUniform1i(loc["cDepthBuffer"], 0)
        gl.glUniform2i(loc["u_size"], width, height)
        gl.glUniform2f(loc["u_depth_range"], proj[14] / (proj[10] - 1.0),
                       proj[14] / (proj[10] + 1.0))
        gl.glUniform4f(loc["camera_ProjDesc"], near_plane, 0.0, 0.0, 0.0)
        for name, matrix in zip(("camera_MtxView", "camera_MtxProj", "camera_MtxProjInv"),
                                camera(near_plane, proj, view)):
            gl.glUniformMatrix4fv(loc[name], 1, GL_FALSE, (ctypes.c_float * 16)(*matrix))
        gl.glUniform3f(loc["cLgtDirection"], *(-value for value in to_sun))
        gl.glUniform1f(loc["cFrameCounter"], 0.0)   # one still picture, not a running count
        for name, value in self.rules.constants().items():
            gl.glUniform1f(loc[name], value)
        gl.glUniform1i(loc["cMaxSteps"], self.rules.steps)
        gl.glUniform1i(loc["cUseAdaptiveOcclusion"], self.rules.adaptive)
        gl.glDrawArrays(GL_TRIANGLES, 0, 3)
        gl.glBindVertexArray(self.renderer.vao)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
        return self.target.colors[0]

    def destroy(self):
        self.target.release()
        if self.program:
            self.gl.glDeleteProgram(self.program)
            self.program = None


def camera(near, proj, view):
    """The game's view, projection and its inverse: it looks along +z, and its
    depth is near / distance."""
    turned = [-value if index % 4 == 2 else value for index, value in enumerate(view)]
    wide, high = proj[0], proj[5]
    forth = [wide, 0, 0, 0, 0, high, 0, 0, 0, 0, 0, 1.0, 0, 0, near, 0]
    back = [1.0 / wide, 0, 0, 0, 0, 1.0 / high, 0, 0, 0, 0, 0, 1.0 / near, 0, 0, 1.0, 0]
    return turned, forth, back
