"""Draws the shots.Shots of an effect: the slugs, and the rings that they leave in the air.

The rings are thin as glass: they show what is behind them a little off its place, out of a
copy of the picture (gl_hdr.HdrTarget.copy_scene), and catch a little of the
sky's light. There are few, close behind the slug, and a thin line of vapour: the slug is what one
looks at, not its trail.
"""
from __future__ import annotations

import ctypes
import math
from array import array

import figures
import gl_figures
import gl_gun_ground
import gl_programs
import scene_light

GL_TEXTURE0, GL_TEXTURE_2D, GL_TRIANGLES = 0x84C0, 0x0DE1, 4
GL_BLEND, GL_CULL_FACE = 0x0BE2, 0x0B44
GL_FALSE, GL_TRUE = 0, 1
SCENE_UNIT = 4                  # as gl_refraction
AROUND, ACROSS, RINGS = 40, 8, 6        # sides of a ring, of its tube, and rings of a shot
# A slug from its tip to its end: how far behind that, and how thick, in halves of its thickness.
SLUG = (0.0, 0.0), (0.25, 0.32), (0.8, 0.62), (1.6, 0.86), (2.6, 1.0), (5.0, 1.0), (5.2, 0.85), (5.2, 0.0)
METAL = 0.22, 0.17, 0.13, 1.0      # linear
SIDES = 20

VERTEX_SHADER = f"""
#version 330 core
uniform mat4 u_proj, u_view;
uniform vec3 u_head, u_way;     // where the shot is, and where it goes
uniform float u_flown, u_thick;
out vec3 v_world, v_normal;
out float v_there, v_bends, v_mist;
const vec2 CORNERS[6] = vec2[6](vec2(0, 0), vec2(1, 0), vec2(1, 1), vec2(0, 0), vec2(1, 1),
                                vec2(0, 1));
void main() {{
    int cell = gl_VertexID / 6;
    vec2 at = vec2(cell % {AROUND}, cell / {AROUND}) + CORNERS[gl_VertexID % 6];
    vec2 turn = at * 6.2831853 / vec2({AROUND}.0, {ACROSS}.0);
    // The rings stand where the shot was: they do not fly with it.
    float apart = 6.5 * u_thick;
    float behind = mod(u_flown, apart) + float(gl_InstanceID) * apart + 4.0 * u_thick;
    float old = behind / ({RINGS}.0 * apart);
    float wide = u_thick * (1.1 + 2.0 * sqrt(old)), tube = u_thick * (0.2 + 0.25 * old);
    v_there = smoothstep(0.0, 0.06, old) * pow(max(1.0 - old, 0.0), 1.4)
            * step(behind, u_flown);
    v_mist = 0.0;
    vec3 side = normalize(cross(u_way, abs(u_way.y) < 0.9 ? vec3(0, 1, 0) : vec3(1, 0, 0)));
    vec3 up = cross(side, u_way);
    vec3 out_way = side * cos(turn.x) + up * sin(turn.x);
    v_normal = out_way * cos(turn.y) + u_way * sin(turn.y);
    v_world = u_head - u_way * behind + out_way * wide + v_normal * tube;
    if (gl_InstanceID == {RINGS}) {{         // the vapour, along the way
        float far = at.x / {AROUND}.0;
        v_normal = side * cos(turn.y) + up * sin(turn.y);
        v_world = u_head - u_way * min(u_thick * (4.0 + 60.0 * far), u_flown)
                + v_normal * u_thick * (0.3 + 0.5 * far);
        v_there = 1.0;
        v_mist = 0.35 * smoothstep(0.0, 0.04, far) * pow(1.0 - far, 1.6);
    }}
    gl_Position = u_proj * u_view * vec4(v_world, 1.0);
    v_bends = tube * u_proj[1][1] / gl_Position.w;      // of half of the picture's height
    // What is so near that it would fill the picture is not there.
    float large = wide * u_proj[1][1] / max(gl_Position.w, 1e-6);
    float leaves = 1.0 - smoothstep(0.08, 0.2, large);
    v_there *= leaves;
    v_mist *= leaves;
}}
"""
FRAGMENT_SHADER = """
#version 330 core
in vec3 v_world, v_normal;
in float v_there, v_bends, v_mist;
uniform mat4 u_view;
uniform sampler2D u_picture;
out vec4 frag;
""" + scene_light.GLSL + """
void main() {
    if (v_there <= 0.0) discard;
    vec3 normal = normalize(v_normal);
    vec3 seen = mat3(u_view) * normal;
    if (seen.z <= 0.0) discard;                 // the far side of the glass
    vec3 light = sky_light(normal) + 0.3 * sun_light(v_world, normal);
    if (v_mist > 0.0) {                         // thick in its middle, no rim
        float thick = v_mist * seen.z * seen.z;
        frag = texelFetch(u_picture, ivec2(gl_FragCoord.xy), 0) * (1.0 - thick)
             + vec4(light, 1.0) * thick;
        return;
    }
    vec2 size = vec2(textureSize(u_picture, 0));
    // Most between the middle and the rim, nothing at the rim: no hard line there.
    vec2 off = -seen.xy * seen.z * 1.2 * v_bends * v_there * vec2(size.y / size.x, 1.0);
    vec4 behind = texture(u_picture, gl_FragCoord.xy / size + off);
    float rim = pow(1.0 - seen.z, 2.0) * smoothstep(0.0, 0.25, seen.z);
    float shines = v_there * (0.06 + 0.9 * rim);
    frag = behind * (1.0 - shines) + vec4(light, 1.0) * shines;
}
"""
UNIFORMS = ("u_proj", "u_view", "u_head", "u_way", "u_flown", "u_thick", "u_picture",
            *scene_light.UNIFORMS)


