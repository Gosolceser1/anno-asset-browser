"""Draws the bits that fall from the burning hole (burn_bits) into the HDR picture."""
from __future__ import annotations

import ctypes
from array import array

import burn_bits
import burn_edge

GL_ARRAY_BUFFER, GL_STATIC_DRAW, GL_FLOAT, GL_TRIANGLES = 0x8892, 0x88E4, 0x1406, 4
GL_TEXTURE0, GL_TEXTURE_2D, GL_CULL_FACE = 0x84C0, 0x0DE1, 0x0B44
ATTRIBUTES = (3, 2, 3, 2, 3, 3, 3, 4, 2)        # the floats of burn_bits.vertices
SUN = (0.4, 0.8, 0.45)  # without a light of the game
UNIFORMS = ("u_proj", "u_view", "u_tex", "u_factor", "u_cutoff", "u_burn", "u_now",
            "u_gravity", "u_sun")

VERTEX_SHADER = """
#version 330 core
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec2 a_uv;
layout(location = 2) in vec3 a_normal;
layout(location = 3) in vec2 a_part;        // 1 inside the wall, 1 at the rim
layout(location = 4) in vec3 a_place;
layout(location = 5) in vec3 a_axis;
layout(location = 6) in vec3 a_push;
layout(location = 7) in vec4 a_times;       // spin, starts, falls, rests
layout(location = 8) in vec2 a_rest;        // floor, size
uniform mat4 u_proj, u_view;
uniform float u_now, u_gravity;
out vec2 v_uv;
out vec3 v_normal, v_at;
out vec2 v_part;
out float v_age;                            // 0 to 1: how much of it has crumbled
vec3 turned(vec3 way, float angle) {
    return way * cos(angle) + cross(a_axis, way) * sin(angle)
         + a_axis * dot(a_axis, way) * (1.0 - cos(angle));
}
void main() {
    float since = u_now - a_times.y;
    float air = min(since, a_times.z), rest = max(since - a_times.z, 0.0);
    v_uv = a_uv;
    v_part = a_part;
    v_at = (a_place + a_at) / a_rest.y;
    v_age = rest / a_times.w;
    if (since < 0.0 || v_age >= 1.0) {      // still in the wall, or gone
        gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
        return;
    }
    // It comes loose slowly and hops once where it lands.
    float angle = a_times.x * air * min(1.0, 0.4 + air);
    float hop = u_gravity * a_times.z * 0.18;
    vec3 middle = a_place + a_push * air;
    middle.y -= 0.5 * u_gravity * air * air;
    middle.y += max(hop * rest - 0.5 * u_gravity * rest * rest, 0.0);
    middle.y = max(middle.y, a_rest.x + 0.3 * a_rest.y);
    v_normal = turned(a_normal, angle);
    gl_Position = u_proj * u_view * vec4(middle + turned(a_at, angle), 1.0);
}
"""

FRAGMENT_SHADER = """
#version 330 core
in vec2 v_uv;
in vec3 v_normal, v_at;
in vec2 v_part;
in float v_age;
uniform sampler2D u_tex;
uniform vec4 u_factor;
uniform float u_cutoff;
uniform vec3 u_sun;
out vec4 frag;
""" + burn_edge.SHAPE_GLSL + """
void main() {
    vec4 wall = texture(u_tex, v_uv) * u_factor;
    if (v_part.x < 0.5 && wall.a < u_cutoff) discard;
    float coarse = burn_noise(v_at * 2.3 + 64.0), fine = burn_noise(v_at * 7.0 + 64.0);
    float left = coarse * 0.6 + fine * 0.4 - v_age * 1.05 + 0.1 * (1.0 - v_part.y);
    if (v_age > 0.0 && left < 0.0) discard;
    float shade = 0.40 + 0.60 * max(dot(normalize(v_normal), normalize(u_sun)), 0.0);
    float black = clamp(max(v_part.x, smoothstep(0.25, 0.95, v_part.y + (coarse - 0.5) * 0.7))
                        + v_age, 0.0, 1.0);
    vec3 seen = mix(wall.rgb * 0.75, vec3(0.022, 0.018, 0.016) * (0.6 + fine), black * 0.95);
    seen *= shade;
    // Its rim and its cracks glow, and last what is about to crumble.
    float heat = (1.0 - v_age) * smoothstep(0.35, 0.75, coarse);
    float ember = heat * smoothstep(0.55, 1.0, v_part.y) * (0.4 + 0.6 * fine);
    if (v_age > 0.0) ember = max(ember, (1.0 - smoothstep(0.0, 0.12, left)) * (1.0 - v_age));
    seen += mix(vec3(0.55, 0.16, 0.03), vec3(1.0, 0.55, 0.14), ember) * ember;
    frag = vec4(pow(seen, vec3(2.2)) / max(u_burn.w, 0.0001), 1.0);
}
"""


