//! What our own notes and our own code say of the addresses of one game, for showing it beside them.
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::thread;

use crate::decode::{Code, Operand};
use crate::exe::Exe;
use crate::flow;
use crate::said;

const LONGEST: usize = 120; // letters of a line that are shown
const BEFORE: usize = 34; // of these before the address
pub const DIGITS: usize = 9; // of an address of the exes, 0x14.......
const OTHER: usize = 10_000; // further than any place in a line: the line is about something else
const NAMED: usize = 48; // letters of a name that stands before an address
const SHORTEST: usize = 4; // letters of a text

#[derive(Default)]
pub struct Notes(HashMap<u64, (usize, String)>);

impl Notes {
    /// Of Anno 117 or of Anno 1800. *lists*: folders that only list names.
    pub fn read(project: &Path, is_117: bool, lists: &[&str], not_ours: &[&str]) -> Self {
        let files = [
            (project.join("docs"), &[".md"][..], lists),
            (project.join("rust"), &[".rs"][..], not_ours),
        ]
        .map(|(folder, endings, left_out)| said::newest(&folder, endings, left_out));
        let files: Vec<_> = files.into_iter().flatten().collect();
        let share = files.len().div_ceil(8).max(1);
        let parts: Vec<HashMap<u64, (usize, String)>> = thread::scope(|scope| {
            let own: Vec<_> = files
                .chunks(share)
                .map(|part| {
                    scope.spawn(move || {
                        let mut found = HashMap::new();
                        part.iter().for_each(|path| of_file(path, is_117, &mut found));
                        found
                    })
                })
                .collect();
            own.into_iter().map(|own| own.join().unwrap_or_default()).collect()
        });
        let mut all: HashMap<u64, (usize, String)> = HashMap::new();
        for (address, (at, text)) in parts.into_iter().flatten() {
            let own = all.entry(address).or_insert((usize::MAX, String::new()));
            if at < own.0 {
                *own = (at, text);
            }
        }
        Self(all)
    }

    /// What a note says that the function at *address* is.
    pub fn of(&self, address: u64) -> Option<&str> {
        self.0.get(&address).filter(|own| own.0 < OTHER).map(|own| own.1.as_str())
    }

    /// The same, or else a line that only mentions it.
    pub fn near(&self, address: u64) -> Option<&str> {
        self.0.get(&address).map(|own| own.1.as_str())
    }
}

/// Is a line about the address at *at*: does it begin with it, or stand a name right before it, and is something said?
fn is_about(line: &str, at: usize) -> bool {
    const MARKS: &[char] = &['|', '*', '-', '#', '/', '!', '`', '(', ' ', ':', '=', '[', '>', '~'];
    let before = line[..at].trim_matches(MARKS);
    let before = before.trim_start_matches(|own: char| own.is_ascii_digit() || own == '.').trim();
    let before = before.trim_start_matches("pub ").trim_start_matches("const ");
    let before = before.trim_end_matches("u64").trim_end_matches(MARKS);
    let is_letter = |own: char| own.is_ascii_alphanumeric() || "_:<>~".contains(own);
    let is_name = before.len() <= NAMED && before.chars().all(is_letter);
    let has_sign = before.contains("::") || before.contains('_') || before.len() > 3;
    let behind = &line[at..];
    let behind = behind.trim_start_matches(|own: char| own.is_ascii_alphanumeric());
    let until = behind.find("0x").unwrap_or(behind.len());
    let words = behind[..until].chars().filter(|own| own.is_alphabetic()).count();
    is_name && if before.is_empty() { words > 8 } else { has_sign }
}

/// The texts that these instructions take the address of.
pub fn texts(exe: &Exe, code: &[(u64, Code)]) -> Vec<String> {
    let one = |(at, own): &(u64, Code)| {
        let Some(Operand::Memory(place)) = own.place else { return None };
        if (own.map, own.opcode) != (0, 0x8D) || !place.is_relative {
            return None;
        }
        let to = (at + own.length as u64).wrapping_add_signed(place.offset.into());
        let bytes = exe.data.get(exe.offset(to).filter(|_| !exe.in_code(to))?..)?;
        let end = bytes.iter().take(400).position(|own| *own == 0)?;
        let is_text = end >= SHORTEST && bytes[..end].iter().all(|own| (0x20..0x7F).contains(own));
        is_text.then(|| String::from_utf8_lossy(&bytes[..end]).into_owned())
    };
    code.iter().filter_map(one).collect()
}

