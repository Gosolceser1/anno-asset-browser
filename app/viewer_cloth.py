"""Cloth of both games in the OpenGL viewer: GLB parts in, VBO corner ranges out.

GlbModel calls ``note_part`` for every primitive whose material carries a
``clothSim`` record (glb_materials) and the rdm's first C4b stream
(``_ANNO_C4B_0``, the cloth pin flags). ``ClothPlayer`` runs one
ClothState of its game (cloth_117, cloth_1800) per cloth mesh on the viewer clock
and hands the renderer the re-interleaved corners of each part to rewrite in its
vertex buffer. A mesh of several materials is several parts of one cloth: both
games build it from all triangles of the mesh (0x141c7e610, 117 0x14a2a7d40).
``refine_parts`` first splits the parts like the game does close up.
"""
from __future__ import annotations

import collections
from array import array
from bisect import bisect_left

import cloth
import cloth_117
import cloth_1800
import cloth_rides
import cloth_ropes
import cloth_solver
import cloth_worker
import model_triangles
import moved_air
import sail_steps_117

try:
    import debug_tools
except ImportError:  # pragma: no cover - the app always has it
    debug_tools = None

C4B_ATTRIBUTE = "_ANNO_C4B_0"
# Viewer limit, not a game value, for where rust/cloth or the game's own limit is missing: edges
# times passes that Python steps in about 6 ms.
STEP_BUDGET = 12000
GAMES = {"117": cloth_117, "1800": cloth_1800}


def _dbg(message, **fields):
    if debug_tools is not None:
        debug_tools.log("cloth", message, **fields)


def raw_colours(values: list) -> list[tuple[int, ...]]:
    """C4b bytes from a normalised GLB accessor (floats v / 255)."""
    return [tuple(max(0, min(255, int(round(v * 255.0)))) for v in value[:4])
            for value in values]


def _rules(part):
    """The module with the rules of the game *part* is from (materials written
    before 117 cloth moved name no game: they are 1800's)."""
    return GAMES[part["sim"].get("game", "1800")]


def _mesh(part, edge_limits=()):
    """The cloth of *part* in the space its game simulates it in."""
    rules = _rules(part)
    positions = part["positions"] if rules.ClothState.in_view_space else part["own_positions"]
    return rules.ClothMesh(positions, part["whole"], part["colours"], edge_limits)


def _same_cloth(before, part):
    """Whether *part* is another material of the mesh the part *before* it is of
    (a second cloth in the same place repeats the triangles)."""
    return (all(before[key] == part[key] for key in ("matrix", "sim", "own_positions"))
            and not set(before["whole"]) & set(part["triangles"]))


def note_part(model, *, material, sim, triangle_start, corners, positions, normals,
              indices, colours, matrix, own_positions=None, entry=None):
    """Record one cloth primitive of *model* (positions already placed; those of
    the mesh itself are *own_positions*), placed by the CFG *entry* (cfg_entry.of).

    ``corners`` is the rdm vertex of every corner the model appended from
    ``triangle_start`` on, in the order it appended them.
    """
    if not corners:
        return
    triangles = [tuple(indices[i:i + 3]) for i in range(0, len(indices) - 2, 3)]
    part = {
        "material": material,
        "sim": dict(sim, **{key: value for key, value in (entry or {}).items()
                            if key == sail_steps_117.OWN_WIND}),
        "triangle_start": triangle_start,
        "corners": list(corners),
        "positions": [tuple(p) for p in positions],
        "own_positions": positions if own_positions is None else own_positions,
        "normals": [tuple(n) for n in normals] if normals else None,
        "triangles": triangles,
        "colours": raw_colours(colours),
        "matrix": list(matrix),
    }
    parts = model.cloth_parts
    if parts and _same_cloth(parts[-1], part):
        part["whole"] = parts[-1]["whole"]      # one list for all of them
        part["whole"] += triangles
    else:
        part["whole"] = list(triangles)
    parts.append(part)


