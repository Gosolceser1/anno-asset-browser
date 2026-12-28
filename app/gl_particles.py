"""OpenGL pass that draws particle sprites after the opaque scene.

The quads come from ``particle_playback.frame_batches`` (world space, one
batch per emitter material). This pass only uploads and blends them the way
``data/shaders/fx/particle.fx`` asks: depth tested but not written, both
faces, covering materials with SRC_ALPHA / INV_SRC_ALPHA and additive ones
with SRC_ALPHA / ONE (defines.fxh STANDARD_ / ADDITIVE_ALPHA_BLEND_STATES).
Sprites write scene-linear light into the renderer's HDR target (gl_hdr):
covering ones into the scene attachment, additive ones into the glow one.

Anno 117 effects draw with the same source compiled with ``GAME_117``
defined: particle_117 is the reference for every place it differs. 117
blends premultiplied (sbParticlePremult; additive ones with alpha 0), which
is the same sum as SRC_ALPHA blending of unpremultiplied colour, so the
blend states are shared.
"""
from __future__ import annotations

import ctypes
from array import array

import gl_cloud_shadow_1800
import gl_dust_shade
import gl_particle_normal
import gl_particle_rows
import gl_particle_trail
import gl_sun_shadow
import gl_thin_layer
import moved_air
import particle_117
import particle_lamps_117
import particle_lines
import particle_normal
import particle_playback
import particle_scene
import particle_shadow
import particle_steps
import particle_trail
import session_winds

GL_TRIANGLES = 0x0004
GL_FLOAT = 0x1406
GL_BLEND = 0x0BE2
GL_CULL_FACE = 0x0B44
GL_ZERO = 0
GL_ONE = 1
GL_SRC_ALPHA = 0x0302
GL_ONE_MINUS_SRC_ALPHA = 0x0303
GL_ARRAY_BUFFER = 0x8892
GL_TEXTURE_2D = 0x0DE1
GL_TEXTURE0 = 0x84C0
GL_REPEAT = 0x2901
GL_TEXTURE_WRAP_S = 0x2802
GL_TEXTURE_WRAP_T = 0x2803
GL_CLAMP_TO_EDGE = 0x812F
GL_FALSE = 0
GL_TRUE = 1

GL_RGBA = 0x1908
GL_RGBA32F = 0x8814
GL_NEAREST = 0x2600
GL_NEAREST_MIPMAP_NEAREST = 0x2700
GL_TEXTURE_MIN_FILTER = 0x2801
GL_TEXTURE_MAG_FILTER = 0x2800
GL_STATIC_DRAW = 0x88E4

# Per particle of one material: start, life, span, first tick, lerp
# (particle_rdp.Rdp.particle_table), then its index.
PARTICLE_FLOATS = 6
STRIDE = PARTICLE_FLOATS * 4
# Ticks live in an RGBA32F texture this many texels wide, four texels a
# tick (particle_rdp.Rdp.tick_texels).
TICK_ROW = 1024
TICK_TEXELS = 4
# Rows every GL 3.3-class card of the last decade takes (D3D11 minimum).
MAX_TICK_ROWS = 16384

# What both particle programs ask of the scene behind (particle_scene.soft_edge).
SOFT_GLSL = """
in float v_width;
in float v_depth;
uniform sampler2D u_behind;    // the scene's depth
uniform int u_soft;
uniform vec2 u_soft_edge;      // share of the width, most metres
uniform vec4 u_from_depth;     // of the projection: [2][2], [3][2], [2][3], [3][3]
uniform float u_behind_step;   // pixels of the scene for one that is drawn (gl_thin_layer)
float soft_edge() {
    if (u_soft == 0) return 1.0;
    float there = texelFetch(u_behind, ivec2(gl_FragCoord.xy * u_behind_step), 0).r
                * 2.0 - 1.0;
    float scene = (there * u_from_depth.w - u_from_depth.y)
                / (there * u_from_depth.z - u_from_depth.x);
    return clamp((scene - v_depth) / min(u_soft_edge.y, u_soft_edge.x * v_width), 0.0, 1.0);
}
"""

