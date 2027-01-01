//! From a setting to the code that uses it: who asks for a group of values, and what each function does with each field.
//!
//! What a getter gives back is followed as a formula (`lift.rs`) and not by the look of an offset: through registers and
//! the stack, where two ways meet, and into the functions that it is handed to. Where it cannot be followed any further
//! (it is put away in an object, given back to a caller, handed to a function of a table) that is counted and said.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::thread;

use crate::blocks::{End, Read};
use crate::brief;
use crate::calls::Calls;
use crate::exe::Exe;
use crate::formula::{Id, Kind, Node, Place};
use crate::groups::Groups;
use crate::lift::{Event, Target};
use crate::notes::Notes;
use crate::serializers;

const DEEP: usize = 4; // functions inside of each other that it is followed into
const WIDEST: i64 = 0x4000; // bytes of a group of values
const WIDE_READ: i64 = 32; // bytes that one instruction reads at most
const LONGEST: u64 = 60_000; // bytes of a function that is followed
const FIRST: i64 = 0x10; // behind its table of functions and its owner
/// How the files write a list.
const LISTS: [&str; 4] = ["Item", "VectorElement", "InheritedIndex", "InheritanceMapV2"];
const AT_ONCE: usize = 8;
const WIDE: usize = 150; // letters of a line
const GIVEN: [u8; 4] = [1, 2, 8, 9]; // rcx, rdx, r8, r9

/// What is done with a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum What {
    Reads,
    Writes,
    /// Its address is handed to this function.
    Hands(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Use {
    pub field: i64,
    /// How many bytes; 0 where only its address is taken.
    pub size: i64,
    pub function: u64,
    pub at: u64,
    pub what: What,
}

/// Where the whole group goes that it cannot be followed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lost {
    /// Put away in something that lives on.
    Kept,
    /// Given back to whoever called.
    Back,
    /// Handed to a function of a table, or to one that is read from somewhere.
    Table,
    /// On the stack of the call: the fifth argument and those behind it.
    Stack,
    /// Further inside than is followed, or too long a function.
    Deep,
}

impl What {
    pub fn said(self) -> String {
        match self {
            Self::Reads => "reads".into(),
            Self::Writes => "writes".into(),
            Self::Hands(to) => format!("hands its address to {to:#x}"),
        }
    }
}

impl Lost {
    pub fn said(self) -> &'static str {
        match self {
            Self::Kept => "put away in an object",
            Self::Back => "given back to the caller",
            Self::Table => "handed to a function of a table",
            Self::Stack => "handed over on the stack",
            Self::Deep => "handed on further than is followed",
        }
    }
}

#[derive(Default)]
pub struct Found {
    pub uses: BTreeSet<Use>,
    pub lost: BTreeSet<(Lost, u64, u64)>, // what, the function, the place
    /// The functions that were followed.
    pub functions: BTreeSet<u64>,
}

/// What is followed through one function: what a register held at its begin, or what calls at these places gave back.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum From {
    Given(u8),
    Calls(Vec<u64>),
}

struct Way<'a, 'b> {
    read: &'b Read<'a>,
    from: &'b From,
    /// What the function puts away on its own stack, by place.
    away: HashMap<i32, Vec<Id>>,
}

impl<'a, 'b> Way<'a, 'b> {
    fn new(read: &'b Read<'a>, from: &'b From) -> Self {
        let mut away: HashMap<i32, Vec<Id>> = HashMap::new();
        for event in read.blocks.values().flat_map(|own| &own.events) {
            if let Event::Own { to, kind, value, .. } = event
                && kind.size() == 8
            {
                away.entry(*to).or_default().push(*value);
            }
        }
        Self { read, from, away }
    }

