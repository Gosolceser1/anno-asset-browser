"""Anno 1800's numbers for the darkening and the bounced light around buildings.

PROVEN (Anno1800.exe): the manager's constructor 0x141e873e0 sets the strengths,
0x141e678a0 hands them to the shaders with the fading distance. A cell of the
volume starts with the ground's own occlusion in its lowest layer (0x141ef67f0),
gets every object's grid added (0x141ef6ae0) and is stored in signed bytes
(0x141ef74e0). 0x141e88e10 leaves out objects by a flag and by their height.
The menu's Lighting setting (0x14f8db900) switches the darkening on from its
second-best level and the bounced light at the best; the viewer shows the best.
"""
from __future__ import annotations

import functools
import struct

import debug_tools
import engine_runtime
import exe_instructions
import probe_shader_numbers
import probe_volume

GAME = "1800"

_I = exe_instructions.Instruction
_NUMBERS = {
    "ProbeStrength": _I("c78734010000????????c78738010000????????48c7873c010000????????",
                        0x141E87492, "<6xf6xf7xf"),
    "ProbeFading": _I("c787a0020000????????c787a4020000????????", 0x141E67E8D, "<6xf6xf"),
    "ProbeLayers": _I("4183fc??0f8c", 0x141EF7471, "<3xB2x"),
    "ProbeSkipFlag": _I("f74038????????0f85", 0x141E88FED, "<3xI2x"),
    "ProbeQuality": _I("668b0d????????6681f1????66898f94010000", 0x14F8DB9A9, "<10xH7x"),
}
_LOADS = {      # layout: (end of the load in the run, bytes it reads)
    "ProbeGround3": _I("f3440f100d????????", 0x141EF6896, ((9, 4),)),
    "ProbeGroundShare": _I("f3440f101d????????", 0x141EF68A9, ((9, 4),)),
    "ProbeGroundOne": _I("f3440f1035????????", 0x141EF68C7, ((9, 4),)),
    "ProbePacking": _I("0f2815????????0f281d????????", 0x141EF76A4, ((7, 16), (14, 16))),
    "ProbeLeastHeight": _I("f30f1005????????0f2fc1", 0x141E89008, ((8, 4),)),
    "ProbeQualityWord": _I("668b0d????????6681f1????66898f94010000", 0x14F8DB9A9, ((7, 2),)),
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
            _not_found("Anno1800.exe")
        return None
    found = {name: exe_instructions.operands(executable, name, wanted, _not_found)
             for name, wanted in _NUMBERS.items()}
    held = {name: exe_instructions.loads(executable, name, wanted, _not_found)
            for name, wanted in _LOADS.items()}
    if None in found.values() or None in held.values():
        return None
    strength, maximum, bounce = found["ProbeStrength"]
    three, share, one, least = (struct.unpack("<f", held[name][0])[0] for name in (
        "ProbeGround3", "ProbeGroundShare", "ProbeGroundOne", "ProbeLeastHeight"))
    ranges, steps = (struct.unpack("<4f", raw) for raw in held["ProbePacking"])
    word = struct.unpack("<H", held["ProbeQualityWord"][0])[0] ^ found["ProbeQuality"][0]
    return probe_volume.ProbeRules(
        game=GAME, strength=strength if word & 0xFF else 0.0, maximum=maximum,
        reflections=bool(word & 0xFF), bounce=bounce if word >> 8 else 0.0,
        fade=found["ProbeFading"],
        layers=found["ProbeLayers"][0], ranges=ranges, steps=steps[0], rounds_grids=False,
        ground=probe_volume.ground_values(three, share, one),
        skip_flag=found["ProbeSkipFlag"][0], least_height=least,
        offset=shader["offset"][0], lift=shader["lift"][0], boost=shader["boost"][0],
        bounce_shadow=(shader["radius"][0], int(shader["samples"][0])),
        random=(*shader["random_scale"], *shader["random_shift"]))
