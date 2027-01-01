//! A function in short: what it reads, works out, writes, calls and decides, as formulas. For
//! understanding; what is claimed of a function is proven with its instructions (`code`).
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::blocks::{Block, End, Read};
use crate::exe::Exe;
use crate::formula::{How, Id, Kind, Node, Place, Two};
use crate::lift::{Event, Target};
use crate::math;
use crate::notes::{self, Notes};
use crate::shown;
use crate::uses::{self, Known, Uses};
use crate::worded::{ATOM, Words, given_name, is_name, own_place};

const DEEP: usize = 3; // functions inside of the called one that are asked what they take
const MANY: usize = 60; // called functions that are told of in a line each
const LONGEST: u64 = 30_000; // bytes of a function that is read for that
const LINE: usize = 230; // letters of such a line

pub struct Brief<'a> {
    pub words: Words<'a>,
    notes: Option<&'a Notes>,
    known: Known,
    called: Vec<u64>,
    /// Blocks in which nothing happens, with where one comes out behind them.
    passed: BTreeMap<u64, u64>,
    /// The formulas by the lines that they stand in.
    lines: Vec<Line>,
}

/// A formula of the function: where it is worked out, in which block, and what its line calls it.
#[derive(Clone, Debug)]
pub struct Line {
    pub at: u64,
    pub block: u64,
    pub name: String,
    /// Where it is stored, and as what.
    pub to: Option<(Id, Kind)>,
    pub value: Id,
    pub kind: Kind,
}

/// Which is taken when one comes from *from*, and a line about the names that differ by it.
impl<'a> Brief<'a> {
    fn new(
        exe: &'a Exe,
        start: u64,
        notes: Option<&'a Notes>,
        mut known: Known,
        deep: usize,
    ) -> Self {
        let read = Read::new(exe, start);
        let mut uses = Uses::of(&read, &mut known, deep);
        if notes.is_some() {
            uses.name(&read);
        }
        let mut words = Words::new(exe, read, uses);
        if notes.is_some() {
            words.math = of_math(&words, &mut known, deep);
        }
        let (called, passed, lines) = (Vec::new(), BTreeMap::new(), Vec::new());
        Self { words, notes, known, called, passed, lines }
    }

    fn handed_on(&mut self, from: u64, to: u64) -> Option<String> {
        let found = self.words.uses.handed_on(&self.words.read, from, to);
        let (mut names, mut values) = (Vec::new(), Vec::new());
        for (place, id, value) in found {
            let kind = if matches!(place, Place::Vector(_)) { Kind::Float } else { Kind::Long };
            values.push(self.words.told(value, kind).0);
            names.push(self.words.name(id, 'v'));
        }
        (!names.is_empty()).then(|| format!("{} = {}", names.join(", "), values.join(", ")))
    }

    fn target(&mut self, target: Target) -> String {
        match target {
            Target::Known(own) => format!("{:#x}", self.words.exe.jump(own).unwrap_or(own)),
            Target::Read(own) => {
                let pool = &self.words.read.lifter.pool;
                // [[thing] + slot * 8]
                if let Node::Load(address, Kind::Long) = pool.node(own) {
                    let (table, more) = pool.split(address);
                    let table = if let Node::Kept(own, _) = pool.node(table) { own } else { table };
                    if let Node::Load(thing, Kind::Long) = pool.node(table)
                        && more % 8 == 0
                    {
                        let thing = self.words.inside(thing, Kind::Long, ATOM);
                        return format!("{thing}.vt{}", more / 8);
                    }
                }
                self.words.inside(own, Kind::Long, ATOM)
            }
        }
    }

    /// As `short` has it, for one of its formulas.
    pub fn of(exe: &'a Exe, start: u64) -> Self {
        static NONE: std::sync::OnceLock<Notes> = std::sync::OnceLock::new();
        Self::new(exe, start, Some(NONE.get_or_init(Notes::default)), Known::default(), DEEP)
    }

    /// All its formulas with the names that `short` gives them.
    pub fn formulas(&mut self) -> Vec<Line> {
        self.listed();
        let mut found = std::mem::take(&mut self.lines);
        let blocks: Vec<Block> = self.words.read.blocks.values().cloned().collect();
        for block in &blocks {
            let add = |found: &mut Vec<Line>, at: u64, name: String, value: Id, kind: Kind| {
                found.push(Line { at, block: block.start, name, to: None, value, kind });
            };
            for event in &block.events {
                match event {
                    Event::Store { at, to, kind, value } => {
                        let name = self.words.at_place(*to, *kind);
                        let (to, kind) = (Some((*to, *kind)), value_kind(*kind));
                        let (at, block, value) = (*at, block.start, *value);
                        found.push(Line { at, block, name, to, value, kind });
                    }
                    Event::Own { at, to, kind, value } => {
                        add(&mut found, *at, own_place(*to), *value, value_kind(*kind));
                    }
                    Event::Call { at, .. } if self.words.math.contains_key(at) => {
                        let back = self.words.read.lifter.pool.add(Node::Back(*at, 16));
                        add(&mut found, *at, self.words.back(*at, 16), back, Kind::Float);
                    }
                    Event::Call { at, target, .. } => {
                        let given = self.words.uses.handed.get(at).cloned().unwrap_or_default();
                        let target = self.target(*target);
                        for (number, own) in given.into_iter().enumerate() {
                            let is_float = self.words.read.lifter.pool.is_float(own);
                            let kind = if is_float { Kind::Float } else { Kind::Long };
                            add(
                                &mut found,
                                *at,
                                format!("number {} given to {target}", number + 1),
                                own,
                                kind,
                            );
                        }
                    }
                    Event::Keeps { .. } | Event::Copies { .. } => {}
                }
            }
            match &block.end {
                End::Either { at, when, .. } => {
                    add(&mut found, *at, "jumps if".into(), *when, Kind::Long)
                }
                End::Table { at, by, .. } => {
                    add(&mut found, *at, "chooses by".into(), *by, Kind::Long)
                }
                End::Back { at, plain, vector } => {
                    for own in self.words.uses.result(*plain, *vector) {
                        let (name, kind) = if own == *vector {
                            ("xmm0", Kind::Float)
                        } else {
                            ("rax", Kind::Long)
                        };
                        add(&mut found, *at, format!("gives back in {name}"), own, kind);
                    }
                }
                _ => {}
            }
        }
        found
    }

