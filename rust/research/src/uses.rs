//! Of all that a function works out: what a store, a call, a decision or its result needs, what
//! each call hands over, and which formulas get a name as they stand several times.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::blocks::{Block, End, Read, ways};
use crate::exe::Exe;
use crate::formula::{Form, Id, Node, One, Place, Pool, Two, form_of};
use crate::lift::{Event, Target};

pub const WHOLE: u8 = 32; // bytes: all of a register
const NAMED: u32 = 6; // parts that a formula has at least that gets a name
const SHOWN: i32 = 0x40; // bytes behind an address of its own stack that a called function may read
/// Bytes of a called function that is read for what it takes, by how deep it lies.
const LARGEST: [u64; 3] = [600, 4_000, 30_000];
const PATIENCE: usize = 60_000; // instructions that are read for that in all

/// Which of the first four of each kind a function takes, how many behind them, and what it gives.
#[derive(Clone, Copy, Default, Debug)]
pub struct Takes {
    plain: u8,
    floats: u8,
    more: usize,
    gives: Gives,
}

/// Where a function leaves something for its caller: in rax, in xmm0.
#[derive(Clone, Copy, Default, Debug)]
pub struct Gives {
    pub plain: bool,
    pub float: bool,
}

/// What functions take that were read before.
pub struct Known {
    all: HashMap<u64, Option<Takes>>,
    left: usize,
}

impl Default for Known {
    fn default() -> Self {
        Self { all: HashMap::new(), left: PATIENCE }
    }
}

impl Known {
    /// Whether a function may be one of floats alone: it takes one or two and nothing else, or cannot be told.
    pub fn is_of_floats(&mut self, exe: &Exe, target: u64, deep: usize) -> bool {
        let own = self.takes(exe, target, deep);
        own.is_none_or(|own| own.plain == 0 && own.more == 0 && matches!(own.floats, 1 | 3))
    }

    /// None: it cannot be told, as it is too large, or lies too deep.
    fn takes(&mut self, exe: &Exe, target: u64, deep: usize) -> Option<Takes> {
        let target = exe.jump(target).unwrap_or(target);
        if let Some(own) = self.all.get(&target) {
            return *own;
        }
        let most = LARGEST.get(deep.checked_sub(1)?)?;
        let size: u64 = exe.whole_function(target).iter().map(|part| part.1 - part.0).sum();
        if size > *most || self.left == 0 || !exe.in_code(target) {
            return None;
        }
        self.all.insert(target, None); // it may call itself
        let read = Read::new(exe, target);
        self.left = self.left.saturating_sub(read.many);
        let uses = Uses::of(&read, self, deep - 1);
        let mut found = Takes { gives: uses.gives, ..Takes::default() };
        for id in uses.ids.keys() {
            match read.lifter.pool.node(*id) {
                Node::Given(own @ (1 | 2 | 8 | 9)) => {
                    let at = [1, 2, 8, 9].iter().position(|one| *one == own);
                    found.plain |= 1 << at.unwrap_or(0);
                }
                Node::Given(own @ 16..=19) => found.floats |= 1 << (own - 16),
                Node::GivenOn(place) => {
                    found.more = found.more.max((place as usize - 0x28) / 8 + 1);
                }
                _ => {}
            }
        }
        self.all.insert(target, Some(found));
        Some(found)
    }
}

pub struct Uses {
    /// What is used, and how many of its lowest bytes.
    pub ids: HashMap<Id, u8>,
    /// Places on its stack that are read again as such, or that something called gets to know.
    pub own: BTreeSet<(i32, i32)>,
    /// What each call hands over, by its place.
    pub handed: HashMap<u64, Vec<Id>>,
    /// What each call gives back, where the code of what it calls says it.
    known: HashMap<u64, Gives>,
    pub gives: Gives,
    /// What stands several times and means the same each time.
    pub repeated: BTreeSet<Id>,
}

/// A register that is only put away for the caller.
pub fn is_saved(pool: &Pool, value: Id) -> bool {
    matches!(pool.node(value), Node::Given(3..=7 | 12..=15 | 22..))
}

