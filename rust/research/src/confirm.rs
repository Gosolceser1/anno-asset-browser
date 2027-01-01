//! Does what a doc says of places in an exe still stand there? For every address of the doc: is it in the program, does
//! an instruction begin there, do the texts that the line names stand in that function, and the bytes at that place.
//! It says that bytes still stand somewhere, never that the doc is right about what they do.
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

use crate::exe::Exe;
use crate::flow;
use crate::notes;
use crate::patterns::Pattern;
use crate::tags;

const LEAST: usize = 4; // bytes of a pattern that is looked at, and letters of a text

/// What a line of the doc names.
#[derive(Debug, Default, PartialEq)]
struct Named {
    addresses: Vec<u64>,
    texts: Vec<String>,
    bytes: Vec<String>,
}

fn named(line: &str) -> Named {
    let mut found = Named::default();
    for own in line.split("0x").skip(1).chain(line.split("sub_").skip(1)) {
        let digits: String = own.chars().take_while(char::is_ascii_hexdigit).collect();
        let own = u64::from_str_radix(&digits, 16).ok().filter(|_| digits.len() == 9);
        if let Some(own) = own.filter(|own| !found.addresses.contains(own)) {
            found.addresses.push(own);
        }
    }
    // What stands in quotes, and the bytes between two `.
    found.texts.extend(
        line.split('"').skip(1).step_by(2).filter(|own| own.len() >= LEAST).map(str::to_owned),
    );
    for own in line.split('`').skip(1).step_by(2) {
        let plain: String = own.chars().filter(|own| !own.is_whitespace()).collect();
        let is_bytes = plain.len() >= 2 * LEAST
            && plain.len() % 2 == 0
            && plain.chars().all(|own| own.is_ascii_hexdigit() || own == '?')
            && own.contains([' ', '?']);
        if is_bytes {
            found.bytes.push(plain);
        }
    }
    found
}

/// What was asked of the exe once and is asked again.
struct Seen<'a> {
    exe: &'a Exe,
    /// Of a function: where its instructions begin, and the texts it takes.
    functions: HashMap<u64, (Vec<u64>, Vec<String>)>,
    /// The texts of the doc that the exe has at all: another one is a word of the doc.
    texts: HashMap<String, Vec<u64>>,
    patterns: HashMap<String, Vec<u64>>,
}

impl Seen<'_> {
    fn function(&mut self, address: u64) -> &(Vec<u64>, Vec<String>) {
        let (exe, start) = (self.exe, self.exe.owner(address));
        self.functions.entry(start).or_insert_with(|| {
            let all = flow::instructions(exe, start);
            (all.iter().map(|own| own.0).collect(), notes::texts(exe, &all))
        })
    }

    /// What of an address does not hold any more.
    fn wrong(&mut self, address: u64) -> Option<String> {
        if !(self.exe.base..self.exe.end).contains(&address) {
            return Some("is no place of this exe".into());
        }
        if !self.exe.in_code(address) {
            return None;
        }
        // Without an entry in the list of functions nobody knows where one begins: then a round address may be one.
        let is_open = self.exe.function(address).is_empty() && address.is_multiple_of(16);
        let places = &self.function(address).0;
        let is_inside = is_open || places.is_empty() || places.binary_search(&address).is_ok();
        (!is_inside)
            .then(|| format!("no instruction begins there, in {:#x}", self.exe.owner(address)))
    }

    /// The texts and the bytes of a line that stand at none of its places.
    fn lost(&mut self, own: &Named) -> Vec<String> {
        let exe = self.exe;
        let code: Vec<u64> =
            own.addresses.iter().copied().filter(|own| exe.in_code(*own)).collect();
        let mut found = Vec::new();
        if code.is_empty() {
            return found;
        }
        for bytes in &own.bytes {
            let Ok(pattern) = Pattern::of(bytes) else { continue };
            if code.iter().any(|own| pattern.is_at(exe, *own)) {
                continue;
            }
            let all = self.patterns.entry(bytes.clone()).or_insert_with(|| pattern.places(exe));
            // Bytes from the middle of a function that the line names are right too.
            let starts: HashSet<u64> = code.iter().map(|own| exe.owner(*own)).collect();
            if !all.iter().any(|own| starts.contains(&exe.owner(*own))) {
                let some: Vec<String> = all.iter().take(2).map(|own| format!("{own:#x}")).collect();
                found.push(format!(
                    "the bytes {bytes} stand in none of these functions, elsewhere {} times {}",
                    all.len(),
                    some.join(" ")
                ));
            }
        }
        for text in &own.texts {
            let is_known = self.texts.contains_key(text);
            if is_known && !code.iter().any(|own| self.function(*own).1.contains(text)) {
                found.push(format!(
                    "the text \"{text}\" is in the exe, but in none of these functions"
                ));
            }
        }
        found
    }
}

