"""Uncap Anno 1800's free-area InfluenceRadius (normally min(radius, 30)) in the
RUNNING game's memory. The exe on disk is never touched; restarting the game
undoes everything.

Usage (Windows, game running, same user; may need an elevated prompt):
    python anno1800_radius_uncap.py            # patch
    python anno1800_radius_uncap.py --undo     # restore the original bytes
    python anno1800_radius_uncap.py --check    # only report the state

Every site is checked byte for byte before writing: when a game update moved
the code, nothing is written. See docs/anno1800/gameplay/free-area.md for the decode.
"""

from __future__ import annotations

import argparse
import ctypes
import ctypes.wintypes as wt
import sys

PROCESS_NAME = "anno1800.exe"

# RVA, original bytes (cmovl reg, min(radius, 30)), patched bytes (mov reg, radius).
# All 16 sites in the exe that read InfluenceRadius (FreeAreaProductivity data,
# component 0x304, field +0x10) and clamp it to 30. Found by scanning every code
# section for the read-then-compare-with-30 pattern; each verified by disassembly.
SITES = (
    (0x260775, "0f 4c c8", "89 c1 90", "region query (OOA::vfunc48 / max-radius search), copy 1"),
    (0x2607A6, "0f 4c c8", "89 c1 90", "region query, copy 2"),
    (0x260BC2, "0f 4c c8", "89 c1 90", "region query, copy 3"),
    (0xB256C2, "0f 4c f8", "89 c7 90", "build placement: tile inside a free-area circle? (r)"),
    (0xB256F5, "0f 4c d0", "89 c2 90", "build placement: tile inside a free-area circle? (r, squared)"),
    (0xD5CA2C, "0f 4c c1", "89 c8 90", "radius getter (workers, area, neighbours, circle)"),
    (0xD5CAF5, "44 0f 4c e0", "41 89 c4 90", "productivity tick, copy 1"),
    (0xD5D6D3, "0f 4c d8", "89 c3 90", "productivity tick, copy 2"),
    (0xD5D706, "0f 4c c8", "89 c1 90", "productivity tick, copy 3"),
    (0xD5E276, "0f 4c d8", "89 c3 90", "free-area vfunc 0x140d5e249"),
    (0xD5E697, "44 0f 4c c0", "41 89 c0 90", "debug grid draw"),
    (0xD60AA8, "44 0f 4c f8", "41 89 c7 90", "worker target-tile pick"),
    (0xD624D5, "0f 4c d8", "89 c3 90", "area build / neighbour overlap, copy 1"),
    (0xD62508, "0f 4c c8", "89 c1 90", "area build / neighbour overlap, copy 2"),
    (0xEF9F4E, "0f 4c c8", "89 c1 90", "circular tile mask, 1 or 4 samples per tile (0x140ef9e40)"),
    (0xF5FC953, "0f 4c d8", "89 c3 90", "area bounding rectangle, set on attach (UEU::vfunc2); .text1, protected code"),
)

PROCESS_VM_READ = 0x0010
PROCESS_VM_WRITE = 0x0020
PROCESS_VM_OPERATION = 0x0008
PROCESS_QUERY_INFORMATION = 0x0400
TH32CS_SNAPPROCESS = 0x2
TH32CS_SNAPMODULE = 0x8
TH32CS_SNAPMODULE32 = 0x10
PAGE_EXECUTE_READWRITE = 0x40

kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)


class PROCESSENTRY32W(ctypes.Structure):
    _fields_ = [("dwSize", wt.DWORD), ("cntUsage", wt.DWORD), ("th32ProcessID", wt.DWORD),
                ("th32DefaultHeapID", ctypes.c_size_t), ("th32ModuleID", wt.DWORD),
                ("cntThreads", wt.DWORD), ("th32ParentProcessID", wt.DWORD),
                ("pcPriClassBase", ctypes.c_long), ("dwFlags", wt.DWORD),
                ("szExeFile", ctypes.c_wchar * 260)]


class MODULEENTRY32W(ctypes.Structure):
    _fields_ = [("dwSize", wt.DWORD), ("th32ModuleID", wt.DWORD), ("th32ProcessID", wt.DWORD),
                ("GlblcntUsage", wt.DWORD), ("ProccntUsage", wt.DWORD),
                ("modBaseAddr", ctypes.c_void_p), ("modBaseSize", wt.DWORD),
                ("hModule", wt.HMODULE), ("szModule", ctypes.c_wchar * 256),
                ("szExePath", ctypes.c_wchar * 260)]


