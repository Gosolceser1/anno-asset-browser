"""Anno 117's image sharpening settings, read from the installed game.

Anno 117 runs AMD CAS (posteffect_fsr.fx, csAmdOldCasSharpenOnly) on the
scene-linear frame before tone mapping whenever no upscaler is active. The
installed Anno117.exe stores the filter strength in the pass constants at
0x142655017 (``mov dword [rdi+48h], imm32``; the analysed older build has the
same instruction at 0x142653EC7). The white point is a compiler define of the
shipped effects, and the edge threshold is a define of smaa.fx.
"""
from __future__ import annotations

from typing import NamedTuple

import engine_runtime
import shader_sources

GAME = "117"
PEAK_INSTRUCTION = (0x142655017, "c74748")   # address, instruction bytes before the value
SMAA_SOURCE = "data/shaders/fx/smaa.fx"


class SharpenSettings(NamedTuple):
    peak: float             # filter weight at full strength (negative)
    white_point: float      # nits of scene value 1.0
    edge_threshold: float   # luma contrast smaa.fx counts as an edge


def load_settings(install_root=None):
    """The game's sharpening settings, or None when one is NOT FOUND (logged)."""
    root = engine_runtime.installed_root(GAME, install_root)
    reader = engine_runtime.open_reader(GAME, root)
    peak = (reader.immediate_float(*PEAK_INSTRUCTION, "cas peak")
            if reader else None)
    white_point = shader_sources.compiled_define(GAME, "DEFAULT_HDR_WHITEPOINT")
    threshold = shader_sources.source_define(GAME, SMAA_SOURCE, "PARAM_THRESHOLD")
    try:
        return SharpenSettings(float(peak), float(white_point),
                               float(threshold.rstrip("fF")))
    except (TypeError, ValueError, AttributeError):
        shader_sources._log(
            "shader.sources", "Anno 117 sharpening is off: a setting was not found",
            level="WARN", code="NF-SHARPEN-117", peak=str(peak),
            white_point=str(white_point), threshold=str(threshold))
        return None