    /// How far behind the beginning of the group *id* leads, by each way one can have come. None of them: it is something else.
    fn places(&self, id: Id, seen: &mut HashSet<Id>) -> BTreeSet<i64> {
        if !seen.insert(id) {
            return BTreeSet::new();
        }
        let pool = &self.read.lifter.pool;
        let (own, more) = pool.split(id);
        let found = match pool.node(own) {
            Node::Given(register) if *self.from == From::Given(register) => BTreeSet::from([0]),
            Node::Back(at, 0) if matches!(self.from, From::Calls(all) if all.contains(&at)) => {
                BTreeSet::from([0])
            }
            Node::Kept(inside, _) => self.places(inside, seen),
            Node::Joined(block, place) => self.joined(block, place, seen),
            // Put away on its own stack and taken back: only where nothing else is ever put there.
            Node::Load(address, Kind::Long) => match pool.node(address) {
                Node::Stack(place) => self.taken_back(place, seen),
                _ => BTreeSet::new(),
            },
            _ if own != id => self.places(own, seen),
            _ => BTreeSet::new(),
        };
        found.into_iter().map(|own| own + more).filter(|own| (0..WIDEST).contains(own)).collect()
    }

    fn joined(&self, block: u64, place: Place, seen: &mut HashSet<Id>) -> BTreeSet<i64> {
        let Some(own) = self.read.blocks.get(&block) else { return BTreeSet::new() };
        let held = own.from.iter().filter_map(|from| self.read.held(*from, place));
        held.collect::<Vec<_>>().into_iter().flat_map(|own| self.places(own, seen)).collect()
    }

    fn taken_back(&self, place: i32, seen: &mut HashSet<Id>) -> BTreeSet<i64> {
        let all = self.away.get(&place).map_or(&[][..], |own| own);
        let all: Vec<BTreeSet<i64>> = all.iter().map(|own| self.places(*own, seen)).collect();
        if all.iter().any(BTreeSet::is_empty) {
            return BTreeSet::new();
        }
        all.into_iter().flatten().collect()
    }

    fn of(&self, id: Id) -> BTreeSet<i64> {
        self.places(id, &mut HashSet::new())
    }
}

/// What one goes along with while following: where one was, and what was found.
struct Trail<'a> {
    exe: &'a Exe,
    /// Small functions whose calls stay calls.
    apart: &'a [u64],
    seen: HashSet<(u64, From, i64)>,
    found: Found,
}

/// Follows what begins *from* in *function*; *base*: how far behind the beginning of the group that is.
fn follow(trail: &mut Trail, function: u64, from: &From, base: i64, deep: usize) {
    let (exe, apart) = (trail.exe, trail.apart);
    if !trail.seen.insert((function, from.clone(), base)) {
        return;
    }
    let size: u64 = exe.whole_function(function).iter().map(|own| own.1 - own.0).sum();
    if deep == 0 || size > LONGEST {
        trail.found.lost.insert((Lost::Deep, function, function));
        return;
    }
    trail.found.functions.insert(function);
    let read = Read::with(exe, function, apart);
    let way = Way::new(&read, from);
    let pool = &read.lifter.pool;
    // What is read: every formula of something in memory whose address leads into the group.
    for (id, at) in &read.lifter.read_by {
        let Node::Load(address, kind) = pool.node(*id) else { continue };
        for field in way.of(address) {
            let at = at.unwrap_or(function);
            let field = base + field;
            trail.found.uses.insert(Use {
                field,
                size: kind.size(),
                function,
                at,
                what: What::Reads,
            });
        }
    }
    let mut next = Vec::new();
    for event in read.blocks.values().flat_map(|own| &own.events) {
        match event {
            Event::Store { at, to, kind, value } => {
                for field in way.of(*to) {
                    let (field, size) = (base + field, kind.size());
                    trail.found.uses.insert(Use {
                        field,
                        size,
                        function,
                        at: *at,
                        what: What::Writes,
                    });
                }
                if kind.size() == 8 && !way.of(*value).is_empty() {
                    trail.found.lost.insert((Lost::Kept, function, *at));
                }
            }
            Event::Call { at, target, given, more, .. } => {
                for (index, id) in given[..4].iter().enumerate() {
                    for field in way.of(*id) {
                        match target {
                            Target::Known(own) => {
                                let own = exe.jump(*own).unwrap_or(*own);
                                next.push((own, GIVEN[index], base + field, *at));
                            }
                            Target::Read(_) => {
                                trail.found.lost.insert((Lost::Table, function, *at));
                            }
                        }
                    }
                }
                if more.iter().any(|own| !way.of(*own).is_empty()) {
                    trail.found.lost.insert((Lost::Stack, function, *at));
                }
            }
            _ => {}
        }
    }
    for block in read.blocks.values() {
        if let End::Back { at, plain, .. } = &block.end
            && !way.of(*plain).is_empty()
        {
            trail.found.lost.insert((Lost::Back, function, *at));
        }
    }
    drop(read);
    for (own, register, field, at) in next {
        follow(trail, own, &From::Given(register), field, deep - 1);
        // A field that is handed over by its address counts as used here too.
        if field > 0 {
            trail.found.uses.insert(Use { field, size: 0, function, at, what: What::Hands(own) });
        }
    }
}