kernel32.CreateToolhelp32Snapshot.restype = wt.HANDLE
kernel32.OpenProcess.restype = wt.HANDLE
kernel32.ReadProcessMemory.argtypes = (wt.HANDLE, ctypes.c_void_p, ctypes.c_void_p,
                                       ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t))
kernel32.WriteProcessMemory.argtypes = kernel32.ReadProcessMemory.argtypes
kernel32.VirtualProtectEx.argtypes = (wt.HANDLE, ctypes.c_void_p, ctypes.c_size_t, wt.DWORD,
                                      ctypes.POINTER(wt.DWORD))
kernel32.FlushInstructionCache.argtypes = (wt.HANDLE, ctypes.c_void_p, ctypes.c_size_t)


def find_pid(name: str) -> int | None:
    snap = kernel32.CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
    entry = PROCESSENTRY32W(dwSize=ctypes.sizeof(PROCESSENTRY32W))
    ok = kernel32.Process32FirstW(snap, ctypes.byref(entry))
    try:
        while ok:
            if entry.szExeFile.lower() == name:
                return entry.th32ProcessID
            ok = kernel32.Process32NextW(snap, ctypes.byref(entry))
    finally:
        kernel32.CloseHandle(snap)
    return None


def module_base(pid: int, name: str) -> int | None:
    snap = kernel32.CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid)
    entry = MODULEENTRY32W(dwSize=ctypes.sizeof(MODULEENTRY32W))
    ok = kernel32.Module32FirstW(snap, ctypes.byref(entry))
    try:
        while ok:
            if entry.szModule.lower() == name:
                return entry.modBaseAddr
            ok = kernel32.Module32NextW(snap, ctypes.byref(entry))
    finally:
        kernel32.CloseHandle(snap)
    return None


def read(handle, address: int, size: int) -> bytes:
    buffer = ctypes.create_string_buffer(size)
    done = ctypes.c_size_t()
    if not kernel32.ReadProcessMemory(handle, address, buffer, size, ctypes.byref(done)):
        raise OSError(ctypes.get_last_error(), f"read failed at {address:#x}")
    return buffer.raw[:done.value]


def write(handle, address: int, data: bytes) -> None:
    old = wt.DWORD()
    if not kernel32.VirtualProtectEx(handle, address, len(data), PAGE_EXECUTE_READWRITE,
                                     ctypes.byref(old)):
        raise OSError(ctypes.get_last_error(), f"protect failed at {address:#x}")
    try:
        done = ctypes.c_size_t()
        if not kernel32.WriteProcessMemory(handle, address, data, len(data), ctypes.byref(done)):
            raise OSError(ctypes.get_last_error(), f"write failed at {address:#x}")
    finally:
        kernel32.VirtualProtectEx(handle, address, len(data), old.value, ctypes.byref(wt.DWORD()))
    kernel32.FlushInstructionCache(handle, address, len(data))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--undo", action="store_true", help="restore the original bytes")
    parser.add_argument("--check", action="store_true", help="report only, write nothing")
    args = parser.parse_args()

    pid = find_pid(PROCESS_NAME)
    if pid is None:
        print("Anno 1800 is not running.")
        return 1
    handle = kernel32.OpenProcess(PROCESS_VM_READ | PROCESS_VM_WRITE | PROCESS_VM_OPERATION
                                  | PROCESS_QUERY_INFORMATION, False, pid)
    if not handle:
        print("Cannot open the game process (try an elevated prompt).")
        return 1
    try:
        base = module_base(pid, PROCESS_NAME)
        if base is None:
            print("Cannot find the game module.")
            return 1
        plan = []
        for rva, original, patched, label in SITES:
            want_from = bytes.fromhex(patched if args.undo else original)
            want_to = bytes.fromhex(original if args.undo else patched)
            now = read(handle, base + rva, len(want_from))
            if now == want_to:
                state = "already done"
            elif now == want_from:
                state = "ready"
            else:
                print(f"MISMATCH at +{rva:#x} ({label}): {now.hex(' ')}. "
                      "Different game version: nothing was written.")
                return 2
            plan.append((rva, want_to, label, state))
        for rva, data, label, state in plan:
            print(f"+{rva:#x}  {state:12}  {label}")
        if args.check:
            return 0
        for rva, data, _label, state in plan:
            if state == "ready":
                write(handle, base + rva, data)
        print("Restored the 30 cap." if args.undo else "Radius cap removed (until the game restarts).")
        return 0
    finally:
        kernel32.CloseHandle(handle)


if __name__ == "__main__":
    sys.exit(main())
