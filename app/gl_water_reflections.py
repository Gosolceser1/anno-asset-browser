"""What the water of both games mirrors, as OpenGL passes.

Both games look for the mirrored buildings and people in the picture itself
(screen-space reflections), each in its own way: water_reflections_1800 and
water_reflections_117. What they share is only how the passes are drawn. The
water parts are drawn first into a small target of their own (the main program
with ``u_water_mask``), then full-screen passes trace against the depth and the
colours of the scene, and the water shader reads the result.

The games trace against the frame before. The viewer draws a frame only when
something changed, so it traces against the scene of the same frame, copied
before the first water part.
"""
from __future__ import annotations

import ctypes
from dataclasses import dataclass

from gl_targets import (GL_COLOR_BUFFER_BIT, GL_DEPTH_BUFFER_BIT, GL_FRAMEBUFFER, GL_RGBA16F,
                        GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_TEXTURE_MIN_FILTER, GL_TRUE,
                        RenderTarget)

GL_BLEND = 0x0BE2
GL_CULL_FACE = 0x0B44
GL_DEPTH_TEST = 0x0B71
GL_FALSE = 0
GL_LINEAR = 0x2601
GL_TEXTURE0 = 0x84C0
GL_TRIANGLES = 0x0004
# The splat ground's five units, which every scene block binds for itself.
# Others hold a map for the whole frame (unit 1: the shadow map).
FIRST_UNIT = 8

# How the passes read the viewer's own projection, perspective or not.
CAMERA_GLSL = """
uniform mat4 u_proj;
uniform mat4 u_view;
bool flat_camera() { return u_proj[2][3] == 0.0; }
float distance_at(float depth) {        // depth buffer 0..1 -> metres ahead
    float z = depth * 2.0 - 1.0;
    return -(u_proj[3][2] - z * u_proj[3][3]) / (z * u_proj[2][3] - u_proj[2][2]);
}
vec3 view_at(vec2 uv, float ahead) {    // picture 0..1 -> view space
    vec2 ndc = uv * 2.0 - 1.0;
    float w = u_proj[2][3] * -ahead + u_proj[3][3];
    vec2 shift = vec2(u_proj[2][0], u_proj[2][1]) * -ahead + vec2(u_proj[3][0], u_proj[3][1]);
    return vec3((ndc * w - shift) / vec2(u_proj[0][0], u_proj[1][1]), -ahead);
}
vec4 scene_color(vec4 kept) {           // the scene keeps coverage in alpha
    return kept.a > 0.0 ? vec4(kept.rgb / kept.a, 1.0) : vec4(0.0);
}
"""


@dataclass(frozen=True)
class Frame:
    """What the passes read of the frame being drawn."""
    size: tuple          # (width, height) of the picture
    proj: tuple
    view: tuple
    depth: int           # depth texture of the opaque scene
    scene: int           # its colours (linear light, coverage in alpha)
    vao: object