# Samples each particle from the baked ticks (particle_rdp.Rdp.frame) and
# builds its six corners (particle_playback._add_sprites, particle_uv and
# corner_vertices): those CPU functions are the tested reference this
# shader follows line by line.
VERTEX_SHADER = """
#version 330 core
layout(location = 0) in vec4 i_part;    // start, life, span, first tick
layout(location = 1) in vec2 i_extra;   // lerp, particle index
uniform mat4 u_proj;
uniform mat4 u_view;
uniform sampler2D u_ticks;
uniform float u_frame;    // Rdp.frame_position of this draw
uniform int u_count;      // Rdp.frame_count
uniform mat4 u_model;     // emitter world matrix
uniform float u_size;     // emitter scale facing quads keep
@PLACES@uniform int u_edge_fade;  // 0: a 117 material that switches the fade off
uniform int u_aligned;    // 1: the quad faces the camera
uniform vec2 u_offset;    // material CenterOffset
uniform vec3 u_right;     // camera axes in world space
uniform vec3 u_up;
uniform vec3 u_facing;
uniform vec4 u_tint;
uniform float u_boost;    // material ColorBoost
uniform vec4 u_crop;      // still rect
uniform int u_movie;      // particle_playback UV_STILL / UV_LOOPING / UV_LIFETIME
uniform float u_fps;
uniform vec3 u_grid;      // flipbook columns, rows, frames
uniform vec2 u_texel;
uniform float u_time;     // effect seconds
uniform int u_occlude;    // 1: PARTICLE_ENABLE_SELF_OCCLUSION (SpriteBatch.occluded, game light)
uniform vec3 u_center;    // Rdp.center, object space
uniform vec3 u_extents;   // Rdp.occlusion_extents
uniform vec3 u_sun;       // world direction toward the sun (-cLgtDirection)
uniform vec2 u_wind;      // particle_scene.wind_reach: x and z
uniform float u_pull;     // metres nearer to the camera (UseDepthBias)
uniform vec3 u_eye;
out float v_width;        // the particle's, for the soft edge
out float v_depth;        // metres in front of the camera
out vec3 v_world;
out vec2 v_uv;
out vec4 v_color;
out vec3 v_next;
out vec3 v_normal;
out float v_occlusion;
flat out vec4 v_quat;     // the particle's turn (117 6-way light)
const vec4 CORNERS[4] = vec4[4](vec4(-0.5, 0.5, 0.0, 0.0), vec4(0.5, 0.5, 1.0, 0.0),
                                vec4(0.5, -0.5, 1.0, 1.0), vec4(-0.5, -0.5, 0.0, 1.0));
const int TRIANGLES[6] = int[6](0, 1, 2, 0, 2, 3);
@BUMPED@
@WAVES@uniform float u_frame_seconds;  // of one frame of a particle's life
const vec4 HIDDEN = vec4(2.0, 2.0, 2.0, 1.0);   // outside the clip volume
vec4 tick(int t, int part) {
    int i = t * @TEXELS@ + part;
    return texelFetch(u_ticks, ivec2(i % @ROW@, i / @ROW@), 0);
}
vec3 rotate(vec4 q, vec3 v) {
    vec3 t = 2.0 * cross(q.xyz, v);
    return v + q.w * t + cross(q.xyz, t);
}
vec3 unit(vec3 v, vec3 fallback) {
    float n = length(v);
    return n > 1e-9 ? v / n : fallback;
}
vec4 inset(vec4 rect, float k) {
    return vec4(rect.xy + u_texel * k, rect.zw - 2.0 * u_texel * k);
}
vec4 movie_rect(int k) {
    int count = int(u_grid.z + 0.5);
    int cols = int(u_grid.x + 0.5);
    k = k % count;
    vec2 size = vec2(1.0 / u_grid.x, 1.0 / u_grid.y);
    return inset(vec4(float(k % cols) * size.x, float(k / cols) * size.y, size), 0.5);
}
void main() {
    gl_Position = HIDDEN;
    v_uv = vec2(0.0); v_color = vec4(0.0); v_next = vec3(0.0); v_normal = u_facing;
    v_occlusion = 0.0;
    v_quat = vec4(0.0, 0.0, 0.0, 1.0);
    v_width = 0.0; v_depth = 0.0; v_world = vec3(0.0);
    // ---- Rdp.frame: sample the particle's two ticks around this moment.
    float start = i_part.x, span = i_part.z;
    int life = int(i_part.y + 0.5), first = int(i_part.w + 0.5);
    float frames = float(u_count);
    float at = u_frame - (1.0 - i_extra.x);
    float alive = mod(at - start + frames, frames);
    if (alive >= span) return;
    find_emitter(int(start + 0.5), u_count, i_extra.x);
    if (!(g_size > 0.0)) return;
    float w = at - floor(at);
    int k0 = min(int(alive), life - 1);
    int k1 = (k0 + 1) % u_count;
    int a = first + k0;
    vec4 q0 = tick(a, 1), q1 = q0;
    vec3 p1 = tick(a, 0).xyz, s1 = vec3(0.0);
    vec4 c1 = vec4(0.0);
    if (k1 < life) {
        int b = k1 == k0 + 1 ? a + 1 : first + k1;
        q1 = tick(b, 1);
        if (dot(q0.xyz, q1.xyz) < 0.0) q1 = -q1;   // blend the short way
        p1 = tick(b, 0).xyz; s1 = tick(b, 2).xyz; c1 = tick(b, 3);
    }
    vec3 pos = mix(tick(a, 0).xyz, p1, w);
    vec4 q = mix(q0, q1, w);
    vec3 scale = mix(tick(a, 2).xyz, s1, w);
    vec4 color = mix(tick(a, 3), c1, w);
    // ---- _add_sprites: turn, edge fade, colour, alpha cull.
    float qn = length(q);
    q = qn > 1e-9 ? q / qn : vec4(0.0, 0.0, 0.0, 1.0);
    mat3 turn = mat3(g_model);
    vec3 toward = unit(u_eye - (g_model * vec4(pos, 1.0)).xyz, u_facing);
    vec3 normal = toward;
    float edge = 1.0;
    if (u_aligned == 0) {
        normal = unit(turn * rotate(q, vec3(0.0, 1.0, 0.0)), toward);
        float d = dot(normal, toward);
        if (d < 0.0) normal = -normal;                        // always on the camera's side
        if (u_edge_fade == 1) edge = min(8.0 * d * d, 1.0);   // particle.fx:188-195
    }
    float alpha = clamp(color.a * u_tint.a * edge, 0.0, 1.0);
    if (alpha < MIN_ALPHA) return;
    // ---- particle_uv: still crop or flipbook frame and the next one.
    vec4 rect = u_crop;
    vec3 next = vec3(u_crop.xy, 0.0);
    if (u_movie != 0) {
        float n = u_grid.z;
        float f = u_movie == 1 ? max(u_time * u_fps + i_extra.y * 0.27 * n, 0.0)
                               : clamp(alive / max(span, 1.0), 0.0, 1.0) * (1.0 - 1.0 / n) * n;
        int k = int(f);
        rect = movie_rect(k);
        next = vec3(movie_rect(k + 1).xy, f - float(k));
    }
    // ---- corner_vertices: place this corner.
    vec4 corner = CORNERS[TRIANGLES[gl_VertexID]];
#ifdef GAME_117
    // particle_117.corner_offset.
    vec3 local = rotate(q, vec3(corner.x, 0.0, corner.y));
    local.xy += u_offset;
    local *= scale;
    vec3 offset = u_aligned == 1 ? (u_right * local.x + u_up * local.z) * g_size
                : u_aligned == 2 ? (u_right * local.x + vec3(0.0, local.z, 0.0)) * g_size
                : turn * local;
    v_quat = q;
#else
    vec3 local = rotate(q, vec3(corner.x + u_offset.x, 0.0, corner.y + u_offset.y)) * scale;
    vec3 offset = u_aligned == 1 ? (u_right * local.x + u_up * local.z) * g_size : turn * local;
#endif
    vec3 world = (g_model * vec4(pos, 1.0)).xyz + offset;
    v_uv = rect.xy + corner.zw * rect.zw;
    v_next = vec3(next.xy + corner.zw * rect.zw, next.z);
    v_color = vec4(max(color.rgb * u_tint.rgb * u_boost, 0.0), alpha);
    // functions_particle.fxh CalculateNormalWSQuadParticle.
    v_normal = u_bumped == 1 ? normal
             : unit(mix(normal, unit(offset, normal), @CURVE@), normal);
@BUMP@    if (u_occlude == 1) {
        // functions_particle.fxh GetSelfOcclusion: darker where the
        // effect's centre lies toward the sun, by the extents' reach.
        vec3 centre = (g_model * vec4(u_center, 1.0)).xyz;
        vec3 reach = max(abs((g_model * vec4(u_extents, 0.0)).xyz), vec3(1e-9));
        v_occlusion = clamp(dot((centre - world) / reach, u_sun) * 0.5 + 0.5, 0.0, 1.0)
                      * @INFLUENCE@;
    }
    // particle_scene.wind_share; the game darkens by self-occlusion before.
    world.xz += u_wind * ((alive / span) * (alive / span) * span);
    if (u_wave_count > 0)       // all corners by the same way: it is moved, not bent
        world.xz += wave_drift((g_model * vec4(pos, 1.0)).xz, alive * u_frame_seconds);
    v_world = world;
    v_width = scale.x * g_size;
    vec4 seen = u_view * vec4(world, 1.0);
    gl_Position = u_proj * seen;
    v_depth = -seen.z;
    if (u_pull > 0.0) {
        seen = u_view * vec4(world + normalize(u_eye - world) * u_pull, 1.0);
        vec4 nearer = u_proj * seen;
        gl_Position.z = nearer.z / nearer.w * gl_Position.w;
        v_depth = -seen.z;
    }
}
""".replace("@PLACES@", gl_particle_trail.GLSL).replace(
    "@WAVES@", moved_air.SMOKE_GLSL).replace(
    "@BUMPED@", gl_particle_normal.VERTEX_HEAD).replace(
    "@BUMP@", gl_particle_normal.VERTEX).replace(
    "@CURVE@", repr(particle_playback.SPHERE_NORMAL_CURVATURE)).replace(
    "@INFLUENCE@", repr(particle_playback.SELF_OCCLUSION_INFLUENCE)).replace(
    "@TEXELS@", str(TICK_TEXELS)).replace("@ROW@", str(TICK_ROW))

