"""What every thread of the program does, for the bottleneck finder (frame_trace, what_if).

The processor counts the work of each thread, also of those that are not Python's, such as the
graphics driver's. And where Python is in its code is looked at every few milliseconds: a
function that is seen often takes long, whether it works or waits. Unlike a profiler that
makes short functions look slower than they are.
"""
from __future__ import annotations

import ctypes
import os
import sys
import threading
import time
from collections import Counter, deque
from ctypes import wintypes

EVERY = 0.002           # seconds between two looks
KEPT = 20_000           # looks: 40 seconds of them
DEEP = 60               # functions that are looked at, from the innermost outwards
NAME = "Bottleneck finder"
THREADS, ASK = 0x4, 0x0800              # TH32CS_SNAPTHREAD, THREAD_QUERY_LIMITED_INFORMATION
FULL_ASK, START_ADDRESS = 0x0040, 9     # THREAD_QUERY_INFORMATION, ThreadQuerySetWin32StartAddress
OF_AN_ADDRESS, UNCOUNTED = 4, 2         # GET_MODULE_HANDLE_EX_FLAG_...
SPIN = 0.0005           # seconds of work that tell how fast the cycles are counted


class _Thread(ctypes.Structure):        # THREADENTRY32
    _fields_ = [("size", wintypes.DWORD), ("used", wintypes.DWORD), ("id", wintypes.DWORD),
                ("owner", wintypes.DWORD), ("base", wintypes.LONG), ("delta", wintypes.LONG),
                ("flags", wintypes.DWORD)]


class Look:
    """Where the threads were at one *moment* (time.perf_counter)."""
    __slots__ = ("moment", "stacks")

    def __init__(self, moment, stacks):
        self.moment, self.stacks = moment, stacks   # by thread: its code, the innermost first


class ThreadWatch:
    """Watches from start() to stop()."""

    def __init__(self, every=EVERY):
        self._every = every
        self._goes = None
        self._cycles, self._since = {}, 0.0
        self.looks = deque(maxlen=KEPT)
        self.main = threading.main_thread().ident

    def start(self):
        self.looks.clear()
        self._cycles, self._since = _cycles(), time.perf_counter()
        goes = self._goes = threading.Event()
        threading.Thread(target=self._look, args=(goes,), name=NAME, daemon=True).start()

    def stop(self):
        if self._goes is not None:
            self._goes.set()
            self._goes = None

    def _look(self, ended):
        me, looks = threading.get_ident(), self.looks
        while not ended.wait(self._every):
            now, stacks = time.perf_counter(), {}
            for ident, frame in sys._current_frames().items():
                if ident != me:
                    stacks[ident] = _stack(frame)
            looks.append(Look(now, stacks))

    def busy(self):
        """[(share of one processor core, name of the thread)] since start(), the busiest first;
        threads of one name together."""
        now, seconds = _cycles(), time.perf_counter() - self._since
        if not now or seconds <= 0:
            return []
        names, rate, found = _names(), _cycles_a_second(), Counter()
        for number, cycles in now.items():
            spent = cycles - self._cycles.get(number, 0)
            if spent > 0:
                found[names.get(number) or _native_name(number)] += spent / rate / seconds
        return sorted(((share, name) for name, share in found.items()), reverse=True)

    def between(self, first, last):
        """The looks from the moment *first* to *last*."""
        return [look for look in list(self.looks) if first <= look.moment <= last]

    def places(self, looks, inside=None, thread=None):
        """{function: share of the *looks*} of the *thread*, the main one if None: each function
        counts when it was running, itself or through what it called. *inside*: only looks
        whose stack satisfies it."""
        found, whole = Counter(), 0
        for look in looks:
            stack = look.stacks.get(self.main if thread is None else thread)
            if stack is None or inside is not None and not inside(stack):
                continue
            whole += 1
            found.update(set(stack))
        return {code: count / whole for code, count in found.items()} if whole else {}


def _stack(frame):
    codes = []
    while frame is not None and len(codes) < DEEP:
        codes.append(frame.f_code)
        frame = frame.f_back
    return tuple(codes)


def own_code(code, folder=os.path.dirname(os.path.abspath(__file__))):
    """Whether *code* is this program's, not Python's own or a package's."""
    return os.path.dirname(code.co_filename).replace("/", "\\").lower() == folder.lower()


