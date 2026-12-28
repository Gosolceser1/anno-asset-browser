"""Numbers and names of Anno 117's feedback actors, read from the installed
Anno117.exe.

Its own spawner, loop player and planner (0x143c2d470, 0x144576c00,
0x1404ec3d0) were traced in that program; nothing here comes from Anno 1800.
Each entry names the instruction that loads the number and the bytes in front
of it; a mismatch is reported as NOT FOUND and leaves the game without a plan.
"""
from __future__ import annotations

import struct
from types import SimpleNamespace

import engine_runtime
import sequence_events

GAME = "117"

# name -> (instruction, bytes before the RIP-relative address of the float).
_FLOATS = {
    "milliseconds": (0x1404C5F12, "c5fa5905"),
    "two_pi": (0x1404EC618, "c5fa1035"),
    "radians": (0x14456D27B, "c5fa1015"),
    "primitive_merge": (0x1404EC49A, "c5fa1015"),
    "merge": (0x1404ED7F2, "c5fa1015"),
    "speed_limit": (0x1404ED78A, "c5fa1005"),
    # Planner with acceleration, start turn.
    "start_turn_angle": (0x1404EDADA, "c5f82f3d"),
    "full_movement": (0x1404EDAE8, "c5fa1005"),
    "movement_percent": (0x1404EDBFD, "c5f25905"),
    "movement_floor": (0x1404EDC05, "c5fa1015"),
    # Way point push 0x1404f0b20.
    "push_mean": (0x1404F0C8B, "c5f25e0d"),
    "push_seconds": (0x1404F0C97, "c5f82f05"),
    "push_angle": (0x1404F0CAE, "c5f82f1d"),
    "push_share": (0x1404F0CC0, "c5fa1005"),
    # Corner arcs.
    "corner_leg": (0x1404EDE4B, "c5fa1005"),
    "fold_dot": (0x1404EE084, "c5f82f0d"),
    "straight_dot": (0x1404EE08E, "c5fa1025"),
    "straight_leg": (0x1404EE0BC, "c5fa1005"),
    "half": (0x1404EFF88, "c57a102d"),
    "corner_floor": (0x1404EE2E1, "c5fa1005"),
    "quarter_turn": (0x1404EE4A8, "c5fa100d"),
    # Acceleration and braking.
    "blend_own": (0x1404EE76C, "c57a1005"),
    "blend_first": (0x1404EE774, "c57a101d"),
    "short_segment": (0x1404EFF32, "c5fa1005"),
    "ramp_slack": (0x1404F0429, "c5fa1005"),
    # Heading smoothing and end turn.
    "smooth_seconds": (0x1404EE996, "c57a101d"),
    "smooth_floor": (0x1404EE99E, "c57a1025"),
    "end_turn": (0x1404EF1DB, "c5fa100d"),
    "fade_rate": (0x144577BDF, "c57a100d"),
    "old_speed_share": (0x14457223E, "c5fa5905"),   # SpeedFactor -> SpeedFactorF
    "no_floor": (0x142D2634C, "c57a102d"),          # a floor cell without height
    # Random numbers (feedback_random_117).
    "share_step": (0x14456CA5D, "c5fa591d"),
    "weight_top": (0x140458B6E, "c5fa5e0d"),
}
# name -> (instruction, bytes before the immediate, its size).
_INTEGERS = {
    "arc_step": (0x1404EDD58, "ba", 4),
    "arc_samples_min": (0x1404EE387, "41be", 4),
    "arc_samples_max": (0x1404EE394, "41be", 4),
    "show_wait_ms": (0x1445752B2, "bd", 4),
    "event_ms": (0x1445752BA, "b8", 4),
    "fade_ms": (0x144577BBB, "488d88", 4),
    "crossfade_ms": (0x143C31146, "c7442438", 4),
    "percent": (0x143C2D58D, "486bc1", 1),          # the CreateChance roll
    "sure_percent": (0x15215BA14, "41833b", 1),     # a branch that needs no roll
    "accepted_states": (0x1437235B6, "b8", 4),      # bits: states every .fc accepts
    "music_hall": (0x143725399, "66837810", 1),     # position in the GUIType names
    # Seeding loop of the feedback generator (constructor 0x14456c070 on).
    "seed_shift": (0x14456C2B2, "c1e9", 1),
    "seed_factor": (0x14456C2B7, "69c9", 4),
    "seed_words": (0x14456C2CA, "4881fb", 4),
    "share_shift": (0x14456CA55, "c1e8", 1),
    # The generator behind the choice of a sequence event.
    "event_seeds": (0x144572BF1, "4869d1", 4),
    "weight_steps": (0x140458B5E, "4869c1", 4),
    "ring_factor": (0x1482F2E1D, "69c2", 4),        # subtracted
    "ring_add": (0x1482F2E23, "b9", 4),
    "ring_warmup": (0x1482F2E28, "bf", 4),
    "ring_other": (0x1482F2F5A, "c74304", 4),
    "ring_last": (0x1482F2F77, "c703", 4),
    "ring_turn": (0x1482F2FA5, "c1c0", 1),
    "ring_turn_other": (0x1482F2FA8, "41c1c0", 1),
}
# Where the ring starts, stored as a difference: mov eax, [memory]; sub eax, number.
_RING_AT = (0x1482F2F4D, "8b05"), (0x1482F2F53, "2d")
_RANDOM_WALK_FACTOR = (0x14456C8A8, "c74028")       # SpeedFactor left out
# Properties the rules ask an object for: (instruction, bytes before its number).
_PROPERTIES = {
    "race_track": (0x143725328, "ba"),
    "monument_event": (0x143725D99, "ba"),
    "movement_feedback": (0x1429F90A3, "b8"),
}
# The instructions that load the tables from number to name.
_PROPERTY_NAMES = (0x1427A0747, "4c8d35")
_GUI_TYPE_NAMES = (0x1428DC92B, "4c8d35")
_NAME_BYTES = 64

_CACHE = {}


def constants(install_root=None):
    """The numbers and names as attributes, or None when one is NOT FOUND."""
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
    values["random_walk_factor"] = reader.immediate_float(
        *_RANDOM_WALK_FACTOR, label("random_walk_factor"))
    for name, (at, form) in _PROPERTIES.items():
        number = reader.immediate(at, form, 4, label(name))
        values[name] = _listed_name(reader, _PROPERTY_NAMES, number)
    values["music_hall"] = _listed_name(reader, _GUI_TYPE_NAMES, values["music_hall"])
    values["legacy"] = sequence_events.legacy_numbers(reader)
    values["ring_at"] = _difference(reader, *_RING_AT, label("ring_at"))
    return None if None in values.values() else SimpleNamespace(**values)


def _difference(reader, load, less, name):
    """The number at the address *load* reads, less the one *less* holds."""
    at, form = load
    offset = reader.immediate(at, form, 4, name)
    taken = reader.immediate(*less, 4, name)
    if offset is None or taken is None:
        return None
    kept = reader.dword(at + len(form) // 2 + 4 + offset, name)
    return None if kept is None else kept - taken & 0xFFFFFFFF


def _listed_name(reader, table, number):
    """Entry *number* of the list of names whose address *table* loads."""
    at, form = table
    offset = reader.immediate(at, form, 4, "FeedbackNameTable")
    if offset is None or number is None:
        return None
    base = at + len(form) // 2 + 4 + offset
    pointer, _reason = reader.executable.read(base + 8 * number, 8)
    if pointer is None:
        return None
    text, _reason = reader.executable.read(struct.unpack("<Q", pointer)[0], _NAME_BYTES)
    return text.split(b"\0")[0].decode("ascii") or None if text else None
