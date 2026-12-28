"""Anno 117's ambient occlusion numbers, and which materials take part in it.

The darkening itself is the game's ``ambient_ssao.fx`` (ssao_shader_117). PROVEN
(Anno117.exe; addresses of the analysed copy, the installed build has them
elsewhere): the settings constructor 0x1422a6e74, the Lighting levels 0x14a079c20
(the best one is read: a larger radius, full size), the constant buffer writer
0x1423d6ce0 and the jitter generator 0x1423d6950. The camera's near distance is
its constructor's (0x14ad3b940), its far one the ViewDistance setting
(0x1422c0449). A number that is NOT FOUND is reported and turns the effect off.
"""
from __future__ import annotations

import functools
import struct
from dataclasses import dataclass
from xml.etree import ElementTree

import debug_tools
import engine_runtime
import exe_instructions
import gbuffer_effects_117
import occlusion_numbers
import shader_sources

GAME = "117"
_SETTINGS_FILE = "data/base/config/engine/enginesettings/default.xml"

_I = exe_instructions.Instruction
_NUMBERS = {    # addresses: the installed build of 2026-12
    # mov [settings+0x19c..0x1c4]: the 64-bit store at +0x1ac also clears +0x1b0.
    "OcclusionSettings": _I(
        "c7879c010000????????c787a0010000????????c787a4010000????????c787a8010000????????"
        "48c787ac010000????????c787b4010000????????c787b8010000????????"
        "c787bc010000????????c787c0010000????????c787c4010000????????",
        0x1422A7FA4, "<6x4x6xf6xf6xf7xf6xf6xf6xf6xf6xf"),
    "OcclusionQuality": _I(
        "c68198010000??4183e8010f84????????c78148010000????????c781c8010000????????"
        "c781cc010000????????c781d0010000????????c7819c010000????????c681d8010000??"
        "c681fc010000??4183f80174??c78140010000????????66c78144010000????c781d4010000????????",
        0x14A1E7C4D, "<6xB4x6x10x6xI6xI6xI6xf6xB7x4x2x10x9x6xI"),
    "OcclusionCameraNear": _I(
        "c781a4010000db0f493fc781a8010000????????c781ac010000????????", 0x14AE96955,
        "<10x6xf10x"),
    "OcclusionJitter": _I(
        "b9????????c5782948b8c5782950a8e8????????488b35????????488d9d24010000"
        "c57b100d????????c57a1015????????bf????????", 0x1423D7AC6, "<xI29x8x8xxI"),
    "OcclusionRandom": _I("694828????????81c1????????894828c1e9??81e1????????",
                          0x155C6EEB9, "<3xI2xI3x2xB2xI"),
}
_LOADS = {      # layout: (end of the load in the run, bytes it reads)
    "OcclusionFactors": _I(
        "c57a1005????????c5fa1035????????488b15????????c5fa102d????????"
        "c57a100d????????c5fa1025????????", 0x1423D7EC1,
        ((8, 4), (16, 4), (31, 4), (39, 4), (47, 4))),
    "OcclusionMinusTwo": _I("c5ba5ed8c5e2590d????????c5ea58c2", 0x1423D7F5A, ((12, 4),)),
    "OcclusionRadiusScale": _I("c5fa10829c010000c5fa590d????????c5b25fd1", 0x1423D7F95,
                               ((16, 4),)),
    "OcclusionForeground": _I("c5fa1082c0010000c5fa5989b4000000c5f2590d????????",
                              0x1423D7FE0, ((24, 4),)),
    "OcclusionBackground": _I("c5fa1082c4010000c5fa5989b4000000c5f2590d????????",
                              0x1423D8020, ((24, 4),)),
    "OcclusionPowerMax": _I("c5fa100d????????c5f2c2c501c4e3514ac100", 0x1423D805D, ((8, 4),)),
    "OcclusionNearDepth": _I("c5f25992b0010000c5ea5905????????", 0x1423D80DF, ((16, 4),)),
    "OcclusionFarDepth": _I("c5f25992b4010000c5ea591d????????", 0x1423D810F, ((16, 4),)),
    "OcclusionLargeScale": _I("c5fa100d????????c5f828b42480000000c5d259d2", 0x1423D8192,
                              ((8, 4),)),
    "OcclusionTurn": _I(
        "c5782948b8c5782950a8e8????????488b35????????488d9d24010000"
        "c57b100d????????c57a1015????????", 0x1423D7ACB, ((37, 8), (45, 4))),
}
_SETTINGS = ("bias", "power", "sharpness", "near_sharpness", "far_depth", "small_scale",
             "large_scale", "foreground", "background")


