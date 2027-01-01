//! What one instruction changes, told in formulas: registers, places on the stack, and what is
//! written, called and decided.
use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::decode::{Code, Memory, Operand};
use crate::exe::{Exe, number};
use crate::formula::{Form, How, Id, Kind, Node, One, Place, Pool, Two};

const RSP: usize = 4;
const LONGEST: u32 = 90; // parts of a formula, before it gets a name of its own
const SMALL: usize = 24; // instructions of a function that is read where it is called
const ALL: u64 = 0xFFFF_FFFF;

/// What the last comparison was, for the jumps behind it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flags {
    /// The first less the second, of so many bytes.
    Compared(u8, Id, Id),
    /// Bits: nothing carried.
    Tested(u8, Id),
    /// Something calculated: only zero and sign are known.
    Gives(u8, Id),
    Negated(u8, Id),
    Floats(Form, Id, Id),
    Bit(Id),
    /// The upper half of a product without signs: something is carried over when it is not zero.
    Over(Id),
    /// Zero is set when this holds; the other flags are not known.
    Holds(Id),
    /// They differ by the way that led into this block.
    Ways(u64),
    Unknown,
}

#[derive(Clone, PartialEq)]
pub struct State {
    pub plain: [Id; 16],
    pub vectors: [Id; 16],
    pub flags: Flags,
    /// The registers that were written since the last call, xmm0 from bit 16 on.
    pub set: u32,
    /// By place, from where the stack's pointer was at the start.
    pub stack: BTreeMap<i32, (Kind, Id)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Known(u64),
    Read(Id),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Store {
        at: u64,
        to: Id,
        kind: Kind,
        value: Id,
    },
    /// The same on its own stack.
    Own {
        at: u64,
        to: i32,
        kind: Kind,
        value: Id,
    },
    /// rcx, rdx, r8, r9, then xmm0 to xmm3, which of them were written since the call before, and what stands on the
    /// stack behind them.
    Call {
        at: u64,
        target: Target,
        given: [Id; 8],
        set: [bool; 8],
        more: Vec<Id>,
    },
    /// A formula gets a name, as what it takes may change now.
    Keeps {
        at: u64,
        what: Id,
    },
    /// Many bytes at once: from where, or the value that fills them.
    Copies {
        at: u64,
        to: Id,
        from: Id,
        many: Id,
        size: u8,
        fills: bool,
    },
}

/// Where the code goes on.
pub enum Next {
    On,
    Only(u64),
    Either(Id, u64),
    Read(Id),
    Back,
    Stops,
}

enum Change {
    All,
    Place(Id, Kind),
}

pub struct Lifter<'a> {
    pub exe: &'a Exe,
    pub pool: Pool,
    pub events: Vec<Event>,
    /// Instructions without a rule here.
    pub unread: BTreeSet<u64>,
    /// The small functions that were read where they are called.
    pub inside: BTreeSet<u64>,
    /// The place of the instruction that is read now; in a small function that of its call.
    pub now: u64,
    /// By what is read from memory the one instruction that reads it; None: several do.
    pub read_by: HashMap<Id, Option<u64>>,
    /// What each instruction loads; of a loop, what it does when the values have come to rest.
    pub loads: HashMap<u64, Id>,
    /// The conditions that were asked for where the flags differ by the way one came: by the block
    /// and the number of the condition, the place of the instruction that asked first.
    pub asked: BTreeMap<(u64, u8), u64>,
    /// Places on the stack whose address something else knows.
    known: BTreeSet<i32>,
    small: HashMap<u64, Option<Vec<(u64, Code)>>>,
}

fn size_of(code: &Code, is_byte: bool) -> u8 {
    match (is_byte, code.is_wide, code.prefix) {
        (true, ..) => 1,
        (_, true, _) => 8,
        (_, _, 0x66) => 2,
        _ if code.is_word && !code.is_vex => 2,
        _ => 4,
    }
}

fn form(code: &Code) -> Form {
    match code.prefix {
        0xF3 => Form::Single,
        0xF2 => Form::Double,
        _ if code.is_long => Form::Wide,
        0x66 => Form::Doubles,
        _ => Form::Singles,
    }
}

impl<'a> Lifter<'a> {
    /// *apart*: small functions that are not read where they are called.
    pub fn with(exe: &'a Exe, apart: &[u64]) -> Self {
        let mut own = Self::new(exe);
        own.small.extend(apart.iter().map(|own| (*own, None)));
        own
    }

    pub fn new(exe: &'a Exe) -> Self {
        Self {
            exe,
            pool: Pool::default(),
            events: Vec::new(),
            unread: BTreeSet::new(),
            inside: BTreeSet::new(),
            now: 0,
            read_by: HashMap::new(),
            loads: HashMap::new(),
            asked: BTreeMap::new(),
            known: BTreeSet::new(),
            small: HashMap::new(),
        }
    }

    /// How many places on the stack are known to others by now.
    pub fn knows(&self) -> usize {
        self.known.len()
    }

    pub fn at_start(&mut self) -> State {
        let mut plain = std::array::from_fn(|one| self.pool.add(Node::Given(one as u8)));
        plain[RSP] = self.pool.add(Node::Stack(0));
        let vectors = std::array::from_fn(|one| self.pool.add(Node::Given(16 + one as u8)));
        State { plain, vectors, flags: Flags::Unknown, set: 0, stack: BTreeMap::new() }
    }

    /// The number of so many bytes at *address*, when nobody writes there.
    pub fn constant(&self, address: Id, size: usize) -> Option<u64> {
        let address = self.pool.is_number(address)?;
        let own = self.exe.section(address).filter(|own| own.is_code || !own.is_writable)?;
        let at = (address - own.start) as usize + own.offset;
        let bytes = self.exe.data.get(at..at + size)?;
        Some(bytes.iter().rev().fold(0, |value, byte| value << 8 | u64::from(*byte)))
    }

    fn address(&mut self, state: &State, memory: &Memory, code: &Code, next: u64) -> Id {
        let mut place = match (memory.is_relative, memory.base) {
            (true, _) => self.pool.number(next),
            (_, Some(base)) => state.plain[usize::from(base)],
            _ => self.pool.number(0),
        };
        if let Some((index, shift)) = memory.index {
            let index = self.pool.product(state.plain[usize::from(index)], 1 << shift);
            place = self.pool.sum(place, index);
        }
        place = self.pool.plus(place, memory.offset.into());
        if code.is_thread { self.pool.one(One::Thread, place) } else { place }
    }

    /// What stands at an address; of the stack what was put there.
    pub fn take(&mut self, state: &State, address: Id, kind: Kind) -> Id {
        if let Node::Stack(place) = self.pool.node(address)
            && let Some(own) = self.on_stack(state, place, kind)
        {
            return own;
        }
        let own = self.pool.load(address, kind);
        self.reads(own);
        self.loads.insert(self.now, own);
        for at in 0..kind.size().min(16) as usize / 4 {
            let part = self.pool.lane(own, at);
            self.reads(part);
            if at % 2 == 0 {
                let part = self.pool.half(own, at / 2);
                self.reads(part);
            }
        }
        own
    }

    fn reads(&mut self, own: Id) {
        let now = self.now;
        let by = self.read_by.entry(own).or_insert(Some(now));
        if *by != Some(now) {
            *by = None;
        }
    }

    fn on_stack(&mut self, state: &State, place: i32, kind: Kind) -> Option<Id> {
        let size = kind.size();
        let before = state.stack.range(..=place).next_back();
        if let Some((from, (own, value))) = before
            && i64::from(place - from) < own.size()
        {
            let far = i64::from(place - from);
            if far + size <= own.size() {
                return match (far, size) {
                    (0, _) if size == own.size() => Some(*value),
                    (0, 1..=4) if own.size() <= 8 => Some(self.pool.low(*value, size as u8)),
                    (0..16, 4) if far % 4 == 0 => Some(self.pool.lane(*value, far as usize / 4)),
                    (0 | 8, 8) if own.size() >= 16 => {
                        Some(self.pool.half(*value, far as usize / 8))
                    }
                    (0, 16) => Some(*value),
                    _ => None,
                };
            }
        }
        match size {
            // Put together from its parts.
            8 if place >= 0x28
                && place & 7 == 0
                && state.stack.range(place..place + 8).next().is_none() =>
            {
                Some(self.pool.add(Node::GivenOn(place)))
            }
            8 => {
                let one = self.on_stack(state, place, Kind::Float)?;
                let two = self.on_stack(state, place + 4, Kind::Float)?;
                match (self.pool.is_number(one), self.pool.is_number(two)) {
                    (Some(one), Some(two)) => Some(self.pool.number(one | two << 32)),
                    _ => Some(self.pool.pair(one, two)),
                }
            }
            16 => {
                let mut all = [0; 4];
                for (at, own) in all.iter_mut().enumerate() {
                    *own = self.on_stack(state, place + 4 * at as i32, Kind::Float)?;
                }
                Some(self.pool.lanes(all))
            }
            _ => {
                let end = place + size as i32;
                let is_free = state.stack.range(place..end).next().is_none();
                (place >= 0x28 && is_free && size <= 8 && (place & 7) + size as i32 <= 8).then(
                    || {
                        let own = self.pool.add(Node::GivenOn(place & !7));
                        // Not from its first byte: the bytes above are what is read.
                        let own = match place & 7 {
                            0 => own,
                            far => {
                                let by = self.pool.number(8 * far as u64);
                                self.pool.two(Two::Right, own, by)
                            }
                        };
                        self.pool.low(own, size as u8)
                    },
                )
            }
        }
    }