# -- the processor's own count ------------------------------------------------
def _cycles():
    """{number of a thread of this program: cycles it has worked}; empty where unknown."""
    if sys.platform != "win32":
        return {}
    kernel, found = ctypes.windll.kernel32, {}
    counted = ctypes.c_uint64()
    for number in _numbers():
        thread = _open(ASK, number)
        if thread:
            if kernel.QueryThreadCycleTime(thread, ctypes.byref(counted)):
                found[number] = counted.value
            kernel.CloseHandle(thread)
    return found


def _open(right, number):
    kernel = ctypes.windll.kernel32
    kernel.OpenThread.restype = wintypes.HANDLE
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    kernel.QueryThreadCycleTime.argtypes = [wintypes.HANDLE, ctypes.c_void_p]
    return kernel.OpenThread(right, False, number)


def _numbers():
    """The threads of this program, by Windows' numbers."""
    kernel = ctypes.windll.kernel32
    kernel.CreateToolhelp32Snapshot.restype = wintypes.HANDLE
    kernel.Thread32First.argtypes = kernel.Thread32Next.argtypes = [
        wintypes.HANDLE, ctypes.POINTER(_Thread)]
    taken = kernel.CreateToolhelp32Snapshot(THREADS, 0)
    if taken in (None, wintypes.HANDLE(-1).value):
        return []
    one, found, own = _Thread(), [], os.getpid()
    one.size = ctypes.sizeof(one)
    more = kernel.Thread32First(taken, ctypes.byref(one))
    while more:
        if one.owner == own:
            found.append(one.id)
        more = kernel.Thread32Next(taken, ctypes.byref(one))
    kernel.CloseHandle(taken)
    return found


class Worked:
    """The seconds that the thread that asks has worked, without any wait, also those hidden
    within a call of the graphics driver."""

    def __init__(self):
        self._rate = _cycles_a_second() if sys.platform == "win32" else 0.0

    def __call__(self):
        if not self._rate:
            return time.thread_time()
        counted, kernel = ctypes.c_uint64(), ctypes.windll.kernel32
        kernel.QueryThreadCycleTime(kernel.GetCurrentThread(), ctypes.byref(counted))
        return counted.value / self._rate


def _cycles_a_second():
    """How fast the cycles of a thread are counted that never stops."""
    kernel, best = ctypes.windll.kernel32, 0.0
    kernel.GetCurrentThread.restype = wintypes.HANDLE
    kernel.QueryThreadCycleTime.argtypes = [wintypes.HANDLE, ctypes.c_void_p]
    me, before, after = kernel.GetCurrentThread(), ctypes.c_uint64(), ctypes.c_uint64()
    for _try in range(5):
        kernel.QueryThreadCycleTime(me, ctypes.byref(before))
        began = time.perf_counter()
        while time.perf_counter() - began < SPIN:
            pass
        kernel.QueryThreadCycleTime(me, ctypes.byref(after))
        best = max(best, (after.value - before.value) / (time.perf_counter() - began))
    return best


# -- names ----------------------------------------------------------------------
def _names():
    """{Windows' number: name} of Python's threads."""
    main = threading.main_thread()
    return {thread.native_id: "Python, main thread" if thread is main else f"Python, {thread.name}"
            for thread in threading.enumerate()}


def _native_name(number):
    """What a thread that is not Python's belongs to: the file its code began in."""
    kernel, thread = ctypes.windll.kernel32, _open(FULL_ASK, number)
    if not thread:
        return "other"
    try:
        begins = ctypes.c_void_p()
        ctypes.windll.ntdll.NtQueryInformationThread(
            wintypes.HANDLE(thread), START_ADDRESS, ctypes.byref(begins),
            ctypes.sizeof(begins), None)
        module, path = wintypes.HMODULE(), ctypes.create_unicode_buffer(260)
        kernel.GetModuleHandleExW(OF_AN_ADDRESS | UNCOUNTED, begins, ctypes.byref(module))
        kernel.GetModuleFileNameW(module, path, len(path))
        return os.path.basename(path.value) or "other"
    finally:
        kernel.CloseHandle(thread)


def place(code):
    """"function  file.py:line"."""
    return f"{code.co_name}  {os.path.basename(code.co_filename)}:{code.co_firstlineno}"