/// What to read again in the *doc*.
pub fn told(exe: &Exe, doc: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(doc).map_err(|why| format!("{}: {why}", doc.display()))?;
    let named: Vec<(usize, Named)> = text
        .lines()
        .enumerate()
        .map(|(number, line)| (number + 1, named(line)))
        .filter(|own| !own.1.addresses.is_empty())
        .collect();
    let mut texts: Vec<String> = named.iter().flat_map(|own| own.1.texts.clone()).collect();
    texts.sort();
    texts.dedup();
    let texts = tags::names(exe, &texts);
    let mut seen = Seen { exe, functions: HashMap::new(), texts, patterns: HashMap::new() };
    let (mut told, mut lines) = (String::new(), 0);
    for (number, own) in &named {
        let mut found: Vec<String> = own
            .addresses
            .iter()
            .filter_map(|at| Some(format!("{at:#x} {}", seen.wrong(*at)?)))
            .collect();
        found.extend(seen.lost(own));
        if !found.is_empty() {
            lines += 1;
            let _ = writeln!(told, "line {number}: {}", found.join("; "));
        }
    }
    let count = |of: fn(&Named) -> usize| named.iter().map(|own| of(&own.1)).sum::<usize>();
    let _ = writeln!(
        told,
        "{} addresses, {} texts and {} patterns beside them: {lines} lines to read again. The \
         others: these bytes still stand there; what they do is for `code` to say",
        count(|own| own.addresses.len()),
        count(|own| own.texts.len()),
        count(|own| own.bytes.len())
    );
    Ok(told)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_line_names() {
        let own = named(
            "| `0x140001000` (sub_140001004) uses \"Some text\" | `48 8b 05 ????????` | `0x1f` `abcd1234`",
        );
        assert_eq!(own.addresses, [0x1_4000_1000, 0x1_4000_1004]);
        assert_eq!(own.texts, ["Some text"]);
        assert_eq!(own.bytes, ["488b05????????"]);
    }

    #[test]
    fn a_place_that_moved_is_told() {
        // mov eax,[rcx+18h]; ret
        let exe = Exe::of_code(&[0x8B, 0x41, 0x18, 0xC3, 0xCC, 0xCC]);
        let first = exe.sections[0].start;
        let doc = std::env::temp_dir().join(format!("anno-confirm-{}.md", std::process::id()));
        let text = format!(
            "at {first:#x}: `8b 41 18 c3`\nat {:#x}\nat {first:#x}: `8b 41 20 c3`\nat 0x15fffffff",
            first + 1
        );
        std::fs::write(&doc, text).unwrap();
        let own = told(&exe, &doc).unwrap();
        std::fs::remove_file(&doc).unwrap();
        assert!(own.contains("line 2: ") && own.contains("no instruction begins there"), "{own}");
        assert!(own.contains("line 3: the bytes 8b4120c3 stand in none"), "{own}");
        assert!(own.contains("line 4: ") && !own.contains("line 1: "), "{own}");
        assert!(own.contains("4 addresses"), "{own}");
    }
}
