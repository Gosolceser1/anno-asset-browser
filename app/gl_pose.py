"""Poses a package's skeletons on the graphics card, into the bone texture.

After Anno 117's animation.fx: every bone samples two keys per clip, blends
the clips and climbs its parent chain. One pixel is one column of one bone's
matrix, laid out as ``bone()`` of the skinned vertex shaders reads it.
Clip, chain and share rules: rdm_skin.SkinRig; the tables: pose_tables.
"""
from __future__ import annotations

import ctypes
from array import array

GL_TEXTURE_2D = 0x0DE1
GL_TEXTURE0 = 0x84C0
GL_TEXTURE_MIN_FILTER = 0x2801
GL_TEXTURE_MAG_FILTER = 0x2800
GL_NEAREST = 0x2600
GL_RGBA = 0x1908
GL_RGBA_INTEGER = 0x8D99
GL_RGBA32F = 0x8814
GL_RGBA32I = 0x8D82
GL_FLOAT = 0x1406
GL_INT = 0x1404
GL_FRAMEBUFFER = 0x8D40
GL_FRAMEBUFFER_BINDING = 0x8CA6
GL_COLOR_ATTACHMENT0 = 0x8CE0
GL_FRAMEBUFFER_COMPLETE = 0x8CD5
GL_VIEWPORT = 0x0BA2
GL_DEPTH_TEST = 0x0B71
GL_BLEND = 0x0BE2
GL_CULL_FACE = 0x0B44
GL_FRONT_AND_BACK = 0x0408
GL_FILL = 0x1B02
GL_TRIANGLES = 0x0004
GL_MAX_TEXTURE_SIZE = 0x0D33

MAX_ERRORS = 16                 # a lost context reports errors for ever
TABLE_WIDTH = 2048              # texels a row of every table
FIXED_TABLES = ("keys", "tracks", "joints", "tree", "slots")
# Texture unit of each table. Not 1: it keeps the frame's shadow map.
UNITS = {"keys": 0, "tracks": 2, "joints": 3, "tree": 4, "slots": 5, "frame": 6}

VERTEX_SHADER = """#version 330 core
void main() {
    vec2 corner = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
    gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}
"""

