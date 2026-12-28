//! What our own notes and our own code say of the addresses of one game, for showing it beside them.
use std::collections::HashMap;
use std::path::Path;
use std::thread;

use crate::said;

const LONGEST: usize = 120; // letters of a line that are shown
const BEFORE: usize = 34; // of these before the address
const DIGITS: usize = 9; // of an address of the exes, 0x14.......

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

    pub fn of(&self, address: u64) -> Option<&str> {
        self.0.get(&address).map(|own| own.1.as_str())
    }
}

/// Which game a line speaks of, when it says so.
fn game(line: &str) -> Option<bool> {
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
            if found.get(&address).is_none_or(|before| far < before.0) {
                found.insert(address, (far, cut(line, at)));
            }
        }
    }
}

fn without_addresses(line: &str) -> String {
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
}