class ReflectionPass:
    """Base of each game's passes: the water's target and full-screen draws.

    A game gives MASK_FORMAT, ``mask_size`` and ``_trace``.
    """

    GAME = ""
    MASK_FORMAT = GL_RGBA16F

    def __init__(self, renderer, rules):
        self.renderer = renderer
        self.gl = renderer.gl
        self.rules = rules
        self.mask = RenderTarget(self.gl, self.MASK_FORMAT)
        self.targets = [self.mask]
        self.programs = {}
        self.failed = False

    def mask_size(self, width, height):
        raise NotImplementedError

    def update(self, frame, draw_water):
        """The texture of what the water mirrors, or 0 when the driver refuses.

        *draw_water* draws the water parts with ``u_water_mask`` on. The caller
        binds its own framebuffer, viewport and program again afterwards.
        """
        if self.failed:
            return 0
        gl = self.gl
        width, height = self.mask_size(*frame.size)
        try:
            self.ensure(self.mask, width, height)
            gl.glBindFramebuffer(GL_FRAMEBUFFER, self.mask.fbo)
            gl.glViewport(0, 0, width, height)
            gl.glDisable(GL_BLEND)
            gl.glEnable(GL_DEPTH_TEST)
            gl.glDepthMask(GL_TRUE)
            gl.glClearColor(0.0, 0.0, 0.0, 0.0)
            gl.glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT)
            draw_water()
            gl.glDisable(GL_DEPTH_TEST)
            gl.glDisable(GL_CULL_FACE)
            gl.glBindVertexArray(frame.vao)
            return self._trace(frame)
        except Exception as exc:  # noqa: BLE001 - the water still mirrors the sky
            self._fail(exc)
            return 0
        finally:
            gl.glEnable(GL_DEPTH_TEST)

    def _trace(self, frame):
        raise NotImplementedError

    def target(self, color_format, color_count=1):
        """A target of this pass, freed with it."""
        made = RenderTarget(self.gl, color_format, color_count, has_depth=False)
        self.targets.append(made)
        return made

    def ensure(self, target, width, height, linear=False):
        """Make *target* this size, its first texture read with *linear* filtering."""
        fresh = target.shape != (width, height, 0)
        if status := target.ensure(width, height):
            raise RuntimeError(f"target {width}x{height} refused ({status:#x})")
        if fresh and linear:
            self.gl.glBindTexture(GL_TEXTURE_2D, target.colors[0])
            for name in (GL_TEXTURE_MIN_FILTER, GL_TEXTURE_MAG_FILTER):
                self.gl.glTexParameteri(GL_TEXTURE_2D, name, GL_LINEAR)

    def fill(self, name, source, target, textures, uniforms=()):
        """Draw *source* over all of *target*.

        *textures*: (uniform, texture) pairs; *uniforms*: (uniform, value),
        a float, an int, a tuple of floats or a matrix of 16.
        """
        gl = self.gl
        gl.glBindFramebuffer(GL_FRAMEBUFFER, target.fbo)
        target.draw_to(*range(target.color_count))
        gl.glViewport(0, 0, *target.shape[:2])
        self.draw_full_screen(name, source, textures, uniforms)

    def draw_full_screen(self, name, source, textures, uniforms=()):
        gl, program = self.gl, self._program(name, source)
        gl.glUseProgram(program)
        for unit, (uniform, texture) in enumerate(textures, FIRST_UNIT):
            gl.glActiveTexture(GL_TEXTURE0 + unit)
            gl.glBindTexture(GL_TEXTURE_2D, texture)
            gl.glUniform1i(self._location(program, uniform), unit)
        for uniform, value in uniforms:
            self._set(self._location(program, uniform), value)
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glDrawArrays(GL_TRIANGLES, 0, 3)

    def destroy(self):
        for target in self.targets:
            target.release()
        for program in self.programs.values():
            self.gl.glDeleteProgram(program)
        self.programs = {}
        self.failed = True

    def _set(self, location, value):
        gl = self.gl
        if isinstance(value, int):
            gl.glUniform1i(location, value)
        elif isinstance(value, float):
            gl.glUniform1f(location, value)
        elif len(value) == 16:
            gl.glUniformMatrix4fv(location, 1, GL_FALSE, (ctypes.c_float * 16)(*value))
        else:
            getattr(gl, f"glUniform{len(value)}f")(location, *value)

    def _location(self, program, name):
        return self.gl.glGetUniformLocation(program, name.encode("ascii"))

    def _program(self, name, source):
        if name not in self.programs:
            from gl_hdr import COMPOSITE_VERTEX_SHADER
            self.programs[name] = self.renderer._build_program(
                COMPOSITE_VERTEX_SHADER, source, f"{self.GAME} water reflections: {name}")
        return self.programs[name]

    def _fail(self, exc):
        from gl_viewer import _dbg_viewer
        _dbg_viewer("water reflections refused; the water mirrors only the sky",
                    level="WARN", game=self.GAME, error=str(exc))
        self.failed = True


def open_pass(renderer, game):
    """*game*'s reflection pass, or None when a number of it is NOT FOUND."""
    import water_reflections_117
    import water_reflections_1800
    for module in (water_reflections_1800, water_reflections_117):
        if str(game) == module.GAME:
            rules = module.rules()
            return None if rules is None else module.Reflections(renderer, rules)
    return None
