"""What is known about some pieces of an exploded model, line by line: from its
CFG and model files, and measured on the model itself."""
from __future__ import annotations

from collections import Counter
from pathlib import PurePosixPath

import ifo_markers
from exploded_layers import rise
from exploded_layout import box_around

MOST_NAMES = 2          # of materials and textures; of more, only the largest is named
ON_THE_GROUND = 0.05    # units: what starts lower stands there
MEASURED = ("Size", "Triangles")        # what is worth saying of every object
AT_ONCE = ("Size", "Build area")        # and seen first where the game says nothing of it


def materials(names, pieces):
    """The numbers of the materials of *pieces*, the one with the most surface first."""
    surface = sum((names.surface[piece] for piece in pieces), Counter())
    return [material for material, _size in surface.most_common()]


def lines(model, split, names, pieces):
    """``((label, text, what a click copies), ...)`` about *pieces* of *split*;
    *names* is what exploded_labels.names_of found."""
    numbers = materials(names, pieces)
    infos = getattr(model, "material_info", None) or {}
    shown = [infos.get(material) or {} for material in numbers]
    box = box_around(split.boxes[piece] for piece in pieces)
    whole = box_around(split.boxes)
    bottom = box.low[1] - (whole.high[1] - rise(whole))     # not from a deep foundation
    triangles = f"{sum(names.triangles[piece] for piece in pieces):,}"
    found = (
        size(box),
        ("Starts at", f"{bottom:.1f} above the ground" if bottom > ON_THE_GROUND else ""),
        ("Triangles", triangles + (f" in {len(pieces)} pieces" if len(pieces) > 1 else "")),
        ("Materials", *_first([names.material_name(material) for material in numbers])),
        ("Textures", *_first([_stem(info.get("diffuse_path")) for info in shown])),
        ("Also", ", ".join(_kinds(shown))))
    return tuple(line for line in found if line[1])


def surface_triangles(model, split, pieces, material):
    """How many triangles of *material* a mesh has on *pieces*, which it may be placed on
    more than once."""
    counts = Counter()
    for start, count, placement in model.part_runs:
        if count and model.triangles[start][2] == material:
            there = Counter(_pieces_of(model, split, start, start + count))
            counts[placement] += sum(there[piece] for piece in pieces)
    return max(counts.values(), default=0)


def _pieces_of(model, split, start, stop):
    """The piece that each triangle from *start* to *stop* is on: of a wall that is cut,
    the story there."""
    there = split.piece_of[start:stop]
    if split.stories.keys().isdisjoint(there):
        return there
    return (split.story_at(piece, (a[1] + b[1] + c[1]) / 3)
            for piece, ((a, b, c), *_look) in zip(there, model.triangles[start:stop]))


def size(box, digits=1):
    """The line of how large *box* is."""
    wide, high, deep = (f"{b - a:.{digits}f}" for a, b in zip(box.low, box.high))
    return "Size", f"{wide} × {deep}, {f'{high} high' if float(high) else 'flat'}"


def build_area(model):
    """The line of the tiles that the object of *model* is built on, its .ifo to
    copy; nothing without one."""
    markers = getattr(model, "anno_ifo", None) or {}
    area = ifo_markers.build_area(markers)
    if area is None:
        return ()
    wide, deep = area
    return (("Build area", f"{wide:.4g} × {deep:.4g} tiles", markers.get("path", "")),)


def origin(split, pieces):
    """The line that tells a floor of the game's own meshes from one that only
    this view made, by cutting a wall."""
    made = {number for _cuts, numbers in split.stories.values() for number in numbers}
    return "Walls", ("cut by this view, one mesh in the game" if made.intersection(pieces)
                     else "as in the game, not cut")


def _first(names):
    """*names*, each once, for one line, and all of them to copy."""
    known = [name for name in dict.fromkeys(names) if name]
    text = (", ".join(known) if len(known) <= MOST_NAMES
            else f"{len(known)}, mostly {known[0]}")
    return text, "\n".join(known)


def _stem(path):
    return PurePosixPath((path or "").replace("\\", "/")).stem


def _kinds(infos):
    """What the files say these materials do, each once."""
    for said, keys in (("cloth in the wind", ("cloth", "cloth_sim")),
                       ("sways in the wind", ("plant_wind",)),
                       ("lies on the ground", ("terrain_decal",))):
        if any(info.get(key) for info in infos for key in keys):
            yield said