# particle.fx psMain, writing scene-linear light into
# the HDR target (gl_hdr): GammaToLinear(texture) x vertex colour x light.
# Under GAME_117 it is particle_bindless.fx ParticleShadingDefault +
# functions_particles.fxh ParticleShading (particle_117.shade).
FRAGMENT_SHADER = """
#version 330 core
in vec2 v_uv;
in vec4 v_color;
in vec3 v_next;
in vec3 v_normal;
in float v_occlusion;
flat in vec4 v_quat;
uniform sampler2D u_tex;
uniform int u_additive;
uniform int u_lit;
uniform vec3 u_ambient;   // cLgtAmbient
uniform vec3 u_diffuse;   // cLgtDiffuse
uniform vec3 u_sun;       // world direction toward the sun (-cLgtDirection)
uniform int u_occlude;
uniform float u_night_left;   // particle_playback.night_share
uniform int u_shadowed;       // particle_shadow.falls_on
uniform float u_shadow_influence;
in vec3 v_world;
layout(location = 0) out vec4 frag;
layout(location = 1) out vec4 cover;     // black, for gl_hdr.draw_covering
@SOFT@@SUN_UNIFORMS@
@CLOUDS@
@SUN_SHADOW@
@DUST_SHADE@
// What the dust, the shadow and Anno 1800's clouds leave of the sun (particle_shadow.sun_left).
float sun_left() {
    float dust = dust_leaves(v_world);
    if (u_shadowed == 0) return dust;
    vec2 clouds = cloud_shadow(v_world);
    float shadow = min(shadow_pcf(v_world, u_shadow_radius), clouds.x);
    return dust * mix(1.0 - u_shadow_influence, 1.0, shadow) * clouds.y;
}
uniform int u_movie;             // 0: a still sprite
@BUMP@
#ifdef GAME_117
uniform sampler2D u_motion;
uniform float u_motion_by;       // MovieMotionMultiplier
uniform vec3 u_grid;             // flipbook columns, rows, frames
uniform int u_lamp_count;        // particle_lamps_117.strongest
uniform vec4 u_lamp_place[@LAMPS@];      // place, reach
uniform vec4 u_lamp_colour[@LAMPS@];     // colour, the lamp's own radius
uniform mat4 u_view;
uniform sampler2D u_albedo_ramp;
uniform sampler2D u_emissive_ramp;
uniform sampler2D u_rtbk;
uniform sampler2D u_lbtf;
uniform int u_maps;              // 1 albedo ramp, 2 emissive ramp, 4 6-way light maps, 8 motion
uniform float u_emissive_intensity;
uniform float u_night_glow;      // cNightGlowBrightness
uniform float u_unexposed;       // particle_117.exposure_bypass
vec4 linear(vec4 t) { return vec4(pow(t.rgb, vec3(@GAMMA@)), t.a); }
// ApplyMotionVectors (particle_117.flowed): the places the two frames are read at.
void flow(inout vec2 now, inout vec2 next) {
    vec2 tiles = u_grid.xy;
    vec2 step1 = (texture(u_motion, now).xy * 2.0 - 1.0) * vec2(1.0, -1.0) * u_motion_by / tiles;
    vec2 step2 = (texture(u_motion, next).xy * 2.0 - 1.0) * vec2(1.0, -1.0) * u_motion_by / tiles;
    vec2 low1 = floor(now * tiles) / tiles, high1 = ceil(now * tiles) / tiles;
    vec2 low2 = floor(next * tiles) / tiles, high2 = ceil(next * tiles) / tiles;
    now = clamp(now - step1 * v_next.z, low1, high1);
    next = clamp(next + step2 * (1.0 - v_next.z), low2, high2);
}
vec4 texel(sampler2D tex, vec2 at) { return linear(textureGrad(tex, at, dFdx(v_uv), dFdy(v_uv))); }
vec4 frames(sampler2D tex, vec2 now, vec2 next) {
    return mix(texel(tex, now), texel(tex, next), v_next.z);
}
// functions_light.fxh GetPointLightAttenuation (particle_lamps_117.attenuation).
float reaches(float range, float radius, float away) {
    float r2 = radius * radius, d2 = away * away;
    return 2.0 / (r2 + d2 + away * sqrt(d2 + r2)) * clamp(1.0 - d2 / (range * range), 0.0, 1.0);
}
vec3 rotate(vec4 q, vec3 v) {
    vec3 t = 2.0 * cross(q.xyz, v);
    return v + q.w * t + cross(q.xyz, t);
}
// particle_117.six_way_factor; D3D view space has z into the screen.
float six_way(vec3 to_light, vec3 rtbk, vec3 lbtf) {
    vec3 d = mat3(u_view) * to_light;
    d.z = -d.z;
    if (length(d) < 0.1) return 0.0;
    d = normalize(d).xzy;
    d = normalize(rotate(vec4(-v_quat.xyz, v_quat.w), d)).xzy;
    vec3 w = vec3(d.x >= 0.0 ? rtbk.x : lbtf.x, d.y >= 0.0 ? rtbk.y : lbtf.y,
                  d.z >= 0.0 ? rtbk.z : lbtf.z);
    return dot(d * d, w);
}
void main() {
    // SampleMovieTexture: the two frames mix in premultiplied alpha.
    vec2 now = v_uv, next = v_next.xy;
    if ((u_maps & 8) != 0) flow(now, next);
    vec4 t1 = texel(u_tex, now);
    vec4 tex = t1;
    if (v_next.z > 0.0) {
        vec4 t2 = texel(u_tex, next);
        tex = mix(vec4(t1.rgb * t1.a, t1.a), vec4(t2.rgb * t2.a, t2.a), v_next.z);
        if (tex.a > 0.0) tex.rgb /= tex.a;
    }
    // Ramps are indexed by the stored (gamma) channels: FastLinearToGamma.
    vec3 stored = pow(tex.rgb, vec3(1.0 / @GAMMA@));
    vec4 glow = vec4(0.0);
    if ((u_maps & 2) != 0) {
        glow = linear(textureLod(u_emissive_ramp, vec2(stored.g, 0.5), @RAMP_LOD@));
        glow.a *= clamp((glow.a - @FLOOR@) / (1.0 - @FLOOR@), 0.0, 1.0) * u_emissive_intensity;
    }
    if ((u_maps & 1) != 0)
        tex.rgb = linear(textureLod(u_albedo_ramp, vec2(stored.r, 0.5), @RAMP_LOD@)).rgb;
    vec4 c = v_color * tex;
    if (c.a < 0.002) discard;
    c.a *= soft_edge();
    vec3 light = vec3(u_night_glow);
    if (u_additive == 0) {
        float sunny = sun_left();
        vec3 ambient = vec3(1.0), diffuse = vec3(sunny);
        if (u_lit == 1) {
            ambient = u_ambient;
            diffuse = u_diffuse * sunny;
            if ((u_maps & 4) != 0) {
                vec3 rtbk = frames(u_rtbk, now, next).rgb, lbtf = frames(u_lbtf, now, next).rgb;
                diffuse *= six_way(u_sun, rtbk, lbtf);
                ambient *= dot(rtbk, vec3(1.0)) + dot(lbtf, vec3(1.0));
                for (int i = 0; i < u_lamp_count; ++i) {
                    vec3 way = u_lamp_place[i].xyz - v_world;
                    float away = max(length(way), 1e-6);
                    diffuse += u_lamp_colour[i].rgb
                             * reaches(u_lamp_place[i].w, u_lamp_colour[i].w, away)
                             * six_way(way / away, rtbk, lbtf);
                }
            } else {
                diffuse *= pow(abs(dot(sprite_normal(now, next), u_sun) * 0.5 + 0.5), 2.5);
            }
        }
        if (u_occlude == 1) diffuse *= clamp(1.0 - v_occlusion, 0.0, 1.0);
        light = ambient * @AMBIENT117@ + diffuse * @DIFFUSE117@;
    }
    frag = vec4((c.rgb * light + glow.rgb * glow.a) * u_unexposed, c.a);
    cover = vec4(0.0, 0.0, 0.0, c.a);
}
#else
// functions_particle.fxh SampleMovieTexture reads a flipbook's first level only.
vec4 picture(vec2 at) {
    return u_movie != 0 ? textureLod(u_tex, at, 0.0) : texture(u_tex, at);
}
void main() {
    // SampleMovieTexture: a flipbook mixes this frame and the next by the
    // particle's fractional frame.
    vec4 tex = picture(v_uv);
    if (v_next.z > 0.0) tex = mix(tex, picture(v_next.xy), v_next.z);
    tex.rgb = pow(tex.rgb, vec3(2.2));   // functions.fxh GammaToLinear
    vec4 c = v_color * tex;
    // particle.fx: large areas of a particle texture have alpha 0.
    if (c.a < 0.002) discard;
    c.a *= soft_edge();
    // Additive sprites have no ambient / diffuse split (particle.fx).
    vec3 light = vec3(@UNLIT@);
    if (u_additive == 0) {
        vec3 ambient = vec3(1.0), diffuse = vec3(1.0);
        if (u_lit == 1) {
            // Modified nDotL: sprites facing away from the sun look less flat.
            float ndl = pow(clamp(dot(sprite_normal(v_uv, v_next.xy), u_sun) * 0.5 + 0.5, 0.0, 1.0), 2.5);
            ambient = u_ambient;
            diffuse = mix(vec3(1.0), u_diffuse, 0.4) * ndl;
        }
        diffuse *= sun_left();
        if (u_occlude == 1) diffuse *= clamp(1.0 - v_occlusion, 0.0, 1.0);
        light = ambient * @AMBIENT@ + diffuse * @DIFFUSE@;
    }
    frag = vec4(c.rgb * light * u_night_left, c.a);
    cover = vec4(0.0, 0.0, 0.0, c.a);
}
#endif
""".replace("@SOFT@", SOFT_GLSL).replace(
    "@BUMP@", gl_particle_normal.FRAGMENT).replace(
    "@SUN_UNIFORMS@", gl_sun_shadow.UNIFORM_GLSL).replace(
    "@CLOUDS@", gl_cloud_shadow_1800.GLSL).replace(
    "@DUST_SHADE@", gl_dust_shade.GLSL).replace(
    "@SUN_SHADOW@", gl_sun_shadow.GLSL).replace(
    "@LAMPS@", str(particle_lamps_117.MOST)).replace(
    "@UNLIT@", repr(particle_playback.UNLIT_BRIGHTNESS)).replace(
    "@AMBIENT@", repr(particle_playback.AMBIENT_FACTOR)).replace(
    "@DIFFUSE@", repr(particle_playback.DIFFUSE_FACTOR)).replace(
    "@AMBIENT117@", repr(particle_117.AMBIENT_FACTOR)).replace(
    "@DIFFUSE117@", repr(particle_117.DIFFUSE_FACTOR)).replace(
    "@GAMMA@", repr(particle_117.GAMMA)).replace(
    "@RAMP_LOD@", repr(particle_117.RAMP_LOD)).replace(
    "@FLOOR@", repr(particle_117.EMISSIVE_FLOOR))

