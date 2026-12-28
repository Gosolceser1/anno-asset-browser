//! What a saved Binary Ninja database knows of an exe: where its functions begin and what they
//! are called. Read once from the database into a small file beside the exe, then asked from it.
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::database::Database;
use crate::exe::Exe;

const FIELDS: [&str; 3] = ["PE/functions", "PE/auto_symbols", "PE/symbols"];
const NAMED: [&str; 4] = ["func", "libraryfunc", "importfunc", "import"]; // symbols of code
const OWN: [&str; 4] = ["sub_", "j_sub_", "jump_table_", "nullsub_"]; // names it makes up itself

static KNOWN: OnceLock<Known> = OnceLock::new();

/// The starts of the functions, each with its name or with none.
#[derive(Default)]
pub struct Known {
    functions: BTreeMap<u64, String>,
}

/// The file with what the database of *exe* knows.
pub fn file(exe: &Path) -> PathBuf {
    PathBuf::from(format!("{}.known", exe.display()))
}

/// The numbers behind every `"addr":` of a JSON text, each with the text up to the next one.
fn entries(text: &str) -> impl Iterator<Item = (u64, &str)> {
    text.split("\"addr\":").skip(1).filter_map(|own| {
        let end = own.find(|one: char| !one.is_ascii_digit())?;
        Some((own[..end].parse().ok()?, &own[end..]))
    })
}

/// The text of `"key":"..."` in an entry, with `\"` and `\\` read as the signs they stand for.
fn word(entry: &str, key: &str) -> Option<String> {
    let from = entry.find(&format!("\"{key}\":\""))? + key.len() + 4;
    let (mut all, mut signs) = (String::new(), entry[from..].chars());
    loop {
        match signs.next()? {
            '"' => return Some(all),
            '\\' => all.push(signs.next()?),
            one => all.push(one),
        }
    }
}

impl Known {
    /// From the texts of the database's fields; its addresses count from *base*.
    fn of(functions: &str, symbols: &[&str], base: u64) -> Self {
        let mut all: BTreeMap<u64, String> =
            entries(functions).map(|own| (base + own.0, String::new())).collect();
        for (at, entry) in symbols.iter().flat_map(|own| entries(own)) {
            let kind = word(entry, "type").unwrap_or_default();
            let Some(name) = word(entry, "raw").filter(|_| NAMED.contains(&&*kind)) else {
                continue;
            };
            if !OWN.iter().any(|own| name.starts_with(own)) {
                all.insert(base + at, name.replace(['\t', '\n', '\r'], " "));
            }
        }
        Self { functions: all }
    }

    fn written(&self) -> String {
        self.functions.iter().fold(String::new(), |mut all, (at, name)| {
            let _ = writeln!(all, "{at:x}\t{name}");
            all
        })
    }

    fn read(text: &str) -> Self {
        let line = |own: &str| {
            let (at, name) = own.split_once('\t')?;
            Some((u64::from_str_radix(at, 16).ok()?, name.to_string()))
        };
        Self { functions: text.lines().filter_map(line).collect() }
    }

    /// The name of the function that begins at *address*, if it has one.
    pub fn name(&self, address: u64) -> Option<&str> {
        self.functions.get(&address).map(String::as_str).filter(|own| !own.is_empty())
    }

    /// Where the function around *address* begins: the last start at or before it.
    pub fn start(&self, address: u64) -> Option<u64> {
        self.functions.range(..=address).next_back().map(|own| *own.0)
    }
}

/// What the database knows of the exe at *path*; nothing where its file was never written.
pub fn load(path: &Path) {
    let read = std::fs::read_to_string(file(path)).map(|own| Known::read(&own));
    let _ = KNOWN.set(read.unwrap_or_default());
}

/// The lines for the head of a function that begins at *start*: its name in the database, and
/// where the database lets it begin when that is another place.
pub fn head(start: u64) -> String {
    let Some(known) = KNOWN.get() else { return String::new() };
    let mut told = String::new();
    if let Some(name) = known.name(start) {
        let _ = writeln!(told, "  Binary Ninja's name: {name}");
    }
    if !known.functions.is_empty() && !known.functions.contains_key(&start) {
        let before = known.start(start).map_or("none".into(), |own| format!("{own:#x}"));
        let _ =
            writeln!(told, "  Binary Ninja has no function that begins here; before it: {before}");
    }
    told
}