FRAGMENT_SHADER = """#version 330 core
uniform sampler2D u_keys;
uniform isampler2D u_tracks;
uniform sampler2D u_joints;
uniform isampler2D u_tree;
uniform isampler2D u_slots;
uniform sampler2D u_frame;
uniform int u_bones;
uniform int u_parts_at;         // the first part's texel in u_frame
uniform int u_following;        // from a step's texel to that of the next one; 0: no steps
uniform float u_seconds;        // the moment between the two (pose_steps)
out vec4 o_column;

const int BAKED = 1;
const int REST = 2;
const int HUNG = -2;
float passed = 0.0;             // how far this figure is on the way to its next step

ivec2 at(int texel) { return ivec2(texel % @WIDTH@, texel / @WIDTH@); }
mat4 matrix(sampler2D table, int texel) {
    return mat4(texelFetch(table, at(texel), 0), texelFetch(table, at(texel + 1), 0),
                texelFetch(table, at(texel + 2), 0), texelFetch(table, at(texel + 3), 0));
}

// rdm_animation.sample_track; the keys already lie in one hemisphere
void sample_track(ivec2 track, float seconds, out vec4 turn, out vec3 move) {
    int low = 0, high = track.y - 1, last = track.y - 1;
    while (low < high) {
        int middle = (low + high + 1) / 2;
        if (texelFetch(u_keys, at((track.x + middle) * 2 + 1), 0).w <= seconds) low = middle;
        else high = middle - 1;
    }
    // Before or at the first key it holds that one, also when more share its time.
    if (seconds <= texelFetch(u_keys, at(track.x * 2 + 1), 0).w) low = 0;
    int previous = min(low, max(last - 1, 0));
    int next = min(previous + 1, last);
    vec4 a = texelFetch(u_keys, at((track.x + previous) * 2 + 1), 0);
    vec4 b = texelFetch(u_keys, at((track.x + next) * 2 + 1), 0);
    float span = b.w - a.w;
    float f = span <= 0.0 ? 0.0 : clamp((seconds - a.w) / span, 0.0, 1.0);
    move = a.xyz + (b.xyz - a.xyz) * f;
    vec4 p = texelFetch(u_keys, at((track.x + previous) * 2), 0) * vec4(1.0, 1.0, 1.0, -1.0);
    vec4 q = texelFetch(u_keys, at((track.x + next) * 2), 0) * vec4(1.0, 1.0, 1.0, -1.0);
    turn = p + (q - p) * f;
    float size = length(turn);
    turn = size <= 0.0 ? vec4(0.0, 0.0, 0.0, 1.0) : turn / size;
}

mat4 placed(vec4 q, vec3 move) {
    float size = length(q);
    if (size <= 1e-8) q = vec4(0.0, 0.0, 0.0, 1.0);
    else q /= size;
    vec3 s = q.xyz * q.xyz;
    float xy = q.x * q.y, xz = q.x * q.z, yz = q.y * q.z;
    vec3 w = q.w * q.xyz;
    return mat4(1.0 - 2.0 * (s.y + s.z), 2.0 * (xy + w.z), 2.0 * (xz - w.y), 0.0,
                2.0 * (xy - w.z), 1.0 - 2.0 * (s.x + s.z), 2.0 * (yz + w.x), 0.0,
                2.0 * (xz + w.y), 2.0 * (yz - w.x), 1.0 - 2.0 * (s.x + s.y), 0.0,
                move, 1.0);
}

// A placement and, in passed, the share of its step that is over.
mat4 stand(int place) {
    mat4 here = matrix(u_frame, place * 4);
    passed = u_following == 0 ? 0.0 : clamp((u_seconds - here[1].w) * here[2].w, 0.0, 1.0);
    if (passed > 0.0) here += (matrix(u_frame, u_following + place * 4) - here) * passed;
    here[1].w = here[2].w = 0.0;
    return here;
}

vec4 layer_at(int texel) {
    vec4 layer = texelFetch(u_frame, at(texel), 0);
    if (passed > 0.0)
        layer.yz += (texelFetch(u_frame, at(texel + u_following), 0).yz - layer.yz) * passed;
    return layer;
}

// The joint's own transform; false when the clip does not name it.
bool local_pose(ivec3 play, int skeleton, int joint, out mat4 pose) {
    pose = mat4(1.0);
    if (play.z == REST) {
        pose = matrix(u_joints, (skeleton + joint) * 8);
        return true;
    }
    vec4 layer = layer_at(play.x);
    ivec2 track = texelFetch(u_tracks, at(int(layer.x) + joint), 0).xy;
    if (track.y == 0) return false;
    vec4 turn;
    vec3 move;
    sample_track(track, layer.y, turn, move);
    if (play.y > 1) {           // SkinRig._mix
        float total = layer.z;
        vec4 turned = turn * layer.z;
        vec3 moved = move * layer.z;
        for (int other = 1; other < play.y; other++) {
            layer = layer_at(play.x + other);
            track = texelFetch(u_tracks, at(int(layer.x) + joint), 0).xy;
            if (track.y == 0) continue;
            vec4 q;
            vec3 m;
            sample_track(track, layer.y, q, m);
            turned += q * (dot(turn, q) < 0.0 ? -layer.z : layer.z);
            moved += m * layer.z;
            total += layer.z;
        }
        if (total > 0.0) {
            turn = turned;
            move = moved / total;
        }
    }
    pose = placed(turn, move);
    return true;
}

mat4 skin_matrix(ivec4 slot) {
    ivec3 play = ivec3(texelFetch(u_frame, at(u_parts_at + slot.x), 0).xyz);
    mat4 world, above;
    bool named = local_pose(play, slot.z, slot.y, world);
    if (play.z == BAKED && !named) return mat4(1.0);
    int joint = slot.y;
    while (true) {
        int parent = texelFetch(u_tree, at(slot.z + joint), 0).x;
        if (parent < 0) break;
        named = local_pose(play, slot.z, parent, above);
        if (play.z == BAKED && !named) break;       // posed as a root
        world = above * world;
        // The baked table is filled in joint order: a later parent has only
        // its own transform by then.
        if (play.z == BAKED && parent > joint) break;
        joint = parent;
    }
    return world * matrix(u_joints, (slot.z + slot.y) * 8 + 4);
}

void main() {
    ivec2 pixel = ivec2(gl_FragCoord.xy);
    int bone = pixel.y * 256 + pixel.x / 4;
    if (bone >= u_bones) discard;
    ivec4 slot = texelFetch(u_slots, at(bone), 0);
    mat4 place = stand(slot.w);
    float faded = place[0].w;     // GLMeshRenderer.set_bones
    place[0].w = 0.0;
    if (slot.x >= 0) place = place * skin_matrix(slot);
    else if (slot.x == HUNG) {      // its place is what comes behind the bone it hangs on
        ivec4 host = texelFetch(u_slots, at(slot.y), 0);
        mat4 bone = stand(host.w);
        bone[0].w = 0.0;
        place = bone * skin_matrix(host) * place;
    }
    place[0].w = faded;
    o_column = place[pixel.x % 4];
}
""".replace("@WIDTH@", str(TABLE_WIDTH))


