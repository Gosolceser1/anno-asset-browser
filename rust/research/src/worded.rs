//! Formulas in words: names, numbers, signs and brackets.
use std::collections::{BTreeMap, HashMap};

use crate::blocks::Read;
use crate::exe::{Exe, number};
use crate::formula::{Form, How, Id, Kind, Node, One, Two};
use crate::given_names::Objects;
use crate::map::Given;
use crate::math;
use crate::shown;
use crate::text::short;
use crate::uses::{Uses, size_of};

pub struct Words<'a> {
    pub exe: &'a Exe,
    pub read: Read<'a>,
    pub uses: Uses,
    /// Numbers that stand in the exe, by their address.
    pub numbers: BTreeMap<u64, String>,
    /// Lines that belong before the one that is written now.
    pub before: Vec<String>,
    /// The same, as what they are called in the line that is written now.
    pub defined: Vec<(String, Id, Kind)>,
    names: HashMap<Id, String>,
    /// The calls of the C library's math: its name and what it is given, by the place of the call.
    pub math: BTreeMap<u64, (String, Vec<Id>)>,
    /// Whether one formula is written whole: math stands in it, and `clamp` and the like have their names.
    pub is_whole: bool,
    /// The groups of settings that the function asks for.
    given: Given,
    /// Whose fields and slots have names of ours.
    pub objects: Objects,
    count: [usize; 3],
}

pub fn given_name(own: u8) -> String {
    const PLAIN: [&str; 16] = [
        "rax0", "arg1", "arg2", "rbx0", "rsp0", "rbp0", "rsi0", "rdi0", "arg3", "arg4", "r10_0",
        "r11_0", "r12_0", "r13_0", "r14_0", "r15_0",
    ];
    match own {
        0..=15 => PLAIN[usize::from(own)].into(),
        16..=19 => format!("farg{}", own - 15),
        _ => format!("xmm{}_0", own - 16),
    }
}

/// The level of what is written: what binds less than its surroundings stands in brackets.
pub const ATOM: u8 = 9;
const TIMES: u8 = 7;
const PLUS: u8 = 6;
const SHIFT: u8 = 5;
const BITS: u8 = 4;
const THAN: u8 = 3;
const CHOICE: u8 = 1;

fn whole(value: u64) -> String {
    let own = value as i64;
    match own {
        -9..=9 => format!("{own}"),
        -0xFFFFF..=-10 => format!("-{:#x}", -own),
        _ => format!("{value:#x}"),
    }
}

/// A number that is counted with: how often, by how much, which one. Those of the size of an asset's number
/// stand as the files write them, with their hex digits behind.
fn counted(value: u64) -> String {
    let own = value as i64;
    let is_round = value.trailing_zeros() >= 8 || value.count_ones() <= 2;
    match own {
        -9999..=9999 => format!("{own}"),
        10_000..=99_999_999 if !is_round => format!("{own} ({value:#x})"),
        _ => whole(value),
    }
}

/// A number in a comparison without signs: what would be below zero is a big number there.
fn unsigned(value: u64, size: u8) -> String {
    let own = if size < 8 { value & (u64::MAX >> (64 - 8 * u32::from(size))) } else { value };
    if (own as i64) < 0 { format!("{own:#x}") } else { counted(own) }
}

/// Whether the brackets of *inside* close only what they opened there.
fn is_one_bracket(inside: &str) -> bool {
    let mut deep = 0i32;
    for own in inside.chars() {
        deep += i32::from(own == '(') - i32::from(own == ')');
        if deep < 0 {
            return false;
        }
    }
    deep == 0
}

/// A number as bits: what is left out of everything stands as that.
fn masked(value: u64) -> String {
    if (value as i64) < -1 && (!value).leading_zeros() >= 48 {
        format!("~{}", counted(!value))
    } else {
        whole(value)
    }
}

/// Four bytes as the float that they rather are, if they are.
fn as_float(value: u64) -> Option<f32> {
    let own = f32::from_bits(value as u32);
    let is_round = |own: f32| (own * 1000.0).fract() == 0.0 || short(own).len() <= 7;
    ((1e-5..1e7).contains(&own.abs()) && value >> 32 == 0 && value > 0xFFFF && is_round(own))
        .then_some(own)
}

