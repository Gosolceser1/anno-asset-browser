"""How busy the processor is with other programs: they make every measurement worse."""
from __future__ import annotations

import ctypes
import sys
import time


class Load:
    """From its making on: the shares of the whole processor, 0 to 1."""

    def __init__(self):
        self._before = _times()

    def shares(self):
        """(of this program, of all others) since then; None where it cannot be asked."""
        now = _times()
        if now is None or self._before is None:
            return None
        busy, whole, own = (a - b for a, b in zip(now, self._before))
        if whole <= 0:
            return None
        return min(1.0, own / whole), max(0.0, (busy - own) / whole)


def _times():
    """(all programs' busy time, all time there was, this program's), in 100 ns."""
    if sys.platform != "win32":
        return None
    idle, kernel, user = (ctypes.c_uint64() for _ in range(3))
    if not ctypes.windll.kernel32.GetSystemTimes(*map(ctypes.byref, (idle, kernel, user))):
        return None
    whole = kernel.value + user.value           # the kernel's time has the idle one in it
    return whole - idle.value, whole, int(time.process_time() * 1e7)
