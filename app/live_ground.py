"""How each part of an open package follows the ground while it is moved.

On flat ground every height is ``y0 + g * share``: *g* is the ground's height,
*share* 1 for what stands on the ground, 0 for what keeps the object's height
and the material's own weight for vertices that follow it (terrain_adapt). The
package carries the shares, the vertex programs add ``g * share``, and nothing
is put together again. People who walk between the ground and a floor are the
exception (``Shares.exact``): their paths are planned anew.
"""
from __future__ import annotations

import ctypes
from array import array
from dataclasses import dataclass, field

import model_triangles
import shader_sources
import shards
import terrain_adapt

EXTRA = "groundShare"           # node extra and light / effect field
KEEPS_HEIGHT = (0.0, 1.0)       # (the part's share, the share of the ground it adapts to)
OFFSET_UNIFORM = "u_ground_offset"
LOCATION = 9                    # shared with the bones' shift, see GLSL
CORNER_FLOATS = 3               # of the attribute: bones' shift, ground share, piece
PIECES_UNIFORM, MOVES_UNIFORM = "u_pieces_apart", "u_piece_moves"     # gl_exploded
SLICE_UNIFORM, HOLE_UNIFORM, BURN_UNIFORM = "u_slice", "u_hole", "u_burn"       # gl_slice
LOOSE_UNIFORM = "u_loose"
SCAN_UNIFORM, SCAN_WAY_UNIFORM, SCAN_LOOK_UNIFORM = "u_scan", "u_scan_way", "u_scan_look"  # hologram
FLOOR_UNIFORM = "u_floor"       # gl_slice: the ground that a building sinks into
UNIFORMS = (OFFSET_UNIFORM, PIECES_UNIFORM, MOVES_UNIFORM, SLICE_UNIFORM, HOLE_UNIFORM,
            BURN_UNIFORM, LOOSE_UNIFORM, SCAN_UNIFORM, SCAN_WAY_UNIFORM, SCAN_LOOK_UNIFORM,
            FLOOR_UNIFORM)
PIECES_PER_ROW = 512            # of the texture of the exploded view's moves
STORY_CLIPS = (4, 5)            # gl_ClipDistance; lamp_shadow_glsl_117 has the first four
SLICE_CLIP, FLOOR_CLIP = 6, 7   # and those of gl_slice