# Per game: the defines a program is compiled with.
GAME_DEFINES = {
    "1800": f"#define MIN_ALPHA {particle_playback.MIN_ALPHA!r}\n",
    "117": f"#define GAME_117 1\n#define MIN_ALPHA {particle_117.MIN_ALPHA!r}\n",
}
# Texture units: colour, ticks, then the 117 maps.
MAP_UNITS = {"albedo": 2, "emissive": 3, "rtbk": 4, "lbtf": 5, "motion": 45,
             particle_normal.ROLE: gl_particle_normal.UNIT}
SUN_MAP_UNIT = 37   # gl_viewer.LAMP_ATLAS_UNIT: a shadow map too, drawn with before the particles
BEHIND_UNIT = 44    # the scene's depth: a slot that no scene material uses
RAMP_ROLES = ("albedo", "emissive")
MAP_UNIFORMS = {"albedo": "u_albedo_ramp", "emissive": "u_emissive_ramp",
                "rtbk": "u_rtbk", "lbtf": "u_lbtf", "motion": "u_motion",
                particle_normal.ROLE: "u_normal_map"}


def game_source(source, game):
    """*source* with *game*'s defines after its #version line."""
    head, _, body = source.lstrip("\n").partition("\n")
    return f"{head}\n{GAME_DEFINES[str(game)]}{body}"