    /// The line of an event, and those that belong before it.
    fn event(&mut self, event: &Event, told: &mut String) {
        let (at, line) = match event {
            Event::Store { at, to, kind, value } => {
                let to = self.words.at_place(*to, *kind);
                let value = self.narrow(*value, *kind);
                (at, Some(format!("{to} = {}", self.words.told(value, value_kind(*kind)).0)))
            }
            Event::Own { at, to, kind, value } => {
                let is_told = self.words.uses.is_shown(*to, kind.size() as i32)
                    && !uses::is_saved(&self.words.read.lifter.pool, *value);
                let value = self.narrow(*value, *kind);
                let own = |own: &mut Self| own.words.told(value, value_kind(*kind)).0;
                (at, is_told.then(|| format!("{} = {}", own_place(*to), own(self))))
            }
            Event::Keeps { at, what } => (at, self.kept(*what)),
            Event::Copies { at, to, from, many, size, fills } => {
                let words = &mut self.words;
                let (to, from) = (words.told(*to, Kind::Long).0, words.told(*from, Kind::Int).0);
                let many = words.told(*many, Kind::Long).0;
                let what = if *fills { "fill" } else { "copy" };
                (at, Some(format!("{what}({to}, {from}, {many} times {size} bytes)")))
            }
            Event::Call { at, target, given, .. } => (at, Some(self.call(*at, *target, given))),
        };
        self.flush(*at, told);
        if let Some(line) = line {
            let _ = writeln!(told, "{at:#x}  {line}");
        }
        self.keep(*at);
    }

    /// The lines on names that are used from here on.
    fn flush(&mut self, at: u64, told: &mut String) {
        for line in std::mem::take(&mut self.words.before) {
            let _ = writeln!(told, "{at:#x}  {line}");
        }
        self.keep(at);
    }

    /// What got a name in the line at *at*.
    fn keep(&mut self, at: u64) {
        for (name, value, kind) in std::mem::take(&mut self.words.defined) {
            let block = self.words.read.blocks.range(..=at).next_back().map_or(at, |own| *own.0);
            self.lines.push(Line { at, block, name, to: None, value, kind });
        }
    }

    fn kept(&mut self, what: Id) -> Option<String> {
        let Node::Kept(own, _) = self.words.read.lifter.pool.node(what) else { return None };
        if !self.words.uses.ids.contains_key(&what) {
            return None;
        }
        let is_float = self.words.read.lifter.pool.is_float(own);
        let own = self.words.told(own, if is_float { Kind::Float } else { Kind::Long }).0;
        // It is something that has a name already, and that does not change.
        if is_name(&own) {
            self.words.same(what, own);
            return None;
        }
        let name = self.words.name(what, 't');
        let kind = if is_float { Kind::Float } else { Kind::Long };
        self.words.defined.push((name.clone(), what, kind));
        Some(format!("{name} = {own}"))
    }

    /// What goes into so small a place, without what is cut off there anyway.
    fn narrow(&self, value: Id, kind: Kind) -> Id {
        if self.words.uses.repeated.contains(&value) || kind.size() > 8 {
            return value;
        }
        self.words.read.lifter.pool.uncut(value, kind.size() as u8)
    }

    /// Where a jump to *there* comes out.
    fn landing(&self, there: u64) -> u64 {
        self.passed.get(&there).copied().unwrap_or(there)
    }

    /// The blocks in which nothing happens and that hand nothing on, with where one comes out
    /// behind them.
    fn empty(&self, blocks: &[Block]) -> BTreeMap<u64, u64> {
        let mut next: BTreeMap<u64, u64> = BTreeMap::new();
        for block in blocks {
            if let (End::On(there), true) = (&block.end, block.events.is_empty())
                && block.start != self.words.read.start
                && self.words.read.blocks.contains_key(there)
                && self.words.uses.handed_on(&self.words.read, block.start, *there).is_empty()
            {
                next.insert(block.start, *there);
            }
        }
        let landing = |mut at: u64| {
            for _ in 0..=next.len() {
                match next.get(&at) {
                    Some(own) => at = *own,
                    None => return Some(at),
                }
            }
            None // they lead in a ring
        };
        next.keys().filter_map(|own| Some((*own, landing(*own)?))).collect()
    }

    /// The blocks that the end of *block* names in a line, *next* being the one below it.
    fn names(&self, block: &Block, next: Option<u64>) -> Vec<u64> {
        let below = |there: &u64| Some(self.landing(*there)).filter(|own| Some(*own) != next);
        match &block.end {
            End::On(there) => below(there).into_iter().collect(),
            End::Either { there, next: on, .. } => {
                [Some(self.landing(*there)), below(on)].into_iter().flatten().collect()
            }
            End::Table { ways, .. } => ways.iter().map(|own| self.landing(*own)).collect(),
            End::Back { .. } | End::Unknown { .. } | End::Stops => Vec::new(),
        }
    }