/// What is done with the group that the *getters* give out, by the functions that call them.
pub fn of(exe: &Exe, calls: &Calls, getters: &[u64]) -> Found {
    let mut sites: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    for getter in getters {
        for site in calls.sites(*getter) {
            sites.entry(exe.owner(site)).or_default().push(site);
        }
    }
    let sites: Vec<(u64, Vec<u64>)> = sites.into_iter().collect();
    let some = |part: &[(u64, Vec<u64>)]| {
        let (seen, found) = (HashSet::new(), Found::default());
        let mut trail = Trail { exe, apart: getters, seen, found };
        for (function, own) in part {
            let mut own = own.clone();
            own.sort_unstable();
            follow(&mut trail, *function, &From::Calls(own), 0, DEEP);
        }
        trail.found
    };
    // The map asks for many groups at once: only what has very many callers is worth being shared out.
    let share = if sites.len() > MANY { sites.len().div_ceil(AT_ONCE) } else { MANY };
    let some = &some;
    let mut found = Found::default();
    thread::scope(|scope| {
        let parts: Vec<_> =
            sites.chunks(share).map(|part| scope.spawn(move || some(part))).collect();
        for own in parts.into_iter().filter_map(|own| own.join().ok()) {
            found.uses.extend(own.uses);
            found.lost.extend(own.lost);
            found.functions.extend(own.functions);
        }
    });
    // Eight bytes that are taken apart later stand as two of four too: what one instruction reads is told once.
    let all: Vec<Use> = found.uses.iter().copied().collect();
    found.uses.retain(|own| {
        let is_in = |more: &Use| {
            more.size > own.size
                && (more.function, more.at, more.what) == (own.function, own.at, own.what)
                && more.field <= own.field
                && own.field + own.size <= more.field + more.size
        };
        // They stand in order of their fields: none begins more than the widest read before it.
        let first = all.partition_point(|one| one.field + WIDE_READ <= own.field);
        !all[first..].iter().take_while(|one| one.field <= own.field).any(is_in)
    });
    found
}

impl Found {
    /// Who uses what lies from *field* on, so many bytes of it.
    pub fn at(&self, field: i64, size: i64) -> Vec<Use> {
        let is_in = |own: &&Use| own.field < field + size && field < own.field + own.size.max(1);
        self.uses.iter().filter(is_in).copied().collect()
    }
}