/// Names of instructions that have no formula here.
fn raw_name(map: u8, opcode: u8, prefix: u8) -> String {
    let own = match (map, opcode) {
        (1, 0xFE) => "add_ints",
        (1, 0xFA) => "less_ints",
        (1, 0xD4) => "add_longs",
        (1, 0x76) => "equal_ints",
        (1, 0x74) => "equal_bytes",
        (1, 0x66) => "above_ints",
        (1, 0xD7) => "signs_of_bytes",
        (1, 0xC2) => "compared",
        (1, 0x62) => "ints_low",
        (1, 0x6A) => "ints_high",
        (1, 0x60) => "bytes_low",
        (1, 0x61) => "words_low",
        (1, 0x72) => "shifted_ints",
        (1, 0x73) => "shifted",
        (1, 0xF4) => "times_longs",
        (1, 0xA4) => "shld",
        (1, 0xAC) => "shrd",
        (1, 0xC8) => "bytes_turned",
        (2, 0x00) => "shuffled",
        (2, 0x40) => "times_ints",
        (2, 0x39) => "least_ints",
        (2, 0x3D) => "most_ints",
        (2, 0x1A) => "twice",
        (3, 0x18 | 0x38) => "with_half",
        (3, 0x19 | 0x39) => "half_of",
        (3, 0x06 | 0x46) => "halves",
        (3, 0x0F) => "moved_bytes",
        (3, 0x4A | 0x4B) => "chosen",
        _ => return format!("op_{map}_{opcode:02x}_{prefix:02x}"),
    };
    own.into()
}

impl<'a> Words<'a> {
    pub fn new(exe: &'a Exe, read: Read<'a>, uses: Uses) -> Self {
        let (given, objects) = (Given::of(exe, &read), Objects::of(exe, &read));
        Self {
            given,
            objects,
            exe,
            read,
            uses,
            numbers: BTreeMap::new(),
            before: Vec::new(),
            defined: Vec::new(),
            math: BTreeMap::new(),
            is_whole: false,
            names: HashMap::new(),
            count: [0; 3],
        }
    }

    pub fn name(&mut self, id: Id, letter: char) -> String {
        if let Some(own) = self.names.get(&id) {
            return own.clone();
        }
        let at = usize::from(letter == 'v') + 2 * usize::from(letter == 'r');
        self.count[at] += 1;
        let own = format!("{letter}{}", self.count[at]);
        self.names.insert(id, own.clone());
        own
    }

    /// What has that name.
    pub fn named(&self, name: &str) -> Option<Id> {
        self.names.iter().find(|own| own.1 == name).map(|own| *own.0)
    }

    /// The names of terms go; what a call gives or a loop changes keeps its own.
    pub fn forget(&mut self) {
        self.names.retain(|_, own| !own.starts_with('t'));
        self.count[0] = 0;
        self.before.clear();
        self.defined.clear();
        self.is_whole = true;
    }

    /// `clamp`, `lerp` and `length`, where it is exactly that.
    fn meant(&mut self, id: Id) -> Option<String> {
        let (exe, lifter) = (self.exe, &self.read.lifter);
        let number = |own: Id| match lifter.pool.node(own) {
            Node::Number(own) => Some(f32::from_bits(own as u32)),
            Node::Load(address, Kind::Float) => {
                lifter.constant(address, 4)?;
                let at = exe.offset(lifter.pool.is_number(address)?)?;
                Some(f32::from_le_bytes(crate::exe::number(&exe.data, at)?))
            }
            _ => None,
        };
        let (name, kind, parts) = crate::whole::meant(&lifter.pool, id, number)?;
        let parts: Vec<String> = parts.into_iter().map(|own| self.told(own, kind).0).collect();
        Some(format!("{name}({})", parts.join(", ")))
    }

    /// Gives something the name that something else has.
    pub fn same(&mut self, id: Id, name: String) {
        self.names.insert(id, name);
    }

