"""OpenGL drawing of streams (particle_lines): one ribbon for each particle.

Shares everything but the corners with gl_particles: its fragment shader is
compiled again with the picture wrapped along the ribbon, its loop draws the
batches in order. VERTEX_SHADER follows particle_lines.marching_points,
trail_points and ribbon line by line: those are its tested reference.
"""
from __future__ import annotations

import ctypes

import gl_particle_rows
import gl_particle_trail
import gl_particles
import particle_lines
import particle_playback

# A slot that no scene material and no particle map uses.
TABLE_UNIT = 46
UNIFORMS = gl_particles.UNIFORMS + (
    "u_table", "u_trail", "u_pieces", "u_late", "u_brightest",
    "u_tail", "u_bend", "u_contrast", "u_along", "u_dark")

VERTEX_SHADER = """
#version 330 core
layout(location = 0) in vec4 i_part;    // start, life, span, first tick
layout(location = 1) in vec2 i_extra;   // lerp, particle index
uniform mat4 u_proj;
uniform mat4 u_view;
uniform sampler2D u_ticks;
uniform sampler2D u_table;   // particle_lines.material_table
uniform float u_frame;       // Rdp.frame_position of this draw
uniform int u_count;         // Rdp.frame_count
uniform mat4 u_model;
uniform float u_size;
@PLACES@uniform vec3 u_right;
uniform vec3 u_up;
uniform vec3 u_facing;
uniform vec4 u_tint;
uniform int u_trail;         // 1: LineType 2
uniform int u_pieces;
uniform float u_late;
uniform float u_brightest;
uniform vec2 u_tail;
uniform float u_bend;
uniform vec2 u_contrast;
uniform vec2 u_along;
uniform float u_dark;
uniform int u_occlude;
uniform vec3 u_center;
uniform vec3 u_extents;
uniform vec3 u_sun;
out float v_width;
out float v_depth;
out vec3 v_world;
out vec2 v_line;             // along (not wrapped) and across the picture
flat out vec4 v_crop;
out vec4 v_color;
out vec3 v_normal;
out float v_occlusion;
flat out vec4 v_quat;
const int CORNERS[@CORNERCOUNT@] = int[@CORNERCOUNT@](@CORNERS@);
const vec4 HIDDEN = vec4(2.0, 2.0, 2.0, 1.0);   // outside the clip volume
struct Point { vec3 centre; vec3 ahead; bool stands; float width; vec4 color; float along; float age; };
float g_step;
vec4 g_material;
vec4 tick(int t, int part) {
    int i = t * @TEXELS@ + part;
    return texelFetch(u_ticks, ivec2(i % @ROW@, i / @ROW@), 0);
}
// particle_lines.column
void column(int k, out vec3 place, out vec4 scale, out vec4 color) {
    int away = k - int(i_part.x);
    away -= int(floor(float(away) / float(u_count))) * u_count;     // % takes no negative
    int life = int(i_part.y + 0.5), first = int(i_part.w + 0.5);
    if (away < life) {
        place = tick(first + away, 0).xyz;
        scale = tick(first + away, 2);
        color = tick(first + away, 3);
        return;
    }
    place = tick(u_count - away >= away - (life - 1) ? first + life - 1 : first, 0).xyz;
    scale = vec4(0.0);
    color = vec4(0.0);
}
// particle_lines.sample: the way back is exact where both columns are one place.
void between(float frame, out vec3 place, out vec4 scale, out vec4 color) {
    vec3 p; vec4 s, c;
    int k = int(floor(frame));
    float w = frame - floor(frame);
    column(k, place, scale, color);
    column(k + 1, p, s, c);
    place += (p - place) * w;
    scale += (s - scale) * w;
    color += (c - color) * w;
}
void colour(inout Point point, vec4 color, float left) {
    point.color = vec4(max(color.rgb * u_tint.rgb * g_material.z, 0.0),
                       clamp(color.a * u_tint.a, 0.0, 1.0) * left);
}
void way(inout Point point, vec3 behind) {
    vec3 d = point.centre - behind;
    float n = length(d);
    point.stands = !(n > 0.0);
    point.ahead = point.stands ? vec3(0.0) : d / n;
}
Point marching(int piece) {
    Point point; vec3 place, before; vec4 scale, color, s, c;
    float frames = float(u_count), age = u_frame / frames;
    float base = floor(age / g_step) * g_step;
    float now = piece == 0 ? age : base - float(piece - 1) * g_step;
    between(now * frames, place, scale, color);
    between((base - float(piece) * g_step) * frames, before, s, c);
    point.age = clamp(abs(age - now) / (float(u_pieces - 1) * g_step), 0.0, 1.0);
    point.centre = (g_model * vec4(place, 1.0)).xyz;
    way(point, (g_model * vec4(before, 1.0)).xyz);
    point.width = scale.x * g_size;
    point.along = -point.age * g_material.y;
    colour(point, color, point.age <= u_brightest ? clamp(point.age / u_brightest, 0.0, 1.0)
                       : clamp((1.0 - point.age) / (1.0 - u_brightest), 0.0, 1.0));
    return point;
}
vec3 beside(vec3 place, vec3 offset) { return place + vec3(u_side * offset.x, offset.yz); }
Point trailing(int piece) {
    Point point; vec3 place, before; vec4 scale, color, s, c;
    float count = float(u_count);
    float newest_f = clamp(u_frame / count - u_late, 0.0, 1.0) * count;
    int newest = int(newest_f);
    float part = clamp(newest_f - float(newest), 0.0, 1.0), total = float(u_pieces) + 1.0;
    int slot = (newest - (piece - 1) + u_count) % u_count;
    int last = (slot - 1 + u_count) % u_count;
    point.age = piece == 0 ? 0.0 : (float(piece - 1) + part) / total;
    between(point.age * (count - 1.0), place, scale, color);
    between((float(piece) + part) / total * (count - 1.0), before, s, c);
    point.centre = beside(piece == 0 ? u_model[3].xyz : place_at(slot), place);
    vec3 behind = beside(place_at(last), before);
    if (behind == point.centre && piece != 0) behind = beside(point.centre, vec3(-1.0, 0.0, 0.0));
    way(point, behind);
    point.width = scale.x * u_size * texelFetch(u_places, ivec2(slot, 1), 0).x;
    point.along = point.age;
    colour(point, color, clamp(float(u_pieces - piece), 0.0, 1.0)
                         * clamp(u_tail.x - point.age * u_tail.y, 0.0, 1.0));
    return point;
}
void main() {
    gl_Position = HIDDEN;
    v_line = vec2(0.0); v_crop = vec4(0.0); v_color = vec4(0.0); v_normal = u_facing;
    v_occlusion = 0.0; v_quat = vec4(0.0, 0.0, 0.0, 1.0);
    v_width = 0.0; v_depth = 0.0; v_world = vec3(0.0);
    // The material that the particle's own size texel names now (0 when it is dead).
    vec3 p; vec4 now, c;
    between(u_frame, p, now, c);
    int material = int(now.w + 0.5);
    g_material = texelFetch(u_table, ivec2(material * 2, 0), 0);
    v_crop = texelFetch(u_table, ivec2(material * 2 + 1, 0), 0);
    g_step = g_material.x;
    if (u_trail == 0 && !(g_step > 0.0)) return;
    find_emitter(int(i_part.x), u_count, i_extra.x);
    int piece = gl_VertexID / @CORNERCOUNT@, corner = CORNERS[gl_VertexID % @CORNERCOUNT@];
    Point here, other;
    if (u_trail == 1) { here = trailing(piece + corner / 2); other = trailing(piece + 1 - corner / 2); }
    else { here = marching(piece + corner / 2); other = marching(piece + 1 - corner / 2); }
    if (here.stands || other.stands) return;
    // GetVertexDataForLineSegment
    float side = corner % 2 == 0 ? -1.0 : 1.0;
    vec3 across = (u_right * dot(here.ahead, u_up) - u_up * dot(here.ahead, u_right)) * side;
    vec3 world = here.centre + across * here.width;
    v_normal = normalize(mix(u_facing, across, u_bend));
    v_line = vec2(here.along, 0.5 - side * 0.5);
    v_color = here.color;
    if (u_occlude == 1) {
        if (u_trail == 1) {
            float front = clamp((dot(u_sun, here.ahead) * 0.5 + 0.5) * 0.5 + 0.5, 0.0, 1.0);
            front = clamp(front * u_contrast.x - u_contrast.y, 0.0, 1.0);
            float share = clamp(here.age * u_along.x - u_along.y, 0.0, 1.0);
            v_occlusion = clamp(mix(1.0 - front, front, share) * @INFLUENCE@ * u_dark, 0.0, 1.0);
        } else {
            vec3 centre = (g_model * vec4(u_center, 1.0)).xyz;
            vec3 reach = max(abs((g_model * vec4(u_extents, 0.0)).xyz), vec3(1e-9));
            v_occlusion = clamp(dot((centre - world) / reach, u_sun) * 0.5 + 0.5, 0.0, 1.0)
                          * @INFLUENCE@;
        }
    }
    v_world = world;
    v_width = here.width;
    vec4 seen = u_view * vec4(world, 1.0);
    gl_Position = u_proj * seen;
    v_depth = -seen.z;
}
""".replace("@PLACES@", gl_particle_trail.GLSL).replace(
    "@CORNERCOUNT@", str(len(particle_lines.CORNERS))).replace(
    "@CORNERS@", ", ".join(map(str, particle_lines.CORNERS))).replace(
    "@INFLUENCE@", repr(particle_playback.SELF_OCCLUSION_INFLUENCE)).replace(
    "@TEXELS@", str(gl_particles.TICK_TEXELS)).replace("@ROW@", str(gl_particles.TICK_ROW))