/// The fields that a *reader* of a group fills, each with the place in its code: by its own hand, as the number of a
/// name that it took over the stack first, or by the address that it hands to a smaller reader.
fn written(exe: &Exe, reader: u64) -> Vec<(u64, i64)> {
    let read = Read::new(exe, reader);
    let way = Way::new(&read, &From::Given(1));
    let mut found = Vec::new();
    for event in read.blocks.values().flat_map(|own| &own.events) {
        let (at, to) = match event {
            Event::Store { at, to, .. } => (at, to),
            // The small readers get the place for the value as their third argument.
            Event::Call { at, given, .. } => (at, &given[2]),
            _ => continue,
        };
        found.extend(way.of(*to).into_iter().filter(|own| *own >= FIRST).map(|own| (*at, own)));
    }
    found.sort_unstable();
    found
}

/// The tags that a *reader* of a group takes, by the field that each goes into, and those whose field cannot be seen.
pub fn names(exe: &Exe, reader: u64) -> (BTreeMap<i64, Vec<String>>, Vec<String>) {
    let mut names: BTreeMap<i64, Vec<String>> = BTreeMap::new();
    let mut without = Vec::new();
    let took = serializers::took(exe, &BTreeSet::from([reader]), false);
    let written = written(exe, reader);
    for (index, own) in took.iter().enumerate().filter(|own| !own.1.name.starts_with('[')) {
        // The first field that is filled before the next name is taken.
        let next = took[index + 1..].iter().find(|own| !own.name.starts_with('['));
        let until = next.map_or(u64::MAX, |own| own.at);
        let later = written.iter().find(|one| (own.at..until).contains(&one.0)).map(|own| own.1);
        match later {
            Some(field) => names.entry(field).or_default().push(own.name.clone()),
            None => without.push(own.name.clone()),
        }
    }
    // What only says how a list goes together is no setting; a name that is taken twice has its field once.
    let has = |own: &String| names.values().flatten().any(|one| one == own);
    without.retain(|own| {
        !has(own) && !LISTS.contains(&&**own) && !own.starts_with(|own: char| own.is_ascii_digit())
    });
    without.sort();
    without.dedup();
    (names, without)
}

const MANY: usize = 100; // functions that one goes through alone
const BRIEF: usize = 6; // uses in a short answer
const SHOWN: usize = 12; // functions of a field, when all fields are told

/// The line of a function's short form at a place, and what it says there.
/// By function and place the line of the short form in which that instruction's value is used.
pub fn lines(exe: &Exe, all: &BTreeSet<(u64, u64)>) -> HashMap<(u64, u64), String> {
    let mut by: BTreeMap<u64, BTreeSet<u64>> = BTreeMap::new();
    all.iter().for_each(|own| {
        by.entry(own.0).or_default().insert(own.1);
    });
    let functions: Vec<_> = by.into_iter().collect();
    let one = |(function, places): &(u64, BTreeSet<u64>)| {
        let told = brief::lines(exe, *function);
        let lines: Vec<(u64, &str)> = told
            .lines()
            .filter_map(|own| {
                let (at, rest) = own.strip_prefix("0x")?.split_once("  ")?;
                Some((u64::from_str_radix(at, 16).ok()?, rest))
            })
            .collect();
        let of = |place: &u64| {
            // What an instruction reads stands in the formula of the next line that uses it.
            let own = lines.iter().find(|own| own.0 >= *place)?;
            Some(((*function, *place), own.1.to_owned()))
        };
        places.iter().filter_map(of).collect::<Vec<_>>()
    };
    let share = functions.len().div_ceil(AT_ONCE).max(1);
    thread::scope(|scope| {
        let parts: Vec<_> = functions
            .chunks(share)
            .map(|part| scope.spawn(move || part.iter().flat_map(one).collect::<Vec<_>>()))
            .collect();
        parts.into_iter().flat_map(|own| own.join().unwrap_or_default()).collect()
    })
}

/// In how many functions something is used. None seen is not the same as not used.
pub fn how_many(count: usize) -> String {
    match count {
        0 => "read, then used nowhere this way sees".into(),
        1 => "used in one function".into(),
        _ => format!("used in {count} functions"),
    }
}

pub fn cut(line: &str) -> String {
    match line.char_indices().nth(WIDE) {
        Some((at, _)) => format!("{} ...", &line[..at]),
        None => line.to_owned(),
    }
}

