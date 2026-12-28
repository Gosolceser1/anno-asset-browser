//! From the name of a tag in a game file to the code that reads it.
use std::collections::{BTreeMap, HashMap, HashSet};

use crate::exe::{Exe, number};

const REGISTERS: [&str; 8] = ["rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi"];
const BEFORE: usize = 96; // how far around a tag its reader's call and field are looked for
const BEHIND: usize = 64;

/// A place where the code takes the address of a tag's name.
pub struct Site {
    pub name: u64,
    pub address: u64,
    /// The register that gets the address.
    pub register: String,
    pub reader: Option<Reader>,
}

/// The call that reads the tag, and where the value goes.
#[derive(Clone)]
pub struct Reader {
    /// None: a target that is read from somewhere.
    pub call: Option<u64>,
    pub field: Option<String>,
}

/// The addresses of each of the *tags* as a whole ASCII string, anywhere in the file.
pub fn names(exe: &Exe, tags: &[String]) -> HashMap<String, Vec<u64>> {
    let wanted: HashMap<&[u8], &String> = tags.iter().map(|tag| (tag.as_bytes(), tag)).collect();
    let longest = tags.iter().map(String::len).max().unwrap_or(0);
    let mut found: HashMap<String, Vec<u64>> = HashMap::new();
    for code in [true, false] {
        let hits = exe.search(code, |range, section| {
            range
                .filter_map(|at| {
                    if at == 0 || exe.data[at - 1] != 0 || !(0x20..0x7F).contains(&exe.data[at]) {
                        return None;
                    }
                    let rest = &exe.data[at..(at + longest + 1).min(exe.data.len())];
                    let text = &rest[..rest.iter().position(|&byte| byte == 0)?];
                    let address = section.start + (at - section.offset) as u64;
                    wanted.get(text).map(|&tag| (tag, address))
                })
                .collect()
        });
        for (tag, address) in hits {
            found.entry(tag.clone()).or_default().push(address);
        }
    }
    found.values_mut().for_each(|addresses| addresses.sort_unstable());
    found
}

/// The address that a `lea` at offset *at* of the file takes, the instruction being at *address*.
pub fn taken(exe: &Exe, at: usize, address: u64) -> Option<u64> {
    let [0x48 | 0x4C, 0x8D, modrm] = number(&exe.data, at)? else { return None };
    let there = i32::from_le_bytes(number(&exe.data, at + 3)?);
    (modrm & 0xC7 == 5).then(|| (address + 7).wrapping_add_signed(i64::from(there)))
}

/// Every wanted address that the code takes, and where.
pub fn leas(exe: &Exe, is_wanted: impl Fn(u64) -> bool + Sync) -> Vec<(u64, u64)> {
    exe.search(true, |range, section| {
        range
            .filter_map(|at| {
                let address = section.start + (at - section.offset) as u64;
                let place = taken(exe, at, address).filter(|&place| is_wanted(place))?;
                Some((place, address))
            })
            .collect()
    })
}

/// Where the code takes one of the *names*, by name.
pub fn sites(exe: &Exe, names: &HashMap<String, Vec<u64>>) -> BTreeMap<u64, Vec<Site>> {
    let wanted: HashSet<u64> = names.values().flatten().copied().collect();
    let mut by_name: BTreeMap<u64, Vec<Site>> = BTreeMap::new();
    for (name, address) in leas(exe, |place| wanted.contains(&place)) {
        let at = exe.offset(address).unwrap_or(0);
        let register = register(exe.data[at + 2] >> 3, exe.data[at] & 4 != 0);
        let reader = reader_of(exe, address);
        by_name.entry(name).or_default().push(Site { name, address, register, reader });
    }
    by_name
}

/// The reader of the tag that is taken at *address*.
pub fn reader_of(exe: &Exe, address: u64) -> Option<Reader> {
    let section = exe.section(address)?;
    let end = (section.offset + section.size).min(exe.data.len());
    reader(&exe.data[section.offset..end], section.start, (address - section.start) as usize)
}

pub fn register(number: u8, high: bool) -> String {
    let number = usize::from(number & 7);
    if high { format!("r{}", number + 8) } else { REGISTERS[number].into() }
}

fn reader(code: &[u8], start: u64, site: usize) -> Option<Reader> {
    let is_call = |&at: &usize| code[at] == 0xE8;
    let end = code.len().saturating_sub(5);
    let call = (site + 7..(site + BEHIND).min(end)).find(is_call)?;
    let from = site.saturating_sub(BEFORE);
    // What was set before the call before this one is not for this one.
    let from = (from..site).rev().find(is_call).map_or(from, |before| before + 5);
    let there = i32::from_le_bytes(number(code, call + 1)?);
    let target = (start + call as u64 + 5).wrapping_add_signed(i64::from(there));
    Some(Reader {
        call: Some(target),
        field: (from..call.saturating_sub(2)).rev().find_map(|at| r8_set(code, at)),
    })
}

/// What r8 becomes by the instruction at *at*: [register + offset], or another register.
fn r8_set(code: &[u8], at: usize) -> Option<String> {
    let [rex, opcode, modrm] = number(code, at)?;
    if rex & 0xF8 != 0x48 {
        return None;
    }
    let (side, reg, base) = (modrm >> 6, modrm >> 3 & 7, modrm & 7);
    match (opcode, side) {
        (0x8D, 0..=2) if rex & 4 != 0 && reg == 0 && base != 4 && !(side == 0 && base == 5) => {
            let offset = match side {
                0 => 0,
                1 => i32::from(i8::from_le_bytes(number(code, at + 3)?)),
                _ => i32::from_le_bytes(number(code, at + 3)?),
            };
            let sign = if offset < 0 { '-' } else { '+' };
            Some(format!("{}{sign}{:#x}", register(base, rex & 1 != 0), offset.unsigned_abs()))
        }
        (0x8B, 3) if rex & 4 != 0 && reg == 0 => {
            Some(format!("r8={} (set earlier)", register(base, rex & 1 != 0)))
        }
        (0x89, 3) if rex & 1 != 0 && base == 0 => {
            Some(format!("r8={} (set earlier)", register(reg, rex & 4 != 0)))
        }
        _ => None,
    }
}
