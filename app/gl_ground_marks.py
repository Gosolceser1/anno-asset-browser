"""Draws ground_marks.Lies: cracks, a dent and dust, laid over whatever stands or lies there.

As the games lay their decals: each pixel asks the picture's depth which place it shows. Where
nothing is drawn beside the building it takes the height the building stands on.
"""
from __future__ import annotations

import ctypes

import ground_marks
import scene_light

GL_TRIANGLES, GL_BLEND, GL_DEPTH_TEST, GL_CULL_FACE = 4, 0x0BE2, 0x0B71, 0x0B44
GL_TEXTURE0, GL_TEXTURE_2D = 0x84C0, 0x0DE1
GL_ONE, GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA = 1, 0x0302, 0x0303
UNITS = {ground_marks.CRACK: 0, ground_marks.DENT: 2, "depth": 3}  # 1: the shadow (scene_light)
FLAT = 0.02             # of the building's height: a mark lies on what is no higher
UNIFORMS = ("u_proj", "u_view", "u_depth", "u_crack", "u_dent", "u_marks", "u_looks", "u_count",
            "u_ground", "u_dust", "u_high", "u_lies", "u_rgb", *scene_light.UNIFORMS)

VERTEX_SHADER = """
#version 330 core
uniform mat4 u_proj, u_view;
flat out mat4 v_back;
out vec2 v_at;
void main() {
    v_at = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2)) * 2.0 - 1.0;
    v_back = inverse(u_proj * u_view);
    gl_Position = vec4(v_at, 0.0, 1.0);
}
"""
FRAGMENT_SHADER = f"""
#version 330 core
flat in mat4 v_back;
in vec2 v_at;
uniform sampler2D u_depth, u_crack, u_dent;
uniform vec4 u_marks[{ground_marks.MOST}];     // x, z, room, turn
uniform vec2 u_looks[{ground_marks.MOST}];     // 1 for a dent; how much of it shows
uniform int u_count;
uniform float u_ground, u_high, u_lies;
uniform vec4 u_dust;                            // x, z, half its width and depth
uniform vec3 u_rgb;
out vec4 frag;
const float FLAT = {FLAT};
""" + scene_light.GLSL + """
vec3 place(float depth) {
    vec4 at = v_back * vec4(v_at, depth * 2.0 - 1.0, 1.0);
    return at.xyz / at.w;
}
float grain(vec2 at) {
    vec2 cell = floor(at), in_it = at - cell;
    in_it *= in_it * (3.0 - 2.0 * in_it);
    vec4 four = fract(sin(vec4(0.0, 1.0, 57.0, 58.0) + dot(cell, vec2(1.0, 57.0))) * 43758.5453);
    return mix(mix(four.x, four.y, in_it.x), mix(four.z, four.w, in_it.x), in_it.y);
}
void main() {
    float depth = texelFetch(u_depth, ivec2(gl_FragCoord.xy), 0).r;
    vec3 world = place(min(depth, 0.999999));
    vec3 across = cross(dFdx(world), dFdy(world));
    float faces = depth < 1.0 ? abs(across.y) / max(length(across), 1e-12) : 1.0;
    if (depth >= 1.0) {                         // nothing there: the ground beside the building
        vec3 near = place(0.0), way = world - near;
        float share = (u_ground - near.y) / way.y;
        if (abs(way.y) < 1e-9 || share <= 0.0) discard;
        world = near + way * share;
    }
    float over = (world.y - u_ground) / u_high;
    if (over < -FLAT || over > 1.0) discard;
    vec4 all = vec4(0.0);                       // times its cover
    if (over < FLAT) for (int i = 0; i < u_count; ++i) {
        float c = cos(u_marks[i].w), s = sin(u_marks[i].w);
        vec2 off = (world.xz - u_marks[i].xy) / u_marks[i].z;
        off = vec2(c * off.x - s * off.y, s * off.x + c * off.y);
        if (max(abs(off.x), abs(off.y)) >= 1.0) continue;
        vec2 uv = off * 0.5 + 0.5;
        vec4 seen = u_looks[i].x > 0.5 ? textureLod(u_dent, uv, 0.0) : textureLod(u_crack, uv, 0.0);
        float cover = seen.a * u_looks[i].y * smoothstep(0.5, 0.8, faces);   // not up a wall
        all = vec4(pow(seen.rgb, vec3(2.2)), 1.0) * cover + all * (1.0 - cover);
    }
    vec2 from = (world.xz - u_dust.xy) / u_dust.zw;
    float room = 1.0 - smoothstep(0.55, 1.0, length(from)
                                  + 0.35 * (grain(from * 9.0) - 0.5) + 0.2 * (grain(from * 31.0) - 0.5));
    float cover = u_lies * room * faces * faces * (0.7 + 0.3 * grain(from * 23.0));
    all = vec4(u_rgb, 1.0) * cover + all * (1.0 - cover);
    if (all.a < 0.004) discard;
    vec3 up = vec3(0.0, 1.0, 0.0);
    frag = vec4(all.rgb / all.a * (sky_light(up) + sun_light(world, up)), all.a);
}
"""


