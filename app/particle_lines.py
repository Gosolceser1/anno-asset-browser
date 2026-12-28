"""Streams: particles drawn as one long ribbon each (material LineType).

A marching line (LineType 1: water, sparks, molten metal, tall flames) runs
from where its particle is now back along the way it came. A trail (LineType 2:
cannon balls, arrows, falling supplies) runs back along the places its emitter
was at (particle_trail). Both are SEGMENTS pieces long, always turned to the
camera, and show the material's picture along their length.

particle.fx + functions_particle.fxh (Anno 1800) and particle_bindless.fx (Anno
117) hold the same code (ProcessVertexMarchingVolumeLine, ProcessVertexStatic-
VolumeLine); each game's numbers are read from its own files. ``ribbon`` is the
tested reference gl_particle_lines follows.

PROVEN, addresses of the analysed exes:

* pieces: 1800 passes PARTICLE_LINE_SEGMENT_COUNT at 0x141d9708a and builds the
  ribbon at 0x141d973f0; 117 builds it at 0x14259d840 and draws it at 0x1425a3767.
* a marching line's step is LineLength x a sixteenth: 1800 0x14f9c76ca, 117
  0x142631eae; a trail has none.
* outside its life a particle stands at the nearer end of its way with no size
  and no colour: 1800 0x141edb4b0, 0x141edbe70; 117 0x14262d090, 0x14262dde0.
* neither wind, depth bias nor the smallest alpha of quads applies to them.

INFERRED: a point whose direction is 0 / 0 (the head on a full step, the dead
end of a line) takes the pieces that touch it with it, as a position that is not
a number is not drawn.
"""
from __future__ import annotations

import math
import os
import struct
import threading
from dataclasses import dataclass

import debug_tools
import engine_runtime
import exe_instructions
import particle_playback
import particle_scene
import particle_trail
import shader_sources

MARCHING, TRAIL = 1, particle_trail.TRAIL
_READING = threading.Lock()
_EXE_NUMBERS = {}
# The instructions below stand where the installed exes have them: searching all of
# Anno117.exe takes most of a second.
# Which end and side of its piece each corner of the two triangles is, as the
# index buffers of both games have it: 2 x end + side.
CORNERS = (0, 1, 3, 0, 3, 2)

_Code = exe_instructions.Instruction
# The define's value and its name; the step's share of LineLength.
_NAME = b"PARTICLE_LINE_SEGMENT_COUNT\0"
_PIECES_1800 = _Code("4c8d0d????????4c8d05????????483b5310", 0x141d9708a, ((7, 4), (14, len(_NAME))))
_STEP = {
    "1800": _Code("807b5801896b5c7515f30f1087c8000000f30f5905????????f30f11435c",
                  0x14f9c76ca, ((25, 4),)),
    "117": _Code("80bbd40000000144" "89a3d80000007518" "c5fa108700020000"
                 "c5fa5905????????" "c5fa1183d8000000", 0x142632ffe, ((32, 4),)),
}
# A line's draw: first vertex, first index, vertices, indices.
_DRAW_117 = _Code("b004b10641b0??41b1??", 0x1425a48b7, "<6xB2xB")

_N = r"([0-9]*\.?[0-9]+)f?"


@dataclass(frozen=True)
class Rules:
    """One game's numbers."""
    pieces: int
    step_share: float           # of LineLength, for each piece
    turn: particle_trail.Turn
    brightest: float            # share of a marching line that fades in
    late: float                 # taken off the age before a trail finds its place
    tail: tuple                 # a trail's alpha: first - second x share, at most 1
    bend: float                 # how far the normal turns to the side
    contrast: tuple             # GetVolumeLineSelfOcclusion
    along: tuple
    dark: float


def rules(game, read=None, not_found=None):
    """*game*'s :class:`Rules`, or None when one number is NOT FOUND."""
    game = str(game)
    if game not in _STEP:
        return None
    effect, functions = particle_scene.EFFECTS[game], particle_scene.FUNCTIONS[game]

    def number(path, pattern, name, group=1):
        return shader_sources.source_number(game, path, pattern, name, read=read, group=group)

    contrast = rf"lightingAtFront\s*=\s*saturate\(mad\(lightingAtFront,\s*{_N},\s*-{_N}\)"
    along = rf"mad\(age,\s*{_N},\s*-{_N}\)"
    tail = rf"saturate\({_N}\s*-\s*relativeSegmentAge\s*\*\s*{_N}\)"
    found = (
        number(functions, rf"HIGHEST_INTENSITY_AT\s*=\s*{_N}", "HIGHEST_INTENSITY_AT"),
        number(effect, rf"particleAge\s*=\s*saturate\([^;]*?-\s*{_N}\)", "line particleAge"),
        (number(effect, tail, "line tail"), number(effect, tail, "line tail slope", 2)),
        number(functions, rf"lerp\(float3\(0,\s*0,\s*-1\),\s*positionOffsetVSNorm,\s*{_N}\)",
               "line normalVS"),
        (number(functions, contrast, "line lightingAtFront"),
         number(functions, contrast, "line lightingAtFront offset", 2)),
        (number(functions, along, "line contrastyAge"),
         number(functions, along, "line contrastyAge offset", 2)),
        number(functions, rf"occlusion\s*\*=\s*SELF_OCCLUSION_INFLUENCE\s*\*\s*{_N}",
               "line occlusion"))
    if any(None in value if isinstance(value, tuple) else value is None for value in found):
        return None
    pieces, step, turn = exe_numbers(game, not_found)
    if None in (pieces, step, turn):
        return None
    return Rules(pieces, step, turn, *found)