UNIFORMS = ("u_proj", "u_view", "u_tex", "u_additive", "u_lit", "u_ambient", "u_diffuse",
            "u_sun", "u_model", "u_size", "u_edge_fade", "u_aligned", "u_offset", "u_right", "u_up", "u_facing",
            "u_ticks", "u_frame", "u_count", "u_tint", "u_boost", "u_crop", "u_movie", "u_fps",
            "u_grid", "u_texel", "u_time", "u_occlude", "u_center", "u_extents",
            "u_albedo_ramp", "u_emissive_ramp", "u_rtbk", "u_lbtf", "u_maps",
            "u_emissive_intensity", "u_night_glow", "u_unexposed", "u_night_left",
            "u_wind", "u_pull", "u_eye", "u_behind", "u_behind_step", "u_soft",
            "u_soft_edge", "u_from_depth",
            "u_motion", "u_motion_by", "u_lamp_count", "u_lamp_place", "u_lamp_colour",
            "u_shadowed", "u_shadow_influence", "u_frame_seconds", *moved_air.UNIFORMS,
            *gl_particle_trail.UNIFORMS, *gl_particle_normal.UNIFORMS,
            *gl_sun_shadow.UNIFORMS, *gl_cloud_shadow_1800.UNIFORMS, *gl_dust_shade.UNIFORMS)


def adds_colour(emitter):
    """False for one that only bends what is behind it: gl_refraction draws those."""
    materials = emitter.effect.materials
    return not all(materials[k].bends_scene for k in emitter.textures)


