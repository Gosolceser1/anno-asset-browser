"""Boxes that fall, hit each other, push, break apart and come to rest: worked out by the
graphics card, once for a whole effect, and then read like a film.

Each step the card moves every body, looks for what it has gone into (its corners and the
middles of its sides within the other one's box, and the other way round), and moves it out
again; what is left of its way is its speed. That is position based dynamics with many small
steps (Müller and others, "Detailed Rigid Body Simulation with Extended Position Based
Dynamics", 2020), all bodies at the same time. Bonds hold the chunks of a wall together until
they are bent or torn. Nothing bounces: what is heavy does not.

Lengths are shares of the scene's size, so a large building behaves like a small one; the
numbers are the viewer's own.
"""
from __future__ import annotations

import ctypes
import math
from array import array
from typing import NamedTuple

import kept_programs
from manner import PLAIN

GL_COMPUTE_SHADER, GL_LINK_STATUS, GL_COMPLETION_STATUS = 0x91B9, 0x8B82, 0x91B1
GL_SHADER_STORAGE_BUFFER, GL_DYNAMIC_COPY = 0x90D2, 0x88EA
GL_ALL_BARRIER_BITS = 0xFFFFFFFF
GL_SYNC_GPU_COMMANDS_COMPLETE = 0x9117
GL_SIGNALED = 0x911A, 0x911C    # already, and while it was waited for

MOST = 256              # bodies
FRAMES = 60             # pictures a second that are kept,
STEPS = 6               # and so many steps for each
KEYS = 20               # places a second of what still stands
GROUP = 32              # bodies of one work group
NEVER = 1.0e6           # seconds

