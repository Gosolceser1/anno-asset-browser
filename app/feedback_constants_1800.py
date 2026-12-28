"""Numbers of Anno 1800's feedback actors, read from the installed Anno1800.exe.

Movement of people, animals and vehicles is planned by two functions of the
exe (feedback_motion.py): 0x141c16820 for assets with ForcePrimitiveMovement
and 0x141c17090 for all others. Each entry names the instruction that loads
the number and the bytes in front of it; a mismatch is reported as NOT FOUND
and leaves the game without a 1800 plan.
"""
from __future__ import annotations

from types import SimpleNamespace

import engine_runtime

GAME = "1800"

# name -> (instruction, bytes before the RIP-relative address of the float).
_FLOATS = {
    "milliseconds": (0x141BDF7BC, "f30f5905"),
    "two_pi": (0x141C16A2E, "f30f103d"),
    "radians": (0x14402C065, "f30f101d"),
    "primitive_merge": (0x141C168B0, "f30f101d"),
    "merge": (0x141C17176, "f30f101d"),
    "speed_limit": (0x141C17121, "f30f1005"),
    # Planner A, start turn.
    "start_turn_angle": (0x141C17410, "0f2f3d"),
    "full_movement": (0x141C17428, "f30f1005"),
    "movement_percent": (0x141C17516, "f30f5935"),
    "movement_floor": (0x141C1751E, "f30f101d"),
    # Way point push 0x141c1aed0.
    "push_mean": (0x141C1B027, "f3440f5e15"),
    "push_seconds": (0x141C1B03B, "0f2f3d"),
    "push_angle": (0x141C1B048, "0f2f05"),
    "push_share": (0x141C1B055, "f30f1005"),
    # Corner arcs.
    "corner_leg": (0x141C177E1, "f3440f100d"),
    "fold_dot": (0x141C17A72, "0f2f0d"),
    "straight_dot": (0x141C17A7F, "f30f1005"),
    "straight_leg": (0x141C17AA7, "f30f1005"),
    "half": (0x141C17ACB, "f30f1035"),
    "corner_floor": (0x141C17B22, "f3440f101d"),
    "parallel": (0x141C17C72, "f30f1005"),
    "quarter_turn": (0x141C17E5F, "f30f1005"),
    # Acceleration and braking.
    "blend_next": (0x141C1835C, "f3440f100d"),
    "blend_own": (0x141C18365, "f3440f1005"),
    "blend_first": (0x141C1836E, "f3440f1015"),
    "short_segment": (0x141C1A2D8, "f30f100d"),
    "ramp_slack": (0x141C1A7D3, "f30f1005"),
    # Heading smoothing and end turn.
    "smooth_seconds": (0x141C1855E, "f3440f1015"),
    "smooth_floor": (0x141C18567, "f3440f101d"),
    "end_turn": (0x141C18A28, "f30f100d"),
    "fade_rate": (0x14403557A, "f3440f100d"),
    # Random numbers (feedback_random_1800).
    "share_range": (0x141E20BBE, "f30f1035"),
    "share_bits": (0x141E20BCE, "f30f100d"),
}
# name -> (instruction, bytes before the immediate, its size).
_INTEGERS = {
    "arc_step_low": (0x141C17697, "41bc", 4),
    "arc_step_medium": (0x141C176BC, "41bc", 4),
    "arc_step_high": (0x141C176B4, "41bc", 4),
    "arc_samples_min": (0x141C17D5A, "bf", 4),
    "arc_samples_max": (0x141C17D64, "b8", 4),
    "show_wait_ms": (0x144032392, "be", 4),
    "event_ms": (0x144032397, "b8", 4),
    "fade_ms": (0x144035557, "488d88", 4),
    "crossfade_ms": (0x140ED768C, "c7442438", 4),
    "percent": (0x140ED4B49, "ba", 4),           # the CreateChance roll
    "sure_percent": (0x14402DCD8, "ba", 4),      # a branch that needs no roll
    "accepted_states": (0x140D568C4, "ba", 4),   # bits: states every .fc accepts
    # Seeding loop of the feedback generator (constructor 0x14402abf0).
    "seed_shift": (0x14402AE52, "c1e9", 1),
    "seed_factor": (0x14402AE57, "69c9", 4),
    "seed_words": (0x14402AE6A, "4881fb", 4),
}
# The weight a fading clip starts at and falls to (an immediate float).
_BLEND_FLOOR = (0x141DBC9D1, "c74044")

_CACHE = {}


def constants(install_root=None):
    """The numbers as attributes, or None when one is NOT FOUND."""
    root = install_root or engine_runtime.installed_root(GAME)
    if root not in _CACHE:
        _CACHE[root] = _read(engine_runtime.open_reader(GAME, root))
    return _CACHE[root]


def _read(reader):
    def label(name):
        return "Feedback" + name.title().replace("_", "")

    values = {name: reader.rip_float(at, form, label(name))
              for name, (at, form) in _FLOATS.items()}
    values.update({name: reader.immediate(at, form, size, label(name))
                   for name, (at, form, size) in _INTEGERS.items()})
    values["blend_floor"] = reader.immediate_float(*_BLEND_FLOOR, label("blend_floor"))
    return None if None in values.values() else SimpleNamespace(**values)
