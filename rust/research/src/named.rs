//! All names that an exe holds and its code uses, with the functions that use them: lists to look things up in.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use crate::exe::{Exe, number};
use crate::tags::leas;

const LONGEST: usize = 400; // letters of a name; the rest is left away
const SHOWN: usize = 160; // of these in a list
const USERS: usize = 24; // functions that a line names; it tells how many more there are

/// A text in the exe.
#[derive(Default)]
struct Name {
    text: String,
    /// Functions that take its address.
    users: BTreeSet<u64>,
    /// Places in the data that hold its address: tables of names.
    tables: Vec<u64>,
}

/// What a text is, as far as its letters say.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Function,
    Class,
    File,
    Word,
    Message,
}

const KINDS: [(Kind, &str, &str); 5] = [
    (
        Kind::Function,
        "FUNCTIONS",
        "Names of the game's own functions, as it writes them into its logs. The function that uses such a name is \
         mostly the one that is called so: INFERRED, look at it before you rename it. A name that several functions \
         use can also stand in what was built into them.",
    ),
    (
        Kind::Class,
        "CLASSES",
        "Names of the game's own classes, from the type information that the compiler left (RTTI). \"Table\" is the \
         table of their virtual functions: `anno_research <game> slots <table>` lists these; with +0x.. it is that \
         of the part of the object that begins so far in. \"Parents\": all that it is built on, the nearest first.",
    ),
    (
        Kind::File,
        "FILES",
        "Files that the code names: shipped ones, shaders, and source files of the developers.",
    ),
    (
        Kind::Word,
        "WORDS",
        "Single words: tags of the game files, settings, constants of shaders, fields. A function with many words of \
         one file is the reader of that file.",
    ),
    (
        Kind::Message,
        "MESSAGES",
        "Texts with several words: errors, logs, labels of the developers' own windows.",
    ),
];

fn kind(text: &str) -> Kind {
    let letters = |one: char| one.is_ascii_alphanumeric() || "_:~<>,*&() -".contains(one);
    let ends = [
        ".cpp", ".h", ".hpp", ".inl", ".fx", ".fxh", ".fxo", ".xml", ".cfg", ".dds", ".psd",
        ".png", ".ini", ".rda", ".lua", ".rdm", ".rdp", ".dll", ".exe", ".txt", ".json", ".bin",
        ".fc", ".ifo", ".a7m", ".prp", ".wem", ".bnk", ".ttf", ".cur", ".hlsl", ".usm", ".bk2",
        ".log", ".dmp", ".a8m", ".a7tinfo", ".tga", ".exr",
    ];
    let lower = text.to_ascii_lowercase();
    if text.contains("::") && text.chars().all(letters) && !text.starts_with("::") {
        Kind::Function
    } else if !text.contains(' ')
        && (ends.iter().any(|end| lower.ends_with(end)) || text.contains(['/', '\\']))
    {
        Kind::File
    } else if text.contains(char::is_whitespace) {
        Kind::Message
    } else {
        Kind::Word
    }
}

/// The text that begins at *at* of the file and ends with a zero: ASCII, or UTF-16 with such letters.
fn text(data: &[u8], at: usize) -> Option<String> {
    let rest = &data[at..(at + 2 * LONGEST).min(data.len())];
    let is_letter =
        |byte: &u8| (0x20..0x7F).contains(byte) || matches!(byte, b'\n' | b'\r' | b'\t');
    let wide = rest.len() > 5
        && is_letter(&rest[0])
        && rest[1] == 0
        && is_letter(&rest[2])
        && rest[3] == 0;
    let letters: Vec<u8> =
        rest.iter().step_by(1 + usize::from(wide)).copied().take_while(is_letter).collect();
    let end = at + letters.len() * (1 + usize::from(wide));
    let is_whole = letters.len() >= LONGEST
        || data.get(end) == Some(&0) && (!wide || data.get(end + 1) == Some(&0));
    let speaks = letters.iter().filter(|own| own.is_ascii_alphabetic()).count() > 1;
    (letters.len() > 2 && is_whole && speaks)
        .then(|| String::from_utf8_lossy(&letters).trim().to_owned())
}

/// The names that code or a table of the exe points at, by their address.
fn all(exe: &Exe) -> BTreeMap<u64, Name> {
    let read = |address: u64| {
        let is_data = exe.section(address).is_some_and(|own| !own.is_code);
        exe.offset(address).filter(|_| is_data).and_then(|at| text(&exe.data, at))
    };
    let mut found: BTreeMap<u64, Name> = BTreeMap::new();
    let mut owners: HashMap<u64, u64> = HashMap::new();
    for (address, by) in leas(exe, |address| read(address).is_some()) {
        let own = found.entry(address).or_default();
        own.users.insert(*owners.entry(by).or_insert_with(|| exe.owner(by)));
    }
    let tables = exe.search(false, |range, section| {
        let first = section.offset + (range.start - section.offset).next_multiple_of(8);
        let place = |at: usize| section.start + (at - section.offset) as u64;
        let pointer = |at: usize| number(&exe.data, at).map(u64::from_le_bytes);
        (first..range.end)
            .step_by(8)
            .filter_map(|at| {
                Some((pointer(at).filter(|&own| own > exe.base && read(own).is_some())?, place(at)))
            })
            .collect()
    });
    tables
        .into_iter()
        .for_each(|(address, table)| found.entry(address).or_default().tables.push(table));
    found.iter_mut().for_each(|(&address, own)| own.text = read(address).unwrap_or_default());
    found
}