    /// Something is written to an address.
    pub fn give(&mut self, state: &mut State, at: u64, address: Id, kind: Kind, value: Id) {
        let value = match kind.size() {
            16.. => value,
            size => self.pool.low(value, size as u8),
        };
        if let Some(place) = self.pool.stack_in(value) {
            self.known.insert(place);
        }
        let Node::Stack(place) = self.pool.node(address) else {
            self.keep(state, at, &Change::Place(address, kind));
            self.events.push(Event::Store { at, to: address, kind, value });
            return;
        };
        let end = place + kind.size() as i32;
        let touched: Vec<_> = state
            .stack
            .range(place - 31..end)
            .filter(|(from, own)| *from + own.0.size() as i32 > place)
            .map(|(from, own)| (*from, *own))
            .collect();
        for (from, (own, value)) in touched {
            state.stack.remove(&from);
            // The parts beside it stay.
            for part in (0..own.size().min(16) as i32).step_by(4).filter(|_| own.size() >= 8) {
                if from + part + 4 <= place || from + part >= end {
                    let one = self.pool.lane(value, part as usize / 4);
                    state.stack.insert(from + part, (Kind::Float, one));
                }
            }
        }
        state.stack.insert(place, (kind, value));
        self.events.push(Event::Own { at, to: place, kind, value });
    }

    /// Everything that is held and takes something from memory that may change now gets a name.
    fn keep(&mut self, state: &mut State, at: u64, change: &Change) {
        let mut own: Vec<Id> = state.plain.iter().chain(&state.vectors).copied().collect();
        own.extend(state.stack.values().map(|own| own.1));
        own.extend(match state.flags {
            Flags::Compared(_, one, two) | Flags::Floats(_, one, two) => vec![one, two],
            Flags::Tested(_, one) | Flags::Gives(_, one) | Flags::Negated(_, one) => vec![one],
            Flags::Bit(one) | Flags::Over(one) | Flags::Holds(one) => vec![one],
            Flags::Ways(_) | Flags::Unknown => Vec::new(),
        });
        own.sort_unstable();
        own.dedup();
        own.retain(|own| self.pool.loads(*own) && self.touched(*own, change));
        if own.is_empty() {
            return;
        }
        let names: HashMap<Id, Id> =
            own.into_iter().map(|own| (own, self.named(own, at))).collect();
        let named = |own: &mut Id| *own = *names.get(own).unwrap_or(own);
        state.plain.iter_mut().chain(&mut state.vectors).for_each(named);
        state.stack.values_mut().for_each(|own| named(&mut own.1));
        match &mut state.flags {
            Flags::Compared(_, one, two) | Flags::Floats(_, one, two) => {
                named(one);
                named(two);
            }
            Flags::Tested(_, one) | Flags::Gives(_, one) | Flags::Negated(_, one) => named(one),
            Flags::Bit(one) | Flags::Over(one) | Flags::Holds(one) => named(one),
            Flags::Ways(_) | Flags::Unknown => {}
        }
    }

    /// The formula under a name that it has from here on. Numbers that are added stay outside.
    fn named(&mut self, id: Id, at: u64) -> Id {
        let (own, more) = self.pool.split(id);
        let what = self.pool.add(Node::Kept(own, at));
        self.events.push(Event::Keeps { at, what });
        self.pool.plus(what, more)
    }

    fn touched(&self, id: Id, change: &Change) -> bool {
        if !self.pool.loads(id) {
            return false;
        }
        if let Node::Load(address, kind) = self.pool.node(id)
            && self.constant(address, 1).is_none()
            && self.is_meant(address, kind, change)
        {
            return true;
        }
        !matches!(self.pool.node(id), Node::Kept(..))
            && self.pool.parts(id).any(|own| self.touched(own, change))
    }

    fn is_meant(&self, address: Id, kind: Kind, change: &Change) -> bool {
        let Change::Place(to, size) = change else { return true };
        let ((one, first), (two, second)) = (self.pool.split(address), self.pool.split(*to));
        let is_own = |id| matches!(self.pool.node(id), Node::Stack(_));
        if one == two
            || matches!(
                (self.pool.node(one), self.pool.node(two)),
                (Node::Number(_), Node::Number(_))
            )
        {
            let from = |id: Id, more: i64| self.pool.is_number(id).unwrap_or(0) as i64 + more;
            let (first, second) = (from(one, first), from(two, second));
            return first < second + size.size() && second < first + kind.size();
        }
        !is_own(one) && !is_own(two) && kind.size() == size.size()
    }

    fn register(&mut self, state: &State, code: &Code, own: u8, size: u8) -> Id {
        if size == 1 && !code.has_rex && (4..8).contains(&own) {
            return self.pool.one(One::Second, state.plain[usize::from(own) - 4]);
        }
        self.pool.low(state.plain[usize::from(own)], size)
    }

    fn set(&mut self, state: &mut State, at: u64, code: &Code, own: u8, size: u8, value: Id) {
        if size == 1 && !code.has_rex && (4..8).contains(&own) {
            state.plain[usize::from(own) - 4] = self.pool.add(Node::Lost(at, own - 4));
            return;
        }
        let place = usize::from(own);
        state.set |= 1 << own;
        let mut value = match size {
            8 => value,
            4 => self.pool.low(value, 4),
            _ => self.pool.two(Two::Put(size), state.plain[place], value),
        };
        if self.pool.size(value) > LONGEST {
            value = self.named(value, at);
        }
        state.plain[place] = value;
    }

    fn set_vector(&mut self, state: &mut State, at: u64, own: u8, value: Id) {
        let is_long = self.pool.size(value) > LONGEST;
        state.set |= 1 << (16 + own);
        state.vectors[usize::from(own)] = if is_long { self.named(value, at) } else { value };
    }

    fn get(&mut self, state: &State, code: &Code, place: Operand, size: u8, next: u64) -> Id {
        match place {
            Operand::Register(own) => self.register(state, code, own, size),
            Operand::Memory(memory) => {
                let address = self.address(state, &memory, code, next);
                self.take(state, address, Kind::whole(size))
            }
        }
    }

    fn put(
        &mut self,
        state: &mut State,
        at: u64,
        code: &Code,
        place: Operand,
        size: u8,
        value: Id,
    ) {
        match place {
            Operand::Register(own) => self.set(state, at, code, own, size, value),
            Operand::Memory(memory) => {
                let address = self.address(state, &memory, code, at + code.length as u64);
                self.give(state, at, address, Kind::whole(size), value);
            }
        }
    }

    /// A float of a register or of memory; packed ones whole.
    fn float(&mut self, state: &State, code: &Code, place: Operand, form: Form, next: u64) -> Id {
        match place {
            Operand::Register(own) => self.of_vector(state.vectors[usize::from(own)], form),
            Operand::Memory(memory) => {
                let address = self.address(state, &memory, code, next);
                let kind = match form {
                    Form::Single => Kind::Float,
                    Form::Double => Kind::Double,
                    Form::Wide => Kind::Eight,
                    _ => Kind::Four,
                };
                self.take(state, address, kind)
            }
        }
    }

    fn of_vector(&mut self, own: Id, form: Form) -> Id {
        match form {
            Form::Single => self.pool.lane(own, 0),
            Form::Double => self.pool.half(own, 0),
            _ => own,
        }
    }

    /// Whether the jump of that number is taken.
    pub fn when(&mut self, state: &State, at: u64, number: u8) -> Id {
        use How::{Above, AtLeast, AtMost, Below, Equal, Less, More, NotAbove, NotBelow, Other};
        let (is_not, kind) = (number & 1 == 1, number >> 1 & 7);
        let choose = |one: How, other: How| if is_not { other } else { one };
        let zero = self.pool.number(0);
        let flags = match state.flags {
            // By the way one came: every way tells by itself whether it is so.
            Flags::Ways(block) => {
                self.asked.entry((block, number)).or_insert(at);
                return self.pool.add(Node::Joined(block, Place::When(number)));
            }
            Flags::Holds(one) if kind == 2 => {
                return if is_not { self.compared(Equal, 1, one, zero) } else { one };
            }
            // The flags of a negation are those of zero less the number.
            Flags::Negated(size, one) if kind > 2 => Flags::Compared(size, zero, one),
            own => own,
        };
        let own = match (flags, kind) {
            (Flags::Over(one), 0 | 1) => Some((choose(Other, Equal), 8, one, zero)),
            (Flags::Compared(size, one, two), 1) => Some((choose(Below, NotBelow), size, one, two)),
            (Flags::Compared(size, one, two), 2) => Some((choose(Equal, Other), size, one, two)),
            (Flags::Compared(size, one, two), 3) => Some((choose(NotAbove, Above), size, one, two)),
            (Flags::Compared(size, one, two), 4) => {
                let less = self.pool.less(one, two);
                Some((choose(Less, AtLeast), size, less, zero))
            }
            (Flags::Compared(size, one, two), 6) => Some((choose(Less, AtLeast), size, one, two)),
            (Flags::Compared(size, one, two), 7) => Some((choose(AtMost, More), size, one, two)),
            (Flags::Tested(size, one), 2 | 3) => Some((choose(Equal, Other), size, one, zero)),
            (Flags::Tested(size, one), 4 | 6) => Some((choose(Less, AtLeast), size, one, zero)),
            (Flags::Tested(size, one), 7) => Some((choose(AtMost, More), size, one, zero)),
            (Flags::Gives(size, one) | Flags::Negated(size, one), 2) => {
                Some((choose(Equal, Other), size, one, zero))
            }
            // Only its sign: whether a sum ran over is not known, so "less" and "more" are not.
            (Flags::Gives(size, one), 4) => Some((choose(Less, AtLeast), size, one, zero)),
            (Flags::Negated(size, one), 1) => Some((choose(Other, Equal), size, one, zero)),
            (Flags::Bit(one), 1) => Some((choose(Other, Equal), 1, one, zero)),
            (Flags::Floats(form, one, two), 1 | 2 | 3 | 5) => {
                let how = match kind {
                    1 => choose(Below, NotBelow),
                    2 => choose(Equal, Other),
                    3 => choose(NotAbove, Above),
                    _ => choose(Less, AtLeast),
                };
                return self.floats(how, form, one, two);
            }
            _ => None,
        };
        match own {
            Some((how, size, one, two)) => self.compared(how, size, one, two),
            None => {
                self.unread.insert(at);
                self.pool.add(Node::Lost(at, 32 + number))
            }
        }
    }