def _cloths(parts):
    """The *parts* of each cloth together."""
    cloths = {}
    for part in parts:
        cloths.setdefault(id(part["whole"]), []).append(part)
    return list(cloths.values())


def _leaders(cloths):
    """Per cloth the number of the one that simulates it, by its game's rule."""
    parts = [cloth[0] for cloth in cloths]
    return _rules(parts[0]).leaders(parts) if parts else []     # a model is of one game


def _step_limit(rules):
    return cloth_solver.compiled() and rules.step_limit() or STEP_BUDGET


def _build_meshes(cloths):
    """All simulated *cloths* as finely as their game has them near the camera: while they cost
    too much together, every one goes down a level."""
    if not cloths:
        return []
    rules = _rules(cloths[0][0])        # a model is of one game
    limits, most = rules.edge_limits(), _step_limit(rules)
    for level in range(len(limits), -1, -1):
        meshes = [_mesh(cloth[0], limits[:level]) for cloth in cloths]
        cost = sum(len(mesh.edges) for mesh in meshes) * rules.counted_passes(level)
        if cost <= most:
            break
    if level < len(limits):
        _dbg("cloth level lowered: too much for a step", level=level, finest=len(limits),
             cost=cost, most=most)
    return meshes


def refine_parts(model):
    """Draw and simulate the model's cloth at the game's close-up level.

    The finer triangles take the authored ones' places in ``model.triangles``
    and continue at its end, so every other triangle keeps its index.
    """
    try:
        cloths = _cloths(model.cloth_parts)
        leaders = _leaders(cloths)
        numbers = sorted(set(leaders))
        built = dict(zip(numbers, _build_meshes([cloths[number] for number in numbers])))
    except (ValueError, IndexError, ZeroDivisionError) as exc:
        _dbg("cloth not refined: authored mesh kept", error=str(exc))
        return
    for cloth, leader in zip(cloths, leaders):
        mesh = built[leader]
        if not (mesh.level or mesh.lines):
            for part in cloth:
                part["mesh"] = mesh
            continue
        looks = [_vertex_looks(model, part) for part in cloth]
        for part, own in zip(cloth, looks):
            part["mesh"] = mesh
            # A corner can merge onto a rope's that only another part draws.
            whole = [dict(collections.ChainMap(mine, *others))
                     for mine, *others in zip(own, *looks)]
            _refine_drawing(model, part, mesh, mesh.triangles if len(cloth) == 1
                            else mesh.pieces_of(part["triangles"]), whole)


