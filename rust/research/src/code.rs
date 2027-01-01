//! What stands in the code, told by its bytes alone, SSE and AVX forms alike. A rare hit can be
//! the middle of another instruction: confirm it in Binary Ninja.
use crate::decode::Code;
use crate::exe::{Exe, number};
use crate::instruction::{Instruction, byte};

/// Is its opcode one of the 0F map, or the broadcast?
fn is_wide(found: &Instruction) -> bool {
    found.map == 1 || found.vex && found.opcode == 0x18
}

/// What an instruction does with its place in memory; *reg*: that field of its modrm byte.
pub fn access(found: &Instruction, reg: u8) -> &'static str {
    let writes = match (is_wide(found), found.opcode) {
        (false, 0x8D) => return "address",
        (false, 0xFF) if reg == 2 || reg == 4 => return "call",
        (false, 0x80 | 0x81 | 0x83) => reg != 7, // 7 compares
        (false, 0xFE | 0xFF) => true,
        (
            false,
            0x00 | 0x01 | 0x08 | 0x09 | 0x20 | 0x21 | 0x28 | 0x29 | 0x30 | 0x31 | 0x88 | 0x89
            | 0xC6 | 0xC7,
        ) => true,
        (true, 0x7E) => found.prefix != 0xF3, // with F3 it loads
        (true, 0x11 | 0x13 | 0x17 | 0x29 | 0x2B | 0x7F | 0xD6 | 0xE7 | 0x90..=0x9F) => true,
        _ => false,
    };
    if writes { "write" } else { "read" }
}

/// Every [register + *displacement*] with a displacement of 32 bits, and what is done there.
pub fn field_uses(exe: &Exe, displacement: i32) -> Vec<(u64, &'static str)> {
    let data = &exe.data;
    let pattern = displacement.to_le_bytes();
    exe.search(true, |range, section| {
        let end = section.offset + section.size;
        range
            .filter(|&at| at + 4 <= end && data[at..at + 4] == pattern)
            .filter_map(|at| {
                let modrm = [(1, false), (2, true)]
                    .into_iter()
                    .find(|&(back, indexed)| {
                        let value = byte(data, at, back);
                        value >> 6 == 2 && (value & 7 == 4) == indexed
                    })
                    .map(|(back, _)| at - back)?;
                let value = data[modrm];
                let found = Instruction::before(data, modrm);
                let (first, kind) = if !is_wide(&found) && found.opcode < 0x40 && value >= 0xB8 {
                    (modrm, "constant?") // rather "mov register, constant" (B8 to BF)
                } else {
                    (found.first, access(&found, value >> 3 & 7))
                };
                Some((section.start + first as u64 - section.offset as u64, kind))
            })
            .collect()
    })
}

/// The instructions that reach *target* with a 32-bit operand, by address: a call or jump, or
/// another use relative to the instruction.
pub fn code_refs(exe: &Exe, target: u64) -> Vec<(u64, &'static str)> {
    let data = &exe.data;
    exe.search(true, |range, section| {
        let end = (section.offset + section.size).min(data.len());
        let from = range.start.max(section.offset + 1);
        // The displacement that reaches the target from the first place; one less for each next.
        let reach = target.wrapping_sub(section.start + (from - section.offset) as u64 + 4) as i64;
        (from..range.end.min(end.saturating_sub(3)))
            .zip((i64::MIN..=reach).rev())
            .filter_map(|(at, wanted)| {
                let there = i32::from_le_bytes(data[at..at + 4].try_into().ok()?);
                let behind = wanted - i64::from(there); // bytes of an immediate behind it
                if !matches!(behind, 0 | 1 | 2 | 4) {
                    return None;
                }
                // A conditional jump with a 32-bit distance (0F 80 to 0F 8F): a branch, or a
                // call that ends its function on a condition.
                let is_long_jump = at >= section.offset + 2 && data[at - 2] == 0x0F;
                let (first, kind) = match data[at - 1] {
                    0xE8 | 0xE9 if behind == 0 => (at - 1, "call"),
                    0x80..=0x8F if behind == 0 && is_long_jump => (at - 2, "call"),
                    modrm if modrm & 0xC7 == 0x05 => {
                        let first = Instruction::before(data, at - 1).first;
                        // Its own length says how many bytes stand behind the operand: another
                        // count reaches a neighbour of the target, not the target.
                        let ends = Code::read(&data[first..]).map(|code| first + code.length);
                        if ends.is_some_and(|ends| ends as i64 != at as i64 + 4 + behind) {
                            return None;
                        }
                        (first, "use")
                    }
                    _ => return None,
                };
                Some((section.start + (first.max(section.offset) - section.offset) as u64, kind))
            })
            .collect()
    })
}