GLSL = """
// The instance's bones (shared_geometry), ground share, piece of the exploded view.
layout(location = 9) in vec4 a_shifts;     // w: the place of the copy (model_places)
uniform float u_ground_offset;          // how far the ground was moved since the package was made
uniform int u_pieces_apart;             // the exploded view is open (gl_exploded)
uniform sampler2D u_piece_moves;
out vec3 v_apart;                       // how far it took this corner
flat out int v_piece;                   // from 1; 0: no piece (the grid and other lines)
flat out float v_ghost;                 // the share of the piece that is not drawn
flat out ivec4 v_cell;                  // of a broken piece: see shards.GLSL
flat out int v_cells;
out vec3 v_in_cells;
uniform vec4 u_slice;                   // what stays of the picture: xyz * point + w >= 0
uniform vec4 u_floor;                   // y: 1 where what has moved is not drawn under the height x
out float gl_ClipDistance[8];           // 4, 5: the story of a wall that is cut; 6: the slice; 7: u_floor
vec4 g_turned = vec4(0.0, 0.0, 0.0, 1.0);        // how the piece is turned (tumbling)
vec3 turned_apart(vec3 way) {           // a normal, once on_ground knows the piece
    return way + 2.0 * cross(g_turned.xyz, cross(g_turned.xyz, way) + g_turned.w * way);
}
vec3 on_ground(vec3 position) {
    v_apart = vec3(0.0);
    v_piece = 0;
    v_ghost = 0.0;
    v_cell = ivec4(0);
    v_cells = 0;
    v_in_cells = vec3(0.0);
    bool stays = false;
    gl_ClipDistance[4] = gl_ClipDistance[5] = 1.0;
    if (u_pieces_apart != 0) {
        int piece = int(a_shifts.z + 0.5);
        ivec2 at = ivec2(2 * (piece %% %d), piece / %d);
        vec4 move = texelFetch(u_piece_moves, at, 0);
        vec4 story = texelFetch(u_piece_moves, at + ivec2(1, 0), 0);    // lowest, highest, piece, turn
        v_apart = move.xyz;
        v_ghost = move.w;
        v_piece = int(story.z + 0.5);
        gl_ClipDistance[4] = position.y - story.x;
        gl_ClipDistance[5] = story.y - position.y;
        stays = story.w < 0.0;              // the ground itself: u_floor does not cut it
        if (abs(story.w) > 0.5) {
            int turn = int(abs(story.w) + 0.5);
            ivec2 row = ivec2(2 * (turn %% %d), turn / %d);
            g_turned = texelFetch(u_piece_moves, row, 0);
            vec4 pivot = texelFetch(u_piece_moves, row + ivec2(1, 0), 0);
            vec3 arm = position - pivot.xyz;
            v_apart += turned_apart(arm) - arm;
            if (pivot.w > 0.5) {                // broken: which chunk is drawn, of what grid
                int chunk = int(pivot.w + 0.5) %% %d, grid = int(pivot.w + 0.5) / %d;
                row = ivec2(2 * (grid %% %d), grid / %d);
                vec4 low = texelFetch(u_piece_moves, row, 0);
                vec4 wide = texelFetch(u_piece_moves, row + ivec2(1, 0), 0);
                ivec3 count = (ivec3(wide.w + 0.5) >> ivec3(0, 4, 8)) & 15;
                v_cell = ivec4(chunk + 1, int(low.w + 0.5), count.xy);
                v_cells = count.x * count.y * count.z;
                v_in_cells = (position - low.xyz) / wide.xyz;
            }
        }
    }
    vec3 at = position + vec3(0.0, u_ground_offset * a_shifts.y, 0.0) + v_apart;
    gl_ClipDistance[6] = dot(u_slice, vec4(at, 1.0));
    gl_ClipDistance[7] = u_floor.y > 0.0 && !stays && v_apart != vec3(0.0) ? at.y - u_floor.x : 1.0;
    return at;
}
""" % (*(PIECES_PER_ROW,) * 4, shards.CELLS, shards.CELLS, *(PIECES_PER_ROW,) * 2)

# For the fragment programs: a faded piece gets the same few samples of every
# pixel, so it looks like thin glass. Without edge smoothing a pixel has one
# sample, and the piece shows through a fine, even pattern of dots.
GHOST_EXTENSION = "#extension GL_ARB_sample_shading : enable\n"     # after #version
GHOST_GLSL = """
flat in int v_piece;
flat in float v_ghost;
""" + shards.GLSL + """
bool ghosted() {
    if (other_chunk()) return true;
#if defined(GL_ARB_sample_shading)
    gl_SampleMask[0] = ~0;
    if (v_ghost > 0.0 && gl_NumSamples > 1) {
        int shown = int((1.0 - v_ghost) * float(gl_NumSamples) + 0.5);
        gl_SampleMask[0] = (1 << shown) - 1;
        return shown == 0;
    }
#endif
    return v_ghost > fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
}
"""


@dataclass
class Shares:
    """What the package walk finds out about its parts and the ground."""
    height: float = 0.0
    own: set = field(default_factory=set)       # placements that keep the object's height
    of: dict = field(default_factory=dict)      # placement -> (share, share of its ground)
    exact: bool = True                          # False: some people need new paths
    limits: dict = field(default_factory=dict)  # the game's own (ground_control.limits_of)

    def note(self, placement, terrain, follows):
        self.of[placement] = (terrain.share_of(follows), terrain.moves)

    def hang(self, placement, chain):
        """A placement on a joint goes where the joint's model goes; *chain*:
        the links above it, outer first (package_glb.apply_package_rig)."""
        host = next((link["host"] for link in reversed(chain) if link["kind"] == "bone"), None)
        if host in self.of and placement in self.of:
            self.of[placement] = (self.of[host][0], self.of[placement][1])

    def mark(self, records):
        """Give the lights or effects on joints the share of their host."""
        for record in records:
            placement = (record.get("joint") or {}).get("placement")
            if placement in self.of:
                record[EXTRA] = self.of[placement][0]

    def extras(self, placement):
        """The node extras of a placement."""
        shares = self.of.get(placement, KEEPS_HEIGHT)
        return {} if shares == KEEPS_HEIGHT else {EXTRA: list(shares)}


