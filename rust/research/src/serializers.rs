//! Whole readers of game files: a function that takes the names of tags and hands each to a
//! reader of one value, and the functions it calls that do the same (the classes inside).
//! Calls through a table of functions are not followed: their target is not in the code.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;

use crate::exe::{Exe, number};
use crate::records::{self, Records};
use crate::tags::{self, Reader};

const LONGEST: usize = 64; // letters of a tag at most

/// The tag that stands at *address*: a whole string of printable letters without a space.
fn name_at(exe: &Exe, address: u64) -> Option<&str> {
    let at = exe.offset(address)?;
    let text = exe.data.get(at..(at + LONGEST + 1).min(exe.data.len()))?;
    let text = &text[..text.iter().position(|&byte| byte == 0)?];
    let is_tag = at > 0
        && exe.data[at - 1] == 0
        && text.iter().all(u8::is_ascii_graphic)
        && !matches!(text.first(), None | Some(b'%' | b'\\'));
    std::str::from_utf8(text).ok().filter(|_| is_tag)
}

enum Event {
    Tag { site: u64, name: String, reader: Option<Reader> },
    Call(u64),
}

/// The tags and calls of the function at *start*, in the order of the code.
fn events(exe: &Exe, start: u64) -> Vec<Event> {
    let mut found = Vec::new();
    for (low, high) in exe.whole_function(start) {
        let Some(begin) = exe.offset(low) else { continue };
        let end = (begin + (high - low) as usize).min(exe.data.len());
        let mut at = begin;
        while at < end {
            let address = low + (at - begin) as u64;
            if let Some(name) = tags::taken(exe, at, address).and_then(|name| name_at(exe, name)) {
                let reader = tags::reader_of(exe, address);
                found.push(Event::Tag { site: address, name: name.into(), reader });
                at += 7;
                continue;
            }
            if let Some(target) = call(exe, at, address, start) {
                found.push(Event::Call(target));
            }
            at += 1;
        }
    }
    found
}

/// The same as Anno 117 does it (see `records`). Names that no record hands over are told too,
/// without a reader.
fn events_117(exe: &Exe, records: &Records, start: u64) -> Vec<Event> {
    let mut read = HashSet::new();
    let mut found: Vec<(u64, Event)> = Vec::new();
    for event in records.events(start) {
        match event {
            records::Event::Tag(one) => {
                read.insert(one.name_at);
                let reader = Some(Reader { call: one.reader, field: one.field });
                found.push((one.address, Event::Tag { site: one.address, name: one.name, reader }));
            }
            records::Event::Call(address, target) => {
                let target = exe.jump(target).unwrap_or(target);
                if target != start && exe.in_code(target) && exe.owner(target) == target {
                    found.push((address, Event::Call(target)));
                }
            }
        }
    }
    for (low, high) in exe.whole_function(start) {
        let Some(begin) = exe.offset(low) else { continue };
        for address in low..high {
            let taken = tags::taken(exe, begin + (address - low) as usize, address);
            let Some(taken) = taken.filter(|one| !read.contains(one)) else { continue };
            if let Some(name) = name_at(exe, taken) {
                found
                    .push((address, Event::Tag { site: address, name: name.into(), reader: None }));
            }
        }
    }
    found.sort_by_key(|(address, _)| *address);
    found.into_iter().map(|(_, event)| event).collect()
}

/// The function that is called at *at*, or jumped to as the last thing the one at *start* does.
fn call(exe: &Exe, at: usize, address: u64, start: u64) -> Option<u64> {
    let [0xE8 | 0xE9, there @ ..] = number::<5>(&exe.data, at)? else { return None };
    let there = i64::from(i32::from_le_bytes(there));
    let target = (address + 5).wrapping_add_signed(there);
    // A byte that only looks like a call hardly ever leads to the start of a function.
    if target == start || !exe.in_code(target) || exe.owner(target) != target {
        return None;
    }
    Some(exe.jump(target).filter(|&behind| exe.owner(behind) == behind).unwrap_or(target))
}

/// The whole tree of classes below the reader at *root*, a line for each tag.
pub struct Schema<'a> {
    exe: &'a Exe,
    /// Only of Anno 117.
    records: Option<Records<'a>>,
    seen: HashSet<u64>,
    readers: HashSet<u64>,
    pub lines: Vec<String>,
    pub tags: usize,
}