SHADER = f"""
#version 430
layout(local_size_x = {GROUP}) in;
struct Body {{
    vec4 half_mass;     // half its sides; 1 / its mass
    vec4 speed;         // when it is let go; w: at which second
    vec4 turns;         // the same, radians a second; w: its number of a piece
    ivec4 before;       // the chunk beside it to -x, -y, -z, or -1; w: whether its bonds hold
    ivec4 after;        // and to +x, +y, +z
}};
struct State {{ vec4 place; vec4 turn; vec4 speed; vec4 spin; }};
layout(std430, binding = 0) readonly buffer Bodies {{ Body bodies[]; }};
layout(std430, binding = 1) buffer Now {{ State now[]; }};
layout(std430, binding = 2) buffer Next {{ State next[]; }};
layout(std430, binding = 3) readonly buffer Keys {{ vec4 keys[]; }};    // place, turn
layout(std430, binding = 4) writeonly buffer Film {{ vec4 film[]; }};
layout(std430, binding = 5) buffer Allowed {{ float allowed[]; }};      // they stood in each other
layout(std430, binding = 6) buffer Done {{ State done[]; }};
uniform int u_count;
uniform int u_what;         // 0: how they stand, 1: move, 2: apart again, 3: that is how it is now
uniform int u_keys;
uniform int u_frame;        // the picture to keep, or -1
uniform float u_seconds;
uniform float u_ground;
uniform float u_pull;
uniform float u_end;        // the last second: all lies still by then
uniform vec4 u_holds;       // radians and share of the thinnest side at which a bond breaks, the
                            // blow that breaks all of one; how much one rubs on another
const float H = 1.0 / float({FRAMES * STEPS});
const float PUSHES = 0.35;      // how fast at most what is in each other comes apart
const float FORGETS = 0.7;      // seconds until they may not stand in each other any more
const float RISES = 0.9;        // seconds until what stood in the ground is out of it
const float THINNER = 0.96;     // or the chunks of a wall would touch from the start
const float LEAST = 0.003;
const float FASTEST = 1.8;      // what falls from the top of a building has 1.4

vec3 turned(vec4 q, vec3 way) {{
    return way + 2.0 * cross(q.xyz, cross(q.xyz, way) + q.w * way);
}}
vec4 back(vec4 q) {{ return vec4(-q.xyz, q.w); }}
vec4 times(vec4 a, vec4 b) {{
    return vec4(a.w * b.xyz + b.w * a.xyz + cross(a.xyz, b.xyz), a.w * b.w - dot(a.xyz, b.xyz));
}}
vec3 half_of(int one) {{ return max(bodies[one].half_mass.xyz * THINNER, vec3(LEAST)); }}
bool is_free(int one) {{ return u_seconds >= bodies[one].speed.w; }}
float light(int one) {{ return is_free(one) ? bodies[one].half_mass.w : 0.0; }}
vec3 lazy(int one, vec4 q, vec3 way) {{     // 1 / its inertia times *way*
    if (!is_free(one)) return vec3(0.0);
    vec3 sides = max(bodies[one].half_mass.xyz, vec3(LEAST)), s = sides * sides;
    vec3 own = 3.0 * bodies[one].half_mass.w / vec3(s.y + s.z, s.x + s.z, s.x + s.y);
    return turned(q, own * turned(back(q), way));
}}
mat3 sides_of(vec4 q) {{
    return mat3(turned(q, vec3(1.0, 0.0, 0.0)), turned(q, vec3(0.0, 1.0, 0.0)),
                turned(q, vec3(0.0, 0.0, 1.0)));
}}
vec3 point_of(int number) {{    // the 8 corners, the middles of 6 sides and of 4 of the edges
    if (number < 8) return vec3((number & 1) * 2 - 1, (number & 2) - 1, (number & 4) / 2 - 1);
    if (number < 14) {{
        vec3 way = vec3(0.0);
        way[(number - 8) / 2] = float((number & 1) * 2 - 1);
        return way;
    }}
    return vec3(number & 1, 0, (number & 2) / 2) * 2.0 - vec3(1.0, 0.0, 1.0);
}}
void key_of(int one, float seconds, out vec3 place, out vec4 turn) {{
    float at = clamp(seconds * float({KEYS}), 0.0, float(u_keys - 1));
    int first = min(int(at), max(u_keys - 2, 0));
    int a = 2 * (first * u_count + one), b = 2 * (min(first + 1, u_keys - 1) * u_count + one);
    float share = clamp(at - float(first), 0.0, 1.0);
    place = mix(keys[a].xyz, keys[b].xyz, share);
    vec4 other = keys[b + 1];
    turn = normalize(mix(keys[a + 1], dot(keys[a + 1], other) < 0.0 ? -other : other, share));
}}
// How deep a point is in the box of *one*, and the way out of it; 0: not in it.
float within(int one, vec3 place, vec4 q, vec3 point, out vec3 out_of) {{
    vec3 at = turned(back(q), point - place), deep = half_of(one) - abs(at);
    out_of = vec3(0.0, 1.0, 0.0);
    if (min(deep.x, min(deep.y, deep.z)) <= 0.0) return 0.0;
    int axis = deep.x < deep.y ? (deep.x < deep.z ? 0 : 2) : (deep.y < deep.z ? 1 : 2);
    vec3 way = vec3(0.0);
    way[axis] = at[axis] < 0.0 ? -1.0 : 1.0;
    out_of = turned(q, way);
    return deep[axis];
}}

vec3 g_moves, g_turns, g_eased;     // the last: moved only because it was in something
float g_count;
float g_fast, g_up;     // the speed of the fastest that pushes it, and how fast one goes up
void pushed_by(int other) {{
    g_fast = max(g_fast, length(next[other].speed.xyz));
    g_up = max(g_up, next[other].speed.y);
}}
// Move *one* out of what it is so *deep* in at *point*, along the unit way *normal*.
void apart(int one, int other, vec3 point, vec3 normal, float deep) {{
    vec3 arm = point - next[one].place.xyz, its = vec3(0.0), gone;
    vec3 own_was = now[one].place.xyz + turned(now[one].turn,
        turned(back(next[one].turn), arm));
    gone = point - own_was;
    {{
        its = point - next[other].place.xyz;
        gone -= point - (now[other].place.xyz + turned(now[other].turn,
            turned(back(next[other].turn), its)));
    }}
    float along = dot(gone, normal);
    float comes = max(0.0, -along);
    deep = min(deep, comes + PUSHES * H);
    vec3 a = cross(arm, normal), b = cross(its, normal);
    float weights = light(one) + dot(a, lazy(one, next[one].turn, a));
    weights += light(other) + dot(b, lazy(other, next[other].turn, b));
    float push = deep / max(weights, 1e-6);
    vec3 slid = gone - along * normal;
    float far = length(slid);
    vec3 all = push * normal;
    if (far > 1e-9) all -= slid / far * min(far / max(weights, 1e-6), u_holds.w * push);
    g_moves += all * light(one);
    g_eased += normal * max(0.0, deep - comes) / max(weights, 1e-6) * light(one);
    g_turns += lazy(one, next[one].turn, cross(arm, all));
    g_count += 1.0;
}}

void touches(int one, int other) {{
    vec3 away = next[one].place.xyz - next[other].place.xyz;
    vec3 a = half_of(one), b = half_of(other), normal;
    float near = length(a) + length(b);
    if (dot(away, away) > near * near) return;
    // Beside each other along a side of one of the two: most pairs that are near are.
    mat3 p = sides_of(next[one].turn), q = sides_of(next[other].turn), both = transpose(p) * q;
    mat3 sizes = mat3(abs(both[0]), abs(both[1]), abs(both[2]));
    if (any(greaterThan(abs(transpose(p) * away), a + sizes * b))
        || any(greaterThan(abs(transpose(q) * away), b + transpose(sizes) * a))) return;
    float since = u_seconds - max(is_free(one) ? bodies[one].speed.w : 0.0,
                                  is_free(other) ? bodies[other].speed.w : 0.0);
    float stood = allowed[one * u_count + other] * exp(-max(since, 0.0) / FORGETS);
    if (stood < 0.02 * min(a.x, min(a.y, a.z))) stood = 0.0;
    vec3 moves = g_moves, turns = g_turns, eased = g_eased;
    g_moves = g_turns = g_eased = vec3(0.0);
    float before = g_count;
    for (int number = 0; number < 18; number++) {{
        vec3 point = next[one].place.xyz + turned(next[one].turn, point_of(number) * a);
        float deep = within(other, next[other].place.xyz, next[other].turn, point, normal) - stood;
        if (deep > 0.0) apart(one, other, point, normal, deep);
        point = next[other].place.xyz + turned(next[other].turn, point_of(number) * b);
        deep = within(one, next[one].place.xyz, next[one].turn, point, normal) - stood;
        if (deep > 0.0) apart(one, other, point, -normal, deep);
    }}
    float points = max(1.0, g_count - before);
    if (g_count > before) pushed_by(other);
    g_moves = moves + g_moves / points;
    g_turns = turns + g_turns / points;
    g_eased = eased + g_eased / points;
    g_count = before + min(1.0, g_count - before);
}}

// The ground comes last and holds whatever lies on it: *own* out of it.
bool grounded(int one, State was, inout State own, inout vec3 eased) {{
    vec3 half_a = half_of(one), moves = vec3(0.0), turns = vec3(0.0);
    // What stood in the ground, a foundation, comes up out of it and does not jump.
    float since = max(u_seconds - bodies[one].speed.w, 0.0);
    float level = u_ground - allowed[one * u_count + one] * (1.0 - smoothstep(0.0, RISES, since));
    float count = 0.0, lowest = 0.0;
    for (int number = 0; number < 8; number++) {{
        vec3 arm = turned(own.turn, point_of(number) * half_a);
        float deep = level - own.place.y - arm.y;
        if (deep <= 0.0) continue;
        vec3 a = cross(arm, vec3(0.0, 1.0, 0.0));
        float weights = light(one) + dot(a, lazy(one, own.turn, a));
        vec3 all = vec3(0.0, deep / max(weights, 1e-6), 0.0);
        vec3 slid = own.place.xyz + arm - was.place.xyz
            - turned(was.turn, point_of(number) * half_a);
        slid.y = 0.0;
        float far = length(slid);
        if (far > 1e-9) all -= slid / far * min(far / max(weights, 1e-6), u_holds.w * all.y);
        moves += all * light(one);
        turns += lazy(one, own.turn, cross(arm, all));
        count += 1.0;
    }}
    if (count == 0.0) return false;
    float fell = max(0.0, was.place.y - own.place.y);
    own.place.xyz += moves / count;
    own.turn = normalize(own.turn + 0.5 * times(vec4(turns / count, 0.0), own.turn));
    for (int number = 0; number < 8; number++)
        lowest = max(lowest, level - own.place.y - turned(own.turn, point_of(number) * half_a).y);
    own.place.y += lowest;
    eased.y += max(0.0, moves.y / count + lowest - fell);
    return true;
}}

// Hold *one* to the chunk beside it on its side *way*; False: that bond is broken.
bool holds(int one, int other, vec3 way) {{
    vec3 half_a = bodies[one].half_mass.xyz, half_b = bodies[other].half_mass.xyz;
    vec3 arm = turned(next[one].turn, way * half_a);
    vec3 gap = next[other].place.xyz - turned(next[other].turn, way * half_b)
        - next[one].place.xyz - arm;
    vec4 kink = times(next[other].turn, back(next[one].turn));
    vec3 lean = 2.0 * kink.xyz * (kink.w < 0.0 ? -1.0 : 1.0);
    float thin = max(min(half_a.x, min(half_a.y, half_a.z)), LEAST);
    if (length(lean) > u_holds.x || length(gap) > u_holds.y * thin) return false;
    float share = light(one) / max(light(one) + light(other), 1e-6);
    g_moves += gap * share;
    g_turns += 0.5 * lean * share;
    pushed_by(other);
    g_count += 1.0;
    return true;
}}

void main() {{
    int one = int(gl_GlobalInvocationID.x);
    if (one >= u_count) return;
    if (u_what == 0) {{
        vec3 a, b, normal;
        vec4 p, q;
        key_of(one, 0.0, a, p);
        now[one] = State(vec4(a, 0.0), p, vec4(0.0),
                         vec4(0.0, 0.0, 0.0, float(bodies[one].before.w)));
        next[one] = now[one];
        for (int other = 0; other < u_count; other++) {{
            float deep = 0.0;
            if (other != one) {{
                key_of(other, 0.0, b, q);
                for (int number = 0; number < 18; number++) {{
                    deep = max(deep, within(other, b, q,
                        a + turned(p, point_of(number) * half_of(one)), normal));
                    deep = max(deep, within(one, a, p,
                        b + turned(q, point_of(number) * half_of(other)), normal));
                }}
            }}
            allowed[one * u_count + other] = deep * 1.05;
        }}
        float under = 0.0;
        for (int number = 0; number < 8; number++)
            under = max(under, u_ground - a.y - turned(p, point_of(number) * half_of(one)).y);
        allowed[one * u_count + one] = under;
    }} else if (u_what == 1) {{
        State own = now[one];
        if (!is_free(one)) {{
            key_of(one, u_seconds, own.place.xyz, own.turn);
            own.speed = vec4(0.0);
            own.spin.xyz = vec3(0.0);
        }} else {{
            if (u_seconds - H < bodies[one].speed.w) {{     // let go just now
                own.speed.xyz = bodies[one].speed.xyz;
                own.spin.xyz = bodies[one].turns.xyz;
            }}
            own.speed.y -= u_pull * H;
            own.place.xyz += own.speed.xyz * H;
            own.turn = normalize(own.turn + 0.5 * H * times(vec4(own.spin.xyz, 0.0), own.turn));
        }}
        next[one] = own;
    }} else if (u_what == 2) {{
        State was = now[one], own = next[one];
        if (!is_free(one)) {{ done[one] = own; return; }}
        g_moves = g_turns = g_eased = vec3(0.0);
        g_count = 0.0;
        g_fast = length(own.speed.xyz);
        g_up = max(own.speed.y, 0.02);
        int bonds = int(own.spin.w + 0.5);
        for (int side = 0; side < 6; side++) {{
            int other = side < 3 ? bodies[one].before[side] : bodies[one].after[side - 3];
            if ((bonds & (1 << side)) == 0) continue;
            vec3 way = vec3(0.0);
            way[side % 3] = side < 3 ? -1.0 : 1.0;
            bool its = other >= 0 && (int(next[other].spin.w + 0.5) & (1 << (side + 3) % 6)) != 0;
            if (!its || !holds(one, other, way)) bonds &= ~(1 << side);
        }}
        float held = g_count;
        for (int other = 0; other < u_count; other++) if (other != one) touches(one, other);
        float split = max(1.0, 0.6 * g_count);
        own.place.xyz += g_moves / split;
        vec3 lean = g_turns / split;
        own.turn = normalize(own.turn + 0.5 * times(vec4(lean, 0.0), own.turn));
        g_eased /= split;
        bool lies = grounded(one, was, own, g_eased) || g_count > held;
        vec3 speed = (own.place.xyz - was.place.xyz - g_eased) / H;
        vec4 way = times(own.turn, back(was.turn));
        vec3 spin = 2.0 * way.xyz * (way.w < 0.0 ? -1.0 : 1.0) / H;
        spin *= 1.0 - 1.2 * H;
        float wild = length(spin);
        if (wild > 14.0) spin *= 14.0 / wild;
        if (lies) {{       // it lies on something: it comes to rest
            // Only what hardly moves is held, or a wall on its edge would stand for ever.
            float calm = clamp((length(speed) + 0.05 * length(spin)) / 0.012, 0.0, 1.0);
            speed *= mix(0.97, 0.9990, calm);
            spin *= mix(0.97, 0.9975, calm);
            float ends = 1.0 - 9.0 * H * smoothstep(u_end - 1.3, u_end - 0.2, u_seconds);
            speed *= ends;
            spin *= ends;
        }}
        // All at the same time they push too much now and then: nobody gets faster than what
        // pushes it, or a heap would throw its stones into the air.
        speed.y = min(speed.y, g_up);
        float fast = length(speed), most = min(FASTEST, g_fast);
        if (fast > most) speed *= most / fast;
        float hit = length(speed - next[one].speed.xyz);
        if (hit > u_holds.z) bonds = 0;
        // The others still read what was: it is taken over when all are done.
        done[one] = State(vec4(own.place.xyz, 0.0), own.turn,
                          vec4(speed, was.speed.w + max(0.0, hit - 2.0 * u_pull * H)),
                          vec4(spin, float(bonds)));
    }} else {{
        now[one] = done[one];
        if (u_frame >= 0) {{
            film[2 * (u_frame * u_count + one)] = vec4(done[one].place.xyz, done[one].speed.w);
            film[2 * (u_frame * u_count + one) + 1] = done[one].turn;
            now[one].speed.w = 0.0;
        }}
    }}
}}
"""


