//! What a register or a place in memory holds, as a formula over what a function was given and what
//! it read. Each formula is there once: two that are the same have the same number.
use std::collections::HashMap;

pub type Id = u32;

/// How much of memory is taken at once, and as what it is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Byte,
    Word,
    Int,
    Long,
    Float,
    Double,
    /// Four floats, and eight.
    Four,
    Eight,
}

impl Kind {
    pub fn size(self) -> i64 {
        match self {
            Self::Byte => 1,
            Self::Word => 2,
            Self::Int | Self::Float => 4,
            Self::Long | Self::Double => 8,
            Self::Four => 16,
            Self::Eight => 32,
        }
    }

    pub fn letter(self) -> char {
        match self {
            Self::Byte => 'b',
            Self::Word => 'w',
            Self::Int => 'i',
            Self::Long => 'q',
            Self::Float => 'f',
            Self::Double => 'd',
            Self::Four => 'v',
            Self::Eight => 'y',
        }
    }

    /// A whole number of so many bytes.
    pub fn whole(size: u8) -> Self {
        match size {
            1 => Self::Byte,
            2 => Self::Word,
            4 => Self::Int,
            _ => Self::Long,
        }
    }
}

/// What an operation on floats works on: one float, one double, four floats, two doubles, or more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    Single,
    Double,
    Singles,
    Doubles,
    Wide,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum One {
    /// Its lowest bytes, the others being zero, or filled with the sign.
    Low(u8),
    Sign(u8),
    /// The second byte, as `ah` is.
    Second,
    Not,
    Minus,
    /// The address counts from the thread's own block.
    Thread,
    /// A whole number of so many bytes as a float.
    Float(u8, Form),
    /// A float as a whole number of so many bytes; cut off, or rounded.
    Whole(Form, u8, bool),
    /// A float as a double and the other way round.
    Widen,
    Narrow,
    Root(Form),
    Abs(Form),
    Negative(Form),
    /// 1 / the root, and 1 / it, both nearly.
    RootShare(Form),
    Share(Form),
    Rounded(Form, u8),
    /// The same in all places.
    All(Form),
    /// One of its four floats, and one of its two halves.
    Lane(u8),
    Half(u8),
    /// The signs of its floats as bits.
    Signs,
    FirstBit,
    LastBit,
    Bits,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Two {
    Add,
    Times,
    And,
    Or,
    Xor,
    Left,
    Right,
    SignedRight,
    Over,
    Rest,
    SignedOver,
    SignedRest,
    /// The upper half of a product.
    High(bool),
    /// The first with its lowest bytes replaced by the second.
    Put(u8),
    Plus(Form),
    Less(Form),
    By(Form),
    Share(Form),
    Least(Form),
    Most(Form),
    Both(Form),
    NotBoth(Form),
    Either(Form),
    OneOf(Form),
    /// An instruction without a rule here: its map, opcode, prefix and number.
    Raw(u8, u8, u8, u8),
}

/// How two numbers are compared. Whole ones: `Less` and so on with signs, `Below` and so on without.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum How {
    Equal,
    Other,
    Less,
    AtLeast,
    AtMost,
    More,
    Below,
    NotBelow,
    NotAbove,
    Above,
}