    fn known_float(&self, id: Id) -> Option<f32> {
        match self.pool.node(id) {
            Node::Number(own) => Some(f32::from_bits(own as u32)),
            Node::Load(address, kind) if kind.size() == 4 => {
                self.constant(address, 4).map(|own| f32::from_bits(own as u32))
            }
            Node::One(One::Abs(Form::Single), own) => self.known_float(own).map(f32::abs),
            Node::One(One::Negative(Form::Single), own) => self.known_float(own).map(|own| -own),
            _ => None,
        }
    }

    /// `Less` stands for: one of them is no number.
    fn floats(&mut self, how: How, form: Form, one: Id, two: Id) -> Id {
        if let (Some(left), Some(right), Form::Single) =
            (self.known_float(one), self.known_float(two), form)
        {
            let is_so = match how {
                How::Equal => left == right,
                How::Other => left != right,
                How::Above => left > right,
                How::NotAbove => left.partial_cmp(&right).is_none_or(|own| own.is_le()),
                How::NotBelow => left >= right,
                How::Below => left.partial_cmp(&right).is_none_or(|own| own.is_lt()),
                How::Less => left.is_nan() || right.is_nan(),
                _ => !left.is_nan() && !right.is_nan(),
            };
            return self.pool.number(is_so.into());
        }
        self.pool.add(Node::Floats(how, form, one, two))
    }

    fn compared(&mut self, how: How, size: u8, one: Id, two: Id) -> Id {
        let is_equal = matches!(how, How::Equal | How::Other);
        if let (Some(left), Some(right), true) =
            (self.pool.is_number(one), self.pool.is_number(two), is_equal)
        {
            return self.pool.number(((left == right) == (how == How::Equal)).into());
        }
        // Whether a condition is so that was made a number before.
        if self.pool.is_number(two) == Some(0) && is_equal {
            let inside = self.pool.node(one);
            if let Node::Is(own, size, left, right) = inside {
                let own = if how == How::Other { own } else { opposite(own) };
                return self.pool.add(Node::Is(own, size, left, right));
            }
            if let Node::Floats(own, form, left, right) = inside {
                let own = if how == How::Other { own } else { opposite(own) };
                return self.pool.add(Node::Floats(own, form, left, right));
            }
        }
        // x + 1 == 3, and x - y == 0
        if let (Some(value), true) = (self.pool.is_number(two), is_equal) {
            let (own, more) = self.pool.split(self.pool.uncut(one, size));
            let value = value.wrapping_sub(more as u64) & (u64::MAX >> (64 - 8 * u32::from(size)));
            if let (Node::Two(Two::Add, left, right), 0) = (self.pool.node(own), value)
                && let Node::One(One::Minus, right) = self.pool.node(self.pool.uncut(right, size))
            {
                let (left, right) = (self.pool.uncut(left, size), self.pool.uncut(right, size));
                return self.pool.add(Node::Is(how, size, left, right));
            }
            if more != 0 {
                let (own, value) = (self.pool.low(own, size), self.pool.number(value));
                return self.pool.add(Node::Is(how, size, own, value));
            }
        }
        self.pool.add(Node::Is(how, size, one, two))
    }

    fn choice(&mut self, when: Id, one: Id, two: Id) -> Id {
        match self.pool.is_number(when) {
            _ if one == two => one,
            Some(0) => two,
            Some(_) => one,
            None => self.pool.add(Node::Choice(when, one, two)),
        }
    }

    /// A call: what it is given, and what is no longer known behind it. *keeps*: it leaves rax as it
    /// is, as the function does that touches the pages of a big frame.
    fn call(&mut self, state: &mut State, at: u64, target: Target, keeps: bool) {
        if let Target::Known(own) = target
            && !keeps
            && self.is_read_there(state, own)
        {
            return;
        }
        let registers = [1, 2, 8, 9].map(|own: usize| state.plain[own]);
        let mut given = [0; 8];
        given[..4].copy_from_slice(&registers);
        for (at, own) in given[4..].iter_mut().enumerate() {
            *own = self.of_vector(state.vectors[at], Form::Single);
        }
        let set = [1, 2, 8, 9, 16, 17, 18, 19].map(|own: u32| state.set >> own & 1 == 1);
        let mut more = Vec::new();
        if let Node::Stack(top) = self.pool.node(state.plain[RSP]) {
            let own = |at: i32| state.stack.get(&(top + 0x20 + 8 * at)).map(|own| own.1);
            more.extend((0..12).map_while(own));
        }
        let mut open: BTreeSet<i32> = self.known.clone();
        for own in registers.iter().chain(&more) {
            if let Some(place) = self.pool.stack_in(*own) {
                open.insert(place);
            }
        }
        self.keep(state, at, &Change::All);
        self.events.push(Event::Call { at, target, given, set, more });
        state.set = 0;
        if let Some(first) = open.first() {
            let is_saved =
                |id: Id| matches!(self.pool.node(id), Node::Given(3..=7 | 12..=15 | 22..));
            state.stack.retain(|place, own| place < first || is_saved(own.1));
        }
        for own in [0_u8, 1, 2, 8, 9, 10, 11].into_iter().filter(|own| *own != 0 || !keeps) {
            let node = if own == 0 { Node::Back(at, 0) } else { Node::Lost(at, own) };
            state.plain[usize::from(own)] = self.pool.add(node);
        }
        for own in 0..6 {
            let node = if own == 0 { Node::Back(at, 16) } else { Node::Lost(at, 16 + own) };
            state.vectors[usize::from(own)] = self.pool.add(node);
        }
        state.flags = Flags::Unknown;
    }

    /// A jump into another function.
    pub fn leaves(&mut self, state: &mut State, at: u64, target: Target) {
        self.call(state, at, target, false);
    }

    /// Is the called function so small that only its result counts? Then it is worked out here.
    fn is_read_there(&mut self, state: &mut State, target: u64) -> bool {
        let target = self.exe.jump(target).unwrap_or(target);
        if !self.small.contains_key(&target) {
            let own = self.straight(target);
            self.small.insert(target, own);
        }
        let Some(Some(list)) = self.small.get(&target).cloned() else { return false };
        let (events, unread) = (self.events.len(), self.unread.len());
        let mut own = state.clone();
        own.plain[RSP] = self.pool.plus(own.plain[RSP], -8);
        for (at, code) in &list {
            self.step(&mut own, *at, code, false);
        }
        let is_quiet = |own: &Event| matches!(own, Event::Own { .. });
        if self.unread.len() != unread || !self.events[events..].iter().all(is_quiet) {
            self.events.truncate(events);
            return false;
        }
        self.events.truncate(events);
        own.plain[RSP] = state.plain[RSP];
        own.set = 0;
        *state = own;
        self.inside.insert(target);
        true
    }

    /// The instructions of a function up to its end, when it only goes straight on and calls nothing.
    fn straight(&self, start: u64) -> Option<Vec<(u64, Code)>> {
        let mut found = Vec::new();
        let mut at = self.exe.offset(start).filter(|_| self.exe.in_code(start))?;
        let first = at;
        loop {
            let code = Code::read(self.exe.data.get(at..)?)?;
            let is_plain = code.map == 0 && !code.is_vex;
            if is_plain && code.opcode == 0xC3 {
                return Some(found);
            }
            let is_away = is_plain
                && (matches!(code.opcode, 0x70..=0x7F | 0xC2 | 0xCC | 0xE0..=0xEB)
                    || code.opcode == 0xFF && matches!(code.reg & 7, 2..=5))
                || code.map == 1 && !code.is_vex && matches!(code.opcode, 0x0B | 0x80..=0x8F);
            if is_away || found.len() >= SMALL {
                return None;
            }
            found.push((start + (at - first) as u64, code));
            at += code.length;
        }
    }

