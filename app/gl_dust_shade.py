"""OpenGL side of dust_shade: the small picture of the dust as the sun sees it, what the dust's own
shader takes of it, and the shade that the dust throws on the scene and on the ground."""
from __future__ import annotations

import ctypes
from array import array

import dust_shade
from gl_targets import GL_FRAMEBUFFER, GL_RGBA16F, GL_TEXTURE_2D, RenderTarget
from gl_thin_layer import FROM_DEPTH, VERTEX

SIDE = 160              # pixels of the picture; clouds have no fine lines
UNIT = 48               # its slot while the dust is drawn: no scene material uses it
# How much of the sun a thickness of 1 takes. Light that dust throws about still gets deep into
# it, so the greater share of it fades much later.
FAST, SLOW, SLOW_SHARE = 1.1, 0.16, 0.55
FALLS, DARKEST = 0.55, 0.6      # the same for its shade on the scene, and the most of that
GL_TEXTURE0 = 0x84C0
GL_COLOR_BUFFER_BIT = 0x4000
GL_TRIANGLES, GL_TRIANGLE_STRIP = 0x0004, 0x0005
GL_BLEND, GL_DEPTH_TEST, GL_CULL_FACE = 0x0BE2, 0x0B71, 0x0B44
GL_ZERO, GL_ONE, GL_ONE_MINUS_SRC_ALPHA = 0, 1, 0x0303
GL_ARRAY_BUFFER, GL_STREAM_DRAW, GL_FLOAT = 0x8892, 0x88E0, 0x1406

UNIFORMS = ("u_dust_shades", "u_dust_map", "u_dust_from_world")
_BEFORE = """
// dust_shade.before: how much dust lies between the sun and this place.
float dust_before(sampler2D map, vec3 at) {
    if (any(lessThan(at.xy, vec2(0.0))) || any(greaterThan(at.xy, vec2(1.0)))) return 0.0;
    vec3 found = textureLod(map, at.xy, 0.0).rgb;
    if (found.x < @THINNEST@) return 0.0;
    float mean = found.y / found.x;
    float spread = sqrt(max(found.z / found.x - mean * mean, 1e-5));
    return found.x / (1.0 + exp(-1.7 * (at.z - mean) / spread));
}
""".replace("@THINNEST@", repr(dust_shade.THINNEST))
# For the particle shader: how much of the sun the dust leaves at a place in the world.
GLSL = """
uniform int u_dust_shades;
uniform sampler2D u_dust_map;
uniform mat4 u_dust_from_world;
""" + _BEFORE + """
float dust_leaves(vec3 world) {
    if (u_dust_shades == 0) return 1.0;
    float dust = dust_before(u_dust_map, (u_dust_from_world * vec4(world, 1.0)).xyz);
    return mix(exp(-@FAST@ * dust), exp(-@SLOW@ * dust), @SHARE@);
}
""".replace("@FAST@", repr(FAST)).replace("@SLOW@", repr(SLOW)).replace("@SHARE@", repr(SLOW_SHARE))

