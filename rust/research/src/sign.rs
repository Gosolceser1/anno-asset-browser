//! The bytes by which a place in an exe is found again after an update of the game: whole instructions from there on, as
//! few as stand nowhere else. What an update moves is left open (`??`): the distance of a call, of a jump into another
//! part, and of what an instruction takes from the data.
use std::fmt::Write as _;

use crate::decode::{Code, Operand};
use crate::exe::Exe;
use crate::flow;
use crate::patterns::Pattern;

const LONGEST: usize = 160; // bytes of a pattern
const FIRST: usize = 5; // known bytes that are looked for in the whole exe
const FAR: i32 = 0x10_0000; // from here on a distance counts from the beginning of the exe, and moves with it
const SHOWN: usize = 4; // other places that are told

/// Where in an instruction the four bytes stand that an update changes.
pub fn open(bytes: &[u8], code: &Code) -> Option<usize> {
    let last = code.length.checked_sub(4)?;
    let moves = match code.place {
        Some(Operand::Memory(own)) if own.is_relative || own.offset >= FAR => own.offset,
        // E8: call, E9: jmp, 0F 80 to 0F 8F: a jump on a condition.
        None if matches!((code.map, code.opcode), (0, 0xE8 | 0xE9) | (1, 0x80..=0x8F)) => {
            return Some(last);
        }
        _ => return None,
    };
    (1..=last).find(|at| bytes[*at..*at + 4] == moves.to_le_bytes())
}

fn written(bytes: &[u8], open: Option<usize>, to: &mut String) -> usize {
    let is_open = |at: usize| open.is_some_and(|own| (own..own + 4).contains(&at));
    for (at, byte) in bytes.iter().enumerate() {
        if is_open(at) {
            to.push_str("??");
        } else {
            let _ = write!(to, "{byte:02x}");
        }
    }
    bytes.len() - if open.is_some() { 4 } else { 0 }
}

/// The patterns for *address*, each an instruction longer than the one before, the first with enough known bytes to be
/// looked for. None where no instruction begins.
pub fn grown(exe: &Exe, address: u64) -> Vec<String> {
    let all = flow::instructions(exe, exe.owner(address));
    let (mut next, mut known) = (address, 0);
    let (mut text, mut found) = (String::new(), Vec::new());
    for (_, code) in all.iter().skip_while(|own| own.0 != address) {
        let bytes = exe.offset(next).and_then(|at| exe.data.get(at..at + code.length));
        let Some(bytes) = bytes else { break };
        let Some(own) = Code::read(bytes) else { break };
        known += written(bytes, open(bytes, &own), &mut text);
        next += bytes.len() as u64;
        if known >= FIRST {
            found.push(text.clone());
        }
        if text.len() / 2 > LONGEST {
            break;
        }
    }
    found
}

/// The pattern for *address*, and how many other places it fits.
pub fn of(exe: &Exe, address: u64) -> Result<(String, Vec<u64>), String> {
    let all = flow::instructions(exe, exe.owner(address));
    let mut next = address;
    let (mut text, mut known) = (String::new(), 0);
    let mut places: Option<Vec<u64>> = None;
    for (_, code) in all.iter().skip_while(|own| own.0 != address) {
        let Some(at) = exe.offset(next) else { break };
        let bytes = exe.data.get(at..at + code.length).ok_or("behind the end of the exe")?;
        // What is told of an instruction holds for the one that stands behind the last one.
        let Some(own) = Code::read(bytes) else { break };
        known += written(bytes, open(bytes, &own), &mut text);
        next += bytes.len() as u64;
        if known < FIRST {
            continue;
        }
        let pattern = Pattern::of(&text)?;
        let found = match places.take() {
            Some(before) => before.into_iter().filter(|own| pattern.is_at(exe, *own)).collect(),
            None => pattern.places(exe),
        };
        let is_done = found.len() <= 1 || text.len() / 2 > LONGEST;
        places = Some(found);
        if is_done {
            break;
        }
    }
    let Some(places) = places else {
        return Err(format!(
            "{address:#x}: no instruction begins there, or too little stands behind it"
        ));
    };
    Ok((text, places.into_iter().filter(|own| *own != address).collect()))
}

pub fn told(exe: &Exe, address: u64) -> String {
    match of(exe, address) {
        Ok((text, others)) if others.is_empty() => {
            format!("{address:#x}  {text}  stands once, {} bytes\n", text.len() / 2)
        }
        Ok((text, others)) => {
            let first: Vec<String> =
                others.iter().take(SHOWN).map(|own| format!("{own:#x}")).collect();
            format!(
                "{address:#x}  {text}  NOT ALONE: {} other places ({}); take a place before it or more behind it\n",
                others.len(),
                first.join(", ")
            )
        }
        Err(why) => format!("{why}\n"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_moves_is_left_open() {
        let of = |bytes: &[u8]| {
            let mut text = String::new();
            let code = Code::read(bytes).unwrap();
            assert_eq!(code.length, bytes.len());
            written(bytes, open(bytes, &code), &mut text);
            text
        };
        assert_eq!(of(&[0xE8, 0x90, 0xDD, 0x08, 0]), "e8????????"); // call
        assert_eq!(of(&[0x74, 0x27]), "7427"); // a short jump stays in its function
        assert_eq!(of(&[0x48, 0x8D, 0x0D, 1, 2, 3, 0]), "488d0d????????"); // lea rcx,[rip+..]
        // cmp dword ptr [rip+..],7: a number stands behind the distance.
        assert_eq!(of(&[0x83, 0x3D, 1, 2, 3, 0, 7]), "833d????????07");
        assert_eq!(of(&[0xB8, 0x6F, 1, 0, 0]), "b86f010000"); // mov eax,16Fh
        assert_eq!(of(&[0x48, 0x8B, 0x81, 0x80, 1, 0, 0]), "488b8180010000"); // a field
    }

    #[test]
    fn as_many_bytes_as_stand_once() {
        // mov eax,1; ret; then the same with 2 and a call before it.
        let code = [0xB8, 1, 0, 0, 0, 0xC3, 0xCC, 0xCC, 0xB8, 1, 0, 0, 0, 0x90, 0xC3];
        let exe = Exe::of_code(&code);
        let start = exe.sections[0].start;
        let (text, others) = of(&exe, start).unwrap();
        assert_eq!((text.as_str(), others.len()), ("b801000000c3", 0));
        assert!(of(&exe, start + 1).is_err());
    }
}
