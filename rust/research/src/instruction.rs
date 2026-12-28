//! One instruction, told by the bytes before its modrm byte.

pub struct Instruction {
    /// Where it begins in the file.
    pub first: usize,
    pub opcode: u8,
    /// 0: one-byte opcodes, 1: after 0F, 2 and 3: the later maps, which only VEX forms show here.
    pub map: u8,
    pub vex: bool,
    /// 66, F3, F2, or 0; of a VEX form the one it stands for.
    pub prefix: u8,
    /// The register that the modrm byte names as the base is one of r8 to r15.
    pub high_base: bool,
}

pub fn byte(data: &[u8], at: usize, back: usize) -> u8 {
    at.checked_sub(back).and_then(|at| data.get(at)).copied().unwrap_or(0)
}

impl Instruction {
    /// The instruction whose modrm byte is at *modrm*. VEX first: its bytes also read as plain
    /// instructions.
    pub fn before(data: &[u8], modrm: usize) -> Self {
        let before = |back| byte(data, modrm, back);
        let opcode = before(1);
        let vector = opcode >= 0x10 && !(0x80..=0x8F).contains(&opcode); // no VEX form of these
        let meant = |bits: u8| [0, 0x66, 0xF3, 0xF2][usize::from(bits & 3)];
        if before(3) == 0xC5 && vector {
            let prefix = meant(before(2));
            return Self { first: modrm - 3, opcode, map: 1, vex: true, prefix, high_base: false };
        }
        let map = before(3) & 0x1F;
        if before(4) == 0xC4 && (1..=3).contains(&map) && vector {
            let (prefix, high_base) = (meant(before(2)), before(3) & 0x20 == 0);
            return Self { first: modrm - 4, opcode, map, vex: true, prefix, high_base };
        }
        let wide = before(2) == 0x0F && !(0x80..=0x8F).contains(&opcode); // those are jumps
        let mut back = if wide { 2 } else { 1 };
        let rex = Some(before(back + 1)).filter(|byte| (0x40..=0x4F).contains(byte));
        back += usize::from(rex.is_some());
        let prefix = Some(before(back + 1)).filter(|byte| matches!(byte, 0x66 | 0xF2 | 0xF3));
        back += usize::from(prefix.is_some());
        Self {
            first: modrm.saturating_sub(back),
            opcode,
            map: wide.into(),
            vex: false,
            prefix: prefix.unwrap_or(0),
            high_base: rex.is_some_and(|rex| rex & 1 != 0),
        }
    }

    /// What it writes to its place in memory, if it does; *reg*: that field of its modrm byte.
    pub fn store(&self, reg: u8) -> Option<&'static str> {
        Some(match (self.map, self.opcode) {
            (0, 0x88 | 0x89) => "mov",
            (0, 0xC6 | 0xC7) if reg == 0 => "mov constant",
            (1, 0x11 | 0x13 | 0x17 | 0x29 | 0x2B | 0x7F | 0xD6 | 0xE7) => "mov vector",
            (1, 0x7E) if self.prefix == 0x66 => "mov vector",
            _ => return None,
        })
    }

    /// The same, or how it changes what is there.
    pub fn change(&self, reg: u8) -> Option<&'static str> {
        self.store(reg).or_else(|| match (self.map, self.opcode) {
            (0, 0x80 | 0x81 | 0x83) => {
                ["add", "or", "adc", "sbb", "and", "sub", "xor"].get(usize::from(reg)).copied()
            }
            (0, 0xFE | 0xFF) => ["inc", "dec"].get(usize::from(reg)).copied(),
            _ => None,
        })
    }

    /// Does it take floats from its place in memory?
    pub fn loads_float(&self) -> bool {
        match self.map {
            1 => matches!(
                self.opcode,
                0x10 | 0x12 | 0x16 | 0x28 | 0x2E | 0x2F | 0x51 | 0x54 | 0x57 | 0x58 | 0x59 | 0x5C
                    ..=0x5F | 0xC2
            ),
            2 => matches!(self.opcode, 0x18 | 0x96..=0x9F | 0xA6..=0xAF | 0xB6..=0xBF),
            _ => false,
        }
    }
}
