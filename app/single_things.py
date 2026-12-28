"""Single things out of a model of many: what of it is joined corner to corner, and a model of
one of them alone. For both games; which models and which things is for rubble_1800, rubble_117.
"""
from __future__ import annotations

from types import SimpleNamespace

ROUNDED = 4             # digits: corners this near are one


def joined(triangles):
    """The *triangles* that are joined corner to corner, a list for each thing."""
    own, at = [], {}
    for triangle in triangles:
        places = {tuple(round(value, ROUNDED) for value in corner) for corner in triangle[0]}
        met = {id(at[place]): at[place] for place in places if place in at}
        group = next(iter(met.values()), None)
        if group is None:
            group = ([], set())
            own.append(group)
        for other in list(met.values())[1:]:
            group[0].extend(other[0])
            group[1].update(other[1])
            for place in other[1]:
                at[place] = group
            other[0].clear()
        group[0].append(triangle)
        group[1].update(places)
        for place in places:
            at[place] = group
    return [found for found, _places in own if found]


def alone(model, triangles):
    """What figures.figure needs of a GlbModel, with only these *triangles*."""
    used = {triangle[2] for triangle in triangles}
    images = getattr(model, "embedded_textures", None) or {}
    return SimpleNamespace(
        triangles=triangles, vertex_skin=None, skin=None,
        embedded_textures={name: image for name, image in images.items() if name in used},
        material_factors=getattr(model, "material_factors", None),
        material_alpha=getattr(model, "material_alpha", None))
