//! Uses of an address that no bytes of the function show: an earlier instruction worked the
//! address out and a later one works with it. Binary Ninja follows such values, and its saved
//! database lists what it found. Read once from there into a small file beside the exe, then
//! asked from it. They are leads: which instruction it is stands there; what that one does with
//! the address is read in the code.
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::database::{Database, Value, function, piece};
use crate::exe::{Exe, number};

const CACHE: &str = "analysis_cache"; // the table with what the analysis worked out of the code
const BLOCKS: &str = "basic_block_info"; // of a function there: where its blocks lie
const USES: &str = "indirect_refs"; // and the addresses that its instructions work with
const RECORD: usize = 24; // bytes of a block (first, behind, ways out) and of a use (0, where, what)
const LONGEST: usize = 15; // bytes of an instruction at most

static FILE: OnceLock<PathBuf> = OnceLock::new();
static TEXT: OnceLock<String> = OnceLock::new();

/// A use: the address, the instruction that works with it, and where the function of that
/// instruction begins.
type Use = (u64, u64, u64);

/// The file with the uses that the database of *exe* knows.
pub fn file(exe: &Path) -> PathBuf {
    PathBuf::from(format!("{}.carried", exe.display()))
}

/// The entries of the cache, each with its name and with its value as it is stored.
fn entries(cache: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    let mut at = 4; // a number of the cache itself comes first
    std::iter::from_fn(move || {
        let size = usize::from(u16::from_le_bytes(number(cache, at)?));
        let name = cache.get(at + 2..at + 2 + size)?;
        at += 2 + size;
        let size = u32::from_le_bytes(number(cache, at)?) as usize;
        let value = cache.get(at + 4..at + 4 + size)?;
        at += 4 + size;
        Some((name, value))
    })
}

/// The numbers of a value, three to a record.
fn records(value: &[u8]) -> Vec<[u64; 3]> {
    let all = piece(value).unwrap_or_default();
    let one = |own: &[u8], at| number(own, at).map_or(0, u64::from_le_bytes);
    all.as_chunks::<RECORD>().0.iter().map(|own| [one(own, 0), one(own, 8), one(own, 16)]).collect()
}

/// Whether the bytes of the instruction at *from* show *target* the way the search for
/// references finds it: as a 32-bit distance behind a call or a jump, or behind a modrm byte
/// that counts from the instruction's end.
fn shows(exe: &Exe, from: u64, target: u64) -> bool {
    let Some(first) = exe.offset(from) else { return false };
    (1..LONGEST - 3).any(|back| {
        let at = first + back;
        let Some(distance) = number(&exe.data, at).map(i32::from_le_bytes) else { return false };
        let reached = (from + back as u64 + 4).wrapping_add_signed(i64::from(distance));
        match (exe.data[at - 1], target.wrapping_sub(reached)) {
            (0xE8 | 0xE9, 0) => true,
            (0x80..=0x8F, 0) if back >= 2 && exe.data[at - 2] == 0x0F => true,
            (modrm, 0 | 1 | 2 | 4) => modrm & 0xC7 == 0x05,
            _ => false,
        }
    })
}

/// Where the function of an entry of the cache begins, and which of its fields the entry is.
fn field<'a>(exe: &Exe, name: &'a [u8]) -> Option<(u64, &'a str)> {
    function(name).map(|(place, field)| (exe.base + place, field))
}

/// The uses in *cache* of addresses of the exe that lie outside the function and that no
/// instruction of the function shows.
fn hidden(exe: &Exe, cache: &[u8]) -> BTreeSet<Use> {
    let mut blocks: HashMap<u64, Vec<[u64; 3]>> = HashMap::new();
    for (name, value) in entries(cache) {
        if let Some((start, BLOCKS)) = field(exe, name) {
            blocks.insert(start, records(value));
        }
    }
    let mut all = BTreeSet::new();
    for (name, value) in entries(cache) {
        let Some((start, USES)) = field(exe, name) else { continue };
        let own = blocks.get(&start).map(Vec::as_slice).unwrap_or_default();
        let inside = |address| own.iter().any(|block| (block[0]..block[1]).contains(&address));
        let (mut shown, mut uses) = (BTreeSet::new(), Vec::new());
        for [_, from, target] in records(value) {
            if inside(target) || exe.section(target).is_none() {
                continue;
            }
            if shows(exe, from, target) {
                shown.insert(target);
            } else {
                uses.push((target, from, start));
            }
        }
        all.extend(uses.into_iter().filter(|own| !shown.contains(&own.0)));
    }
    all
}

fn written(uses: &BTreeSet<Use>) -> String {
    uses.iter().fold(String::new(), |mut all, (target, from, start)| {
        let _ = writeln!(all, "{target:x}\t{from:x}\t{start:x}");
        all
    })
}

/// Of the lines of such a file those of *address*: each instruction with its function.
fn found(text: &str, address: u64) -> Vec<(u64, u64)> {
    let wanted = format!("{address:x}\t");
    let hex = |digits: &str| u64::from_str_radix(digits, 16).ok();
    let one = |rest: &str| rest.split_once('\t').and_then(|own| Some((hex(own.0)?, hex(own.1)?)));
    text.lines().filter_map(|line| line.strip_prefix(&wanted)).filter_map(one).collect()
}

/// From now on the uses are those of the exe at *path*.
pub fn load(path: &Path) {
    let _ = FILE.set(file(path));
}

