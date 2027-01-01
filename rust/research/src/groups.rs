//! The property groups of Anno 1800 as its exe numbers them: the name of each number, the class that holds its values,
//! and the small functions that give one out.
//!
//! No address is typed in here; each is found by what stands around it, so that an update of the game moves nothing:
//! - the names are the longest list of pointers in the data that leads to names only and has the wanted one in it. The
//!   place in the list is the number;
//! - the lookup is the function that is called right behind the most different numbers of that list, for it is handed them (Anno 1800: 0x14209ef50, which searches the list of an asset's groups);
//! - the factory is the one caller of the lookup with a jump for every number (0x141feb9b0): each case asks for so many
//!   bytes and calls what begins the class, which writes the class's table of functions. Slot 1 of it reads the group.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::thread;

use crate::blocks::Read;
use crate::calls::Calls;
use crate::decode::Operand;
use crate::exe::{Exe, number};
use crate::flow;
use crate::formula::Node;
use crate::lift::{Event, Target};

const LONGEST: usize = 90; // letters of a name
const NEAR: usize = 64; // bytes between a number and the call that is handed it
const GETTER: u64 = 600; // bytes of a function that only gives something out
const READER: usize = 1; // the slot of a class that reads it

/// The functions that only give a group out, and those that look it up in the middle of something else.
pub type Askers = (Vec<u64>, Vec<u64>);

pub struct Groups {
    /// By number.
    pub names: Vec<String>,
    pub lookup: u64,
}

/// What the factory makes for a number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Class {
    pub size: u64,
    pub begins: u64,
    /// None: what begins it does not write one where one could see it.
    pub table: Option<u64>,
}

fn pointer(exe: &Exe, address: u64) -> Option<u64> {
    Some(u64::from_le_bytes(number(&exe.data, exe.offset(address)?)?))
}

fn name_at(exe: &Exe, address: u64) -> Option<&str> {
    let at = exe.offset(address).filter(|_| !exe.in_code(address))?;
    let rest = &exe.data[at..(at + LONGEST).min(exe.data.len())];
    let size = rest.iter().position(|own| *own == 0).filter(|own| *own > 1)?;
    let is_letter = |own: &u8| own.is_ascii_alphanumeric() || *own == b'_';
    rest[..size].iter().all(is_letter).then(|| std::str::from_utf8(&rest[..size]).ok())?
}

/// The list of names that has *name* in it: where it begins, and how many.
fn list(exe: &Exe, name: &str) -> Option<(u64, Vec<String>)> {
    let text = [b"\0", name.as_bytes(), b"\0"].concat();
    let of = |place: u64| {
        let named = |at: u64| name_at(exe, pointer(exe, at)?);
        let mut first = place;
        while named(first - 8).is_some() {
            first -= 8;
        }
        let all: Vec<String> =
            (0..).map_while(|own| Some(named(first + 8 * own)?.to_owned())).collect();
        (first, all)
    };
    exe.find(&text, false)
        .into_iter()
        .flat_map(|own| exe.find(&(own + 1).to_le_bytes(), false))
        .filter(|own| own % 8 == 0)
        .map(of)
        .max_by_key(|own| own.1.len())
}

/// The function that is called most often right behind `mov eax,<number of the list>`.
fn lookup(exe: &Exe, count: u32) -> Option<u64> {
    let found = exe.search(true, |range, section| {
        let end = range.end.min(exe.data.len() - NEAR - 9);
        let one = |at: usize| {
            let data = &exe.data;
            let value = u32::from_le_bytes(number(data, at + 1)?);
            if data[at] != 0xB8 || value >= count {
                return None;
            }
            let more = data[at + 5..at + 5 + NEAR].iter().position(|own| *own == 0xE8)?;
            let call = at + 5 + more;
            let far = i32::from_le_bytes(number(data, call + 1)?);
            let behind = section.start + (call + 5 - section.offset) as u64;
            let target = behind.wrapping_add_signed(far.into());
            exe.in_code(target).then_some((target, value))
        };
        (range.start..end.max(range.start)).filter_map(one).collect()
    });
    // Others are called behind a small number more often; only the lookup gets them all.
    let mut all: HashMap<u64, HashSet<u32>> = HashMap::new();
    for (target, value) in found {
        all.entry(target).or_default().insert(value);
    }
    let all = all.into_iter().map(|own| (own.1.len() as u32, own.0));
    all.max().filter(|own| own.0 > count / 2).map(|own| own.1)
}

/// The numbers that the function at *start* hands to the *lookup*.
fn asked(exe: &Exe, start: u64, lookup: u64) -> Vec<u64> {
    let read = Read::new(exe, start);
    let pool = &read.lifter.pool;
    let mut found = Vec::new();
    for block in read.blocks.values() {
        let mut own: BTreeMap<i32, u64> = BTreeMap::new();
        for event in &block.events {
            match event {
                Event::Own { to, value, .. } => {
                    match pool.is_number(*value) {
                        Some(value) => own.insert(*to, value),
                        None => own.remove(to),
                    };
                }
                Event::Call { target: Target::Known(target), given, .. } if *target == lookup => {
                    if let Node::Stack(place) = pool.node(given[2]) {
                        found.extend(own.get(&place));
                    }
                }
                _ => {}
            }
        }
    }
    found
}

impl Groups {
    pub fn of(exe: &Exe, name: &str) -> Result<Self, String> {
        let (at, names) =
            list(exe, name).ok_or_else(|| format!("{name}: in no list of names of the exe"))?;
        let lookup = lookup(exe, names.len() as u32).ok_or_else(|| {
            format!("nothing is asked for the {} numbers of {at:#x}", names.len())
        })?;
        Ok(Self { names, lookup })
    }

