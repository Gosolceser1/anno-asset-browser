//! Who runs a function: its callers, their callers and so on, as a tree up to where nobody calls directly any more.
//! What stands only in a table of functions is called through that table: the table and the slot are told, and the
//! calls through that slot are counted, for which class they mean is not known.
use std::collections::{BTreeSet, HashSet};
use std::fmt::Write as _;

use crate::calls::Calls;
use crate::classes::{self, Table};
use crate::decode::{Code, Operand};
use crate::exe::Exe;
use crate::notes::{self, Notes};

const WIDE: usize = 12; // callers of one function that are told
const TABLES: usize = 4; // tables that are told for one function
const FEW: usize = 6; // calls through a slot that are named one by one
const LINE: usize = 110; // letters of a note
/// What a note calls the top of a game: above it there is only the program itself.
const TOPS: [&str; 3] = ["frame loop", "main loop", "every frame"];

struct Up<'a> {
    exe: &'a Exe,
    calls: Calls,
    tables: Vec<Table>,
    notes: &'a Notes,
    seen: HashSet<u64>,
    told: String,
    /// Functions that nobody calls and no table holds.
    alone: usize,
}

/// The calls through slot *number* of any table: `call [register + 8 * number]`.
fn through(exe: &Exe, number: usize) -> Vec<u64> {
    let wanted = 8 * number as i32;
    exe.search(true, |range, section| {
        let one = |at: usize| {
            let code = Code::read(&exe.data[at..])?;
            let Some(Operand::Memory(place)) = code.place else { return None };
            let is_it = place.offset == wanted && !place.is_relative && place.index.is_none();
            is_it.then(|| section.start + (at - section.offset) as u64)
        };
        // FF /2 with a register and a distance, of any length; slot 0 has none.
        let is_call = |at: &usize| {
            exe.data[*at] == 0xFF && exe.data.get(at + 1).is_some_and(|own| own >> 3 & 7 == 2)
        };
        range.filter(is_call).filter_map(one).collect()
    })
}

impl Up<'_> {
    fn name(&self, function: u64) -> String {
        let note = self.notes.of(function).map(|own| own.chars().take(LINE).collect::<String>());
        let own = notes::names_itself(self.exe, function);
        let known = crate::known::named(function);
        let all = [known.trim_end_matches(": ").to_owned(), own.unwrap_or_default()];
        let all = all.into_iter().chain(note).filter(|own| !own.is_empty());
        all.collect::<Vec<_>>().join("  ")
    }

    fn goes(&mut self, function: u64, depth: usize, left: usize) {
        let name = self.name(function);
        let gap = "  ".repeat(depth);
        if !self.seen.insert(function) {
            let _ = writeln!(self.told, "{gap}{function:#x}  {name}  (told above)");
            return;
        }
        let _ = writeln!(self.told, "{gap}{function:#x}  {name}");
        let small = name.to_lowercase();
        if TOPS.iter().any(|own| small.contains(own)) {
            let _ = writeln!(self.told, "{gap}  = the top, as our notes say");
            return;
        }
        // Who jumps into it at its end (`jmp`) is no call here; `refs` has those.
        let callers: BTreeSet<u64> = self.calls.callers(self.exe, function);
        let callers: Vec<u64> = callers.into_iter().filter(|own| *own != function).collect();
        self.in_tables(function, &gap, callers.is_empty());
        if left == 0 {
            if !callers.is_empty() {
                let _ = writeln!(self.told, "{gap}  ... {} callers (--depth)", callers.len());
            }
            return;
        }
        for own in callers.iter().take(WIDE) {
            self.goes(*own, depth + 1, left - 1);
        }
        if callers.len() > WIDE {
            let more = callers.len() - WIDE;
            let _ = writeln!(self.told, "{gap}  and {more} callers more: `callers {function:#x}`");
        }
    }

    fn in_tables(&mut self, function: u64, gap: &str, is_only: bool) {
        let own: Vec<(u64, usize)> = self
            .tables
            .iter()
            .filter_map(|own| {
                Some((own.address, own.slots.iter().position(|own| *own == function)?))
            })
            .collect();
        if own.is_empty() {
            if is_only {
                self.alone += 1;
                let _ = writeln!(
                    self.told,
                    "{gap}  = nobody calls it directly and no table that code names holds it: `refs {function:#x}`"
                );
            }
            return;
        }
        let all: Vec<String> =
            own.iter().take(TABLES).map(|own| format!("slot {} of {:#x}", own.1, own.0)).collect();
        let more = own.len().saturating_sub(TABLES);
        let more = if more > 0 { format!(" and {more} tables more") } else { String::new() };
        let _ = writeln!(self.told, "{gap}  = {}{more}", all.join(", "));
        if !is_only {
            return;
        }
        let sites = through(self.exe, own[0].1);
        let _ = write!(
            self.told,
            "{gap}    called through slot {} at {} places",
            own[0].1,
            sites.len()
        );
        if sites.len() <= FEW {
            let all: Vec<String> = sites
                .iter()
                .map(|own| format!("{own:#x} in {:#x}", self.exe.owner(*own)))
                .collect();
            let _ =
                write!(self.told, ", CANDIDATES (of which class is not known): {}", all.join(", "));
        }
        self.told.push('\n');
    }
}

/// The tree above the function around *address*, so many steps up.
pub fn told(exe: &Exe, address: u64, depth: usize, notes: &Notes) -> Result<String, String> {
    if !exe.in_code(address) {
        return Err(format!("{address:#x}: not in the code"));
    }
    let (calls, tables) = (Calls::of(exe), classes::all(exe));
    let (seen, told) = (HashSet::new(), String::new());
    let mut own = Up { exe, calls, tables, notes, seen, told, alone: 0 };
    own.goes(exe.owner(address), 0, depth);
    let _ = writeln!(
        own.told,
        "{} functions; {} of them nobody calls directly and no table holds",
        own.seen.len(),
        own.alone
    );
    Ok(own.told)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tick of a walking unit leads up to functions that our notes name.
    #[test]
    #[ignore = "needs the exe and our notes: ANNO_EXE, ANNO_PROJECT"]
    fn who_runs_the_walking() {
        let exe = Exe::open(std::env::var("ANNO_EXE").unwrap().as_ref()).unwrap();
        let project = std::env::var("ANNO_PROJECT").unwrap();
        let notes = Notes::read(project.as_ref(), false, &[], &[]);
        let own = told(&exe, 0x1_40dd_bc40, 4, &notes).unwrap();
        println!("{own}");
        assert!(own.lines().count() > 2);
    }

    #[test]
    fn a_call_through_a_slot_is_found() {
        // call [rax+18h]; call [rcx+90h]; call rax; mov eax,[rcx+18h]; ret
        let code =
            [0xFF, 0x50, 0x18, 0xFF, 0x91, 0x90, 0, 0, 0, 0xFF, 0xD0, 0x8B, 0x41, 0x18, 0xC3, 0xCC];
        let exe = Exe::of_code(&code);
        let first = exe.sections[0].start;
        assert_eq!(through(&exe, 3), [first]);
        assert_eq!(through(&exe, 18), [first + 3]);
    }
}
