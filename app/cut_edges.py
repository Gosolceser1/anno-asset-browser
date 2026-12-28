"""The edges where the exploded view itself cut a wall.

The games have no floors in their files: some floors are meshes of their own, others are
one wall that the viewer cut into stories (story_cuts). The cut edge is drawn in a colour
so nobody takes it for a part of the game's model. It is where the wall's triangles meet
the height of the cut, so it needs no closed mesh, and nothing inside is made up.
"""
from __future__ import annotations

import model_triangles
import triangle_faces

BESIDE = 0.001          # of the wall's height: the edge lies this far off the wall's end


def of(model, split):
    """piece -> for each height where it is cut, the ``((x, z), (x, z))`` lines
    along which its triangles meet that height. The leaves of a bush in the same
    mesh have none: with a line around each, it would only be a ball of lines."""
    if not split.stories:
        return {}
    infos = getattr(model, "material_info", None) or {}
    things = getattr(split, "things", None)     # a small thing is never cut
    whole = split.piece_of if things is None else things.numbers
    own = {piece: [] for piece in split.stories}
    for material, first, last in model_triangles.between(model, 0, len(model.triangles)):
        if (infos.get(material) or {}).get("plant_wind"):
            continue
        for number, piece in enumerate(whole[first:last], first):
            if piece in own:
                own[piece].append(number)
    return {piece: triangle_faces.of(model, numbers).crossings(split.stories[piece][0])
            for piece, numbers in own.items()}


def lines(edges, explosion):
    """The ``(from, to)`` lines of *edges* (see ``of``) where the stories are
    now: on both sides of every cut that is open and not faded."""
    found = []
    offsets, faded, split = explosion.offsets, explosion.faded, explosion.split
    for piece, own in edges.items():
        cuts, numbers = split.stories[piece]
        height = split.boxes[numbers[-1]].high[1] - split.boxes[piece].low[1]
        for cut, line, below, above in zip(cuts, own, numbers, numbers[1:]):
            if offsets[below] == offsets[above]:
                continue
            for number, side in ((below, BESIDE), (above, -BESIDE)):
                if not faded[number]:
                    found += _there(explosion, number, cut + side * height, line)
    return found


def _there(explosion, number, height, lines):
    """Where the *lines* across the story *number* at *height* are now. There are hundreds
    in each frame while the stories hang in the air, so what they share is worked out once."""
    x0, y0, z0 = explosion.offsets[number]
    if number not in getattr(explosion, "turns", ()):
        y0 += height
        return [((ax + x0, y0, az + z0), (bx + x0, y0, bz + z0)) for (ax, az), (bx, bz) in lines]
    zero, along_x, along_z = (
        [a + b + c for a, b, c in zip(point, explosion.turned(number, point), (x0, y0, z0))]
        for point in ((0.0, height, 0.0), (1.0, height, 0.0), (0.0, height, 1.0)))
    ox, oy, oz = zero
    xx, xy, xz = (a - b for a, b in zip(along_x, zero))
    zx, zy, zz = (a - b for a, b in zip(along_z, zero))
    return [((ox + ax * xx + az * zx, oy + ax * xy + az * zy, oz + ax * xz + az * zz),
             (ox + bx * xx + bz * zx, oy + bx * xy + bz * zy, oz + bx * xz + bz * zz))
            for (ax, az), (bx, bz) in lines]