/// A class that the compiler left the name of.
struct Class {
    name: String,
    /// Where its type stands.
    start: u64,
    /// Its tables of functions, each with how far into the object the part begins that it is of.
    tables: Vec<(u64, u32)>,
    parents: Vec<String>,
}

/// What stands before a table: whose it is.
struct Locator {
    kind: u32,
    part: u32,
    hierarchy: u32,
}

/// More parents than any class has: then it is no list of them.
const MOST_PARENTS: u32 = 4096;

fn classes(exe: &Exe) -> Vec<Class> {
    let small = |at: usize| number(&exe.data, at).map(u32::from_le_bytes);
    // A type begins 16 bytes before its name; a locator has 1 at its start, its part at +4,
    // the type at +12, the hierarchy at +16 and itself at +20.
    let types: HashMap<u32, (String, u64)> = exe
        .find(b".?A", false)
        .into_iter()
        .filter_map(|address| {
            let own = text(&exe.data, exe.offset(address)?)?;
            let start = address.checked_sub(16)?;
            Some((u32::try_from(start - exe.base).ok()?, (plain(&own), start)))
        })
        .collect();
    let locators: HashMap<u64, Locator> = exe
        .search(false, |range, section| {
            let first = section.offset + (range.start - section.offset).next_multiple_of(4);
            let found = (first..range.end).step_by(4).filter_map(|at| {
                let address = section.start + (at - section.offset) as u64;
                let own = u32::try_from(address - exe.base).ok()?;
                let kind = small(at + 12)
                    .filter(|kind| small(at) == Some(1) && types.contains_key(kind))?;
                if small(at + 20) != Some(own) {
                    return None;
                }
                let (part, hierarchy) = (small(at + 4)?, small(at + 16)?);
                Some((address, Locator { kind, part, hierarchy }))
            });
            found.collect()
        })
        .into_iter()
        .collect();
    // A hierarchy: 0, its attributes, how many there are, and where their list is. The first is the
    // class itself; each begins with its type.
    let parents = |hierarchy: u32| {
        let word = |own: u32, at: u32| small(exe.offset(exe.base + u64::from(own + at))?);
        let many = word(hierarchy, 8).filter(|&own| own <= MOST_PARENTS)?;
        let list = word(hierarchy, 12)?;
        let name = |at: u32| Some(types.get(&word(word(list, 4 * at)?, 0)?)?.0.clone());
        Some((1..many).filter_map(name).collect::<Vec<String>>())
    };
    let mut found: BTreeMap<u32, Vec<(u64, &Locator)>> =
        types.keys().map(|&own| (own, Vec::new())).collect();
    let tables = exe.search(false, |range, section| {
        let first = section.offset + (range.start - section.offset).next_multiple_of(8);
        let found = (first..range.end).step_by(8).filter_map(|at| {
            let own = locators.get(&u64::from_le_bytes(number(&exe.data, at)?))?;
            Some((own, section.start + (at - section.offset) as u64 + 8))
        });
        found.collect()
    });
    for (own, table) in tables {
        found.entry(own.kind).or_default().push((table, own));
    }
    let mut named: Vec<_> = found
        .into_iter()
        .map(|(kind, tables)| {
            let (name, start) = &types[&kind];
            Class {
                name: name.clone(),
                start: *start,
                parents: tables
                    .first()
                    .and_then(|own| parents(own.1.hierarchy))
                    .unwrap_or_default(),
                tables: tables.into_iter().map(|(table, own)| (table, own.part)).collect(),
            }
        })
        .collect();
    named.sort_by(|one, own| (&one.name, one.start).cmp(&(&own.name, own.start)));
    named
}

/// `.?AVCInitFile@rdgs@@` as rdgs::CInitFile; one with more in it than names stays as it is.
fn plain(own: &str) -> String {
    let inner = own.get(4..).and_then(|rest| rest.strip_suffix("@@")).unwrap_or_default();
    if inner.is_empty() || inner.contains(['?', '$']) || inner.contains("@@") {
        return own.to_owned();
    }
    inner.split('@').rev().collect::<Vec<_>>().join("::")
}

/// As a cell of a table: on one line, not too long.
fn cell(text: &str) -> String {
    let mut own: String = text.chars().take(SHOWN).collect();
    if own.len() < text.len() {
        own.push_str(" ...");
    }
    own.replace('\n', "\\n")
        .replace('\r', "")
        .replace('\t', " ")
        .replace('|', "\\|")
        .replace('`', "'")
}