impl Uses {
    /// *deep*: how deep the functions that it calls are read for what they take.
    pub fn of(read: &Read, known: &mut Known, deep: usize) -> Self {
        let (mut handed, mut gives) = (HashMap::new(), HashMap::new());
        for event in read.blocks.values().flat_map(|own| &own.events) {
            if let Event::Call { at, target, given, set, more } = event {
                let takes = match target {
                    Target::Known(own) => known.takes(read.lifter.exe, *own, deep),
                    Target::Read(_) => None,
                };
                let to = if let Target::Read(own) = target { Some(*own) } else { None };
                let own = hands_over(&read.lifter.pool, takes, to, given, set, more);
                handed.insert(*at, own);
                if let Some(own) = takes {
                    gives.insert(*at, own.gives);
                }
            }
        }
        let mut own = Self {
            ids: HashMap::new(),
            own: BTreeSet::new(),
            handed,
            known: gives,
            gives: Gives::default(),
            repeated: BTreeSet::new(),
        };
        own.gives = Gives { plain: own.gives(read, 0), float: own.gives(read, 16) };
        own.find(read);
        own
    }

    /// Whether a register holds something for the caller at every end: what was put there for it.
    fn gives(&self, read: &Read, register: u8) -> bool {
        let mut ends = read.blocks.values().filter_map(|own| match own.end {
            End::Back { plain, vector, .. } => Some(if register == 0 { plain } else { vector }),
            _ => None,
        });
        let is_first =
            ends.next().is_some_and(|own| self.is_put(read, own, register, &mut HashSet::new()));
        is_first && ends.all(|own| self.is_put(read, own, register, &mut HashSet::new()))
    }

    /// Not what stood in the register before, nor what a call left in it that gives nothing there.
    fn is_put(&self, read: &Read, id: Id, register: u8, seen: &mut HashSet<Id>) -> bool {
        match read.lifter.pool.node(id) {
            Node::Lost(..) => false,
            Node::Given(own) => own != register,
            Node::Back(at, _) => match self.known.get(&at) {
                Some(own) => {
                    if register == 0 {
                        own.plain
                    } else {
                        own.float
                    }
                }
                None => register == 0,
            },
            Node::One(One::Lane(0) | One::Half(0) | One::Low(_), own) => {
                self.is_put(read, own, register, seen)
            }
            Node::Joined(at, place) => {
                let from = read.blocks.get(&at).map_or(&[][..], |own| &own.from);
                let mut held = from.iter().filter_map(|own| read.held(*own, place));
                !seen.insert(id) || held.all(|own| self.is_put(read, own, register, seen))
            }
            _ => true,
        }
    }

    /// Of rax and xmm0 at an end what the caller gets.
    pub fn result(&self, plain: Id, vector: Id) -> Vec<Id> {
        let own = [(self.gives.plain, plain), (self.gives.float, vector)];
        own.into_iter().filter(|own| own.0).map(|own| own.1).collect()
    }

    fn find(&mut self, read: &Read) {
        let pool = &read.lifter.pool;
        let mut open: Vec<(Id, u8)> = Vec::new();
        for block in read.blocks.values() {
            for event in &block.events {
                match event {
                    // Of what goes into memory only as much as fits there.
                    Event::Store { to, kind, value, .. } => {
                        open.extend([(*to, WHOLE), (*value, kind.size() as u8)]);
                    }
                    _ => open.extend(self.of_event(event).into_iter().map(|own| (own, WHOLE))),
                }
            }
            for own in self.of_end(&block.end) {
                // What is given back in `al` alone is one byte.
                let many = match (&block.end, pool.node(own)) {
                    (End::Back { .. }, Node::Two(Two::Put(size), ..)) => size,
                    _ => WHOLE,
                };
                open.push((own, many));
            }
        }
        for id in self.handed.values().flatten() {
            if let Node::Stack(place) = pool.node(*id) {
                // What it reads there has no end that one could see: all of the function's own
                // places above it, as far as its frame goes.
                self.own.insert((place, (place + SHOWN).max(0)));
            }
        }
        loop {
            while let Some((id, many)) = open.pop() {
                let before = self.ids.entry(id).or_default();
                if *before < many {
                    *before = many;
                    self.inside(read, id, many, &mut open);
                }
            }
            for event in read.blocks.values().flat_map(|own| &own.events) {
                if let Event::Own { to, kind, value, .. } = event
                    && self.is_shown(*to, kind.size() as i32)
                    && !self.ids.contains_key(value)
                {
                    open.push((*value, kind.size() as u8));
                }
            }
            if open.is_empty() {
                break;
            }
        }
    }