class PosePass:
    """Draws ``pose_tables`` frames into the renderer's bone texture."""

    def __init__(self, renderer):
        self.renderer = renderer
        self.gl = renderer.gl
        self.program = 0
        self.textures = {}              # table -> (texture, rows)
        self.frame_buffer = ctypes.c_uint()
        self.shown = (None, 0)          # the tables on the card and their version

    def draw(self, tables, frame):
        """Pose *frame*; raises RuntimeError when the driver cannot."""
        gl = self.gl
        if not self.program:
            self._build()
        gl.glActiveTexture(GL_TEXTURE0)
        fresh = self.shown[0] is not tables or self.shown[1] != tables.version
        if fresh:
            self._drain_errors()        # an older one is not ours
            for name in FIXED_TABLES:
                self._upload(name, getattr(tables, name))
        self._upload("frame", frame.texels)
        bones = len(tables.skin)
        width, rows = self.renderer.palette_size(bones)
        palette = self.renderer.palette_texture(width, rows)
        bound, view = ctypes.c_int(), (ctypes.c_int * 4)()
        gl.glGetIntegerv(GL_FRAMEBUFFER_BINDING, ctypes.byref(bound))
        gl.glGetIntegerv(GL_VIEWPORT, view)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self.frame_buffer.value)
        try:
            gl.glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D,
                                      palette, 0)
            if gl.glCheckFramebufferStatus(GL_FRAMEBUFFER) != GL_FRAMEBUFFER_COMPLETE:
                raise RuntimeError("the bone texture cannot be drawn into")
            gl.glUseProgram(self.program)
            for name, unit in UNITS.items():
                gl.glActiveTexture(GL_TEXTURE0 + unit)
                gl.glBindTexture(GL_TEXTURE_2D, self.textures[name][0])
                gl.glUniform1i(self.loc["u_" + name], unit)
            gl.glUniform1i(self.loc["u_bones"], bones)
            gl.glUniform1i(self.loc["u_parts_at"], tables.places * 4)
            gl.glUniform1i(self.loc["u_following"], frame.following)
            gl.glUniform1f(self.loc["u_seconds"], frame.seconds)
            for state in (GL_DEPTH_TEST, GL_BLEND, GL_CULL_FACE):
                gl.glDisable(state)
            gl.glPolygonMode(GL_FRONT_AND_BACK, GL_FILL)
            gl.glViewport(0, 0, width, rows)
            gl.glBindVertexArray(self.renderer._post_vao)
            gl.glDrawArrays(GL_TRIANGLES, 0, 3)
            if fresh:
                error = self._drain_errors()
                if error:
                    raise RuntimeError(f"the pose tables were refused (GL error {error:#x})")
                self.shown = (tables, tables.version)
        finally:
            # The shadow and water depth passes draw the bound mesh.
            gl.glBindVertexArray(self.renderer.vao)
            gl.glActiveTexture(GL_TEXTURE0)
            gl.glBindFramebuffer(GL_FRAMEBUFFER, bound.value)
            gl.glViewport(*view)
            gl.glEnable(GL_DEPTH_TEST)
        return bones

    def destroy(self):
        gl = self.gl
        if self.program:
            gl.glDeleteProgram(self.program)
            self.program = 0
        if self.frame_buffer.value:
            gl.glDeleteFramebuffers(1, ctypes.byref(self.frame_buffer))
            self.frame_buffer = ctypes.c_uint()
        for texture, _rows in self.textures.values():
            gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(texture)))
        self.textures = {}
        self.shown = (None, 0)

    def _build(self):
        gl = self.gl
        self.program = self.renderer._build_program(VERTEX_SHADER, FRAGMENT_SHADER, "poses")
        self.loc = {name: gl.glGetUniformLocation(self.program, name.encode("ascii"))
                    for name in (*("u_" + table for table in UNITS), "u_bones", "u_parts_at",
                                 "u_following", "u_seconds")}
        gl.glGenFramebuffers(1, ctypes.byref(self.frame_buffer))
        limit = ctypes.c_int()
        gl.glGetIntegerv(GL_MAX_TEXTURE_SIZE, ctypes.byref(limit))
        self.row_limit = limit.value

    def _drain_errors(self):
        """The first pending GL error, 0 without one; forgets them all."""
        first = 0
        for _error in range(MAX_ERRORS):
            error = self.gl.glGetError()
            if not error:
                break
            first = first or error
        return first

    def _upload(self, name, values):
        """Put *values* (four per texel) into the table's texture."""
        gl = self.gl
        rows = max((len(values) // 4 + TABLE_WIDTH - 1) // TABLE_WIDTH, 1)
        if rows > self.row_limit:
            raise RuntimeError(f"the {name} table needs {rows} rows")
        padded = values + array(values.typecode, bytes(
            (rows * TABLE_WIDTH * 4 - len(values)) * values.itemsize))
        texture, had = self.textures.get(name, (0, 0))
        if not texture:
            made = ctypes.c_uint()
            gl.glGenTextures(1, ctypes.byref(made))
            texture = made.value
        gl.glBindTexture(GL_TEXTURE_2D, texture)
        whole = values.typecode == "i"
        layout, kind = (GL_RGBA_INTEGER, GL_INT) if whole else (GL_RGBA, GL_FLOAT)
        data = ctypes.c_void_p(padded.buffer_info()[0])
        if had == rows:
            gl.glTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, TABLE_WIDTH, rows, layout, kind, data)
        else:
            gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA32I if whole else GL_RGBA32F,
                            TABLE_WIDTH, rows, 0, layout, kind, data)
            for number in (GL_TEXTURE_MIN_FILTER, GL_TEXTURE_MAG_FILTER):
                gl.glTexParameteri(GL_TEXTURE_2D, number, GL_NEAREST)
        self.textures[name] = (texture, rows)
