"""Anno 1800's ``cSmallWaveGradientMap``, built every frame as the game does.

``water_ocean.fx`` ``csOceanGradients`` takes the slopes from the small-wave
height volume at ``cWaveTime`` and ``generate_mips.fx`` averages 2 x 2 texels
into each smaller level; ``model_water.fx:469`` samples the result with the
anisotropic wrap sampler. Without the smaller levels the ripples of water seen
from afar were single texels picked at random. Clock and number of levels:
water_waves.wave_clock.
"""
from __future__ import annotations

import ctypes

from water_ripples_117 import (GL_FLOAT, GL_FRAMEBUFFER, GL_FRAMEBUFFER_COMPLETE, GL_LINEAR,
                               GL_LINEAR_MIPMAP_LINEAR, GL_REPEAT, GL_RG16F, GL_RGBA,
                               GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D_ARRAY,
                               GL_TEXTURE_MAG_FILTER, GL_TEXTURE_MAX_ANISOTROPY_EXT,
                               GL_TEXTURE_MAX_LEVEL, GL_TEXTURE_MIN_FILTER, GL_TEXTURE_WRAP_S,
                               GL_TEXTURE_WRAP_T, GL_TRIANGLES, MAX_ERRORS, VERTEX_SHADER,
                               _kept_state)

GRADIENT_SHADER = """#version 330 core
uniform sampler2DArray u_heights;   // cSmallWaveDisplacementMapY, one layer a slice
uniform float u_wave_time;          // cWaveTime
out vec4 o_slope;
void main() {
    ivec3 size = textureSize(u_heights, 0);
    ivec2 texel = ivec2(gl_FragCoord.xy);
    // The volume is sampled linearly in time and wraps.
    float at = fract(u_wave_time) * float(size.z) - 0.5;
    int first = int(floor(at));
    ivec2 slices = (ivec2(first, first + 1) + size.z) % size.z;
    float share = at - float(first);
    float height[4];
    ivec2 steps[4] = ivec2[4](ivec2(-1, 0), ivec2(1, 0), ivec2(0, -1), ivec2(0, 1));
    for (int i = 0; i < 4; ++i) {
        ivec2 there = (texel + steps[i] + size.xy) % size.xy;
        height[i] = mix(texelFetch(u_heights, ivec3(there, slices.x), 0).r,
                        texelFetch(u_heights, ivec3(there, slices.y), 0).r, share);
    }
    o_slope = vec4(height[0] - height[1], height[2] - height[3], 0.0, 0.0);
}
"""


class GradientPass:
    """Owns the height volume's texture and the gradient texture made from it."""

    def __init__(self, renderer, heights, size, clock):
        self.renderer = renderer
        self.gl = renderer.gl
        self.heights = heights          # GL_TEXTURE_2D_ARRAY, freed by destroy
        self.size = size                # (width, height) of the volume
        self.clock = clock              # water_waves.WaveClock
        self.texture = 0                # GL_TEXTURE_2D_ARRAY of one layer
        self.failed = False
        self._seconds = None
        self._program = 0
        self._locations = {}
        self._frame = ctypes.c_uint()

    def update(self, seconds, anisotropy=0.0):
        """The gradient texture *seconds* after the scene started, 0 when the
        driver refuses it (logged once). Leaves the OpenGL state as it was."""
        if self.failed:
            return 0
        if self.texture and seconds == self._seconds:
            return self.texture
        with _kept_state(self.gl):
            try:
                first = not self.texture
                if first:
                    self._drain_errors()        # an older one is not ours
                    self._build(anisotropy)
                self._draw(seconds * self.clock.rate)
                if first and (error := self._drain_errors()):
                    raise RuntimeError(f"GL error {error:#x}")
            except Exception as exc:  # noqa: BLE001 - the water keeps its normal map
                self._fail(exc)
                return 0
        self._seconds = seconds
        return self.texture

    def destroy(self):
        """Free everything, the height volume too."""
        gl = self.gl
        if self._program:
            gl.glDeleteProgram(self._program)
        if self._frame.value:
            gl.glDeleteFramebuffers(1, ctypes.byref(self._frame))
        for texture in (self.texture, self.heights):
            if texture:
                gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(texture)))
        self.texture = self.heights = self._program = 0
        self._frame, self._seconds, self.failed = ctypes.c_uint(), None, True

    def _build(self, anisotropy):
        gl, (width, height) = self.gl, self.size
        self._program = self.renderer._build_program(VERTEX_SHADER, GRADIENT_SHADER,
                                                     "1800 wave gradients")
        self._locations = {name: gl.glGetUniformLocation(self._program, name.encode("ascii"))
                           for name in ("u_heights", "u_wave_time")}
        if not hasattr(gl, "glFramebufferTextureLayer"):
            u, i = ctypes.c_uint, ctypes.c_int
            gl._ext("glFramebufferTextureLayer", None, u, u, u, i, i)
        made = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(made))
        self.texture = made.value
        gl.glBindTexture(GL_TEXTURE_2D_ARRAY, self.texture)
        gl.glTexImage3D(GL_TEXTURE_2D_ARRAY, 0, GL_RG16F, width, height, 1, 0,
                        GL_RGBA, GL_FLOAT, None)
        for name, value in ((GL_TEXTURE_MAX_LEVEL, self.clock.mips - 1),
                            (GL_TEXTURE_MIN_FILTER, GL_LINEAR_MIPMAP_LINEAR),
                            (GL_TEXTURE_MAG_FILTER, GL_LINEAR),
                            (GL_TEXTURE_WRAP_S, GL_REPEAT), (GL_TEXTURE_WRAP_T, GL_REPEAT)):
            gl.glTexParameteri(GL_TEXTURE_2D_ARRAY, name, value)
        if anisotropy > 1.0:
            gl.glTexParameterf(GL_TEXTURE_2D_ARRAY, GL_TEXTURE_MAX_ANISOTROPY_EXT, anisotropy)
        gl.glGenFramebuffers(1, ctypes.byref(self._frame))
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self._frame.value)
        gl.glFramebufferTextureLayer(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, self.texture, 0, 0)
        if gl.glCheckFramebufferStatus(GL_FRAMEBUFFER) != GL_FRAMEBUFFER_COMPLETE:
            raise RuntimeError("the gradient texture cannot be drawn into")

    def _draw(self, wave_time):
        gl = self.gl
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self._frame.value)
        gl.glViewport(0, 0, *self.size)
        gl.glUseProgram(self._program)
        gl.glBindVertexArray(self.renderer._post_vao)
        gl.glBindTexture(GL_TEXTURE_2D_ARRAY, self.heights)
        gl.glUniform1i(self._locations["u_heights"], 0)
        gl.glUniform1f(self._locations["u_wave_time"], wave_time)
        gl.glDrawArrays(GL_TRIANGLES, 0, 3)
        gl.glBindTexture(GL_TEXTURE_2D_ARRAY, self.texture)
        gl.glGenerateMipmap(GL_TEXTURE_2D_ARRAY)

    def _drain_errors(self):
        """The first pending GL error, 0 without one; forgets them all."""
        first = 0
        for _error in range(MAX_ERRORS):
            error = self.gl.glGetError()
            if not error:
                break
            first = first or error
        return first

    def _fail(self, exc):
        from gl_viewer import _dbg_viewer
        _dbg_viewer("Anno 1800 wave gradients failed; the water keeps its normal map",
                    level="WARN", error=f"{type(exc).__name__}: {exc}")
        self.destroy()