    /// *given*: what stood in rcx, rdx, r8, r9, and then in xmm0 to xmm3.
    fn call(&mut self, at: u64, target: Target, given: &[Id; 8]) -> String {
        let handed = self.words.uses.handed.get(&at).cloned().unwrap_or_default();
        if let Some((name, parts)) = self.words.math.get(&at).cloned() {
            let parts: Vec<String> =
                parts.into_iter().map(|own| self.words.told(own, Kind::Float).0).collect();
            let to = self.words.back(at, 16);
            let own = if let Target::Known(own) = target { own } else { at };
            return format!("{to} = {name}({})   ; {own:#x}", parts.join(", "));
        }
        let name = self.target(target);
        let kind = |at: usize, own: Id| match given.get(4 + at) == Some(&own) && given[at] != own {
            true => Kind::Float,
            false => Kind::Long,
        };
        let handed: Vec<String> = handed
            .iter()
            .enumerate()
            .map(|(at, own)| self.words.told(*own, kind(at, *own)).0)
            .collect();
        let mut line = String::new();
        for register in [0, 16] {
            let node = self.words.read.lifter.pool.add(Node::Back(at, register));
            if self.words.uses.ids.contains_key(&node) {
                let _ = write!(line, "{} = ", self.words.back(at, register));
            }
        }
        let _ = write!(line, "{name}({})", handed.join(", "));
        if let Some(own) = self.words.group(at) {
            let _ = write!(line, "{{{own}}}");
        }
        if let Target::Known(own) = target {
            let own = self.words.exe.jump(own).unwrap_or(own);
            if !self.called.contains(&own) {
                self.called.push(own);
                if let Some(notes) = self.notes {
                    if let Some(note) = notes.of(own) {
                        let _ = write!(line, "   ; notes: {note}");
                    } else if let Some(name) = notes::names_itself(self.words.exe, own) {
                        let _ = write!(line, "   ; says {name}");
                    }
                }
            }
        }
        line
    }

    fn listed(&mut self) -> String {
        let all: Vec<Block> = self.words.read.blocks.values().cloned().collect();
        self.passed = self.empty(&all);
        let blocks: Vec<&Block> =
            all.iter().filter(|own| !self.passed.contains_key(&own.start)).collect();
        // Of a comparison of floats in two jumps the first says nothing.
        let mut is_silent = vec![false; blocks.len()];
        for at in 0..blocks.len().saturating_sub(1) {
            let is_second = at > 0 && is_silent[at - 1];
            is_silent[at] = !is_second && self.is_one_comparison(blocks[at], blocks[at + 1]);
        }
        let below = |at: usize| blocks.get(at + 1).map(|own| own.start);
        // Only a block that a line names gets its address above it.
        let mut named: BTreeSet<u64> = BTreeSet::new();
        for (at, block) in blocks.iter().enumerate() {
            if !is_silent[at] {
                named.extend(self.names(block, below(at)));
            }
        }
        let mut told = String::new();
        for (at, block) in blocks.iter().enumerate() {
            if named.contains(&block.start) {
                let _ = writeln!(told, "{:#x}:", block.start);
            }
            block.events.iter().for_each(|event| self.event(event, &mut told));
            if !is_silent[at] {
                self.end(block, below(at), &mut told);
            }
        }
        told
    }

    /// `ucomiss` and two jumps: first whether one is no number, then whether they are the same. The second alone says it:
    /// what is no number is never the same.
    fn is_one_comparison(&self, block: &Block, next: &Block) -> bool {
        let pool = &self.words.read.lifter.pool;
        let (End::Either { when, there, next: on, .. }, true) =
            (&block.end, next.events.is_empty())
        else {
            return false;
        };
        let End::Either { when: second, there: same, next: other, .. } = &next.end else {
            return false;
        };
        let (Node::Floats(How::Less, _, one, two), Node::Floats(how, _, left, right)) =
            (pool.node(*when), pool.node(*second))
        else {
            return false;
        };
        let is_other = match how {
            How::Other => same,
            How::Equal => other,
            _ => return false,
        };
        // What is handed on has to be the same on both ways.
        let uses = &self.words.uses;
        let on_way = |from: &Block| -> Vec<(Id, Id)> {
            let own = uses.handed_on(&self.words.read, from.start, *there);
            own.into_iter().map(|own| (own.1, own.2)).collect()
        };
        *on == next.start
            && next.from == [block.start]
            && (one, two) == (left, right)
            && there == is_other
            && on_way(block) == on_way(next)
    }

