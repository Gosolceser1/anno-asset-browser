"""Broken pieces that fly apart in Anno 117 (model_vat2.fx, ShaderID 20).

The mesh holds the unbroken pieces. Each corner names its column in two shipped
pictures (second UV set) and carries the pivot of its piece (vertex colour). A
row of the pictures is one key frame: where the pieces are, how they are turned.

PROVEN: the motion is functions_vat2.fxh, rigid type, ported whole. Its time is
the file's own millisecond counter (Anno117.exe, analysed: 0x1424b2fc0 packs
node +0x40, 0x1424c9290 adds the frame's milliseconds). DisableEffects stops the
counter and a looped sequence with RestartEffects rewinds it; no shipped sequence
that shows such pieces does either, so it runs on the viewer's clock.
Anno 1800 ships neither the shader nor the switch.
"""
from __future__ import annotations

import math
import struct

import debug_tools

GAME = "117"
SHADER_IDS = (20,)              # model_vat2.fx
MODE = 7                        # a_wind1.y of these corners; plants use 1 to 6
PIVOT, SECOND_UV = "_ANNO_PIVOT", "_ANNO_UV2"      # GLB attributes, previews only
RIGID = 1                       # VTX_ANIMATION_TEXTURES_TYPE
_NOT_PORTED = ("VTX_ANIM_DOUBLE_TEX", "VTX_ANIM_PAD_POW_2", "VTX_ANIM_SKIP_FIRST_FRAME",
               "VTX_ANIM_RANDOM_ANIMATION_OFFSET")   # 0 in every rigid material shipped
_EVEN = 1e-3                    # share by which a placement may miss right angles
MOST_FRAMED = 2000              # triangles the camera is framed on

# DDS: "DDS " + 124 bytes; the FourCC field holds the number 113, D3DFMT_A16B16G16R16F.
_DDS_HEAD, _DDS_FORMAT, _HALF_FLOATS, _TEXEL = 128, 84, 113, 8


def record(field):
    """A material's flying pieces, or None. *field* reads a material field with
    its shipped default."""
    if field("VTX_ANIMATION_TEXTURES_ENABLED").strip() != "1":
        return None
    try:
        kind = int(field("VTX_ANIMATION_TEXTURES_TYPE"))
        numbers = {key: float(field(name)) for key, name in (
            ("posMin", "cVtxAnimPosMin"), ("posMax", "cVtxAnimPosMax"),
            ("pivMin", "cVtxAnimPivMin"), ("pivMax", "cVtxAnimPivMax"),
            ("frames", "cVtxAnimNumFrames"), ("speed", "cVtxAnimSpeed"))}
        axis = int(field("VTX_ANIM_AXIS_MODE"))
    except ValueError:
        return _left_still("a number of the movement is missing")
    unknown = [name for name in _NOT_PORTED if field(name).strip() == "1"]
    if kind != RIGID or unknown:
        return _left_still("not a kind that is drawn", type=kind, switches=unknown)
    pictures = [field(name).strip() for name in ("cVtxAnimPosTex", "cVtxAnimRotTex")]
    if (not all(pictures) or not all(map(math.isfinite, numbers.values()))
            or numbers["frames"] < 1.0 or numbers["speed"] <= 0.0):
        return _left_still("its pictures or numbers cannot be used", pictures=pictures)

    def on(name):
        return field(name).strip() == "1"

    return {**numbers, "axis": axis, "flipZ": on("VTX_ANIM_FLIP_Z"),
            "flipV": on("VTX_ANIM_FLIP_UV2_Y"), "looped": on("VTX_ANIM_LOOPED"),
            "smooth": on("VTX_ANIM_INTERPOLATE_KEY_FRAMES"),
            "position": pictures[0], "rotation": pictures[1]}


def drawn(game, material):
    """The flying pieces of a CFG material as the game draws them, or None."""
    if str(game) != GAME or material.get("shader") not in SHADER_IDS:
        return None
    return material.get("vertex_animation")


def _left_still(reason, **fields):
    debug_tools.log("materials", f"broken pieces stay still: {reason}", level="WARN",
                    code="NF-VERTEX-ANIMATION", **fields)
    return None