    /// Goes one instruction on. *keeps*: see `call`.
    pub fn step(&mut self, state: &mut State, at: u64, code: &Code, keeps: bool) -> Next {
        let next = at + code.length as u64;
        let there = next.wrapping_add_signed(code.value);
        if code.is_vex || code.map != 0 {
            if !code.is_vex && code.map == 1 {
                match code.opcode {
                    0x80..=0x8F => {
                        return Next::Either(self.when(state, at, code.opcode & 15), there);
                    }
                    0x0B => return Next::Stops,
                    _ => {}
                }
                if self.wide(state, at, code, next) {
                    return Next::On;
                }
            }
            self.vector(state, at, code, next);
            return Next::On;
        }
        match (code.opcode, code.reg & 7) {
            (0x70..=0x7F, _) => return Next::Either(self.when(state, at, code.opcode & 15), there),
            (0xE8, _) => self.call(state, at, Target::Known(there), keeps),
            (0xE9 | 0xEB, _) => return Next::Only(there),
            (0xFF, 2 | 4) => {
                let Some(place) = code.place else { return Next::Stops };
                let own = self.get(state, code, place, 8, next);
                if code.reg & 7 == 4 {
                    return Next::Read(own);
                }
                let known = match self.pool.node(own) {
                    Node::Number(own) => Some(own),
                    Node::Load(address, _) => {
                        self.constant(address, 8).filter(|own| self.exe.in_code(*own))
                    }
                    _ => None,
                };
                self.call(state, at, known.map_or(Target::Read(own), Target::Known), false);
            }
            (0xC2 | 0xC3, _) => return Next::Back,
            (0xCC, _) => return Next::Stops,
            _ => self.plain(state, at, code, next),
        }
        Next::On
    }

    fn arithmetic(
        &mut self,
        state: &mut State,
        kind: u8,
        size: u8,
        one: Id,
        two: Id,
    ) -> Option<Id> {
        let carried = |own: &mut Self, state: &State| {
            let (when, one) = (own.when(state, 0, 2), own.pool.number(1));
            let zero = own.pool.number(0);
            own.choice(when, one, zero)
        };
        let own = match kind {
            0 => self.pool.sum(one, two),
            1 => self.pool.two(Two::Or, one, two),
            2 => {
                let more = carried(self, state);
                let own = self.pool.sum(one, two);
                self.pool.sum(own, more)
            }
            3 => {
                let more = carried(self, state);
                let own = self.pool.less(one, two);
                self.pool.less(own, more)
            }
            4 => self.pool.two(Two::And, one, two),
            5 | 7 => self.pool.less(one, two),
            _ if one == two => self.pool.number(0),
            _ => self.pool.two(Two::Xor, one, two),
        };
        let own = if size == 8 && matches!(kind, 0 | 5) { self.pool.divided(own, 8) } else { own };
        let own = self.pool.low(own, size);
        state.flags = match kind {
            5 | 7 => Flags::Compared(size, one, two),
            1 | 4 | 6 => Flags::Tested(size, own),
            _ => Flags::Gives(size, own),
        };
        (kind != 7).then_some(own)
    }

    fn shifted(&mut self, state: &mut State, kind: u8, size: u8, own: Id, by: Id) -> Id {
        let bits = 8 * u64::from(size);
        let by = match self.pool.is_number(by) {
            Some(by) => self.pool.number(by & if size == 8 { 63 } else { 31 }),
            None => self.pool.low(by, 1),
        };
        let given = match kind {
            0 | 1 if self.pool.is_number(by).is_some() => {
                // A turn: both parts beside each other.
                let left = self.pool.is_number(by).unwrap_or(0) % bits;
                let left = if kind == 0 { left } else { bits - left };
                let (up, down) = (self.pool.number(left), self.pool.number(bits - left));
                let (up, down) =
                    (self.pool.two(Two::Left, own, up), self.pool.two(Two::Right, own, down));
                self.pool.two(Two::Or, up, down)
            }
            4 | 6 => self.pool.two(Two::Left, own, by),
            5 => self.pool.two(Two::Right, own, by),
            7 => {
                let own = self.pool.signed(own, size);
                self.pool.two(Two::SignedRight, own, by)
            }
            _ => self.pool.two(Two::Raw(0, 0xC0 + kind, size, 0), own, by),
        };
        let given = self.pool.low(given, size);
        state.flags = Flags::Gives(size, given);
        given
    }

    /// The one-byte opcodes that do not jump.
    fn plain(&mut self, state: &mut State, at: u64, code: &Code, next: u64) {
        let is_byte = match code.opcode {
            0x00..=0x3F => code.opcode & 1 == 0,
            0x80 | 0x84 | 0x86 | 0x88 | 0x8A | 0xA8 | 0xB0..=0xB7 | 0xC0 | 0xC6 => true,
            0xD0 | 0xD2 | 0xF6 | 0xFE | 0xA4 | 0xAA => true,
            _ => false,
        };
        let size = size_of(code, is_byte);
        let own = code.reg;
        let value = self.pool.number(code.value as u64);
        let Some(place) = code.place else {
            match code.opcode {
                0x00..=0x3F => {
                    let (one, two) =
                        (self.register(state, code, 0, size), self.pool.low(value, size));
                    if let Some(given) = self.arithmetic(state, code.opcode >> 3, size, one, two) {
                        self.set(state, at, code, 0, size, given);
                    }
                }
                0x50..=0x57 => self.push(state, at, state.plain[usize::from(own)]),
                0x58..=0x5F => {
                    let top = state.plain[RSP];
                    let given = self.take(state, top, Kind::Long);
                    state.plain[RSP] = self.pool.plus(top, 8);
                    self.set(state, at, code, own, 8, given);
                }
                0x68 | 0x6A => self.push(state, at, value),
                0x90 if own == 0 => {}
                0x90..=0x97 => state.plain.swap(0, own.into()),
                0x98 => {
                    let given = self.pool.signed(state.plain[0], size / 2);
                    self.set(state, at, code, 0, size, given);
                }
                0x99 => {
                    let given = self.pool.signed(state.plain[0], size);
                    let by = self.pool.number(8 * u64::from(size) - 1);
                    let given = self.pool.two(Two::SignedRight, given, by);
                    self.set(state, at, code, 2, size, given);
                }
                0xA4 | 0xA5 | 0xAA | 0xAB => {
                    let fills = code.opcode >= 0xAA;
                    let one = self.pool.number(1);
                    let many = if code.prefix == 0xF3 { state.plain[1] } else { one };
                    let (to, from) = (state.plain[7], state.plain[if fills { 0 } else { 6 }]);
                    self.keep(state, at, &Change::All);
                    self.events.push(Event::Copies { at, to, from, many, size, fills });
                    if let Node::Stack(first) = self.pool.node(to) {
                        state.stack.retain(|place, _| *place < first);
                    }
                    // A fill leaves rsi alone; after a repeat nothing is left to count.
                    for own in if fills { &[7][..] } else { &[6, 7][..] } {
                        state.plain[usize::from(*own)] = self.pool.add(Node::Lost(at, *own));
                    }
                    if code.prefix == 0xF3 {
                        state.plain[1] = self.pool.number(0);
                    }
                }
                0xA8 | 0xA9 => {
                    let one = self.register(state, code, 0, size);
                    let given = self.pool.two(Two::And, one, value);
                    state.flags = Flags::Tested(size, self.pool.low(given, size));
                }
                0xB0..=0xB7 => self.set(state, at, code, own, 1, value),
                0xB8..=0xBF => self.set(state, at, code, own, size, value),
                0xC9 => {
                    let top = state.plain[5];
                    state.plain[5] = self.take(state, top, Kind::Long);
                    state.plain[RSP] = self.pool.plus(top, 8);
                }
                0x9B | 0xF8..=0xFD => {}
                _ => {
                    self.unread.insert(at);
                }
            }
            return;
        };
        match code.opcode {
            0x00..=0x3F => {
                let there = self.get(state, code, place, size, next);
                let mine = self.register(state, code, own, size);
                let (one, two) = if code.opcode & 2 == 0 { (there, mine) } else { (mine, there) };
                let kind = code.opcode >> 3;
                if (kind, own, size) == (3, own, size) && place == Operand::Register(own) {
                    // sbb of a register with itself: all bits when something was carried
                    let when = self.when(state, at, 2);
                    let (all, zero) = (self.pool.number(u64::MAX), self.pool.number(0));
                    let given = self.choice(when, all, zero);
                    self.set(state, at, code, own, size, given);
                    return;
                }
                if let Some(given) = self.arithmetic(state, kind, size, one, two) {
                    let to = if code.opcode & 2 == 0 { place } else { Operand::Register(own) };
                    self.put(state, at, code, to, size, given);
                }
            }
            0x63 => {
                let there = self.get(state, code, place, 4, next);
                let given = self.pool.signed(there, 4);
                self.set(state, at, code, own, size, given);
            }
            0x69 | 0x6B => {
                let there = self.get(state, code, place, size, next);
                let given = self.pool.product(there, code.value as u64);
                self.set(state, at, code, own, size, given);
                state.flags = Flags::Unknown;
            }
            0x80 | 0x81 | 0x83 => {
                let there = self.get(state, code, place, size, next);
                let two = self.pool.low(value, size);
                let is_frame = place == Operand::Register(RSP as u8) && own & 7 == 4;
                if let Some(given) = self.arithmetic(state, own & 7, size, there, two)
                    && !is_frame
                {
                    self.put(state, at, code, place, size, given);
                }
            }
            0x84 | 0x85 => {
                let one = self.get(state, code, place, size, next);
                let two = self.register(state, code, own, size);
                let given = self.pool.two(Two::And, one, two);
                state.flags = Flags::Tested(size, given);
            }
            0x86 | 0x87 => {
                let there = self.get(state, code, place, size, next);
                let mine = self.register(state, code, own, size);
                let there = if self.pool.loads(there) { self.named(there, at) } else { there };
                self.put(state, at, code, place, size, mine);
                self.set(state, at, code, own, size, there);
            }
            0x88 | 0x89 => {
                let mine = self.register(state, code, own, size);
                self.put(state, at, code, place, size, mine);
            }
            0x8A | 0x8B => {
                let there = self.get(state, code, place, size, next);
                self.set(state, at, code, own, size, there);
            }
            0x8D => {
                if let Operand::Memory(memory) = place {
                    let given = self.address(state, &memory, code, next);
                    self.set(state, at, code, own, size, given);
                }
            }
            0x8F => {
                let top = state.plain[RSP];
                let given = self.take(state, top, Kind::Long);
                state.plain[RSP] = self.pool.plus(top, 8);
                self.put(state, at, code, place, 8, given);
            }
            0xC0 | 0xC1 | 0xD0..=0xD3 => {
                let there = self.get(state, code, place, size, next);
                let by = match code.opcode {
                    0xC0 | 0xC1 => self.pool.number(code.value as u64 & 0xFF),
                    0xD0 | 0xD1 => self.pool.number(1),
                    _ => state.plain[1],
                };
                let given = self.shifted(state, own & 7, size, there, by);
                self.put(state, at, code, place, size, given);
            }
            0xC6 | 0xC7 => self.put(state, at, code, place, size, value),
            0xF6 | 0xF7 => self.group(state, at, code, place, size, next),
            0xFE | 0xFF if own & 7 < 2 => {
                let there = self.get(state, code, place, size, next);
                let given = self.pool.plus(there, if own & 7 == 0 { 1 } else { -1 });
                let given = self.pool.low(given, size);
                self.put(state, at, code, place, size, given);
                state.flags = Flags::Gives(size, given);
            }
            0xFF if own & 7 == 6 => {
                let there = self.get(state, code, place, 8, next);
                self.push(state, at, there);
            }
            _ => {
                self.unread.insert(at);
            }
        }
    }