class BitsPass:
    """The falling bits of one renderer."""

    def __init__(self, renderer):
        self.renderer, self.gl = renderer, renderer.gl
        self.program = None         # 0: it could not be built
        self.loc = {}
        self.vao, self.buffer = ctypes.c_uint(), ctypes.c_uint()
        self.bits = None            # those in the buffer
        self.runs = []              # (material, first corner, corners)

    def ready(self):
        """Build what is needed, once; False when it cannot be."""
        if self.program is None:
            from gl_viewer import GLUnavailable
            try:
                self.program = self.renderer._build_program(
                    VERTEX_SHADER, FRAGMENT_SHADER, label="bits of the burning hole")
            except GLUnavailable:       # _build_program has told the log
                self.program = 0
                return False
            gl = self.gl
            self.loc = {name: gl.glGetUniformLocation(self.program, name.encode("ascii"))
                        for name in UNIFORMS}
            gl.glGenVertexArrays(1, ctypes.byref(self.vao))
            gl.glGenBuffers(1, ctypes.byref(self.buffer))
            gl.glBindVertexArray(self.vao)
            gl.glBindBuffer(GL_ARRAY_BUFFER, self.buffer)
            before = 0
            for place, floats in enumerate(ATTRIBUTES):
                gl.glEnableVertexAttribArray(place)
                gl.glVertexAttribPointer(place, floats, GL_FLOAT, 0, burn_bits.FLOATS * 4,
                                         ctypes.c_void_p(before * 4))
                before += floats
        return bool(self.program)

    def _upload(self, bits):
        data, self.runs, self.bits = array("f"), [], bits
        for material in sorted({bit.material for bit in bits}):
            first = len(data) // burn_bits.FLOATS
            for bit in bits:
                if bit.material == material:
                    data.extend(burn_bits.vertices(bit))
            self.runs.append((material, first, len(data) // burn_bits.FLOATS - first))
        self.gl.glBindBuffer(GL_ARRAY_BUFFER, self.buffer)
        self.gl.glBufferData(GL_ARRAY_BUFFER, len(data) * 4,
                             (ctypes.c_char * (len(data) * 4)).from_buffer(data),
                             GL_STATIC_DRAW)

    def draw(self, proj, view, bits, seconds, radius, hdr, exposure, sun=None):
        """Draw *bits* as they are *seconds* after the hole of *radius* was lit."""
        if self.ready() and bits:               # ready before the first one falls
            self._draw(proj, view, bits, seconds, radius, hdr, exposure, sun)
        gl, renderer = self.gl, self.renderer
        gl.glUseProgram(renderer.program)
        gl.glBindVertexArray(renderer.vao)      # ready() leaves its own bound, too
        gl.glBindBuffer(GL_ARRAY_BUFFER, renderer.vbo)

    def _draw(self, proj, view, bits, seconds, radius, hdr, exposure, sun):
        gl, loc, renderer = self.gl, self.loc, self.renderer
        gl.glUseProgram(self.program)
        gl.glBindVertexArray(self.vao)
        if bits is not self.bits:
            self._upload(bits)
        gl.glUniformMatrix4fv(loc["u_proj"], 1, 0, (ctypes.c_float * 16)(*proj))
        gl.glUniformMatrix4fv(loc["u_view"], 1, 0, (ctypes.c_float * 16)(*view))
        gl.glUniform1i(loc["u_tex"], 0)
        gl.glUniform4f(loc["u_burn"], 0.0, 1.0, 0.0, exposure)
        gl.glUniform1f(loc["u_now"], seconds)
        gl.glUniform1f(loc["u_gravity"], burn_bits.GRAVITY * radius)
        gl.glUniform3f(loc["u_sun"], *(sun or SUN))
        factors = getattr(renderer.model, "material_factors", {}) or {}
        alphas = getattr(renderer.model, "material_alpha", {}) or {}
        hdr.draw_to_scene()
        gl.glDisable(GL_CULL_FACE)
        gl.glActiveTexture(GL_TEXTURE0)
        for material, first, count in self.runs:
            gl.glUniform4f(loc["u_factor"], *factors.get(material, (1.0, 1.0, 1.0, 1.0)))
            gl.glUniform1f(loc["u_cutoff"], 0.5 if alphas.get(material) == "MASK" else -1.0)
            gl.glBindTexture(GL_TEXTURE_2D, renderer._texture_for(material))
            gl.glDrawArrays(GL_TRIANGLES, first, count)
        hdr.resume_scene()
