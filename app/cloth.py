"""The cloth simulation both games run on the CPU (sails, banners, flags).

``cloth.fx`` only reads the simulated positions from ``cClothSimVertices``, so
the motion comes from this solver, not from a vertex-shader formula. Traced in
each exe on its own; ``cloth_1800`` and ``cloth_117`` hold what is a game's own:
the numbers, how many smoothing passes run and the space of the particles.

What both do (Anno1800.exe / the analysed Anno117.exe):

* the mesh, built from the rdm (sub_141c7ea10 / 0x142309df0): the first C4b
  stream holds the per-vertex flags (0x1423099d0): ``b0 >= 128`` (or white) pins
  a vertex; rope ribbons merge to lines (0x14230bd50), twins weld (0x14a2b08c0),
  every particle has the way to its nearest pin (0x14230c670);
* the step (sub_141c850e0 / 0x14230fae0): Verlet with gravity and wind along the
  normal (sub_141c830a0 / 0x14230dc40), a tether to the nearest pin, Jacobi
  relaxation over the edges (sub_141cf0d80, sub_141c83590 / 0x14a2d7480), pins
  back to rest; a step that diverged starts over at rest;
* the wind on one cloth (sub_141d86930 / 0x1425322c0).
"""
from __future__ import annotations

import heapq
import math
from dataclasses import dataclass
from typing import NamedTuple

import cloth_refine
import cloth_solver

try:
    import debug_tools
except ImportError:  # pragma: no cover - tools import this without the app
    debug_tools = None

# Bits of a vertex's flag word, from its first colour (b0..b3 as stored).
PINNED = 1
ROPE_KEEP = 2      # b2 in 126..129: one side of a rope ribbon
ROPE_MERGE = 4     # b2 == 255, not white: the side merged onto the first
GROUP = 0x78       # b1 >> 4 at bits 3..6
GROUP_STEP = 8     # one group apart: the edge's midpoint is pinned too
TEAR = 0x7F80      # b3 at bits 7..14: the damage level that frees a pin


class Rules(NamedTuple):
    """The numbers of one game's step."""
    longest_frame: float    # seconds; a longer frame counts as this one
    reset_residual: float   # a step whose residual passes this restarts at rest
    tether_slack: float     # pulled back past this many times the path to the pin
    half: float             # of the relaxation's correction
    ease: float             # what is left of a correction ...
    ease_rate: float        # ... after 1 / this many seconds
    drift: float            # the wind's wave over a cloth: angle per second
    wave_x: float           # metres of x in one unit of that angle
    wave_z: float
    wind_scale: float       # world wind to per-frame force
    gust_pace: float
    gust_power: float
    beat_pace: float
    beat_power: float
    gust_share: float
    fade_start: float       # forces get weaker with a frame longer than ...
    fade_span: float
    faded: float            # ... down to this share


class OwnWind(NamedTuple):
    """The wind a cloth blows in by itself instead of in the weather (1800
    sub_141d86930, 117 0x1425322c0): its strength, and gusts by the same share."""
    strength: float
    pace: float
    power: float
    beat_pace: float
    beat_power: float

    def force(self, seconds):
        gust = (math.sin(self.pace * seconds) ** self.power
                * math.sin(self.beat_pace * seconds) ** self.beat_power)
        return self.strength * (1.0 + self.strength * gust)


class Felt(NamedTuple):
    """The *wind* of the session for a cloth on a piece that the exploded view moves, and what
    else it feels there (cloth_rides), in the same space and turned back with the piece: the
    *push* of a blast, as strong as a wind, the *speed* of the piece, and which way is *down*."""
    wind: tuple
    push: tuple
    speed: tuple
    down: tuple


# The viewer's: how much of its speed cloth feels as wind, and the most metres a second that a
# blow changes that in one step.
TRAILS, JERK = 1.0, 2.5


def _dbg(message, **fields):
    if debug_tools is not None:
        debug_tools.log("cloth", message, **fields)