CLOUD_VERTEX = """
#version 330 core
layout(location = 0) in vec4 i_place;    // across, up, away, half of the width across
layout(location = 1) in vec4 i_more;     // half of the width up, of the depth, how thick
out vec2 v_corner;
flat out vec3 v_sums;
void main() {
    v_corner = vec2(float(gl_VertexID & 1), float(gl_VertexID >> 1)) * 2.0 - 1.0;
    vec2 at = i_place.xy + v_corner * vec2(i_place.w, i_more.x);
    float far = i_place.z;
    v_sums = i_more.z * vec3(1.0, far, far * far + 0.2 * i_more.y * i_more.y);
    gl_Position = vec4(at * 2.0 - 1.0, 0.0, 1.0);
}
"""
CLOUD_FRAGMENT = """
#version 330 core
in vec2 v_corner;
flat in vec3 v_sums;
out vec4 frag;
void main() {
    float left = max(0.0, 1.0 - dot(v_corner, v_corner));
    frag = vec4(v_sums * left * left, 0.0);
}
"""
FALL_FRAGMENT = """
#version 330 core
uniform sampler2D u_behind;      // the scene's depth
uniform sampler2D u_dust_map;
uniform vec4 u_from_depth;       // as in gl_particles.SOFT_GLSL
uniform vec4 u_lens;             // of the projection: [0][0], [1][1], [2][0], [2][1]
uniform mat4 u_dust_from_world;
uniform mat3 u_turn;             // from the camera's directions to the world's
uniform vec3 u_eye;
uniform vec2 u_ground;           // its height, 1: it is seen where there is no scene
uniform float u_darkest;
layout(location = 0) out vec4 frag;
""" + _BEFORE + """
void main() {
    vec2 size = vec2(textureSize(u_behind, 0));
    float depth = texelFetch(u_behind, ivec2(gl_FragCoord.xy), 0).r;
    vec2 at = gl_FragCoord.xy / size * 2.0 - 1.0;
    vec3 way = u_turn * vec3((at + u_lens.zw) / u_lens.xy, -1.0);     // for one metre ahead
    float far;
    if (depth < 1.0) {
        float there = depth * 2.0 - 1.0;
        far = (there * u_from_depth.w - u_from_depth.y) / (there * u_from_depth.z - u_from_depth.x);
    } else {
        far = way.y < 0.0 ? (u_ground.x - u_eye.y) / way.y : 0.0;
        if (u_ground.y == 0.0 || far <= 0.0) discard;
    }
    float dust = dust_before(u_dust_map, (u_dust_from_world * vec4(u_eye + way * far, 1.0)).xyz);
    float dark = u_darkest * (1.0 - exp(-@FALLS@ * dust));
    if (dark < 0.002) discard;
    frag = vec4(0.0, 0.0, 0.0, dark);
}
""".replace("@FALLS@", repr(FALLS))


def darkest(light):
    """How dark the shade gets at most: what the sky lights stays."""
    if not light:
        return 0.0
    sky, sun = sum(light["ambient"]), sum(light["diffuse"])
    return DARKEST * sun / max(sky + sun, 1e-6)