    fn push(&mut self, state: &mut State, at: u64, value: Id) {
        let top = self.pool.plus(state.plain[RSP], -8);
        state.plain[RSP] = top;
        self.give(state, at, top, Kind::Long, value);
    }

    /// test, not, neg, mul, imul, div, idiv
    fn group(
        &mut self,
        state: &mut State,
        at: u64,
        code: &Code,
        place: Operand,
        size: u8,
        next: u64,
    ) {
        let there = self.get(state, code, place, size, next);
        match code.reg & 7 {
            0 | 1 => {
                let value = self.pool.number(code.value as u64);
                let given = self.pool.two(Two::And, there, value);
                state.flags = Flags::Tested(size, self.pool.low(given, size));
            }
            2 => {
                let given = self.pool.one(One::Not, there);
                self.put(state, at, code, place, size, given);
            }
            3 => {
                let given = self.pool.one(One::Minus, there);
                self.put(state, at, code, place, size, given);
                state.flags = Flags::Negated(size, there);
            }
            kind @ (4 | 5) if size >= 4 => {
                let is_signed = kind == 5;
                let mine = self.register(state, code, 0, size);
                let high = if size == 4 {
                    let (one, two) = match is_signed {
                        true => (self.pool.signed(mine, 4), self.pool.signed(there, 4)),
                        false => (mine, there),
                    };
                    let whole = self.pool.two(Two::Times, one, two);
                    let by = self.pool.number(32);
                    let high = self.pool.two(Two::Right, whole, by);
                    self.set(state, at, code, 0, 4, whole);
                    self.set(state, at, code, 2, 4, high);
                    high
                } else {
                    let (whole, high) = (
                        self.pool.two(Two::Times, mine, there),
                        self.pool.two(Two::High(is_signed), mine, there),
                    );
                    self.set(state, at, code, 0, 8, whole);
                    self.set(state, at, code, 2, 8, high);
                    high
                };
                state.flags = if is_signed { Flags::Unknown } else { Flags::Over(high) };
            }
            kind @ (6 | 7) if size >= 4 => {
                let mine = self.register(state, code, 0, size);
                let upper = self.register(state, code, 2, size);
                let is_signed = kind == 7;
                // A number of twice the size is divided: told only where its upper half is nothing
                // but the sign of the lower one, or zero without signs.
                let spread = self.pool.uncut(upper, size);
                let is_spread = matches!(self.pool.node(spread), Node::Two(Two::SignedRight, ..));
                if if is_signed { !is_spread } else { self.pool.is_number(upper) != Some(0) } {
                    self.unread.insert(at);
                }
                let (one, two) = match is_signed {
                    true => (self.pool.signed(mine, size), self.pool.signed(there, size)),
                    false => (mine, there),
                };
                let (over, rest) = match is_signed {
                    true => (Two::SignedOver, Two::SignedRest),
                    false => (Two::Over, Two::Rest),
                };
                let (over, rest) = (self.pool.two(over, one, two), self.pool.two(rest, one, two));
                self.set(state, at, code, 0, size, over);
                self.set(state, at, code, 2, size, rest);
                state.flags = Flags::Unknown;
            }
            _ => {
                self.unread.insert(at);
                state.plain[0] = self.pool.add(Node::Lost(at, 0));
                state.flags = Flags::Unknown;
            }
        }
    }

    /// Those after 0F that work on plain registers; false: it is none of them.
    fn wide(&mut self, state: &mut State, at: u64, code: &Code, next: u64) -> bool {
        let is_byte = matches!(code.opcode, 0x90..=0x9F | 0xB0 | 0xB6 | 0xBE | 0xC0);
        let size = size_of(code, is_byte);
        let own = code.reg;
        let Some(place) = code.place else {
            match code.opcode {
                0xA2 | 0x31 | 0x01 | 0x05 => {
                    for own in 0..4 {
                        state.plain[usize::from(own)] = self.pool.add(Node::Lost(at, own));
                    }
                }
                0xC8..=0xCF => {
                    let given =
                        self.pool.two(Two::Raw(1, 0xC8, size, 0), state.plain[usize::from(own)], 0);
                    self.set(state, at, code, own, size, given);
                }
                0x77 | 0x08 | 0x09 => {}
                _ => {
                    self.unread.insert(at);
                }
            }
            return true;
        };
        match code.opcode {
            0x0D | 0x18..=0x1F | 0xAE => {}
            0x40..=0x4F => {
                let there = self.get(state, code, place, size, next);
                let mine = self.register(state, code, own, size);
                let when = self.when(state, at, code.opcode & 15);
                let given = self.choice(when, there, mine);
                self.set(state, at, code, own, size, given);
            }
            0x90..=0x9F => {
                let when = self.when(state, at, code.opcode & 15);
                self.put(state, at, code, place, 1, when);
            }
            0xA3 | 0xAB | 0xB3 | 0xBA | 0xBB => {
                let there = self.get(state, code, place, size, next);
                let (kind, by) = match code.opcode {
                    0xBA => (own & 3, self.pool.number(code.value as u64 & 63)),
                    _ => (code.opcode >> 3 & 3, self.register(state, code, own, 1)),
                };
                let one = self.pool.number(1);
                let bit = self.pool.two(Two::Right, there, by);
                let bit = self.pool.two(Two::And, bit, one);
                let mask = match self.pool.is_number(by) {
                    Some(by) => self.pool.number(1 << by),
                    None => self.pool.two(Two::Left, one, by),
                };
                let given = match kind {
                    0 => None,
                    1 => Some(self.pool.two(Two::Or, there, mask)),
                    2 => {
                        let mask = self.pool.one(One::Not, mask);
                        let mask = self.pool.low(mask, size);
                        Some(self.pool.two(Two::And, there, mask))
                    }
                    _ => Some(self.pool.two(Two::Xor, there, mask)),
                };
                if let Some(given) = given {
                    self.put(state, at, code, place, size, given);
                }
                state.flags = Flags::Bit(bit);
            }
            0xAF => {
                let there = self.get(state, code, place, size, next);
                let mine = self.register(state, code, own, size);
                let given = self.pool.two(Two::Times, mine, there);
                self.set(state, at, code, own, size, given);
                state.flags = Flags::Unknown;
            }
            0xB0 | 0xB1 => {
                let there = self.get(state, code, place, size, next);
                let there = self.named(there, at);
                let (mine, new) =
                    (self.register(state, code, 0, size), self.register(state, code, own, size));
                state.flags = Flags::Compared(size, mine, there);
                let when = self.when(state, at, 4);
                let given = self.choice(when, new, there);
                self.put(state, at, code, place, size, given);
                self.set(state, at, code, 0, size, there);
            }
            0xB6 | 0xB7 | 0xBE | 0xBF => {
                let from = if code.opcode & 1 == 0 { 1 } else { 2 };
                let mut there = self.get(state, code, place, from, next);
                if code.opcode >= 0xBE {
                    there = self.pool.signed(there, from);
                }
                self.set(state, at, code, own, size_of(code, false), there);
            }
            0xB8 | 0xBC | 0xBD => {
                let there = self.get(state, code, place, size, next);
                let given = match (code.opcode, code.prefix) {
                    (0xB8, _) => self.pool.one(One::Bits, there),
                    (0xBC, _) => self.pool.one(One::FirstBit, there),
                    (_, 0xF3) => {
                        let last = self.pool.one(One::LastBit, there);
                        let most = self.pool.number(8 * u64::from(size) - 1);
                        self.pool.less(most, last)
                    }
                    _ => self.pool.one(One::LastBit, there),
                };
                self.set(state, at, code, own, size, given);
                state.flags = Flags::Tested(size, there);
            }
            0xC0 | 0xC1 => {
                let there = self.get(state, code, place, size, next);
                let there = self.named(there, at);
                let mine = self.register(state, code, own, size);
                let given = self.pool.sum(there, mine);
                self.put(state, at, code, place, size, given);
                self.set(state, at, code, own, size, there);
                state.flags = Flags::Gives(size, self.pool.low(given, size));
            }
            0xA4 | 0xA5 | 0xAC | 0xAD => {
                let there = self.get(state, code, place, size, next);
                let given = self.pool.two(
                    Two::Raw(1, code.opcode & 0xFE, size, code.value as u8),
                    there,
                    state.plain[usize::from(own)],
                );
                self.put(state, at, code, place, size, given);
                state.flags = Flags::Gives(size, given);
            }
            0xC3 => {
                let mine = self.register(state, code, own, size);
                self.put(state, at, code, place, size, mine);
            }
            0xC7 if code.reg & 7 == 1 && matches!(place, Operand::Memory(_)) => {
                // Compares and swaps two halves at once: rdx:rax with what stands there, for rcx:rbx.
                let Operand::Memory(memory) = place else { return false };
                let upper =
                    Operand::Memory(Memory { offset: memory.offset + i32::from(size), ..memory });
                let low = self.get(state, code, place, size, next);
                let high = self.get(state, code, upper, size, next);
                let (low, high) = (self.named(low, at), self.named(high, at));
                let mine = [0, 2].map(|own| self.register(state, code, own, size));
                let new = [3, 1].map(|own| self.register(state, code, own, size));
                let same = [
                    self.compared(How::Equal, size, mine[0], low),
                    self.compared(How::Equal, size, mine[1], high),
                ];
                let same = self.pool.two(Two::And, same[0], same[1]);
                let given = [self.choice(same, new[0], low), self.choice(same, new[1], high)];
                self.put(state, at, code, place, size, given[0]);
                self.put(state, at, code, upper, size, given[1]);
                self.set(state, at, code, 0, size, low);
                self.set(state, at, code, 2, size, high);
                state.flags = Flags::Holds(same);
            }
            0xC7 => {
                self.unread.insert(at);
                state.plain[0] = self.pool.add(Node::Lost(at, 0));
                state.plain[2] = self.pool.add(Node::Lost(at, 2));
                state.flags = Flags::Unknown;
            }
            _ => return false,
        }
        true
    }