/// The name of the function at *address* with a blank behind it, or nothing.
pub fn named(address: u64) -> String {
    let name = KNOWN.get().and_then(|own| own.name(address));
    name.map_or(String::new(), |own| format!("{own}: "))
}

/// Reads the database at *from* and writes what it knows beside the exe; says what it found.
pub fn write(exe: &Exe, path: &Path, from: &Path) -> Result<String, String> {
    let mut database = Database::open(from)?;
    let texts = database.fields(&FIELDS)?;
    let text = |at: usize| {
        let own: &Option<Vec<u8>> = &texts[at];
        own.as_deref().map(String::from_utf8_lossy).unwrap_or_default()
    };
    let (functions, symbols) = (text(0), [text(1), text(2)]);
    if functions.is_empty() {
        return Err(format!("{}: its newest state has no list of functions", from.display()));
    }
    let known = Known::of(&functions, &[&symbols[0], &symbols[1]], exe.base);
    let out = file(path);
    std::fs::write(&out, known.written()).map_err(|why| format!("{}: {why}", out.display()))?;
    let mut told = format!("{}: {} functions\n", from.display(), known.functions.len());
    for one in &exe.sections {
        let inside = one.start..one.start + one.size as u64;
        let count = known.functions.range(inside).count();
        if count > 0 {
            let kind = if one.is_code { "code" } else { "NOT code" };
            let _ = writeln!(told, "  {count} in {} from {:#x}, {kind}", one.name, one.start);
        }
    }
    let named = known.functions.values().filter(|own| !own.is_empty()).count();
    let _ = writeln!(told, "  {named} of them have a name that Binary Ninja did not make up");
    let _ = writeln!(told, "written: {}", out.display());
    Ok(told)
}

#[cfg(test)]
mod tests {
    use super::{Known, entries, word};

    const FUNCTIONS: &str = r#"[{"arch":"x86_64","addr":4096,"auto":true},{"addr":4200}]"#;
    const SYMBOLS: &str = r#"[{"addr":4200,"raw":"fmodf","type":"libraryfunc"},
        {"addr":4096,"raw":"sub_140001000","type":"func"},
        {"addr":9000,"raw":"some_table","type":"data"},
        {"addr":5000,"raw":"a \"b\"","full":"x","type":"func","namespace":["N"]}]"#;

    #[test]
    fn the_entries_of_a_list_are_its_addresses() {
        let all: Vec<u64> = entries(FUNCTIONS).map(|own| own.0).collect();
        assert_eq!(all, [4096, 4200]);
    }

    #[test]
    fn a_word_ends_at_its_own_quote() {
        let entry = entries(SYMBOLS).last().unwrap().1;
        assert_eq!(word(entry, "raw").as_deref(), Some("a \"b\""));
        assert_eq!(word(entry, "type").as_deref(), Some("func"));
        assert_eq!(word(entry, "binding"), None);
    }

    #[test]
    fn only_real_names_of_code_are_kept() {
        let known = Known::of(FUNCTIONS, &[SYMBOLS], 0x1_4000_0000);
        assert_eq!(known.name(0x1_4000_1068), Some("fmodf"));
        assert_eq!(known.name(0x1_4000_1000), None);
        assert_eq!(known.name(0x1_4000_2328), None);
        assert_eq!(known.name(0x1_4000_1388), Some("a \"b\""));
    }

    #[test]
    fn what_is_written_is_read_the_same() {
        let known = Known::of(FUNCTIONS, &[SYMBOLS], 0x1_4000_0000);
        let again = Known::read(&known.written());
        assert_eq!(again.functions, known.functions);
        assert_eq!(again.start(0x1_4000_1067), Some(0x1_4000_1000));
        assert_eq!(again.start(0x1_4000_0fff), None);
    }
}