impl<'a> Schema<'a> {
    /// *is_117*: each game hands a tag to its reader in its own way.
    pub fn of(exe: &'a Exe, root: u64, depth: usize, is_117: bool) -> Self {
        let (seen, readers) = (HashSet::new(), HashSet::new());
        let records = is_117.then(|| Records::new(exe));
        let mut schema = Self { exe, records, seen, readers, lines: Vec::new(), tags: 0 };
        schema.class(root, depth, 0);
        schema
    }

    fn events(&self, function: u64) -> Vec<Event> {
        match &self.records {
            Some(records) => events_117(self.exe, records, function),
            None => events(self.exe, function),
        }
    }

    pub fn classes(&self) -> usize {
        self.seen.len()
    }

    fn line(&mut self, indent: usize, text: &str) {
        self.lines.push(format!("{}{text}", "  ".repeat(indent)));
    }

    fn class(&mut self, function: u64, depth: usize, indent: usize) {
        if !self.seen.insert(function) {
            self.line(indent, &format!("class {function:#x}\tsee above"));
            return;
        }
        let events = self.events(function);
        let count = tag_count(&events);
        self.line(indent, &format!("class {function:#x}\t{count} tag(s)"));
        self.tags += count;
        self.readers.extend(events.iter().filter_map(|event| match event {
            Event::Tag { reader: Some(reader), .. } => reader.call,
            _ => None,
        }));
        for event in &events {
            match event {
                Event::Tag { site, name, reader } => {
                    self.tag(*site, name, reader.as_ref(), indent + 1);
                }
                Event::Call(target) if !self.readers.contains(target) => {
                    let inside = tag_count(&self.events(*target));
                    if inside > 0 && depth == 0 {
                        let text = format!("class {target:#x}\t{inside} tag(s), deeper (--depth)");
                        self.line(indent + 1, &text);
                    } else if inside > 0 {
                        self.class(*target, depth - 1, indent + 1);
                    }
                }
                Event::Call(_) => {}
            }
        }
    }

    fn tag(&mut self, site: u64, name: &str, reader: Option<&Reader>, indent: usize) {
        let field = reader.and_then(|one| one.field.as_deref());
        let mut text = format!("{name}\t{}\t", field.unwrap_or("-"));
        match reader {
            Some(reader) => {
                let call = reader.call.map_or("-".into(), |call| format!("{call:#x}"));
                let _ = write!(text, "{call}\t{site:#x}");
                let own = reader.call.map_or(0, |call| tag_count(&self.events(call)));
                if own > 0 {
                    let _ = write!(text, "\treader has {own} tag(s) of its own");
                }
            }
            None => {
                let _ = write!(text, "-\t{site:#x}");
            }
        }
        self.line(indent, &text);
    }
}

fn tag_count(events: &[Event]) -> usize {
    events.iter().filter(|event| matches!(event, Event::Tag { .. })).count()
}

/// A name that a function takes, the reader that it hands it to and the field for its value.
pub struct Took {
    pub function: u64,
    /// Where it takes the name.
    pub at: u64,
    pub name: String,
    pub call: Option<u64>,
    pub field: Option<String>,
}

pub fn took(exe: &Exe, functions: &BTreeSet<u64>, is_117: bool) -> Vec<Took> {
    let records = is_117.then(|| Records::new(exe));
    let of = |&function: &u64| {
        let own = match &records {
            Some(records) => events_117(exe, records, function),
            None => events(exe, function),
        };
        own.into_iter().filter_map(move |own| match own {
            Event::Tag { site, name, reader } => {
                let (call, field) = reader.map_or((None, None), |own| (own.call, own.field));
                Some(Took { function, at: site, name, call, field })
            }
            Event::Call(_) => None,
        })
    };
    functions.iter().flat_map(of).collect()
}

/// The tags of tables as `census` writes them: each with the kinds of files it is in.
pub type Shipped = BTreeMap<String, BTreeSet<String>>;

pub fn shipped(tables: &[String]) -> Result<Shipped, String> {
    let mut found = Shipped::new();
    for table in tables {
        let text = std::fs::read(table).map_err(|error| format!("{table}: {error}"))?;
        for line in String::from_utf8_lossy(&text).lines().skip(1) {
            let mut cells = line.split('\t');
            let Some(tag) = cells.next().filter(|tag| !tag.is_empty()) else { continue };
            let kinds = cells.nth(2).unwrap_or("").split(',').filter(|kind| !kind.is_empty());
            found.entry(tag.into()).or_default().extend(kinds.map(String::from));
        }
    }
    Ok(found)
}