def picture(dds):
    """``(width, height, bytes)`` of a movement picture (four half floats a
    texel, no smaller levels), or None for any other file."""
    if (len(dds) < _DDS_HEAD or dds[:4] != b"DDS "
            or struct.unpack_from("<I", dds, _DDS_FORMAT)[0] != _HALF_FLOATS):
        return None
    height, width = struct.unpack_from("<II", dds, 12)
    pixels = dds[_DDS_HEAD:_DDS_HEAD + width * height * _TEXEL]
    return (width, height, pixels) if pixels and len(pixels) == width * height * _TEXEL else None


def seconds(piece):
    """How long the movement of a material takes."""
    return 1.0 / piece["speed"]


# --------------------------------------------------------------- the corners

def placement(matrix):
    """``(quaternion, scales, translation)`` of a column-major placement, or
    None for a sheared one. A mirrored one gets a negative x scale."""
    columns = [matrix[at:at + 3] for at in (0, 4, 8)]
    scales = [math.sqrt(sum(value * value for value in column)) for column in columns]
    if min(scales) <= 0.0:
        return None
    x, y, z = ([value / scale for value in column] for column, scale in zip(columns, scales))
    if any(abs(sum(a * b for a, b in zip(*pair))) > _EVEN for pair in ((x, y), (y, z), (x, z))):
        return None
    cross = (y[1] * z[2] - y[2] * z[1], y[2] * z[0] - y[0] * z[2], y[0] * z[1] - y[1] * z[0])
    if sum(a * b for a, b in zip(x, cross)) < 0.0:
        x, scales[0] = [-value for value in x], -scales[0]
    # Of the four ways to read a quaternion, the one with the largest divisor.
    trace = (x[0] + y[1] + z[2], x[0] - y[1] - z[2], y[1] - x[0] - z[2], z[2] - x[0] - y[1])
    best = trace.index(max(trace))
    root = math.sqrt(1.0 + trace[best]) * 2.0
    turn = {
        0: lambda: ((y[2] - z[1]) / root, (z[0] - x[2]) / root, (x[1] - y[0]) / root, root / 4),
        1: lambda: (root / 4, (x[1] + y[0]) / root, (z[0] + x[2]) / root, (y[2] - z[1]) / root),
        2: lambda: ((x[1] + y[0]) / root, root / 4, (y[2] + z[1]) / root, (z[0] - x[2]) / root),
        3: lambda: ((z[0] + x[2]) / root, (y[2] + z[1]) / root, root / 4, (x[1] - y[0]) / root),
    }[best]()
    return turn, tuple(scales), tuple(matrix[12:15])


def drawn_matrix(piece, matrix):
    """*matrix* with VTX_ANIM_FLIP_Z: the shader turns the finished corner's z
    around (and culls the other side), so the stored mesh is the mirror image."""
    if not piece["flipZ"]:
        return matrix
    return [*matrix[:8], *(-value for value in matrix[8:12]), *matrix[12:]]


