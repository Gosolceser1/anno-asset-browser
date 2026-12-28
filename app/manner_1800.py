"""How the buildings of Anno 1800 break and are put together (manner.Manner).

PROVEN, read from the files: properties.xml, FloorStackOwner, DestructionDelayPerFloor: a tall
house goes floor by floor, that many milliseconds apart. shared_destruction_object_01_death01.rdm
is the game's film of debris that is thrown up and falls: how fast comes from there.
INFERRED: that the floors go from the top down; the exe was not asked.
VIEWER'S CHOICE: long splinters and many of them, that let go easily, and pieces that hang from
the rope of a crane and hop a little: brick, timber and iron.
"""
from __future__ import annotations

import re

import rdm_animation
from assembly_ways import PULL
from manner import Manner, not_found, throws

FILM = "data/graphics/effects/debris/anims/shared_destruction_object_01_death01.rdm"
DEFAULTS = "data/config/export/main/asset/properties.xml"
_DELAY = re.compile(rb"<DestructionDelayPerFloor>\s*(\d+)\s*</DestructionDelayPerFloor>")
RESTS = 0.02            # of its fall: so near to its lowest place it is on the ground


def read(read_entry):
    """The Manner; *read_entry* gives the bytes of a file of the game."""
    return Manner("1800", _thrown(read_entry), _by_floors(read_entry), chunks=9, slim=2.4,
                  cracked=0.7, bends=0.03, tears=0.07, shatters=0.22, rubs=0.42, swings=0.16,
                  unhurried=0.9)


def _by_floors(read_entry):
    try:
        found = _DELAY.search(read_entry(DEFAULTS))
    except (KeyError, OSError, ValueError):
        found = None
    if found is None:
        not_found("delay between the floors of a house that comes down", path=DEFAULTS)
        return None
    return int(found[1]) / 1000.0


def _thrown(read_entry):
    try:
        clip = rdm_animation.parse_animation(read_entry(FILM))
    except (KeyError, OSError, ValueError) as exc:
        not_found("film of falling debris", path=FILM, reason=str(exc)[:200])
        return ()
    return throws([flight for track in clip.tracks if (flight := _flight(track))], PULL)


def _flight(track):
    """The moments of one piece until it is down."""
    moments = list(zip(track.times, track.translations, track.rotations))
    if len(moments) < 3:
        return None
    low = min(place[1] for _at, place, _turn in moments)
    top = max(range(len(moments)), key=lambda number: moments[number][1][1])
    near = low + RESTS * (moments[top][1][1] - low)
    down = next(number for number in range(top, len(moments)) if moments[number][1][1] <= near)
    return moments[:down + 1] if down else None