    fn end(&mut self, block: &Block, next: Option<u64>, told: &mut String) {
        match &block.end {
            End::On(there) => self.goes(block, *there, next, told),
            End::Either { at, when, there, next: on } => {
                let when = self.words.told(*when, Kind::Long).0;
                let names = self.handed_on(block.start, *there);
                let names = names.map_or(String::new(), |own| format!(" with {own}"));
                self.flush(*at, told);
                let there = self.landing(*there);
                let _ = writeln!(told, "{at:#x}  if {when} goto {there:#x}{names}");
                self.goes(block, *on, next, told);
            }
            End::Table { at, by, ways } => {
                let by = self.words.told(*by, Kind::Long).0;
                self.flush(*at, told);
                let mut own: BTreeMap<u64, Vec<String>> = BTreeMap::new();
                for (number, way) in ways.iter().enumerate() {
                    own.entry(*way).or_default().push(number.to_string());
                }
                let guessed = if self.words.read.guessed.contains(at) {
                    " (how long the table is, is a guess)"
                } else {
                    ""
                };
                let _ = writeln!(told, "{at:#x}  choose by {by}{guessed}:");
                for (way, numbers) in own {
                    let names = self.handed_on(block.start, way);
                    let names = names.map_or(String::new(), |own| format!(" with {own}"));
                    let way = self.landing(way);
                    let _ = writeln!(told, "    {}: goto {way:#x}{names}", numbers.join(" "));
                }
            }
            End::Back { at, plain, vector } => {
                let own = self.words.uses.result(*plain, *vector);
                let part = |size: u8| if size == 1 { "al = " } else { "ax = " };
                let own: Vec<String> = own
                    .into_iter()
                    .map(|id| match (id == *vector, self.words.read.lifter.pool.node(id)) {
                        (true, _) => format!("xmm0 = {}", self.words.told(id, Kind::Float).0),
                        (false, Node::Two(Two::Put(size), ..))
                            if self.words.uses.used(id) <= size =>
                        {
                            format!("{}{}", part(size), self.words.told(id, Kind::whole(size)).0)
                        }
                        (false, _) => self.words.told(id, Kind::Long).0,
                    })
                    .collect();
                self.flush(*at, told);
                let _ = writeln!(told, "{at:#x}  return {}", own.join(", "));
            }
            End::Unknown { at, to } => {
                let to = self.words.told(*to, Kind::Long).0;
                self.flush(*at, told);
                let _ = writeln!(told, "{at:#x}  goto {to}: not followed");
            }
            End::Stops => told.push_str("    stops\n"),
        }
    }

    /// On to another block of the function.
    fn goes(&mut self, block: &Block, there: u64, next: Option<u64>, told: &mut String) {
        if let Some(names) = self.handed_on(block.start, there) {
            for line in std::mem::take(&mut self.words.before) {
                let _ = writeln!(told, "    {line}");
            }
            self.keep(block.start);
            let _ = writeln!(told, "    {names}");
        }
        let there = self.landing(there);
        if next != Some(there) {
            let _ = writeln!(told, "    goto {there:#x}");
        }
    }

    /// What a called function does, in one line.
    fn line(&mut self, target: u64) -> String {
        let exe = self.words.exe;
        let size: u64 = exe.whole_function(target).iter().map(|part| part.1 - part.0).sum();
        if size > LONGEST {
            return format!("{size} bytes");
        }
        let mut inner = Brief::new(exe, target, None, std::mem::take(&mut self.known), 0);
        let own = inner.summary();
        self.known = inner.known;
        own
    }

    fn summary(&mut self) -> String {
        type Places = BTreeMap<String, BTreeSet<(i64, char)>>;
        let mut places: [Places; 2] = Default::default();
        let mut place = |own: &Self, address: Id, kind: Kind, writes: bool| {
            let lifter = &own.words.read.lifter;
            let (base, more) = lifter.pool.split(address);
            let name = match lifter.pool.node(base) {
                Node::Given(own) => given_name(own),
                Node::GivenOn(place) => format!("arg{}", (place - 0x28) / 8 + 5),
                Node::Number(at) if lifter.constant(address, 1).is_none() => format!("{at:#x}"),
                _ => return,
            };
            let is_number = matches!(lifter.pool.node(base), Node::Number(_));
            let more = if is_number { 0 } else { more };
            places[usize::from(writes)].entry(name).or_default().insert((more, kind.letter()));
        };
        let ids: BTreeSet<Id> = self.words.uses.ids.keys().copied().collect();
        for id in ids {
            if let Node::Load(address, kind) = self.words.read.lifter.pool.node(id) {
                place(self, address, kind, false);
                self.words.constant(address, kind);
            }
        }
        let mut calls = 0;
        for block in self.words.read.blocks.values() {
            for event in &block.events {
                match event {
                    Event::Store { to, kind, .. } => place(self, *to, *kind, true),
                    Event::Call { .. } => calls += 1,
                    _ => {}
                }
            }
        }
        let list = |all: &Places| {
            let one = |(name, own): (&String, &BTreeSet<(i64, char)>)| {
                let own: Vec<String> = own.iter().map(|(at, kind)| hex(*at, *kind)).collect();
                match name.starts_with("0x") {
                    true => format!("[{name}]"),
                    false => format!("{name}+{{{}}}", own.join(" ")),
                }
            };
            all.iter().map(one).collect::<Vec<_>>().join(", ")
        };
        let mut told = format!("{} instructions", self.words.read.many);
        let gives = self.words.uses.gives;
        match (gives.plain, gives.float) {
            (true, true) => told += ", gives rax or xmm0",
            (true, false) => told += ", gives rax",
            (false, true) => told += ", gives xmm0",
            _ => {}
        }
        for (what, own) in ["reads", "writes"].into_iter().zip(&places) {
            if !own.is_empty() {
                let _ = write!(told, "; {what} {}", list(own));
            }
        }
        if !self.words.numbers.is_empty() {
            let own: Vec<&str> = self.words.numbers.values().map(String::as_str).take(8).collect();
            let _ = write!(told, "; numbers {}", own.join(" "));
        }
        if calls > 0 {
            let _ = write!(told, "; {calls} calls");
        }
        told
    }
}

