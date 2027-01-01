//! The day a game is updated: where every address of our Rust code is in the new exe. By its pattern first (the
//! shortest run of bytes that stands once in the old exe), what is data through the code that takes it, and last by
//! the twin of its function. Each is a place to look at: whether the code there still does the same, `code` says.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

use crate::decode::{Code, Operand};
use crate::exe::{Exe, number};
use crate::flow;
use crate::given_names::Fields;
use crate::leads;
use crate::patterns::Pattern;
use crate::proof;
use crate::sign;
use crate::twins;
use crate::{classes, notes};

const ASKED: usize = 4; // instructions that take a place in the data and are tried

/// How a place was found again.
#[derive(Clone, Debug, PartialEq)]
enum Found {
    /// By these bytes, which stand once in both.
    Bytes(u64),
    /// Data: by the instruction at the first place, which stands once in both.
    Through(u64, u64),
    /// As far behind the begin of its function's twin as in the old one, where the same bytes follow.
    Beside(u64),
    /// The only table with this slot's complete pattern and referenced texts in each exe.
    Tagged(u64, usize),
    /// The twin of its function begins there; where in it is not known.
    Twin(u64),
    /// Why not.
    Lost(String),
}

/// The bytes from an address on, by which it is looked for.
struct Wanted {
    /// Each an instruction longer than the one before.
    grown: Vec<Pattern>,
    anchor: Option<(usize, [u8; 4])>,
}

impl Wanted {
    fn of(exe: &Exe, address: u64) -> Self {
        let all = sign::grown(exe, address);
        let grown: Vec<Pattern> = all.iter().filter_map(|own| Pattern::of(own).ok()).collect();
        // All of it is looked for from the shortest pattern on that has four bytes together.
        let anchor = grown.iter().find_map(Pattern::anchor);
        Self { grown, anchor }
    }
}

/// Where each of them may stand: in one look through the code for all. Only the first pattern was compared.
fn candidates(exe: &Exe, all: &[Wanted]) -> Vec<Vec<u64>> {
    let mut by: HashMap<[u8; 4], Vec<usize>> = HashMap::new();
    for (index, own) in all.iter().enumerate() {
        if let Some((_, bytes)) = own.anchor {
            by.entry(bytes).or_default().push(index);
        }
    }
    let begins: HashSet<[u8; 2]> = by.keys().map(|own| [own[0], own[1]]).collect();
    let mut is_wanted = vec![false; 1 << 16];
    begins.iter().for_each(|own| is_wanted[usize::from(u16::from_le_bytes(*own))] = true);
    let hits = exe.search(true, |range, section| {
        let one = |at: usize| {
            let bytes: [u8; 4] = number(&exe.data, at)?;
            if !is_wanted[usize::from(u16::from_le_bytes([bytes[0], bytes[1]]))] {
                return None;
            }
            let place = section.start + (at - section.offset) as u64;
            let own = by.get(&bytes)?.iter().filter_map(|index| {
                let begins = place - all[*index].anchor?.0 as u64;
                all[*index].grown[0].is_at(exe, begins).then_some((*index, begins))
            });
            Some(own.collect::<Vec<_>>())
        };
        range.filter_map(one).flatten().collect()
    });
    let mut found = vec![Vec::new(); all.len()];
    hits.into_iter().for_each(|(index, place)| found[index].push(place));
    found
}

/// Where the instruction begins that *address* is in: our code names the number inside of one too.
fn begins(exe: &Exe, address: u64) -> u64 {
    let all = flow::instructions(exe, exe.owner(address));
    let at = all.partition_point(|own| own.0 <= address);
    let own = at.checked_sub(1).map(|at| &all[at]);
    let own = own.filter(|(at, code)| address < at + code.length as u64);
    own.map_or(address, |own| own.0)
}

