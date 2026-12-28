"""Which of the engine's two clip pose paths a model's CFG selects.

Anno 1800 (PROVEN, ``docs/shared/engine/game-data-scan.md`` "Skeleton root renamed by the
clip"): ``0x141cac500`` poses a model either from a table baked when the clip
starts (``0x1423a9730``) or live from the keys (``0x142399c10`` /
``0x142399ea0``). The two differ for joints the clip does not name
(``rdm_skin.SkinRig``). The instance setter ``0x141caa3a0`` selects the baked
path unless one bit of the CFG's ``RenderPropertyFlags`` is set.

Anno 117 poses on the GPU with the live rule (PROVEN from its shipped source,
``data/shaders/fx/animation.fx``): a bone without a track samples as identity
(``UnpackTransformationData``) and ``csBlendBones`` multiplies every bone by
its parent. That source has no baked path.
"""
from __future__ import annotations

import re

_FLAGS = re.compile(r"<RenderPropertyFlags>\s*(-?\d+)\s*</RenderPropertyFlags>")
_LIVE_MASK_CACHE = {}


def live_pose_mask():
    """The ``RenderPropertyFlags`` bit that selects the live path, or None.

    ``shr eax, imm8`` in the setter gives the bit; the MAIN reader's
    ``and dword [rbx+0x38], imm32`` must let it through.
    """
    if "1800" not in _LIVE_MASK_CACHE:
        import engine_runtime
        reader = engine_runtime.open_reader("1800", engine_runtime.installed_root("1800"))
        shift = reader.immediate(0x141caa3c2, "c1e8", 1, "LivePoseFlagShift")
        kept = reader.immediate(0x141cc5e80, "816338", 4, "RenderPropertyFlagsMask")
        _LIVE_MASK_CACHE["1800"] = (
            None if shift is None or kept is None else (1 << shift) & kept)
    return _LIVE_MASK_CACHE["1800"]


def render_flags(cfg_text):
    """The ``RenderPropertyFlags`` number of a CFG, or None without the tag."""
    flags = _FLAGS.search(cfg_text or "")
    return int(flags.group(1)) if flags else None


def uses_live_pose(cfg_text=""):
    """True when the game poses this CFG's clips live instead of from a table.

    Without a CFG, or without a readable executable (reported as
    NF-ENGINE-CONSTANT), 1800 takes the setter's own default: the baked path.
    """
    import shader_sources
    if shader_sources.current_game() == "117":
        return True
    flags = render_flags(cfg_text)
    return flags is not None and bool(flags & (live_pose_mask() or 0))
