"""A small exe made for the tests of rust/research."""
import struct

BASE, CODE, DATA = 0x140000000, 0x1000, 0x20000
CODE_SIZE = 0x18000                 # more than one search window
TEXT, FLOAT, POINTER = DATA + 0x10, DATA + 0x40, DATA + 0x80
TABLE, UNWIND, UNWIND_REST = DATA + 0x100, DATA + 0x200, DATA + 0x210
FIRST, REST, FAR = CODE + 0x100, CODE + 0x200, CODE + 0x17000


def relative(place, target, tail=0):
    return struct.pack("<i", target - (place + 4 + tail))


def make_exe():
    code, data = bytearray(b"\xCC" * CODE_SIZE), bytearray(0x400)

    def put(at, *parts):
        blob = b"".join(parts)
        code[at - CODE:at - CODE + len(blob)] = blob

    offset = struct.pack("<i", 0x2B4)
    put(FIRST, b"\xC5\xFA\x11\x86", offset)                         # vmovss [rsi+2B4], xmm0
    put(FIRST + 16, b"\xF3\x0F\x10\x86", offset)                    # movss xmm0, [rsi+2B4]
    put(FIRST + 32, b"\x48\x8D\x8E", offset)                        # lea rcx, [rsi+2B4]
    put(FIRST + 48, b"\x41\x89\x84\x24", offset)                    # mov [r12+2B4], eax
    put(FIRST + 64, b"\x48\x8B\x4F\x08\xBA", offset)                # mov edx, 2B4
    put(FIRST + 80, b"\xC5\x00\x89\x83", offset)                    # mov [rbx+2B4], eax
    put(FIRST + 96, b"\x0D\x0F\x89\x83", offset)                    # the same after a byte 0F
    put(REST, b"\xC5\xFA\x59\x05", relative(REST + 4, FLOAT))       # vmulss xmm0, xmm0, [...]
    put(FAR, b"\x48\x8D\x0D", relative(FAR + 3, TEXT))              # lea rcx, [...]
    put(FAR + 16, b"\xE8", relative(FAR + 17, FIRST))               # call FIRST
    put(FAR + 32, b"\x80\x3D", relative(FAR + 34, TEXT, 1), b"\0")  # cmp byte [...], 0

    def fill(at, blob):
        data[at - DATA:at - DATA + len(blob)] = blob

    fill(TEXT, b"Eye Adaptation\0")
    fill(FLOAT, struct.pack("<4f", 0.25, 1, 2, 3))
    fill(POINTER, struct.pack("<Q", BASE + TEXT))
    whole, rest = (FIRST, FIRST + 0x80, UNWIND), (REST, REST + 0x80, UNWIND_REST)
    fill(TABLE, struct.pack("<6I", *whole, *rest))
    fill(UNWIND, b"\x01\0\0\0")
    fill(UNWIND_REST, b"\x21\0\x01\0" + b"\0" * 4 + struct.pack("<3I", *whole))

    header = bytearray(0x400)
    struct.pack_into("<I", header, 0x3C, 0x80)
    struct.pack_into("<H", header, 0x86, 2)
    struct.pack_into("<H", header, 0x94, 0xF0)
    struct.pack_into("<Q", header, 0x98 + 24, BASE)
    struct.pack_into("<II", header, 0x98 + 112 + 24, TABLE, 24)
    for index, (start, size, at, flags) in enumerate((
            (CODE, len(code), 0x400, 0x60000020), (DATA, len(data), 0x400 + len(code), 0x40000040))):
        section = 0x98 + 0xF0 + index * 40
        struct.pack_into("<IIII", header, section + 8, size, start, size, at)
        struct.pack_into("<I", header, section + 36, flags)
    return bytes(header + code + data)
