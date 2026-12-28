//! How heavy a saved Binary Ninja database is: the state in use by the sections of the exe, its
//! heaviest functions with how their analysis ended, and what only older states still hold.
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

use crate::database::{Database, Value, ending, function, length};
use crate::exe::{Exe, Section};

const HEAVY: u64 = 16 << 20; // a function with more text than this is named with its weight
const NAMED: usize = 40; // at most so many of them
const MANY: usize = 1000; // functions whose weight is told together
const LARGEST: usize = 5; // other fields that are named with theirs
const CONTENTS: usize = 2; // of the values of a chunk the one with its bytes
const ANALYSIS: &str = "analysis"; // the field of a function with what analysis found
const GIVEN_UP: &[u8] = br#""skipped":true}"#; // how that field ends when analysis was given up
const ANALYSED: &[u8] = br#""skipped":false}"#;

/// What a group of fields takes: in the file, and as text once unpacked.
#[derive(Clone, Copy, Default)]
struct Weight {
    count: u64,
    packed: u64,
    text: u64,
}

impl Weight {
    fn add(&mut self, packed: u64, text: u64) {
        self.count += 1;
        self.packed += packed;
        self.text += text;
    }

    fn told(&self) -> String {
        format!("{} in the file, {} as text", size(self.packed), size(self.text))
    }
}

/// A function of the state: what its fields weigh as text, and the chunk that ends its analysis.
#[derive(Clone, Copy, Default)]
struct Function {
    text: u64,
    last: Option<i64>,
}

/// How the analysis of a function ended.
#[derive(Clone, Copy, PartialEq)]
enum End {
    GivenUp,
    Analysed,
    Unknown,
}

/// A count of bytes as Windows shows it.
fn size(bytes: u64) -> String {
    let own = bytes as f64;
    match bytes {
        0x4000_0000.. => format!("{:.2} GB", own / f64::from(1 << 30)),
        0x10_0000.. => format!("{:.1} MB", own / f64::from(1 << 20)),
        _ => format!("{:.0} KB", own / 1024.0),
    }
}

/// A count with its thousands apart.
fn grouped(count: u64) -> String {
    let digits = count.to_string();
    let mut all = String::new();
    for (at, one) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            all.push(',');
        }
        all.push(one);
    }
    all
}

fn holds(section: &Section, address: u64) -> bool {
    address.wrapping_sub(section.start) < section.size as u64
}

/// How the analysis ended whose text ends in this chunk.
fn ended(database: &mut Database, chunk: i64) -> End {
    let row = database.row_of("snapshot_field_chunks", chunk).ok();
    let bytes = row.as_ref().and_then(|own| own.get(CONTENTS)).and_then(Value::bytes);
    match bytes.and_then(|own| ending(own, GIVEN_UP.len().max(ANALYSED.len()))) {
        Some(own) if own.ends_with(GIVEN_UP) => End::GivenUp,
        Some(own) if own.ends_with(ANALYSED) => End::Analysed,
        _ => End::Unknown,
    }
}