class DustShade:
    """The picture and its two programs, of one renderer."""

    def __init__(self, renderer):
        self.renderer, self.gl = renderer, renderer.gl
        self.map = RenderTarget(self.gl, GL_RGBA16F, has_depth=False)
        self.programs = None        # (of the clouds, of the shade on the scene)
        self.failed = False
        self.clouds_vao, self.whole_vao = ctypes.c_uint(), ctypes.c_uint()
        self.buffer = ctypes.c_uint()
        self.view = None            # the dust_shade.View in the picture

    def make(self, clouds, light, hdr):
        """Draw *clouds* (dust_shade.view) as the sun of *light* sees them. *hdr* is bound again.
        False when there is nothing to shade."""
        self.view = dust_shade.view(clouds, light["sun_dir"]) if light and clouds else None
        if self.view is None or self.failed or not self._made():
            self.view = None
            return False
        gl = self.gl
        if self.map.shape is None and self.map.ensure(SIDE, SIDE):
            self.failed, self.view = True, None
            gl.glBindFramebuffer(GL_FRAMEBUFFER, hdr.frame.fbo)
            return False
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self.map.fbo)
        gl.glViewport(0, 0, SIDE, SIDE)
        gl.glClearColor(0.0, 0.0, 0.0, 0.0)
        gl.glClear(GL_COLOR_BUFFER_BIT)
        gl.glDisable(GL_DEPTH_TEST)
        gl.glDisable(GL_CULL_FACE)
        gl.glEnable(GL_BLEND)
        gl.glBlendFuncSeparate(GL_ONE, GL_ONE, GL_ONE, GL_ONE)
        gl.glUseProgram(self.programs[0])
        gl.glBindVertexArray(self.clouds_vao)
        gl.glBindBuffer(GL_ARRAY_BUFFER, self.buffer.value)
        numbers = array("f", self.view.numbers)
        gl.glBufferData(GL_ARRAY_BUFFER, len(numbers) * 4,
                        ctypes.c_void_p(numbers.buffer_info()[0]), GL_STREAM_DRAW)
        gl.glDrawArraysInstanced(GL_TRIANGLE_STRIP, 0, 4, len(numbers) // dust_shade.FLOATS)
        self._back(hdr)
        return True

    def fall(self, proj, view, eye, hdr, behind, light, ground):
        """Darken what *hdr* shows, whose depth is *behind*, where the dust stands between it and
        the sun; *ground*: the height of the viewer's own, None for none."""
        if self.view is None or not behind:
            return
        gl, (program, loc) = self.gl, self.programs[1]
        hdr.draw_to_scene()
        gl.glDisable(GL_DEPTH_TEST)
        gl.glEnable(GL_BLEND)
        gl.glBlendFuncSeparate(GL_ZERO, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ONE_MINUS_SRC_ALPHA)
        gl.glUseProgram(program)
        for name, unit, texture in (("u_behind", 0, behind), ("u_dust_map", 1, self.map.colors[0])):
            gl.glActiveTexture(GL_TEXTURE0 + unit)
            gl.glBindTexture(GL_TEXTURE_2D, texture)
            gl.glUniform1i(loc[name], unit)
        gl.glUniform4f(loc["u_from_depth"], *(proj[at] for at in FROM_DEPTH))
        gl.glUniform4f(loc["u_lens"], proj[0], proj[5], proj[8], proj[9])
        gl.glUniformMatrix4fv(loc["u_dust_from_world"], 1, 0,
                              (ctypes.c_float * 16)(*self.view.matrix))
        turn = [view[4 * column + row] for row in range(3) for column in range(3)]
        gl.glUniformMatrix3fv(loc["u_turn"], 1, 0, (ctypes.c_float * 9)(*turn))
        gl.glUniform3f(loc["u_eye"], *eye)
        gl.glUniform2f(loc["u_ground"], ground or 0.0, 0.0 if ground is None else 1.0)
        gl.glUniform1f(loc["u_darkest"], darkest(light))
        gl.glBindVertexArray(self.whole_vao)
        gl.glDrawArrays(GL_TRIANGLES, 0, 3)
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glEnable(GL_DEPTH_TEST)

    def bind(self, loc):
        """Give the particle program in use the picture."""
        gl = self.gl
        gl.glUniform1i(loc["u_dust_shades"], 0 if self.view is None else 1)
        gl.glUniform1i(loc["u_dust_map"], UNIT)
        if self.view is None:
            return
        gl.glActiveTexture(GL_TEXTURE0 + UNIT)
        gl.glBindTexture(GL_TEXTURE_2D, self.map.colors[0])
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glUniformMatrix4fv(loc["u_dust_from_world"], 1, 0,
                              (ctypes.c_float * 16)(*self.view.matrix))

    def _back(self, hdr):
        gl = self.gl
        width, height, _samples = hdr.frame.shape
        gl.glBindFramebuffer(GL_FRAMEBUFFER, hdr.frame.fbo)
        gl.glViewport(0, 0, width, height)
        gl.glEnable(GL_DEPTH_TEST)
        hdr.draw_to_scene()

    def _made(self):
        if self.programs is not None:
            return True
        from gl_viewer import GLUnavailable
        gl = self.gl
        try:
            clouds = self.renderer._build_program(CLOUD_VERTEX, CLOUD_FRAGMENT, label="dust map")
            falls = self.renderer._build_program(VERTEX, FALL_FRAGMENT, label="dust shade")
        except GLUnavailable:           # the driver's message is logged; the dust has no shade
            self.failed = True
            return False
        self.programs = clouds, (falls, {name: gl.glGetUniformLocation(falls, name.encode("ascii"))
                                         for name in ("u_behind", "u_dust_map", "u_from_depth",
                                                      "u_lens", "u_dust_from_world", "u_turn",
                                                      "u_eye", "u_ground", "u_darkest")})
        gl.glGenVertexArrays(1, ctypes.byref(self.clouds_vao))
        gl.glGenVertexArrays(1, ctypes.byref(self.whole_vao))
        gl.glGenBuffers(1, ctypes.byref(self.buffer))
        gl.glBindVertexArray(self.clouds_vao)
        gl.glBindBuffer(GL_ARRAY_BUFFER, self.buffer.value)
        for index in (0, 1):
            gl.glEnableVertexAttribArray(index)
            gl.glVertexAttribPointer(index, 4, GL_FLOAT, 0, 4 * dust_shade.FLOATS,
                                     ctypes.c_void_p(16 * index))
            gl.glVertexAttribDivisor(index, 1)
        return True