/// For each address of *ours* the one place in *theirs* with the bytes that stand once in *ours*.
fn by_bytes(ours: &Exe, theirs: &Exe, all: &[u64]) -> HashMap<u64, Result<u64, String>> {
    let whole: Vec<u64> = all.iter().map(|own| begins(ours, *own)).collect();
    let inside: Vec<(u64, u64)> =
        all.iter().zip(&whole).map(|(own, at)| (*own, own - at)).collect();
    let all: Vec<Wanted> = whole.iter().map(|own| Wanted::of(ours, *own)).collect();
    let [here, there] = [ours, theirs].map(|own| candidates(own, &all));
    let one = |(own, (here, there)): (&Wanted, (&Vec<u64>, &Vec<u64>))| {
        if own.grown.is_empty() {
            return Err("no instruction begins there, or too little stands behind it".into());
        }
        let fits = |exe: &Exe, all: &[u64], pattern: &Pattern| -> Vec<u64> {
            all.iter().copied().filter(|at| pattern.is_at(exe, *at)).collect()
        };
        let once = own.grown.iter().find(|pattern| fits(ours, here, pattern).len() == 1);
        let Some(pattern) = once else {
            return Err("its bytes stand more than once in the old exe".into());
        };
        match fits(theirs, there, pattern)[..] {
            [own] => Ok(own),
            [] => Err("its bytes are not in the new exe".into()),
            ref all => Err(format!("its bytes stand {} times in the new exe", all.len())),
        }
    };
    let found = all.iter().zip(here.iter().zip(&there));
    let found = found.zip(inside);
    found.map(|(own, (address, more))| (address, one(own).map(|own| own + more))).collect()
}

/// The place in the data that the instruction at *at* takes.
fn leads_to(exe: &Exe, at: u64) -> Option<u64> {
    let code = Code::read(&exe.data[exe.offset(at)?..])?;
    let Some(Operand::Memory(place)) = code.place else { return None };
    place.is_relative.then(|| (at + code.length as u64).wrapping_add_signed(place.offset.into()))
}

/// *address* in the twin of its function that begins at *there*, when nothing before it has moved.
fn beside(ours: &Exe, theirs: &Exe, address: u64, there: u64) -> Option<Found> {
    let at = begins(ours, address);
    let owner = ours.owner(address);
    let place = there + at.checked_sub(ours.jump(owner).unwrap_or(owner))?;
    let first = sign::grown(ours, at).first().and_then(|own| Pattern::of(own).ok())?;
    first.is_at(theirs, place).then_some(Found::Beside(place + address - at))
}

/// The rows of FIELDS.tsv for the new exe. One that is not sure there says so, and no answer takes it.
fn carried(theirs: &Exe, names: &Fields, found: &HashMap<u64, Found>) -> String {
    if names.rows.is_empty() && names.wrong.is_empty() {
        return String::new();
    }
    let there = |address: u64| match &found[&address] {
        Found::Bytes(own) | Found::Through(_, own) | Found::Beside(own) | Found::Tagged(own, _) => {
            Ok(*own)
        }
        Found::Twin(own) => Err(format!("only its function is known, {own:#x}")),
        Found::Lost(why) => Err(why.clone()),
    };
    let mut told = String::new();
    for (line, why) in &names.wrong {
        let _ = writeln!(told, "source FIELDS.tsv line {line} is NOT TAKEN: {why}");
    }
    if names.rows.is_empty() {
        return told;
    }
    // Distinct old tables or proofs must not collapse into a single new address.
    let mut sources = BTreeMap::<_, BTreeSet<_>>::new();
    for address in names.rows.iter().flat_map(|row| [row.table, row.proof]) {
        if let Ok(new) = there(address) {
            sources.entry(new).or_default().insert(address);
        }
    }
    let unique = |address| {
        let new = there(address)?;
        let all = &sources[&new];
        if all.len() > 1 {
            return Err(format!("conflicting sources {all:x?} map to {new:#x}"));
        }
        Ok(new)
    };
    told.push_str("\nthe lines of FIELDS.tsv for the new exe:\n");
    let mut lost = 0;
    for row in &names.rows {
        let result = if names.is_ambiguous(row) {
            Err(format!("ambiguous source line {}, no formula label", row.line))
        } else {
            row.carried(theirs, [unique(row.table), unique(row.proof)])
        };
        let line = result.unwrap_or_else(|why| {
            lost += 1;
            row.lost(&why)
        });
        let _ = writeln!(told, "{line}");
    }
    let _ = writeln!(told, "{} lines, {lost} of them not found again", names.rows.len());
    told
}

