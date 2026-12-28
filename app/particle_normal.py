"""The normal maps of effect sprites, both games: which picture a material takes, the
three directions its colours stand for, and the normal they give.

A still sprite takes the effect's own map (NormalMapPath) and cuts it as its picture; a
flipbook takes the material's (MovieNormPath) and never the effect's. Only sprites that
the sun lights read one. With a map the sprite is no longer shaded as a ball: the
directions are those of its flat square.

PROVEN per game. The shader: particle.fx psParticle and functions_particle.fxh
SampleMovieTexture, GetPositionOffsetWS (Anno 1800); particle_bindless.fx (Anno 117).
The switch: Anno 1800 0x141d985a0 (ParticleNormalEnabled), Anno 117 0x1425a3380
(PCF_NORMAL_ENABLE): on when the map is there. gl_particle_normal does this on the
graphics card.
"""
from __future__ import annotations

import math

ROLE = "normal"     # in Emitter.maps and SpriteBatch.maps


def source(effect, material):
    """The path of the map *material* of *effect* is lit with, "" when none."""
    if not effect.lighting or material.additive or not material.draws_colour:
        return ""
    if material.line_type:                  # no stream has one in either game's files
        return ""
    if material.movie_tex_path:
        if material.lightmap_rtbk_path and material.lightmap_lbtf_path:
            return ""                       # Anno 117's 6-way light asks no normal
        return material.movie_norm_path
    return effect.normal_map_path


def toward(eye, centre):
    """The direction from a particle to the camera."""
    return _unit([e - c for e, c in zip(eye, centre)], (0.0, 0.0, 1.0))


def flat_normal(normal, to_camera):
    """The normal of a square with its own turn: always on the camera's side."""
    if sum(a * b for a, b in zip(normal, to_camera)) < 0.0:
        return tuple(-value for value in normal)
    return normal


def directions(normal, tangent):
    """``(tangent, bitangent)`` of a front face. The viewer's world is the games' seen in
    a mirror (package_glb.uses_anno_1800_mesh_mirror), so the product turns round."""
    a, b = _unit(tangent, (1.0, 0.0, 0.0)), normal
    return a, (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def unpacked(stored, movie):
    """The normal in the sprite's own directions of one stored colour (0..1). A
    flipbook stores red and green only."""
    x, y, z = (2.0 * value - 1.0 for value in stored[:3])
    if movie:
        z = math.sqrt(1.0 - min(x * x + y * y, 1.0))
    return _unit((x, y, z), (0.0, 0.0, 1.0))


def turned(local, tangent, bitangent, normal, front=True):
    """*local* in the world. A square seen from behind turns its bitangent round."""
    side = 1.0 if front else -1.0
    return tuple(local[0] * tangent[r] + local[1] * side * bitangent[r] + local[2] * normal[r]
                 for r in range(3))


def _unit(v, fallback):
    length = math.sqrt(sum(value * value for value in v))
    return tuple(value / length for value in v) if length > 1e-9 else fallback
