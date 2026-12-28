"""Anno 117's lamp shadows in the viewer's shaders.

``scene`` gives the scene's fragment shader the shipped lookup
(functions_lighting_base.fxh GetPointLighting and GetSpotLighting), ``caster``
gives a vertex shader of the sun's shadow the shipped bias and the projection
(0x14232ddb0): a cube face or the lamp's cone, near 1 and the lamp's reach 0.

A cone may be turned around its own direction in the picture without changing
what it shadows, so ``cone_axes`` serves both sides, whatever the game's are.
"""
from __future__ import annotations

import hlsl_glsl

FACE_ROWS = 4               # vec4 of one face, see FacesOf in _CASTER
FACES_BLOCK = "LampFaces"
MAX_FACES = 65536 // (FACE_ROWS * 16)

_CONE_AXES = """
void cone_axes(vec3 away, out vec3 x, out vec3 y) {
    float turn = away.z < 0.0 ? -1.0 : 1.0;
    float a = -1.0 / (turn + away.z), b = away.x * away.y * a;
    x = vec3(1.0 + turn * away.x * away.x * a, turn * b, -turn * away.x);
    y = vec3(b, turn + away.y * away.y * a, -away.y);
}
"""

_LOOKUP_HEAD = """
uniform sampler2DShadow u_lamp_atlas;   // cLocalShadowAtlas: 1 near the lamp, 0 at its reach
#define MUL(v, m) ((m) * (v))
#define DYNAMIC_BRANCH_HINT
#define rcp(x) (1.0 / (x))
#define GET_TEXTURE2D_SIZE(map, size) size = textureSize(map, 0)
#define SAMPLETEXTURE2D_CMP(map, how, at) texture(map, (at).xyz)
#define cLocalShadowAtlas u_lamp_atlas
"""

# What the lamp at u_lamp[at] leaves at p, or 0 where the game goes on to the
# next lamp. The game's angle also changes with the time (cTimer).
_LOOKUP = """
float lamp_shadow(vec3 p, int at) {
    vec4 tile = u_lamp[at + 3];             // Delta; the map's corner and size, 0: none
    if (tile.w <= 0.0) return 1.0;
    ShadowAtlasSlot slot = ShadowAtlasSlot(tile.yz, tile.w, 1.0);
    vec3 dir = p - u_lamp[at].xyz;
    float reach = u_lamp[at].w, turn = RandomFromPos(p), z;
    vec2 suv;
    int face = 0;
    bool cone = tile.x > 0.0;
    if (cone) {
        vec4 aim = u_lamp[at + 2];
        vec3 x, y;
        cone_axes(-aim.xyz, x, y);
        z = -dot(dir, aim.xyz);
        if (z <= 0.0) return 0.0;
        suv = vec2(dot(dir, x), dot(dir, y)) / z * aim.w / sqrt(1.0 - aim.w * aim.w);
        if (max(abs(suv.x), abs(suv.y)) > 1.0) return 0.0;
    } else {
        face = GetCubemapProjection(dir, suv, z);
    }
    float depth = ViewZToDepth(z, @NEAR@, reach);
    if (depth < 0.0 || depth > 1.0) return 0.0;
    return cone ? SampleLocalShadowAtlas(slot, face, suv, depth, @SPOT@, turn)
                : SampleLocalShadowAtlas(slot, face, suv, depth, @POINT@, turn);
}
"""

_CASTER = """
layout(std140) uniform LampFaces { vec4 u_face[%d]; };
    // lamp's place, bias factor; cone's direction, 1 / tan of half its opening;
    // map's corner and size, lamp's reach; cube face (-1: a cone)
uniform int u_face_count;
const vec3 CUBE_AXES[18] = vec3[18](%s);

vec4 lamp_projection(vec3 positionWS, vec3 normalWS) {
    int row = %d * (gl_InstanceID %% u_face_count);
    vec3 cLocalShadowLightPos = u_face[row].xyz;
    float cLocalShadowBiasFactor = u_face[row].w;
    %s
    int face = int(u_face[row + 3].x);
    vec3 x, y, away;
    if (face < 0) {
        away = u_face[row + 1].xyz;
        cone_axes(away, x, y);
    } else {
        x = CUBE_AXES[3 * face];
        y = CUBE_AXES[3 * face + 1];
        away = CUBE_AXES[3 * face + 2];
    }
    vec3 dir = positionWS - cLocalShadowLightPos;
    float z = dot(dir, away);
    vec2 suv = vec2(dot(dir, x), dot(dir, y)) * u_face[row + 1].w;
    // Nothing may be drawn into the maps beside this one.
    gl_ClipDistance[0] = z + suv.x;
    gl_ClipDistance[1] = z - suv.x;
    gl_ClipDistance[2] = z + suv.y;
    gl_ClipDistance[3] = z - suv.y;
    vec4 tile = u_face[row + 2];
    float q = %s / (%s - tile.w);           // functions_lighting_base.fxh ViewZToDepth
    return vec4((2.0 * tile.xy + tile.z - 1.0) * z + tile.z * suv,
                2.0 * q * (z - tile.w) - z, z);
}
"""

# (text of the scene shader, what the game's lamp shadows make of it)
_SCENE = (
    ("vec3 eval_anno_point_lights(", "@LOOKUP@\nvec3 eval_anno_point_lights("),
    ("        vec3 light_color = intensity * glow.rgb;",
     "        intensity *= lamp_shadow(p, at);\n"
     "        if (intensity <= 0.0) continue;\n"
     "        vec3 light_color = intensity * glow.rgb;"),
)


def lookup(rules, shaders):
    """``lamp_shadow(point, first row of the lamp in u_lamp)``."""
    offsets = "const vec4 cShadowSampleOffsets[%d] = vec4[%d](%s);\n" % (
        len(rules.samples), len(rules.samples),
        ", ".join("vec4(%r, %r, 0.0, 0.0)" % row for row in rules.samples))
    own = _LOOKUP.replace("@NEAR@", repr(rules.near))
    for name, (count, radius) in (("@POINT@", rules.point), ("@SPOT@", rules.spot)):
        own = own.replace(name, f"{radius!r}, {count}")
    return _LOOKUP_HEAD + offsets + shaders.lookup + _CONE_AXES + own


def scene(text, rules, shaders):
    """The scene's fragment shader *text* with the lamps' shadows."""
    for old, new in _SCENE:
        text = _replaced(text, old, new)
    return text.replace("@LOOKUP@", lookup(rules, shaders))


def caster(text, position, normal, rules, shaders):
    """The sun's shadow vertex shader *text* drawing into the lamps' maps:
    *position* and *normal* are its names for the corner's own."""
    axes = ", ".join("vec3(%r, %r, %r)" % axis for face in shaders.cube_axes for axis in face)
    near = repr(rules.near)
    head = hlsl_glsl.HEAD + _CONE_AXES + _CASTER % (
        FACE_ROWS * MAX_FACES, axes, FACE_ROWS, shaders.bias, near, near)
    text = _replaced(text, f"gl_Position = u_light_vp * vec4({position}, 1.0);",
                     f"gl_Position = lamp_projection({position}, {normal});")
    return _replaced(text, "void main() {", head + "void main() {")


def _replaced(text, old, new):
    if text.count(old) != 1:
        raise hlsl_glsl.NotFound(f"in the viewer's own shader: {old}")
    return text.replace(old, new)