/// A short serializer can differ from its neighbours only by the text behind a
/// relocated address. Require the complete single-part function, not a prefix.
fn tagged_slot(
    ours: &Exe,
    theirs: &Exe,
    tables: [&[classes::Table]; 2],
    table: u64,
    proof: u64,
) -> Option<(u64, u64, usize)> {
    let start = ours.owner(proof);
    let original = tables[0].iter().find(|own| own.address == table)?;
    let slot = original.slots.iter().position(|own| *own == start)?;
    let code = flow::instructions(ours, start);
    if !code.iter().any(|own| own.0 == proof) {
        return None;
    }
    let texts = notes::texts(ours, &code);
    if texts.is_empty() {
        return None;
    }
    let patterns = sign::grown(ours, start);
    let full = patterns.last()?;
    let pattern = Pattern::of(full).ok()?;
    let one = |exe: &Exe, all: &[classes::Table]| {
        let mut matches = all.iter().filter_map(|own| {
            let at = *own.slots.get(slot)?;
            if own.slots.len() != original.slots.len() || !pattern.is_at(exe, at) {
                return None;
            }
            let end = at.checked_add((full.len() / 2) as u64)?;
            if exe.whole_function(at) != [(at, end)] {
                return None;
            }
            let actual = flow::instructions(exe, at);
            let same = actual.iter().map(|x| x.1.length).eq(code.iter().map(|x| x.1.length));
            (same && notes::texts(exe, &actual) == texts).then_some((own.address, at))
        });
        let first = matches.next()?;
        matches.next().is_none().then_some(first)
    };
    if one(ours, tables[0])? != (table, start) {
        return None;
    }
    let (new_table, new_start) = one(theirs, tables[1])?;
    Some((new_table, new_start.checked_add(proof.checked_sub(start)?)?, slot))
}

/// Resolve only pairs for which neither address was found. Keep every existing answer.
fn tagged(ours: &Exe, theirs: &Exe, names: &Fields, found: &mut [(u64, Found)]) {
    let missing: HashSet<_> = found
        .iter()
        .filter_map(|(address, own)| matches!(own, Found::Lost(_)).then_some(*address))
        .collect();
    let mut tables = None;
    let mut pairs = Vec::new();
    let mut choices: HashMap<u64, BTreeSet<u64>> = HashMap::new();
    for row in &names.rows {
        if !missing.contains(&row.table) || !missing.contains(&row.proof) {
            continue;
        }
        let [old, new] = tables.get_or_insert_with(|| [classes::all(ours), classes::all(theirs)]);
        let Some((table, proof, slot)) =
            tagged_slot(ours, theirs, [old, new], row.table, row.proof)
        else {
            continue;
        };
        if row.carried(theirs, [Ok(table), Ok(proof)]).is_ok() {
            choices.entry(row.table).or_default().insert(table);
            choices.entry(row.proof).or_default().insert(proof);
            pairs.push(([(row.table, table), (row.proof, proof)], slot));
        }
    }
    // A conflicting table or proof disqualifies the whole pair.
    for (pair, slot) in pairs {
        if pair.iter().all(|(address, _)| choices[address].len() == 1) {
            for (address, there) in pair {
                if let Ok(i) = found.binary_search_by_key(&address, |own| own.0) {
                    found[i].1 = Found::Tagged(there, slot);
                }
            }
        }
    }
}