def slug():
    """The figures.Figure of a slug: its tip at 0, it flies along z, one half as thick."""
    corners = array("f")
    still = 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0

    def corner(ring, side):
        (back, wide), turn = SLUG[ring], math.tau * side / SIDES
        before, after = SLUG[max(0, ring - 1)], SLUG[min(len(SLUG) - 1, ring + 1)]
        along, out = after[0] - before[0], after[1] - before[1]
        long = math.hypot(along, out)
        x, y = math.cos(turn), math.sin(turn)
        corners.extend((x * wide, y * wide, -back, 0.0, 0.0,
                        x * along / long, y * along / long, out / long, *still))
    for ring in range(len(SLUG) - 1):
        for side in range(SIDES):
            for place in ((ring, side), (ring + 1, side), (ring + 1, side + 1),
                          (ring, side), (ring + 1, side + 1), (ring, side + 1)):
                corner(*place)
    return figures.Figure(corners, ((0, 0, len(corners) // figures.FLOATS),), {}, {0: METAL},
                          frozenset(), 1)


def stands(shot):
    """The matrix that puts the slug where *shot* is."""
    x, y, z = shot.way
    flat = math.hypot(x, z) or 1.0
    side = z / flat, 0.0, -x / flat
    up = y * side[2] - z * side[1], z * side[0] - x * side[2], x * side[1] - y * side[0]
    return (*(shot.thick * value for value in side), 0.0,
            *(shot.thick * value for value in up), 0.0,
            *(shot.thick * value for value in shot.way), 0.0, *shot.place, 1.0)


class ShotsPass:
    """The shots of one renderer."""

    def __init__(self, renderer):
        self.renderer, self.gl = renderer, renderer.gl
        self._slugs, self._slug = gl_figures.FiguresPass(renderer), slug()
        self.program, self.loc = None, {}       # 0: it could not be built
        self._begun = None                      # what the driver is at
        self._to_build = [*self._slugs.programs(), self._build]
        self._corners = ctypes.c_uint()         # the rings are made by the card

    def ready(self):
        """Build one more thing, all at once would hold the picture up; False until all is
        there, or when it cannot be."""
        if self._to_build:
            if self._to_build[0]() is not None:
                self._to_build.pop(0)
            self.gl.glUseProgram(self.renderer.program)
            return False
        return bool(self.program)

    def _build(self):
        """The program of the rings, beside the drawing if the driver can: None while it is still
        at it."""
        from gl_viewer import GLUnavailable
        if self._begun is None and gl_programs.can(self.gl):
            self._begun = gl_programs.begin(self.gl, VERTEX_SHADER, FRAGMENT_SHADER)
            return None
        if self._begun is not None and not gl_programs.is_made(self.gl, self._begun):
            return None
        try:
            self.program = self.renderer._build_program(
                VERTEX_SHADER, FRAGMENT_SHADER, label="shots", begun=self._begun)
        except GLUnavailable:           # _build_program has told the log
            self.program = 0
            return False
        self.gl.glGenVertexArrays(1, ctypes.byref(self._corners))
        self.loc = {name: self.gl.glGetUniformLocation(self.program, name.encode("ascii"))
                    for name in UNIFORMS}
        return True

    def draw(self, proj, view, shots, hdr, light, guns=(), shells=None, ground=None):
        """Draw the shots.Shots *shots* in the scene_light.SceneLight *light*, with what else
        gl_figures draws: the *guns* that fired them, and their *shells*. Without those it draws
        slugs. *ground*: the gun_ground.Lies under the guns."""
        if not self.ready():
            return
        still = figures.STILL.poses[0]
        drawn = list(guns) + ([(self._slug, [(stands(shot), still) for shot in shots], 1.0)]
                              if shells is None and shots else list(shells or ()))
        if ground is not None:
            gl_gun_ground.draw(self._slugs, proj, view, ground, hdr, light)
        if drawn:
            self._slugs.draw(proj, view, drawn, hdr, light)
        if not shots:
            return
        picture = hdr.copy_scene()
        if picture:
            self._rings(proj, view, shots, hdr, light, picture)

    def _rings(self, proj, view, shots, hdr, light, picture):
        gl, loc, renderer = self.gl, self.loc, self.renderer
        gl.glUseProgram(self.program)
        gl.glBindVertexArray(self._corners)
        gl.glUniformMatrix4fv(loc["u_proj"], 1, GL_FALSE, (ctypes.c_float * 16)(*proj))
        gl.glUniformMatrix4fv(loc["u_view"], 1, GL_FALSE, (ctypes.c_float * 16)(*view))
        light.bind(gl, loc)
        gl.glUniform1i(loc["u_picture"], SCENE_UNIT)
        gl.glActiveTexture(GL_TEXTURE0 + SCENE_UNIT)
        gl.glBindTexture(GL_TEXTURE_2D, picture)
        hdr.draw_to_scene()
        gl.glDisable(GL_BLEND)
        gl.glDisable(GL_CULL_FACE)
        gl.glDepthMask(GL_FALSE)
        for shot in shots:
            gl.glUniform3f(loc["u_head"], *shot.place)
            gl.glUniform3f(loc["u_way"], *shot.way)
            gl.glUniform1f(loc["u_flown"], shot.flown)
            gl.glUniform1f(loc["u_thick"], shot.thick)
            gl.glDrawArraysInstanced(GL_TRIANGLES, 0, 6 * AROUND * ACROSS, RINGS + 1)
        gl.glDepthMask(GL_TRUE)
        hdr.resume_scene()
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glUseProgram(renderer.program)
        gl.glBindVertexArray(renderer.vao)
