"""The sound engine's random picks in Anno1800.exe (PROVEN).

Generator state 0x1462b82a0, set by 0x1597f4fb0 to the clock's seconds when
no seed is given; nothing in the program gives one. Random pick 0x144a4cb90,
its avoid list 0x144a4da40, sequence step 0x144a4cec0, step mode 0x144a4c240,
continuous mode 0x144a4c4b0, loop count 0x144a4b820, transition time
0x144a4d820 and 0x144a4db60, ranges 0x144a14840 (called once per node of a
voice at 0x144a13dc0, for the start delay at 0x144a148f0), an action's delay
0x144a5f780 and its chance 0x144a906b0.
"""
from __future__ import annotations

import threading

import engine_runtime
import sound_random

GAME = "1800"

_SESSIONS = {}
_LOCK = threading.Lock()


def numbers(reader):
    """sound_random.Numbers, or None when one of them is NOT FOUND."""
    values = {
        "factor": sound_random.wide_immediate(reader, 0x144A4CCEB, "48b9"),
        "step": sound_random.counts_up(reader, 0x144A4CCFB, "48ffc0"),
        "shift": reader.immediate(0x144A4CD09, "48c1e8", 1, "SoundRandomShift"),
        "scale": sound_random.rip_double(reader, 0x144A14883, "f20f590d"),
        "percent_scale": sound_random.rip_double(reader, 0x144A908A4, "f20f590d"),
        "half": sound_random.rip_double(reader, 0x144A4B93E, "f20f580d"),
        "plain_weight": reader.immediate(0x144A4D6C7, "81fe", 4, "SoundPlainWeight"),
        "trigger_minimum": reader.rip_float(0x144A4DEED, "f30f5f35", "SoundTriggerMinimum"),
    }
    if None in values.values():
        return None
    # 0x144a4c4b0 hands back nothing for a child it cannot find: the end.
    # It keeps the place before its next pick (0x144a4c610 to 0x144a4c62f).
    return sound_random.Numbers(skips_missing=False, picks_ahead=True, **values)


def session(install_root=None):
    """The game's sound engine as it runs in this program, or None."""
    root = install_root or engine_runtime.installed_root(GAME)
    with _LOCK:
        if root not in _SESSIONS:
            found = numbers(engine_runtime.open_reader(GAME, root))
            _SESSIONS[root] = found and sound_random.Session(found)
        return _SESSIONS[root]