    /// A call's result; that in xmm0 has the same number.
    /// The group of settings that the call at *at* gives back.
    pub fn group(&self, at: u64) -> Option<&'static str> {
        self.given.at(at)
    }

    pub fn back(&mut self, at: u64, register: u8) -> String {
        let first = self.read.lifter.pool.add(Node::Back(at, 0));
        let own = self.name(first, 'r');
        if register == 0 { own } else { own.replace('r', "f") }
    }

    pub fn inside(&mut self, id: Id, kind: Kind, least: u8) -> String {
        let (own, level) = self.told(id, kind);
        if level < least { format!("({own})") } else { own }
    }

    /// What a shift or a bit operation works on: all but a name stands in brackets, because few readers know
    /// which of `+`, `>>` and `&` goes first. *among*: the operation that may go on without them.
    fn clear(&mut self, id: Id, kind: Kind, among: Option<Two>) -> String {
        let (own, level) = self.told(id, kind);
        let written = self.uses.written(&self.read.lifter.pool, id);
        let goes_on = among.is_some_and(|among| {
            level == BITS
                && matches!(self.read.lifter.pool.node(written), Node::Two(own, ..) if own == among)
        });
        if level == ATOM || goes_on { own } else { format!("({own})") }
    }

    fn number(&self, value: u64, kind: Kind) -> String {
        match kind {
            Kind::Float if value == 0 => "0".into(),
            Kind::Float => math::told(f32::from_bits(value as u32)),
            Kind::Double => format!("{}", f64::from_bits(value)),
            Kind::Int => match as_float(value) {
                Some(own) => format!("{}f", short(own)),
                None => {
                    // What is no small number below zero stands as its four bytes.
                    let own = i64::from(value as u32 as i32);
                    if own < -0xFFFFF {
                        format!("{:#x}", value as u32)
                    } else {
                        counted(own as u64)
                    }
                }
            },
            Kind::Byte => counted(i64::from(value as u8 as i8) as u64),
            _ => match shown::text(self.exe, value) {
                Some(own) => format!("{own}@{value:#x}"),
                None => counted(value),
            },
        }
    }

    pub fn at_place(&mut self, address: Id, kind: Kind) -> String {
        let pool = &self.read.lifter.pool;
        match pool.node(address) {
            Node::Stack(place) => own_place(place),
            Node::One(One::Thread, inside) => {
                let own = self.told(inside, Kind::Long).0;
                format!("{}:thread[{own}]", kind.letter())
            }
            _ => {
                let name = self.given.named(&self.read, address);
                let name = name.map_or(String::new(), |own| format!("{{{own}}}"));
                let own = self.told(address, Kind::Long).0;
                format!("{}[{own}]{name}", kind.letter())
            }
        }
    }

    /// What stands at an address where nobody writes.
    pub fn constant(&mut self, address: Id, kind: Kind) -> Option<String> {
        let place = self.read.lifter.pool.is_number(address)?;
        self.read.lifter.constant(address, 1)?;
        let at = self.exe.offset(place)?;
        let float = |at: usize| Some(f32::from_le_bytes(number(&self.exe.data, at)?));
        let all = |many: usize| -> Option<String> {
            let own: Option<Vec<f32>> = (0..many).map(|one| float(at + 4 * one)).collect();
            let own = own?;
            let is_same = own.iter().all(|one| one.to_bits() == own[0].to_bits());
            let own: Vec<String> = own.into_iter().map(math::told).collect();
            Some(if is_same { format!("all({})", own[0]) } else { format!("({})", own.join(", ")) })
        };
        let own = match kind {
            Kind::Float => math::told(float(at)?),
            Kind::Double => format!("{}", f64::from_le_bytes(number(&self.exe.data, at)?)),
            Kind::Four => all(4)?,
            Kind::Eight => all(8)?,
            _ => {
                let own = self.read.lifter.constant(address, kind.size() as usize)?;
                self.number(own, kind)
            }
        };
        self.numbers.insert(place, own.clone());
        Some(own)
    }

    /// The formula in words, and how strongly it holds together.
    pub fn told(&mut self, id: Id, kind: Kind) -> (String, u8) {
        let id = self.uses.written(&self.read.lifter.pool, id);
        if self.uses.repeated.contains(&id) {
            if !self.names.contains_key(&id) {
                let own = self.spelt(id, kind).0;
                if is_name(&own) {
                    self.names.insert(id, own);
                } else {
                    let name = self.name(id, 't');
                    self.before.push(format!("{name} = {own}"));
                    self.defined.push((name, id, kind));
                }
            }
            return (self.names[&id].clone(), ATOM);
        }
        self.spelt(id, kind)
    }

    /// The same, whether it has a name or not.
    fn spelt(&mut self, id: Id, kind: Kind) -> (String, u8) {
        let node = self.read.lifter.pool.node(id);
        if self.is_whole {
            if let Some(own) = self.meant(id) {
                return (own, ATOM);
            }
            if let Node::Back(at, 16) = node
                && let Some((name, parts)) = self.math.get(&at).cloned()
            {
                let parts: Vec<String> =
                    parts.into_iter().map(|own| self.told(own, Kind::Float).0).collect();
                return (format!("{name}({})", parts.join(", ")), ATOM);
            }
        }
        let form_kind = |form: Form| match form {
            Form::Double | Form::Doubles => Kind::Double,
            _ => Kind::Float,
        };
        match node {
            Node::Number(value) => (self.number(value, kind), ATOM),
            Node::Given(own) => (given_name(own), ATOM),
            Node::GivenOn(place) => (format!("arg{}", (place - 0x28) / 8 + 5), ATOM),
            Node::Stack(place) => (format!("&{}", own_place(place)), ATOM),
            Node::Load(address, own) => {
                // The same bytes are a whole number or a float by what is done with them.
                let is_whole = matches!(kind, Kind::Byte | Kind::Word | Kind::Int | Kind::Long);
                let shown = match own {
                    Kind::Float if is_whole => Kind::Int,
                    Kind::Double if is_whole => Kind::Long,
                    Kind::Int if kind == Kind::Float => Kind::Float,
                    Kind::Long if kind == Kind::Double => Kind::Double,
                    _ => own,
                };
                match self.constant(address, shown) {
                    Some(own) => (own, ATOM),
                    None => (self.at_place(address, shown), ATOM),
                }
            }
            Node::Kept(..) => (self.name(id, 't'), ATOM),
            Node::Joined(..) => (self.name(id, 'v'), ATOM),
            Node::Back(at, own) => (self.back(at, own), ATOM),
            Node::Lost(_, own) => {
                (format!("?{}", given_name(own.min(31)).trim_end_matches('0')), ATOM)
            }
            Node::One(own, inside) => self.one(own, inside, kind),
            Node::Two(own, one, two) => {
                let many = self.uses.ids.get(&id).copied().unwrap_or(8);
                self.two(own, one, two, kind, many)
            }
            Node::Is(how, size, one, two) => {
                let kind = Kind::whole(size);
                let pool = &self.read.lifter.pool;
                let numbers = [pool.is_number(one), pool.is_number(two)];
                let is_unsigned =
                    matches!(how, How::Below | How::NotBelow | How::NotAbove | How::Above);
                let sign = match how {
                    // Without signs nothing is below zero.
                    How::NotAbove if numbers[1] == Some(0) => "==",
                    How::Above if numbers[1] == Some(0) => "!=",
                    How::Equal => "==",
                    How::Other => "!=",
                    How::Less => "<",
                    How::AtLeast => ">=",
                    How::AtMost => "<=",
                    How::More => ">",
                    How::Below => "<u",
                    How::NotBelow => ">=u",
                    How::NotAbove => "<=u",
                    How::Above => ">u",
                };
                // In C `a & b == c` means `a & (b == c)`: here the brackets say which it is.
                let is_signed = matches!(how, How::Less | How::AtLeast | How::AtMost | How::More);
                let side = |own: &mut Self, id: Id, number: Option<u64>| match number {
                    Some(value) if is_unsigned => unsigned(value, size),
                    // One or two bytes with a sign: the comparison takes them so.
                    Some(value) if is_signed && size == 1 => (value as i8).to_string(),
                    Some(value) if is_signed && size == 2 => (value as i16).to_string(),
                    None if is_signed && size <= 2 => {
                        let told = own.inside(id, kind, SHIFT);
                        let cut = if size == 1 { "u8(" } else { "u16(" };
                        let bare = told.strip_prefix(cut).and_then(|rest| rest.strip_suffix(')'));
                        let bare = bare.filter(|rest| is_one_bracket(rest)).unwrap_or(&told);
                        format!("i{}({bare})", 8 * u32::from(size))
                    }
                    _ => own.inside(id, kind, SHIFT),
                };
                let (one, two) = (side(self, one, numbers[0]), side(self, two, numbers[1]));
                (format!("{one} {sign} {two}"), THAN)
            }
            Node::Floats(how, form, one, two) => {
                let kind = form_kind(form);
                let (one, two) = (self.inside(one, kind, BITS), self.inside(two, kind, BITS));
                match how {
                    How::Above => (format!("{one} > {two}"), THAN),
                    How::NotBelow => (format!("{one} >= {two}"), THAN),
                    How::Below => (format!("!({one} >= {two})"), ATOM),
                    How::NotAbove => (format!("!({one} > {two})"), ATOM),
                    How::Equal => (format!("{one} == {two}"), THAN),
                    How::Other => (format!("{one} != {two}"), THAN),
                    How::Less => (format!("is_nan({one}, {two})"), ATOM),
                    _ => (format!("!is_nan({one}, {two})"), ATOM),
                }
            }
            Node::Choice(when, one, two) => {
                let when = self.inside(when, Kind::Long, THAN);
                let (one, two) = (self.inside(one, kind, THAN), self.inside(two, kind, THAN));
                (format!("{when} ? {one} : {two}"), CHOICE)
            }
            Node::Lanes(all) => {
                let many = usize::from(self.uses.used(id)).div_ceil(4).clamp(1, 4);
                if many == 1 {
                    return self.told(all[0], Kind::Float);
                }
                let all: Vec<String> =
                    all[..many].iter().map(|own| self.told(*own, Kind::Float).0).collect();
                (format!("({})", all.join(", ")), ATOM)
            }
            Node::Pair(one, _) if self.uses.used(id) <= 4 => self.told(one, Kind::Float),
            Node::Pair(one, two) => {
                let all = [one, two].map(|own| self.told(own, Kind::Float).0);
                (format!("({})", all.join(", ")), ATOM)
            }
            Node::Lowest(form, own, _) if self.uses.used(id) <= size_of(form) => {
                self.told(own, form_kind(form))
            }
            Node::Lowest(form, own, rest) => {
                let places = if form == Form::Double { "zw" } else { "yzw" };
                let own = self.told(own, form_kind(form)).0;
                (format!("({own}, {}.{places})", self.inside(rest, Kind::Four, ATOM)), ATOM)
            }
        }
    }

    fn one(&mut self, own: One, inside: Id, kind: Kind) -> (String, u8) {
        let of = |own: &mut Self, name: &str, kind: Kind| {
            (format!("{name}({})", own.told(inside, kind).0), ATOM)
        };
        match own {
            One::Low(1) => of(self, "u8", Kind::Long),
            One::Low(2) => of(self, "u16", Kind::Long),
            One::Sign(size @ (1 | 2)) => {
                // Its own cut says how much counts: one inside it need not be told again.
                let inside = self.read.lifter.pool.uncut(inside, size);
                let name = if size == 1 { "i8" } else { "i16" };
                (format!("{name}({})", self.told(inside, Kind::Long).0), ATOM)
            }
            // Four bytes are the usual size, and eight are all of it.
            One::Low(_) | One::Sign(_) => self.told(inside, kind),
            One::Second => of(self, "second_byte", Kind::Long),
            One::Not => (format!("~{}", self.inside(inside, kind, ATOM)), 8),
            One::Minus => (format!("-{}", self.inside(inside, kind, 8)), 8),
            One::Thread => of(self, "thread", Kind::Long),
            One::Float(_, Form::Double | Form::Doubles) => of(self, "double", Kind::Int),
            One::Float(size, _) => {
                let node = self.read.lifter.pool.node(inside);
                match node {
                    // Four bytes that were read and widened with zeros: a number without sign.
                    Node::Load(address, Kind::Int | Kind::Float) if size == 8 => {
                        (format!("float(u32({}))", self.at_place(address, Kind::Int)), ATOM)
                    }
                    Node::Load(address, _) => {
                        (format!("float({})", self.at_place(address, Kind::whole(size))), ATOM)
                    }
                    _ => of(self, "float", Kind::Int),
                }
            }
            One::Whole(form, _, rounds) => {
                let kind = if matches!(form, Form::Double | Form::Doubles) {
                    Kind::Double
                } else {
                    Kind::Float
                };
                of(self, if rounds { "round" } else { "int" }, kind)
            }
            One::Widen => of(self, "f64", Kind::Float),
            One::Narrow => of(self, "f32", Kind::Double),
            One::Root(_) => of(self, "sqrt", kind),
            One::Abs(_) => of(self, "abs", kind),
            One::Negative(_) => (format!("-{}", self.inside(inside, kind, 8)), 8),
            One::RootShare(_) => of(self, "rsqrt", Kind::Float),
            One::Share(_) => of(self, "rcp", Kind::Float),
            One::Rounded(_, how) => of(
                self,
                ["nearest", "floor", "ceil", "trunc"].get(usize::from(how)).unwrap_or(&"rounded"),
                kind,
            ),
            One::All(form) => {
                let kind = if form == Form::Doubles { Kind::Double } else { Kind::Float };
                of(self, "all", kind)
            }
            One::Lane(at) => {
                let is_plain = at == 0
                    && matches!(
                        self.read.lifter.pool.node(inside),
                        Node::Given(_)
                            | Node::Back(..)
                            | Node::Joined(..)
                            | Node::Kept(..)
                            | Node::Lost(..)
                    );
                let own = self.inside(inside, Kind::Float, ATOM);
                let place = ["x", "y", "z", "w"][usize::from(at & 3)];
                (if is_plain { own } else { format!("{own}.{place}") }, ATOM)
            }
            One::Half(at) => {
                let own = self.inside(inside, Kind::Double, ATOM);
                (format!("{own}.{}", ["xy", "zw"][usize::from(at & 1)]), ATOM)
            }
            One::Signs => of(self, "signs", Kind::Four),
            One::FirstBit => of(self, "first_bit", Kind::Long),
            One::LastBit => of(self, "last_bit", Kind::Long),
            One::Bits => of(self, "count_bits", Kind::Long),
        }
    }

    /// *many*: how many of its lowest bytes are used.
    fn two(&mut self, own: Two, one: Id, two: Id, kind: Kind, many: u8) -> (String, u8) {
        let mut with = |sign: &str, level: u8, kind: Kind| {
            let (left, right) = (self.inside(one, kind, level), self.inside(two, kind, level + 1));
            (format!("{left} {sign} {right}"), level)
        };
        let whole_kind = if kind.size() <= 4 && kind != Kind::Float { kind } else { Kind::Long };
        let of_form = |form: Form| match form {
            Form::Double | Form::Doubles => Kind::Double,
            _ => Kind::Float,
        };
        let own_is_least = matches!(own, Two::Least(_));
        match own {
            Two::Add => {
                let node = self.read.lifter.pool.node(two);
                let left = self.inside(one, whole_kind, PLUS);
                match node {
                    Node::Number(value)
                        if (value as i64) < 0 && (value as i64) > -0x1_0000_0000 =>
                    {
                        (format!("{left} - {}", whole((value as i64).unsigned_abs())), PLUS)
                    }
                    Node::Number(value) => {
                        let name = self.objects.field_at(&self.read, one, value as i64);
                        let name = name.unwrap_or_default();
                        (format!("{left} + {}{name}", whole(value)), PLUS)
                    }
                    Node::One(One::Minus, inside) => {
                        (format!("{left} - {}", self.inside(inside, whole_kind, TIMES)), PLUS)
                    }
                    _ => (format!("{left} + {}", self.inside(two, whole_kind, TIMES)), PLUS),
                }
            }
            Two::Times => {
                let left = self.inside(one, whole_kind, TIMES);
                let right = match self.read.lifter.pool.is_number(two) {
                    Some(value) => counted(value),
                    None => self.inside(two, whole_kind, TIMES + 1),
                };
                (format!("{left} * {right}"), TIMES)
            }
            Two::And | Two::Or | Two::Xor => {
                let sign =
                    ["&", "|", "^"][usize::from(own != Two::And) + usize::from(own == Two::Xor)];
                let kind = if own == Two::And { Kind::Long } else { whole_kind };
                let left = self.clear(one, kind, Some(own));
                let right = match self.read.lifter.pool.is_number(two) {
                    Some(value) => masked(value),
                    None => self.clear(two, kind, None),
                };
                (format!("{left} {sign} {right}"), BITS)
            }
            Two::Left | Two::Right | Two::SignedRight => {
                let sign = match own {
                    Two::Left => "<<",
                    Two::Right => ">>",
                    _ => ">>s",
                };
                let (left, right) =
                    (self.clear(one, Kind::Long, None), self.clear(two, Kind::Long, None));
                (format!("{left} {sign} {right}"), SHIFT)
            }
            Two::Over => with("/u", TIMES, whole_kind),
            Two::Rest => with("%u", TIMES, whole_kind),
            Two::SignedOver => with("/", TIMES, whole_kind),
            Two::SignedRest => with("%", TIMES, whole_kind),
            Two::High(_) => {
                let own = [one, two].map(|own| self.told(own, Kind::Long).0);
                (format!("high({} * {})", own[0], own[1]), ATOM)
            }
            Two::Put(size) => {
                let is_lost =
                    matches!(self.read.lifter.pool.node(one), Node::Lost(..) | Node::Back(..));
                let own = self.told(two, kind);
                if is_lost || many <= size {
                    return own;
                }
                (format!("with_low({}, {})", self.told(one, kind).0, own.0), ATOM)
            }
            Two::Plus(form) => with("+", PLUS, of_form(form)),
            Two::Less(form) => with("-", PLUS, of_form(form)),
            Two::By(form) => with("*", TIMES, of_form(form)),
            Two::Share(form) => with("/", TIMES, of_form(form)),
            Two::Least(form) | Two::Most(form) => {
                let own = [one, two].map(|own| self.told(own, of_form(form)).0);
                let name = if own_is_least { "min" } else { "max" };
                (format!("{name}({}, {})", own[0], own[1]), ATOM)
            }
            Two::Both(form) => with("&", BITS, of_form(form)),
            Two::NotBoth(form) => {
                // andnps turns its first operand around, not its second.
                let own =
                    [(one, ATOM), (two, BITS)].map(|own| self.inside(own.0, of_form(form), own.1));
                (format!("~{} & {}", own[0], own[1]), BITS)
            }
            Two::Either(form) => with("|", BITS, of_form(form)),
            Two::OneOf(form) => with("^", BITS, of_form(form)),
            Two::Raw(map, opcode, prefix, value) => {
                let own = [one, two].map(|own| self.told(own, Kind::Four).0);
                let more = if value == 0 { String::new() } else { format!(", {value:#x}") };
                (format!("{}({}, {}{more})", raw_name(map, opcode, prefix), own[0], own[1]), ATOM)
            }
        }
    }
}

/// One of the names that are given here: t1, v2, r3, f4.
pub fn is_name(text: &str) -> bool {
    let mut letters = text.chars();
    matches!(letters.next(), Some('t' | 'v' | 'r' | 'f'))
        && text.len() > 1
        && letters.all(|own| own.is_ascii_digit())
}

/// The name of a place on its own stack. Above its begin lie four that every caller leaves free, and what it was given.
pub fn own_place(place: i32) -> String {
    if place < 0 { format!("s_{:x}", -place) } else { format!("home_{place:x}") }
}
