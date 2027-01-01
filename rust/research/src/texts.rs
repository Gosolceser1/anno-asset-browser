//! Every readable text of an exe that holds one of several words, each with the code that uses it.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::carried;
use crate::code;
use crate::exe::Exe;
use crate::notes::{self, Notes};

const BEFORE: usize = 4096; // letters of a text before the word, and from there on
const BEHIND: usize = 4096;
const SHORTEST: usize = 4; // shorter ones are numbers that look like letters
const SHOWN: usize = 160; // letters of each
const USERS: usize = 6; // of each, without --all

/// What is asked beside the words.
pub struct How {
    /// All users of each text.
    pub is_all: bool,
    /// Texts at most.
    pub limit: usize,
    /// From here on a user is marked as of the protected part.
    pub protected: Option<u64>,
}

/// The texts of the data with one of the *words*, in large or small letters, by address. Letters of one byte or of two.
fn found(exe: &Exe, words: &[String]) -> BTreeMap<u64, String> {
    let words: Vec<Vec<u8>> = words.iter().map(|own| own.to_ascii_lowercase().into()).collect();
    let data = &exe.data;
    let all = exe.search(false, |range, section| {
        let end = (section.offset + section.size).min(data.len());
        let letter = |at: usize, step: usize| {
            let is_wide = step == 1 || data.get(at + 1) == Some(&0);
            let is_inside = at >= section.offset && at + step <= end;
            let own = data.get(at).filter(|_| is_inside && is_wide)?;
            matches!(own, 0x20..0x7F | b'\n' | b'\r' | b'\t').then_some(*own)
        };
        let holds = |at: usize, step: usize, word: &[u8]| {
            (0..).zip(word).all(|(number, own)| {
                letter(at + number * step, step).is_some_and(|one| one.to_ascii_lowercase() == *own)
            })
        };
        let whole = |at: usize, step: usize| {
            let before = (1..=BEFORE).take_while(|own| {
                at.checked_sub(own * step).is_some_and(|at| letter(at, step).is_some())
            });
            let mut first = at - before.count() * step;
            // `..MT`, 0, `S`, 0: the last letter of a text of single bytes looks like the first one of the next text.
            let is_of_another =
                step == 2 && first.checked_sub(1).is_some_and(|at| letter(at, 1).is_some());
            first += if is_of_another && first < at { step } else { 0 };
            let letters = (0..BEFORE + BEHIND).map_while(|own| letter(first + own * step, step));
            let text: String = letters.map(char::from).collect();
            let address = section.start + (first - section.offset) as u64;
            (text.trim().len() >= SHORTEST).then_some((address, text))
        };
        let one = |at: usize| {
            let step =
                [1, 2].into_iter().find(|&step| words.iter().any(|own| holds(at, step, own)))?;
            whole(at, step)
        };
        range.filter_map(one).collect()
    });
    all.into_iter().collect()
}

/// The places that use one of *texts*: each with its text, the place, and whether it is an instruction.
fn users(exe: &Exe, texts: &BTreeMap<u64, String>) -> BTreeSet<(u64, u64, bool)> {
    let (Some(first), Some(last)) = (texts.keys().next(), texts.keys().next_back()) else {
        return BTreeSet::new();
    };
    let named = code::uses_in(exe, *first..last + 1).into_iter();
    let mut all: BTreeSet<_> = named
        .filter(|own| texts.contains_key(&own.0))
        .map(|(text, place)| (text, place, true))
        .collect();
    let data = &exe.data;
    all.extend(exe.search(false, |range, section| {
        let end = (section.offset + section.size).min(data.len());
        let one = |at: usize| {
            let there = data.get(at..at + 8).filter(|_| at + 8 <= end)?;
            let there = u64::from_le_bytes(there.try_into().ok()?);
            let place = section.start + (at - section.offset) as u64;
            texts.contains_key(&there).then_some((there, place, false))
        };
        range.filter_map(one).collect()
    }));
    for text in texts.keys() {
        all.extend(carried::of(*text).into_iter().map(|own| (*text, own.0, true)));
    }
    all
}