/// The calls of the C library's math in a function: what comes back in xmm0 is used, and floats alone go in.
fn of_math(words: &Words, known: &mut Known, deep: usize) -> BTreeMap<u64, (String, Vec<Id>)> {
    let pool = &words.read.lifter.pool;
    let used: BTreeSet<u64> = words
        .uses
        .ids
        .keys()
        .filter_map(|own| if let Node::Back(at, 16) = pool.node(*own) { Some(at) } else { None })
        .collect();
    let mut calls = Vec::new();
    for event in words.read.blocks.values().flat_map(|own| &own.events) {
        if let Event::Call { at, target: Target::Known(to), given, .. } = event {
            let to = words.exe.jump(*to).unwrap_or(*to);
            if used.contains(at) && known.is_of_floats(words.exe, to, deep) {
                calls.push((*at, to, [given[4], given[5]]));
            }
        }
    }
    let wanted: Vec<u64> = calls.iter().map(|own| own.1).collect();
    let names = math::names(&wanted);
    let named = |(at, to, given): (u64, u64, [Id; 2])| {
        let name = names.get(&to)?.clone();
        let many = if matches!(&*name, "atan2" | "fmod" | "pow" | "hypot") { 2 } else { 1 };
        Some((at, (name, given[..many].to_vec())))
    };
    calls.into_iter().filter_map(named).collect()
}

fn hex(at: i64, kind: char) -> String {
    if at < 0 { format!("-{:x}{kind}", -at) } else { format!("{at:x}{kind}") }
}

/// As what a value is shown that goes to such a place.
fn value_kind(kind: Kind) -> Kind {
    if matches!(kind, Kind::Four | Kind::Eight) { Kind::Float } else { kind }
}

fn all(addresses: impl IntoIterator<Item = u64>) -> String {
    addresses.into_iter().map(|own| format!("{own:#x}")).collect::<Vec<_>>().join(" ")
}

/// Only the lines of the function that begins at *start*: without who uses it, which takes a look through the whole exe.
pub fn lines(exe: &Exe, start: u64) -> String {
    Brief::new(exe, start, Some(&Notes::default()), Known::default(), DEEP).listed()
}

/// The function around *address* in short. *notes*: what is known of what it calls. *is_bare*: without the lines on
/// the functions that it calls.
pub fn told(exe: &Exe, address: u64, notes: &Notes, is_bare: bool) -> Result<String, String> {
    if !exe.in_code(address) {
        return Err(format!("{address:#x}: not in the code"));
    }
    let start = exe.owner(address);
    let mut own = Brief::new(exe, start, Some(notes), Known::default(), DEEP);
    let mut told = shown::head(exe, start);
    if let Some(note) = notes.near(start) {
        let _ = writeln!(told, "  notes: {note}");
    }
    if let Some(name) = notes::names_itself(exe, start) {
        let _ = writeln!(told, "  says {name}");
    }
    told += &own.listed();
    if !own.words.numbers.is_empty() {
        let own: Vec<String> =
            own.words.numbers.iter().map(|(at, own)| format!("{own} at {at:#x}")).collect();
        let _ = writeln!(told, "numbers: {}", own.join(", "));
    }
    let read = &own.words.read;
    let lost: Vec<u64> = read
        .blocks
        .values()
        .filter_map(|own| if let End::Unknown { at, .. } = own.end { Some(at) } else { None })
        .collect();
    let lists = [
        ("worked out where they are called", all(read.lifter.inside.iter().copied())),
        ("NOT UNDERSTOOD, look with `code`", all(read.lifter.unread.iter().copied())),
        ("NOT REACHED from its start", all(read.unreached.iter().copied())),
        (
            "NOT FOLLOWED, so what stands behind these jumps can be told wrongly",
            all(lost.iter().copied()),
        ),
    ];
    for (what, own) in lists.iter().filter(|own| !own.1.is_empty()) {
        let _ = writeln!(told, "{what}: {own}");
    }
    if read.is_open {
        told += "NOT SURE: its loops did not come to rest\n";
    }
    if !is_bare && !own.called.is_empty() {
        told += "what it calls:\n";
        for target in own.called.clone().into_iter().take(MANY) {
            let line: String = own.line(target).chars().take(LINE).collect();
            let _ = writeln!(told, "  {target:#x}  {}{line}", crate::known::named(target));
        }
    }
    Ok(told)
}

#[cfg(test)]
mod tests {
    use crate::exe::Exe;
    use crate::notes::Notes;

    /// What the short form says of these bytes of instructions, without its head.
    fn said(code: &[u8]) -> String {
        let exe = Exe::of_code(code);
        let own = super::told(&exe, exe.sections[0].start, &Notes::default(), true).unwrap();
        let lines: Vec<&str> =
            own.lines().filter(|own| own.contains("  ") && !own.starts_with("function")).collect();
        lines
            .iter()
            .map(|own| own.split_once("  ").map_or(*own, |own| own.1).trim())
            .collect::<Vec<_>>()
            .join("; ")
    }

