//! Reads one x86-64 instruction: how long it is and what it names. EVEX forms are not known.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Memory {
    pub base: Option<u8>,
    pub index: Option<(u8, u8)>, // the register and by how many bits it is shifted
    pub offset: i32,
    /// The offset counts from behind the instruction.
    pub is_relative: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operand {
    Register(u8),
    Memory(Memory),
}

#[derive(Clone, Copy, Debug)]
pub struct Code {
    pub length: usize,
    /// 0: one-byte opcodes, 1: after 0F, 2: after 0F 38, 3: after 0F 3A.
    pub map: u8,
    pub opcode: u8,
    /// 66, F3, F2, or 0; of a VEX form the one it stands for.
    pub prefix: u8,
    pub is_wide: bool, // 64 bits
    /// 66 stands before it, also where a repeat is the prefix that counts.
    pub is_word: bool,
    pub is_vex: bool,
    pub is_long: bool, // 256 bits
    pub reg: u8,
    /// Of a VEX form: the register that it names besides.
    pub third: u8,
    /// The place counts from the thread's block (64, 65).
    pub is_thread: bool,
    /// Without it the one-byte registers 4 to 7 are the second bytes of the first four.
    pub has_rex: bool,
    pub place: Option<Operand>,
    pub value: i64, // the immediate, also the distance of a jump
}

struct Bytes<'a>(&'a [u8], usize);

impl Bytes<'_> {
    fn next(&mut self) -> Option<u8> {
        self.1 += 1;
        self.0.get(self.1 - 1).copied()
    }

    fn signed(&mut self, count: usize) -> Option<i64> {
        let bytes = self.0.get(self.1..self.1 + count)?;
        self.1 += count;
        let value = bytes.iter().rev().fold(0_u64, |value, &byte| value << 8 | u64::from(byte));
        let shift = 64 - 8 * count as u32;
        Some(if count == 0 { 0 } else { (value << shift) as i64 >> shift })
    }
}

fn has_place(map: u8, opcode: u8) -> bool {
    match map {
        0 => match opcode {
            0x00..=0x3F => opcode & 7 < 4,
            0x63 | 0x69 | 0x6B | 0x80..=0x8F | 0xC0 | 0xC1 | 0xC6 | 0xC7 => true,
            0xD0..=0xD3 | 0xD8..=0xDF | 0xF6 | 0xF7 | 0xFE | 0xFF => true,
            _ => false,
        },
        1 => !matches!(opcode, 0x05 | 0x06 | 0x08 | 0x09 | 0x0B | 0x30..=0x37 | 0x77 | 0x80..=0x8F
                       | 0xA0..=0xA2 | 0xA8..=0xAA | 0xC8..=0xCF),
        _ => true,
    }
}

/// How many bytes of a number stand behind the instruction; *reg*: that field of its modrm byte.
fn value_size(code: &Code, reg: u8) -> usize {
    let word = if code.prefix == 0x66 { 2 } else { 4 };
    match (code.map, code.opcode) {
        (0, 0x00..=0x3F) if code.opcode & 7 == 4 => 1,
        (0, 0x00..=0x3F) if code.opcode & 7 == 5 => word,
        (0, 0x68 | 0x69 | 0x81 | 0xA9 | 0xC7) => word,
        (
            0,
            0x6A
            | 0x6B
            | 0x70..=0x80
            | 0x83
            | 0xA8
            | 0xB0..=0xB7
            | 0xC0
            | 0xC1
            | 0xC6
            | 0xCD
            | 0xE0..=0xE7
            | 0xEB,
        ) => 1,
        (0, 0xA0..=0xA3) => 8,
        (0, 0xB8..=0xBF) => {
            if code.is_wide {
                8
            } else {
                word
            }
        }
        (0, 0xC2) => 2,
        (0, 0xC8) => 3,
        (0, 0xE8 | 0xE9) | (1, 0x80..=0x8F) => 4,
        (0, 0xF6) if reg & 7 < 2 => 1,
        (0, 0xF7) if reg & 7 < 2 => word,
        (1, 0x70..=0x73 | 0xA4 | 0xAC | 0xBA | 0xC2 | 0xC4..=0xC6) | (3, _) => 1,
        _ => 0,
    }
}