def note_triangles(model, *, piece, triangle_start, corners, pivots, columns, matrix):
    """Record what the vertex program needs of one primitive's corners, in the
    buffer that plants use for their wind (no material is both)."""
    placed = placement(matrix)
    if placed is None:
        _left_still("the placement is sheared")
        return
    turn, scales, at = placed
    table = model.__dict__.setdefault("plant_wind", {})
    model.piece_seconds = max(getattr(model, "piece_seconds", 0.0), seconds(piece))
    for slot in range(0, len(corners) - 2, 3):
        floats = []
        for vertex in corners[slot:slot + 3]:
            u, v = columns[vertex]
            pivot = pivots[vertex]
            floats += (*turn, u, float(MODE), 1.0 - v if piece["flipV"] else v, pivot[0],
                       *at, pivot[1], *scales, pivot[2])
        table[triangle_start + slot // 3] = tuple(floats)


def _axis_signs(axis):
    """FixCoordinateSystem (functions_vat2.fxh): what the axis mode turns around
    of a vector, and of a quaternion's xyz."""
    return {0: ((-1.0, 1.0, -1.0), (-1.0, 1.0, -1.0)),
            1: ((-1.0, 1.0, 1.0), (1.0, -1.0, -1.0))}.get(axis, ((1.0,) * 3, (1.0,) * 3))


def _turned(q, v):
    x, y, z, w = q
    tx = y * v[2] - z * v[1] + w * v[0]
    ty = z * v[0] - x * v[2] + w * v[1]
    tz = x * v[1] - y * v[0] + w * v[2]
    return (v[0] + 2.0 * (y * tz - z * ty), v[1] + 2.0 * (z * tx - x * tz),
            v[2] + 2.0 * (x * ty - y * tx))


def moved(point, floats, piece, pictures, now):
    """Where a corner is *now* seconds into the movement: the vertex program's
    place on the processor, on whole key frames. *floats*: the corner's sixteen;
    *pictures*: the position and the rotation picture (``picture``)."""
    turn, (u, _mode, v, px), (x, y, z, py), (sx, sy, sz, pz) = (
        floats[at:at + 4] for at in range(0, 16, 4))
    signs, turns = _axis_signs(piece["axis"])
    frames = piece["frames"]
    at = now * piece["speed"]
    at = at % 1.0 if piece["looped"] else min(at, 1.0 - 1.0 / frames)
    v += math.floor(at * frames + _EVEN) / frames
    texels = []
    for width, height, pixels in pictures:
        column = min(max(int(u * width), 0), width - 1)
        row = min(max(int(v * height), 0), height - 1)
        texels.append(struct.unpack_from("<4e", pixels, (row * width + column) * _TEXEL))
    low, high = piece["pivMin"], piece["pivMax"]
    pivot = [(value * (high - low) + low) * sign for value, sign in zip((px, py, pz), signs)]
    low, high = piece["posMin"], piece["posMax"]
    place = [(value * (high - low) + low) * sign for value, sign in zip(texels[0], signs)]
    q = [value * 2.0 - 1.0 for value in texels[1]]
    q[:3] = [value * sign for value, sign in zip(q, turns)]
    back = (-turn[0], -turn[1], -turn[2], turn[3])
    own = _turned(back, (point[0] - x, point[1] - y, point[2] - z))
    own = [value / scale - middle for value, scale, middle in zip(own, (sx, sy, sz), pivot)]
    own = [(value + there) * scale
           for value, there, scale in zip(_turned(q, own), place, (sx, sy, sz))]
    return tuple(value + there for value, there in zip(_turned(turn, own), (x, y, z)))


def flights(piece, position, rotation):
    """``[(second, place, quaternion), ...]`` of each piece of the pictures (``picture``) until
    it is out of sight: from then on they all have the same place, under the ground."""
    (width, frames, places), (_width, _frames, turns) = position, rotation
    low, high = piece["posMin"], piece["posMax"]

    def texel(pixels, column, frame):
        return struct.unpack_from("<4e", pixels, (frame * width + column) * _TEXEL)
    found = []
    gone = texel(places, 0, frames - 1)
    for column in range(width):
        own = [(frame * seconds(piece) / frames,
                tuple(value * (high - low) + low for value in place[:3]),
                tuple(value * 2.0 - 1.0 for value in texel(turns, column, frame)))
               for frame in range(frames) if (place := texel(places, column, frame)) != gone]
        if len(own) > 1:
            found.append(own)
    return found


def flight_points(model, parts=(0.25, 0.5, 0.75, 1.0)):
    """Places the pieces pass, for the camera: some of their corners at the
    times *parts* of the movement. Empty without pieces."""
    if getattr(model, "piece_seconds", 0.0) <= 0.0:
        return []
    surfaces, maps = model.material_surfaces, model.material_maps
    flying = [index for index in model.plant_wind if surfaces.get(
        model.triangles[index][2], {}).get("pieces")]
    pictures, points = {}, []
    for index in flying[::max(1, len(flying) // MOST_FRAMED)]:
        corners, _uv, material = model.triangles[index]
        piece = surfaces[material]["pieces"]
        if material not in pictures:
            pictures[material] = [picture(maps[role][material].anno_dds)
                                  for role in ("piece_position", "piece_rotation")]
        floats = model.plant_wind[index]
        points += (moved(corners[0], floats[:16], piece, pictures[material], seconds(piece) * part)
                   for part in parts)
    # What falls through the ground is out of sight in the game.
    ground = min((corner[1] for index in flying for corner in model.triangles[index][0]),
                 default=0.0)
    return [point for point in points if point[1] >= ground]


# -------------------------------------------------------------- vertex program

UNIFORMS = ("u_pieces_on", "u_piece_ranges", "u_piece_frames", "u_piece_signs",
            "u_piece_turns", "u_piece_position", "u_piece_rotation", "u_piece_repeat")

# Of functions_vat2.fxh:73-257; its last step, the z flip, is in the placement
# (drawn_matrix). Needs a_wind0..3 and u_wind_time (plant_wind_1800).
GLSL = """
uniform int u_pieces_on;                // this material's pieces fly
uniform vec4 u_piece_ranges;            // position min, max; pivot min, max
uniform vec4 u_piece_frames;            // key frames, speed, looped, smooth
uniform vec3 u_piece_signs;             // FixCoordinateSystem of a vector
uniform vec3 u_piece_turns;             // the same of a quaternion's xyz
uniform sampler2D u_piece_position;     // cVtxAnimPosTex
uniform sampler2D u_piece_rotation;     // cVtxAnimRotTex
uniform float u_piece_repeat;           // seconds; 0: once
vec3 piece_turned(vec4 q, vec3 v) {
    return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v);
}
void piece_at(vec2 uv, vec3 at_origin, vec3 normal, out vec3 position, out vec3 turned) {
    vec3 place = textureLod(u_piece_position, uv, 0.0).xyz;
    place = (place * (u_piece_ranges.y - u_piece_ranges.x) + u_piece_ranges.x) * u_piece_signs;
    vec4 q = textureLod(u_piece_rotation, uv, 0.0) * 2.0 - 1.0;
    q.xyz *= u_piece_turns;
    position = piece_turned(q, at_origin) + place;
    turned = piece_turned(q, normal);
}
void fly(inout vec3 position, inout vec3 normal) {
    if (u_pieces_on == 0 || int(a_wind1.y + 0.5) != 7) return;
    vec4 back = vec4(-a_wind0.xyz, a_wind0.w);
    vec3 own = piece_turned(back, position - a_wind2.xyz) / a_wind3.xyz;
    vec3 own_normal = normalize(piece_turned(back, normal) * a_wind3.xyz);
    float frames = u_piece_frames.x;
    float one = 1.0 / frames;
    float seconds = u_piece_repeat > 0.0 ? mod(u_wind_time, u_piece_repeat) : u_wind_time;
    float now = u_piece_frames.y * seconds;
    float next = now + one;
    if (u_piece_frames.z > 0.5) {
        now = fract(now);
        next = fract(next);
    } else {
        now = min(now, 1.0 - one);
        next = min(next, 1.0 - one);
    }
    float between = u_piece_frames.w > 0.5 ? fract(now * frames) : 0.0;
    now = floor(now * frames) / frames;
    next = floor(next * frames) / frames;
    vec3 pivot = vec3(a_wind1.w, a_wind2.w, a_wind3.w);
    pivot = (pivot * (u_piece_ranges.w - u_piece_ranges.z) + u_piece_ranges.z) * u_piece_signs;
    vec2 uv = vec2(a_wind1.x, a_wind1.z);
    vec3 p0, p1, n0, n1;
    piece_at(uv + vec2(0.0, now), own - pivot, own_normal, p0, n0);
    piece_at(uv + vec2(0.0, next), own - pivot, own_normal, p1, n1);
    vec3 moved = mix(p0, p1, between);
    vec3 moved_normal = mix(n0, n1, between);
    position = piece_turned(a_wind0, moved * a_wind3.xyz) + a_wind2.xyz;
    normal = normalize(piece_turned(a_wind0, moved_normal / a_wind3.xyz));
}
"""


def bind(gl, locations, piece, textures, repeat_seconds):
    """Sets the uniforms of one material: *piece* is mesh_viewer's setting or
    None; *textures*: (unit, uniform, texture)."""
    gl.glUniform1i(locations["u_pieces_on"], int(piece is not None))
    for unit, name, texture in textures:
        gl.glActiveTexture(0x84C0 + unit)       # GL_TEXTURE0
        gl.glBindTexture(0x0DE1, texture)       # GL_TEXTURE_2D
        gl.glUniform1i(locations[name], unit)
    gl.glActiveTexture(0x84C0)
    if piece is None:
        return
    gl.glUniform4f(locations["u_piece_ranges"], piece["posMin"], piece["posMax"],
                   piece["pivMin"], piece["pivMax"])
    gl.glUniform4f(locations["u_piece_frames"], piece["frames"], piece["speed"],
                   float(piece["looped"]), float(piece["smooth"]))
    vector, turn = _axis_signs(piece["axis"])
    gl.glUniform3f(locations["u_piece_signs"], *vector)
    gl.glUniform3f(locations["u_piece_turns"], *turn)
    gl.glUniform1f(locations["u_piece_repeat"], repeat_seconds)