    /// The forms that do not give their result to the vector register that `reg` names, and that
    /// are not worked out here: what they write is marked as lost, and the instruction as unread.
    fn is_beyond(
        &mut self,
        state: &mut State,
        at: u64,
        code: &Code,
        place: Operand,
        next: u64,
    ) -> bool {
        let lost = |own: &mut Self, register: u8| own.pool.add(Node::Lost(at, register));
        match (code.map, code.opcode) {
            // Shifts by a number: `reg` says which one, the vector is the other operand.
            (1, 0x71..=0x73) => {
                let to = match place {
                    Operand::Register(own) if !code.is_vex => own,
                    _ => code.third,
                };
                state.vectors[usize::from(to)] = lost(self, 16 + to);
            }
            // ptest writes only the flags.
            (2, 0x17) => state.flags = Flags::Unknown,
            // blsr and its kin, bzhi, pdep, pext, mulx, bextr: plain registers.
            (2, 0xF3 | 0xF5 | 0xF6) if code.is_vex => {
                let to = if code.opcode == 0xF3 { code.third } else { code.reg };
                state.plain[usize::from(to)] = lost(self, to);
                if code.opcode == 0xF6 {
                    state.plain[usize::from(code.third)] = lost(self, code.third);
                } else {
                    state.flags = Flags::Unknown;
                }
            }
            (2, 0xF7) if code.is_vex && code.prefix == 0 => {
                state.plain[usize::from(code.reg)] = lost(self, code.reg);
                state.flags = Flags::Unknown;
            }
            // The comparisons that only the VEX form has.
            (1, 0xC2) if code.is_vex && code.value as u8 > 7 => {
                state.vectors[usize::from(code.reg)] = lost(self, 16 + code.reg);
            }
            (3, 0xF0) if code.is_vex => state.plain[usize::from(code.reg)] = lost(self, code.reg),
            // A part of a vector goes to the other operand.
            (3, 0x14 | 0x15 | 0x19 | 0x39) => {
                let is_half = code.opcode > 0x15;
                let value = lost(self, 16 + code.reg);
                match place {
                    Operand::Register(own) if is_half => state.vectors[usize::from(own)] = value,
                    Operand::Register(own) => state.plain[usize::from(own)] = lost(self, own),
                    Operand::Memory(memory) => {
                        let kind = match code.opcode {
                            0x14 => Kind::Byte,
                            0x15 => Kind::Word,
                            _ => Kind::Four,
                        };
                        let address = self.address(state, &memory, code, next);
                        self.give(state, at, address, kind, value);
                    }
                }
            }
            _ => return false,
        }
        self.unread.insert(at);
        true
    }

