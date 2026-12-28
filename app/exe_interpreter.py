"""Works out, by simulation, what a piece of an Anno executable writes to memory.

Some engine numbers stand nowhere in the file as they are: the function that
stores them is scrambled (jumps through computed addresses, values assembled
from pieces). This interpreter follows such a function step by step in Python
on a private copy of memory and lets the caller read the result. No game code
is run by the processor, and nothing outside this module's own memory changes.

It knows the plain integer instructions and the SSE/AVX moves such functions
use. An instruction it does not know stops the run (``Unknown``): a wrong
guess would give a wrong number.
"""
from __future__ import annotations

import struct

PAGE = 0x1000
HEAP = 0x10_0000_0000
STACK = 0x20_0000_0000
RETURNED = 0x30_0000_0000       # the address the followed function returns to
M64 = (1 << 64) - 1
CF, PF, AF, ZF, SF, OF = 1, 4, 16, 64, 128, 2048
RAX, RCX, RDX, RBX, RSP = 0, 1, 2, 3, 4
_PARITY = tuple(PF if bin(value).count("1") % 2 == 0 else 0 for value in range(256))


class Unknown(Exception):
    """An instruction the interpreter does not know."""


class Memory:
    """The executable's image, copied page by page on first use; zero elsewhere."""

    def __init__(self, executable):
        self._executable = executable
        self._pages = {}
        self._heap = HEAP
        self._thread = None

    def _page(self, number):
        page = self._pages.get(number)
        if page is None:
            page = self._pages[number] = bytearray(self._load(number * PAGE))
        return page

    def _load(self, address):
        page = bytearray(PAGE)
        if address == self._executable.image_base:      # the headers, in no section
            page[:] = self._executable.header(PAGE)
        for section in self._executable.sections:
            start = max(address, section.virtual_address)
            end = min(address + PAGE, section.virtual_address + section.raw_size)
            if start < end:
                page[start - address:end - address] = self._executable.read(start, end - start)[0]
        return page

    def read(self, address, size):
        address &= M64
        at = address % PAGE
        if at + size <= PAGE:
            return bytes(self._page(address // PAGE)[at:at + size])
        first = PAGE - at
        return self.read(address, first) + self.read(address + first, size - first)

    def write(self, address, data):
        address &= M64
        at = address % PAGE
        first = min(len(data), PAGE - at)
        self._page(address // PAGE)[at:at + first] = data[:first]
        if first < len(data):
            self.write(address + first, data[first:])

    def thread_block(self):
        """Where GS points: a thread as Windows sets it up before any code runs.

        Its slot 0x58 leads to the thread's own copy of the executable's TLS
        template. The rest reads as zero.
        """
        if self._thread is None:
            executable = self._executable
            header = executable.image_base + self._field(executable.image_base + 0x3C, 4)
            directory = self._field(header + 24 + 112 + 9 * 8, 4)      # IMAGE_DIRECTORY_ENTRY_TLS
            if not directory:
                raise Unknown("thread data without a TLS directory")
            first, last, index = (self._field(executable.image_base + directory + at, 8)
                                  for at in (0, 8, 16))
            own, slots, self._thread = (self.new_block() for _ in range(3))
            self.write(own, self.read(first, last - first))
            self.write(slots + 8 * self._field(index, 4), own.to_bytes(8, "little"))
            self.write(self._thread + 0x58, slots.to_bytes(8, "little"))
        return self._thread

    def _field(self, address, size):
        return int.from_bytes(self.read(address, size), "little")

    def new_block(self, size=0x10000):
        """The address of fresh zeroed memory."""
        self._heap += size
        return self._heap


class Processor:
    """Registers, flags and one step at a time."""

    def __init__(self, memory):
        self.memory = memory
        self.registers = [0] * 16
        self.vectors = [bytes(32)] * 16
        self.flags = 0x202
        self.address = 0
        self.steps = 0
        self.registers[RSP] = STACK

    # -- operands ------------------------------------------------------
    def _fetch(self, size, signed=False):
        value = int.from_bytes(self.memory.read(self.address, size), "little", signed=signed)
        self.address += size
        return value

    def _modrm(self, immediate=0):
        """Decode modrm: sets reg, and rm (a register) or place (an address).
        *immediate*: bytes that follow, which a RIP-relative address counts."""
        byte = self._fetch(1)
        mod, self.reg, low = byte >> 6, (byte >> 3 & 7) | self.rex_r, byte & 7
        if mod == 3:
            self.rm, self.place = low | self.rex_b, None
            return
        self.rm = None
        if low == 4:
            sib = self._fetch(1)
            index, base = (sib >> 3 & 7) | self.rex_x, sib & 7
            place = 0 if index == 4 else self.registers[index] << (sib >> 6)
            if base == 5 and mod == 0:
                place += self._fetch(4, True)
            else:
                place += self.registers[base | self.rex_b]
        elif low == 5 and mod == 0:
            place = self._fetch(4, True)
            place += self.address + immediate
        else:
            place = self.registers[low | self.rex_b]
        if mod == 1:
            place += self._fetch(1, True)
        elif mod == 2:
            place += self._fetch(4, True)
        self.place = (place & self.reach) + self.segment & M64

    def _get_register(self, number, size):
        if size == 1 and not self.rex and 4 <= number < 8:
            return self.registers[number - 4] >> 8 & 0xFF
        return self.registers[number] & ((1 << size * 8) - 1)

    def _set_register(self, number, value, size):
        if size == 8:
            self.registers[number] = value & M64
        elif size == 4:
            self.registers[number] = value & 0xFFFFFFFF
        elif size == 2:
            self.registers[number] = self.registers[number] & ~0xFFFF | value & 0xFFFF
        elif not self.rex and 4 <= number < 8:
            self.registers[number - 4] = (
                self.registers[number - 4] & ~0xFF00 | (value & 0xFF) << 8)
        else:
            self.registers[number] = self.registers[number] & ~0xFF | value & 0xFF

    def _load(self, address, size):
        return int.from_bytes(self.memory.read(address, size), "little")

    def _store(self, address, value, size):
        self.memory.write(address, (value & ((1 << size * 8) - 1)).to_bytes(size, "little"))

    def _get(self, size):
        return (self._get_register(self.rm, size) if self.place is None
                else self._load(self.place, size))

    def _set(self, value, size):
        if self.place is None:
            self._set_register(self.rm, value, size)
        else:
            self._store(self.place, value, size)

    def push(self, value, size=8):
        self.registers[RSP] = (self.registers[RSP] - size) & M64
        self._store(self.registers[RSP], value, size)

    def pop(self, size=8):
        value = self._load(self.registers[RSP], size)
        self.registers[RSP] = (self.registers[RSP] + size) & M64
        return value

    # -- arithmetic ----------------------------------------------------
    def _flag(self, bit, on):
        self.flags = self.flags | bit if on else self.flags & ~bit

    def _result(self, value, size):
        """Zero, sign and parity of *value*."""
        self.flags = (self.flags & ~(ZF | SF | PF) | _PARITY[value & 0xFF]
                      | (0 if value else ZF) | (SF if value >> (size * 8 - 1) else 0))

    def _arithmetic(self, kind, a, b, size):
        """ADD OR ADC SBB AND SUB XOR CMP, by their number in the encoding."""
        mask, sign = (1 << size * 8) - 1, 1 << (size * 8 - 1)
        if kind in (1, 4, 6):
            value = a | b if kind == 1 else a & b if kind == 4 else a ^ b
            self.flags &= ~(CF | OF | AF)
        elif kind in (0, 2):
            total = a + b + (self.flags & CF if kind == 2 else 0)
            value = total & mask
            self._flag(CF, total > mask)
            self._flag(OF, (a ^ value) & (b ^ value) & sign)
            self._flag(AF, (a ^ b ^ value) & 16)
        else:
            total = a - b - (self.flags & CF if kind == 3 else 0)
            value = total & mask
            self._flag(CF, total < 0)
            self._flag(OF, (a ^ b) & (a ^ value) & sign)
            self._flag(AF, (a ^ b ^ value) & 16)
        self._result(value, size)
        return value

    def _shift(self, kind, value, count, size):
        """ROL ROR RCL RCR SHL SHR SAL SAR, by their number in the encoding."""
        bits = size * 8
        count &= 63 if size == 8 else 31
        if not count:
            return value
        mask, sign = (1 << bits) - 1, 1 << (bits - 1)
        if kind in (0, 1):
            turn = count % bits
            if kind == 1:
                turn = (bits - turn) % bits
            value = (value << turn | value >> (bits - turn)) & mask
            carry = value & 1 if kind == 0 else value & sign
            self._flag(CF, carry)
            top = bool(value & sign)
            self._flag(OF, top != bool(carry) if kind == 0 else top != bool(value & sign >> 1))
            return value
        if kind in (2, 3):
            wide = bits + 1
            turn = count % wide
            whole = value | (self.flags & CF) << bits
            if kind == 3:
                turn = (wide - turn) % wide
            whole = (whole << turn | whole >> (wide - turn)) & ((1 << wide) - 1)
            value = whole & mask
            self._flag(CF, whole >> bits)
            top = bool(value & sign)
            self._flag(OF, top != bool(whole >> bits) if kind == 2
                       else top != bool(value & sign >> 1))
            return value
        if kind in (4, 6):
            whole = value << count
            self._flag(CF, whole >> bits & 1)
            result = whole & mask
            self._flag(OF, bool(result & sign) != bool(whole >> bits & 1))
        elif kind == 5:
            self._flag(CF, value >> (count - 1) & 1)
            self._flag(OF, value & sign)
            result = value >> count
        else:
            signed = value - (1 << bits) if value & sign else value
            self._flag(CF, signed >> (count - 1) & 1)
            self._flag(OF, False)
            result = signed >> count & mask
        self._result(result, size)
        return result

    def _double_shift(self, left, count, size):
        """SHLD and SHRD."""
        bits, mask = size * 8, (1 << size * 8) - 1
        count &= 63 if size == 8 else 31
        if not count:
            return
        if count > bits:
            raise Unknown("double shift past the operand")
        a, b = self._get(size), self._get_register(self.reg, size)
        if left:
            value = (a << count | b >> (bits - count)) & mask
            self._flag(CF, a >> (bits - count) & 1)
        else:
            value = (a >> count | b << (bits - count)) & mask
            self._flag(CF, a >> (count - 1) & 1)
        self._flag(OF, (a ^ value) >> (bits - 1))
        self._result(value, size)
        self._set(value, size)

    def _multiply(self, a, b, size):
        """The low half of a signed product."""
        bits = size * 8
        half = 1 << (bits - 1)
        product = ((a ^ half) - half) * ((b ^ half) - half)
        value = product & ((1 << bits) - 1)
        lost = product != (value ^ half) - half
        self._flag(CF, lost)
        self._flag(OF, lost)
        return value

    def _condition(self, code):
        flags = self.flags
        met = (flags & OF, flags & CF, flags & ZF, flags & (CF | ZF), flags & SF, flags & PF,
               bool(flags & SF) != bool(flags & OF),
               flags & ZF or bool(flags & SF) != bool(flags & OF))[code >> 1]
        return bool(met) != bool(code & 1)

    # -- one instruction -----------------------------------------------
    def step(self):
        """Carry out the instruction at ``address``."""
        start = self.address
        self.steps += 1
        self.rex = self.rex_r = self.rex_x = self.rex_b = self.segment = 0
        self.short, self.repeat, self.reach = False, 0, M64
        wide = False
        while True:
            code = self._fetch(1)
            if code == 0x66:
                self.short = True
            elif code in (0xF2, 0xF3):
                self.repeat = code
            elif code == 0x67:
                self.reach = 0xFFFFFFFF
            elif code == 0x65:
                self.segment = self.memory.thread_block()
            elif code in (0x2E, 0x36, 0x3E, 0x26, 0xF0):
                pass
            else:
                break
        if code & 0xF0 == 0x40:
            self.rex = code
            wide = bool(code & 8)
            self.rex_r, self.rex_x, self.rex_b = (code & 4) << 1, (code & 2) << 2, (code & 1) << 3
            code = self._fetch(1)
        size = 8 if wide else 2 if self.short else 4
        try:
            if code == 0x0F:
                self._two_byte(self._fetch(1), size)
            elif code in (0xC4, 0xC5):
                self._vex(code)
            else:
                self._one_byte(code, size)
        except Unknown as exc:
            raise Unknown(f"0x{start:x}: {self.memory.read(start, 12).hex()} ({exc})") from None

    def _one_byte(self, code, size):
        if code < 0x40 and code & 7 < 6:
            kind, form = code >> 3, code & 7
            if form < 4:
                self._modrm()
                size = size if form & 1 else 1
                own, other = self._get_register(self.reg, size), self._get(size)
                value = (self._arithmetic(kind, own, other, size) if form & 2
                         else self._arithmetic(kind, other, own, size))
                if kind != 7:
                    if form & 2:
                        self._set_register(self.reg, value, size)
                    else:
                        self._set(value, size)
                return
            size = size if form & 1 else 1
            other = self._immediate(size)
            value = self._arithmetic(kind, self._get_register(RAX, size), other, size)
            if kind != 7:
                self._set_register(RAX, value, size)
        elif 0x50 <= code < 0x58:
            self.push(self.registers[code & 7 | self.rex_b], 2 if self.short else 8)
        elif 0x58 <= code < 0x60:
            width = 2 if self.short else 8
            self._set_register(code & 7 | self.rex_b, self.pop(width), width)
        elif code == 0x63:
            self._modrm()
            value = self._get(4)
            self._set_register(self.reg, (value ^ 1 << 31) - (1 << 31), size)
        elif code in (0x68, 0x6A):
            self.push(self._fetch(4 if code == 0x68 else 1, True))
        elif code in (0x69, 0x6B):
            width = min(size, 4) if code == 0x69 else 1
            self._modrm(width)
            other = self._fetch(width, True) & ((1 << size * 8) - 1)
            self._set_register(self.reg, self._multiply(self._get(size), other, size), size)
        elif 0x70 <= code < 0x80:
            shift = self._fetch(1, True)
            if self._condition(code & 15):
                self.address += shift
        elif code in (0x80, 0x81, 0x83):
            size = 1 if code == 0x80 else size
            width = min(size, 4) if code == 0x81 else 1
            self._modrm(width)
            other = self._fetch(width, True) & ((1 << size * 8) - 1)
            value = self._arithmetic(self.reg & 7, self._get(size), other, size)
            if self.reg & 7 != 7:
                self._set(value, size)
        elif code in (0x84, 0x85):
            self._modrm()
            size = size if code & 1 else 1
            self._arithmetic(4, self._get(size), self._get_register(self.reg, size), size)
        elif code in (0x86, 0x87):
            self._modrm()
            size = size if code & 1 else 1
            own, other = self._get_register(self.reg, size), self._get(size)
            self._set(own, size)
            self._set_register(self.reg, other, size)
        elif 0x88 <= code < 0x8C:
            self._modrm()
            size = size if code & 1 else 1
            if code & 2:
                self._set_register(self.reg, self._get(size), size)
            else:
                self._set(self._get_register(self.reg, size), size)
        elif code == 0x8D:
            self.segment = 0                # an address, not an access: no segment
            self._modrm()
            self._set_register(self.reg, self.place, size)
        elif code == 0x8F:
            value = self.pop()
            self._modrm()
            self._set(value, 8)
        elif 0x90 <= code < 0x98:
            number = code & 7 | self.rex_b
            if number:
                self._swap_with_rax(number, size)
        elif code == 0x98:
            value, half = self._get_register(RAX, size // 2), 1 << (size * 4 - 1)
            self._set_register(RAX, (value ^ half) - half, size)
        elif code == 0x99:
            top = self._get_register(RAX, size) >> (size * 8 - 1)
            self._set_register(RDX, -top, size)
        elif code == 0x9C:
            self.push(self.flags)
        elif code == 0x9D:
            self.flags = self.pop() & 0xFD5 | 0x202
        elif code in (0xA4, 0xA5, 0xAA, 0xAB):
            self._string(code, size)
        elif code in (0xA8, 0xA9):
            size = size if code & 1 else 1
            self._arithmetic(4, self._get_register(RAX, size), self._immediate(size), size)
        elif 0xB0 <= code < 0xB8:
            self._set_register(code & 7 | self.rex_b, self._fetch(1), 1)
        elif 0xB8 <= code < 0xC0:
            self._set_register(code & 7 | self.rex_b, self._fetch(size), size)
        elif code in (0xC0, 0xC1, 0xD0, 0xD1, 0xD2, 0xD3):
            size = size if code & 1 else 1
            self._modrm(1 if code < 0xD0 else 0)
            count = (self._fetch(1) if code < 0xD0 else 1 if code < 0xD2
                     else self.registers[RCX] & 0xFF)
            self._set(self._shift(self.reg & 7, self._get(size), count, size), size)
        elif code in (0xC2, 0xC3):
            extra = self._fetch(2) if code == 0xC2 else 0
            self.address = self.pop()
            self.registers[RSP] += extra
        elif code in (0xC6, 0xC7):
            size = size if code & 1 else 1
            self._modrm(min(size, 4))
            self._set(self._immediate(size), size)
        elif code == 0xC9:
            self.registers[RSP] = self.registers[5]
            self.registers[5] = self.pop()
        elif code == 0xE8:
            shift = self._fetch(4, True)
            self.push(self.address)
            self.address += shift
        elif code in (0xE9, 0xEB):
            shift = self._fetch(4 if code == 0xE9 else 1, True)
            self.address += shift
        elif code in (0xF5, 0xF8, 0xF9):
            self._flag(CF, code == 0xF9 or code == 0xF5 and not self.flags & CF)
        elif code in (0xF6, 0xF7):
            self._group_f7(size if code & 1 else 1)
        elif code in (0xFC,):
            pass
        elif code in (0xFE, 0xFF):
            self._group_ff(code, size)
        else:
            raise Unknown("one byte form")

    def _immediate(self, size):
        """An immediate operand: at most four bytes, then sign-extended."""
        return self._fetch(min(size, 4), True) & ((1 << size * 8) - 1)

    def _swap_with_rax(self, number, size):
        own, other = self._get_register(RAX, size), self._get_register(number, size)
        self._set_register(RAX, other, size)
        self._set_register(number, own, size)

    def _string(self, code, size):
        """MOVS and STOS, with their repeat prefix."""
        size = size if code & 1 else 1
        count = self.registers[RCX] if self.repeat else 1
        if count > 1 << 20:
            raise Unknown("long string operation")
        for _ in range(count):
            data = (self.memory.read(self.registers[6], size) if code < 0xA8
                    else self._get_register(RAX, size).to_bytes(size, "little"))
            self.memory.write(self.registers[7], data)
            self.registers[7] = (self.registers[7] + size) & M64
            if code < 0xA8:
                self.registers[6] = (self.registers[6] + size) & M64
        if self.repeat:
            self.registers[RCX] = 0

    def _group_f7(self, size):
        at = self.address
        self._modrm()
        kind = self.reg & 7
        if kind < 2:
            self.address = at
            self._modrm(min(size, 4))
            self._arithmetic(4, self._get(size), self._immediate(size), size)
            return
        value, bits, mask = self._get(size), size * 8, (1 << size * 8) - 1
        if kind == 2:
            self._set(~value, size)
        elif kind == 3:
            self._set(self._arithmetic(5, 0, value, size), size)
        elif size == 1:
            raise Unknown("byte multiply or divide")
        elif kind in (4, 5):
            own = self._get_register(RAX, size)
            if kind == 5:
                half = 1 << (bits - 1)
                product = ((own ^ half) - half) * ((value ^ half) - half)
                lost = product != ((product & mask) ^ half) - half
            else:
                product = own * value
                lost = product >> bits
            self._set_register(RAX, product & mask, size)
            self._set_register(RDX, product >> bits & mask, size)
            self._flag(CF, lost)
            self._flag(OF, lost)
        else:
            whole = self._get_register(RDX, size) << bits | self._get_register(RAX, size)
            if not value:
                raise Unknown("division by zero")
            if kind == 7:
                if whole >> (2 * bits - 1):
                    whole -= 1 << 2 * bits
                if value >> (bits - 1):
                    value -= 1 << bits
            quotient = abs(whole) // abs(value) * (1 if (whole < 0) == (value < 0) else -1)
            self._set_register(RAX, quotient & mask, size)
            self._set_register(RDX, whole - quotient * value & mask, size)

    def _group_ff(self, code, size):
        self._modrm()
        kind = self.reg & 7
        size = size if code & 1 else 1
        if kind < 2:
            carry = self.flags & CF
            value = self._arithmetic(0 if kind == 0 else 5, self._get(size), 1, size)
            self._flag(CF, carry)
            self._set(value, size)
        elif kind == 2 and code == 0xFF:
            target = self._get(8)
            self.push(self.address)
            self.address = target
        elif kind == 4 and code == 0xFF:
            self.address = self._get(8)
        elif kind == 6 and code == 0xFF:
            self.push(self._get(8))
        else:
            raise Unknown("group FF")

    def _two_byte(self, code, size):
        if code in (0x0D, 0x18, 0x1F, 0x1E):
            self._modrm()
        elif 0x40 <= code < 0x50:
            self._modrm()
            value = self._get(size)
            self._set_register(self.reg, value if self._condition(code & 15)
                               else self._get_register(self.reg, size), size)
        elif 0x80 <= code < 0x90:
            shift = self._fetch(4, True)
            if self._condition(code & 15):
                self.address += shift
        elif 0x90 <= code < 0xA0:
            self._modrm()
            self._set(int(self._condition(code & 15)), 1)
        elif code in (0xA3, 0xAB, 0xB3, 0xBB, 0xBA):
            self._bit_test(code, size)
        elif code in (0xA4, 0xAC):
            self._modrm(1)
            self._double_shift(code == 0xA4, self._fetch(1), size)
        elif code in (0xA5, 0xAD):
            self._modrm()
            self._double_shift(code == 0xA5, self.registers[RCX] & 0xFF, size)
        elif code == 0xAF:
            self._modrm()
            self._set_register(self.reg, self._multiply(
                self._get_register(self.reg, size), self._get(size), size), size)
        elif code in (0xB0, 0xB1):
            self._modrm()
            size = size if code & 1 else 1
            found = self._get(size)
            self._arithmetic(7, self._get_register(RAX, size), found, size)
            if self.flags & ZF:
                self._set(self._get_register(self.reg, size), size)
            else:
                self._set_register(RAX, found, size)
        elif code in (0xB6, 0xB7, 0xBE, 0xBF):
            self._modrm()
            width = 2 if code & 1 else 1
            value = self._get(width)
            if code >= 0xBE:
                half = 1 << (width * 8 - 1)
                value = (value ^ half) - half
            self._set_register(self.reg, value, size)
        elif code in (0xC0, 0xC1):
            self._modrm()
            size = size if code & 1 else 1
            own, other = self._get_register(self.reg, size), self._get(size)
            total = self._arithmetic(0, other, own, size)
            self._set_register(self.reg, other, size)
            self._set(total, size)
        elif 0xC8 <= code < 0xD0 and size != 2:
            number = code & 7 | self.rex_b
            value = self._get_register(number, size).to_bytes(size, "little")
            self._set_register(number, int.from_bytes(value, "big"), size)
        else:
            self._vector(code, 0, size == 8, None)

    def _bit_test(self, code, size):
        self._modrm(1 if code == 0xBA else 0)
        if code == 0xBA:
            kind, bit = self.reg & 3, self._fetch(1)
            if self.reg & 7 < 4:
                raise Unknown("bit test form")
        else:
            kind, bit = code >> 3 & 3, self._get_register(self.reg, size)
            if self.place is not None and bit >= size * 8:
                raise Unknown("bit test outside its operand")
        bit %= size * 8
        value = self._get(size)
        self._flag(CF, value >> bit & 1)
        if kind:
            self._set((value | 1 << bit, value & ~(1 << bit), value ^ 1 << bit)[kind - 1], size)

    # -- vectors -------------------------------------------------------
    def _vex(self, lead):
        first = self._fetch(1)
        self.rex_r = 0 if first & 0x80 else 8
        wide, table = False, 1
        if lead == 0xC4:
            self.rex_x, self.rex_b = 0 if first & 0x40 else 8, 0 if first & 0x20 else 8
            table = first & 31
            first = self._fetch(1)
            wide = bool(first & 0x80)
        prefix = first & 3
        self.short, self.repeat = prefix == 1, {2: 0xF3, 3: 0xF2}.get(prefix, 0)
        if table != 1:
            raise Unknown("AVX opcode table")
        code = self._fetch(1)
        if code == 0x77:
            return
        self._vector(code, 32 if first & 4 else 16, wide, ~(first >> 3) & 15)

    def _vector(self, code, length, wide, second):
        """SSE (*length* 0) and AVX moves and bit operations."""
        avx, length = bool(length), length or 16
        scalar = {0xF3: 4, 0xF2: 8}.get(self.repeat, 0)
        self._modrm(1 if code == 0xC6 else 0)

        def source(size):
            if self.place is None:
                return self.vectors[self.rm][:size]
            return self.memory.read(self.place, size)

        def keep(number, data, rest=None):
            """Write a vector register; SSE leaves its upper part alone."""
            old = self.vectors[number] if rest is None else rest
            tail = old[len(data):16] + (bytes(16) if avx else self.vectors[number][16:])
            self.vectors[number] = (data + tail if len(data) <= 16 else data)[:32]

        own = self.vectors[self.reg]
        other = self.vectors[second] if second is not None else own
        if code in (0x10, 0x11) and scalar:
            if code == 0x11:
                if self.place is not None:
                    self.memory.write(self.place, own[:scalar])
                else:
                    keep(self.rm, own[:scalar], other if avx else None)
            elif self.place is not None:
                keep(self.reg, source(scalar) + bytes(16 - scalar))
            else:
                keep(self.reg, source(scalar), other if avx else None)
        elif code in (0x10, 0x28, 0x6F):
            keep(self.reg, source(length))
        elif code in (0x11, 0x29, 0x7F, 0xE7, 0x2B):
            if self.place is not None:
                self.memory.write(self.place, own[:length])
            else:
                keep(self.rm, own[:length])
        elif code in (0x13, 0x17) and self.place is not None:
            self.memory.write(self.place, own[:8] if code == 0x13 else own[8:16])
        elif code in (0x12, 0x16) and self.place is not None:
            half = source(8)
            keep(self.reg, half + other[8:16] if code == 0x12 else other[:8] + half)
        elif code == 0x14 and not self.short:
            b = source(16)
            keep(self.reg, other[:4] + b[:4] + other[4:8] + b[4:8])
        elif code in (0x54, 0x55, 0x56, 0x57, 0xDB, 0xEB, 0xEF, 0xDF):
            b = int.from_bytes(source(length), "little")
            a = int.from_bytes(other[:length], "little")
            everything = (1 << length * 8) - 1
            value = (a & b if code in (0x54, 0xDB) else ~a & everything & b
                     if code in (0x55, 0xDF) else a | b if code in (0x56, 0xEB) else a ^ b)
            keep(self.reg, value.to_bytes(length, "little"))
        elif code == 0x6E and self.short:
            size = 8 if wide else 4
            keep(self.reg, self._get(size).to_bytes(size, "little") + bytes(16 - size))
        elif code == 0x7E and self.short:
            size = 8 if wide else 4
            self._set(int.from_bytes(own[:size], "little"), size)
        elif code == 0x7E and self.repeat == 0xF3:
            keep(self.reg, source(8) + bytes(8))
        elif code == 0xD6 and self.short:
            if self.place is not None:
                self.memory.write(self.place, own[:8])
            else:
                keep(self.rm, own[:8] + bytes(8))
        elif code == 0xC6 and not self.short:
            b, order = source(16), self._fetch(1)
            parts = [(other if at < 2 else b)[(order >> at * 2 & 3) * 4:][:4] for at in range(4)]
            keep(self.reg, b"".join(parts))
        elif code in (0x58, 0x59, 0x5C, 0x5E) and scalar == 4:
            a = struct.unpack("<f", other[:4])[0]
            b = struct.unpack("<f", source(4))[0]
            if code == 0x5E and not b:
                raise Unknown("float division by zero")
            value = {0x58: a + b, 0x59: a * b, 0x5C: a - b}.get(code)
            keep(self.reg, struct.pack("<f", a / b if value is None else value),
                 other if avx else None)
        else:
            raise Unknown("vector form")