@dataclass(frozen=True)
class OcclusionRules(occlusion_numbers.OcclusionNumbers):
    """The numbers of 0x1423d6ce0, and the materials that take part."""

    def way(self, info, alpha):
        """How a material is drawn into the depth and normals the occlusion is
        computed from (gbuffer_effects_117), None when it is not.

        *alpha* is the material's glTF alpha mode. A model that blends is drawn
        later, with the transparent things; decals blend into the normals.
        """
        found = gbuffer_effects_117.way((info or {}).get("shader_effect"))
        if found == gbuffer_effects_117.FILLS and alpha == "BLEND":
            return None
        return found

    def receives(self, info, alpha):
        """Whether a material's light takes the occlusion: all that is lit from
        the surface pictures, and of the rest what does not switch it off. A
        model that blends does (functions_pbr.fxh SetModelPbrBrdfFlags)."""
        if self.way(info, alpha):
            return True
        if gbuffer_effects_117.way((info or {}).get("shader_effect")):
            return False
        effect = (info or {}).get("shader_effect")
        defines = shader_sources.effect_defines(GAME, effect) if effect else None
        return defines is not None and "DISABLE_SSAO_SAMPLING" not in defines


def _not_found(name, **fields):
    debug_tools.log("lighting", f"{name} NOT FOUND; no fine darkening in corners",
                    level="WARN", code="NF-LIGHTING", name=name, game=GAME, **fields)


def rules(install_root=None):
    """The :class:`OcclusionRules`, or None (reported) when a number is NOT FOUND."""
    return _read(install_root or engine_runtime.installed_root(GAME))


@functools.lru_cache(maxsize=2)
def _read(root):
    executable = engine_runtime.open_reader(GAME, root).executable
    if executable is None:
        _not_found("Anno117.exe")
        return None
    found = {name: exe_instructions.operands(executable, name, wanted, _not_found)
             for name, wanted in _NUMBERS.items()}
    held = {name: exe_instructions.loads(executable, name, wanted, _not_found)
            for name, wanted in _LOADS.items()}
    far = _view_distance()
    if None in found.values() or None in held.values() or far is None:
        return None
    on, directions, steps, kernel, radius, adaptive, shrunk = found["OcclusionQuality"]
    if not on or shrunk != 1:
        _not_found("OcclusionQuality", switched_on=on, downsampling=shrunk)
        return None

    def number(name, place=0):
        return struct.unpack("<f", held[name][place])[0]

    fifth = number("OcclusionForeground")
    if number("OcclusionFarDepth") != fifth:
        _not_found("OcclusionFarDepth", value=number("OcclusionFarDepth"), wanted=fifth)
        return None
    settings = dict(zip(_SETTINGS, found["OcclusionSettings"]))
    # The near sharpness store is 64 bits wide: its upper half is near_depth.
    seed, rows = found["OcclusionJitter"]
    multiplier, increment, shift, mask = found["OcclusionRandom"]
    random_range, = struct.unpack("<d", held["OcclusionTurn"][0])
    counts = {"seed": seed, "rows": rows, "multiplier": multiplier, "increment": increment,
              "shift": shift, "mask": mask, "directions": directions}
    return OcclusionRules(
        settings={**settings, "radius": radius, "near_depth": 0.0,
                  "camera_near": found["OcclusionCameraNear"][0]},
        literals={
            **{name: number("OcclusionFactors", place) for place, name in enumerate(
                ("one", "four", "minus_one", "epsilon", "half"))},
            "minus_two": number("OcclusionMinusTwo"),
            "radius_scale": number("OcclusionRadiusScale"), "fifth": fifth,
            "two_fifths": number("OcclusionBackground"),
            "power_max": number("OcclusionPowerMax"),
            "near_depth_scale": number("OcclusionNearDepth"),
            "large_factor": number("OcclusionLargeScale")},
        directions=directions, steps=steps, kernel=kernel, adaptive=bool(adaptive),
        jitter=occlusion_numbers.jitter(counts, number("OcclusionTurn", 1), random_range),
        camera_far=far)


def _view_distance():
    """Camera far distance of the settings file's highest level, or None."""
    text = shader_sources.source_text(GAME, _SETTINGS_FILE)
    try:
        levels = [level for level in ElementTree.fromstring(text or "").find("ViewDistance")
                  if level.tag.startswith("QualityLevel")]
        best = max(levels, key=lambda level: int(level.tag[len("QualityLevel"):]))
        return float(best.findtext("ViewDistance"))
    except (ElementTree.ParseError, TypeError, ValueError, AttributeError):
        _not_found("ViewDistance", path=_SETTINGS_FILE)
        return None
