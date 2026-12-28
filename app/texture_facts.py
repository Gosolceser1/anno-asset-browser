"""How large the texture of a clicked part is, and how sharp it is there: what a
modder has to match so that a new part does not look finer or coarser than the
ones beside it."""
from __future__ import annotations

import math

import model_triangles
import triangle_faces
from shipped_picture import ShippedPicture

FLAT = 1e-12            # an area this small has no texture to speak of


def size(model, material):
    """``(wide, high)`` of the diffuse texture of *material* as the game ships it;
    None without one, or when the viewer had to convert it."""
    picture = (getattr(model, "embedded_textures", None) or {}).get(material)
    return (picture.width, picture.height) if isinstance(picture, ShippedPicture) else None


def density(model, material, bones=None):
    """The texture's pixels along one tile of the game's grid, on average over the
    first mesh with *material*; None when that is not known. *bones*: the joints'
    matrices now, for how large a joint makes the mesh."""
    pixels = size(model, material)
    run = pixels and next((run for run in getattr(model, "part_runs", None) or () if run[1]
                           and model_triangles.material_at(model, run[0]) == material), None)
    if not run:
        return None
    start, count, _placement = run
    known = _known(model)
    if run not in known:
        known[run] = _covered(model, start, count)
    covered, surface = known[run]
    grown = _scale(model, start * 3, bones)
    if surface < FLAT or covered < FLAT or not grown:
        return None
    return math.sqrt(covered * pixels[0] * pixels[1] / surface) / grown


def areas(model):
    """What ``density`` measures on *model* for each of its materials, for ``know``: on a mesh
    of a hundred thousand triangles a click would wait for it."""
    found, seen = {}, set()
    for run in getattr(model, "part_runs", None) or ():
        start, count, _placement = run
        material = model_triangles.material_at(model, start) if count else None
        if count and material not in seen:
            seen.add(material)
            found[run] = _covered(model, start, count)
    return found


def know(model, found):
    """*found* is what ``areas`` gave for *model*."""
    _known(model).update(found)


def _known(model):
    return model.__dict__.setdefault("_texture_areas", {})


def _scale(model, corner, bones):
    """How much larger the joints of *corner* make what they move."""
    skins = getattr(model, "vertex_skin", None)
    if not bones or not skins:
        return 1.0
    joints, weights = skins[corner]
    if not weights or max(weights) <= 0.0:
        return 1.0
    joint = joints[max(range(len(weights)), key=weights.__getitem__)]
    if joint >= len(bones):
        return 1.0
    m = bones[joint]
    volume = (m[0] * (m[5] * m[10] - m[6] * m[9]) - m[4] * (m[1] * m[10] - m[2] * m[9])
              + m[8] * (m[1] * m[6] - m[2] * m[5]))
    return abs(volume) ** (1 / 3)


def _covered(model, start, count):
    """How much of the texture and of the space *count* triangles from *start* on cover, those
    with a texture."""
    surface = getattr(model, "surface", None)
    blocks = list(surface.between(start, start + count)) if surface is not None else ()
    if blocks and all(block.primitive is not None for block, *_ends in blocks):
        numbers = [number for block, first, last in blocks if block.primitive.vertices.texture
                   for number in range(first, last)]
        if not numbers:
            return 0.0, 0.0
        flat = triangle_faces.on_texture(model, numbers)
        if flat is not None:
            ends = [len(numbers)]
            return flat.areas(ends)[0], triangle_faces.of(model, numbers).areas(ends)[0]
    return _areas(model.triangles[start:start + count])


def _areas(triangles):
    """The same of *triangles* themselves."""
    covered = surface = 0.0
    for points, uv, _material in triangles:
        if uv:
            covered += triangle_faces.facing([(u, v, 0.0) for u, v in uv])[1]
            surface += triangle_faces.facing(points)[1]
    return covered, surface