class Body(NamedTuple):
    """A box: *half* its sides, its *mass*, when it is *free* to fall, then its *speed* and
    *spin*; *beside*: the bodies it is one with to -x, -y, -z, +x, +y, +z, -1 for none; *bonds*:
    a bit for each of these that holds."""
    half: tuple
    mass: float
    free: float
    speed: tuple = (0.0, 0.0, 0.0)
    spin: tuple = (0.0, 0.0, 0.0)
    beside: tuple = (-1,) * 6
    bonds: int = 0


class Film(NamedTuple):
    """What came of it: *data* has 8 floats for each picture and body: its place, how hard it
    was hit in that picture, and its turn."""
    data: array
    count: int

    def pose(self, body, seconds):
        """``(its place, its quaternion)`` at that second, on a smooth curve (a cubic B-spline)
        through what the card kept: in slow motion one would see the corners of straight lines,
        and stones that push each other tremble a little."""
        last = len(self.data) // (8 * self.count) - 1
        at = min(max(0.0, seconds * FRAMES), last)
        first = int(at)
        t = at - first
        u, data = 1.0 - t, self.data
        shares = (u * u * u / 6.0, (3.0 * t * t * t - 6.0 * t * t + 4.0) / 6.0,
                  (3.0 * u * u * u - 6.0 * u * u + 4.0) / 6.0, t * t * t / 6.0)
        x = y = z = a = b = c = d = 0.0
        for frame, share in enumerate(shares, first - 1):
            start = 8 * (min(max(frame, 0), last) * self.count + body)
            px, py, pz, _hit, qa, qb, qc, qd = data[start:start + 8]
            x, y, z = x + share * px, y + share * py, z + share * pz
            if qa * a + qb * b + qc * c + qd * d < 0.0:
                share = -share
            a, b, c, d = a + share * qa, b + share * qb, c + share * qc, d + share * qd
        long = math.sqrt(a * a + b * b + c * c + d * d) or 1.0
        return (x, y, z), (a / long, b / long, c / long, d / long)

    def hits(self, body, least):
        """``[(second, by how much its speed changed)]`` of the pictures over *least*."""
        return [(frame / FRAMES, hard) for frame, hard in enumerate(
            self.data[8 * body + 3::8 * self.count]) if hard > least]


