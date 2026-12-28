"""The light lamps leave in the air: glows, beams and lens flares.

Each game's sorter puts a lamp whose CFG has a Volume above 0 into a list of
its "Transparent Light Volumes" pass, and that pass draws the lists with the
game's own light.fx (gl_light_volumes). PROVEN in each installed exe:

* Anno 1800: sorter 0x141d8d990, pass 0x141e49170, lens flares 0x141e496a0.
* Anno 117: sorter 0x142584ec0, pass 0x14251ecb0 (analysed copy). Its light.fx
  draws no lens flare of a lamp.

A point lamp (Type 0) that looks larger than a limit gets half a sphere, a
smaller one a square; its size is 2 * Range * the camera's scale / distance. A
spot lamp (Type 2) gets a cone. No shipped lamp with a Volume uses Type 3 or 4,
and the area lamps of Anno 117 (5 to 8) have none in the game.

Positions here are the game's: the viewer's scene is mirrored along X.
"""
from __future__ import annotations

import functools
import math
from typing import NamedTuple

import debug_tools
import engine_runtime
import lamp_rules_117
import lamp_rules_1800
import lamp_steps
import scene_markers

POINT, SPOT = 0, 2


class _Places(NamedTuple):
    """Where one game's exe holds the numbers (instruction, its first bytes)."""
    limit: tuple
    counts: tuple           # half sphere's points and indices, cone's: + operand size


_PLACES = {
    "1800": _Places((0x141D8ED78, "0f2f35"),
                    ((0x141D8F0E9, "8d53", 1), (0x141D8F123, "ba", 4),
                     (0x141D8F7E4, "418d5424", 1), (0x141D8F81E, "ba", 4))),
    "117": _Places((0x1425852F0, "c5f82f05"),
                   ((0x1425871D4, "ba", 4), (0x1425871F2, "ba", 4),
                    (0x142587918, "ba", 4), (0x142587933, "ba", 4))),
}
# Anno 1800's lens flare: pi and the largest share of a half turn its angle
# takes (0x141d8d990), and the picture's path.
_FLARE_PI = (0x141D8EECB, "f30f5e05")
_FLARE_MOST = (0x141D8EEDB, "f30f5d05")
_FLARE_PICTURE = 0x1451FE360


class Flares(NamedTuple):
    pi: float
    most: float
    picture: str


class Rules(NamedTuple):
    """One game's numbers for the pass."""
    limit: float            # a larger point lamp is a half sphere
    sphere: tuple           # its triangles' corners
    cone: tuple
    flares: Flares | None


class Shown(NamedTuple):
    """The lists of one frame: a row of numbers per lamp, as light.fx reads them."""
    sprites: list
    spheres: list
    cones: dict             # picture path ("" for none) -> rows
    flares: list

    def __bool__(self):
        return any(self)


def rules_of(game):
    """The :class:`Rules` of *game*, or None (reported)."""
    if game not in _PLACES:
        return None
    return _rules(game, engine_runtime.installed_root(game))


@functools.lru_cache(maxsize=None)
def _rules(game, root):
    reader, places = engine_runtime.open_reader(game, root), _PLACES[game]
    limit = reader.rip_float(*places.limit, "LightVolumeSpriteLimit")
    counts = [reader.immediate(*at, "LightVolumeMesh") for at in places.counts]
    if limit is None or None in counts:
        debug_tools.log("lighting", f"Anno {game} light volumes NOT FOUND; they are not drawn",
                        level="WARN", code="NF-LIGHT-VOLUMES", game=game)
        return None
    return Rules(limit, half_sphere(*counts[:2]), cone(*counts[2:]),
                 _flares(reader) if game == "1800" else None)


def _flares(reader):
    found = (reader.rip_float(*_FLARE_PI, "LensFlarePi"),
             reader.rip_float(*_FLARE_MOST, "LensFlareMostAngle"),
             reader.wide_string(_FLARE_PICTURE, "LensFlarePicture"))
    return None if None in found else Flares(*found)


def half_sphere(points, indices):
    """Corners of the half sphere of *points* the game builds as one strip of
    *indices*, bulging along -Z; pushed out so its flat faces hold the sphere.
    1800 0x141d8f060, 117 0x142585ff0 (analysed copy)."""
    around = points - indices // 2                  # each ring but the last: two per point
    rings = points // around
    turn, rise = math.tau / (around - 1), math.pi / 2 / (rings - 1)
    wide, deep = 1.0 / math.cos(turn / 2), 1.0 / math.cos(rise / 2)
    corner = [(math.sin(j * turn) * math.sin(i * rise) * wide,
               math.cos(j * turn) * math.sin(i * rise) * wide,
               -math.cos(i * rise) * deep) for i in range(rings) for j in range(around)]
    strip = [at for n in range(points - around) for at in (n, n + around)]
    return tuple(corner[at] for at in strip_triangles(strip))


