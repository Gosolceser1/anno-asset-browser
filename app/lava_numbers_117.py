"""The engine numbers of Anno 117's flowing lava, read from the installed game.

Most of them stand in ``cbInlandWaterGlobal``, which the constructor of the
MT_INLANDWATER material fills. That constructor is scrambled in the file, so
its result is worked out by simulation (exe_interpreter). The order and names
of the fields come from the shipped constants_inland_water.fxh, whose text the
game itself compiles its shaders from.

Analysed Anno117.exe / installed one (2026-12):
* constructor 0x14257d440 / 0x14257e590, called from 0x1422b5c3d (installed)
  with ``operator new(0x328)``; the cbuffer lies at object + 0x70 (before it the
  object holds pointers, from there on the fields fill in the header's order).
* MAX_RIVER_FLOW_SPEED, a define the C++ side adds: 0x1426acf40 / 0x1426ae090.
* cIWWaveSpeed is 1.0 unless a river has IWF_USE_GLOBAL_SHADING
  (0x142515b5b: vblendvps of the settings' value and the 1.0 loaded at
  0x142515918).
* A lava stretch is cut into 5 pieces (0x1425127bb: cmp ebx, 5).
"""
from __future__ import annotations

import math
import re
import struct
from typing import NamedTuple

import engine_runtime
import exe_instructions
import exe_interpreter
import shader_sources

GAME = "117"
CONSTANTS = "data/shaders/include/constants_inland_water.fxh"
_BUFFER = "cbInlandWaterGlobal"
_PREFIX = "cLava"

# mov ecx, size; call new; mov [rbp+30h], rax; mov rcx, rax; call constructor;
# mov rsi, rax; jmp
_CREATE = "b928030000e8????????48894530488bc8e8????????488bf0e9"
_CALL_AT = 17                   # of the call of the constructor in _CREATE
_BUFFER_AT = 0x70
_MOST_STEPS = 200_000           # it returns after 10,000 to 16,000

# lea rdx, name; mov rcx, rax; call; vmovsd xmm2, [value]; vmovq r8, xmm2
_DEFINE = "41b8??000000488d15????????488bc8e8????????c5fb1015????????c4c1f97ed0"
# vmovaps [rsp+1e0h], xmm6; vmovss xmm6, [1.0]; vmovaps [rsp+1d0h], xmm7; ... xmm8
_WAVE_SPEED = ("c5f829b424e0010000c5fa1035????????c5f829bc24d0010000"
               "c578298424c0010000")
# cmp ebx, 5; vmovss xmm5, [rsp+30h]; vmovss xmm4, [rsp+7ch]; jb
_PIECES = "83fb??c5fa106c2430c5fa1064247c0f82"


class Numbers(NamedTuple):
    fields: dict                # cLava... -> float or a tuple of three
    most_speed: float           # MAX_RIVER_FLOW_SPEED
    wave_speed: float           # cIWWaveSpeed
    pieces: int                 # per stretch between two points


def load(read, log, install_root=None):
    """The Numbers, or None when one is NOT FOUND. *read(path)* gives a shipped
    file's text, *log(message, **fields)* reports."""
    root = engine_runtime.installed_root(GAME, install_root)
    executable = engine_runtime.GameExecutable.open(
        engine_runtime.executable_path(GAME, root) if root else "")
    header = shader_sources.source_text(GAME, CONSTANTS, read=read)
    try:
        if executable is None or not header:
            raise LookupError("Anno117.exe" if executable is None else CONSTANTS)
        found = Numbers(_fields(executable, header), _most_speed(executable),
                        _wave_speed(executable), _pieces(executable))
    except (LookupError, exe_interpreter.Unknown) as exc:
        log("flowing lava numbers NOT FOUND", level="WARN", error=str(exc))
        return None
    log("flowing lava numbers", **found.fields, most_speed=found.most_speed,
        wave_speed=found.wave_speed, pieces=found.pieces)
    return found