    #[test]
    fn a_division_by_a_number_is_told_as_one() {
        // mov eax, 66666667h; imul ecx; sar edx, 2; mov eax, edx; shr eax, 31; add eax, edx; ret
        let by_ten = [0xB8, 0x67, 0x66, 0x66, 0x66, 0xF7, 0xE9, 0xC1, 0xFA, 0x02, 0x8B, 0xC2];
        let ends = [0xC1, 0xE8, 0x1F, 0x03, 0xC2, 0xC3];
        assert_eq!(said(&[&by_ten[..], &ends].concat()), "return arg1 / 10");
        // ... add edx, eax; lea eax, [rdx+rdx*4]; add eax, eax; sub ecx, eax; mov eax, ecx; ret
        let rest = [
            0xC1, 0xE8, 0x1F, 0x03, 0xD0, 0x8D, 0x04, 0x92, 0x03, 0xC0, 0x2B, 0xC8, 0x8B, 0xC1,
            0xC3,
        ];
        assert_eq!(said(&[&by_ten[..], &rest].concat()), "return arg1 % 10");
        // mov eax, 92492493h; imul ecx; add edx, ecx; sar edx, 2; mov eax, edx; shr eax, 31; add eax, edx; ret
        let by_seven =
            [0xB8, 0x93, 0x24, 0x49, 0x92, 0xF7, 0xE9, 0x03, 0xD1, 0xC1, 0xFA, 0x02, 0x8B, 0xC2];
        assert_eq!(said(&[&by_seven[..], &ends].concat()), "return arg1 / 7");
        // mov eax, ecx; cdq; sub eax, edx; sar eax, 1; ret
        assert_eq!(said(&[0x8B, 0xC1, 0x99, 0x2B, 0xC2, 0xD1, 0xF8, 0xC3]), "return arg1 / 2");
        // mov eax, ecx; cdq; and edx, 3; add eax, edx; sar eax, 2; ret
        assert_eq!(
            said(&[0x8B, 0xC1, 0x99, 0x83, 0xE2, 0x03, 0x03, 0xC2, 0xC1, 0xF8, 0x02, 0xC3]),
            "return arg1 / 4"
        );
        // mov eax, 0CCCCCCCDh; mul ecx; shr edx, 3; mov eax, edx; ret
        let unsigned =
            [0xB8, 0xCD, 0xCC, 0xCC, 0xCC, 0xF7, 0xE1, 0xC1, 0xEA, 0x03, 0x8B, 0xC2, 0xC3];
        assert_eq!(said(&unsigned), "return arg1 /u 10");
        // mov rax, 0CCCCCCCCCCCCCCCDh; mul rcx; mov rax, rdx; shr rax, 3; ret
        let long = [0x48, 0xB8, 0xCD, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0x48, 0xF7, 0xE1];
        assert_eq!(
            said(&[&long[..], &[0x48, 0x8B, 0xC2, 0x48, 0xC1, 0xE8, 0x03, 0xC3]].concat()),
            "return arg1 /u 10"
        );
        // mov rax, 6666666666666667h; imul rcx; sar rdx, 2; mov rax, rdx; shr rax, 63; add rax, rdx; ret
        let signed = [
            0x48, 0xB8, 0x67, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x48, 0xF7, 0xE9, 0x48,
            0xC1, 0xFA, 0x02,
        ];
        let ends = [0x48, 0x8B, 0xC2, 0x48, 0xC1, 0xE8, 0x3F, 0x48, 0x03, 0xC2, 0xC3];
        assert_eq!(said(&[&signed[..], &ends].concat()), "return arg1 / 10");
    }

    #[test]
    fn a_product_that_is_no_division_stays_one() {
        // mov eax, 12345677h; mul ecx; shr edx, 3; mov eax, edx; ret
        let own =
            said(&[0xB8, 0x77, 0x56, 0x34, 0x12, 0xF7, 0xE1, 0xC1, 0xEA, 0x03, 0x8B, 0xC2, 0xC3]);
        assert!(own.contains(">> 35") && !own.contains('/'), "{own}");
    }

    #[test]
    fn two_jumps_after_floats_are_one_question() {
        // ucomiss xmm0, xmm1; jp +2; je +3; mov al, 1; ret; xor al, al; ret
        let own =
            said(&[0x0F, 0x2E, 0xC1, 0x7A, 0x02, 0x74, 0x03, 0xB0, 0x01, 0xC3, 0x32, 0xC0, 0xC3]);
        assert_eq!(own, "if farg1 == farg2 goto 0x14000100a; return al = 1; return al = 0");
    }

    #[test]
    fn brackets_say_what_is_compared() {
        // mov eax, [rcx]; and eax, 3; cmp eax, 1; sete al; ret
        let own = said(&[0x8B, 0x01, 0x83, 0xE0, 0x03, 0x83, 0xF8, 0x01, 0x0F, 0x94, 0xC0, 0xC3]);
        assert_eq!(own, "return al = (i[arg1] & 3) == 1");
    }

    #[test]
    fn a_number_inside_of_an_instruction_is_no_padding() {
        // mov rax, 0CCCCCCCCCCCCCCCDh; ret
        let own = said(&[0x48, 0xB8, 0xCD, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xC3]);
        assert_eq!(own, "return 0xcccccccccccccccd");
    }

    #[test]
    fn a_table_of_jumps_is_followed_also_into_the_middle_of_a_block() {
        // mov eax, ecx; cmp eax, 2; ja +1Fh; lea rdx, [140000000h]; mov eax, [rdx+rax*4+102Ch];
        // add rax, rdx; jmp rax; then the ways: xor ecx, ecx; lea eax, [rcx+7]; ret;
        // mov eax, 30; ret; xor eax, eax; ret
        let head = [0x8B, 0xC1, 0x83, 0xF8, 0x02, 0x77, 0x1F, 0x48, 0x8D, 0x15, 0xF2, 0xEF];
        let jump =
            [0xFF, 0xFF, 0x8B, 0x84, 0x82, 0x2C, 0x10, 0x00, 0x00, 0x48, 0x03, 0xC2, 0xFF, 0xE0];
        let ways =
            [0x33, 0xC9, 0x8D, 0x41, 0x07, 0xC3, 0xB8, 0x1E, 0, 0, 0, 0xC3, 0x33, 0xC0, 0xC3];
        // The table: 14000101Ah, 14000101Ch (the middle of the first way) and 140001020h.
        let table = [0xCC, 0xCC, 0xCC, 0x1A, 0x10, 0, 0, 0x1C, 0x10, 0, 0, 0x20, 0x10, 0, 0];
        let exe = Exe::of_code(&[&head[..], &jump, &ways, &table].concat());
        let own = super::told(&exe, exe.sections[0].start, &Notes::default(), true).unwrap();
        let ways = ["choose by arg1:", "0: goto 0x14000101a", "1: goto 0x14000101c"];
        for wanted in ways.iter().chain(&["2: goto 0x140001020", "return 30"]) {
            assert!(own.contains(wanted), "{wanted} is missing in:\n{own}");
        }
        let doubts = ["NOT", "not followed", "guess"];
        assert!(doubts.iter().all(|doubt| !own.contains(doubt)), "{own}");
    }