    /// What a formula needs of which so many bytes are used.
    fn inside(&mut self, read: &Read, id: Id, many: u8, open: &mut Vec<(Id, u8)>) {
        let pool = &read.lifter.pool;
        match pool.node(id) {
            Node::One(One::Low(size), own) => open.push((own, many.min(size))),
            Node::One(One::Sign(size), own) => open.push((own, size)),
            Node::Two(Two::Put(size), before, own) => {
                open.push((own, many.min(size)));
                if many > size {
                    open.push((before, many));
                }
            }
            Node::Two(Two::And, own, mask) if pool.is_number(mask).is_some() => {
                let used = 8 - pool.is_number(mask).unwrap_or(0).leading_zeros() as u8 / 8;
                open.extend([(own, many.min(used.max(1))), (mask, WHOLE)]);
            }
            Node::One(One::Lane(at), own) => open.push((own, 4 * at + 4)),
            Node::One(One::Float(size, _), own) => open.push((own, size)),
            Node::One(One::Whole(form, ..), own) => open.push((own, size_of(form))),
            Node::One(One::Widen, own) => open.push((own, 4)),
            Node::One(One::Narrow, own) => open.push((own, 8)),
            Node::Floats(_, form, one, two) => {
                open.extend([(one, size_of(form)), (two, size_of(form))]);
            }
            Node::One(One::Half(at), own) => open.push((own, 8 * at + 8)),
            Node::One(One::All(form), own) => open.push((own, size_of(form).min(many))),
            Node::Lanes(all) => {
                let own = all.into_iter().take(usize::from(many).div_ceil(4));
                open.extend(own.map(|own| (own, 4)));
            }
            Node::Pair(one, two) => {
                open.push((one, 4));
                if many > 4 {
                    open.push((two, 4));
                }
            }
            Node::Lowest(form, own, rest) => {
                open.push((own, size_of(form).min(many)));
                if many > size_of(form) {
                    open.push((rest, many));
                }
            }
            // Each float of it comes from those at its place.
            Node::One(
                One::Abs(form)
                | One::Negative(form)
                | One::Root(form)
                | One::RootShare(form)
                | One::Share(form)
                | One::Rounded(form, _),
                own,
            ) => open.push((own, many.min(size_of(form)).max(4))),
            Node::Two(own, one, two) if form_of(own).is_some() => {
                let size = form_of(own).map_or(WHOLE, size_of).min(many).max(4);
                open.extend([(one, size), (two, size)]);
            }
            // Their lowest bytes come from the lowest bytes alone.
            Node::Two(Two::Add | Two::Times | Two::And | Two::Or | Two::Xor, one, two) => {
                open.extend([(one, many), (two, many)]);
            }
            Node::Choice(when, one, two) => open.extend([(when, WHOLE), (one, many), (two, many)]),
            Node::Kept(own, _) => open.push((own, many)),
            Node::Is(_, size, one, two) => open.extend([(one, size), (two, size)]),
            Node::Joined(at, place) => {
                let from = read.blocks.get(&at).map_or(&[][..], |own| &own.from);
                let held = from.iter().filter_map(|own| read.held(*own, place));
                open.extend(held.map(|own| (own, many)));
            }
            Node::Load(address, kind) => {
                if let Node::Stack(place) = pool.node(address) {
                    self.own.insert((place, place + kind.size() as i32));
                }
                open.push((address, WHOLE));
            }
            _ => open.extend(pool.parts(id).map(|own| (own, WHOLE))),
        }
    }

    /// The formula that is written for *id*: what only hands another one on is that one.
    pub fn written(&self, pool: &Pool, mut id: Id) -> Id {
        loop {
            let many = self.used(id);
            id = match pool.node(id) {
                Node::One(One::Low(4) | One::Sign(4), own) => own,
                Node::Lowest(form, own, _) if many <= size_of(form) => own,
                Node::Lanes(all) if many <= 4 => all[0],
                Node::Pair(one, _) if many <= 4 => one,
                Node::Two(Two::Put(size), before, own)
                    if many <= size
                        || matches!(pool.node(before), Node::Lost(..) | Node::Back(..)) =>
                {
                    own
                }
                _ => return id,
            };
        }
    }

    /// How many of its lowest bytes are used.
    pub fn used(&self, id: Id) -> u8 {
        self.ids.get(&id).copied().unwrap_or(WHOLE)
    }

    /// The parts of a formula that are used with it.
    fn parts(&mut self, read: &Read, id: Id) -> Vec<Id> {
        let mut found = Vec::new();
        self.inside(read, id, self.used(id), &mut found);
        found.into_iter().map(|own| own.0).collect()
    }

