//! Who reads and writes the fields of a structure: [register + offset], also offsets below 0x80,
//! which take one byte. Told by the bytes alone, as in `code`.
use std::collections::{BTreeMap, HashMap};

use crate::code;
use crate::decode::{Code, Operand};
use crate::exe::{Exe, Section, number};
use crate::flow;
use crate::instruction::Instruction;

/// The offset, and the number of the base register's low three bits.
struct Place {
    offset: i32,
    base: u8,
}

/// The place in memory that a modrm byte at *modrm* names, if it is [register + offset] and not
/// on the stack.
fn place(data: &[u8], modrm: usize) -> Option<Place> {
    let value = data[modrm];
    let long = match value >> 6 {
        1 => false,
        2 => true,
        _ => return None,
    };
    let indexed = value & 7 == 4;
    let at = modrm + 1 + usize::from(indexed);
    let base = if indexed { *data.get(modrm + 1)? & 7 } else { value & 7 };
    let offset = if long {
        i32::from_le_bytes(number(data, at)?)
    } else {
        i32::from(i8::from_le_bytes(number(data, at)?))
    };
    Some(Place { offset, base })
}

fn is_stack(found: &Instruction, place: &Place) -> bool {
    place.base == 4 && !found.high_base
}

pub struct Use {
    pub address: u64,
    pub offset: i32,
    pub what: &'static str,
}

fn uses(
    exe: &Exe,
    offsets: &[i32],
    what: impl Fn(&Instruction, u8) -> Option<&'static str> + Sync,
) -> Vec<Use> {
    let data = &exe.data;
    exe.search(true, |range, section| {
        range
            .filter_map(|modrm| {
                let place = place(data, modrm).filter(|place| offsets.contains(&place.offset))?;
                let found = Instruction::before(data, modrm);
                let what =
                    what(&found, data[modrm] >> 3 & 7).filter(|_| !is_stack(&found, &place))?;
                Some(Use { address: address(section, found.first), offset: place.offset, what })
            })
            .collect()
    })
}

fn address(section: &Section, at: usize) -> u64 {
    section.start + at as u64 - section.offset as u64
}

/// Every instruction that writes one of the *offsets*, and how many places only looked like one.
pub fn writers(exe: &Exe, offsets: &[i32]) -> (Vec<Use>, usize) {
    real(exe, uses(exe, offsets, Instruction::change))
}

/// Every instruction between *first* and *last* that names [register + *offset*], and what it does there. For offsets
/// below 0x80, which are too common to ask for in all of the code.
pub fn named(exe: &Exe, offset: i32, (first, last): (u64, u64)) -> Vec<Use> {
    let mut found = uses(exe, &[offset], |found, reg| Some(code::access(found, reg)));
    found.retain(|one| (first..last).contains(&one.address));
    real(exe, found).0
}

/// Those of *found* that the function around them really has, read from its start, and how many
/// lie inside another instruction. Where the code cannot be read, and in a leaf function, whose
/// start is not certain, each one stays.
fn real(exe: &Exe, found: Vec<Use>) -> (Vec<Use>, usize) {
    let mut functions: HashMap<u64, Vec<(u64, Code)>> = HashMap::new();
    let before = found.len();
    let is_real = |one: &Use| {
        let Some(&(start, _)) = exe.function(one.address).first() else { return true };
        let codes = functions.entry(start).or_insert_with(|| flow::instructions(exe, start));
        let behind = codes.partition_point(|own| own.0 <= one.address);
        let Some((first, code)) = behind.checked_sub(1).map(|at| codes[at]) else { return true };
        one.address >= first + code.length as u64 || names(&code, one.offset)
    };
    let mut found = found;
    found.retain(is_real);
    let away = before - found.len();
    (found, away)
}

fn names(code: &Code, offset: i32) -> bool {
    matches!(code.place, Some(Operand::Memory(own)) if own.offset == offset && !own.is_relative)
}

/// The functions that store to all of the *offsets*, with the places.
pub fn storing(exe: &Exe, offsets: &[i32]) -> BTreeMap<u64, Vec<Use>> {
    together(exe, offsets, real(exe, uses(exe, offsets, Instruction::store)).0)
}

/// The functions that take floats from all of the *offsets*, with the places.
pub fn loading(exe: &Exe, offsets: &[i32]) -> BTreeMap<u64, Vec<Use>> {
    let found = uses(exe, offsets, |found, _| found.loads_float().then_some("load"));
    together(exe, offsets, real(exe, found).0)
}

fn together(exe: &Exe, offsets: &[i32], found: Vec<Use>) -> BTreeMap<u64, Vec<Use>> {
    let mut functions: BTreeMap<u64, Vec<Use>> = BTreeMap::new();
    for one in found {
        functions.entry(exe.owner(one.address)).or_default().push(one);
    }
    functions.retain(|_, uses| {
        offsets.iter().all(|&offset| uses.iter().any(|one| one.offset == offset))
    });
    functions
}

