//! A whole function in formulas: its blocks, how they follow each other, and what each of them does.
//! Where two ways meet, what differs by the way one came gets a name of its own.
use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::decode::{Code, Operand};
use crate::exe::{Exe, number};
use crate::flow;
use crate::formula::{How, Id, Kind, Node, One, Place, Two};
use crate::lift::{Event, Flags, Lifter, Next, State, Target};

const ROUNDS: usize = 60; // until nothing changes any more
const WAYS: usize = 512; // of a table of jumps
const TRIES: usize = 16; // of cutting the blocks anew, when a table of jumps leads into one

/// How a block ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    On(u64),
    Either {
        at: u64,
        when: Id,
        there: u64,
        next: u64,
    },
    /// By a table: the number that chooses, and where each one leads.
    Table {
        at: u64,
        by: Id,
        ways: Vec<u64>,
    },
    Back {
        at: u64,
        plain: Id,
        vector: Id,
    },
    Unknown {
        at: u64,
        to: Id,
    },
    Stops,
}

#[derive(Clone)]
pub struct Block {
    pub start: u64,
    pub events: Vec<Event>,
    pub end: End,
    /// The blocks that lead here.
    pub from: Vec<u64>,
    state: Option<State>,
}

pub struct Read<'a> {
    pub start: u64,
    pub lifter: Lifter<'a>,
    pub blocks: BTreeMap<u64, Block>,
    pub many: usize,
    /// It did not come to rest.
    pub is_open: bool,
    /// Blocks that no way from its start leads to.
    pub unreached: Vec<u64>,
    /// Jumps by a table whose length no comparison before them tells.
    pub guessed: BTreeSet<u64>,
    /// Where instructions begin.
    places: BTreeSet<u64>,
    /// Where tables of jumps lead that is no begin of a block yet.
    wanted: BTreeSet<u64>,
    /// The tables of jumps, which lie in the function behind its code: from where to where.
    tables: Vec<(u64, u64)>,
    /// Whether a condition held at the end of a block, where the flags differ by the way one came: by
    /// the block and the number of the condition.
    conds: HashMap<(u64, u8), Id>,
}

type Parts<'a> = BTreeMap<u64, &'a [(u64, Code)]>;

/// The instructions by the blocks that they are in.
fn cut<'a>(code: &'a [(u64, Code)], starts: &BTreeSet<u64>) -> Parts<'a> {
    let mut parts = BTreeMap::new();
    let mut from = 0;
    for at in 1..=code.len() {
        if at == code.len() || starts.contains(&code[at].0) {
            parts.insert(code[from].0, &code[from..at]);
            from = at;
        }
    }
    parts
}

/// Where blocks begin.
fn starts(code: &[(u64, Code)], start: u64) -> BTreeSet<u64> {
    let mut found = BTreeSet::from([start]);
    let mut before = start;
    for (at, one) in code {
        if *at != before {
            found.insert(*at);
        }
        let next = at + one.length as u64;
        before = next;
        let is_plain = one.map == 0 && !one.is_vex;
        let is_jump = is_plain && matches!(one.opcode, 0x70..=0x7F | 0xE0..=0xE3 | 0xE9 | 0xEB)
            || one.map == 1 && !one.is_vex && matches!(one.opcode, 0x80..=0x8F);
        if is_jump {
            found.insert(next.wrapping_add_signed(one.value));
            found.insert(next);
        } else if is_plain
            && (matches!(one.opcode, 0xC2 | 0xC3 | 0xCC) || one.opcode == 0xFF && one.reg & 7 == 4)
        {
            found.insert(next);
        }
    }
    found
}

/// The size of a big frame is in rax while its pages are touched.
fn is_frame(next: Option<&(u64, Code)>) -> bool {
    next.is_some_and(|(_, next)| {
        (next.map, next.opcode, next.reg) == (0, 0x2B, 4)
            && next.place == Some(Operand::Register(0))
    })
}

impl<'a> Read<'a> {
    /// Reads the function at *start*.
    pub fn new(exe: &'a Exe, start: u64) -> Self {
        Self::with(exe, start, &[])
    }