    /// Whether something reads so many bytes from there on its own stack.
    pub fn is_shown(&self, place: i32, size: i32) -> bool {
        self.own.iter().any(|(from, end)| place < *end && place + size > *from)
    }

    /// The formulas that stand in the line of an event.
    fn of_event(&self, event: &Event) -> Vec<Id> {
        match event {
            Event::Store { to, value, .. } => vec![*to, *value],
            Event::Copies { to, from, many, .. } => vec![*to, *from, *many],
            Event::Call { at, target, .. } => {
                let mut own = self.handed.get(at).cloned().unwrap_or_default();
                if let Target::Read(target) = target {
                    own.push(*target);
                }
                own
            }
            Event::Own { .. } | Event::Keeps { .. } => Vec::new(),
        }
    }

    fn of_end(&self, end: &End) -> Vec<Id> {
        match end {
            End::Either { when, .. } => vec![*when],
            End::Table { by, .. } => vec![*by],
            End::Unknown { to, .. } => vec![*to],
            End::Back { plain, vector, .. } => self.result(*plain, *vector),
            End::On(_) | End::Stops => Vec::new(),
        }
    }

    /// What differs by the way one came, and what it gets on the way from *from* to *to*.
    pub fn handed_on(&self, read: &Read, from: u64, to: u64) -> Vec<(Place, Id, Id)> {
        let pool = &read.lifter.pool;
        let mut found: Vec<(Place, Id, Id)> = Vec::new();
        for id in self.ids.keys() {
            if let Node::Joined(at, place) = pool.node(*id)
                && at == to
                && let Some(value) = read.held(from, place).filter(|own| own != id)
            {
                found.push((place, *id, value));
            }
        }
        found.sort_unstable();
        found
    }

    /// Finds what gets a name: it stands several times, everything that it reads is read by one
    /// instruction alone, and one comes to its first place on every way to the others.
    pub fn name(&mut self, read: &Read) {
        let pool = &read.lifter.pool;
        let above = above(read);
        // How often each stands there, and in which blocks.
        let mut places: BTreeMap<Id, (usize, BTreeSet<u64>)> = BTreeMap::new();
        let mut count = |id: Id, many: usize, blocks: &BTreeSet<u64>| {
            let own = places.entry(self.written(pool, id)).or_default();
            own.0 = own.0.saturating_add(many);
            own.1.extend(blocks);
        };
        for block in read.blocks.values() {
            let here = BTreeSet::from([block.start]);
            for event in &block.events {
                let mut own = self.of_event(event);
                match event {
                    Event::Own { to, kind, value, .. }
                        if self.is_shown(*to, kind.size() as i32) && !is_saved(pool, *value) =>
                    {
                        own.push(*value);
                    }
                    Event::Keeps { what, .. } if self.ids.contains_key(what) => {
                        own.extend(pool.parts(*what));
                    }
                    _ => {}
                }
                own.into_iter().for_each(|own| count(own, 1, &here));
            }
            self.of_end(&block.end).into_iter().for_each(|own| count(own, 1, &here));
            for way in ways(&block.end) {
                let on = self.handed_on(read, block.start, way);
                on.into_iter().for_each(|own| count(own.2, 1, &here));
            }
        }
        // A formula was made after its parts, so its number is higher.
        while let Some((id, (many, blocks))) = places.pop_last() {
            let first = blocks.first().copied().unwrap_or(0);
            let is_named = many > 1
                && pool.size(id) >= NAMED
                && !matches!(pool.node(id), Node::Kept(..) | Node::Joined(..) | Node::Back(..))
                && is_once(read, id)
                && blocks.iter().all(|own| comes_by(&above, *own, first));
            if is_named {
                self.repeated.insert(id);
            }
            if matches!(pool.node(id), Node::Kept(..) | Node::Joined(..)) {
                continue;
            }
            let many = if is_named { 1 } else { many };
            let blocks = if is_named { BTreeSet::from([first]) } else { blocks };
            for part in self.parts(read, id) {
                let own = places.entry(self.written(pool, part)).or_default();
                own.0 = own.0.saturating_add(many);
                own.1.extend(&blocks);
            }
        }
    }
}

pub fn size_of(form: Form) -> u8 {
    match form {
        Form::Single => 4,
        Form::Double => 8,
        Form::Singles | Form::Doubles => 16,
        Form::Wide => WHOLE,
    }
}

