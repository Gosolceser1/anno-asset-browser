"""What else breaks off a building of Anno 117: roof tiles and splinters of its beams.

The game has both as single things, but only inside its own ruins, which give them their
materials: tiles lie about the Roman ruins, broken beams and long splinters about the Celtic
ones. They are picked there by the name of their texture.

A Celtic house with a thatched roof has no tiles to lose. What a piece is made of is read from the
names of its own textures: tiles fly off a roof with those very tiles, splinters off what has wood
in it. That rule is the viewer's.
"""
from __future__ import annotations

import single_things

_KIT = "data/base/graphics/library/modular_level_kits/generic/"
TILE, SPLINTER = "tile", "splinter"
SOURCES = (
    (TILE, f"{_KIT}generic_roman_ruins/roman_ruin_02.cfg"),
    (SPLINTER, f"{_KIT}generic_celtic_ruins/ruin_11.cfg"),
)
# Words in the game's names of textures: that of the thing itself, those of what it breaks off.
OWN = {TILE: "terracotta_shingles", SPLINTER: "wood"}
OFF = {TILE: ("terracotta_shingles",), SPLINTER: ("wood", "beam", "plank", "thatch")}
MOST = {TILE: 3, SPLINTER: 6}               # different ones of each
BEAMS = 3               # of each of the game's own models of debris


def pieces(stuff, model):
    """Up to MOST models of the single things of that *stuff* in *model*, a GlbModel."""
    made_of = {number for number, info in model.material_info.items()
               if OWN[stuff] in textures_name(info)}
    found = sorted(single_things.joined(
        [triangle for triangle in model.triangles if triangle[2] in made_of]),
        key=len, reverse=True)
    step = max(1, len(found) // MOST[stuff])
    return [single_things.alone(model, own) for own in found[::step][:MOST[stuff]]]


def beams(model):
    """Up to BEAMS models of the single beams of *model*, one of the game's own debris. Whole
    ones are grids of beams that touch: in the air they looked like black combs."""
    found = sorted(single_things.joined(model.triangles), key=len, reverse=True)
    step = max(1, len(found) // BEAMS)
    return [single_things.alone(model, own) for own in found[::step][:BEAMS]]


def textures_name(info):
    """The name of the texture of a material, of whom *info* is GlbModel.material_info."""
    return str(info.get("diffuse_path") or "").lower().rsplit("/", 1)[-1]


def breaks_off(stuff, names):
    """Whether something of that *stuff* breaks off a piece with textures of these *names*;
    *stuff* None: a stone, which does off all."""
    return stuff is None or any(word in name for word in OFF[stuff] for name in names)