pub fn told(exe: &Exe, words: &[String], notes: &Notes, how: &How) -> Result<String, String> {
    if words.iter().any(|own| own.trim().len() < 2 || !own.is_ascii()) {
        return Err("texts: a word needs two letters of the English alphabet or more".into());
    }
    let texts = found(exe, words);
    let used = users(exe, &texts);
    let (mut told, mut without) = (String::new(), 0);
    for (number, (address, text)) in texts.iter().enumerate() {
        let own: Vec<_> = used.range((*address, 0, false)..=(*address, u64::MAX, true)).collect();
        without += usize::from(own.is_empty());
        if number >= how.limit {
            continue;
        }
        let shown: String = text.chars().take(SHOWN).collect();
        let more = if text.len() > SHOWN { " .." } else { "" };
        let _ = writeln!(told, "{address:#x}  {shown:?}{more}");
        let most = if how.is_all { usize::MAX } else { USERS };
        for (_, place, is_code) in own.iter().take(most) {
            let _ = writeln!(told, "    {}", user(exe, *place, *is_code, notes, how.protected));
        }
        if own.len() > most {
            let _ = writeln!(told, "    and {} more (--all)", own.len() - most);
        }
    }
    let _ = write!(told, "{} texts, {without} of them named nowhere this way sees", texts.len());
    if texts.len() > how.limit {
        let _ = write!(told, ", {} not shown (--limit)", texts.len() - how.limit);
    }
    told.push('\n');
    Ok(told)
}

fn user(exe: &Exe, place: u64, is_code: bool, notes: &Notes, protected: Option<u64>) -> String {
    if !is_code {
        return format!("{place:#x} in data");
    }
    let mut told = format!("{place:#x}");
    match exe.function(place).first() {
        Some((start, _)) => {
            let _ = write!(told, " in {start:#x}");
            let name = notes.of(*start).map(str::to_owned);
            if let Some(name) = name.or_else(|| notes::names_itself(exe, *start)) {
                let _ = write!(told, "  {}", name.chars().take(SHOWN).collect::<String>());
            }
        }
        None => told += " in a leaf function",
    }
    if protected.is_some_and(|own| place >= own) {
        told += "  (protected part)";
    }
    told
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exe::Section;

    /// `lea rax, [the first text]` and behind the code: texts of one and of two bytes a letter, and a pointer.
    fn exe() -> Exe {
        const DATA: u64 = 0x1_4000_2000;
        let mut exe = Exe::of_code(&[0x48, 0x8D, 0x05, 0xF9, 0x0F, 0, 0, 0xC3]);
        let wide: Vec<u8> = "Old CHEAT".bytes().flat_map(|own| [own, 0]).chain([0, 0]).collect();
        let texts = [&b"Add by cheat {}\0\x01\x02\x03che\0cheat\x90\x91\0MT\0"[..], &wide].concat();
        let pointer = (DATA + 23).to_le_bytes();
        let offset = exe.data.len();
        exe.data.extend([&texts[..], &pointer].concat());
        exe.sections.push(Section {
            name: ".rdata".into(),
            start: DATA,
            size: texts.len() + pointer.len(),
            offset,
            is_code: false,
            is_writable: false,
        });
        exe
    }

    #[test]
    fn each_text_comes_once_with_its_users() {
        let exe = exe();
        let words = ["Cheat".to_string(), "add".into(), "nowhere".into()];
        let texts = found(&exe, &words);
        assert_eq!(texts.keys().next_back(), Some(&0x1_4000_2022));
        let all: Vec<_> = texts.values().map(String::as_str).collect();
        assert_eq!(all, ["Add by cheat {}", "cheat", "Old CHEAT"]);
        let how = How { is_all: false, limit: 2, protected: Some(0x1_4000_1000) };
        let told = told(&exe, &words, &Notes::default(), &how).unwrap();
        let wanted = "0x140002000  \"Add by cheat {}\"\n    \
                      0x140001000 in a leaf function  (protected part)\n\
                      0x140002017  \"cheat\"\n    0x140002036 in data\n\
                      3 texts, 1 of them named nowhere this way sees, 1 not shown (--limit)\n";
        assert_eq!(told, wanted);
    }

    #[test]
    fn a_word_of_one_letter_is_refused() {
        let how = How { is_all: false, limit: 2, protected: None };
        assert!(told(&exe(), &["a".into()], &Notes::default(), &how).is_err());
    }
}