/// `Walking` or `Walking/LeaningMaxAngle` of Anno 1800: who uses it and how.
pub fn told(exe: &Exe, wanted: &str, notes: &Notes, is_brief: bool) -> Result<String, String> {
    let (name, tag) = match wanted.split_once('/') {
        Some((name, rest)) => (name, Some(rest.rsplit('/').next().unwrap_or(rest))),
        None => (wanted, None),
    };
    let calls = Calls::of(exe);
    let groups = Groups::of(exe, name)?;
    let number = groups.number(name).ok_or_else(|| format!("{name}: has no number"))?;
    let class = groups.classes(exe, &calls).and_then(|own| own.1.get(number).copied()?);
    let (getters, inside) = groups.getters(exe, &calls, number);
    let found = of(exe, &calls, &getters);
    let mut told = format!("{} is group {number} of {}", groups.names[number], groups.names.len());
    let reader = class.and_then(|own| own.reader(exe));
    if let Some(class) = class {
        let table = class.table.map_or("not seen".into(), |own| format!("{own:#x}"));
        let _ = write!(told, "; {} bytes, its table of functions {table}", class.size);
    }
    let _ = writeln!(told, ", read by {}", reader.map_or("?".into(), |own| format!("{own:#x}")));
    let all: Vec<String> = getters.iter().map(|own| format!("{own:#x}")).collect();
    let _ = writeln!(
        told,
        "looked up by {:#x}, given out by {}; {} functions were followed",
        groups.lookup,
        if all.is_empty() { "nothing".into() } else { all.join(", ") },
        found.functions.len()
    );
    if getters.is_empty() && inside.is_empty() {
        let _ = writeln!(
            told,
            "nothing hands its number to the lookup: it is read and kept, and only code that goes through all groups of an \
             asset can use it"
        );
    }
    let (names, without) = reader.map_or_else(Default::default, |own| names(exe, own));
    let fields: BTreeSet<i64> = match tag {
        Some(tag) => {
            let is_it = |own: &&String| own.eq_ignore_ascii_case(tag);
            let own = names.iter().filter(|own| own.1.iter().any(|own| is_it(&own)));
            let own: BTreeSet<i64> = own.map(|own| *own.0).collect();
            if own.is_empty() {
                let _ = writeln!(
                    told,
                    "{tag}: the place it is put into is NOT FOUND{}",
                    if without.iter().any(|own| is_it(&own)) {
                        " (its reader takes it over the stack)"
                    } else {
                        " (its reader does not name it)"
                    }
                );
            }
            own
        }
        None => names.keys().copied().chain(found.uses.iter().map(|own| own.field)).collect(),
    };
    let mut wanted = BTreeSet::new();
    let of_field = |field: i64| -> Vec<Use> {
        let all = found.at(field, 1);
        if tag.is_some() { all } else { all.into_iter().take(SHOWN).collect() }
    };
    fields.iter().for_each(|own| {
        wanted.extend(of_field(*own).iter().map(|own| (own.function, own.at)));
    });
    let lines = if tag.is_some() { lines(exe, &wanted) } else { HashMap::new() };
    for field in fields {
        let name = names.get(&field).map_or("?".into(), |own| own.join(", "));
        let uses = found.at(field, 1);
        let functions: BTreeSet<u64> = uses.iter().map(|own| own.function).collect();
        let _ = writeln!(told, "+{field:#x} {name}: {}", how_many(functions.len()));
        if tag.is_none() {
            let own: Vec<String> =
                functions.iter().take(SHOWN).map(|own| format!("{own:#x}")).collect();
            if !own.is_empty() {
                let more = if functions.len() > SHOWN { " ..." } else { "" };
                let _ = writeln!(told, "    {}{more}", own.join(" "));
            }
            continue;
        }
        // Those first that our notes name.
        let mut uses = uses;
        uses.sort_by_key(|own| notes.of(own.function).is_none());
        let most = if is_brief { BRIEF } else { usize::MAX };
        let more = uses.len().saturating_sub(most);
        for own in uses.into_iter().take(most) {
            let what = own.what.said();
            let line = lines.get(&(own.function, own.at)).map_or("", |own| own);
            let _ = writeln!(told, "  {:#x} in {:#x} {what}: {}", own.at, own.function, cut(line));
        }
        if more > 0 {
            let _ = writeln!(told, "  and {more} more without --brief");
        }
    }
    let mut lost: BTreeMap<Lost, Vec<u64>> = BTreeMap::new();
    found.lost.iter().for_each(|own| lost.entry(own.0).or_default().push(own.2));
    for (why, places) in lost {
        let own: Vec<String> = places.iter().take(SHOWN).map(|own| format!("{own:#x}")).collect();
        let _ =
            writeln!(told, "not followed, {}: {} ({})", why.said(), places.len(), own.join(" "));
    }
    if !inside.is_empty() {
        let own: Vec<String> = inside.iter().map(|own| format!("{own:#x}")).collect();
        let _ = writeln!(
            told,
            "not followed, looked up in the middle of a function: {}",
            own.join(" ")
        );
    }
    if !without.is_empty() && tag.is_none() {
        let _ = writeln!(told, "tags whose place the reader does not show: {}", without.join(", "));
    }
    Ok(told)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A getter at the start, at +20h a function that calls it and reads and hands on what it gave, at +40h what gets
    /// it. Each of them calls the one at +10h, for what calls nothing is read where it is called.
    fn code() -> Vec<u8> {
        let call = |code: &mut Vec<u8>, to: i32| {
            code.push(0xE8);
            code.extend((to - (code.len() as i32 + 4)).to_le_bytes());
        };
        let mut code = vec![0x48, 0x83, 0xEC, 0x28]; // sub rsp,28h
        call(&mut code, 0x10);
        code.extend([0x48, 0x83, 0xC4, 0x28, 0xC3]); // add rsp,28h; ret
        code.resize(0x10, 0xCC);
        code.extend([0x48, 0x8B, 0x41, 8, 0xC3]); // mov rax,[rcx+8]; ret
        code.resize(0x20, 0xCC);
        code.extend([0x48, 0x83, 0xEC, 0x28]);
        call(&mut code, 0);
        code.extend([0xF3, 0x0F, 0x10, 0x40, 0x64]); // movss xmm0,[rax+64h]
        code.extend([0x48, 0x8D, 0x48, 0x10]); // lea rcx,[rax+10h]
        call(&mut code, 0x40);
        code.extend([0x48, 0x83, 0xC4, 0x28, 0xC3]);
        code.resize(0x40, 0xCC);
        code.extend([0x48, 0x83, 0xEC, 0x28]);
        code.extend([0x8B, 0x41, 0x18]); // mov eax,[rcx+18h]
        call(&mut code, 0x10);
        code.extend([0x48, 0x83, 0xC4, 0x28, 0xC3]);
        code
    }

    #[test]
    fn what_a_getter_gives_is_followed_into_what_is_called() {
        let exe = Exe::of_code(&code());
        let start = exe.sections[0].start;
        let found = of(&exe, &Calls::of(&exe), &[start]);
        let reads: Vec<(i64, u64)> = found
            .uses
            .iter()
            .filter(|own| own.what == What::Reads)
            .map(|own| (own.field, own.function - start))
            .collect();
        // The one at +10h is read in its callers: +8 behind what +40h got.
        assert_eq!(reads, [(0x18, 0x40), (0x28, 0x40), (0x64, 0x20)]);
        assert_eq!(found.at(0x64, 4).len(), 1);
        assert!(found.at(0x60, 4).is_empty());
        assert!(found.uses.iter().any(|own| own.what == What::Hands(start + 0x40)));
    }
}