    /// *apart*: small functions whose calls stay calls and are not read where they are called.
    pub fn with(exe: &'a Exe, start: u64, apart: &[u64]) -> Self {
        let code = flow::instructions(exe, start);
        let code = if code.is_empty() { leaf(exe, start) } else { code };
        let mut starts = starts(&code, start);
        let mut read = Self {
            start,
            lifter: Lifter::with(exe, apart),
            blocks: BTreeMap::new(),
            many: code.len(),
            is_open: false,
            unreached: Vec::new(),
            guessed: BTreeSet::new(),
            places: code.iter().map(|own| own.0).collect(),
            wanted: BTreeSet::new(),
            tables: Vec::new(),
            conds: HashMap::new(),
        };
        // Where an instruction cannot be read, the rest of its part is missing: that is said.
        for (low, high) in exe.whole_function(start) {
            let inside = code.iter().rev().find(|own| (low..high).contains(&own.0));
            let end = inside.map_or(low, |own| own.0 + own.1.length as u64);
            if end < high && code.iter().any(|own| own.0 == low || end > low) {
                read.lifter.unread.insert(end);
            }
        }
        let mut parts = cut(&code, &starts);
        for _ in 0..TRIES {
            read.walk(&parts);
            if read.wanted.is_empty() {
                break;
            }
            // A table of jumps leads into the middle of a block: once more, with those places as begins.
            starts.append(&mut read.wanted);
            parts = cut(&code, &starts);
            read.lifter = Lifter::with(exe, apart);
            read.blocks.clear();
            read.tables.clear();
            read.guessed.clear();
        }
        // Only what a way from its start leads to is told.
        let mut reached = BTreeSet::from([start]);
        let mut open = vec![start];
        while let Some(at) = open.pop() {
            let Some(block) = read.blocks.get(&at).filter(|own| own.state.is_some()) else {
                continue;
            };
            for way in ways(&block.end) {
                if reached.insert(way) {
                    open.push(way);
                }
            }
        }
        read.blocks.retain(|at, own| own.state.is_some() && reached.contains(at));
        for block in read.blocks.values_mut() {
            block.from.retain(|own| reached.contains(own));
        }
        // Between two blocks stand int 3, nop and the nop of several bytes (0F 1F).
        let is_filler = |part: &&[(u64, Code)]| {
            part.iter().all(|(_, own)| match own.map {
                0 => matches!(own.opcode, 0xCC | 0x90),
                1 => own.opcode == 0x1F,
                _ => false,
            })
        };
        let is_table = |at: u64| read.tables.iter().any(|own| (own.0..own.1).contains(&at));
        read.unreached = parts
            .iter()
            .filter(|(at, part)| {
                !read.blocks.contains_key(at) && !is_filler(part) && !is_table(**at)
            })
            .map(|own| *own.0)
            .collect();
        read
    }