def _vertex_looks(model, part):
    """Per rdm vertex that *part* draws: its uv, its skin and its ground share."""
    start, corners = part["triangle_start"], part["corners"]
    uvs, skins = {}, {}
    for slot, vertex in enumerate(corners):
        _points, uv, _material = model.triangles[start + slot // 3]
        uvs[vertex] = uv[slot % 3] if uv else None
        if model.skin is not None:
            skins[vertex] = model.vertex_skin[start * 3 + slot]
    grounds = dict(zip(corners, model.corner_grounds[start * 3:start * 3 + len(corners)]))
    return uvs, skins, grounds


def _refine_drawing(model, part, mesh, triangles, looks):
    """Replace the drawn triangles of *part* by *triangles* of the split *mesh*
    and, last, two for each of its rope edges (cloth_ropes gives them width).
    *looks* are the _vertex_looks of the whole cloth."""
    start, corners = part["triangle_start"], part["corners"]
    uvs, skins, grounds = looks
    positions, normals = list(part["positions"]), list(part["normals"] or ())
    flipped = tuple(corners[:3]) != part["triangles"][0]
    for new, (a, b) in enumerate(mesh.blends, len(positions)):
        positions.append(_halfway(positions[a], positions[b]))
        uv_a, uv_b = uvs.get(a), uvs.get(b)
        uvs[new] = _halfway(uv_a, uv_b) if uv_a and uv_b else uv_a or uv_b
        grounds[new] = (grounds.get(a, 0.0) + grounds.get(b, 0.0)) * 0.5
        if normals:
            normals.append(_halfway(normals[a], normals[b]))
        if model.skin is not None:
            skins[new] = skins.get(a) or skins.get(b)
    drawn = [(a, c, b) if flipped else (a, b, c) for a, b, c in triangles]
    slots = list(range(start, start + len(corners) // 3))
    ropes = mesh.ropes_of(part["triangles"]) if mesh.lines else []
    spare = len(slots) - len(drawn) - 2 * len(ropes)
    drawn += [(corners[0],) * 3] * spare        # authored triangles left over: no area
    for ends in ropes:
        strip = [ends[point // 2] for point in cloth_ropes.CORNERS]
        drawn += [tuple(strip[:3]), tuple(strip[3:])]
    part["ropes"] = ropes
    first_added = len(model.triangles)
    slots += range(first_added, first_added + len(drawn) - len(slots))
    for slot, tri in zip(slots, drawn):
        uv = tuple(uvs[v] for v in tri)
        # As the card has them, and as rust/crowd reads them.
        record = (tuple(tuple(array("f", positions[v])) for v in tri), uv if all(uv) else None, part["material"])
        normal = tuple(normals[v] for v in tri) if normals else None
        skin = [skins[v] for v in tri] if model.skin is not None else []
        if model.corner_grounds:
            model.corner_grounds[slot * 3:slot * 3 + 3] = array("f", [grounds[v] for v in tri])
        if slot < len(model.triangles):
            model.triangles[slot] = record
            model.triangle_normals[slot] = normal
            if skin:
                model.vertex_skin[slot * 3:slot * 3 + 3] = skin
        else:
            model.triangles.append(record)
            model.triangle_normals.append(normal)
            model.vertex_skin.extend(skin)
    wind = getattr(model, "plant_wind", None)
    if wind and start in wind:      # the place of the cloth, for its ripples
        wind.update(dict.fromkeys(slots, wind[start]))
    added = len(model.triangles) - first_added
    if added:                   # they belong to the part the cloth is on
        placement = next((run[2] for run in model.part_runs
                          if run[0] <= start < run[0] + run[1]), None)
        model.part_runs.append((first_added, added, placement))
    part["slots"] = slots[:len(drawn)]
    part["corners"] = [vertex for tri in drawn for vertex in tri]
    part["normals"] = normals or None


def _halfway(a, b):
    return tuple((p + q) * 0.5 for p, q in zip(a, b))


def _vertex_skin(model, corner_index):
    skin = getattr(model, "vertex_skin", None) or ()
    if corner_index < len(skin):
        return skin[corner_index]
    return (0, 0, 0, 0), (1.0, 0.0, 0.0, 0.0)


def _mirrored(way):
    return (-way[0], way[1], way[2])


class _Run:
    """One drawn part: the state of its cloth, normal signs and VBO slice."""

    def __init__(self, part, model, mirror_x, state=None):
        self.game = part["sim"].get("game", "1800")
        self.steps = state is None      # the first part of a cloth steps it for all
        self.state = state or _rules(part).ClothState.placed(
            part.get("mesh") or _mesh(part), part, mirror_x)
        self.material = part["material"]
        self.corners = part["corners"]
        start = part["triangle_start"]
        self.slots = part.get("slots") or range(start, start + len(self.corners) // 3)
        self.mirror_x = mirror_x
        # Face normals of the sim wind like the rdm; flip any vertex whose
        # rest normal points against the GLB's so lighting stays as shipped.
        rest = self.state.vertex_normals()
        stored = part["normals"] or rest
        self.normal_sign = [1.0 if sum(a * b for a, b in zip(r, s)) >= 0.0 else -1.0
                            for r, s in zip(rest, stored)]
        self._shown = self._shown_corners()
        self.skinned = getattr(model, "skin", None) is not None
        self.stride = 16 if self.skinned else 8
        self.base = self._interleave(model)
        self.ropes = part.get("ropes") or []        # they are the last corners
        self.first_rope = len(self.corners) - len(cloth_ropes.CORNERS) * len(self.ropes)
        self.seconds = 0.0      # the view's clock
        self.feels = None       # cloth.Felt's push, speed and down in the view, while it moves
        self.spans = []  # (first vertex in the renderer's buffer, first corner, corners)

    def _shown_corners(self):
        """Per corner its particle, or this and all particles where its normal is turned round
        (cloth_solver.Listed.show)."""
        particle, count = self.state.mesh.vertex_particle, len(self.state.mesh.rest)
        return tuple(particle[v] + (count if self.normal_sign[v] < 0.0 else 0)
                     for v in self.corners)

    def _interleave(self, model):
        """Corners as interleave_vertices writes them (positions refreshed later)."""
        data = array("f")
        for slot in range(len(self.corners)):
            triangle = self.slots[slot // 3]
            _points, uv, _material = model.triangles[triangle]
            u = uv[slot % 3] if uv else (0.0, 0.0)
            data.extend((0.0, 0.0, 0.0, u[0], u[1], 0.0, 0.0, 1.0))
            if self.skinned:
                joints, weights = _vertex_skin(model, triangle * 3 + slot % 3)
                # The rest of a longer record is in gl_influences' own buffer.
                data.extend(tuple(joints[:4]) + tuple(weights[:4]))
        return data

    @property
    def wind(self):
        """The ambient wind now, mirrored where the part simulates in the view.

        Read per step: the renderer records the ambient document's
        <WindStrength> when it draws, which can be after this part is built.
        """
        ambient = GAMES[self.game].ambient_wind(self.seconds)
        in_view = self.state.in_view_space
        if ambient is None:
            ambient = (0.0, 0.0, 0.0)   # NF: no ambient document, no wind
        elif self.mirror_x and in_view:
            ambient = _mirrored(ambient)
        if self.feels is None:
            return ambient
        return cloth.Felt(ambient, *(map(_mirrored, self.feels) if self.mirror_x and not in_view
                                     else self.feels))

    def rope_floats(self, look):
        """The interleaved corners of the ropes, turned to the camera."""
        data = self.base[self.first_rope * self.stride:]
        rules = cloth_ropes.numbers(self.game)
        positions, at = self.state.vertex_positions(), 0
        for start, end in self.ropes:
            points = (cloth_ropes.strip(positions[start], positions[end], look, rules)
                      if rules and look else [(positions[start], (0.0, 0.0, 1.0))] * 4)
            for corner in cloth_ropes.CORNERS:
                point, normal = points[corner]
                data[at:at + 3] = array("f", point)
                data[at + 5:at + 8] = array("f", normal)
                at += self.stride
        return data

    def corner_floats(self, look):
        """Interleaved corners with the current positions and normals."""
        data, stride = self.base[:], self.stride
        self.state.show(self._shown, stride, data)
        if self.ropes:
            data[self.first_rope * stride:] = self.rope_floats(look)
        return data

    def ranges(self, look):
        """(first vertex, interleaved floats) of its corners in the renderer's buffer."""
        if not self.spans:
            return []
        floats, stride = self.corner_floats(look), self.stride
        return [(offset, floats[first * stride:(first + count) * stride])
                for offset, first, count in self.spans]

    def place(self, first_vertex):
        """Group the corners into runs of neighbours in the vertex buffer."""
        self.spans = []
        for corner, triangle in enumerate(self.slots):
            offset = first_vertex.get(triangle)
            if offset is None:
                continue
            if self.spans:
                start, first, count = self.spans[-1]
                if start + count == offset and first + count == corner * 3:
                    self.spans[-1] = (start, first, count + 3)
                    continue
            self.spans.append((offset, corner * 3, 3))


class ClothPlayer:
    """Every cloth part of a GlbModel, stepped on the viewer clock."""

    def __init__(self, model):
        mirror_x = bool(getattr(model, "mirror_x", False))
        self.runs, simulated, shown = [], {}, 0
        cloths = _cloths(getattr(model, "cloth_parts", None) or ())
        for cloth, leader in zip(cloths, _leaders(cloths)):
            state = None
            for part in cloth:
                try:
                    if state is None and leader in simulated:
                        state = simulated[leader].share(part)
                    run = _Run(part, model, mirror_x, state)
                    state = run.state
                    if run.steps:
                        simulated[leader] = state
                    self.runs.append(run)
                except (ValueError, IndexError, ZeroDivisionError) as exc:
                    _dbg("cloth part skipped: stays in bind pose",
                         material=part.get("material"), error=str(exc))
            shown += state is not None
        self.clock = None
        self._rides = cloth_rides.Rides(self.runs, model)
        self.look = self._faced = None      # the camera; what the ropes were turned to
        self._worker = self._ready = None   # cloth_worker.Worker, and its latest corners
        self._resets = 0
        if self.runs:
            _dbg("cloth simulation ready", parts=len(self.runs),
                 level=min(r.state.mesh.level for r in self.runs),
                 cloths=shown, simulations=len(simulated),
                 particles=sum(len(s.mesh.rest) for s in simulated.values()),
                 pinned=sum(len(s.mesh.pinned) for s in simulated.values()),
                 mirror_x=mirror_x, wind=self.runs[0].wind)

    def __bool__(self):
        return bool(self.runs)

    def advance(self, seconds: float, explosion=None, air=moved_air.STILL) -> bool:
        """Step every cloth to viewer time *seconds* (one step per call); whether there
        are new vertex_ranges.

        A clock that goes back (seek, loop restart) steps nothing; the
        solver caps a long gap at 66 ms like the game. *explosion*, *air*: the
        exploded_motion.Explosion that moves the pieces and the moved_air.Air (cloth_rides).
        """
        dt = 0.0 if self.clock is None else seconds - self.clock
        self.clock = seconds
        if dt <= 0.0:
            return False
        self._rides.feel(explosion, air, dt)
        for run in self.runs:
            run.seconds = seconds
        if self._worker is None:
            steps = [(run.state.solver, run.state.next_step(dt, run.wind))
                     for run in self.runs if run.steps]
            cloth_solver.step_all([own for own in steps if own[1] is not None])
            return True
        self._ready = self._worker.advance(dt, [run.wind for run in self.runs])
        if self._worker.resets != self._resets:
            self._resets = self._worker.resets
            _dbg("cloth step diverged: reset to rest", times=self._resets)
        return self._ready is not None

    def place(self, model, blocks: list[dict]) -> None:
        """Find each part's corners in the renderer's per-material blocks."""
        start_of = {block["material"]: block["start"] for block in blocks}
        wanted = sorted({triangle for run in self.runs for triangle in run.slots})
        first_vertex, seen = {}, {}
        for material, first, last in model_triangles.between(model, 0, len(model.triangles)):
            before = seen.get(material, 0) - first      # its triangles come one after another
            if material in start_of:
                for index in wanted[bisect_left(wanted, first):bisect_left(wanted, last)]:
                    first_vertex[index] = start_of[material] + (before + index) * 3
            seen[material] = before + last
        for run in self.runs:
            run.place(first_vertex)
        self._ready = None
        self._worker = cloth_worker.Worker(self.runs) if (
            cloth_worker.worth_it(self.runs)) else None

    def vertex_ranges(self) -> list[tuple[int, array]]:
        """(first vertex, interleaved floats) of every placed part."""
        if self._worker is not None:
            return self._ready or []
        ranges = [one for run in self.runs for one in run.ranges(self.look)]
        self._faced = (self.look, self.clock)
        return ranges

    @property
    def has_ropes(self):
        return any(run.ropes for run in self.runs)

    def face(self, look) -> list[tuple[int, array]]:
        """The ranges of the ropes that turn when *look* is the camera now."""
        self.look = look
        if self._faced == (look, self.clock):
            return []
        self._faced = (look, self.clock)
        ranges = []
        for run in self.runs:
            if run.ropes and run.spans:
                floats, stride, skip = run.rope_floats(look), run.stride, run.first_rope
                ranges += [(offset + max(skip - first, 0),
                            floats[max(first - skip, 0) * stride:(first + count - skip) * stride])
                           for offset, first, count in run.spans if first + count > skip]
        return ranges