def fragment_source():
    """gl_particles' fragment shader reading its picture along a ribbon:
    ``TexCoord.x - floor(TexCoord.x)`` in each pixel, then the crop."""
    source = gl_particles.FRAGMENT_SHADER
    for old, new in (
            ("in vec2 v_uv;", "in vec2 v_line;\nflat in vec4 v_crop;\nvec2 v_uv;"),
            ("in vec3 v_next;", "vec3 v_next;"),
            # No stream has a normal map (particle_normal.source).
            ("in vec3 v_tangent;", "vec3 v_tangent;"),
            ("in vec3 v_bitangent;", "vec3 v_bitangent;"),
            ("void main() {", "void main() {\n"
             "    v_uv = v_crop.xy + vec2(v_line.x - floor(v_line.x), v_line.y) * v_crop.zw;\n"
             "    v_next = vec3(0.0);")):
        if old not in source:
            raise ValueError(f"gl_particles.FRAGMENT_SHADER has no {old!r}")
        source = source.replace(old, new)
    return source


class LineDrawer:
    """The line programs and data textures of a gl_particles.ParticlePass."""

    def __init__(self, particles):
        self.particles = particles
        self.gl = particles.gl
        self.programs = {}      # game -> (program, uniform locations, Rules) or None
        self.tables = {}        # id(Rdp) -> material table texture

    def forget(self):
        """The effects are gone: drop their textures."""
        for texture in self.tables.values():
            self.gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(texture)))
        self.tables = {}

    def ready(self, game, log=None):
        """``(program, uniform locations, Rules)`` of *game*, or None: its
        streams are then not drawn (reported once)."""
        if game not in self.programs:
            self.programs[game] = self._build(game, log)
        return self.programs[game]

    def _build(self, game, log):
        from gl_viewer import GLUnavailable
        gl = self.gl
        found = particle_lines.rules(game)
        try:
            if found is None:
                raise GLUnavailable("stream numbers not found in the game's files")
            program = self.particles.renderer._build_program(
                *(gl_particle_rows.source(gl_particles.game_source(text, game))
                  for text in (VERTEX_SHADER, fragment_source())), label=f"particle lines {game}")
        except GLUnavailable as exc:
            if log is not None:
                log("particle streams not drawn", level="WARN", reason=str(exc))
            return None
        loc = {name: gl.glGetUniformLocation(program, name.encode("ascii")) for name in UNIFORMS}
        gl_particle_rows.RowTable.attach(gl, program)
        gl.glUseProgram(program)
        gl.glUniform1i(loc["u_table"], TABLE_UNIT)
        gl.glUniform1i(loc["u_pieces"], found.pieces)
        for name, value in (("u_late", found.late), ("u_brightest", found.brightest),
                            ("u_bend", found.bend), ("u_dark", found.dark)):
            gl.glUniform1f(loc[name], value)
        for name, value in (("u_tail", found.tail), ("u_contrast", found.contrast),
                            ("u_along", found.along)):
            gl.glUniform2f(loc[name], *value)
        return program, loc, found

    def draw(self, batch, ticks, buffer, count, tick_unit):
        """Draw *batch*'s ribbons with the current program (ready)."""
        gl = self.gl
        _program, loc, found = self.programs[batch.game]
        gl.glActiveTexture(gl_particles.GL_TEXTURE0 + TABLE_UNIT)
        gl.glBindTexture(gl_particles.GL_TEXTURE_2D, self._table(batch, found))
        gl.glUniform1i(loc["u_trail"], 1 if batch.line == particle_lines.TRAIL else 0)
        self.particles.bind_particles(batch, ticks, buffer, 0, tick_unit)
        gl.glDrawArraysInstanced(gl_particles.GL_TRIANGLES, 0,
                                 found.pieces * len(particle_lines.CORNERS), count)

    def _table(self, batch, found):
        key = id(batch.effect)
        if key not in self.tables:
            sheet = self.particles.sheets.get(batch.texture_key)
            values = particle_lines.material_table(batch.effect, found.step_share, sheet)
            self.tables[key] = gl_particle_trail.upload(
                self.gl, TABLE_UNIT, values, len(values) // 4, 1)
        return self.tables[key]