def vertex_flags(color: tuple[int, int, int, int]) -> int:
    """Flag word of one vertex from its first C4b colour (b0, b1, b2, b3)."""
    b0, b1, b2, b3 = color
    flags = 0
    if b0 == 255 and b1 == 255 and b2 == 255:
        flags |= PINNED
    else:
        if b2 == 255:
            flags |= ROPE_MERGE
        elif 126 <= b2 <= 129:
            flags |= ROPE_KEEP
        flags |= (b1 >> 1) & GROUP
        if b0 & 0x80:
            flags |= PINNED
    return flags | (b3 << 7)


def _sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def _dist(a, b):
    d = _sub(a, b)
    return math.sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2])


def linear_rows(matrix):
    """Rows of the 3x3 placement of a column-major glTF 4x4 (v' = v @ rows)."""
    return tuple(tuple(matrix[column * 4 + row] for row in range(3)) for column in range(3))


def wind_vector(session, seconds, strength):
    """(x, y, z) wind of a weather *session* for ClothState.forces; None before a
    light document's <WindStrength> *strength* is known."""
    (x, z), blows = session.wind(seconds, strength)
    return None if blows is None else (x * blows, 0.0, z * blows)


def leaders(parts):
    """Per piece of cloth the number of the one whose simulation it shows: here
    its own (cloth_sharing_117 has the rule of 117)."""
    return list(range(len(parts)))


def _unique_edges(pairs):
    """Sorted (low, high) pairs without duplicates or self edges."""
    return sorted({(min(a, b), max(a, b)) for a, b in pairs if a != b})


def _triangle_edges(triangles):
    for a, b, c in triangles:
        yield a, b
        yield a, c
        yield b, c