/// Where the code takes the pointer at *global* into a register and, within *window* bytes behind
/// that, uses the field at *offset* of what it points to: (load, the use).
pub fn through_global(exe: &Exe, global: u64, offset: i32, window: usize) -> Vec<(u64, Use)> {
    let data = &exe.data;
    exe.search(true, |range, section| {
        range
            .filter_map(|at| {
                let [rex, 0x8B, modrm] = number(data, at)? else { return None };
                let there = i32::from_le_bytes(number(data, at + 3)?);
                let next = address(section, at + 7);
                if !(0x48..=0x4F).contains(&rex)
                    || modrm & 0xC7 != 5
                    || next.wrapping_add_signed(i64::from(there)) != global
                {
                    return None;
                }
                let behind = &data[at + 7..(at + 7 + window).min(data.len())];
                let found = uses_of(behind, modrm >> 3 & 7 | (rex & 4) << 1, offset);
                let one = move |(away, what)| {
                    let address = address(section, at + 7 + away);
                    (next - 7, Use { address, offset, what })
                };
                Some(found.into_iter().map(one))
            })
            .flatten()
            .collect()
    })
}

/// What the instructions in *data* do with the field at *offset* of what *register* points to, and
/// where. Copies of the pointer in other registers count too; a register that gets something else
/// does not any more.
fn uses_of(data: &[u8], register: u8, offset: i32) -> Vec<(usize, &'static str)> {
    let (mut held, mut found, mut at) = (1_u16 << register, Vec::new(), 0);
    // Padding ends the function.
    while held != 0 && !data[at..].starts_with(&[0xCC, 0xCC]) {
        let Some(code) = Code::read(&data[at..]) else { break };
        let holds = |own: u8| held >> own & 1 != 0;
        let what = Instruction {
            first: at,
            opcode: code.opcode,
            map: code.map,
            vex: code.is_vex,
            prefix: code.prefix,
            high_base: false,
        };
        let is_plain = code.map == 0 && !code.is_vex;
        if let Some(Operand::Memory(own)) = &code.place
            && own.offset == offset
            && own.base.is_some_and(holds)
        {
            let is_address = is_plain && code.opcode == 0x8D;
            let what = what.change(code.reg & 7);
            found.push((at, what.unwrap_or(if is_address { "address" } else { "read" })));
        }
        let (into, from) = match (is_plain, code.opcode, &code.place) {
            (true, 0x8B, Some(Operand::Register(from))) => (Some(code.reg), Some(*from)),
            (true, 0x89, Some(Operand::Register(into))) => (Some(*into), Some(code.reg)),
            (true, 0x8B | 0x8D, _) => (Some(code.reg), None),
            _ => (None, None),
        };
        if let Some(into) = into {
            let is_copy = from.is_some_and(holds) && code.is_wide;
            held = held & !(1 << into) | u16::from(is_copy) << into;
        }
        at += code.length;
        if at >= data.len() {
            break;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    /// mov [rbp-80h],rax and the lea behind it, at 0x1425c1c87 of Anno 117: the bytes from its
    /// third one on look like an `or` that writes +0x3c.
    #[test]
    fn what_begins_inside_an_instruction_is_none() {
        let code = Code::read(&[0x48, 0x89, 0x45, 0x80, 0x4C, 0x8D, 0x3C, 0x03]).unwrap();
        assert_eq!(code.length, 4);
        assert!(names(&code, -0x80));
        assert!(!names(&code, 0x3C));
    }

    /// Behind `mov r9,[1472E71B0h]` at 0x1425f5552 of Anno 117, with a copy and its end added.
    #[test]
    fn a_pointer_is_followed_until_its_register_gets_something_else() {
        let mut code = vec![0x44, 0x8B, 0x5C, 0x24, 0x48]; // mov r11d,[rsp+48h]
        code.extend([0x45, 0x8B, 0x81, 0xD4, 1, 0, 0]); // mov r8d,[r9+1D4h]
        code.extend([0x49, 0x8B, 0xC1]); // mov rax,r9
        code.extend([0x4C, 0x8B, 0x0B]); // mov r9,[rbx]
        code.extend([0x41, 0x83, 0xB9, 0xD4, 1, 0, 0, 1]); // cmp [r9+1D4h],1: another thing
        code.extend([0xC7, 0x80, 0xD4, 1, 0, 0, 2, 0, 0, 0]); // mov [rax+1D4h],2
        assert_eq!(uses_of(&code, 9, 0x1D4), [(5, "read"), (26, "mov constant")]);
    }
}