    /// Goes through the blocks until nothing changes any more.
    fn walk(&mut self, parts: &Parts) {
        let start = self.start;
        let first = self.lifter.at_start();
        // What differs by the way one came, by block; once so, always so.
        let mut joined: HashMap<u64, (BTreeSet<Place>, bool)> = HashMap::new();
        let mut entries: HashMap<u64, State> = HashMap::from([(start, first.clone())]);
        // How many ways led to a block when its jump by a table was read.
        let mut led: HashMap<u64, usize> = HashMap::new();
        self.is_open = false;
        for round in 0..=ROUNDS {
            let mut is_new = false;
            let known = self.lifter.knows();
            for (at, part) in parts {
                let own = self.entry(*at, start, &first, joined.entry(*at).or_default());
                let Some(own) = own else { continue };
                if entries.get(at) == Some(&own) && self.blocks.contains_key(at) {
                    continue;
                }
                entries.insert(*at, own.clone());
                let block = self.run(*at, part, own, parts);
                if matches!(block.end, End::Table { .. } | End::Unknown { .. }) {
                    led.insert(*at, block.from.len());
                }
                let ways = ways(&block.end);
                is_new = true;
                self.blocks.insert(*at, block);
                for way in ways {
                    if let Some(own) = self.blocks.get_mut(&way) {
                        if !own.from.contains(at) {
                            own.from.push(*at);
                        }
                    } else if parts.contains_key(&way) {
                        let block = Block {
                            start: way,
                            events: Vec::new(),
                            end: End::Stops,
                            from: vec![*at],
                            state: None,
                        };
                        self.blocks.insert(way, block);
                        entries.remove(&way);
                    }
                }
            }
            // A place on the stack whose address got known only now can have been written by every call
            // before: all is read again.
            if self.lifter.knows() != known {
                entries.clear();
                is_new = true;
            }
            // The length of a table is told by a comparison on a way to it: one more way, one more look.
            for (at, many) in &led {
                if self.blocks.get(at).is_some_and(|own| own.from.len() != *many)
                    && entries.remove(at).is_some()
                {
                    is_new = true;
                }
            }
            if !is_new {
                break;
            }
            self.is_open = round == ROUNDS;
        }
        // Where the flags differ by the way one came, every way tells whether the condition held.
        self.conds.clear();
        loop {
            let asked: Vec<_> = self.lifter.asked.iter().map(|(own, at)| (*own, *at)).collect();
            let mut is_new = false;
            for ((block, number), at) in asked {
                let from = self.blocks.get(&block).map_or(Vec::new(), |own| own.from.clone());
                for way in from {
                    let state = self.blocks.get(&way).and_then(|own| own.state.clone());
                    if let (Some(state), false) = (state, self.conds.contains_key(&(way, number))) {
                        let held = self.lifter.when(&state, at, number);
                        self.conds.insert((way, number), held);
                        is_new = true;
                    }
                }
            }
            if !is_new {
                break;
            }
        }
    }

    /// What is held where the block begins; *joined*: what differs by the way, and whether the flags do.
    fn entry(
        &mut self,
        at: u64,
        start: u64,
        first: &State,
        joined: &mut (BTreeSet<Place>, bool),
    ) -> Option<State> {
        let (joined, mixed) = joined;
        let from = self.blocks.get(&at).map_or(Vec::new(), |own| own.from.clone());
        let mut all: Vec<State> =
            from.iter().filter_map(|own| self.blocks.get(own)?.state.clone()).collect();
        if at == start {
            all.push(first.clone());
        }
        let mut own = all.pop()?;
        for other in &all {
            for place in 0..16 {
                if own.plain[place] != other.plain[place] {
                    joined.insert(Place::Plain(place as u8));
                }
                if own.vectors[place] != other.vectors[place] {
                    joined.insert(Place::Vector(place as u8));
                }
            }
            let mut gone = Vec::new();
            for (place, value) in &own.stack {
                match other.stack.get(place) {
                    Some(there) if there == value => {}
                    Some(there) if there.0 == value.0 => {
                        joined.insert(Place::Stack(*place));
                    }
                    _ => gone.push(*place),
                }
            }
            for place in gone {
                own.stack.remove(&place);
            }
            *mixed |= own.flags != other.flags;
            own.set |= other.set;
        }
        if *mixed {
            own.flags = Flags::Ways(at);
        }
        for place in &*joined {
            let node = self.lifter.pool.add(Node::Joined(at, *place));
            match place {
                Place::Plain(place) => own.plain[usize::from(*place)] = node,
                Place::Vector(place) => own.vectors[usize::from(*place)] = node,
                Place::Stack(place) => {
                    if let Some(value) = own.stack.get_mut(place) {
                        value.1 = node;
                    }
                }
                Place::When(_) => {}
            }
        }
        Some(own)
    }

