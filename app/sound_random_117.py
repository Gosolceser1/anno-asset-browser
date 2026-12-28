"""The sound engine's random picks in the installed Anno117.exe (PROVEN).

Traced in the analysed copy of the program, whose sound code stands 0x4bf0
lower than in the installed one; the addresses read below are the installed
ones, each checked by its instruction. Analysed addresses: generator state
0x1472da5e0, set to the clock's seconds in the engine's start 0x144fbb690
(call at 0x144fbbc71); random pick 0x145005f70, avoid list 0x155d1ff90, step
mode 0x145004b70 and 0x145004990, continuous mode 0x1450046a0, whether a play
is over 0x1450058e0, loop count 0x1450038d0, transition time 0x1450070e0 and
its smallest value 0x145003f40, ranges per node of a voice 0x1450762b0, start
delay 0x145076d90, a sound's loop count 0x1450a4480, an action's delay
0x155efe500 and its chance 0x14509b2b0. SetRandomSeed (0x144fc2250) has no
caller.
"""
from __future__ import annotations

import threading

import engine_runtime
import sound_random

GAME = "117"

_SESSIONS = {}
_LOCK = threading.Lock()


def numbers(reader):
    """sound_random.Numbers, or None when one of them is NOT FOUND."""
    values = {
        "factor": sound_random.wide_immediate(reader, 0x14500AD42, "48b9"),
        "step": sound_random.counts_up(reader, 0x14500AD52, "48ffc0"),
        "shift": reader.immediate(0x14500AD60, "48c1e8", 1, "SoundRandomShift"),
        "scale": sound_random.rip_double(reader, 0x14500BD36, "f20f590d"),
        "percent_scale": sound_random.rip_double(reader, 0x14509FFB8, "f20f590d"),
        "half": sound_random.rip_double(reader, 0x145008684, "f20f580d"),
        "plain_weight": reader.immediate(0x14500B856, "81fd", 4, "SoundPlainWeight"),
    }
    # The smallest trigger rate is held in ms, next to the ms -> s factor.
    least = reader.rip_float(0x145008B94, "f30f100d", "SoundTriggerMinimum")
    seconds = sound_random.rip_double(reader, 0x145008BC2, "f20f5915")
    if None in values.values() or least is None or seconds is None:
        return None
    # 0x1450046a0 picks again when a child cannot be found.
    # At its end it copies the place of the last pick (same function).
    return sound_random.Numbers(trigger_minimum=least * seconds, skips_missing=True,
                                picks_ahead=False, **values)


def session(install_root=None):
    """The game's sound engine as it runs in this program, or None."""
    root = install_root or engine_runtime.installed_root(GAME)
    with _LOCK:
        if root not in _SESSIONS:
            found = numbers(engine_runtime.open_reader(GAME, root))
            _SESSIONS[root] = found and sound_random.Session(found)
        return _SESSIONS[root]
