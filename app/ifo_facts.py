"""What the card says of an object's .ifo besides the build area: the box the game
keeps it in, and the points that fire, damage or walkers use (ifo_markers)."""
from __future__ import annotations

import re
from collections import Counter

from clicked_facts import Line

BOX, POINT = "BoundingBox", "Dummy"
MOST_KINDS = 3          # of points named in the line; a click copies them all
LEAST_OUT = 0.05        # tiles: less than this out of the box is not worth a word
NUMBER = re.compile(r"[_\s]*\d+$")
KIND = re.compile(r"_?dummy_?", re.IGNORECASE)
JOINED = re.compile(r"(?<=[a-z])(?=[A-Z])")


def lines(model, pieces=()):
    """The Lines about the .ifo of *model*, whose closed pieces have the boxes *pieces*."""
    markers = getattr(model, "anno_ifo", None) or {}
    boxes = markers.get("boxes", ())
    found = [_bounds(box, pieces) for box in boxes if box["kind"] == BOX][:1]
    points = [box for box in boxes if box["kind"] == POINT]
    if points:
        mirrored = markers.get("mirrored")
        found.append(Line("Points in .ifo", _kinds(points),
                          "\n".join(_as_in_the_file(box, mirrored) for box in points)))
    return tuple(found)


def _bounds(box, pieces):
    wide, high, deep = (2.0 * half for half in box["extents"])
    text = f"{wide:.3g} × {deep:.3g}, {high:.3g} high"
    out = max((max(middle - half - piece.low[axis], piece.high[axis] - middle - half)
               for piece in pieces
               for axis, (middle, half) in enumerate(zip(box["pos"], box["extents"]))),
              default=None)
    if out is None or any(box["rot"][:3]):      # a turned box would need more than this
        return Line("Bounding box", text)
    return Line("Bounding box", text + (
        f"; the model is {out:.2g} outside" if out > LEAST_OUT else "; the model fits"))


def _kinds(points):
    """"4 fire, 3 damage impact, 3 riot and 9 more"."""
    ranked = Counter(kind_of(box["name"]) for box in points).most_common()
    shown = ", ".join(f"{count} {name}" for name, count in ranked[:MOST_KINDS])
    more = sum(count for _name, count in ranked[MOST_KINDS:])
    return shown + (f" and {more} more" if more else "")


def kind_of(name):
    """"FireDummy_103" is a "fire", "transporter_spawn" a "transporter spawn"."""
    short = KIND.sub(" ", NUMBER.sub("", name))
    return JOINED.sub(" ", short).replace("_", " ").strip().lower() or name


def _as_in_the_file(box, mirrored):
    """The view shows the x of the files mirrored."""
    x, y, z = box["pos"]
    return "{}\t{:.6g}, {:.6g}, {:.6g}".format(box["name"], (-x if mirrored else x) + 0.0, y, z)