def exe_numbers(game, not_found=None):
    """``(pieces, step share, Turn)`` from *game*'s installed exe, each None when
    it is NOT FOUND; read once. The threads that load effects call this first:
    after a game update the search would stop the picture."""
    game = str(game)
    path = engine_runtime.executable_path(game, engine_runtime.installed_root(game))
    key = (game, path, os.path.getmtime(path) if path and os.path.isfile(path) else None)
    with _READING:
        if key not in _EXE_NUMBERS:
            _EXE_NUMBERS[key] = _from_exe(game, not_found or _report(game))
        return _EXE_NUMBERS[key]


def _report(game):
    def not_found(name, **fields):
        debug_tools.log("shader", f"particle stream {name} NOT FOUND", level="WARN",
                        code="NF-PARTICLE-STREAM", game=game, **fields)
    return not_found


def _from_exe(game, not_found):
    executable = exe_instructions.open_game(game, not_found)
    if executable is None:
        return None, None, None
    pieces = None
    if game == "1800":
        found = exe_instructions.loads(executable, "segments", _PIECES_1800, not_found)
        if found and found[1] == _NAME:
            pieces, = struct.unpack("<i", found[0])
    else:
        found = exe_instructions.operands(executable, "segments", _DRAW_117, not_found)
        if found and found[1] == len(CORNERS) * (found[0] // 2 - 1):
            pieces = found[0] // 2 - 1
    step = exe_instructions.loads(executable, "step", _STEP[game], not_found)
    return (pieces, struct.unpack("<f", step[0])[0] if step else None,
            particle_trail.turn(game, executable, not_found))


def material_table(effect, step_share, sheet):
    """Two texels for each material, which a particle's own number picks: step,
    LineTiling and colour boost, then the part of the *sheet* (width, height) it
    shows. A flipbook material shows its whole sheet (Anno 117's arrows)."""
    out = []
    for material in effect.materials:
        whole = material.movie_fps != -1.0
        out.extend((material.line_length * step_share if material.line_type == MARCHING else 0.0,
                    material.line_tiling, material.boost, 0.0))
        out.extend((0.0, 0.0, 1.0, 1.0) if whole
                   else particle_playback.uv_params(material, None, sheet)[0])
    return out


def column(effect, p, k):
    """``(position, size, colour, material)`` that the baked textures hold for
    particle *p* in frame *k*."""
    start, life, _span, first, _lerp = effect.particle_table()[p]
    away = (k - start) % effect.frame_count
    if away < life:
        tick = first + away
        return (effect.positions[tick], effect.scales[tick], effect.colors[tick],
                float(effect.particle_materials[p]))
    last = effect.frame_count - away >= away - (life - 1)
    return (effect.positions[first + (life - 1 if last else 0)],
            (0.0,) * 3, (0.0,) * 4, 0.0)


def sample(effect, p, frame):
    """The same between two frames, through the seam of the run."""
    k = math.floor(frame)
    here, there = column(effect, p, k), column(effect, p, k + 1)
    w = frame - k
    return tuple(
        a + (b - a) * w if isinstance(a, float)
        else tuple(x + (y - x) * w for x, y in zip(a, b)) for a, b in zip(here, there))


def brightness(found, along):
    """GetLineSegmentFadeFactor: in over the first share, then out to the end."""
    if along <= found.brightest:
        return min(max(along / found.brightest, 0.0), 1.0)
    return min(max((1.0 - along) / (1.0 - found.brightest), 0.0), 1.0)


@dataclass(frozen=True)
class Point:
    """One place on a ribbon; *ahead* None: it has no direction."""
    centre: tuple
    ahead: tuple | None
    half: float                 # metres to each side
    colour: tuple
    along: float                # the picture's u, not wrapped
    age: float                  # 0 at the head, 1 at the end


def marching_points(found, batch, p):
    """The places of the marching line of particle *p*, head first."""
    effect = batch.effect
    frames, age = float(effect.frame_count), batch.frame / effect.frame_count
    material = int(sample(effect, p, batch.frame)[3] + 0.5)
    material = effect.materials[material]
    step = material.line_length * found.step_share
    if step <= 0.0:
        return []
    base = math.floor(age / step) * step
    start, _life, _span, _first, lerp = effect.particle_table()[p]
    if batch.trail is None:
        matrix, size = batch.matrix, batch.size
    else:
        matrix, size = batch.trail.matrix_at(start, lerp, batch.size)
    points = []
    for piece in range(found.pieces + 1):
        now = age if piece == 0 else base - (piece - 1) * step
        position, scale, colour, _material = sample(effect, p, now * frames)
        before = sample(effect, p, (base - piece * step) * frames)[0]
        along = min(max(abs(age - now) / ((found.pieces - 1) * step), 0.0), 1.0)
        centre = particle_playback.placed(matrix, position)
        points.append(Point(
            centre, _ahead(centre, particle_playback.placed(matrix, before)), scale[0] * size,
            _tinted(batch, material, colour, brightness(found, along)),
            -along * material.line_tiling, along))
    return points


def trail_points(found, batch, p):
    """The places of the trail of particle *p*, head first."""
    effect, trail = batch.effect, batch.trail
    count = effect.frame_count
    material = effect.materials[int(sample(effect, p, batch.frame)[3] + 0.5)]
    newest_f = min(max(batch.frame / count - found.late, 0.0), 1.0) * count
    newest = int(newest_f)
    part, total = min(max(newest_f - newest, 0.0), 1.0), found.pieces + 1.0
    points = []
    for piece in range(found.pieces + 1):
        slot = (newest - (piece - 1) + count) % count
        age = (piece - 1 + part) / total if piece else 0.0
        position, scale, colour, _material = sample(effect, p, age * (count - 1))
        before = sample(effect, p, (piece + part) / total * (count - 1))[0]
        now = trail.at(slot) if piece else batch.matrix[12:15]
        centre = trail.beside(now, position)
        behind = trail.beside(trail.at(slot - 1), before)
        if behind == centre and piece:
            behind = trail.beside(centre, (-1.0, 0.0, 0.0))
        left = (min(max(float(found.pieces - piece), 0.0), 1.0)
                * min(max(found.tail[0] - age * found.tail[1], 0.0), 1.0))
        points.append(Point(centre, _ahead(centre, behind),
                            scale[0] * batch.size * trail.alive[slot],
                            _tinted(batch, material, colour, left), age, age))
    return points


def places(batch):
    """``(place, half width)`` everywhere the particles of *batch*'s streams come
    to in a run, its emitter standing still: for framing."""
    effect, size = batch.effect, batch.size
    x, y, z = batch.matrix[12:15]
    side = particle_trail.mirrored(batch.matrix)
    for p, (_start, life, _span, first, _lerp) in enumerate(effect.particle_table()):
        if effect.particle_materials[p] != batch.material_index:
            continue
        for tick in range(first, first + life):
            if effect.colors[tick][3] > 0.0:
                a, b, c = effect.positions[tick]
                yield (particle_playback.placed(batch.matrix, (a, b, c))
                       if batch.line == MARCHING else (x + side * a, y + b, z + c),
                       effect.scales[tick][0] * size)


def _ahead(centre, behind):
    way = tuple(a - b for a, b in zip(centre, behind))
    length = math.sqrt(sum(c * c for c in way))
    return tuple(c / length for c in way) if length > 0.0 else None


def _tinted(batch, material, colour, left):
    tint = batch.tint
    return (*(max(colour[c] * tint[c] * material.boost, 0.0) for c in range(3)),
            min(max(colour[3] * tint[3], 0.0), 1.0) * left)


def ribbon(found, batch, camera):
    """Every triangle corner of *batch*'s lines as ``(place, colour, u, v)``."""
    make = marching_points if batch.line == MARCHING else trail_points
    right, up = camera["right"], camera["up"]
    corners = []
    for p, own in enumerate(batch.effect.particle_materials):
        if own != batch.material_index:
            continue
        points = make(found, batch, p)
        for piece in range(len(points) - 1):
            ends = points[piece:piece + 2]
            if any(point.ahead is None for point in ends):
                continue
            for corner in CORNERS:
                point, side = ends[corner // 2], -1.0 if corner % 2 == 0 else 1.0
                corners.append((_beside(point, side, right, up), point.colour,
                                point.along, 0.5 - side * 0.5))
    return corners


def _beside(point, side, right, up):
    """GetVertexDataForLineSegment: across the line's way on the screen."""
    x = sum(a * b for a, b in zip(point.ahead, right))
    y = sum(a * b for a, b in zip(point.ahead, up))
    return tuple(point.centre[c] + (right[c] * y - up[c] * x) * side * point.half
                 for c in range(3))


def occlusion(found, ahead, sun, age):
    """GetVolumeLineSelfOcclusion: a trail is darker at the end away from the sun."""
    front = min(max((sum(a * b for a, b in zip(sun, ahead)) * 0.5 + 0.5) * 0.5 + 0.5, 0.0), 1.0)
    front = min(max(front * found.contrast[0] - found.contrast[1], 0.0), 1.0)
    share = min(max(age * found.along[0] - found.along[1], 0.0), 1.0)
    dark = (1.0 - front) + (2.0 * front - 1.0) * share
    return min(max(dark * particle_playback.SELF_OCCLUSION_INFLUENCE * found.dark, 0.0), 1.0)