/// The name that a function gives itself in a text, as `rdgs::CPropertyWalking::Goto`. Several of them: none.
pub fn names_itself(exe: &Exe, start: u64) -> Option<String> {
    let is_letter = |own: char| own.is_ascii_alphanumeric() || "_:<>~".contains(own);
    let is_name = |own: &String| own.contains("::") && own.chars().all(is_letter);
    let all: BTreeSet<String> =
        texts(exe, &flow::instructions(exe, start)).into_iter().filter(is_name).collect();
    let mut all = all.into_iter();
    all.next().filter(|_| all.next().is_none()).map(|own| format!("\"{own}\""))
}

/// Which game a line speaks of, when it says so.
pub fn game(line: &str) -> Option<bool> {
    match (line.contains("117"), line.contains("1800")) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}

fn of_file(path: &Path, is_117: bool, found: &mut HashMap<u64, (usize, String)>) {
    let Ok(bytes) = std::fs::read(path) else { return };
    let text = String::from_utf8_lossy(&bytes);
    let whole = path.to_string_lossy().replace('\\', "/").to_lowercase();
    let folder = whole.rsplit_once("/docs/").or_else(|| whole.rsplit_once("/rust/"));
    let of_path = game(folder.map_or("", |own| own.1));
    let mut of_heading = None;
    for line in text.lines() {
        if line.starts_with('#') {
            of_heading = game(line).or(of_heading);
        }
        if !line.contains("0x14") {
            continue;
        }
        let own = of_path.or_else(|| game(&without_addresses(line))).or(of_heading);
        if own.is_some_and(|own| own != is_117) {
            continue;
        }
        for (at, _) in line.match_indices("0x14") {
            let digits = line[at + 2..].bytes().take_while(u8::is_ascii_hexdigit).count();
            if digits != DIGITS {
                continue;
            }
            let Ok(address) = u64::from_str_radix(&line[at + 2..at + 2 + digits], 16) else {
                continue;
            };
            // The earlier in its line, the more the line is about it. Without a game it is a guess.
            let far = at + if own.is_none() { 1000 } else { 0 };
            let far = far + if is_about(line, at) { 0 } else { OTHER };
            if found.get(&address).is_none_or(|before| far < before.0) {
                found.insert(address, (far, cut(line, at)));
            }
        }
    }
}

pub fn without_addresses(line: &str) -> String {
    line.split("0x")
        .map(|own| own.trim_start_matches(|one: char| one.is_ascii_hexdigit()))
        .collect()
}

/// What stands around the address at *at*.
fn cut(line: &str, at: usize) -> String {
    let from = line[..at].char_indices().rev().nth(BEFORE).map_or(0, |own| own.0);
    let own: String = line[from..].chars().take(LONGEST).collect();
    own.trim().trim_start_matches(['/', '-', '|', '*', ' ']).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_belongs_to_the_game_that_it_names() {
        assert_eq!(game("in Anno 1800 (`"), Some(false));
        assert_eq!(game(&without_addresses("0x141170000 of 117")), Some(true));
        assert_eq!(game(&without_addresses("`0x141170000` and 0x141800000")), None);
        let line = "| `0x141de3b60` | GetTerrainLodPixelScale, 2^bias * 512 / h |";
        assert_eq!(cut(line, 3), "`0x141de3b60` | GetTerrainLodPixelScale, 2^bias * 512 / h |");
    }

    #[test]
    fn a_line_is_about_what_it_begins_with_or_names() {
        let is = |line: &str| is_about(line, line.find("0x").unwrap());
        assert!(is("| `0x141de3b60` | GetTerrainLodPixelScale, 2^bias * 512 / h |"));
        assert!(is("- `rdgs::CGameObject::Move` `0x140c12940` moves it"));
        assert!(is("const LOOKUP: u64 = 0x14209ef50;"));
        assert!(!is("| vector ctor stride 88 count 2048 through `0x1443d5968` |"));
        assert!(!is("It calls the allocator at `0x1443d5968`, then fills it"));
        assert!(!is("| `0x141de3b60`, `0x141de3b70` |"));
    }
}