    /// Those on xmm registers, SSE and VEX forms alike.
    fn vector(&mut self, state: &mut State, at: u64, code: &Code, next: u64) {
        let own = code.reg;
        let mine = state.vectors[usize::from(own)];
        let first = if code.is_vex { state.vectors[usize::from(code.third)] } else { mine };
        let Some(place) = code.place else {
            if code.opcode != 0x77 {
                self.unread.insert(at);
            }
            return;
        };
        if self.is_beyond(state, at, code, place, next) {
            return;
        }
        let is_memory = matches!(place, Operand::Memory(_));
        let form = form(code);
        let whole = if code.is_long { Form::Wide } else { Form::Singles };
        let kind = if code.is_long { Kind::Eight } else { Kind::Four };
        let is_scalar = matches!(form, Form::Single | Form::Double);
        let store = |own: &mut Self, state: &mut State, kind: Kind, value: Id| {
            if let Operand::Memory(memory) = place {
                let address = own.address(state, &memory, code, next);
                own.give(state, at, address, kind, value);
            }
        };
        let given = match (code.map, code.opcode, code.prefix) {
            (1, 0x10, 0xF2 | 0xF3) => {
                let there = self.float(state, code, place, form, next);
                if is_memory { there } else { self.pool.lowest(form, there, first) }
            }
            (1, 0x11, 0xF2 | 0xF3) => {
                let value = self.of_vector(mine, form);
                let Operand::Register(to) = place else {
                    let kind = if form == Form::Single { Kind::Float } else { Kind::Double };
                    return store(self, state, kind, value);
                };
                let rest = if code.is_vex { first } else { state.vectors[usize::from(to)] };
                let given = self.pool.lowest(form, value, rest);
                return self.set_vector(state, at, to, given);
            }
            (1, 0x10 | 0x28, _) | (1, 0x6F, 0x66 | 0xF3) | (3, 0x38, _) if code.map == 1 => {
                self.float(state, code, place, whole, next)
            }
            (1, 0x11 | 0x29 | 0x2B | 0xE7, _) | (1, 0x7F, 0x66 | 0xF3) => {
                let Operand::Register(to) = place else { return store(self, state, kind, mine) };
                return self.set_vector(state, at, to, mine);
            }
            (1, 0x12 | 0x13 | 0x16 | 0x17, 0 | 0x66) => {
                let is_upper = code.opcode >= 0x16;
                if code.opcode & 1 == 1 {
                    let value = self.pool.half(mine, is_upper.into());
                    return store(self, state, Kind::Double, value);
                }
                let there = match place {
                    Operand::Register(from) => {
                        self.pool.half(state.vectors[usize::from(from)], (!is_upper).into())
                    }
                    Operand::Memory(_) => self.float(state, code, place, Form::Double, next),
                };
                self.halves(first, there, is_upper)
            }
            (1, 0x12, 0xF2) => {
                let there = self.float(state, code, place, Form::Double, next);
                self.pool.one(One::All(Form::Doubles), there)
            }
            (1, 0x12 | 0x16, _) => {
                let there = self.float(state, code, place, whole, next);
                let more = usize::from(code.opcode == 0x16);
                let all = [more, more, 2 + more, 2 + more].map(|at| self.pool.lane(there, at));
                self.pool.lanes(all)
            }
            (1, 0x14 | 0x15, 0) if !code.is_long => {
                let there = self.float(state, code, place, whole, next);
                let from = if code.opcode == 0x14 { 0 } else { 2 };
                let all = [(first, from), (there, from), (first, from + 1), (there, from + 1)];
                let all = all.map(|(own, at)| self.pool.lane(own, at));
                self.pool.lanes(all)
            }
            (1, 0x14 | 0x15, 0x66) | (1, 0x6C | 0x6D, 0x66) if !code.is_long => {
                let there = self.float(state, code, place, whole, next);
                let at_half = usize::from(code.opcode & 1 == 1);
                let (one, two) = (self.pool.half(first, at_half), self.pool.half(there, at_half));
                self.both_halves(one, two)
            }
            (1, 0xC6, 0) if !code.is_long => {
                let there = self.float(state, code, place, whole, next);
                let at = |place: u32| code.value as usize >> (2 * place) & 3;
                let all = [(first, at(0)), (first, at(1)), (there, at(2)), (there, at(3))];
                let all = all.map(|(own, at)| self.pool.lane(own, at));
                self.pool.lanes(all)
            }
            (1, 0xC6, 0x66) if !code.is_long => {
                let there = self.float(state, code, place, whole, next);
                let (one, two) = (
                    self.pool.half(first, code.value as usize & 1),
                    self.pool.half(there, code.value as usize >> 1 & 1),
                );
                self.both_halves(one, two)
            }
            (1, 0x70, 0x66) | (3, 0x04, _) if !code.is_long => {
                let there = self.float(state, code, place, whole, next);
                let all = [0, 1, 2, 3].map(|at| code.value as usize >> (2 * at) & 3);
                let all = all.map(|at| self.pool.lane(there, at));
                self.pool.lanes(all)
            }
            (1, 0x6E, 0x66) => self.get(state, code, place, if code.is_wide { 8 } else { 4 }, next),
            (1, 0x7E, 0x66) => {
                let (value, size) = match code.is_wide {
                    true => (self.pool.half(mine, 0), 8),
                    false => (self.pool.lane(mine, 0), 4),
                };
                return self.put(state, at, code, place, size, value);
            }
            (1, 0x7E, 0xF3) => {
                let there = self.float(state, code, place, Form::Double, next);
                self.alone(there)
            }
            (1, 0xD6, 0x66) => {
                let value = self.pool.half(mine, 0);
                let Operand::Register(to) = place else {
                    return store(self, state, Kind::Double, value);
                };
                let value = self.alone(value);
                return self.set_vector(state, at, to, value);
            }
            (1, 0x2A, 0xF2 | 0xF3) => {
                let size = if code.is_wide { 8 } else { 4 };
                let there = self.get(state, code, place, size, next);
                let there = self.pool.one(One::Float(size, form), there);
                self.pool.lowest(form, there, first)
            }
            (1, 0x2C | 0x2D, 0xF2 | 0xF3) => {
                let size = if code.is_wide { 8 } else { 4 };
                let there = self.float(state, code, place, form, next);
                let given = self.pool.one(One::Whole(form, size, code.opcode == 0x2D), there);
                return self.set(state, at, code, own, size, given);
            }
            (1, 0x2E | 0x2F, _) => {
                let form = if code.prefix == 0x66 { Form::Double } else { Form::Single };
                let one = self.of_vector(mine, form);
                let two = self.float(state, code, place, form, next);
                state.flags = Flags::Floats(form, one, two);
                return;
            }
            (1, 0x50 | 0xD7, _) => {
                let there = self.float(state, code, place, whole, next);
                let given = match code.opcode {
                    0x50 if form == Form::Singles => self.pool.one(One::Signs, there),
                    _ => self.pool.two(Two::Raw(1, code.opcode, code.prefix, 0), there, 0),
                };
                return self.set(state, at, code, own, 4, given);
            }
            (1, 0x51..=0x53, _) => {
                let there = self.float(state, code, place, form, next);
                let what = [One::Root(form), One::RootShare(form), One::Share(form)];
                let there = self.pool.one(what[usize::from(code.opcode - 0x51)], there);
                if is_scalar { self.pool.lowest(form, there, first) } else { there }
            }
            (1, 0x54..=0x57, _) | (1, 0xDB | 0xDF | 0xEB | 0xEF, 0x66) => {
                let kind = match code.opcode {
                    0x54 | 0xDB => Two::Both(form),
                    0x55 | 0xDF => Two::NotBoth(form),
                    0x56 | 0xEB => Two::Either(form),
                    _ => Two::OneOf(form),
                };
                if matches!(kind, Two::OneOf(_))
                    && place == Operand::Register(if code.is_vex { code.third } else { own })
                {
                    let zero = self.pool.number(0);
                    return self.set_vector(state, at, own, zero);
                }
                let there = self.float(state, code, place, whole, next);
                self.bits(kind, form, first, there)
            }
            (1, 0x58 | 0x59 | 0x5C..=0x5F, _) => {
                let kind = match code.opcode {
                    0x58 => Two::Plus(form),
                    0x59 => Two::By(form),
                    0x5C => Two::Less(form),
                    0x5D => Two::Least(form),
                    0x5E => Two::Share(form),
                    _ => Two::Most(form),
                };
                let there = self.float(state, code, place, form, next);
                let one = self.of_vector(first, form);
                let there = self.pool.two(kind, one, there);
                if is_scalar { self.pool.lowest(form, there, first) } else { there }
            }
            (1, 0x5A, 0xF2 | 0xF3) => {
                let there = self.float(state, code, place, form, next);
                let (what, to) = match form {
                    Form::Single => (One::Widen, Form::Double),
                    _ => (One::Narrow, Form::Single),
                };
                let there = self.pool.one(what, there);
                self.pool.lowest(to, there, first)
            }
            (1, 0x5B, _) if !code.is_long => {
                let there = self.float(state, code, place, whole, next);
                self.pool.one(
                    match code.prefix {
                        0 => One::Float(4, Form::Singles),
                        own => One::Whole(Form::Singles, 4, own == 0x66),
                    },
                    there,
                )
            }
            (1, 0xC2, 0xF2 | 0xF3) => {
                let two = self.float(state, code, place, form, next);
                let one = self.of_vector(first, form);
                let how = match code.value & 7 {
                    0 => How::Equal,
                    1 | 2 => How::Above, // the other way round: so nothing is said of what is no number
                    3 => How::Less,
                    4 => How::Other,
                    5 => How::NotAbove,
                    6 => How::Below,
                    _ => How::AtLeast,
                };
                let how = match code.value & 7 {
                    2 => How::NotBelow,
                    5 => How::Below,
                    6 => How::NotAbove,
                    _ => how,
                };
                // x < y as y > x
                let (left, right) = match code.value & 7 {
                    1 | 2 => (two, one),
                    5 => {
                        // not (x < y)
                        let when = self.pool.add(Node::Floats(How::NotAbove, form, two, one));
                        let given = self.mask(when, form);
                        let given = self.pool.lowest(form, given, first);
                        return self.set_vector(state, at, own, given);
                    }
                    6 => {
                        let when = self.pool.add(Node::Floats(How::Below, form, two, one));
                        let given = self.mask(when, form);
                        let given = self.pool.lowest(form, given, first);
                        return self.set_vector(state, at, own, given);
                    }
                    _ => (one, two),
                };
                let when = self.pool.add(Node::Floats(how, form, left, right));
                let given = self.mask(when, form);
                self.pool.lowest(form, given, first)
            }
            (2, 0x96..=0x9F | 0xA6..=0xAF | 0xB6..=0xBF, _) if code.opcode & 15 > 7 => {
                self.fused(state, code, place, first, mine, next)
            }
            (2, 0x18, _) => {
                let there = self.float(state, code, place, Form::Single, next);
                let form = if code.is_long { Form::Wide } else { Form::Singles };
                self.pool.one(One::All(form), there)
            }
            (2, 0xF2 | 0xF7, _) if code.is_vex => {
                let size = if code.is_wide { 8 } else { 4 };
                let there = self.get(state, code, place, size, next);
                let by = self.register(state, code, code.third, size);
                let given = if code.opcode == 0xF2 {
                    let by = self.pool.one(One::Not, by);
                    let given = self.pool.two(Two::And, by, there);
                    let given = self.pool.low(given, size);
                    state.flags = Flags::Tested(size, given);
                    given
                } else {
                    let kind = [(0x66, 4), (0xF3, 7), (0xF2, 5)];
                    let kind = kind.into_iter().find(|own| own.0 == code.prefix);
                    let flags = state.flags;
                    let given = self.shifted(state, kind.map_or(0, |own| own.1), size, there, by);
                    state.flags = flags;
                    given
                };
                return self.set(state, at, code, own, size, given);
            }
            (3, 0x08..=0x0B, _) => {
                let form = match code.opcode {
                    0x08 => whole,
                    0x09 if !code.is_long => Form::Doubles,
                    0x0A => Form::Single,
                    0x0B => Form::Double,
                    _ => Form::Wide,
                };
                let there = self.float(state, code, place, form, next);
                let there = self.pool.one(One::Rounded(form, code.value as u8 & 7), there);
                match form {
                    Form::Single | Form::Double => self.pool.lowest(form, there, first),
                    _ => there,
                }
            }
            (3, 0x0C, _) if !code.is_long => {
                let there = self.float(state, code, place, whole, next);
                let all = [0, 1, 2, 3].map(|at| {
                    self.pool.lane(if code.value >> at & 1 == 1 { there } else { first }, at)
                });
                self.pool.lanes(all)
            }
            (3, 0x16 | 0x17, _) => {
                let (value, size) = match code.is_wide {
                    true => (self.pool.half(mine, code.value as usize & 1), 8),
                    false => (self.pool.lane(mine, code.value as usize & 3), 4),
                };
                return self.put(state, at, code, place, size, value);
            }
            (3, 0x21, _) => {
                let there = match place {
                    Operand::Register(from) => {
                        let at = code.value as usize >> 6 & 3;
                        self.pool.lane(state.vectors[usize::from(from)], at)
                    }
                    Operand::Memory(_) => self.float(state, code, place, Form::Single, next),
                };
                let zero = self.pool.number(0);
                let all = [0, 1, 2, 3].map(|at| {
                    if code.value >> at & 1 == 1 {
                        zero
                    } else if code.value as usize >> 4 & 3 == at {
                        there
                    } else {
                        self.pool.lane(first, at)
                    }
                });
                self.pool.lanes(all)
            }
            (3, 0x22, _) => {
                let size = if code.is_wide { 8 } else { 4 };
                let there = self.get(state, code, place, size, next);
                if code.is_wide {
                    self.halves(first, there, code.value & 1 == 1)
                } else {
                    let to = code.value as usize & 3;
                    let all = [0, 1, 2, 3]
                        .map(|at| if at == to { there } else { self.pool.lane(first, at) });
                    self.pool.lanes(all)
                }
            }
            (3, 0x40, _) if !code.is_long => {
                let there = self.float(state, code, place, whole, next);
                self.summed(first, there, code.value as u8)
            }
            (3, 0x4A, _) | (2, 0x14, _) if !code.is_long => {
                let there = self.float(state, code, place, whole, next);
                let mask = if code.map == 2 { 0 } else { code.value as usize >> 4 & 15 };
                let mask = state.vectors[mask];
                let all = [0, 1, 2, 3].map(|at| {
                    let own = [first, there, mask].map(|own| self.pool.lane(own, at));
                    let zero = self.pool.number(0);
                    let when = match self.pool.node(own[2]) {
                        Node::Choice(when, _, _) => when,
                        _ => self.compared(How::Less, 4, own[2], zero),
                    };
                    self.choice(when, own[1], own[0])
                });
                self.pool.lanes(all)
            }
            _ => {
                // It gives something to a vector, but what is not worked out here.
                let there = match place {
                    Operand::Register(from) => state.vectors[usize::from(from)],
                    Operand::Memory(_) => self.float(state, code, place, whole, next),
                };
                let raw = Two::Raw(code.map, code.opcode, code.prefix, code.value as u8);
                self.pool.two(raw, first, there)
            }
        };
        self.set_vector(state, at, own, given);
    }