/// What a call hands over, in its order: what the function takes, else what was set for it.
fn hands_over(
    pool: &Pool,
    takes: Option<Takes>,
    to: Option<Id>,
    given: &[Id; 8],
    set: &[bool; 8],
    more: &[Id],
) -> Vec<Id> {
    // The register that only leads to the function.
    let set: [bool; 8] = std::array::from_fn(|at| set[at] && (at >= 4 || Some(given[at]) != to));
    let mut own = all_handed(pool, takes, given, &set, more);
    // What only a call left there is nothing that one hands over.
    let is_left = |id: Id| match pool.node(id) {
        Node::One(One::Lane(0) | One::Low(_), own) => matches!(pool.node(own), Node::Lost(..)),
        own => matches!(own, Node::Lost(..)),
    };
    while own.last().is_some_and(|own| is_left(*own)) {
        own.pop();
    }
    own
}

fn all_handed(
    pool: &Pool,
    takes: Option<Takes>,
    given: &[Id; 8],
    set: &[bool; 8],
    more: &[Id],
) -> Vec<Id> {
    if let Some(own) = takes {
        let last = (8 - (own.plain | own.floats).leading_zeros()) as usize;
        let last = if own.more > 0 { 4 } else { last };
        let one = |at: usize| if own.floats >> at & 1 == 1 { given[4 + at] } else { given[at] };
        let mut all: Vec<Id> = (0..last).map(one).collect();
        all.extend(more.iter().take(own.more));
        return all;
    }
    let last = (0..4).rev().find(|at| set[*at] || set[4 + at]).map(|at| at + 1);
    // Nothing was set, but the first is still what the function itself was given.
    let last = last.unwrap_or(usize::from(pool.node(given[0]) == Node::Given(1)));
    let one = |at: usize| if !set[at] && set[4 + at] { given[4 + at] } else { given[at] };
    let mut all: Vec<Id> = (0..last).map(one).collect();
    if last == 4 {
        all.extend(more.iter().take(4));
    }
    all
}

/// Whether all that a formula takes from memory is read by one instruction each.
fn is_once(read: &Read, id: Id) -> bool {
    let pool = &read.lifter.pool;
    let is_read_once = |address: Id| {
        matches!(pool.node(address), Node::Number(_)) && read.lifter.constant(address, 1).is_some()
            || read.lifter.read_by.get(&id).is_some_and(Option::is_some)
    };
    match pool.node(id) {
        Node::Kept(..) => true,
        Node::Load(address, _) if !is_read_once(address) => false,
        _ => pool.parts(id).all(|own| is_once(read, own)),
    }
}

/// For each block the last one before it that lies on every way to it.
fn above(read: &Read) -> HashMap<u64, u64> {
    // The blocks in the order in which one is done with them, the last one first.
    let (mut order, mut seen) = (Vec::new(), BTreeSet::from([read.start]));
    let to = |block: &Block| {
        let mut own = ways(&block.end);
        own.retain(|own| read.blocks.contains_key(own));
        own
    };
    let next = |at: u64| read.blocks.get(&at).map_or(Vec::new(), to);
    let mut open = vec![(read.start, next(read.start))];
    while let Some((at, left)) = open.last_mut() {
        match left.pop() {
            Some(way) => {
                if seen.insert(way) {
                    open.push((way, next(way)));
                }
            }
            None => {
                order.push(*at);
                open.pop();
            }
        }
    }
    order.reverse();
    let place: HashMap<u64, usize> = order.iter().enumerate().map(|(at, own)| (*own, at)).collect();
    let mut found: HashMap<u64, u64> = HashMap::from([(read.start, read.start)]);
    loop {
        let mut is_new = false;
        for at in &order[1..] {
            let mut own: Option<u64> = None;
            for from in read.blocks[at].from.iter().filter(|own| found.contains_key(own)) {
                own = Some(match own {
                    None => *from,
                    Some(mut one) => {
                        let mut two = *from;
                        while one != two {
                            if place[&one] > place[&two] {
                                one = found[&one];
                            } else {
                                two = found[&two];
                            }
                        }
                        one
                    }
                });
            }
            if let Some(own) = own
                && found.insert(*at, own) != Some(own)
            {
                is_new = true;
            }
        }
        if !is_new {
            return found;
        }
    }
}

/// Whether every way to *block* leads through *by*.
fn comes_by(above: &HashMap<u64, u64>, block: u64, by: u64) -> bool {
    let mut at = block;
    loop {
        if at == by {
            return true;
        }
        match above.get(&at) {
            Some(own) if *own != at => at = *own,
            _ => return false,
        }
    }
}