class ParticlePass:
    """Owns the sprite programs (one per game), the particle textures and,
    per effect, its baked ticks (a data texture) and per-material particle
    buffers."""

    def __init__(self, renderer):
        self.renderer = renderer
        self.gl = renderer.gl
        self.program = None       # the current game's
        self.loc = {}
        self.programs = {}        # game -> (program, uniform locations)
        self.rows = gl_particle_rows.RowTable(self.gl)
        self.steps = particle_steps.Keeper()
        self._bound = {}          # what this pass bound last: texture slot -> texture, or a buffer
        self.vao = ctypes.c_uint()
        self.textures = {}
        self.ticks = {}           # id(Rdp) -> data texture (0: too big, skipped)
        self.particles = {}       # (id(Rdp), material) -> (buffer, particle count)
        self.sheets = {}
        self.effects = None
        self.failed = set()       # games whose program did not build
        self.last_counts = None
        self.blown = True         # the air of blasts carries it off (moved_air)
        self.dust_shade = None    # gl_dust_shade.DustShade that shades what is drawn
        self.shadow = None        # particle_shadow.Rules of the effects' game
        self.found = None         # particle_scene.Rules of the effects' game
        self.lamp_radius = None   # particle_lamps_117.radius_share
        import gl_particle_lines     # it builds on this module
        self.lines = gl_particle_lines.LineDrawer(self)
        self.trails = None        # particle_trail.Trails of the effects
        self.places = gl_particle_trail.PlaceTextures(self.gl)

    def _ensure_program(self, game="1800"):
        """Make *game*'s program current; False when it cannot build."""
        game = str(game) if str(game) in GAME_DEFINES else "1800"
        if game in self.failed:
            return False
        if game not in self.programs and not self._build(game):
            return False
        self.program, self.loc = self.programs[game]
        return True

    def _build(self, game):
        from gl_viewer import GLUnavailable
        gl = self.gl
        try:
            program = self.renderer._build_program(
                *(gl_particle_rows.source(game_source(text, game))
                  for text in (VERTEX_SHADER, FRAGMENT_SHADER)),
                label=f"particles {game}")
        except GLUnavailable:
            # _build_program logged the driver's message; the scene still
            # draws, without particles.
            self.failed.add(game)
            return False
        gl_particle_rows.RowTable.attach(gl, program)
        self.programs[game] = (program, {
            name: gl.glGetUniformLocation(program, name.encode("ascii")) for name in UNIFORMS})
        return True

    def set_effects(self, effects):
        """A new model's EffectSet (or None): drop the old textures."""
        gl = self.gl
        for tex in list(self.textures.values()) + [t for t in self.ticks.values() if t]:
            gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(tex)))
        for buffer, _count in self.particles.values():
            gl.glDeleteBuffers(1, ctypes.byref(ctypes.c_uint(buffer)))
        self.textures, self.ticks, self.particles = {}, {}, {}
        # Flipbook frames are the engine's integer width // height of the
        # shipped sheet; decode_image records that size before downscaling.
        self.sheets = {key: tuple(getattr(image, "anno_source", None) or image.size)
                       for key, image in (getattr(effects, "images", None) or {}).items()}
        self.effects = effects
        self.steps = particle_steps.Keeper()
        self.last_counts = None
        self.found = self.lamp_radius = self.trails = self.shadow = None
        self.lines.forget()
        self.places.forget()

    def scene(self, wind=None, lamps=(), seconds=0.0, view=None):
        """What stands around the effects in this frame (particle_scene.Scene):
        *wind* ``((x, z), strength)`` in the viewer's space, *lamps* the shining
        ones and *view* the camera's matrix."""
        game = str(getattr(self.effects, "game", "1800"))
        if self.found is None:
            self.found = particle_scene.rules(game)
            self.shadow = particle_shadow.rules(game)
            if game == particle_lamps_117.GAME:
                self.lamp_radius = particle_lamps_117.radius_share()
        light = None
        if game == particle_lamps_117.GAME and lamps and self.lamp_radius is not None:
            light = particle_lamps_117.Shining(lamps, seconds, self.lamp_radius)
        return particle_scene.Scene(self.found, wind, light,
                                    particle_scene.camera_place(view) if view else None)

    def _texture(self, key, point=False):
        """*key*'s GL texture; *point*: 117 ramps (cPointClampSampler)."""
        tex = self.textures.get(key)
        if tex is None:
            self._bound.clear()
            self.gl.glActiveTexture(GL_TEXTURE0)
            tex = self.renderer._upload_texture(self.effects.images[key])
            gl = self.gl
            # Atlas crops and flipbook frames must not bleed across the edge.
            gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE)
            gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE)
            if point:
                gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER,
                                   GL_NEAREST_MIPMAP_NEAREST)
                gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST)
            self.textures[key] = tex
        return tex

    def has_effects(self):
        """True when the loaded model has emitters to draw."""
        return bool(self.effects and self.effects.emitters)

    def draw(self, proj, view, elapsed, hdr, light=None, log=None, bones=None,
             night=False, eye=None, ground=0.0, carry=None, thins=None, scene=None,
             context=None, layer=None):
        """Draw every running emitter *elapsed* viewer seconds in into the
        HDR target *hdr* (gl_hdr.HdrTarget); returns the number of quads.
        *light*: ``{"ambient", "diffuse", "sun_dir"}`` that lit effects take
        (None: the unlit 1.7). *bones* is the package's current bone
        palette, which joint-hung emitters follow; *night* picks between
        effects of the day and of the night; *eye* sizes the objects they
        belong to (unit_scale); *ground*, *carry*, *thins*, *scene* and *context*: see
        frame_draws. *layer*: a gl_thin_layer.ThinLayer for those that fit into it. Restores
        the main program's state."""
        effects = self.effects
        if (not effects or not effects.emitters
                or not self._ensure_program(getattr(effects, "game", "1800"))):
            return 0
        camera = particle_playback.camera_axes(view)
        draws = self.uploaded(
            [batch for batch in self.steps.draws(
                [one for one in effects.emitters if adds_colour(one)], effects.emitters, elapsed,
                camera, self.sheets, bones=bones, night=night,
                eye=eye, ground=ground, carry=carry, thins=thins, scene=scene,
                trails=self.emitter_trails(), context=context)
             if not batch.refractive and (not batch.line or self._streams(batch, log))], log)
        counts = (len(draws), sum(count for *_rest, count in draws))
        started_or_stopped = (self.last_counts is None
                              or bool(self.last_counts[1]) != bool(counts[1]))
        if log is not None and started_or_stopped:
            log("particles drawing", batches=counts[0], particles=counts[1],
                emitters=len(effects.emitters), seconds=round(elapsed, 2))
        self.last_counts = counts
        if not draws:
            return 0
        behind = self.behind(draws, hdr, scene)
        thin = [draw for draw in draws if gl_thin_layer.fits(draw[0])] if layer else []
        if thin and layer.ready(hdr, behind, proj):
            draws = [draw for draw in draws if not gl_thin_layer.fits(draw[0])]
        else:
            thin = []
        if draws:
            self._draw_batches(draws, proj, view, camera, hdr, light, behind)
        if thin:
            self._draw_batches(thin, proj, view, camera, layer, light, behind, layer.smaller)
        return counts[1]

    def emitter_trails(self):
        """Where the emitters were that leave their particles behind; None when
        every effect is bound to its emitter."""
        if self.trails is None and not all(
                e.record.get("bound", True) for e in self.effects.emitters):
            game = str(getattr(self.effects, "game", "1800"))
            self.trails = particle_trail.Trails(particle_lines.exe_numbers(game)[2])
        return self.trails

    def _streams(self, batch, log):
        """Whether *batch*'s streams can be drawn: a trail needs an emitter that
        leaves it behind."""
        return bool(self.lines.ready(batch.game, log)) and (
            batch.line == particle_lines.MARCHING or batch.trail is not None)

    @staticmethod
    def behind(draws, hdr, scene):
        """The scene's depth when one of *draws* fades out in front of it, else 0.
        Copied once in a frame: before a grid is drawn into the depth."""
        if scene is None or not any(batch.soft for batch, *_rest in draws):
            return 0
        if scene.depth is None:
            scene.depth = hdr.copy_depth()
        return scene.depth

    def prepare(self, emitters, log=None):
        """Bring what *emitters* need to the graphics card before they are first
        drawn: one of them at each step, for one step in each frame. The caller
        hands the state back (restore_scene_state)."""
        for emitter in emitters:
            self._ticks(emitter.effect, log)
            for material, key in emitter.textures.items():
                self._particles(emitter.effect, material)
                self._texture(key)
            yield
            if emitter.effect.has_lines:
                self.lines.ready(emitter.game, log)
                yield
            for maps in (getattr(emitter, "maps", None) or {}).values():
                for role, key in maps.items():
                    if key is not None:
                        self._texture(key, point=role in RAMP_ROLES)
            yield

    def uploaded(self, batches, log):
        """``(batch, tick texture, particle buffer, particle count)`` of the
        *batches* that have something to draw."""
        draws = []
        for batch in batches:
            ticks = self._ticks(batch.effect, log)
            buffer, count = self._particles(batch.effect, batch.material_index)
            if ticks and count:
                draws.append((batch, ticks, buffer, count))
        return draws

    def _ticks(self, effect, log):
        """*effect*'s baked ticks as an RGBA32F data texture (0: too big)."""
        key = id(effect)
        tex = self.ticks.get(key)
        if tex is not None:
            return tex
        gl = self.gl
        texels = effect.tick_texels()
        count = len(texels) // 4
        rows = max((count + TICK_ROW - 1) // TICK_ROW, 1)
        if rows > MAX_TICK_ROWS:
            if log is not None:
                log("effect skipped", reason="baked ticks exceed the data texture",
                    ticks=count // TICK_TEXELS, rows=rows)
            self.ticks[key] = 0
            return 0
        data = array("f", texels)
        data.extend([0.0] * (rows * TICK_ROW * 4 - len(data)))
        value = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(value))
        # Not slot 1: mid-scene it holds the frame's shadow map.
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glBindTexture(GL_TEXTURE_2D, value.value)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST)
        gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA32F, TICK_ROW, rows, 0, GL_RGBA, GL_FLOAT,
                        ctypes.c_void_p(data.buffer_info()[0]))
        self.ticks[key] = value.value
        return value.value

    def _particles(self, effect, material):
        """A static buffer of *material*'s particle records and their count."""
        key = (id(effect), material)
        found = self.particles.get(key)
        if found is not None:
            return found
        data = array("f")
        for p, (start, life, span, first, lerp) in enumerate(effect.particle_table()):
            if effect.particle_materials[p] == material:
                data.extend((start, life, span, first, lerp, p))
        count = len(data) // PARTICLE_FLOATS
        buffer = ctypes.c_uint()
        if count:
            gl = self.gl
            gl.glGenBuffers(1, ctypes.byref(buffer))
            gl.glBindBuffer(GL_ARRAY_BUFFER, buffer.value)
            gl.glBufferData(GL_ARRAY_BUFFER, len(data) * 4,
                            ctypes.c_void_p(data.buffer_info()[0]), GL_STATIC_DRAW)
        self.particles[key] = (buffer.value, count)
        return self.particles[key]

    def _draw_batches(self, draws, proj, view, camera, hdr, light, behind=0, step=1):
        gl = self.gl
        self.bind_vertex_array()
        gl.glEnable(GL_BLEND)
        gl.glDisable(GL_CULL_FACE)
        gl.glDepthMask(GL_FALSE)
        begun, current, adds = set(), None, None
        shaded = self.shadow is not None and any(batch.shadowed for batch, *_rest in draws)
        self.rows.fill([batch for batch, *_rest in draws], light, bool(behind), shaded)
        for number, (batch, ticks, buffer, count) in enumerate(draws):
            program, loc = (self.lines.programs[batch.game][:2] if batch.line
                            else (self.program, self.loc))
            if program != current:
                gl.glUseProgram(program)
                current = program
            if program not in begun:
                begun.add(program)
                self._frame_uniforms(loc, proj, view, camera, light, behind, step)
                if shaded:
                    self.renderer.bind_particle_shadow(loc, SUN_MAP_UNIT, self.shadow)
                    gl.glUniform1f(loc["u_shadow_influence"], self.shadow.influence)
            self.rows.use(number)
            self.places.bind(batch)
            self._batch_maps(batch)
            if batch.additive == adds:
                pass
            elif batch.additive:
                # Glow adds light: its own attachment, tone mapped on top.
                hdr.draw_to_glow()
                # Its alpha is the scene's water mark (gl_hdr): left as it is.
                gl.glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE, GL_ZERO, GL_ONE)
            else:
                hdr.draw_covering()
                gl.glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA,
                                       GL_ONE, GL_ONE_MINUS_SRC_ALPHA)
            adds = batch.additive
            if batch.line:
                self.lines.draw(batch, ticks, buffer, count, 1)
            else:
                self.draw_quads(batch, ticks, buffer, count, 0, 1)
        hdr.draw_to_scene()
        gl.glActiveTexture(GL_TEXTURE0)
        self.restore_scene_state()

    def _frame_uniforms(self, loc, proj, view, camera, light, behind, step):
        """What one program (current) needs once in a frame."""
        gl = self.gl
        self.camera_uniforms(loc, proj, view, camera, behind, step)
        gl.glUniform1i(loc["u_tex"], 0)
        gl.glUniform1i(loc["u_ticks"], 1)
        # A shadow map may not share the slot of a picture, also when unused.
        gl.glUniform1i(loc["u_shadow_map"], SUN_MAP_UNIT)
        for role, unit in MAP_UNITS.items():
            gl.glUniform1i(loc[MAP_UNIFORMS[role]], unit)
        gl.glUniform1f(loc["u_night_glow"], float((light or {}).get(
            "night_glow", particle_117.NIGHT_GLOW_BRIGHTNESS)))
        ambient, diffuse, sun = ((light["ambient"], light["diffuse"], light["sun_dir"])
                                 if light else ((1.0,) * 3, (1.0,) * 3, (0.0, 1.0, 0.0)))
        gl.glUniform3f(loc["u_ambient"], *ambient)
        gl.glUniform3f(loc["u_diffuse"], *diffuse)
        gl.glUniform3f(loc["u_sun"], *sun)
        if self.dust_shade is not None:
            self.dust_shade.bind(loc)

    def camera_uniforms(self, loc, proj, view, camera, behind=0, step=1):
        """*behind*: the scene's depth texture, for soft edges (0: none); *step*: how many of
        its pixels, across, one that is drawn covers (gl_thin_layer)."""
        gl = self.gl
        gl.glUniform1i(loc["u_behind"], BEHIND_UNIT)
        gl.glActiveTexture(GL_TEXTURE0 + BEHIND_UNIT)
        gl.glBindTexture(GL_TEXTURE_2D, behind)
        gl.glActiveTexture(GL_TEXTURE0)
        if behind:
            gl.glUniform2f(loc["u_soft_edge"], self.found.soft_share, self.found.soft_most)
            gl.glUniform1f(loc["u_behind_step"], float(step))
            gl.glUniform4f(loc["u_from_depth"], proj[10], proj[14], proj[11], proj[15])
        gl.glUniform3f(loc["u_eye"], *particle_scene.camera_place(view))
        gl.glUniformMatrix4fv(loc["u_proj"], 1, GL_FALSE, (ctypes.c_float * 16)(*proj))
        gl.glUniformMatrix4fv(loc["u_view"], 1, GL_FALSE, (ctypes.c_float * 16)(*view))
        right, up = camera["right"], camera["up"]
        gl.glUniform3f(loc["u_right"], *right)
        gl.glUniform3f(loc["u_up"], *up)
        gl.glUniform3f(loc["u_facing"], *particle_playback.camera_facing(right, up))
        gl.glUniform1i(loc["u_places"], gl_particle_trail.UNIT)
        # That of a blast in a Show effect.
        air = session_winds.air() if self.blown else moved_air.STILL
        gl.glUniform1i(loc["u_wave_count"], len(air.under_way))
        if air.under_way:
            waves = [value for wave in air.under_way for value in wave]
            gl.glUniform4fv(loc["u_waves"], len(waves) // 4,
                            (ctypes.c_float * len(waves))(*waves))
            gl.glUniform1f(loc["u_wave_size"], air.size)

    def bind_vertex_array(self):
        """Bind the per-particle vertex layout, made on first use."""
        self._bound.clear()         # others drew since
        gl = self.gl
        if self.vao.value:
            gl.glBindVertexArray(self.vao)
            return
        gl.glGenVertexArrays(1, ctypes.byref(self.vao))
        gl.glBindVertexArray(self.vao)
        for index in (0, 1):
            gl.glEnableVertexAttribArray(index)
            gl.glVertexAttribDivisor(index, 1)   # one record per particle

    def draw_quads(self, batch, ticks, buffer, count, sprite_unit, tick_unit):
        """Draw *batch*'s particles with its texture and ticks in these slots."""
        self.bind_particles(batch, ticks, buffer, sprite_unit, tick_unit)
        self.gl.glDrawArraysInstanced(GL_TRIANGLES, 0, 6, count)

    def bind_particles(self, batch, ticks, buffer, sprite_unit, tick_unit):
        """Bind what a draw of *batch* reads: particle records, ticks, picture."""
        gl = self.gl
        if self._bound.get("buffer") != buffer:
            gl.glBindBuffer(GL_ARRAY_BUFFER, buffer)
            gl.glVertexAttribPointer(0, 4, GL_FLOAT, GL_FALSE, STRIDE, ctypes.c_void_p(0))
            gl.glVertexAttribPointer(1, 2, GL_FLOAT, GL_FALSE, STRIDE, ctypes.c_void_p(16))
            self._bound["buffer"] = buffer
        self._bind(tick_unit, ticks)
        self._bind(sprite_unit, self._texture(batch.texture_key))

    def _bind(self, unit, texture):
        """Bind *texture* to the slot *unit*; False when it is there already, as most are:
        effects that are drawn one after another share their pictures."""
        if self._bound.get(unit) == texture:
            return False
        self.gl.glActiveTexture(GL_TEXTURE0 + unit)
        self.gl.glBindTexture(GL_TEXTURE_2D, texture)
        self._bound[unit] = texture
        return True

    def restore_scene_state(self):
        """Hand blending, depth, program and vertex layout back to the scene."""
        gl = self.gl
        renderer = self.renderer
        gl.glDepthMask(GL_TRUE)
        gl.glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA)
        gl.glDisable(GL_BLEND)
        gl.glUseProgram(renderer.program)
        gl.glBindVertexArray(renderer.vao)
        gl.glBindBuffer(GL_ARRAY_BUFFER, renderer.vbo)

    def _batch_maps(self, batch):
        """Bind a batch's normal map and Anno 117's ramps and light maps (particle_117)."""
        gl = self.gl
        if batch.game != "117":
            if particle_normal.ROLE in batch.maps:
                self._bind(gl_particle_normal.UNIT, self._texture(batch.maps[particle_normal.ROLE]))
            return
        for role, key in batch.maps.items():
            bound = self._bind(MAP_UNITS[role], self._texture(key, point=role in RAMP_ROLES))
            if role == "motion" and bound:      # cLinearWrapSampler
                gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_REPEAT)
                gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_REPEAT)