/// Every address of the *span* that an instruction names, and where: counted from behind itself, or from the beginning
/// of the program beside an index (`[base + index * 8 + table]`).
pub fn uses_in(exe: &Exe, span: std::ops::Range<u64>) -> Vec<(u64, u64)> {
    let data = &exe.data;
    exe.search(true, |range, section| {
        let address = |at: usize| section.start + (at - section.offset) as u64;
        let end = (section.offset + section.size).min(data.len()).saturating_sub(6);
        let one = |at: usize| {
            let (modrm, sib) = (data[at], data[at + 1]);
            let (is_relative, from) = match modrm & 0xC7 {
                0x05 => (true, at + 1),
                0x84 if sib != 0x24 => (false, at + 2),
                _ => return None,
            };
            let there = i32::from_le_bytes(data[from..from + 4].try_into().ok()?);
            let to = |counted: u64| counted.wrapping_add_signed(i64::from(there));
            let near = if is_relative { to(address(from + 4)) } else { to(exe.base) };
            if !(span.start..span.end + 4).contains(&near) {
                return None;
            }
            let first = Instruction::before(data, at).first;
            let size = Code::read(&data[first..])?.length;
            let exact = if is_relative { to(address(first + size)) } else { near };
            (first + size >= from + 4 && span.contains(&exact)).then(|| (exact, address(first)))
        };
        (range.start.max(section.offset + 1)..range.end.min(end)).filter_map(one).collect()
    })
}

/// A constant that an instruction takes: where, what it does with it, the constant's address
/// and the four floats there.
pub type Constant = (u64, &'static str, u64, [f32; 4]);

/// The constants that the code from *low* to *high* works with.
pub fn floats(exe: &Exe, low: u64, high: u64) -> Vec<Constant> {
    let (Some(begin), Some(last)) = (exe.offset(low), exe.offset(high - 1)) else {
        return Vec::new();
    };
    let data = &exe.data;
    (begin + 2..last.saturating_sub(3))
        .filter(|&modrm| data[modrm] & 0xC7 == 0x05)
        .filter_map(|modrm| {
            let found = Instruction::before(data, modrm);
            let name = (is_wide(&found) && found.first >= begin)
                .then_some(found.opcode)
                .and_then(float_name)?;
            let end = modrm + 5 + usize::from(found.opcode == 0xC2);
            let there = i32::from_le_bytes(number(data, modrm + 1)?);
            let target = (low + (end - begin) as u64).wrapping_add_signed(i64::from(there));
            let at = exe.offset(target)?;
            let mut values = [0.0; 4];
            for (index, value) in values.iter_mut().enumerate() {
                *value = f32::from_le_bytes(number(data, at + 4 * index)?);
            }
            Some((low + (found.first - begin) as u64, name, target, values))
        })
        .collect()
}

fn float_name(opcode: u8) -> Option<&'static str> {
    Some(match opcode {
        0x10 | 0x28 => "load",
        0x18 => "broadcast",
        0x2E | 0x2F | 0xC2 => "compare",
        0x51 => "sqrt",
        0x54 => "and",
        0x57 => "xor",
        0x58 => "add",
        0x59 => "mul",
        0x5C => "sub",
        0x5D => "min",
        0x5E => "div",
        0x5F => "max",
        _ => return None,
    })
}

/// The targets of the table of functions at *address*: each as it stands there, and where the
/// jump goes when it is nothing but one. At most *count* of them, up to
/// the first that is not in the code.
pub fn slots(exe: &Exe, address: u64, count: Option<usize>) -> Vec<(u64, Option<u64>)> {
    let read = |index: usize| {
        let at = exe.offset(address + 8 * index as u64)?;
        number(&exe.data, at).map(u64::from_le_bytes)
    };
    (0..count.unwrap_or(usize::MAX))
        .map_while(read)
        .take_while(|&target| exe.in_code(target))
        .map(|target| (target, exe.jump(target)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::code_refs;
    use crate::exe::Exe;

    const START: u64 = 0x1_4000_1000;

    #[test]
    fn a_long_conditional_jump_is_found_like_a_call() {
        // jp +1, ret, nop, and a call back to where the jump goes.
        let code = [0x0F, 0x8A, 1, 0, 0, 0, 0xC3, 0x90, 0xE8, 0xFA, 0xFF, 0xFF, 0xFF, 0xC3];
        let exe = Exe::of_code(&code);
        assert_eq!(code_refs(&exe, START + 7), [(START, "call"), (START + 8, "call")]);
        assert!(code_refs(&exe, START + 6).is_empty());
    }
}