/// A function that takes shipped tags.
#[derive(Default)]
pub struct Serializer {
    pub reads: usize,
    pub tags: BTreeSet<String>,
    pub inside: BTreeSet<u64>,
    pub parents: usize,
}

/// Every function that takes one of the *shipped* tags, and which of them call each other.
pub fn catalog(exe: &Exe, shipped: &Shipped) -> BTreeMap<u64, Serializer> {
    let tags: Vec<String> = shipped.keys().cloned().collect();
    let names = tags::names(exe, &tags);
    let sites = tags::sites(exe, &names);
    let mut found: BTreeMap<u64, Serializer> = BTreeMap::new();
    for (tag, addresses) in &names {
        for site in addresses.iter().filter_map(|address| sites.get(address)).flatten() {
            let one = found.entry(exe.owner(site.address)).or_default();
            one.reads += 1;
            one.tags.insert(tag.clone());
        }
    }
    let calls: Vec<(u64, BTreeSet<u64>)> = found
        .keys()
        .map(|&function| {
            let inside = events(exe, function).into_iter().filter_map(|event| match event {
                Event::Call(target) if found.contains_key(&target) => Some(target),
                _ => None,
            });
            (function, inside.collect())
        })
        .collect();
    for (function, inside) in calls {
        for one in &inside {
            if let Some(child) = found.get_mut(one) {
                child.parents += 1;
            }
        }
        if let Some(parent) = found.get_mut(&function) {
            parent.inside = inside;
        }
    }
    found
}

/// The function at *root* and all below it.
pub fn tree(all: &BTreeMap<u64, Serializer>, root: u64) -> BTreeSet<u64> {
    let (mut seen, mut next) = (BTreeSet::new(), vec![root]);
    while let Some(function) = next.pop() {
        if seen.insert(function) {
            next.extend(all.get(&function).iter().flat_map(|one| &one.inside));
        }
    }
    seen
}

/// Pointers to names that stand together in the data, and the functions that take their place.
pub struct Table {
    pub entries: Vec<(u64, String)>,
    pub readers: Vec<(u64, usize)>,
}

const NEIGHBOUR: u64 = 16; // bytes from one name's pointer to the next at most: {name, value}
const START: u64 = 32; // code can name a table by what stands this far before its first name

/// The tables that hold those *shipped* names which no code takes by itself, and how many
/// names those are.
pub fn tables(exe: &Exe, shipped: &Shipped) -> (Vec<Table>, usize) {
    let tags: Vec<String> = shipped.keys().cloned().collect();
    let names = tags::names(exe, &tags);
    let sites = tags::sites(exe, &names);
    let mut wanted: HashMap<u64, &str> = HashMap::new();
    for (tag, addresses) in &names {
        if !addresses.iter().any(|address| sites.contains_key(address)) {
            wanted.extend(addresses.iter().map(|&address| (address, tag.as_str())));
        }
    }
    let pointers = exe.search(false, |range, section| {
        range
            .filter(|at| (at - section.offset).is_multiple_of(8))
            .filter_map(|at| {
                let tag = wanted.get(&number(&exe.data, at).map(u64::from_le_bytes)?)?;
                Some((section.start + (at - section.offset) as u64, tag.to_string()))
            })
            .collect()
    });
    let mut tables: Vec<Table> = Vec::new();
    for (place, tag) in pointers {
        match tables.last_mut().filter(|table| {
            table.entries.last().is_some_and(|last| (last.0..=last.0 + NEIGHBOUR).contains(&place))
        }) {
            Some(table) => table.entries.push((place, tag)),
            None => tables.push(Table { entries: vec![(place, tag)], readers: Vec::new() }),
        }
    }
    let around = |table: &Table| {
        let (first, last) = (table.entries[0].0, table.entries[table.entries.len() - 1].0);
        (first - START..last + NEIGHBOUR).step_by(8)
    };
    let places: HashSet<u64> = tables.iter().flat_map(around).collect();
    let mut taken: HashMap<u64, Vec<u64>> = HashMap::new();
    for (place, site) in tags::leas(exe, |place| places.contains(&place)) {
        taken.entry(place).or_default().push(exe.owner(site));
    }
    for table in &mut tables {
        let mut readers: BTreeMap<u64, usize> = BTreeMap::new();
        for reader in around(table).filter_map(|place| taken.get(&place)).flatten() {
            *readers.entry(*reader).or_default() += 1;
        }
        table.readers = readers.into_iter().collect();
        table.readers.sort_by_key(|&(_, times)| std::cmp::Reverse(times));
    }
    (tables, wanted.values().collect::<HashSet<_>>().len())
}
