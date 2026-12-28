"""Numbers inside the instructions of a game executable, found by their bytes.

The installed Anno 117 is newer than the analysed copy, so an instruction lies
elsewhere there. It is looked for at the address the installed build had last,
then in all code; it must be there exactly once.
"""
from __future__ import annotations

import mmap
import re
import struct
from typing import NamedTuple

import engine_runtime


class Instruction(NamedTuple):
    """An instruction whose operands are read: ?? stands for any byte."""
    code: str
    address: int        # where the installed build of 2026-12 has it: looked at first
    layout: str         # struct layout of the bytes holding the operands (see also loads)


def read_all(game, wanted, not_found, install_root=None):
    """name -> operands of every Instruction in *wanted*, or None when one is
    missing. *not_found(name, **fields)* reports what is."""
    executable = open_game(game, not_found, install_root)
    if executable is None:
        return None
    found = {name: operands(executable, name, instruction, not_found)
             for name, instruction in wanted.items()}
    return None if None in found.values() else found


def open_game(game, not_found, install_root=None):
    """*game*'s installed executable, or None (reported)."""
    path = engine_runtime.executable_path(game, engine_runtime.installed_root(game, install_root))
    executable = engine_runtime.GameExecutable.open(path)
    if executable is None:
        not_found(f"Anno{game}.exe", path=path or "")
    return executable


def operands(executable, name, wanted, not_found):
    """The operands of the one instruction matching *wanted*, or None."""
    code, _where = executable.read(wanted.address, len(wanted.code) // 2)
    if code is None or not _pattern(wanted.code).fullmatch(code):
        matches = find(executable, wanted.code)
        if len(matches) != 1:
            not_found(name, matches=len(matches), pattern=wanted.code)
            return None
        _address, code = matches[0]
    return struct.unpack_from(wanted.layout, code)


def loads(executable, name, wanted, not_found):
    """The bytes that the RIP-relative loads in the one instruction run matching
    *wanted* point at. The run's layout gives ``(end of a load, bytes it takes)``
    of each: the four bytes before that end are its displacement."""
    code, _where = executable.read(wanted.address, len(wanted.code) // 2)
    address = wanted.address
    if code is None or not _pattern(wanted.code).fullmatch(code):
        matches = find(executable, wanted.code)
        if len(matches) != 1:
            not_found(name, matches=len(matches), pattern=wanted.code)
            return None
        address, code = matches[0]
    found = []
    for end, size in wanted.layout:
        away, = struct.unpack_from("<i", code, end - 4)
        raw, _where = executable.read(address + end + away, size)
        if raw is None:
            not_found(name, address=hex(address + end + away))
            return None
        found.append(raw)
    return tuple(found)


def find(executable, code):
    """``(address, bytes)`` of every place in the executable's code sections
    that reads *code* (hex; ?? stands for any byte)."""
    pattern = _pattern(code)
    matches = []
    with (open(executable.path, "rb") as file,
          mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as image):
        for section in executable.sections:
            if executable.is_executable(section.virtual_address):
                start = section.virtual_address - section.raw_offset
                matches += ((start + match.start(), match.group())
                            for match in pattern.finditer(
                                image, section.raw_offset, section.raw_offset + section.raw_size))
    return matches


def _pattern(code):
    pairs = (code[at:at + 2] for at in range(0, len(code), 2))
    return re.compile(b"".join(b"." if pair == "??" else re.escape(bytes.fromhex(pair))
                               for pair in pairs), re.S)
