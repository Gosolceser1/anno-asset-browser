"""The noise of banding_1800 in the HDR composite (gl_hdr)."""
from __future__ import annotations

import ctypes

GL_TEXTURE0 = 0x84C0
GL_TEXTURE_2D = 0x0DE1
GL_R8, GL_RED, GL_UNSIGNED_BYTE = 0x8229, 0x1903, 0x1401
GL_NEAREST = 0x2600
GL_TEXTURE_MAG_FILTER, GL_TEXTURE_MIN_FILTER = 0x2800, 0x2801

UNIFORMS = ("u_noise", "u_noise_strength", "u_frame_height")
GLSL = """
uniform sampler2D u_noise;
uniform float u_noise_strength;  // 0: no noise
uniform int u_frame_height;
// Anno 1800's FixBanding; the game counts the rows from the top.
vec3 banding(ivec2 here) {
    if (u_noise_strength == 0.0) return vec3(0.0);
    ivec2 at = ivec2(here.x, u_frame_height - 1 - here.y) % textureSize(u_noise, 0);
    return vec3((texelFetch(u_noise, at, 0).r * 2.0 - 1.0) * u_noise_strength);
}
"""


class BandingNoise:
    """One banding_1800.Banding on the GPU; None draws nothing."""

    def __init__(self, gl, noise=None):
        self.gl = gl
        self.texture = 0
        self.strength = noise.strength if noise else 0.0
        if noise is None:
            return
        texture = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(texture))
        self.texture = texture.value
        gl.glBindTexture(GL_TEXTURE_2D, self.texture)
        gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_R8, *noise.size, 0, GL_RED, GL_UNSIGNED_BYTE,
                        noise.texels)
        for name in (GL_TEXTURE_MIN_FILTER, GL_TEXTURE_MAG_FILTER):
            gl.glTexParameteri(GL_TEXTURE_2D, name, GL_NEAREST)
        gl.glBindTexture(GL_TEXTURE_2D, 0)

    def bind(self, locations, unit, height, wanted):
        """Set the uniforms of the program in use; *wanted*: in this frame."""
        gl = self.gl
        if wanted:
            gl.glActiveTexture(GL_TEXTURE0 + unit)
            gl.glBindTexture(GL_TEXTURE_2D, self.texture)
        gl.glUniform1i(locations["u_noise"], unit)
        gl.glUniform1i(locations["u_frame_height"], height)
        gl.glUniform1f(locations["u_noise_strength"], self.strength if wanted else 0.0)

    def destroy(self):
        if self.texture:
            self.gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(self.texture)))
            self.texture = 0