def layout(header):
    """name -> (byte offset, float count) of every field of the cbuffer."""
    body = re.search(rf"cbuffer\s+{_BUFFER}\s*\{{(.*?)\}}",
                     shader_sources.strip_comments(header), re.S)
    if body is None:
        raise LookupError(_BUFFER)
    places, at = {}, 0
    for count, name in re.findall(r"\bfloat([234]?)\s+(\w+)\s*;", body[1]):
        count = int(count or 1)
        if at % 16 + 4 * count > 16:        # HLSL: no field crosses 16 bytes
            at += 16 - at % 16
        places[name] = (at, count)
        at += 4 * count
    return places


def _fields(executable, header):
    memory = _constructed(executable, _constructor(executable))
    fields = {}
    for name, (at, count) in layout(header).items():
        if name.startswith(_PREFIX):
            values = struct.unpack(f"<{count}f", memory(at, 4 * count))
            if not all(map(math.isfinite, values)):
                raise LookupError(name)
            fields[name] = values if count > 1 else values[0]
    if not any(fields.values()):
        raise LookupError(f"{_BUFFER}: nothing was written")
    return fields


def _constructor(executable):
    at, code = _only(executable, _CREATE, "constructor of MT_INLANDWATER")
    distance, = struct.unpack_from("<i", code, _CALL_AT + 1)
    return at + _CALL_AT + 5 + distance


def _constructed(executable, constructor):
    """``read(offset, size)`` of the cbuffer after *constructor* ran on zeroed
    memory. Calls out of the scrambled code (make a texture, register) get a
    fresh block for an answer: the numbers do not depend on them."""
    memory = exe_interpreter.Memory(executable)
    machine = exe_interpreter.Processor(memory)
    this = memory.new_block()
    machine.registers[exe_interpreter.RCX] = this
    machine.push(exe_interpreter.RETURNED)
    machine.address = constructor
    plain = next(section for section in executable.sections
                 if executable.is_executable(section.virtual_address))
    ordinary = range(plain.virtual_address, plain.virtual_address + plain.span)
    before = constructor
    while machine.address != exe_interpreter.RETURNED:
        if machine.steps > _MOST_STEPS:
            raise LookupError("the constructor of MT_INLANDWATER does not return")
        if machine.address in ordinary and before not in ordinary:
            machine.registers[exe_interpreter.RAX] = memory.new_block()
            before = machine.address = machine.pop()
            continue
        before = machine.address
        machine.step()
    return lambda at, size: memory.read(this + _BUFFER_AT + at, size)


def _most_speed(executable):
    name = b"MAX_RIVER_FLOW_SPEED"
    found = []
    for at, code in exe_instructions.find(executable, _DEFINE):
        length, text = struct.unpack_from("<Ixxxi", code, 2)
        if length == len(name) and executable.read(at + 13 + text, length)[0] == name:
            found.append(_pointed(executable, at + 21, code[21:], 4, "<d"))
    if len(found) != 1:
        raise LookupError(f"MAX_RIVER_FLOW_SPEED ({len(found)} matches)")
    return found[0]


def _wave_speed(executable):
    at, code = _only(executable, _WAVE_SPEED, "cIWWaveSpeed")
    return _pointed(executable, at + 9, code[9:], 4, "<f")


def _pieces(executable):
    _at, code = _only(executable, _PIECES, "pieces of a lava stretch")
    return code[2]


def _pointed(executable, at, code, operand, layout_):
    """What the instruction at *at*, whose 4 byte operand ends it, loads."""
    distance, = struct.unpack_from("<i", code, operand)
    data, where = executable.read(at + operand + 4 + distance, struct.calcsize(layout_))
    if data is None:
        raise LookupError(where)
    return struct.unpack(layout_, data)[0]


def _only(executable, pattern, name):
    found = exe_instructions.find(executable, pattern)
    if len(found) != 1:
        raise LookupError(f"{name} ({len(found)} matches)")
    return found[0]