class Bake:
    """Works out the Film of the *bodies* on the card of *gl*, some steps at a time. *keys*: for
    each KEYS-th of a second from the start on the place and the quaternion of every body, as long
    as any still stands; *ground*: how high that is; *pull*: how fast things fall; *manner*: the
    manner.Manner that says what their bonds stand."""

    def __init__(self, gl, program, bodies, keys, ground, pull, seconds, manner=PLAIN):
        self._gl, self._program, self.count = gl, program, len(bodies)
        self._frames, self._frame = max(2, math.ceil(seconds * FRAMES) + 1), 0
        self._keys, self._ground, self._pull = len(keys) // (8 * self.count), ground, pull
        self._fence, self.film = None, None
        self._holds = manner.bends, manner.tears, manner.shatters, manner.rubs
        state = ctypes.sizeof(ctypes.c_float) * 16 * self.count
        self._size = 32 * self._frames * self.count
        self._buffers = [self._buffer(data, size) for data, size in (
            (_packed(bodies), 0), (None, state), (None, state), (keys, 0), (None, self._size),
            (None, 4 * self.count ** 2), (None, state))]
        self._where = {name: gl.glGetUniformLocation(program, name.encode("ascii")) for name in (
            "u_count", "u_what", "u_keys", "u_frame", "u_seconds", "u_ground", "u_pull", "u_end",
            "u_holds")}

    def _buffer(self, data, size):
        gl, handle = self._gl, ctypes.c_uint()
        gl.glGenBuffers(1, ctypes.byref(handle))
        gl.glBindBuffer(GL_SHADER_STORAGE_BUFFER, handle.value)
        if data is not None:
            size = len(data) * data.itemsize
        gl.glBufferData(GL_SHADER_STORAGE_BUFFER, size, None if data is None
                        else ctypes.c_void_p(data.buffer_info()[0]), GL_DYNAMIC_COPY)
        return handle.value

    def go_on(self, pictures):
        """Work out the next *pictures*; True once the ``film`` is there."""
        if self.film is not None:
            return True
        if self._frame < self._frames:
            self._work_out(min(self._frames, self._frame + pictures))
            return False
        return self._read(0)

    def finish(self):
        """All the rest now: the card is waited for."""
        while self._frame < self._frames:
            self._work_out(min(self._frames, self._frame + FRAMES))
        while self.film is None:
            self._read(1_000_000_000)
        return self.film

    def _work_out(self, until):
        gl, where = self._gl, self._where
        gl.glUseProgram(self._program)
        for binding, buffer in enumerate(self._buffers):
            gl.glBindBufferBase(GL_SHADER_STORAGE_BUFFER, binding, buffer)
        gl.glUniform1i(where["u_count"], self.count)
        gl.glUniform1i(where["u_keys"], self._keys)
        gl.glUniform1f(where["u_ground"], self._ground)
        gl.glUniform1f(where["u_pull"], self._pull)
        gl.glUniform1f(where["u_end"], (self._frames - 1) / FRAMES)
        gl.glUniform4f(where["u_holds"], *self._holds)
        groups = -(-self.count // GROUP)

        def do(what):
            gl.glUniform1i(where["u_what"], what)
            gl.glDispatchCompute(groups, 1, 1)
            gl.glMemoryBarrier(GL_ALL_BARRIER_BITS)
        if self._frame == 0:
            gl.glUniform1f(where["u_seconds"], 0.0)
            do(0)
        for frame in range(self._frame, until):
            for step in range(STEPS):
                gl.glUniform1f(where["u_seconds"], (frame + (step + 1) / STEPS - 1.0) / FRAMES)
                gl.glUniform1i(where["u_frame"], frame if step == STEPS - 1 else -1)
                do(1)
                do(2)
                do(3)
        self._frame = until
        for binding in range(len(self._buffers)):
            gl.glBindBufferBase(GL_SHADER_STORAGE_BUFFER, binding, 0)
        gl.glUseProgram(0)
        if until == self._frames:
            self._fence = gl.glFenceSync(GL_SYNC_GPU_COMMANDS_COMPLETE, 0)

    def _read(self, waits):
        gl = self._gl
        if gl.glClientWaitSync(self._fence, 1, waits) not in GL_SIGNALED:
            return False
        gl.glDeleteSync(self._fence)
        self._fence, data = None, array("f", bytes(self._size))
        gl.glBindBuffer(GL_SHADER_STORAGE_BUFFER, self._buffers[4])
        gl.glGetBufferSubData(GL_SHADER_STORAGE_BUFFER, 0, self._size,
                              ctypes.c_void_p(data.buffer_info()[0]))
        gl.glBindBuffer(GL_SHADER_STORAGE_BUFFER, 0)
        self.film = Film(data, self.count)
        self.destroy()
        return True

    def destroy(self):
        for buffer in self._buffers:
            self._gl.glDeleteBuffers(1, ctypes.byref(ctypes.c_uint(buffer)))
        self._buffers = []
        if self._fence is not None:
            self._gl.glDeleteSync(self._fence)
            self._fence = None


def _packed(bodies):
    """The Body structs of the shader."""
    data = bytearray()
    for body in bodies:
        data += array("f", (*body.half, 1.0 / body.mass, *body.speed, min(body.free, NEVER),
                            *body.spin, 0.0)).tobytes()
        data += array("i", (*body.beside[:3], body.bonds, *body.beside[3:], 0)).tobytes()
    return array("B", data)


def use_once(gl, program):
    """Work out a single stone: at its first use the driver goes through the *program* once more,
    a quarter of a second in which no picture comes. Better before the building breaks."""
    bake = Bake(gl, program, [Body((0.1, 0.1, 0.1), 1.0, 0.0)],
                array("f", [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0] * 2), 0.0, 1.0, 0.0)
    bake.go_on(1)
    bake.destroy()


def _text():
    return SHADER.strip().encode("ascii")


def begin_program(gl, log=lambda *_args, **_fields: None):
    """Have the driver make the program for a Bake beside the drawing: ``(program, shader)``, None
    where the card cannot (OpenGL 4.3). To ask for anything of it now would wait for it. The
    shader is 0 when the program was kept from another time: then it is there."""
    number = ctypes.c_uint
    for name, *kinds in (("glDispatchCompute", number, number, number),
                         ("glMemoryBarrier", number)):
        if getattr(gl, name, None) is None:
            gl._ext_optional(name, None, *kinds)
        if getattr(gl, name, None) is None:
            log("no compute shaders: pieces do not hit each other", level="WARN")
            return None
    kept = kept_programs.load(gl, _text())
    if kept:
        return kept, 0
    # Without this the driver of NVIDIA stops us at the first question, done or not.
    if getattr(gl, "glMaxShaderCompilerThreadsKHR", None) is None:
        gl._ext_optional("glMaxShaderCompilerThreadsKHR", None, number)
    if getattr(gl, "glMaxShaderCompilerThreadsKHR", None) is not None:
        gl.glMaxShaderCompilerThreadsKHR(0xFFFFFFFF)
    program, shader = gl.glCreateProgram(), gl.glCreateShader(GL_COMPUTE_SHADER)
    text = ctypes.c_char_p(_text())
    gl.glShaderSource(shader, 1, ctypes.byref(text), None)
    gl.glCompileShader(shader)
    gl.glAttachShader(program, shader)
    gl.glLinkProgram(program)
    return program, shader


def is_made(gl, begun):
    """Whether the driver is done with it; True where it does not tell."""
    done = ctypes.c_int(1)
    gl.glGetProgramiv(begun[0], GL_COMPLETION_STATUS, ctypes.byref(done))
    gl.glGetError()
    return bool(done.value)


def program_of(gl, log=lambda *_args, **_fields: None, begun=None):
    """The program for a Bake, 0 where there is none; *begun*: of ``begin_program``."""
    begun = begun or begin_program(gl, log)
    if begun is None:
        return 0
    (program, shader), status = begun, ctypes.c_int()
    if not shader:
        return program
    gl.glGetProgramiv(program, GL_LINK_STATUS, ctypes.byref(status))
    if not status.value:
        said = ctypes.create_string_buffer(2000)
        gl.glGetShaderInfoLog(shader, 2000, None, said)
        log("the driver rejects the collisions", level="WARN",
            said=said.value.decode("utf-8", "replace"))
        gl.glDeleteProgram(program)
        program = 0
    else:
        kept_programs.keep(gl, _text(), program)
    gl.glDeleteShader(shader)
    return program
