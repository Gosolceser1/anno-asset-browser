"""How the buildings of Anno 117 break and are put together (manner.Manner).

PROVEN, read from the files: collapsing_building_small_01.cfg plays a film of 79 broken pieces
(debris_collapsing_small_01, see vertex_animation_117); how they are thrown comes from there. All
of them go within a tenth of a second, so nothing falls floor by floor, and the game has no such
number either (Anno 1800 has). They turn slowly.
VIEWER'S CHOICE: large blocks that hold together, and that are set down slowly and do not hop,
for the houses are built of stone.
"""
from __future__ import annotations

import re

import vertex_animation_117
from assembly_ways import PULL
from manner import Manner, not_found, throws

FILM = "data/base/graphics/library/effects/earth/collapsing_building_small_01.cfg"


def read(read_entry):
    """The Manner; *read_entry* gives the bytes of a file of the game."""
    return Manner("117", _thrown(read_entry), chunks=6, cracked=0.3, bends=0.07, tears=0.14,
                  shatters=0.42, rubs=0.65, hops=0.0, unhurried=1.2)


def _thrown(read_entry):
    try:
        flights = _flights(read_entry)
    except (KeyError, OSError, ValueError) as exc:
        not_found("film of a collapsing building", path=FILM, reason=str(exc)[:200])
        return ()
    return throws(flights, PULL)


def _flights(read_entry):
    text = read_entry(FILM).decode("utf-8", "replace")

    def field(name):
        found = re.search(rf"<{name}>([^<]*)</{name}>", text)
        return found[1] if found else ""
    piece = vertex_animation_117.record(field)
    if piece is None:
        raise ValueError("it has no pieces that fly")
    pictures = [vertex_animation_117.picture(read_entry(piece[role]))
                for role in ("position", "rotation")]
    if None in pictures:
        raise ValueError("its pictures cannot be read")
    return vertex_animation_117.flights(piece, *pictures)