    /// The whole short form of these bytes.
    fn whole(code: &[u8]) -> String {
        let exe = Exe::of_code(code);
        super::told(&exe, exe.sections[0].start, &Notes::default(), true).unwrap()
    }

    #[test]
    fn a_condition_is_told_by_the_way_one_came() {
        // cmp ecx, 1; je +5; cmp edx, 5; jmp +4; cmp r8d, 7; setb al; ret
        let first = [0x83, 0xF9, 0x01, 0x74, 0x05, 0x83, 0xFA, 0x05, 0xEB, 0x04];
        let own = whole(&[&first[..], &[0x41, 0x83, 0xF8, 0x07, 0x0F, 0x92, 0xC0, 0xC3]].concat());
        assert!(own.contains("if arg1 == 1 goto 0x14000100a"), "{own}");
        assert!(own.contains("v1 = arg2 <u 5") && own.contains("v1 = arg3 <u 7"), "{own}");
        assert!(own.contains("return al = u8(v1)") && !own.contains("NOT"), "{own}");
    }

    #[test]
    fn a_product_that_does_not_fit_is_seen() {
        // mov eax, 4; mul rcx; mov rcx, -1; cmovb rax, rcx; ret: the bytes that `new[]` asks for
        let first =
            [0xB8, 0x04, 0, 0, 0, 0x48, 0xF7, 0xE1, 0x48, 0xC7, 0xC1, 0xFF, 0xFF, 0xFF, 0xFF];
        let own = whole(&[&first[..], &[0x48, 0x0F, 0x42, 0xC1, 0xC3]].concat());
        assert!(own.contains("return high(4 * arg1) != 0 ? -1 : arg1 * 4"), "{own}");
        assert!(!own.contains("NOT"), "{own}");
    }

    #[test]
    fn the_sign_of_a_negation_is_known() {
        // mov eax, ecx; neg eax; cmovs eax, ecx; ret: the number without its sign
        let own = whole(&[0x8B, 0xC1, 0xF7, 0xD8, 0x0F, 0x48, 0xC1, 0xC3]);
        assert!(own.contains("return -arg1 < 0 ? arg1 : -arg1") && !own.contains("NOT"), "{own}");
    }

    #[test]
    fn two_halves_are_compared_and_swapped() {
        // lock cmpxchg16b [rcx]; sete al; ret
        let own = whole(&[0xF0, 0x48, 0x0F, 0xC7, 0x09, 0x0F, 0x94, 0xC0, 0xC3]);
        assert!(own.contains("t3 = (rax0 == t1) & (arg2 == t2)"), "{own}");
        assert!(own.contains("q[arg1] = t3 ? rbx0 : t1"), "{own}");
        assert!(own.contains("q[arg1 + 8] = t3 ? arg1 : t2"), "{own}");
        assert!(own.contains("return al = t3") && !own.contains("NOT"), "{own}");
    }

    #[test]
    fn a_signed_shift_of_all_eight_bytes_cuts_nothing() {
        // mov rax, [rcx+10h]; sub rax, [rcx+8]; sar rax, 3; ret: how many a list holds
        let first = [0x48, 0x8B, 0x41, 0x10, 0x48, 0x2B, 0x41, 0x08];
        let own = whole(&[&first[..], &[0x48, 0xC1, 0xF8, 0x03, 0xC3]].concat());
        assert!(own.contains("return (q[arg1 + 0x10] - q[arg1 + 8]) >>s 3"), "{own}");
        assert!(!own.contains("i16") && !own.contains("NOT"), "{own}");
        // movsx eax, cx; ret: here two bytes are all that counts
        let own = whole(&[0x0F, 0xBF, 0xC1, 0xC3]);
        assert!(own.contains("return i16(arg1)"), "{own}");
    }

    #[test]
    fn without_signs_a_number_is_never_below_zero() {
        // cmp cl, 0FFh; setae al; ret: the byte is at least 255
        let own = whole(&[0x80, 0xF9, 0xFF, 0x0F, 0x93, 0xC0, 0xC3]);
        assert!(own.contains("u8(arg1) >=u 255"), "{own}");
        // cmp ecx, 0; setbe al; ret: at most zero without signs is zero
        let own = whole(&[0x83, 0xF9, 0x00, 0x0F, 0x96, 0xC0, 0xC3]);
        assert!(own.contains("arg1 == 0"), "{own}");
    }

    #[test]
    fn four_bytes_below_zero_stand_as_four_bytes() {
        // mov dword ptr [rcx+24h], 0FF0000FFh; mov dword ptr [rcx+28h], -2; ret
        let first = [0xC7, 0x41, 0x24, 0xFF, 0x00, 0x00, 0xFF];
        let own = whole(&[&first[..], &[0xC7, 0x41, 0x28, 0xFE, 0xFF, 0xFF, 0xFF, 0xC3]].concat());
        assert!(own.contains("i[arg1 + 0x24] = 0xff0000ff"), "{own}");
        assert!(own.contains("i[arg1 + 0x28] = -2"), "{own}");
    }

    #[test]
    fn what_is_handed_over_on_the_stack_has_no_end_one_could_see() {
        // sub rsp,78h; lea rcx,[rsp+20h]; mov dword ptr [rsp+68h],5; call rax; add rsp,78h; ret
        let told = whole(&[
            0x48, 0x83, 0xEC, 0x78, 0x48, 0x8D, 0x4C, 0x24, 0x20, 0xC7, 0x44, 0x24, 0x68, 5, 0, 0,
            0, 0xFF, 0xD0, 0x48, 0x83, 0xC4, 0x78, 0xC3,
        ]);
        assert!(told.contains("s_10 = 5"), "{told}");
    }

