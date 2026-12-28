"""Anno 117's numbers for the soft darkening around buildings.

PROVEN (Anno117.exe; addresses of the analysed copy, the installed build has
them elsewhere): the manager's constructor 0x14ad44b50 sets the strengths and
0x142563a80 hands them to the shaders with the fading distance. A cell of the
volume starts with the ground's own occlusion in its lowest layer (0x142451080),
gets every grid added, which are kept in signed bytes (0x142450c80, 0x1424513c0),
and is stored in signed bytes again (0x142451cb0). 0x14ad46dd0 leaves out objects
by a flag and by their height. The Lighting setting (0x14a079c20) switches the
darkening on at its best level, and off when rays are traced instead; the
bounced light stays off at every level.
"""
from __future__ import annotations

import functools
import struct

import debug_tools
import engine_runtime
import exe_instructions
import probe_shader_numbers
import probe_volume

GAME = "117"

_I = exe_instructions.Instruction
_NUMBERS = {    # addresses: the installed build of 2026-12
    "ProbeMaximum": _I("be????????0335????????89b34c010000c78350010000????????",
                       0x14AEB769E, "<xI6x6x6xf"),
    "ProbeFading": _I("c78760020000????????c78764020000????????", 0x142565524, "<6xf6xf"),
    "ProbeLayers": _I("41ffc44183fc??0f8c????????4c8d9c24", 0x142452D8B, "<6xB10x"),
    "ProbeSkipFlag": _I("f7433c????????0f85????????c4c17a1086d8000000c5fa595354",
                        0x14AEC20DD, "<3xI20x"),
    "ProbeQuality": _I("66c781ec010000????c681ee010000??c781", 0x14A1E7CC1, "<7xH6xB2x"),
    "ProbeBounceOff": _I("c681ed010000??83796c", 0x14A1E7D81, "<6xB3x"),
}
_LOADS = {      # layout: (end of the load in the run, bytes it reads)
    "ProbeStrength": _I("be????????0335????????89b34c010000c78350010000????????",
                        0x14AEB769E, ((11, 4),)),
    "ProbeGround": _I("c5fa103d????????c441782943b8c57a1005????????c44178294ba8c44178295398"
                      "c44178295b88c57a101d????????c4417829ab68ffffffc57a102d????????",
                      0x142452271, ((8, 4), (22, 4), (65, 4))),
    "ProbeGrids": _I("c57a6f05????????c5fa6f3d????????", 0x142451E6E, ((8, 16), (16, 16))),
    "ProbePacking": _I("c5fa6f25????????c5fa6f2d????????", 0x142452EAB, ((8, 16), (16, 16))),
    "ProbeLeastHeight": _I("c5fa595354c5fa100d????????c5f82fca", 0x14AEC20F3, ((13, 4),)),
}


def _not_found(name, **fields):
    debug_tools.log("lighting", f"{name} NOT FOUND; no soft darkening around buildings",
                    level="WARN", code="NF-LIGHTING", name=name, game=GAME, **fields)


def read():
    """The ProbeRules, or None (reported) when a number is NOT FOUND."""
    return _read(engine_runtime.installed_root(GAME))


@functools.lru_cache(maxsize=2)
def _read(root):
    executable = engine_runtime.open_reader(GAME, root).executable
    shader = probe_shader_numbers.read(GAME, _not_found)
    if executable is None or shader is None:
        if executable is None:
            _not_found("Anno117.exe")
        return None
    found = {name: exe_instructions.operands(executable, name, wanted, _not_found)
             for name, wanted in _NUMBERS.items()}
    held = {name: exe_instructions.loads(executable, name, wanted, _not_found)
            for name, wanted in _LOADS.items()}
    if None in found.values() or None in held.values():
        return None
    # The strength is split in two numbers that the constructor adds.
    first, maximum = found["ProbeMaximum"]
    second, = struct.unpack("<I", held["ProbeStrength"][0])
    strength, = struct.unpack("<f", struct.pack("<I", (first + second) & 0xFFFFFFFF))
    three, share, one = (struct.unpack("<f", raw)[0] for raw in held["ProbeGround"])
    steps, ranges = (struct.unpack("<4f", raw) for raw in held["ProbePacking"])
    kept, step = (struct.unpack("<4f", raw) for raw in held["ProbeGrids"])
    if found["ProbeBounceOff"] != (0,):
        _not_found("ProbeBounceOff", value=found["ProbeBounceOff"])
        return None
    if kept != ranges or round(1.0 / step[0]) != steps[0]:
        _not_found("ProbeGrids", ranges=ranges, grids=kept)
        return None
    word, reflections = found["ProbeQuality"]
    return probe_volume.ProbeRules(
        game=GAME, strength=strength if word & 0xFF else 0.0, maximum=maximum,
        reflections=bool(reflections), bounce=0.0, fade=found["ProbeFading"],
        layers=found["ProbeLayers"][0], ranges=ranges, steps=steps[0], rounds_grids=True,
        ground=probe_volume.ground_values(three, share, one),
        skip_flag=found["ProbeSkipFlag"][0],
        least_height=struct.unpack("<f", held["ProbeLeastHeight"][0])[0],
        offset=shader["offset"][0], lift=shader["lift"][0], boost=shader["boost"][0],
        bounce_shadow=(shader["radius"][0], int(shader["samples"][0])),
        random=(*shader["random_scale"], *shader["random_shift"]))