impl Code {
    /// The instruction that *data* begins with.
    pub fn read(data: &[u8]) -> Option<Self> {
        let mut bytes = Bytes(data, 0);
        let mut code = Self {
            length: 0,
            map: 0,
            opcode: 0,
            prefix: 0,
            is_wide: false,
            is_vex: false,
            is_word: false,
            is_long: false,
            reg: 0,
            third: 0,
            is_thread: false,
            has_rex: false,
            place: None,
            value: 0,
        };
        let mut byte = bytes.next()?;
        while matches!(byte, 0x66 | 0xF2 | 0xF3 | 0x2E | 0x36 | 0x3E | 0x26 | 0x64 | 0x65 | 0xF0) {
            // Of 66 and a repeat the repeat counts; the others change nothing that is told here.
            if matches!(byte, 0xF2 | 0xF3) || byte == 0x66 && code.prefix == 0 {
                code.prefix = byte;
            }
            code.is_thread |= matches!(byte, 0x64 | 0x65);
            code.is_word |= byte == 0x66;
            byte = bytes.next()?;
        }
        let (mut high_reg, mut high_index, mut high_base) = (0, 0, 0);
        match byte {
            0xC4 | 0xC5 => {
                code.is_vex = true;
                let first = bytes.next()?;
                high_reg = !first >> 7 << 3;
                let mut last = first;
                code.map = 1;
                if byte == 0xC4 {
                    (high_index, high_base) = ((!first >> 6 & 1) << 3, (!first >> 5 & 1) << 3);
                    code.map = first & 0x1F;
                    last = bytes.next()?;
                    code.is_wide = last & 0x80 != 0;
                }
                code.prefix = [0, 0x66, 0xF3, 0xF2][usize::from(last & 3)];
                code.is_long = last & 4 != 0;
                code.third = !last >> 3 & 15;
                code.opcode = bytes.next()?;
                if !(1..=3).contains(&code.map) {
                    return None;
                }
            }
            0x62 => return None,
            _ => {
                if byte & 0xF0 == 0x40 {
                    (code.is_wide, code.has_rex) = (byte & 8 != 0, true);
                    (high_reg, high_index, high_base) =
                        ((byte >> 2 & 1) << 3, (byte >> 1 & 1) << 3, (byte & 1) << 3);
                    byte = bytes.next()?;
                }
                if byte == 0x0F {
                    byte = bytes.next()?;
                    code.map = 1;
                    if matches!(byte, 0x38 | 0x3A) {
                        code.map = if byte == 0x38 { 2 } else { 3 };
                        byte = bytes.next()?;
                    }
                }
                code.opcode = byte;
                if code.map == 0
                    && matches!(
                        byte,
                        0x06 | 0x07
                            | 0x0E
                            | 0x16
                            | 0x17
                            | 0x1E
                            | 0x1F
                            | 0x27
                            | 0x2F
                            | 0x37
                            | 0x3F
                            | 0x60
                            | 0x61
                            | 0x82
                            | 0x9A
                            | 0xCE
                            | 0xD4..=0xD6 | 0xEA
                    )
                {
                    return None; // not in 64-bit code
                }
            }
        }
        if has_place(code.map, code.opcode) {
            let modrm = bytes.next()?;
            code.reg = modrm >> 3 & 7 | high_reg;
            code.place = Some(match modrm >> 6 {
                3 => Operand::Register(modrm & 7 | high_base),
                side => {
                    Operand::Memory(memory(&mut bytes, side, modrm & 7, high_index, high_base)?)
                }
            });
        } else {
            code.reg = code.opcode & 7 | high_base; // of push, pop and the short mov
        }
        code.value = bytes.signed(value_size(&code, code.reg))?;
        code.length = bytes.1;
        Some(code)
    }
}

fn memory(bytes: &mut Bytes, side: u8, low: u8, high_index: u8, high_base: u8) -> Option<Memory> {
    let mut found =
        Memory { base: Some(low | high_base), index: None, offset: 0, is_relative: false };
    let mut size = usize::from([0, 1, 4][usize::from(side)] as u8);
    if low == 4 {
        let sib = bytes.next()?;
        let index = sib >> 3 & 7 | high_index;
        found.index = (index != 4).then_some((index, sib >> 6));
        found.base = Some(sib & 7 | high_base);
        if side == 0 && sib & 7 == 5 {
            (found.base, size) = (None, 4);
        }
    } else if side == 0 && low == 5 {
        (found.base, found.is_relative, size) = (None, true, 4);
    }
    found.offset = bytes.signed(size)? as i32;
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::{Code, Memory, Operand};

    #[test]
    fn lengths_and_places() {
        for (bytes, length) in [
            (&[0x48, 0x8D, 0x05, 1, 0, 0, 0][..], 7),
            (&[0x90], 1),
            (&[0xC5, 0xF8, 0x11, 0x44, 0x24, 0x40], 6),
            (&[0x48, 0xC7, 0x45, 0xE8, 4, 0, 0, 0], 8),
            (&[0x49, 0xBF, 1, 2, 3, 4, 5, 6, 7, 8], 10),
            (&[0x66, 0x0F, 0x1F, 0x44, 0, 0], 6),
            (&[0xF7, 0xD8], 2),
            (&[0xF7, 0xC0, 1, 0, 0, 0], 6),
            (&[0xC4, 0xE3, 0x79, 0x16, 0xC0, 2], 6),
            (&[0x41, 0xFF, 0x50, 8], 4),
        ] {
            assert_eq!(Code::read(bytes).map(|code| code.length), Some(length), "{bytes:x?}");
        }
        let found = Code::read(&[0x4E, 0x8D, 0x44, 0xA5, 0xF0]).unwrap(); // lea r8, [rbp+r12*4-10]
        let place = Memory { base: Some(5), index: Some((12, 2)), offset: -16, is_relative: false };
        assert_eq!((found.reg, found.place), (8, Some(Operand::Memory(place))));
        assert!(Code::read(&[0x48, 0x8D]).is_none());
    }
}