class ClothMesh:
    """The simulated form of one cloth rdm, built like the game's loader.

    Rope ribbons collapse to lines, coincident vertices weld into one
    particle, unique edges become distance constraints and every particle
    tethers to its nearest pin along the edges. A mesh without colours is
    pinned everywhere and stays still.

    ``edge_limits`` (of the game's own module) splits it into the finer mesh the
    game simulates near the camera, one level per limit. The extra vertices
    follow the authored ones; ``blends`` names the two vertices each lies
    halfway between.
    """

    def __init__(self, positions, triangles, colors=None, edge_limits=()):
        count = len(positions)
        flags = ([vertex_flags(c) for c in colors] if colors is not None
                 else [PINNED] * count)
        tris = [t for t in triangles if max(t) < count]
        merge_to = self._rope_targets(positions, tris, flags)

        def target(index):
            return merge_to[index] if merge_to[index] >= 0 else index

        kept, lines = [], set()
        for t in tris:
            a, b, c = (target(i) for i in t)
            if a != b and a != c and b != c:
                kept.append((a, b, c))
            elif a == b and a != c:
                lines.add((min(a, c), max(a, c)))
            elif a != b:
                lines.add((min(a, b), max(a, b)))
        self.triangles = kept
        self._target = [target(i) for i in range(count)]
        self.lines = sorted(lines)
        first = self._weld(positions, count, target, flags)

        self.vertex_particle = [-1] * count
        self.rest = []
        particle_flags = []
        owner = []  # the vertex whose position each particle has
        for index in range(count):
            if first[index] == index:
                self.vertex_particle[index] = len(self.rest)
                self.rest.append(tuple(positions[index]))
                owner.append(index)
                particle_flags.append(flags[index])
        representative = list(self.vertex_particle)
        self.vertex_particle = [representative[first[target(i)]] for i in range(count)]
        particle = self.vertex_particle
        self.edges = _unique_edges(
            [(particle[a], particle[b]) for a, b in _triangle_edges(kept)]
            + [(particle[a], particle[b]) for a, b in self.lines])
        self.rest_len2 = [sum(d * d for d in _sub(self.rest[a], self.rest[b]))
                          for a, b in self.edges]
        self.faces = [f for f in ((particle[a], particle[b], particle[c]) for a, b, c in kept)
                      if f[0] != f[1] and f[0] != f[2] and f[1] != f[2]]
        self.pinned = [i for i, f in enumerate(particle_flags) if f & PINNED]
        self.tether_anchor, self.tether_len = self._tethers()
        self.level = len(edge_limits)
        self.rope_edges = self.lines
        self.blends = []
        self.vertex_count = count
        if edge_limits:
            self._refine(positions, flags, owner, edge_limits)

    def is_rope(self, triangle) -> bool:
        """Whether an authored *triangle* collapses to a rope line."""
        return len({self._target[v] for v in triangle}) < 3

    def pieces_of(self, triangles) -> list:
        """The finer triangles that the authored *triangles* were split into."""
        corners = self._authored_corners()
        owned = {frozenset(self._target[v] for v in t) for t in triangles}
        return [t for t in self.triangles if frozenset().union(*(corners[v] for v in t)) in owned]

    def ropes_of(self, triangles) -> list:
        """The rope edges, (vertex, vertex), the authored *triangles* became."""
        corners = self._authored_corners()
        owned = {frozenset(self._target[v] for v in t) for t in triangles if self.is_rope(t)}
        return [(a, b) for a, b in self.rope_edges if corners[a] | corners[b] in owned]

    def _authored_corners(self):
        """Per vertex: the authored vertices it lies between."""
        corners = [frozenset((v,)) for v in range(self.vertex_count - len(self.blends))]
        for a, b in self.blends:
            corners.append(corners[a] | corners[b])
        return corners

    def _refine(self, positions, flags, owner, edge_limits):
        """Replace the authored mesh by its split form."""
        particle = self.vertex_particle
        edges = _unique_edges(list(_triangle_edges(self.triangles)) + self.lines)
        marked = [(a, b) for a, b in edges
                  if abs((flags[a] & GROUP) - (flags[b] & GROUP)) == GROUP_STEP]
        pinned = set(self.pinned)
        fine = cloth_refine.RefinedCloth(
            positions, self.triangles, edges, marked,
            pinned=[index in pinned for index in particle],
            weld=[owner[index] for index in particle],
            tether_anchor=[owner[self.tether_anchor[index]] for index in particle],
            tether_len=[self.tether_len[index] for index in particle])
        for limit in edge_limits:
            fine.split(limit)
        new_index, kept = {}, []
        for vertex, target in enumerate(fine.weld):
            if target == vertex:
                new_index[vertex] = len(kept)
                kept.append(vertex)
        self.blends = fine.blends
        self.vertex_count = len(fine.positions)
        self.triangles = fine.triangles
        self.rope_edges = sorted(fine.edges) if self.lines else []
        self.vertex_particle = [new_index[target] for target in fine.weld]
        self.rest = [fine.positions[vertex] for vertex in kept]
        self.pinned = [i for i, vertex in enumerate(kept) if fine.pinned[vertex]]
        self.tether_anchor = [new_index[fine.weld[fine.tether_anchor[v]]] for v in kept]
        self.tether_len = [fine.tether_len[v] for v in kept]
        self.edges = [(new_index[a], new_index[b]) for a, b in fine.constraint_edges()]
        self.rest_len2 = [sum(d * d for d in _sub(self.rest[a], self.rest[b]))
                          for a, b in self.edges]
        corners = (tuple(self.vertex_particle[v] for v in t) for t in self.triangles)
        self.faces = [f for f in corners if len(set(f)) == 3]

    @staticmethod
    def _rope_targets(positions, tris, flags):
        """Per vertex: the ROPE_KEEP vertex it merges onto, or -1."""
        merge_to = [-1] * len(positions)
        nearest = [math.inf] * len(positions)
        for a, b in _unique_edges(_triangle_edges(tris)):
            if flags[a] & ROPE_KEEP and flags[b] & ROPE_MERGE:
                keep, merge = a, b
            elif flags[b] & ROPE_KEEP and flags[a] & ROPE_MERGE:
                keep, merge = b, a
            else:
                continue
            distance = _dist(positions[keep], positions[merge])
            if distance < nearest[merge]:
                nearest[merge] = distance
                merge_to[merge] = keep
        return merge_to

    @staticmethod
    def _weld(positions, count, target, flags):
        """Each vertex's first twin at the same position; pins spread to all."""
        def key(index):
            return tuple(v + 0.0 for v in positions[index])  # -0.0 welds to 0.0

        order = sorted((i for i in range(count) if target(i) == i),
                       key=lambda i: (key(i), i))
        first = [-1] * count
        for slot, index in enumerate(order):
            previous = order[slot - 1] if slot else None
            first[index] = (first[previous] if previous is not None
                            and key(previous) == key(index) else index)
        for index in range(count):
            twin = first[index]
            if twin < 0 or twin == index:
                continue
            if (flags[index] | flags[twin]) & PINNED:
                flags[index] |= PINNED
                flags[twin] |= PINNED
            for mask in (GROUP, TEAR):
                if flags[index] & mask:
                    flags[twin] = flags[twin] & ~mask | flags[index] & mask
                elif flags[twin] & mask:
                    flags[index] = flags[index] & ~mask | flags[twin] & mask
        return first

    def _tethers(self):
        """Nearest pin along the edges and that path length per particle."""
        count = len(self.rest)
        neighbours = [[] for _ in range(count)]
        for (a, b), length2 in zip(self.edges, self.rest_len2):
            length = math.sqrt(length2)
            neighbours[a].append((b, length))
            neighbours[b].append((a, length))
        anchor = list(range(count))
        length = [math.inf] * count
        heap = []
        for pin in self.pinned:
            length[pin] = 0.0
            heap.append((0.0, pin))
        heapq.heapify(heap)
        while heap:
            distance, index = heapq.heappop(heap)
            if distance > length[index]:
                continue
            for other, edge in neighbours[index]:
                if distance + edge < length[other]:
                    length[other] = distance + edge
                    anchor[other] = anchor[index]
                    heapq.heappush(heap, (distance + edge, other))
        return anchor, length


