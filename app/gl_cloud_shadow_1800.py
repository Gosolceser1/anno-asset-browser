"""Anno 1800's cloud shadows (cloud_shadow_1800) in the scene shader."""
from __future__ import annotations

import ctypes

import cloud_shadow_1800

GL_TEXTURE0 = 0x84C0
GL_TEXTURE_2D = 0x0DE1
UNIFORMS = ("u_cloud_on", "u_cloud_map", "u_cloud_scales", "u_cloud_form", "u_cloud_moved")
GLSL = """
uniform int u_cloud_on;         // 1: the light's clouds move over the scene
uniform sampler2D u_cloud_map;  // cCloudTex
uniform vec4 u_cloud_scales;    // texture units a metre of its two reads, their weights
uniform vec4 u_cloud_form;      // lerp share, cInvertCloudShadows, exponent, bright gain
uniform vec4 u_cloud_moved;     // cCloudShadowsDeltas
// functions_shadow.fxh: x is what the sun's shadow is at most (GetShadow), y the
// factor of its light (CalculateInverseCloudShadowFac).
vec2 cloud_shadow(vec3 world) {
    if (u_cloud_on == 0) return vec2(1.0);
    vec2 at = world.xz * vec2(-1.0, 1.0);    // the package root mirrors X
    float noise = textureLod(u_cloud_map, at * u_cloud_scales.x - u_cloud_moved.xy, 0.0).a
                    * u_cloud_scales.z
                + textureLod(u_cloud_map, at * u_cloud_scales.y - u_cloud_moved.zw, 0.0).a
                    * u_cloud_scales.w;
    float value = clamp(pow(abs(u_cloud_form.y - clamp(mix(1.0, noise, u_cloud_form.x), 0.0, 1.0)),
                            u_cloud_form.z), 0.0, 1.0);
    return vec2(value + 1.0 - u_cloud_form.y, 1.0 + value * u_cloud_form.w);
}
"""


class CloudShadow:
    """Holds the cloud picture and hands the scene shader each frame's clouds."""

    def __init__(self, gl, upload, log):
        self.gl = gl
        self._upload = upload       # DDS bytes -> texture, 0 when unreadable
        self._log = log
        self._textures = {}         # path -> texture

    def bind(self, places, unit, clouds, read_entry, way):
        """Set the uniforms at *places*; *way*: weather_1800 ``travelled``, None
        without a wind."""
        gl = self.gl
        texture = self._texture(clouds.picture, read_entry) if clouds and read_entry else 0
        on = bool(texture and way is not None)
        gl.glUniform1i(places["u_cloud_map"], unit)
        gl.glUniform1i(places["u_cloud_on"], int(on))
        if not on:
            return
        gl.glUniform4f(places["u_cloud_scales"], *clouds.scales)
        gl.glUniform4f(places["u_cloud_form"], *clouds.form)
        gl.glUniform4f(places["u_cloud_moved"],
                       *cloud_shadow_1800.moved(clouds, way))
        gl.glActiveTexture(GL_TEXTURE0 + unit)
        gl.glBindTexture(GL_TEXTURE_2D, texture)
        gl.glActiveTexture(GL_TEXTURE0)

    def _texture(self, path, read_entry):
        if path not in self._textures:
            try:
                data = read_entry(path)
            except (OSError, ValueError, KeyError) as exc:
                data, path_error = None, f"{type(exc).__name__}: {exc}"
            else:
                path_error = ""
            texture = self._textures[path] = self._upload(data) if data else 0
            if not texture:
                self._log("cloud shadow picture NOT FOUND; Anno 1800's cloud shadows are not drawn",
                          level="WARN", path=path, error=path_error)
        return self._textures[path]

    def destroy(self):
        for texture in self._textures.values():
            if texture:
                self.gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(texture)))
        self._textures = {}