    pub fn number(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|own| own.eq_ignore_ascii_case(name))
    }

    /// The functions that give out group *wanted*, and those that look it up in the middle of something else.
    pub fn getters(&self, exe: &Exe, calls: &Calls, wanted: usize) -> Askers {
        let bytes = (wanted as u32).to_le_bytes();
        let has = |own: &u64| {
            exe.whole_function(*own).iter().any(|(low, high)| {
                let Some(at) = exe.offset(*low) else { return false };
                let end = (at + (high - low) as usize).min(exe.data.len());
                exe.data[at..end].windows(4).any(|own| own == bytes)
            })
        };
        let all = calls.callers(exe, self.lookup).into_iter().filter(has).collect();
        self.askers(exe, all).remove(&wanted).unwrap_or_default()
    }

    /// The same for every group at once, by number.
    pub fn all_getters(&self, exe: &Exe, calls: &Calls) -> HashMap<usize, Askers> {
        self.askers(exe, calls.callers(exe, self.lookup).into_iter().collect())
    }

    fn askers(&self, exe: &Exe, all: Vec<u64>) -> HashMap<usize, Askers> {
        let one = |own: &u64| {
            let numbers: BTreeSet<u64> = asked(exe, *own, self.lookup).into_iter().collect();
            let size: u64 = exe.whole_function(*own).iter().map(|own| own.1 - own.0).sum();
            (*own, size <= GETTER && numbers.len() == 1, numbers)
        };
        let cores = thread::available_parallelism().map_or(1, |own| own.get());
        let found: Vec<_> = thread::scope(|scope| {
            let parts: Vec<_> = all
                .chunks(all.len().div_ceil(cores).max(1))
                .map(|part| scope.spawn(move || part.iter().map(one).collect::<Vec<_>>()))
                .collect();
            parts.into_iter().flat_map(|own| own.join().unwrap_or_default()).collect()
        });
        let mut by: HashMap<usize, Askers> = HashMap::new();
        for (function, is_getter, numbers) in found {
            for number in numbers {
                let own = by.entry(number as usize).or_default();
                if is_getter { own.0.push(function) } else { own.1.push(function) }
            }
        }
        by
    }

    /// The factory, and where it goes for each number.
    fn cases(&self, exe: &Exe, calls: &Calls) -> Option<(u64, Vec<u64>)> {
        let count = self.names.len() as u64;
        calls.callers(exe, self.lookup).into_iter().find_map(|function| {
            let code = flow::instructions(exe, function);
            let is_bound = code.iter().any(|(_, own)| {
                (own.map, own.opcode) == (0, 0x3D) && own.value as u64 == count - 1
            });
            // mov ecx,[rdx+rax*4+table], rdx being the beginning of the exe
            let table = code.iter().filter(|_| is_bound).find_map(|(_, own)| match own.place {
                Some(Operand::Memory(place))
                    if (own.map, own.opcode) == (0, 0x8B)
                        && place.index.is_some_and(|own| own.1 == 2)
                        && place.offset > 0 =>
                {
                    Some(exe.base + place.offset as u64)
                }
                _ => None,
            })?;
            let way = |own: u64| {
                let far = u32::from_le_bytes(number(&exe.data, exe.offset(table + 4 * own)?)?);
                Some(exe.base + u64::from(far)).filter(|own| exe.in_code(*own))
            };
            Some((function, (0..count).map(way).collect::<Option<Vec<u64>>>()?))
        })
    }

    /// The class of each number, and the factory that says so.
    pub fn classes(&self, exe: &Exe, calls: &Calls) -> Option<(u64, Vec<Option<Class>>)> {
        let (factory, ways) = self.cases(exe, calls)?;
        let code = flow::instructions(exe, factory);
        let one = |way: &u64| {
            let first = code.binary_search_by_key(way, |own| own.0).ok()?;
            let (mut size, mut asks) = (None, false);
            for (address, own) in &code[first..] {
                match (own.map, own.opcode) {
                    (0, 0xB9) if size.is_none() => size = Some(own.value as u64),
                    (0, 0xE8) if !asks => asks = true, // the first call asks for the room
                    (0, 0xE8) => {
                        let behind = address + own.length as u64;
                        let begins = behind.wrapping_add_signed(own.value);
                        return Some(Class { size: size?, begins, table: table(exe, begins) });
                    }
                    (0, 0xE9 | 0xEB | 0xC3) => return None,
                    _ => {}
                }
            }
            None
        };
        Some((factory, ways.iter().map(one).collect()))
    }
}

/// The last table of functions that the function at *begins* writes at the beginning of what it is handed.
fn table(exe: &Exe, begins: u64) -> Option<u64> {
    let read = Read::new(exe, begins);
    let pool = &read.lifter.pool;
    let events = read.blocks.values().flat_map(|own| &own.events);
    let is_table = |own: &u64| pointer(exe, *own).is_some_and(|own| exe.in_code(own));
    let own = events.filter_map(|own| match own {
        Event::Store { at, to, value, .. } if pool.node(*to) == Node::Given(1) => {
            Some((*at, pool.is_number(*value).filter(is_table)?))
        }
        _ => None,
    });
    own.max_by_key(|own| own.0).map(|own| own.1)
}

impl Class {
    /// What reads the group from a file.
    pub fn reader(&self, exe: &Exe) -> Option<u64> {
        pointer(exe, self.table? + 8 * READER as u64).filter(|own| exe.in_code(*own))
    }
}