def strip_triangles(strip):
    """A triangle strip's single triangles, all turning the same way."""
    return [at for n, (a, b, c) in enumerate(zip(strip, strip[1:], strip[2:]))
            if len({a, b, c}) == 3 for at in ((a, b, c) if n % 2 == 0 else (b, a, c))]


def cone(points, indices):
    """Corners of the cone with its tip at 0 and its rim at y = 1, pushed out
    likewise. 1800 0x141d8f750, 117 0x142586740 (analysed copy)."""
    sides = points - 1
    turn = math.tau / sides
    wide = 1.0 / math.cos(turn / 2)
    corner = [(math.sin(i * turn) * wide, 1.0, math.cos(i * turn) * wide)
              for i in range(sides)] + [(0.0, 0.0, 0.0)]
    faces = ([(sides, i, (i + 1) % sides) for i in range(sides)]
             + [(0, i + 1, i) for i in range(1, sides - 1)])
    if 3 * len(faces) != indices:
        raise ValueError("the cone is built another way")
    return tuple(corner[at] for face in faces for at in face)


def has_any(lights):
    """Whether one of *lights* can leave light in the air."""
    return any(light.get("volume") or light.get("lens_flare") for light in lights)


def glow_color(light, game, seconds):
    """The colour of *light* in the air, linear; None when a rule is NOT FOUND."""
    if game == "117":
        return lamp_rules_117.volume_color(scene_markers.light_color_at(light, game, seconds))
    color = _own_color(light, seconds)
    return [value * lamp_rules_1800.read().volume for value in color] if color else None


def _own_color(light, seconds):
    """An Anno 1800 lamp's own linear colour (its lens flare takes it as it is)."""
    rules = lamp_rules_1800.read()
    return rules.linear(scene_markers.light_tone(light, seconds)) if rules else None


def gather(lights, game, seconds, eye, scale, rules):
    """The :class:`Shown` lists of the shining *lights* for a camera at *eye*
    (viewer space). *scale*: pixels a metre covers one metre away, twice."""
    shown = Shown([], [], {}, [])
    # Anno 117's glow takes the colour that its surfaces get, already worked out this picture.
    rows = lamp_steps.rows_of(lights, game, seconds) if game == "117" else None
    for number, light in enumerate(lights):
        kind = int(light.get("type", 0))
        flare = light.get("lens_flare") and rules.flares and kind == POINT
        if not (flare or light.get("volume") and kind in (POINT, SPOT)):
            continue
        place = scene_markers.light_position_at(light, seconds)
        reach = float(light["range"]) * float(light.get("scale", 1.0))
        if light.get("volume"):
            color = (lamp_rules_117.volume_color(rows.color(number)) if rows is not None
                     else glow_color(light, game, seconds))
            if color and any(color):
                if kind == SPOT:
                    shown.cones.setdefault(light.get("volume_texture", ""), []).append(
                        _spot_row(light, game, place, reach, color))
                else:
                    size = 2.0 * reach * scale / max(math.dist(eye, place), 1e-6)
                    (shown.spheres if size > rules.limit else shown.sprites).append(
                        (*_mirrored(place), reach, *color, _falloff(light, game),
                         light["volume"], 0.0, 0.0, 0.0))
        if flare:
            color = _own_color(light, seconds)
            if color and any(color):
                shown.flares.append(_flare_row(light, place, reach, color, rules.flares))
    return shown


def _mirrored(vector):
    return -vector[0], vector[1], vector[2]


def _falloff(light, game):
    falloff = float(light.get("falloff", 2.0))
    return min(falloff, lamp_rules_1800.read().falloff) if game == "1800" else falloff


def _spot_row(light, game, place, reach, color):
    aim, cos_outer, delta = scene_markers.light_spot(light)
    back = [-value * reach for value in _mirrored(aim)]
    return (*_mirrored(place), _falloff(light, game), *color, cos_outer, *back, delta,
            light["volume"], math.tan(math.acos(cos_outer)) * reach,
            float(light.get("base_offset", 0.0)), 1.0 if "volume_texture" in light else 0.0)


def _flare_row(light, place, reach, color, flares):
    wide = 2.0 * math.acos(math.cos(float(light.get("phi", 0.8)))) / flares.pi
    return (*_mirrored(place), reach, *color, 0.0,
            *_mirrored(light.get("aim") or (0.0, -1.0, 0.0)),
            1.0 - min(max(wide, 0.0), flares.most))