/// Every address below *rust*, without the files that name the *other* game, and those of the proven *names*.
pub fn told(
    ours: &Exe,
    theirs: &Exe,
    rust: &Path,
    other: &str,
    names: &Fields,
) -> Result<String, String> {
    let mut all: BTreeMap<u64, Vec<String>> = BTreeMap::new();
    for (address, place) in proof::addresses_in(rust)? {
        if !place.contains(other) {
            all.entry(address).or_default().push(place);
        }
    }
    for row in &names.rows {
        for address in [row.table, row.proof] {
            all.entry(address).or_default().push(format!("FIELDS.tsv:{}", row.line));
        }
    }
    // What is data is found through the code that takes it.
    let (code, data): (Vec<u64>, Vec<u64>) = all.keys().partition(|own| ours.in_code(**own));
    let mut takers: HashMap<u64, Vec<u64>> = HashMap::new();
    for (site, place) in leads::uses(ours, &data.iter().copied().collect()) {
        let own = takers.entry(place).or_default();
        if own.len() < ASKED {
            own.push(site);
        }
    }
    let sites = takers.values().flatten().copied();
    let asked: BTreeSet<u64> = code.into_iter().chain(sites).collect();
    let places = by_bytes(ours, theirs, &asked.into_iter().collect::<Vec<_>>());
    let through = |address: &u64| {
        takers.get(address)?.iter().find_map(|site| {
            let there = *places.get(site)?.as_ref().ok()?;
            Some(Found::Through(there, leads_to(theirs, there)?))
        })
    };
    let one = |address: &u64| {
        if !(ours.base..ours.end).contains(address) {
            return Found::Lost("is no place of the old exe".into());
        }
        match places.get(address) {
            Some(own) if ours.in_code(*address) => {
                own.clone().map_or_else(Found::Lost, Found::Bytes)
            }
            _ => through(address).unwrap_or_else(|| {
                Found::Lost("data, and no code that takes it was found again".into())
            }),
        }
    };
    let mut found: Vec<(u64, Found)> = all.keys().map(|own| (*own, one(own))).collect();
    let is_lost = |own: &(u64, Found)| matches!(own.1, Found::Lost(_)) && ours.in_code(own.0);
    let lost: Vec<u64> = found.iter().filter(|own| is_lost(own)).map(|own| own.0).collect();
    if !lost.is_empty() {
        let twins = twins::sure(ours, theirs, &lost);
        for (address, own) in &mut found {
            if let (Found::Lost(_), Some(there)) = (&own, twins.get(address)) {
                *own = beside(ours, theirs, *address, *there).unwrap_or(Found::Twin(*there));
            }
        }
    }
    tagged(ours, theirs, names, &mut found);
    let (mut told, mut sums) = (String::new(), [0; 6]);
    for (address, own) in &found {
        let (at, text) = match own {
            Found::Bytes(there) => (0, format!("{there:#x}  by its bytes")),
            Found::Through(at, there) => (1, format!("{there:#x}  through the code at {at:#x}")),
            Found::Beside(there) => {
                (2, format!("{there:#x}  in the twin of its function, as far inside"))
            }
            Found::Twin(there) => {
                (3, format!("in {there:#x}, the twin of its function: where in it, NOT KNOWN"))
            }
            Found::Lost(why) => (4, format!("NOT FOUND: {why}")),
            Found::Tagged(there, slot) => (5, format!("{there:#x}  by slot {slot} and its texts")),
        };
        sums[at] += 1;
        let moved = if (at < 3 || at == 5) && text.starts_with(&format!("{address:#x} ")) {
            " (not moved)"
        } else {
            ""
        };
        let _ = writeln!(told, "{address:#x} -> {text}{moved}  | {}", all[address].join(", "));
    }
    let [bytes, through, beside, twin, lost, tagged] = sums;
    let extra = if tagged == 0 { String::new() } else { format!("{tagged} by slot and texts, ") };
    let _ = writeln!(
        told,
        "{} addresses: {bytes} by their bytes, {through} through the code that takes them, {beside} as far inside \
         the twin of their function, {twin} only the function, \
         {extra}{lost} NOT FOUND",
        found.len()
    );
    Ok(told + &carried(theirs, names, &found.into_iter().collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(padding: usize, tag: &[u8]) -> (Exe, classes::Table) {
        let mut bytes = vec![0xCC; padding];
        // lea r8,[rcx+10h]; lea rdx,[rip+17]; ret; 16 padding bytes from of_code
        bytes.extend([0x4C, 0x8D, 0x41, 0x10, 0x48, 0x8D, 0x15, 17, 0, 0, 0, 0xC3]);
        let mut exe = Exe::of_code(&bytes);
        let start = exe.sections[0].start + padding as u64;
        let address = exe.end + tag.len() as u64;
        exe.sections.push(crate::exe::Section {
            name: ".data".into(),
            start: exe.end,
            size: tag.len() + 8,
            offset: exe.data.len(),
            is_code: false,
            is_writable: false,
        });
        exe.data.extend(tag);
        exe.data.extend(start.to_le_bytes());
        exe.end = address + 8;
        (exe, classes::Table { address, named: vec![], slots: vec![start] })
    }

    #[test]
    fn slot_requires_a_unique_matching_text_and_whole_function_in_both_files() {
        let (old, a) = fixture(2, b"FieldName\0");
        let (mut new, b) = fixture(16, b"FieldName\0");
        let duplicate = |t: &classes::Table| classes::Table {
            address: t.address + 8,
            named: vec![],
            slots: t.slots.clone(),
        };
        let at = (a.address, a.slots[0]);
        let expected = (b.address, b.slots[0], 0);
        let (other_a, other_b) = (duplicate(&a), duplicate(&b));
        let left = [a, other_a];
        let right = [b, other_b];
        let check = |exe: &Exe, m, n| tagged_slot(&old, exe, [&left[..m], &right[..n]], at.0, at.1);
        assert_eq!(check(&new, 1, 1), Some(expected));
        assert_eq!(check(&new, 2, 1), None);
        assert_eq!(check(&new, 1, 2), None);
        let offset = new.sections[1].offset;
        new.data[offset] = b'X';
        assert_eq!(check(&new, 1, 1), None);
        new.data[offset] = b'F';
        new.data[16 + 3] = 0x20;
        assert_eq!(check(&new, 1, 1), None);
    }

    #[test]
    fn rebase_never_promotes_a_conflicting_source_name() {
        let (exe, table) = fixture(2, b"FieldName\0");
        let (at, proof) = (table.address, table.slots[0]);
        let header = crate::given_names::COLUMNS.join("\t");
        let row = format!("0x{at:x}\tC\tfield\t0x10\tName\tours\t0x{proof:x}\towner\tproof");
        let alias = row.replace("Name", "Alias");
        let names = Fields::read(&format!("{header}\n{row}\n{alias}"), &exe);
        let found = HashMap::from([(at, Found::Bytes(at)), (proof, Found::Bytes(proof))]);
        let report = carried(&exe, &names, &found);
        assert!(report.contains("source FIELDS.tsv line 3 is NOT TAKEN: {C.~Alias}"));
        assert!(report.contains("NOT FOUND AGAIN: ambiguous source line 2"));
        assert!(!report.contains(&row));
        let bad = Fields::read("invalid", &exe);
        assert!(carried(&exe, &bad, &found).contains("line 1 is NOT TAKEN"));
    }

    #[test]
    fn different_old_tables_cannot_claim_the_same_new_table() {
        let (mut exe, table) = fixture(2, b"FieldName\0");
        let (at, proof) = (table.address, table.slots[0]);
        let other = exe.end;
        exe.sections[1].size += 8;
        exe.end += 8;
        exe.data.extend(proof.to_le_bytes());
        let header = crate::given_names::COLUMNS.join("\t");
        let row = |t| format!("0x{t:x}\tC\tfield\t0x10\tName\tours\t0x{proof:x}\towner\tproof");
        let names = Fields::read(&format!("{header}\n{}\n{}", row(at), row(other)), &exe);
        let found = HashMap::from([
            (at, Found::Bytes(at)),
            (other, Found::Bytes(at)),
            (proof, Found::Bytes(proof)),
        ]);
        let report = carried(&exe, &names, &found);
        assert_eq!(report.matches("conflicting sources").count(), 2);
        assert!(report.ends_with("2 lines, 2 of them not found again\n"));
    }

    /// The same exe as the new one: nothing moves, and nothing is found somewhere else.
    #[test]
    #[ignore = "needs the exe: ANNO_EXE"]
    fn an_exe_is_where_it_was() {
        let exe = Exe::open(std::env::var("ANNO_EXE").unwrap().as_ref()).unwrap();
        let rust = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let names = rust.parent().unwrap().join("docs/anno1800/engine/names/FIELDS.tsv");
        let names = Fields::open(&names, &exe).unwrap();
        assert!(names.wrong.is_empty() && !names.rows.is_empty(), "{:?}", names.wrong);
        let own = told(&exe, &exe, rust, "117", &names).unwrap();
        assert!(own.ends_with(&format!("{} lines, 0 of them not found again\n", names.rows.len())));
        let own = own.split("\nthe lines of FIELDS.tsv").next().unwrap();
        let last = own.lines().last().unwrap();
        println!("REBASE {last}");
        own.lines().filter(|own| own.contains("NOT ")).take(40).for_each(|own| println!("  {own}"));
        for line in own.lines().filter(|own| {
            own.contains("  by its bytes") || own.contains("through") || own.contains("  by slot ")
        }) {
            if line != last {
                assert!(line.contains("(not moved)"), "{line}");
            }
        }
    }
}