@dataclass(frozen=True)
class ClothParams:
    """The CLOTH entry fields the step reads (cfg <Clothes> block)."""

    gravity: float = 0.0
    wind_strength: float = 1.0
    local_wind_direction: float = 0.0
    allow_local_wind: bool = False

    @classmethod
    def from_record(cls, record: dict | None) -> "ClothParams":
        """From cfg_text.cloth_record's dict (missing fields: defaults)."""
        record = record or {}
        return cls(float(record.get("gravity", 0.0)),
                   float(record.get("wind_strength", 1.0)),
                   float(record.get("local_wind_direction", 0.0)),
                   bool(record.get("allow_local_wind", False)))


class ClothState:
    """One running simulation of a ClothMesh; a game's module adds its rules.

    ``linear`` is the placement's 3x3 (row vectors: v' = v @ linear, as the
    cloth's own axes map into the viewer) and ``origin`` its position; both only
    steer forces. *colliders*: what it hangs on, for cloth_solver.
    """

    rules: Rules
    in_view_space = True    # the particles, and so the wind, are mirrored with the view

    def __init__(self, mesh, params, linear=((1, 0, 0), (0, 1, 0), (0, 0, 1)),
                 origin=(0.0, 0.0, 0.0), colliders=()):
        self.mesh = mesh
        self.params = params
        self.linear = tuple(tuple(float(v) for v in row) for row in linear)
        self.origin = tuple(float(v) for v in origin)
        self.solver = cloth_solver.of(mesh, self.rules.half, self.rules.tether_slack, colliders)
        self.time = 0.0
        self.resets = 0         # how often it had to begin anew
        self.speed = (0.0, 0.0, 0.0)    # Felt.speed at the last step

    @staticmethod
    def relax_passes(level: int) -> int:
        """Relaxation passes per step at mesh *level*, the last one measuring."""
        raise NotImplementedError

    @property
    def pos(self):
        """The positions of the particles, in their own space."""
        return self.solver.particles()[0]

    @property
    def residual(self):
        return self.solver.residual

    def forces(self, dt: float, wind: tuple[float, float, float]):
        """Per-frame gravity and wind for this step, in the space of *wind*.

        ``wind`` is the ambient wind: its XZ length the strength and direction
        where it blows.
        """
        r, t = self.rules, self.time
        strength = math.hypot(wind[0], wind[2])
        nx, nz = (wind[0] / strength, wind[2] / strength) if strength > 0 else (0.0, 0.0)
        ox, _oy, oz = self.origin
        wx = abs(math.sin(ox / r.wave_x + r.drift * t)) * nx * strength * r.wind_scale
        wz = abs(math.cos(oz / r.wave_z + r.drift * t)) * nz * strength * r.wind_scale
        gust = 1.0 + (r.gust_share * abs(math.sin(nx * ox + nz * oz + r.gust_pace * t))
                      ** r.gust_power * abs(math.sin(r.beat_pace * t)) ** r.beat_power)
        return self._weakened(dt, (0.0, -self.params.gravity, 0.0),
                              (gust * wx, 0.0, gust * wz))

    def forces_of(self, dt, own_wind: OwnWind):
        """The forces on a cloth that blows by itself, along its LocalWindDirection:
        without gravity."""
        angle = self.params.local_wind_direction
        along = math.cos(angle), 0.0, math.sin(angle)
        force = own_wind.force(self.time)
        return self._weakened(dt, (0.0, 0.0, 0.0), tuple(
            force * sum(share * row[axis] for share, row in zip(along, self.linear))
            for axis in range(3)))

    def _weakened(self, dt, gravity, wind_force):
        """Long frames get weaker forces."""
        r = self.rules
        fade = min(1.0, max(0.0, (dt - r.fade_start) / r.fade_span))
        weaken = fade + (1.0 - fade) * r.faded
        return (tuple(v * weaken for v in gravity),
                tuple(v * weaken * self.params.wind_strength for v in wind_force))

    def _felt(self, forces, felt):
        """*forces* for a cloth on a piece that moves; *felt*: None once that stands again."""
        gravity, wind_force = forces
        speed = felt.speed if felt is not None else (0.0, 0.0, 0.0)
        jerk = [before - now for before, now in zip(self.speed, speed)]
        self.speed = speed
        hard = math.hypot(*jerk)
        if hard > JERK:
            jerk = [value * JERK / hard for value in jerk]
        if felt is not None:
            heavy = math.hypot(*gravity)
            gravity = [value * heavy for value in felt.down]
            blows = self.rules.wind_scale * self.params.wind_strength
            wind_force = [force + blows * (push - TRAILS * fast)
                          for force, push, fast in zip(wind_force, felt.push, speed)]
        return tuple(a + b for a, b in zip(gravity, jerk)), tuple(wind_force)

    def _own(self, vector):
        """A force in the space the particles are simulated in."""
        return vector

    def step(self, dt: float, wind: tuple[float, float, float] = (0.0, 0.0, 0.0)) -> None:
        """Advance by ``dt`` seconds of frame time (one call per drawn frame)."""
        given = self.next_step(dt, wind)
        if given is not None:
            self.solver.step(*given)

    def next_step(self, dt, wind=(0.0, 0.0, 0.0)):
        """What ``step`` gives the solver (cloth_solver.step_all), None when nothing moves."""
        dt = min(max(float(dt), 0.0), self.rules.longest_frame)
        mesh = self.mesh
        if dt == 0.0 or not mesh.rest:
            return None
        self.time += dt
        solver = self.solver
        if solver.residual > self.rules.reset_residual or not math.isfinite(solver.residual):
            _dbg("cloth step diverged: reset to rest", residual=solver.residual,
                 particles=len(mesh.rest))
            self.resets += 1
            solver.reset()
        felt = wind if isinstance(wind, Felt) else None
        forces = self.forces(dt, wind if felt is None else felt.wind)
        if felt is not None or any(self.speed):
            forces = self._felt(forces, felt)
        gravity, wind_force = (self._own(force) for force in forces)
        return (dt, gravity, wind_force, self.rules.ease ** (self.rules.ease_rate * dt),
                self.relax_passes(mesh.level))

    def particles(self):
        """(the positions, the unit normals) of the particles in the view."""
        return self.solver.particles()

    def show(self, corners, stride, data):
        """Write the *corners* into *data* as they are in the view (cloth_solver.Listed.show)."""
        self.solver.show(None, corners, stride, data)

    def vertex_positions(self) -> list:
        """Position of each drawn (rdm) vertex."""
        points = self.particles()[0]
        return [points[p] for p in self.mesh.vertex_particle]

    def vertex_normals(self) -> list:
        """Unit normal of each drawn (rdm) vertex (sign as the faces wind)."""
        normals = self.particles()[1]
        return [normals[p] for p in self.mesh.vertex_particle]
