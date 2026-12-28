"""How much of the processor all other programs use while a test runs: with much of it, the
times of the test are worse than those of the program are."""
import ctypes
from ctypes import wintypes

MUCH = 0.25             # of the processor: from there on the report warns

_kernel = ctypes.WinDLL("kernel32")
_kernel.GetCurrentProcess.restype = wintypes.HANDLE
_kernel.GetProcessTimes.argtypes = wintypes.HANDLE, *(ctypes.c_void_p,) * 4


def _spent():
    """Ticks since the start of Windows of all cores: (all, without work, with this program)."""
    idle, kernel, user, born, ended, own_kernel, own_user = (wintypes.FILETIME()
                                                             for _each in range(7))
    _kernel.GetSystemTimes(*map(ctypes.byref, (idle, kernel, user)))
    _kernel.GetProcessTimes(_kernel.GetCurrentProcess(),
                            *map(ctypes.byref, (born, ended, own_kernel, own_user)))
    idle, kernel, user, own_kernel, own_user = (
        (one.dwHighDateTime << 32) + one.dwLowDateTime
        for one in (idle, kernel, user, own_kernel, own_user))
    return kernel + user, idle, own_kernel + own_user       # the idle time is in that of the kernel


class Others:
    def __init__(self):
        self._first = self._last = _spent()

    @staticmethod
    def _share(before, now):
        whole, idle, own = (b - a for a, b in zip(before, now))
        return max(0.0, min(1.0, (whole - idle - own) / whole)) if whole > 0 else 0.0

    def now(self):
        """Their share, 0 to 1, since the last time it was asked for."""
        before, self._last = self._last, _spent()
        return self._share(before, self._last)

    def told(self):
        """The line for the report."""
        share = self._share(self._first, _spent())
        said = f"other programs used {100 * share:.0f} % of the processor"
        return said + ": the times are worse than those of the program" if share > MUCH else said