class GroundMarksPass:
    """The marks in the picture of one renderer."""

    def __init__(self, renderer):
        self.renderer, self.gl = renderer, renderer.gl
        self._program = None                    # 0: it could not be built
        self._loc, self._empty, self._shared = {}, ctypes.c_uint(), {}

    def ready(self):
        """Build the program, once; False when it cannot be."""
        if self._program is None:
            from gl_viewer import GLUnavailable
            try:
                self._program = self.renderer._build_program(
                    VERTEX_SHADER, FRAGMENT_SHADER, label="marks on the ground")
            except GLUnavailable:       # _build_program has told the log
                self._program = 0
                return False
            self._loc = {name: self.gl.glGetUniformLocation(self._program, name.encode("ascii"))
                         for name in UNIFORMS}
            self.gl.glGenVertexArrays(1, ctypes.byref(self._empty))
        return bool(self._program)

    def prepare(self, pictures):
        """Build and bring all to the card before it is first drawn."""
        if self.ready():
            for picture in pictures.values():
                self.renderer._upload_shared(self._shared, picture)
        self._put_back()

    def draw(self, proj, view, lies, pictures, hdr, light):
        """Lay the ground_marks.Lies *lies* over the scene in *hdr*."""
        behind = hdr.copy_depth() if self.ready() else 0
        if behind:
            self._draw(proj, view, lies, pictures, hdr, light, behind)
        self._put_back()

    def _draw(self, proj, view, lies, pictures, hdr, light, behind):
        gl, loc = self.gl, self._loc
        bound = {kind: self.renderer._upload_shared(self._shared, picture)
                 for kind, picture in pictures.items()}
        gl.glUseProgram(self._program)
        gl.glUniformMatrix4fv(loc["u_proj"], 1, 0, (ctypes.c_float * 16)(*proj))
        gl.glUniformMatrix4fv(loc["u_view"], 1, 0, (ctypes.c_float * 16)(*view))
        marks = [mark for mark in lies.marks if mark[0] in bound][:ground_marks.MOST]
        gl.glUniform1i(loc["u_count"], len(marks))
        if marks:
            where = [part for mark in marks for part in mark[1:5]]
            looks = [part for kind, *_where, shown in marks
                     for part in (float(kind == ground_marks.DENT), shown)]
            gl.glUniform4fv(loc["u_marks"], len(marks), (ctypes.c_float * len(where))(*where))
            gl.glUniform2fv(loc["u_looks"], len(marks), (ctypes.c_float * len(looks))(*looks))
        gl.glUniform1f(loc["u_ground"], lies.ground)
        gl.glUniform4f(loc["u_dust"], *lies.dust[:4])
        gl.glUniform1f(loc["u_high"], max(lies.dust[4], 1e-6))
        gl.glUniform1f(loc["u_lies"], lies.dust[5])
        gl.glUniform3f(loc["u_rgb"], *lies.rgb)
        light.bind(gl, loc)
        for name, unit, texture in (
                ("u_depth", UNITS["depth"], behind),
                ("u_dent", UNITS[ground_marks.DENT], bound.get(ground_marks.DENT)),
                ("u_crack", UNITS[ground_marks.CRACK], bound.get(ground_marks.CRACK))):
            gl.glUniform1i(loc[name], unit)
            gl.glActiveTexture(GL_TEXTURE0 + unit)
            gl.glBindTexture(GL_TEXTURE_2D, texture or self.renderer._white)
        hdr.draw_to_scene()
        gl.glDisable(GL_DEPTH_TEST)
        gl.glDisable(GL_CULL_FACE)
        gl.glEnable(GL_BLEND)
        gl.glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA,
                               GL_ONE, GL_ONE_MINUS_SRC_ALPHA)
        gl.glBindVertexArray(self._empty)
        gl.glDrawArrays(GL_TRIANGLES, 0, 3)
        gl.glDisable(GL_BLEND)
        gl.glEnable(GL_DEPTH_TEST)
        hdr.resume_scene()

    def _put_back(self):
        gl, renderer = self.gl, self.renderer
        gl.glUseProgram(renderer.program)
        gl.glBindVertexArray(renderer.vao)