    #[test]
    fn one_or_two_bytes_are_compared_with_their_sign() {
        // cmp cx,0FFFFh; jle; xor eax,eax; ret; mov al,1; ret
        let told = whole(&[0x66, 0x83, 0xF9, 0xFF, 0x7E, 0x03, 0x33, 0xC0, 0xC3, 0xB0, 0x01, 0xC3]);
        assert!(told.contains("if i16(arg1) <= -1 goto"), "{told}");
        // cmp cl,dl; setl al; ret
        let told = whole(&[0x3A, 0xCA, 0x0F, 0x9C, 0xC0, 0xC3]);
        assert!(told.contains("i8(arg1) < i8(arg2)"), "{told}");
    }

    #[test]
    fn what_a_block_is_handed_keeps_all_its_eight_bytes() {
        // test cl,cl; je; mov rax,1456A3590h; jmp; mov rax,1456A3580h; mov [r8],rax; ret
        let told = whole(&[
            0x84, 0xC9, 0x74, 0x0C, 0x48, 0xB8, 0x90, 0x35, 0x6A, 0x45, 1, 0, 0, 0, 0xEB, 0x0A,
            0x48, 0xB8, 0x80, 0x35, 0x6A, 0x45, 1, 0, 0, 0, 0x49, 0x89, 0x00, 0xC3,
        ]);
        assert!(told.contains("v1 = 0x1456a3590") && told.contains("v1 = 0x1456a3580"), "{told}");
    }

    #[test]
    fn what_is_not_worked_out_is_said_and_not_guessed() {
        // cmp ecx,edx; blsr eax,ecx; je; xor eax,eax; ret; mov al,1; ret
        let told = whole(&[
            0x3B, 0xCA, 0xC4, 0xE2, 0x78, 0xF3, 0xC9, 0x74, 0x03, 0x33, 0xC0, 0xC3, 0xB0, 1, 0xC3,
        ]);
        assert!(told.contains("NOT UNDERSTOOD") && !told.contains("arg1 == arg2"), "{told}");
        // psrld xmm0,18h; ret: the vector that is shifted is the one that changes
        let told = whole(&[0x66, 0x0F, 0x72, 0xD0, 0x18, 0xC3]);
        assert!(told.contains("NOT UNDERSTOOD") && !told.contains("farg2"), "{told}");
    }

    #[test]
    fn a_fill_of_two_bytes_each_leaves_rsi_alone() {
        // push rdi; mov rdi,rcx; mov eax,edx; mov ecx,4; rep stosw; mov rax,rsi; pop rdi; ret
        let told = whole(&[
            0x57, 0x48, 0x8B, 0xF9, 0x8B, 0xC2, 0xB9, 4, 0, 0, 0, 0x66, 0xF3, 0xAB, 0x48, 0x8B,
            0xC6, 0x5F, 0xC3,
        ]);
        assert!(told.contains("4 times 2 bytes") && told.contains("return rsi0"), "{told}");
    }

    #[test]
    fn an_argument_on_the_stack_is_read_where_the_code_reads_it() {
        assert!(whole(&[0x48, 0x8B, 0x44, 0x24, 0x28, 0xC3]).contains("return arg5\n")); // mov rax,[rsp+28h]
        let told = whole(&[0x8B, 0x44, 0x24, 0x2C, 0xC3]); // mov eax,[rsp+2Ch]
        assert!(told.contains("arg5 >> 32"), "{told}");
        // andnps xmm0,xmm1
        assert!(whole(&[0x0F, 0x55, 0xC1, 0xC3]).contains("~farg1 & farg2"));
    }

    #[test]
    fn what_the_flags_do_not_say_is_not_told() {
        // dec ecx; jg; xor eax,eax; ret; mov al,1; ret: whether it ran over is not known
        let told = whole(&[0xFF, 0xC9, 0x7F, 0x03, 0x33, 0xC0, 0xC3, 0xB0, 1, 0xC3]);
        assert!(told.contains("NOT UNDERSTOOD") && !told.contains("> 0"), "{told}");
        // mov eax,ecx; xor edx,edx; idiv r8d; ret: the upper half is not the sign
        let told = whole(&[0x8B, 0xC1, 0x33, 0xD2, 0x41, 0xF7, 0xF8, 0xC3]);
        assert!(told.contains("NOT UNDERSTOOD"), "{told}");
        // mov eax,ecx; cdq; idiv r8d; ret
        let told = whole(&[0x8B, 0xC1, 0x99, 0x41, 0xF7, 0xF8, 0xC3]);
        assert!(told.contains("return arg1 / arg3") && !told.contains("NOT"), "{told}");
    }

    #[test]
    fn four_bytes_widened_with_zeros_are_no_eight_bytes() {
        // mov eax,[rcx]; cvtsi2ss xmm0,rax; ret
        let told = whole(&[0x8B, 0x01, 0xF3, 0x48, 0x0F, 0x2A, 0xC0, 0xC3]);
        assert!(told.contains("float(u32(i[arg1]))"), "{told}");
    }

    #[test]
    fn a_nop_of_several_bytes_is_filler() {
        // xor eax, eax; jmp +3; nop dword ptr [rax]; ret
        let own = whole(&[0x33, 0xC0, 0xEB, 0x03, 0x0F, 0x1F, 0x00, 0xC3]);
        assert!(own.contains("return 0") && !own.contains("NOT"), "{own}");
    }
}