/// What the database at *from* holds, by the sections of *exe*.
pub fn told(exe: &Exe, from: &Path) -> Result<String, String> {
    let mut database = Database::open(from)?;
    let state = database.state()?;
    let mut states = 0;
    database.heads_back("snapshot", |_, _, _| {
        states += 1;
        true
    })?;
    // What each chunk takes in the file, and how long the text is that it holds.
    let mut chunks: HashMap<i64, (u64, u64)> = HashMap::new();
    database.heads_back("snapshot_field_chunks", |number, columns, bytes| {
        if let Some(own) = columns.get(CONTENTS) {
            let text = bytes.get(own.start..).and_then(length).map_or(0, |own| own.0);
            chunks.insert(number, (own.size as u64, text as u64));
        }
        true
    })?;
    // The chunks of each text, with the place of each in the whole text.
    let mut places: HashMap<Vec<u8>, Vec<(i64, i64)>> = HashMap::new();
    database.rows_back("snapshot_fields", |_, row| {
        if let [Value::Bytes(hash), Value::Whole(chunk), Value::Whole(at)] = &row[..] {
            places.entry(hash.clone()).or_default().push((*at, *chunk));
        }
        true
    })?;
    let mut used = HashSet::new();
    let mut sections = vec![Weight::default(); exe.sections.len()];
    let (mut outside, mut other, mut all) = <(Weight, Weight, Weight)>::default();
    let mut functions: HashMap<u64, Function> = HashMap::new();
    let mut others = Vec::new();
    let mut lost = 0u64;
    database.state_fields(state.data, |name, hash| {
        let Some(pieces) = places.get(hash) else {
            lost += 1;
            return;
        };
        let (mut packed, mut text) = (0, 0);
        for own in pieces.iter().filter_map(|own| Some((own.1, chunks.get(&own.1)?))) {
            text += own.1.1;
            // A text that several fields share lies in the file once.
            packed += if used.insert(own.0) { own.1.0 } else { 0 };
        }
        all.add(packed, text);
        let Some((place, field)) = function(name) else {
            other.add(packed, text);
            others.push((text, String::from_utf8_lossy(name).into_owned()));
            return;
        };
        let address = exe.base + place;
        let own = functions.entry(address).or_default();
        own.text += text;
        if field == ANALYSIS {
            own.last = pieces.iter().max().map(|own| own.1);
        }
        match exe.sections.iter().position(|one| holds(one, address)) {
            Some(one) => sections[one].add(packed, text),
            None => outside.add(packed, text),
        }
    })?;
    let mut told = format!(
        "{}: {states} saved states; in use is number {} ({})\n",
        from.display(),
        state.number,
        state.name
    );
    let _ = writeln!(told, "its {} fields take {}", grouped(all.count), all.told());
    for (one, weight) in exe.sections.iter().zip(&sections).filter(|own| own.1.count > 0) {
        let count = functions.keys().filter(|own| holds(one, **own)).count() as u64;
        let kind = if one.is_code { "code" } else { "NOT code" };
        let (name, start) = (&one.name, one.start);
        let _ = writeln!(
            told,
            "  {} functions in {name} from {start:#x}, {kind}: {}",
            grouped(count),
            weight.told()
        );
    }
    if outside.count > 0 {
        let fields = grouped(outside.count);
        let _ = writeln!(told, "  {fields} fields of functions in no section: {}", outside.told());
    }
    others.sort_unstable_by(|one, two| two.cmp(one));
    let largest: Vec<String> =
        others.iter().take(LARGEST).map(|own| format!("{} {}", own.1, size(own.0))).collect();
    let _ = writeln!(
        told,
        "  {} other fields: {}; the largest as text: {}",
        grouped(other.count),
        other.told(),
        largest.join(", ")
    );
    let mut heavy: Vec<(u64, u64, Option<i64>)> =
        functions.iter().map(|own| (own.1.text, *own.0, own.1.last)).collect();
    heavy.sort_unstable_by(|one, two| two.cmp(one));
    let many: u64 = heavy.iter().take(MANY).map(|own| own.0).sum();
    let _ = writeln!(told, "the {MANY} heaviest functions together: {} as text", size(many));
    let named = heavy.iter().take_while(|own| own.0 >= HEAVY).count();
    let _ = writeln!(told, "{named} functions have {} of text or more:", size(HEAVY));
    let mut given_up = Weight::default();
    for (at, (text, address, last)) in heavy.iter().take(named).enumerate() {
        let end = last.map_or(End::Unknown, |chunk| ended(&mut database, chunk));
        if end == End::GivenUp {
            given_up.add(0, *text);
        }
        if at >= NAMED {
            continue;
        }
        let within = exe.sections.iter().find(|one| holds(one, *address));
        let name = within.map_or("no section", |one| one.name.as_str());
        let end = match end {
            End::GivenUp => "analysis given up by Binary Ninja",
            End::Analysed => "analysed",
            End::Unknown => "UNKNOWN how its analysis ended",
        };
        let _ = writeln!(told, "  {address:#x}  {:>10}  in {name}, {end}", size(*text));
    }
    if named > NAMED {
        let _ = writeln!(told, "  and {} more", named - NAMED);
    }
    let _ = writeln!(
        told,
        "of these, Binary Ninja gave the analysis of {} up: {} as text",
        given_up.count,
        size(given_up.text)
    );
    let old = chunks.iter().filter(|own| !used.contains(own.0)).map(|own| own.1.0);
    let (count, packed) = old.fold((0u64, 0u64), |all, own| (all.0 + 1, all.1 + own));
    let _ = writeln!(
        told,
        "{} of the {} texts in the file serve only older states: {} in the file",
        grouped(count),
        grouped(chunks.len() as u64),
        size(packed)
    );
    if lost > 0 {
        let _ = writeln!(told, "NOT FOUND: the texts of {} fields", grouped(lost));
    }
    Ok(told)
}

#[cfg(test)]
mod tests {
    use super::{grouped, size};

    #[test]
    fn counts_are_told_as_people_read_them() {
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1000), "1,000");
        assert_eq!(grouped(23_769_207), "23,769,207");
        assert_eq!(size(11_761_070_080), "10.95 GB");
        assert_eq!(size(5 << 20), "5.0 MB");
        assert_eq!(size(2048), "2 KB");
    }
}