/// The uses of *address* that only the database shows: each instruction with its function.
/// None where the file was never written. The file is read at the first question.
pub fn of(address: u64) -> Vec<(u64, u64)> {
    let read = || FILE.get().and_then(|own| std::fs::read_to_string(own).ok()).unwrap_or_default();
    found(TEXT.get_or_init(read), address)
}

/// The same for the exe at *path*, read from its file now: for a question that asks two exes in
/// one run, where "from now on" can hold for one of them only.
pub fn of_exe(path: &Path, address: u64) -> Vec<(u64, u64)> {
    found(&std::fs::read_to_string(file(path)).unwrap_or_default(), address)
}

/// Reads the database at *from* and writes its hidden uses beside the exe; says what it found.
pub fn write(exe: &Exe, path: &Path, from: &Path) -> Result<String, String> {
    let mut database = Database::open(from)?;
    let mut cache = None;
    database.rows_back(CACHE, |_, row| {
        cache = row.iter().find_map(Value::bytes).and_then(piece);
        false
    })?;
    let cache =
        cache.ok_or(format!("{}: its cache of the analysis is not there", from.display()))?;
    let uses = hidden(exe, &cache);
    let out = file(path);
    std::fs::write(&out, written(&uses)).map_err(|why| format!("{}: {why}", out.display()))?;
    let addresses: BTreeSet<u64> = uses.iter().map(|own| own.0).collect();
    let mut told = format!(
        "  {} uses of {} addresses that no bytes of their function show (`refs` lists them)\n",
        uses.len(),
        addresses.len()
    );
    for one in &exe.sections {
        let inside = one.start..one.start + one.size as u64;
        let count = addresses.range(inside).count();
        if count > 0 {
            let _ = writeln!(told, "    {count} of the addresses in {}", one.name);
        }
    }
    let _ = writeln!(told, "written: {}", out.display());
    Ok(told)
}

#[cfg(test)]
mod tests {
    use super::{entries, found, hidden, shows, written};
    use crate::exe::Exe;

    const START: u64 = 0x1_4000_1000;

    /// An entry of a cache: its name and its numbers, stored as they are.
    fn entry(name: &str, numbers: &[u64]) -> Vec<u8> {
        let value: Vec<u8> = numbers.iter().flat_map(|own| own.to_le_bytes()).collect();
        let mut all = (name.len() as u16).to_le_bytes().to_vec();
        all.extend_from_slice(name.as_bytes());
        all.extend_from_slice(&(value.len() as u32 + 4).to_le_bytes());
        all.extend_from_slice(&(value.len() as u32 | 0x8000_0000).to_le_bytes());
        all.extend(value);
        all
    }

    /// `lea rax, [START + 0x10]`, `mov [rcx], rax`, and room behind them.
    fn exe() -> Exe {
        let mut code = vec![0x48, 0x8D, 0x05, 9, 0, 0, 0, 0x48, 0x89, 0x01];
        code.resize(0x20, 0x90);
        Exe::of_code(&code)
    }

    fn cache() -> Vec<u8> {
        let uses = [
            [0, START, START + 0x10],     // the lea names it
            [0, START + 7, START + 0x10], // the mov works with what the lea made
            [0, START + 7, START + 0x18], // and with an address that nothing names
            [0, START + 7, 0],
            [0, START + 7, START + 3], // inside the function
            [0, START + 7, 0x70],      // no address of the exe
        ]
        .concat();
        let mut all = vec![1, 2, 3, 4];
        all.extend(entry("PE/func_windows-x86_64_1000/indirect_refs", &uses));
        all.extend(entry("PE/func_windows-x86_64_1000/basic_block_info", &[START, START + 10, 0]));
        all.extend(entry("build", &[]));
        all
    }

    #[test]
    fn the_cache_is_a_row_of_names_with_their_values() {
        let cache = cache();
        let names: Vec<&[u8]> = entries(&cache).map(|own| own.0).collect();
        assert_eq!(names.len(), 3);
        assert_eq!(names[2], b"build");
        assert_eq!(entries(&cache).nth(1).unwrap().1.len(), 4 + 24);
        assert_eq!(entries(&[1, 2, 3, 4, 9, 0, b'c']).count(), 0);
    }

    #[test]
    fn an_instruction_shows_an_address_by_its_distance() {
        let exe = exe();
        assert!(shows(&exe, START, START + 0x10));
        assert!(!shows(&exe, START, START + 0x18));
        assert!(!shows(&exe, START + 7, START + 0x10));
        assert!(!shows(&exe, START + 0x4000, START));
    }

    #[test]
    fn a_long_conditional_jump_shows_where_it_goes() {
        let exe = Exe::of_code(&[0x0F, 0x8A, 1, 0, 0, 0, 0xC3, 0x90]);
        assert!(shows(&exe, START, START + 7));
        assert!(!shows(&exe, START, START + 8));
    }

    #[test]
    fn only_what_no_instruction_of_the_function_shows_is_kept() {
        let uses = hidden(&exe(), &cache());
        assert_eq!(uses.into_iter().collect::<Vec<_>>(), [(START + 0x18, START + 7, START)]);
    }

    #[test]
    fn the_uses_of_an_address_are_read_from_what_was_written() {
        let (first, second) = ((START + 7, START), (START + 0x100, START + 0xf0));
        let uses = [(0x1_4600_0010, first.0, first.1), (0x1_4600_0010, second.0, second.1)];
        let text = written(&[uses[0], (0x1_4600_0018, 5, 6), uses[1]].into_iter().collect());
        assert_eq!(found(&text, 0x1_4600_0010), [first, second]);
        // The first digits of an address are another address.
        assert_eq!(found(&text, 0x1_4600_0010 >> 4), []);
    }
}