def vertex_shares(shares, mode, colours):
    """The share of each vertex of a part with *shares*: one number when it is
    the same for all, else a list. *mode*: its material's terrain_adapt mode,
    *colours*: red, green, blue and alpha of each vertex in turn, 0..255, or None."""
    own, ground = shares
    words = mode.split()
    if not words or own == ground:
        return own
    if terrain_adapt.WEIGHTED not in words and terrain_adapt.PIVOTS not in words:
        return ground
    if colours is None:
        return own
    weights = terrain_adapt.vertex_weights(colours, mode, shader_sources.current_game())
    return [own + weight * (ground - own) for weight in weights]


def moved(records, offset):
    """*records* (lights, effects) at their places over ground moved by *offset*."""
    if not offset:
        return records
    return [_moved(record, offset) if record.get(EXTRA) else record for record in records]


def _moved(record, offset):
    x, y, z = record["pos"]
    copy = {**record, "pos": [x, y + offset * record[EXTRA], z]}
    copy.setdefault("_gate_key", id(record))
    return copy


def corner_buffer(model, order, ranges):
    """``(0, share)`` of the corners in *ranges* (first, last triangle), as the
    vertex buffer has them: by material in *order*. None when nothing moves."""
    shares = getattr(model, "corner_grounds", None)
    if not shares or not any(shares):
        return None
    per_material = {material: array("f") for material in order}
    for start, stop in ranges:
        for material, first, last in model_triangles.between(model, start, stop):
            per_material[material].extend(shares[first * 3:last * 3])
    flat = array("f")
    for material in order:
        flat.extend(per_material[material])
    pairs = array("f", bytes(8 * len(flat)))
    pairs[1::2] = flat
    return pairs


class ShareBuffer:
    """The per-corner shares of one renderer's vertex array."""

    def __init__(self):
        self._vbo = 0
        self._floats = 2
        self.used = False

    def upload(self, gl, data, array_buffer, usage, float_type, floats=2):
        """Give the bound vertex array *data* (``corner_buffer``: 2 *floats* a
        corner; gl_exploded.Numbers.corners: 3)."""
        self.used, self._floats = data is not None, floats
        gl.glVertexAttrib4f(LOCATION, 0.0, 0.0, 0.0, 0.0)
        gl.glVertexAttribDivisor(LOCATION, 0)
        if not self.used:
            gl.glDisableVertexAttribArray(LOCATION)
            return
        if not self._vbo:
            handle = ctypes.c_uint()
            gl.glGenBuffers(1, ctypes.byref(handle))
            self._vbo = handle.value
        gl.glBindBuffer(array_buffer, self._vbo)
        gl.glBufferData(array_buffer, len(data) * data.itemsize,
                        ctypes.c_void_p(data.buffer_info()[0]), usage)
        self.bind(gl, array_buffer, float_type)

    def bind(self, gl, array_buffer, float_type):
        """Read this buffer again after a block drawn in copies."""
        gl.glVertexAttribDivisor(LOCATION, 0)
        if not self.used:
            gl.glDisableVertexAttribArray(LOCATION)
            return
        gl.glBindBuffer(array_buffer, self._vbo)
        gl.glEnableVertexAttribArray(LOCATION)
        gl.glVertexAttribPointer(LOCATION, self._floats, float_type, 0, 4 * self._floats,
                                 ctypes.c_void_p(0))