/// Where something can be held that differs by the way one came.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Place {
    Plain(u8),
    Vector(u8),
    Stack(i32),
    /// No place: whether the condition of that number held, by the flags of the way.
    When(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Node {
    /// A whole number, an address, or the bits of a float.
    Number(u64),
    /// What a register held when the function began: 0 to 15, and from 16 on xmm0 to xmm15.
    Given(u8),
    /// What stood on the stack then: the fifth argument and those after it.
    GivenOn(i32),
    /// An address on the stack, from where its pointer was.
    Stack(i32),
    /// What stands at an address now.
    Load(Id, Kind),
    /// What a formula gave at that place of the code, before something could change it.
    Kept(Id, u64),
    /// At that place of the code it differs by the way one came.
    Joined(u64, Place),
    /// What the call at that place gave back in that register.
    Back(u64, u8),
    /// Not followed: something of that instruction, in that register.
    Lost(u64, u8),
    One(One, Id),
    Two(Two, Id, Id),
    /// Whether two whole numbers of so many bytes are so, and two floats.
    Is(How, u8, Id, Id),
    Floats(How, Form, Id, Id),
    /// A condition; the second when it is so, else the third.
    Choice(Id, Id, Id),
    /// A product and what is added: `a * b + c`.
    Lanes([Id; 4]),
    Pair(Id, Id),
    /// The first in the lowest place of the second.
    Lowest(Form, Id, Id),
}

use Node::{Load, Lowest, Number, Stack};

#[derive(Default)]
pub struct Pool {
    nodes: Vec<Node>,
    /// How many parts a formula has, and whether it takes something from memory.
    about: Vec<(u32, bool)>,
    /// The lowest place on the function's own stack whose address is in the formula.
    reach: Vec<Option<i32>>,
    ids: HashMap<Node, Id>,
}

impl Pool {
    pub fn node(&self, id: Id) -> Node {
        self.nodes[id as usize]
    }

    pub fn size(&self, id: Id) -> u32 {
        self.about[id as usize].0
    }

    pub fn loads(&self, id: Id) -> bool {
        self.about[id as usize].1
    }

    /// The lowest place on its own stack that the formula points to or beyond: whoever gets the formula can
    /// write there. What is read from such a place is no address of it.
    pub fn stack_in(&self, id: Id) -> Option<i32> {
        self.reach[id as usize]
    }

    /// The formulas inside of a formula.
    pub fn parts(&self, id: Id) -> impl Iterator<Item = Id> + use<> {
        let own = match self.node(id) {
            Load(one, _) | Node::Kept(one, _) | Node::One(_, one) => [Some(one), None, None, None],
            Node::Two(_, one, two)
            | Node::Is(_, _, one, two)
            | Node::Floats(_, _, one, two)
            | Node::Pair(one, two)
            | Lowest(_, one, two) => [Some(one), Some(two), None, None],
            Node::Choice(one, two, three) => [Some(one), Some(two), Some(three), None],
            Node::Lanes(all) => all.map(Some),
            _ => [None; 4],
        };
        own.into_iter().flatten()
    }

    pub fn add(&mut self, node: Node) -> Id {
        if let Some(id) = self.ids.get(&node) {
            return *id;
        }
        let id = self.nodes.len() as Id;
        self.nodes.push(node);
        self.about.push((1, false));
        let (mut size, mut loads) = (1_u32, matches!(node, Load(..)));
        // What is kept has a name: it counts as one part and no longer changes.
        if !matches!(node, Node::Kept(..)) {
            for part in self.parts(id) {
                size = size.saturating_add(self.size(part));
                loads |= self.loads(part);
            }
        }
        self.about[id as usize] = (size, loads);
        let reach = match node {
            Stack(place) => Some(place),
            Load(..) => None,
            _ => self.parts(id).filter_map(|part| self.reach[part as usize]).min(),
        };
        self.reach.push(reach);
        self.ids.insert(node, id);
        id
    }

    pub fn number(&mut self, value: u64) -> Id {
        self.add(Number(value))
    }

    pub fn is_number(&self, id: Id) -> Option<u64> {
        if let Number(value) = self.node(id) { Some(value) } else { None }
    }

    /// A formula and a number that is added to it.
    pub fn split(&self, id: Id) -> (Id, i64) {
        match self.node(id) {
            Node::Two(Two::Add, one, two) => match self.node(two) {
                Number(value) => (one, value as i64),
                _ => (id, 0),
            },
            _ => (id, 0),
        }
    }

    pub fn plus(&mut self, id: Id, more: i64) -> Id {
        if more == 0 {
            return id;
        }
        match self.node(id) {
            Number(value) => self.number(value.wrapping_add_signed(more)),
            Stack(place) => self.add(Stack(place.wrapping_add(more as i32))),
            _ => {
                let (own, before) = self.split(id);
                let all = before.wrapping_add(more);
                if all == 0 {
                    return own;
                }
                let all = self.number(all as u64);
                self.add(Node::Two(Two::Add, own, all))
            }
        }
    }

    /// x * number as (x, number); other things are once themselves.
    fn times(&self, id: Id) -> (Id, u64) {
        match self.node(id) {
            Node::Two(Two::Times, one, two) => match self.node(two) {
                Number(value) => (one, value),
                _ => (id, 1),
            },
            _ => (id, 1),
        }
    }

    pub fn sum(&mut self, one: Id, two: Id) -> Id {
        if let Some(value) = self.is_number(two) {
            return self.plus(one, value as i64);
        }
        if let Some(value) = self.is_number(one) {
            return self.plus(two, value as i64);
        }
        let ((left, more), (right, extra)) = (self.split(one), self.split(two));
        let ((base, many), (other, others)) = (self.times(left), self.times(right));
        let both = if base == other {
            self.product(base, many.wrapping_add(others))
        } else {
            self.add(Node::Two(Two::Add, left, right))
        };
        self.plus(both, more.wrapping_add(extra))
    }

    pub fn product(&mut self, id: Id, by: u64) -> Id {
        match (self.node(id), by) {
            (_, 0) => self.number(0),
            (_, 1) => id,
            (Number(value), _) => self.number(value.wrapping_mul(by)),
            _ => {
                let (own, before) = self.times(id);
                let by = self.number(before.wrapping_mul(by));
                self.add(Node::Two(Two::Times, own, by))
            }
        }
    }

    pub fn less(&mut self, one: Id, two: Id) -> Id {
        if one == two {
            return self.number(0);
        }
        if let Some(value) = self.is_number(two) {
            return self.plus(one, (value as i64).wrapping_neg());
        }
        if let (Stack(one), Stack(two)) = (self.node(one), self.node(two)) {
            return self.number(i64::from(one - two) as u64);
        }
        let minus = self.one(One::Minus, two);
        self.sum(one, minus)
    }

    /// How many of its lowest bytes a formula can fill; the others are zero.
    fn fills(&self, id: Id) -> u8 {
        match self.node(id) {
            Number(value) => (8 - value.leading_zeros() as u8 / 8).max(1),
            Load(_, kind) => kind.size().min(8) as u8,
            Node::One(One::Low(size), own) => size.min(self.fills(own)),
            Node::Is(..) | Node::Floats(..) | Node::One(One::Second | One::Signs, _) => 1,
            Node::One(One::Lane(_), _) => 4,
            Node::Kept(own, _) => self.fills(own),
            Node::Two(Two::And, one, two) => self.fills(one).min(self.fills(two)),
            Node::Two(Two::Or | Two::Xor, one, two) => self.fills(one).max(self.fills(two)),
            Node::Two(Two::Right, one, by) => {
                // Whole bytes that are shifted out are gone.
                let gone = self.is_number(by).map_or(0, |by| (by / 8).min(7) as u8);
                self.fills(one).saturating_sub(gone).max(1)
            }
            Node::Two(Two::Over | Two::Rest, one, _) => self.fills(one),
            Node::Choice(_, one, two) => self.fills(one).max(self.fills(two)),
            _ => 8,
        }
    }

    /// The lowest *size* bytes.
    pub fn low(&mut self, id: Id, size: u8) -> Id {
        if size >= 8 || self.fills(id) <= size {
            return id;
        }
        let mask = u64::MAX >> (64 - 8 * u32::from(size));
        match self.node(id) {
            Number(value) => self.number(value & mask),
            Load(address, kind) if kind.size() <= 8 => self.load(address, Kind::whole(size)),
            Node::One(One::Low(more) | One::Sign(more), own) if more >= size => self.low(own, size),
            Node::Two(Two::Put(own), before, value) if own != size => {
                let from = if own > size { value } else { before };
                if own > size {
                    self.low(from, size)
                } else {
                    let low = self.low(from, size);
                    self.add(Node::Two(Two::Put(own), low, value))
                }
            }
            Node::Two(Two::Put(_), _, value) => self.low(value, size),
            Node::Two(own @ (Two::Add | Two::Times), one, two) => {
                // What was cut off before it was added is cut off again here.
                let (one, two) = (self.uncut_part(one, size), self.uncut_part(two, size));
                let two = match self.is_number(two) {
                    Some(value) => {
                        let shift = 64 - 8 * u32::from(size);
                        self.number(((value << shift) as i64 >> shift) as u64)
                    }
                    None => two,
                };
                let both = match own {
                    Two::Add => {
                        let both = self.sum(one, two);
                        self.divided(both, size)
                    }
                    _ => self.add(Node::Two(own, one, two)),
                };
                if self.fills(both) <= size {
                    return both;
                }
                self.add(Node::One(One::Low(size), both))
            }
            _ => self.add(Node::One(One::Low(size), id)),
        }
    }

    /// Without what does not change its lowest *size* bytes.
    pub fn uncut(&self, id: Id, size: u8) -> Id {
        match self.node(id) {
            Node::One(One::Low(own) | One::Sign(own), inside) if own >= size => {
                self.uncut(inside, size)
            }
            _ => id,
        }
    }

    fn uncut_part(&mut self, id: Id, size: u8) -> Id {
        let own = self.uncut(id, size);
        if let Node::One(One::Minus, inside) = self.node(own) {
            let inside = self.uncut(inside, size);
            return self.one(One::Minus, inside);
        }
        own
    }

    /// Of a sum of so many bytes what the compiler wrote it for: `x / number` and `x % number`.
    pub fn divided(&mut self, id: Id, size: u8) -> Id {
        let (both, more) = self.split(id);
        let Node::Two(Two::Add, left, right) = self.node(both) else { return id };
        for (one, two) in [(left, right), (right, left)] {
            if more == 0
                && let Some((what, by)) = self.over(one, two, size)
            {
                let by = self.number(by);
                return self.add(Node::Two(Two::SignedOver, what, by));
            }
            // x - x / number * number
            let (over, by) = self.times(self.uncut(two, size));
            let by = (by as i64).wrapping_neg();
            if let Node::Two(own @ (Two::Over | Two::SignedOver), what, number) =
                self.node(self.uncut(over, size))
                && by > 1
                && self.is_number(number) == Some(by as u64)
            {
                let whole = self.plus(one, more);
                if self.uncut(whole, size) == self.uncut(what, size) {
                    let own = if own == Two::Over { Two::Rest } else { Two::SignedRest };
                    return self.add(Node::Two(own, what, number));
                }
            }
        }
        id
    }

    /// `(x * number >> by) + 1 when it is below zero`: x and what it is divided by.
    fn over(&mut self, share: Id, sign: Id, size: u8) -> Option<(Id, u64)> {
        let bits = 8 * u64::from(size);
        let Node::Two(Two::Right, own, by) = self.node(self.uncut(sign, size)) else { return None };
        if self.is_number(by) != Some(bits - 1) || self.uncut(own, size) != self.uncut(share, size)
        {
            return None;
        }
        let share = self.uncut(share, size);
        let (high, shift) = match self.node(share) {
            Node::Two(Two::SignedRight, own, by) => (self.uncut(own, size), self.is_number(by)?),
            _ => (share, 0),
        };
        // The upper half of x * number, to which x itself is added when the number is that large.
        let (high, whole) = match self.node(high) {
            Node::Two(Two::Add, one, two) => match self.upper(one, size) {
                Some(own) => (own, Some(two)),
                None => (self.upper(two, size)?, Some(one)),
            },
            _ => (self.upper(high, size)?, None),
        };
        let (what, times) = high;
        if whole.is_some_and(|own| self.uncut(own, size) != self.uncut(what, size)) {
            return None;
        }
        let times = i128::from(times as i64) + if whole.is_some() { 1 << bits } else { 0 };
        if times < 2 || shift + bits > 120 {
            return None;
        }
        let one = 1_i128 << (bits + shift);
        let by = one / times + 1;
        // The same for the numbers at which the two would part first.
        let most = (1_i128 << (bits - 1)) - 1;
        let edge = most / by * by;
        let is_same = [edge, edge - 1, most, by, by - 1, by + 1, 1, edge - by, edge - by - 1]
            .into_iter()
            .flat_map(|own| [own, -own])
            .all(|own| {
                let share = (own * times) >> (bits + shift);
                share + i128::from(share < 0) == own / by
            });
        is_same.then_some((what, by as u64))
    }

    /// x and the number of which this is the upper half of the product.
    fn upper(&self, id: Id, size: u8) -> Option<(Id, u64)> {
        match self.node(self.uncut(id, size)) {
            Node::Two(Two::High(true), one, two) if size == 8 => self
                .is_number(two)
                .map(|own| (one, own))
                .or(self.is_number(one).map(|own| (two, own))),
            Node::Two(Two::Right, own, by) if size == 4 && self.is_number(by) == Some(32) => {
                let (what, times) = self.times(own);
                (times != 1 && matches!(self.node(what), Node::One(One::Sign(4), _)))
                    .then_some((what, times))
            }
            _ => None,
        }
    }

    /// `(x + (below zero ? 2^by - 1 : 0)) >> by` for signed numbers: x divided by 2^by.
    fn halved(&mut self, id: Id, by: u64) -> Option<Id> {
        let size = if let Node::One(One::Sign(size), _) = self.node(id) { size } else { 8 };
        let bits = 8 * u64::from(size);
        let (both, more) = self.split(self.uncut(id, size));
        let Node::Two(Two::Add, left, right) = self.node(both) else { return None };
        if by == 0 || by >= bits - 1 {
            return None;
        }
        let is_sign = |own: &Self, id: Id| match own.node(own.uncut(id, size)) {
            Node::Two(Two::SignedRight, what, by) => {
                (own.is_number(by) == Some(bits - 1)).then(|| own.uncut(what, size))
            }
            _ => None,
        };
        for (one, two) in [(left, right), (right, left)] {
            let what = match self.node(self.uncut(two, size)) {
                Node::One(One::Minus, own) if by == 1 => is_sign(self, own),
                Node::Two(Two::And, own, mask) if self.is_number(mask) == Some((1 << by) - 1) => {
                    is_sign(self, own)
                }
                Node::Two(Two::Right, own, shift) if self.is_number(shift) == Some(bits - by) => {
                    is_sign(self, own)
                }
                _ => None,
            };
            let whole = self.plus(one, more);
            if let Some(what) = what.filter(|own| *own == self.uncut(whole, size)) {
                let (what, by) = (self.signed(what, size), self.number(1 << by));
                return Some(self.add(Node::Two(Two::SignedOver, what, by)));
            }
        }
        None
    }

    /// The lowest *size* bytes, and the sign in all above them.
    pub fn signed(&mut self, id: Id, size: u8) -> Id {
        if size >= 8 {
            return id; // all of it: nothing is cut and nothing filled
        }
        if let Some(value) = self.is_number(id) {
            let shift = 64 - 8 * u32::from(size);
            return self.number(((value << shift) as i64 >> shift) as u64);
        }
        let own = self.low(id, size);
        if self.fills(own) < size {
            return own; // the sign's place is zero
        }
        self.one(One::Sign(size), own)
    }

    pub fn load(&mut self, address: Id, kind: Kind) -> Id {
        self.add(Load(address, kind))
    }

    pub fn one(&mut self, own: One, id: Id) -> Id {
        match (own, self.node(id)) {
            (One::Minus, Number(value)) => self.number(value.wrapping_neg()),
            (One::Not, Number(value)) => self.number(!value),
            (One::Minus, Node::One(One::Minus, inside)) => inside,
            (One::Minus, Node::Two(Two::Times, own, by)) if self.is_number(by).is_some() => {
                let by = self.is_number(by).unwrap_or(1);
                self.product(own, by.wrapping_neg())
            }
            (One::Second, Number(value)) => self.number(value >> 8 & 0xFF),
            (One::Abs(Form::Single), Number(value)) => self.number(value & 0x7FFF_FFFF),
            (One::Negative(Form::Single), Number(value)) => self.number(value ^ 0x8000_0000),
            (One::Lane(at), _) => self.lane(id, at.into()),
            (One::Half(at), _) => self.half(id, at.into()),
            _ => self.add(Node::One(own, id)),
        }
    }

    pub fn two(&mut self, own: Two, one: Id, two: Id) -> Id {
        let numbers = (self.is_number(one), self.is_number(two));
        let known = match (own, numbers) {
            (Two::And, (Some(one), Some(two))) => Some(one & two),
            (Two::Or, (Some(one), Some(two))) => Some(one | two),
            (Two::Xor, (Some(one), Some(two))) => Some(one ^ two),
            (Two::Left, (Some(one), Some(two))) => Some(one.wrapping_shl(two as u32)),
            (Two::Right, (Some(one), Some(two))) => Some(one.wrapping_shr(two as u32)),
            (Two::And, (Some(0), _) | (_, Some(0))) => Some(0),
            _ => None,
        };
        if let Some(value) = known {
            return self.number(value);
        }
        // Two shifts are one.
        if let (Two::Right, Some(by)) = (own, numbers.1)
            && let Node::Two(Two::Right, inside, before) = self.node(one)
            && let Some(before) = self.is_number(before).filter(|before| before + by < 64)
        {
            let both = self.number(before + by);
            return self.two(Two::Right, inside, both);
        }
        if let (Two::Right, Some(by)) = (own, numbers.1)
            && let Some((what, over)) = self.shared(one, by)
        {
            let over = self.number(over);
            return self.add(Node::Two(Two::Over, what, over));
        }
        if let (Two::SignedRight, Some(by)) = (own, numbers.1)
            && let Some(own) = self.halved(one, by)
        {
            return own;
        }
        match (own, numbers) {
            (Two::Add, _) => self.sum(one, two),
            (Two::Times, (_, Some(by))) => self.product(one, by),
            (Two::Times, (Some(by), _)) => self.product(two, by),
            (Two::Left, (_, Some(by))) if by < 32 => self.product(one, 1 << by),
            (Two::Or | Two::Xor | Two::Left | Two::Right | Two::SignedRight, (_, Some(0))) => one,
            (Two::Or | Two::Xor, (Some(0), _)) => two,
            (Two::And, (_, Some(0xFF))) => self.low(one, 1),
            (Two::And, (_, Some(0xFFFF))) => self.low(one, 2),
            (Two::And, (_, Some(0xFFFF_FFFF))) => self.low(one, 4),
            (Two::And, (_, Some(mask))) if matches!(self.node(one), Node::Two(Two::And, ..)) => {
                // Two masks are one.
                let Node::Two(_, inside, before) = self.node(one) else { return one };
                match self.is_number(before) {
                    Some(before) => {
                        let both = self.number(before & mask);
                        self.two(Two::And, inside, both)
                    }
                    None => self.add(Node::Two(own, one, two)),
                }
            }
            (Two::And, (_, Some(mask)))
                if matches!(self.node(one), Node::One(One::Low(1 | 2 | 4), _)) =>
            {
                // What the mask takes away anyway is not cut off before.
                let size = [1, 2, 4].into_iter().find(|own| mask >> (8 * own) == 0).unwrap_or(8);
                let one = if size < 8 { self.uncut(one, size) } else { one };
                self.add(Node::Two(own, one, two))
            }
            (Two::And | Two::Or, _) if one == two => one,
            // The number stands behind.
            (Two::And | Two::Or | Two::Xor, (Some(_), None)) => self.add(Node::Two(own, two, one)),
            (Two::Put(size), _) => {
                let one = match self.node(one) {
                    Node::Two(Two::Put(before), inside, _) if before <= size => inside,
                    _ => one,
                };
                let two = self.low(two, size);
                if self.is_number(one) == Some(0) {
                    return two;
                }
                self.add(Node::Two(own, one, two))
            }
            _ => self.add(Node::Two(own, one, two)),
        }
    }

    /// `x * number >> by`, as the compiler divides by what does not change: x and the number that
    /// it is divided by, when that gives the same for every x.
    fn shared(&self, id: Id, by: u64) -> Option<(Id, u64)> {
        if let Node::Two(Two::High(false), one, two) = self.node(id) {
            let (what, times) = match self.is_number(two) {
                Some(times) => (one, times),
                None => (two, self.is_number(one)?),
            };
            let whole = 1_u128 << (64 + by.min(62));
            let over = whole.div_ceil(times.max(1).into());
            let more = u128::from(times).checked_mul(over)?;
            let is_same = times > 2 && more > whole && more - whole <= 1 << by.min(62);
            return (is_same && over < 1 << 63).then_some((what, over as u64));
        }
        let (what, times) = self.times(id);
        let is_apt = (32..64).contains(&by) && times > 2 && self.fills(what) <= 4;
        let whole = 1_u128 << by;
        let over = whole.div_ceil(times.max(1).into());
        let more = u128::from(times) * over;
        // Then what is too much stays below one part of it, up to the largest x.
        let is_same = more > whole && more - whole <= 1 << (by.max(32) - 32);
        (is_apt && is_same && over < 1 << 32).then_some((what, over as u64))
    }

    /// Of four floats the one at that place.
    pub fn lane(&mut self, id: Id, at: usize) -> Id {
        let zero = |pool: &mut Self| pool.number(0);
        match self.node(id) {
            Number(value) => self.number(if at < 2 { value >> (32 * at) & 0xFFFF_FFFF } else { 0 }),
            Node::Lanes(all) => all[at],
            Node::Pair(one, two) => match at {
                0 => one,
                1 => two,
                _ => zero(self),
            },
            Lowest(Form::Double, own, rest) => {
                let (from, at) = if at < 2 { (own, at) } else { (rest, at) };
                self.lane(from, at)
            }
            Lowest(_, own, rest) => {
                if at == 0 {
                    own
                } else {
                    self.lane(rest, at)
                }
            }
            Load(address, Kind::Four | Kind::Eight) => {
                let address = self.plus(address, 4 * at as i64);
                self.load(address, Kind::Float)
            }
            Load(address, Kind::Long | Kind::Double) if at < 2 => {
                let address = self.plus(address, 4 * at as i64);
                self.load(address, Kind::Float)
            }
            Load(address, Kind::Int) if at == 0 => self.load(address, Kind::Float),
            Node::One(One::All(Form::Singles), own) => own,
            Node::One(own, inside) if of_lanes(own).is_some() => {
                let (own, inside) = (of_lanes(own).unwrap_or(own), self.lane(inside, at));
                self.one(own, inside)
            }
            Node::Two(own, one, two) if of_lanes_two(own).is_some() => {
                let (one, two) = (self.lane(one, at), self.lane(two, at));
                self.two(of_lanes_two(own).unwrap_or(own), one, two)
            }
            _ if at == 0 && self.is_single(id) => id,
            _ if self.is_single(id) => zero(self),
            _ => self.add(Node::One(One::Lane(at as u8), id)),
        }
    }

    /// One float alone, with nothing in the three places above it.
    pub fn is_single(&self, id: Id) -> bool {
        match self.node(id) {
            Number(value) => value >> 32 == 0,
            Load(_, kind) => kind.size() <= 4,
            Node::One(own, _) => matches!(
                own,
                One::Float(_, Form::Single)
                    | One::Narrow
                    | One::Lane(_)
                    | One::Root(Form::Single)
                    | One::Abs(Form::Single)
                    | One::Negative(Form::Single)
                    | One::RootShare(Form::Single)
                    | One::Share(Form::Single)
                    | One::Rounded(Form::Single, _)
                    | One::Low(1..=4)
            ),
            Node::Two(own, ..) => form_of(own) == Some(Form::Single),
            Node::Choice(_, one, two) => self.is_single(one) && self.is_single(two),
            Node::Kept(own, _) => self.is_single(own),
            _ => false,
        }
    }

    /// Of two doubles the one at that place.
    pub fn half(&mut self, id: Id, at: usize) -> Id {
        match self.node(id) {
            Number(value) => self.number(if at == 0 { value } else { 0 }),
            Lowest(Form::Double, own, _) if at == 0 => own,
            Lowest(Form::Double, _, rest) => self.half(rest, at),
            Load(address, Kind::Four | Kind::Eight) => {
                let address = self.plus(address, 8 * at as i64);
                self.load(address, Kind::Double)
            }
            Load(_, kind) if kind.size() <= 8 => {
                if at == 0 {
                    id
                } else {
                    self.number(0)
                }
            }
            Node::Pair(..) if at == 0 => id,
            Node::Lanes(_) | Lowest(..) => {
                let (one, two) = (self.lane(id, 2 * at), self.lane(id, 2 * at + 1));
                self.pair(one, two)
            }
            Node::One(One::All(Form::Doubles), own) => own,
            Node::One(own, inside) if of_halves(own).is_some() => {
                let (own, inside) = (of_halves(own).unwrap_or(own), self.half(inside, at));
                self.one(own, inside)
            }
            Node::Two(own, one, two) if of_halves_two(own).is_some() => {
                let (one, two) = (self.half(one, at), self.half(two, at));
                self.two(of_halves_two(own).unwrap_or(own), one, two)
            }
            _ if self.is_single(id) || self.is_double(id) => {
                if at == 0 {
                    id
                } else {
                    self.number(0)
                }
            }
            _ => self.add(Node::One(One::Half(at as u8), id)),
        }
    }

    /// Something that is worked out as a float, or as several.
    pub fn is_float(&self, id: Id) -> bool {
        match self.node(id) {
            Load(_, kind) => matches!(kind, Kind::Float | Kind::Double | Kind::Four | Kind::Eight),
            Node::Two(own, ..) => form_of(own).is_some(),
            Node::Lanes(_) | Node::Pair(..) | Lowest(..) => true,
            Node::Back(_, own) | Node::Given(own) => own >= 16,
            Node::One(One::Low(_), _) => false,
            Node::Choice(_, one, two) => self.is_float(one) || self.is_float(two),
            _ => self.is_single(id) && !matches!(self.node(id), Number(_)) || self.is_double(id),
        }
    }

    fn is_double(&self, id: Id) -> bool {
        match self.node(id) {
            Node::One(own, _) => matches!(
                own,
                One::Float(_, Form::Double)
                    | One::Widen
                    | One::Half(_)
                    | One::Root(Form::Double)
                    | One::Abs(Form::Double)
                    | One::Negative(Form::Double)
                    | One::Rounded(Form::Double, _)
            ),
            Node::Two(own, ..) => form_of(own) == Some(Form::Double),
            Node::Choice(_, one, two) => self.is_double(one) && self.is_double(two),
            Node::Kept(own, _) => self.is_double(own),
            _ => false,
        }
    }

    /// Two floats beside each other.
    pub fn pair(&mut self, one: Id, two: Id) -> Id {
        if self.is_number(two) == Some(0) && self.is_single(one) {
            return one;
        }
        match (self.node(one), self.node(two)) {
            (Load(first, Kind::Float), Load(..)) => {
                let next = self.plus(first, 4);
                if two == self.load(next, Kind::Float) {
                    return self.load(first, Kind::Long);
                }
            }
            (Node::One(One::Lane(at), own), Node::One(One::Lane(next), other))
                if own == other && at % 2 == 0 && next == at + 1 =>
            {
                return self.add(Node::One(One::Half(at / 2), own));
            }
            _ => {}
        }
        self.add(Node::Pair(one, two))
    }

    pub fn lanes(&mut self, all: [Id; 4]) -> Id {
        if all[1..].iter().all(|own| *own == all[0]) {
            return match self.is_number(all[0]) {
                Some(0) => all[0],
                _ => self.add(Node::One(One::All(Form::Singles), all[0])),
            };
        }
        if all[1..].iter().all(|own| self.is_number(*own) == Some(0)) && self.is_single(all[0]) {
            return all[0];
        }
        match self.node(all[0]) {
            // Four floats that stand beside each other in memory, or are those of one thing.
            Load(first, Kind::Float) => {
                let whole = self.load(first, Kind::Four);
                if (1..4).all(|at| self.lane(whole, at) == all[at]) {
                    return whole;
                }
            }
            Node::One(One::Lane(0), own) if (1..4).all(|at| self.lane(own, at) == all[at]) => {
                return own;
            }
            _ => {}
        }
        self.add(Node::Lanes(all))
    }

    /// *own* in the lowest place of *rest*.
    pub fn lowest(&mut self, form: Form, own: Id, rest: Id) -> Id {
        let rest = match self.node(rest) {
            Lowest(before, _, inside) if before == form || before == Form::Single => inside,
            _ => rest,
        };
        let alone = match form {
            Form::Single => self.is_single(rest),
            _ => self.is_single(rest) || self.is_double(rest),
        };
        if alone || self.is_number(rest).is_some_and(|value| value >> 32 == 0) {
            return own;
        }
        self.add(Lowest(form, own, rest))
    }
}

pub fn form_of(own: Two) -> Option<Form> {
    match own {
        Two::Plus(form) | Two::Less(form) | Two::By(form) | Two::Share(form) => Some(form),
        Two::Least(form) | Two::Most(form) | Two::Both(form) | Two::NotBoth(form) => Some(form),
        Two::Either(form) | Two::OneOf(form) => Some(form),
        _ => None,
    }
}

/// The same operation for one of two or four places; None: it does not work place by place.
fn with_form(own: Two, from: Form, to: Form) -> Option<Two> {
    if form_of(own) != Some(from) {
        return None;
    }
    Some(match own {
        Two::Plus(_) => Two::Plus(to),
        Two::Less(_) => Two::Less(to),
        Two::By(_) => Two::By(to),
        Two::Share(_) => Two::Share(to),
        Two::Least(_) => Two::Least(to),
        Two::Most(_) => Two::Most(to),
        Two::Both(_) => Two::Both(to),
        Two::NotBoth(_) => Two::NotBoth(to),
        Two::Either(_) => Two::Either(to),
        _ => Two::OneOf(to),
    })
}

fn of_lanes_two(own: Two) -> Option<Two> {
    with_form(own, Form::Singles, Form::Single)
}

fn of_halves_two(own: Two) -> Option<Two> {
    with_form(own, Form::Doubles, Form::Double)
}

fn of_places(own: One, from: Form, to: Form) -> Option<One> {
    Some(match own {
        One::Root(form) if form == from => One::Root(to),
        One::Abs(form) if form == from => One::Abs(to),
        One::Negative(form) if form == from => One::Negative(to),
        One::RootShare(form) if form == from => One::RootShare(to),
        One::Share(form) if form == from => One::Share(to),
        One::Rounded(form, how) if form == from => One::Rounded(to, how),
        One::Float(size, form) if form == from => One::Float(size, to),
        One::Whole(form, size, rounds) if form == from => One::Whole(to, size, rounds),
        _ => return None,
    })
}

fn of_lanes(own: One) -> Option<One> {
    of_places(own, Form::Singles, Form::Single)
}

fn of_halves(own: One) -> Option<One> {
    of_places(own, Form::Doubles, Form::Double)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_and_numbers_come_together() {
        let mut pool = Pool::default();
        let (base, index) = (pool.add(Node::Given(1)), pool.add(Node::Given(2)));
        // lea rax,[rdx+rdx*2]; mov ecx,[rcx+rax*8+10h]
        let three = pool.product(index, 2);
        let three = pool.sum(index, three);
        let far = pool.product(three, 8);
        let place = pool.sum(base, far);
        let place = pool.plus(place, 0x10);
        let (own, more) = pool.split(place);
        assert_eq!(more, 0x10);
        let Node::Two(Two::Add, one, two) = pool.node(own) else { panic!() };
        assert_eq!((one, pool.times(two)), (base, (index, 24)));
        let gone = pool.plus(place, -0x10);
        assert_eq!(gone, own);
        assert_eq!(pool.less(index, index), pool.number(0));
    }

    #[test]
    fn floats_are_found_again_in_their_four() {
        let mut pool = Pool::default();
        let place = pool.add(Node::Given(1));
        let four = pool.load(place, Kind::Four);
        let own: [Id; 4] = std::array::from_fn(|at| pool.lane(four, at));
        assert_eq!(pool.lanes(own), four);
        let double = pool.two(Two::Plus(Form::Singles), four, four);
        let last = pool.lane(double, 3);
        assert_eq!(pool.node(last), Node::Two(Two::Plus(Form::Single), own[3], own[3]));
        // addss changes the lowest one, and the others stay.
        let low = pool.lowest(Form::Single, last, four);
        assert_eq!((pool.lane(low, 0), pool.lane(low, 2)), (last, own[2]));
    }

    #[test]
    fn a_product_that_divides_is_told_as_such() {
        let mut pool = Pool::default();
        let place = pool.add(Node::Given(1));
        let whole = pool.load(place, Kind::Int);
        // div by 10: x * 0xCCCCCCCD >> 35; by 360 the compiler shifts x before it.
        let mut over = |times: u64, by: u64| {
            let own = pool.product(whole, times);
            let by = pool.number(by);
            let own = pool.two(Two::Right, own, by);
            let Node::Two(Two::Over, _, by) = pool.node(own) else { return None };
            pool.is_number(by)
        };
        assert_eq!(over(0xCCCC_CCCD, 35), Some(10));
        assert_eq!(over(0xAAAA_AAAB, 33), Some(3));
        assert_eq!(over(4, 32), None);
        assert_eq!(over(0x1234_5677, 35), None);
        for (times, by, own) in [(0xCCCC_CCCD_u64, 35, 10_u64), (0xAAAA_AAAB, 33, 3)] {
            for x in (0..=u32::MAX).step_by(65_521).chain([u32::MAX, 9, 10, 11, 29, 30]) {
                assert_eq!((u64::from(x) * times) >> by, u64::from(x) / own);
            }
        }
    }

    #[test]
    fn a_byte_of_a_number_that_was_read_is_read_alone() {
        let mut pool = Pool::default();
        let place = pool.add(Node::Given(1));
        let whole = pool.load(place, Kind::Int);
        let byte = pool.low(whole, 1);
        assert_eq!(pool.node(byte), Node::Load(place, Kind::Byte));
        assert_eq!(pool.low(byte, 4), byte);
        let less = pool.plus(byte, -1);
        let less = pool.low(less, 4);
        let more = pool.plus(less, 1);
        let more = pool.low(more, 4);
        assert_eq!(pool.uncut(more, 4), byte);
    }
}