    fn run(&mut self, start: u64, part: &[(u64, Code)], mut state: State, parts: &Parts) -> Block {
        self.lifter.events.clear();
        let from = self.blocks.get(&start).map_or(Vec::new(), |own| own.from.clone());
        let mut end = None;
        for (index, (at, code)) in part.iter().enumerate() {
            let next = at + code.length as u64;
            let keeps = is_frame(part.get(index + 1));
            self.lifter.now = *at;
            end = Some(match self.lifter.step(&mut state, *at, code, keeps) {
                Next::On => End::On(next),
                Next::Only(there) if parts.contains_key(&there) => End::On(there),
                Next::Only(there) => self.away(&mut state, *at, Target::Known(there)),
                Next::Either(when, there) => match self.lifter.pool.is_number(when) {
                    Some(0) => End::On(next),
                    Some(_) if parts.contains_key(&there) => End::On(there),
                    _ => End::Either { at: *at, when, there, next },
                },
                Next::Read(to) => match self.table(start, *at, to, parts) {
                    Some((by, ways)) => End::Table { at: *at, by, ways },
                    None if state.plain[4] == self.lifter.pool.add(Node::Stack(0)) => {
                        self.away(&mut state, *at, Target::Read(to))
                    }
                    None => End::Unknown { at: *at, to },
                },
                Next::Back => {
                    End::Back { at: *at, plain: state.plain[0], vector: state.vectors[0] }
                }
                Next::Stops => End::Stops,
            });
        }
        let end = end.unwrap_or(End::Stops);
        let events = std::mem::take(&mut self.lifter.events);
        Block { start, events, end, from, state: Some(state) }
    }

    /// A jump into another function: it is called, and what it gives is given back.
    fn away(&mut self, state: &mut State, at: u64, target: Target) -> End {
        let top = state.plain[4];
        state.plain[4] = self.lifter.pool.plus(top, 8);
        self.lifter.leaves(state, at, target);
        End::Back { at, plain: state.plain[0], vector: state.vectors[0] }
    }

    /// The jump goes where a table says: which number chooses, and where they lead.
    fn table(&mut self, block: u64, at: u64, to: Id, parts: &Parts) -> Option<(Id, Vec<u64>)> {
        let exe = self.lifter.exe;
        let pool = &self.lifter.pool;
        // The table has distances from the exe's own begin, or from the table itself.
        let (own, base) = pool.split(to);
        let (own, has_signs) = match pool.node(own) {
            Node::One(how, inside) => (inside, matches!(how, One::Sign(_))),
            _ => (own, false),
        };
        let Node::Load(place, Kind::Int) = pool.node(own) else { return None };
        let (index, table) = pool.split(place);
        let Node::Two(Two::Times, by, four) = pool.node(index) else { return None };
        if pool.is_number(four) != Some(4) {
            return None;
        }
        let (table, base) = (table as u64, base as u64);
        // The number may first be looked up in a table of bytes, which says which of the ways it is.
        let small = match pool.node(pool.uncut(by, 1)) {
            Node::Load(place, Kind::Byte) => {
                let (inside, bytes) = pool.split(place);
                exe.offset(bytes as u64).map(|_| (inside, bytes as u64))
            }
            _ => None,
        };
        let by = small.map_or(by, |own| own.0);
        let count = self.bound(block, by);
        let way = |at: u64| -> Option<u64> {
            let own = u32::from_le_bytes(number(&exe.data, exe.offset(table + 4 * at)?)?);
            let far = if has_signs { i64::from(own as i32) } else { i64::from(own) };
            let there = base.wrapping_add_signed(far);
            self.places.contains(&there).then_some(there)
        };
        let which = |at: u64| {
            small.and_then(|own| Some(u64::from(*exe.data.get(exe.offset(own.1 + at)?)?)))
        };
        let ways: Vec<u64> = match (count, small) {
            (Some(count), None) => (0..count).map(way).collect::<Option<_>>()?,
            (Some(count), Some(_)) => {
                (0..count).map(|at| way(which(at)?)).collect::<Option<_>>()?
            }
            (None, None) => (0..WAYS as u64).map_while(way).collect(),
            (None, Some(_)) => return None,
        };
        if ways.is_empty() {
            return None;
        }
        let entries = match (count, small) {
            (Some(count), Some(_)) => (0..count).filter_map(which).max().map_or(0, |own| own + 1),
            _ => ways.len() as u64,
        };
        let lacking: Vec<u64> =
            ways.iter().copied().filter(|own| !parts.contains_key(own)).collect();
        if !lacking.is_empty() {
            self.wanted.extend(lacking);
            return None;
        }
        self.tables.push((table, table + 4 * entries));
        if let (Some(count), Some((_, bytes))) = (count, small) {
            self.tables.push((bytes, bytes + count));
        }
        if count.is_none() {
            self.guessed.insert(at);
        }
        Some((by, ways))
    }

