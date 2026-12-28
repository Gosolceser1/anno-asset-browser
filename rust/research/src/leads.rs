//! Where an instruction leads that counts from behind itself: a place in the data, a call, a jump.
use std::collections::HashSet;

use crate::decode::{Code, Operand};
use crate::exe::{Exe, number};
use crate::instruction::Instruction;

const LONGEST: usize = 16; // bytes of an instruction

/// The instruction whose four bytes of distance stand at *at* of the file: where it begins there, and the address it
/// leads to. *address*: that of the byte at *at*.
pub fn target(data: &[u8], at: usize, address: u64) -> Option<(usize, u64)> {
    let before = at.checked_sub(1)?;
    let first = match data[before] {
        own if own & 0xC7 == 0x05 => Instruction::before(data, before).first,
        0xE8 | 0xE9 => before,
        0x80..=0x8F if before > 0 && data[before - 1] == 0x0F => before - 1,
        _ => return None,
    };
    let code = Code::read(data.get(first..(first + LONGEST).min(data.len()))?)?;
    let far = match code.place {
        Some(Operand::Memory(place)) if place.is_relative => i64::from(place.offset),
        None => code.value,
        _ => return None,
    };
    let behind = address + (first + code.length).checked_sub(at)? as u64;
    Some((first, behind.wrapping_add_signed(far)))
}

/// The instructions that take something from one of the *places* in the data, each with that place.
pub fn uses(exe: &Exe, places: &HashSet<u64>) -> Vec<(u64, u64)> {
    let (Some(low), Some(high)) = (places.iter().min(), places.iter().max()) else {
        return Vec::new();
    };
    let near = low.saturating_sub(4)..=*high;
    let data = &exe.data;
    exe.search(true, |range, section| {
        let end = range.end.min((section.offset + section.size).min(data.len()).saturating_sub(3));
        let is_place = |&at: &usize| data[at - 1] & 0xC7 == 0x05;
        (range.start.max(section.offset + 1)..end)
            .filter(is_place)
            .filter_map(|at| {
                let address = section.start + (at - section.offset) as u64;
                let far = i32::from_le_bytes(number(data, at)?);
                if !near.contains(&(address + 4).wrapping_add_signed(far.into())) {
                    return None;
                }
                let (first, place) = target(data, at, address)?;
                places.contains(&place).then(|| (address - (at - first) as u64, place))
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::target;

    #[test]
    fn it_counts_from_behind_the_whole_instruction() {
        // cmp dword ptr [rip+10h], 5 : one more byte behind the distance.
        let own = [0x90, 0x83, 0x3D, 0x10, 0, 0, 0, 5];
        assert_eq!(target(&own, 3, 0x1003), Some((1, 0x1018)));
        // movss xmm0, [rip+10h]
        let own = [0xF3, 0x0F, 0x10, 0x05, 0x10, 0, 0, 0];
        assert_eq!(target(&own, 4, 0x1004), Some((0, 0x1018)));
        let own = [0x90, 0xE8, 0xFB, 0xFF, 0xFF, 0xFF];
        assert_eq!(target(&own, 2, 0x1002), Some((1, 0x1001)));
        assert_eq!(target(&[0x90, 0x90, 1, 0, 0, 0], 2, 0x1002), None);
    }
}