    /// Eight bytes with nothing above them.
    fn alone(&mut self, own: Id) -> Id {
        match self.pool.node(own) {
            Node::One(One::Half(_), _) => {
                let zero = self.pool.number(0);
                let (one, two) = (self.pool.lane(own, 0), self.pool.lane(own, 1));
                self.pool.lanes([one, two, zero, zero])
            }
            _ => own,
        }
    }

    /// *rest* with one of its halves replaced.
    fn halves(&mut self, rest: Id, own: Id, is_upper: bool) -> Id {
        if is_upper {
            let one = self.pool.half(rest, 0);
            self.both_halves(one, own)
        } else {
            self.pool.lowest(Form::Double, own, rest)
        }
    }

    fn both_halves(&mut self, one: Id, two: Id) -> Id {
        if one == two {
            return self.pool.one(One::All(Form::Doubles), one);
        }
        let all = [(one, 0), (one, 1), (two, 0), (two, 1)];
        let all = all.map(|(own, at)| self.pool.lane(own, at));
        self.pool.lanes(all)
    }

    fn mask(&mut self, when: Id, form: Form) -> Id {
        let all = self.pool.number(if form == Form::Single { ALL } else { u64::MAX });
        let zero = self.pool.number(0);
        self.choice(when, all, zero)
    }

    /// Bits of floats: with the right numbers these mean a sign, or choose between two.
    fn bits(&mut self, kind: Two, form: Form, one: Id, two: Id) -> Id {
        let sign = match form {
            Form::Doubles => 1_u64 << 63,
            _ => 0x8000_0000_8000_0000,
        };
        let four = |own: &Self, id: Id| -> Option<u64> {
            let address = match own.pool.node(id) {
                Node::Load(address, Kind::Four) => address,
                // One number alone: zeros above it, as a scalar formula does not look at them.
                Node::Load(address, Kind::Float) => {
                    return own.constant(address, 4).map(|own| own | own << 32);
                }
                Node::Load(address, Kind::Double) => return own.constant(address, 8),
                _ => return None,
            };
            let low = own.constant(address, 8)?;
            let next = own.exe.offset(own.pool.is_number(address)? + 8)?;
            let high = number(&own.exe.data, next).map(u64::from_le_bytes)?;
            // The upper ones may be zero: only the lowest float is meant then.
            (high == low || high == 0).then_some(low)
        };
        let lowest = |own: u64| if form == Form::Doubles { own } else { own & ALL };
        for (own, bits) in [(one, four(self, two)), (two, four(self, one))] {
            let Some(bits) = bits else { continue };
            let (is_sign, is_rest) = (lowest(bits) == lowest(sign), lowest(bits) == lowest(!sign));
            match kind {
                Two::Both(_) if is_rest => return self.pool.one(One::Abs(form), own),
                Two::NotBoth(_) if is_sign && own == two => {
                    return self.pool.one(One::Abs(form), own);
                }
                Two::OneOf(_) if is_sign => return self.pool.one(One::Negative(form), own),
                Two::Either(_) if is_sign => {
                    let own = self.pool.one(One::Abs(form), own);
                    return self.pool.one(One::Negative(form), own);
                }
                _ => {}
            }
        }
        // A choice that was made with a mask.
        let (first, second) = (self.pool.node(one), self.pool.node(two));
        let zero = self.pool.number(0);
        let all = |own: &Self, id: Id| own.pool.is_number(id).is_some_and(|own| own & ALL == ALL);
        match (kind, first, second) {
            (Two::Both(_), Node::Choice(when, yes, no), _) if all(self, yes) && no == zero => {
                return self.choice(when, two, zero);
            }
            (Two::Both(_), _, Node::Choice(when, yes, no)) if all(self, yes) && no == zero => {
                return self.choice(when, one, zero);
            }
            (Two::NotBoth(_), Node::Choice(when, yes, no), _) if all(self, yes) && no == zero => {
                return self.choice(when, zero, two);
            }
            (Two::Either(_), Node::Choice(when, yes, no), Node::Choice(other, yes_too, no_too))
                if when == other =>
            {
                if no == zero && yes_too == zero {
                    return self.choice(when, yes, no_too);
                }
                if yes == zero && no_too == zero {
                    return self.choice(when, yes_too, no);
                }
            }
            _ => {}
        }
        self.pool.two(kind, one, two)
    }

    /// `a * b + c` in one, with its signs.
    fn fused(
        &mut self,
        state: &State,
        code: &Code,
        place: Operand,
        first: Id,
        mine: Id,
        next: u64,
    ) -> Id {
        let form = match (code.opcode & 1 == 1, code.is_wide, code.is_long) {
            (true, false, _) => Form::Single,
            (true, true, _) => Form::Double,
            (_, _, true) => Form::Wide,
            (_, false, _) => Form::Singles,
            _ => Form::Doubles,
        };
        let there = self.float(state, code, place, form, next);
        let (own, other) = (self.of_vector(mine, form), self.of_vector(first, form));
        let (one, two, more) = match code.opcode >> 4 {
            9 => (own, there, other),
            0xA => (other, own, there),
            _ => (other, there, own),
        };
        let kind = code.opcode & 15;
        let product = self.pool.two(Two::By(form), one, two);
        let given = match kind {
            8 | 9 => self.pool.two(Two::Plus(form), product, more),
            0xA | 0xB => self.pool.two(Two::Less(form), product, more),
            0xC | 0xD => self.pool.two(Two::Less(form), more, product),
            _ => {
                let own = self.pool.one(One::Negative(form), product);
                self.pool.two(Two::Less(form), own, more)
            }
        };
        match form {
            Form::Single | Form::Double => self.pool.lowest(form, given, mine),
            _ => given,
        }
    }

    /// The products of the chosen places summed up, as `dpps` does.
    fn summed(&mut self, one: Id, two: Id, chosen: u8) -> Id {
        let zero = self.pool.number(0);
        let own: [Id; 4] = std::array::from_fn(|at| {
            if chosen >> (4 + at) & 1 == 0 {
                return zero;
            }
            let (left, right) = (self.pool.lane(one, at), self.pool.lane(two, at));
            self.pool.two(Two::By(Form::Single), left, right)
        });
        let mut sum = |one: Id, two: Id| match (one == zero, two == zero) {
            (true, _) => two,
            (_, true) => one,
            _ => self.pool.two(Two::Plus(Form::Single), one, two),
        };
        let (left, right) = (sum(own[0], own[1]), sum(own[2], own[3]));
        let whole = sum(left, right);
        let all = std::array::from_fn(|at| if chosen >> at & 1 == 1 { whole } else { zero });
        self.pool.lanes(all)
    }
}

pub fn opposite(own: How) -> How {
    match own {
        How::Equal => How::Other,
        How::Other => How::Equal,
        How::Less => How::AtLeast,
        How::AtLeast => How::Less,
        How::AtMost => How::More,
        How::More => How::AtMost,
        How::Below => How::NotBelow,
        How::NotBelow => How::Below,
        How::NotAbove => How::Above,
        How::Above => How::NotAbove,
    }
}