fn listed(all: impl ExactSizeIterator<Item = u64>) -> String {
    told(all.map(|own| format!("{own:#x}")))
}

fn told(all: impl ExactSizeIterator<Item = String>) -> String {
    let more = all.len().saturating_sub(USERS);
    let mut told: Vec<_> = all.take(USERS).collect();
    if more > 0 {
        told.push(format!("+{more} more"));
    }
    told.join(" ")
}

/// Write the lists of the *exe* of *game* into *folder*; says how many of each there are.
pub fn write(exe: &Exe, game: &str, folder: &Path) -> Result<String, String> {
    std::fs::create_dir_all(folder).map_err(|why| format!("{}: {why}", folder.display()))?;
    let mut by_kind: BTreeMap<Kind, Vec<(u64, Name)>> = BTreeMap::new();
    for (address, own) in all(exe) {
        if !own.text.starts_with(".?A") {
            by_kind.entry(kind(&own.text)).or_default().push((address, own));
        }
    }
    let mut told = String::new();
    for (kind, title, about) in KINDS {
        let mut lines = Vec::new();
        let head = if kind == Kind::Class {
            // Anno 117 has most names replaced by letters without any sense: those have no "@".
            let (own, scrambled): (Vec<_>, Vec<_>) = classes(exe)
                .into_iter()
                .partition(|own| !own.name.starts_with(".?A") || own.name.contains('@'));
            let _ =
                writeln!(told, "{:8} classes with scrambled names are left out", scrambled.len());
            for own in own {
                let tables = own.tables.iter().map(|&(table, part)| match part {
                    0 => format!("{table:#x}"),
                    part => format!("{table:#x}+{part:#x}"),
                });
                let parents = own.parents.iter().map(|own| format!("`{}`", cell(own)));
                lines.push(format!(
                    "| `{}` | {:#x} | {} | {} |",
                    cell(&own.name),
                    own.start,
                    self::told(tables),
                    self::told(parents)
                ));
            }
            "| Class | Type | Table | Parents |"
        } else {
            let mut own = by_kind.remove(&kind).unwrap_or_default();
            own.sort_by(|a, b| {
                let low = |own: &Name| own.text.to_ascii_lowercase();
                low(&a.1).cmp(&low(&b.1)).then(a.0.cmp(&b.0))
            });
            for (address, own) in own {
                let (users, tables) =
                    (listed(own.users.into_iter()), listed(own.tables.into_iter()));
                lines
                    .push(format!("| `{}` | {address:#x} | {users} | {tables} |", cell(&own.text)));
            }
            "| Name | Text at | Functions that use it | Tables that hold it |"
        };
        let rule = head.split('|').skip(2).map(|_| "|---").collect::<String>() + "|";
        let mut page =
            format!("# ANNO {game}: names in the exe, {}\n\n{about}\n\n", title.to_lowercase());
        let _ = writeln!(
            page,
            "{} names, written by `anno_research {game} names <folder>` from Anno{game}.exe of {} bytes. Do not edit \
             it: run that again after an update of the game.\n\n{head}\n{rule}\n{}",
            lines.len(),
            exe.data.len(),
            lines.join("\n")
        );
        let file = folder.join(format!("ANNO{game}-NAMES-{title}.md"));
        std::fs::write(&file, page).map_err(|why| format!("{}: {why}", file.display()))?;
        let _ = writeln!(told, "{:8} {}", lines.len(), file.display());
    }
    Ok(told)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_known_by_its_letters() {
        for (text, wanted) in [
            ("rdgs::CInitFile::Reload", Kind::Function),
            ("D:\\Projects\\Anno8\\Source\\", Kind::File),
            ("data/shaders/fx/copy.fx", Kind::File),
            ("EnableHDR", Kind::Word),
            ("Could not read it", Kind::Message),
        ] {
            assert!(kind(text) == wanted, "{text}");
        }
    }

    #[test]
    fn texts_end_with_a_zero_and_have_letters() {
        assert_eq!(text(b"Gamma\0", 0).as_deref(), Some("Gamma"));
        assert_eq!(text(b"G\0a\0m\0m\0a\0\0\0", 0).as_deref(), Some("Gamma"));
        assert_eq!(
            (text(b"Gamma\x80\0", 0), text(b"12345\0", 0), text(b"ab\0", 0)),
            (None, None, None)
        );
        assert_eq!(text(b"RTX 3070\0", 0).as_deref(), Some("RTX 3070"));
    }

    #[test]
    fn names_of_classes_are_turned_round() {
        assert_eq!(plain(".?AVCInitFile@rdgs@@"), "rdgs::CInitFile");
        assert_eq!(plain(".?AV?$list@H@std@@"), ".?AV?$list@H@std@@");
    }
}