    /// How many values the number that chooses can have in this block: a comparison on a way to it tells.
    fn bound(&self, block: u64, by: Id) -> Option<u64> {
        let pool = &self.lifter.pool;
        let mut block = block;
        for _ in 0..4 {
            let from = &self.blocks.get(&block)?.from;
            // Up through a block that only leads on.
            if let [before] = from[..]
                && let Some(End::On(_)) = self.blocks.get(&before).map(|own| &own.end)
            {
                block = before;
                continue;
            }
            let mut most = 0;
            for before in from {
                let Some(End::Either { when, there, .. }) =
                    self.blocks.get(before).map(|own| &own.end)
                else {
                    continue;
                };
                let Node::Is(how, _, one, two) = pool.node(*when) else { continue };
                let Some(limit) = pool.is_number(two) else { continue };
                if pool.uncut(one, 1) != pool.uncut(by, 1) {
                    continue;
                }
                most = most.max(match (how, *there == block) {
                    (How::Above, false) | (How::NotAbove, true) => limit.saturating_add(1),
                    (How::NotBelow, false) | (How::Below, true) => limit,
                    _ => 0,
                });
            }
            return (1..=WAYS as u64).contains(&most).then_some(most);
        }
        None
    }

    /// What a block held at its end in that place.
    pub fn held(&self, block: u64, place: Place) -> Option<Id> {
        let state = self.blocks.get(&block)?.state.as_ref()?;
        match place {
            Place::Plain(own) => Some(state.plain[usize::from(own)]),
            Place::Vector(own) => Some(state.vectors[usize::from(own)]),
            Place::Stack(own) => state.stack.get(&own).map(|own| own.1),
            Place::When(own) => self.conds.get(&(block, own)).copied(),
        }
    }
}

/// Where a block goes on inside of the function.
pub fn ways(end: &End) -> Vec<u64> {
    match end {
        End::On(there) => vec![*there],
        End::Either { there, next, .. } => vec![*there, *next],
        End::Table { ways, .. } => {
            let mut all = ways.clone();
            all.sort_unstable();
            all.dedup();
            all
        }
        _ => Vec::new(),
    }
}

/// A function without an entry in the exe's list calls nothing and uses no stack: read to where all its ways end.
fn leaf(exe: &Exe, start: u64) -> Vec<(u64, Code)> {
    let mut found = Vec::new();
    let Some(mut at) = exe.offset(start).filter(|_| exe.in_code(start)) else { return found };
    let first = at;
    let mut far = start;
    while found.len() < 4096 {
        let Some(code) = exe.data.get(at..).and_then(Code::read) else { break };
        let own = start + (at - first) as u64;
        let next = own + code.length as u64;
        let is_plain = code.map == 0 && !code.is_vex;
        let is_jump = is_plain && matches!(code.opcode, 0x70..=0x7F | 0xE0..=0xE3 | 0xEB)
            || code.map == 1 && !code.is_vex && matches!(code.opcode, 0x80..=0x8F);
        if is_jump {
            far = far.max(next.wrapping_add_signed(code.value));
        }
        found.push((own, code));
        at += code.length;
        let is_end = is_plain
            && (matches!(code.opcode, 0xC2 | 0xC3 | 0xCC | 0xE9 | 0xEB)
                || code.opcode == 0xFF && code.reg & 7 == 4);
        if is_end && next > far {
            break;
        }
    }
    found
}
