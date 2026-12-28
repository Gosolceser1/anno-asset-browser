"""What the RENDERFLAG_TRANSFORM of an Anno 117 entry does to a cloth: a sail that
is taken in, or one that blows by itself.

PROVEN in Anno117.exe (addresses of the analysed copy):

* while its Conditions hold, the step (0x1424c8b70) adds its ``Flags`` to the draw
  flags of the entry. A FILE hands its own on to every part of the file it places
  (0x14232b720). Of the kinds that ships are made of only cloths look at the two
  bits below: the models' loop asks for another one (0x1424ba660);
* one bit takes the sail in (0x14231b67d). In two seconds it shrinks to the line
  between its two marked corners (0x142319ba0, 0x14231aaf0), and then it is no
  longer drawn. A cloth without such a line stays as it is. The marks are the first
  two vertices with a bit up in the first byte of their colour (0x142309b5e);
* the other bit (0x14231b791) makes a cloth whose file has ``AllowLocalWind`` blow
  along its ``LocalWindDirection``, whatever the weather does (cloth_117).

In the shipped files 68 CFGs have the step. The ten meshes that can be taken in
all have their two marks at the ends of the yard, and no sequence changes the bits
while it runs. So a sail is in or out for a whole sequence, and the viewer shows it
as it is after those two seconds.
"""
from __future__ import annotations

from typing import NamedTuple

import cfg_text
import engine_runtime
import exe_instructions
import transform_steps

GAME = "117"
STEP = "RENDERFLAG_TRANSFORM"
OWN_WIND = "own_wind"       # of a CFG entry and a clothSim record: it blows by itself
_ANY = "????????"
_WANTED = {
    # shr edx, number of the bit
    "taken_in": exe_instructions.Instruction(
        "8b5638c1ea??80e201807e28??76??32d2", 0x14231C7AD, "<5xB11x"),
    # shl edx, way; ... and edx, the bit moved that way
    "own_wind": exe_instructions.Instruction(
        f"8b5638c5fa104e24448b4644c1e2??410fbaf01fc5fb1183d0000000c5f810460c8983d8000000"
        f"8b830801000033d081e2{_ANY}", 0x14231C8C1, "<14xB34xI"),
    # test cl, bit
    "mark": exe_instructions.Instruction(
        "f6c1??74??83fe0273??488d0c76ffc6", 0x14230AC8E, "<2xB13x")}
_CACHE = {}


class Bits(NamedTuple):
    taken_in: int       # of the draw flags
    own_wind: int       # the same
    mark: int           # of a vertex colour's first byte


def bits(install_root=None):
    """The Bits of the installed exe, or None (reported once)."""
    root = engine_runtime.installed_root(GAME, install_root)
    if root not in _CACHE:
        found = exe_instructions.read_all(GAME, _WANTED, _not_found, root)
        _CACHE[root] = found and Bits(
            1 << found["taken_in"][0], found["own_wind"][1] >> found["own_wind"][0],
            found["mark"][0])
    return _CACHE[root]


def _not_found(name, **fields):
    engine_runtime._log("cloth", f"Anno 117 sail bit {name} NOT FOUND; sails hang out and "
                        "blow in the weather", level="WARN", code="NF-SAILS-117",
                        name=name, **fields)


def draw_flags(block, raised, handed=0):
    """The draw flags of the entry *block* while the condition bits *raised* are up.
    *handed*: those of the FILE that the entry's own file is placed by."""
    if STEP not in block:
        return handed
    state = transform_steps.drawn_state(block, raised)
    for config in cfg_text.transform_configs(block):
        if transform_steps.kind_of(config) == STEP and transform_steps.runs(config, state):
            handed |= cfg_text.condition_bits(cfg_text.cfg_field(config, "Flags"))
    return handed


def hidden_reason(flags, mesh):
    """Why a cloth with the draw *flags* is not drawn, or "". *mesh*(): its
    rdm_mesh.RdmMesh, or None when it does not read."""
    found = bits() if flags else None
    if found is None or not flags & found.taken_in or not _has_line(mesh(), found.mark):
        return ""
    return f"{STEP} {found.taken_in}: the sail is taken in"


def blows_by_itself(block, flags):
    """Whether the cloth *block* with the draw *flags* makes its own wind."""
    found = bits() if flags else None
    return (found is not None and bool(flags & found.own_wind)
            and bool((cfg_text.cloth_record(block) or {}).get("allow_local_wind")))


def _has_line(mesh, mark):
    """Whether two vertices of *mesh* that lie apart are marked."""
    colours = (mesh and mesh.colors) or b""
    marked = [at // 4 for at in range(0, len(colours), 4) if colours[at] & mark][:2]
    ends = {tuple(mesh.positions[vertex * 3:vertex * 3 + 3]) for vertex in marked}
    return len(ends) == 2
