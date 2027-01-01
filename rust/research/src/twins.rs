//! The likely twin of a function in another exe: that of the other game, or another build of the same one.
//!
//! What a function works with gives it away: the texts it takes, its constants and large numbers, and the same of the
//! functions that it calls and that call it. The rarer a mark is in both exes, the more it counts. What has no marks is
//! found over its place (matching.rs). A twin is where to look, never a proof: each game is read in its own exe.
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::thread;

use crate::classes;
use crate::decode::{Code, Operand};
use crate::exe::{Exe, number};
use crate::flow;
use crate::matching::{Matching, Way};
use crate::text::short;

const LARGE: u64 = 0x100; // smaller numbers are in every function
const COMMON: usize = 400; // a mark that more functions have says nothing
const NEAR: usize = 40; // callers and called functions that are looked at
const BEST: usize = 6; // of the likely twins of such a neighbour
const LONGEST: usize = 48; // letters of a text that are shown
const REASONS: usize = 7;

/// What a function works with.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Mark {
    Text(String),
    /// The bytes of a constant: one number, or all four of a vector.
    Constant(Vec<u8>),
    Number(i64),
}

impl Mark {
    fn number(value: i64) -> Option<Self> {
        (value.unsigned_abs() >= LARGE).then_some(Self::Number(value))
    }

    fn told(&self) -> String {
        match self {
            Self::Text(own) => format!("\"{}\"", own.chars().take(LONGEST).collect::<String>()),
            Self::Number(own) if own.unsigned_abs() < 0x10000 => format!("{own}"),
            Self::Number(own) => format!("{own:#x}"),
            Self::Constant(own) => {
                let one =
                    |four: &[u8]| number(four, 0).map(f32::from_le_bytes).map_or("?".into(), short);
                match own.len() {
                    8 => number(own, 0)
                        .map(f64::from_le_bytes)
                        .map_or("?".into(), |own| own.to_string()),
                    _ => own.chunks(4).map(one).collect::<Vec<_>>().join(" "),
                }
            }
        }
    }
}

fn mixed(mark: &Mark) -> u64 {
    let (kind, bytes) = match mark {
        Mark::Text(own) => (1u8, own.as_bytes().to_vec()),
        Mark::Constant(own) => (2, own.clone()),
        Mark::Number(own) => (3, own.to_le_bytes().to_vec()),
    };
    let start = 0xcbf2_9ce4_8422_2325_u64;
    [kind]
        .iter()
        .chain(&bytes)
        .fold(start, |own, byte| (own ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3))
}

/// The text at *address*, if four or more plain letters stand there.
fn text(exe: &Exe, address: u64) -> Option<String> {
    let from = exe.data.get(exe.offset(address)?..)?;
    let is_plain = |byte: &u8| (0x20..0x7F).contains(byte);
    let size = from.iter().take(400).take_while(|byte| is_plain(byte)).count();
    if size >= 4 && from.get(size) == Some(&0) {
        return Some(from[..size].iter().map(|&byte| char::from(byte)).collect());
    }
    let wide = from.as_chunks::<2>().0.iter().take(400);
    let wide: String = wide
        .take_while(|two| is_plain(&two[0]) && two[1] == 0)
        .map(|two| char::from(two[0]))
        .collect();
    (wide.len() >= 4).then_some(wide)
}

/// The bytes of the constant that a floating point instruction takes from *address*.
fn constant(exe: &Exe, code: &Code, address: u64) -> Option<Vec<u8>> {
    let is_float =
        matches!(code.opcode, 0x10 | 0x28 | 0x2E | 0x2F | 0x51 | 0x54..=0x5F | 0xC2 | 0x6F);
    if code.map != 1 || !is_float || exe.section(address)?.is_writable {
        return None;
    }
    let size = match code.prefix {
        0xF3 if code.opcode != 0x6F => 4,
        0xF2 => 8,
        _ if matches!(code.opcode, 0x2E | 0x2F) => {
            if code.prefix == 0x66 {
                8
            } else {
                4
            }
        }
        _ => 16,
    };
    let at = exe.offset(address)?;
    let own = exe.data.get(at..at + size)?;
    // Four times the same number is that number: compilers do it one way or the other.
    let is_same = own.chunks(4).all(|four| four == &own[..4]);
    let own = if size == 16 && is_same { &own[..4] } else { own };
    own.iter().any(|byte| *byte != 0).then(|| own.to_vec())
}

#[derive(Default)]
struct Function {
    start: u64,
    size: usize,
    marks: Vec<Mark>,
    /// In the order of the code, each as often as it is called.
    calls: Vec<u64>,
}

impl Function {
    fn read(exe: &Exe, start: u64) -> Self {
        let mut own = Self { start, ..Self::default() };
        for (at, code) in flow::instructions(exe, start) {
            own.size += 1;
            let behind = at + code.length as u64;
            if code.map == 0 && matches!(code.opcode, 0xE8 | 0xE9) {
                let target = behind.wrapping_add_signed(code.value);
                let target = exe.jump(target).unwrap_or(target);
                if code.opcode == 0xE8
                    || exe.function(target).first().is_some_and(|own| own.0 == target)
                {
                    own.calls.push(target);
                }
                continue;
            }
            if let Some(Operand::Memory(place)) = code.place
                && place.is_relative
            {
                let target = behind.wrapping_add_signed(i64::from(place.offset));
                if code.map == 0 && code.opcode == 0x8D && !exe.in_code(target) {
                    own.marks.extend(text(exe, target).map(Mark::Text));
                }
                own.marks.extend(constant(exe, &code, target).map(Mark::Constant));
            }
            // Places on the stack say nothing.
            let is_stack = matches!(code.place, Some(Operand::Register(4)));
            let is_number = code.map == 0
                && matches!(code.opcode, 0xB8..=0xBF | 0x81 | 0xC7 | 0x3D | 0x69 | 0x05);
            if is_number && !is_stack {
                own.marks.extend(Mark::number(code.value));
            }
        }
        own.marks.sort_unstable();
        own.marks.dedup();
        own
    }
}

/// Every function of an exe with its marks. They go by their numbers here.
pub struct Index {
    all: Vec<Function>,
    places: HashMap<u64, usize>,
    marks: Vec<Vec<u64>>,
    /// Those that one calls, in the order of its code.
    order: Vec<Vec<u32>>,
    /// The same, each once and without itself.
    calls: Vec<Vec<u32>>,
    callers: Vec<Vec<u32>>,
}

impl Index {
    pub fn of(exe: &Exe) -> Self {
        let read = |starts: &[u64]| -> Vec<Function> {
            let cores = thread::available_parallelism().map_or(1, |cores| cores.get());
            thread::scope(|scope| {
                let parts = starts.chunks(starts.len().div_ceil(cores).max(1));
                let one = |part: &[u64]| {
                    part.iter().map(|&own| Function::read(exe, own)).collect::<Vec<_>>()
                };
                let running: Vec<_> = parts.map(|part| scope.spawn(move || one(part))).collect();
                running
                    .into_iter()
                    .flat_map(|own| own.join().expect("a part of the code"))
                    .collect()
            })
        };
        let mut all = read(&exe.starts());
        // Small functions have no entry of their own: known are those that somebody calls.
        let known: HashSet<u64> = all.iter().map(|own| own.start).collect();
        let more: HashSet<u64> = all.iter().flat_map(|own| &own.calls).copied().collect();
        let mut more: Vec<u64> =
            more.into_iter().filter(|own| !known.contains(own) && exe.in_code(*own)).collect();
        more.sort_unstable();
        all.extend(read(&more));
        let places: HashMap<u64, usize> =
            all.iter().enumerate().map(|(at, own)| (own.start, at)).collect();
        let marks: Vec<Vec<u64>> =
            all.iter().map(|own| own.marks.iter().map(mixed).collect()).collect();
        let number = |own: &u64| places.get(own).map(|own| *own as u32);
        let order: Vec<Vec<u32>> =
            all.iter().map(|own| own.calls.iter().filter_map(number).collect()).collect();
        let mut callers = vec![Vec::new(); all.len()];
        let mut calls = Vec::with_capacity(all.len());
        for (at, own) in order.iter().enumerate() {
            let mut own = own.clone();
            own.sort_unstable();
            own.dedup();
            own.retain(|own| *own as usize != at);
            own.iter().for_each(|called| callers[*called as usize].push(at as u32));
            calls.push(own);
        }
        Self { all, places, marks, order, calls, callers }
    }

    pub fn count(&self) -> usize {
        self.all.len()
    }

    /// Where a function begins.
    pub fn start(&self, at: usize) -> u64 {
        self.all[at].start
    }

    /// What a function works with, each as a number of its own.
    pub fn marks(&self, at: usize) -> &[u64] {
        &self.marks[at]
    }

    /// The same in words.
    pub fn told(&self, at: usize) -> Vec<String> {
        self.all[at].marks.iter().map(Mark::told).collect()
    }

    /// The number of the function at that address.
    pub fn number(&self, address: u64) -> Option<usize> {
        self.places.get(&address).copied()
    }

    /// The functions that one calls, in the order of its code.
    pub fn in_order(&self, at: usize) -> Vec<usize> {
        self.order[at].iter().map(|own| *own as usize).collect()
    }

    pub fn callers(&self, at: usize) -> Vec<usize> {
        self.callers[at].iter().map(|own| *own as usize).collect()
    }

    fn calls(&self, at: usize) -> impl Iterator<Item = usize> + '_ {
        self.calls[at].iter().map(|own| *own as usize)
    }
}

/// What two exes have in common: the marks of both, by a number of their own.
pub struct Common {
    numbers: HashMap<u64, u32>,
    /// What each says: much if few functions have it.
    weights: Vec<f64>,
    sides: [Side; 2],
}

struct Side {
    /// By function: its marks that the other exe has too, sorted.
    marks: Vec<Vec<u32>>,
    /// By mark: the functions that have it.
    with: Vec<Vec<u32>>,
    /// By function: what all its marks say, also those that the other exe does not have.
    sums: Vec<f64>,
}

impl Common {
    pub fn of(ours: &Index, theirs: &Index) -> Self {
        let count = |index: &Index| {
            let mut found: HashMap<u64, u32> = HashMap::new();
            index.marks.iter().flatten().for_each(|own| *found.entry(*own).or_default() += 1);
            found
        };
        let (one, other) = thread::scope(|scope| {
            let one = scope.spawn(|| count(ours));
            let other = count(theirs);
            (one.join().expect("the marks of an exe"), other)
        });
        let weight = |mark: &u64| {
            let of = |all: &HashMap<u64, u32>| all.get(mark).copied().unwrap_or(0) as usize;
            let most = of(&one).max(of(&other)).max(1);
            if most > COMMON { 0.0 } else { 1.0 - (most as f64).ln() / (COMMON as f64 + 1.0).ln() }
        };
        let (mut numbers, mut weights) = (HashMap::new(), Vec::new());
        for mark in one.keys().filter(|own| other.contains_key(own)) {
            let own = weight(mark);
            if own > 0.0 {
                numbers.insert(*mark, weights.len() as u32);
                weights.push(own);
            }
        }
        let side = |index: &Index| {
            let mut with = vec![Vec::new(); weights.len()];
            let mut marks = Vec::with_capacity(index.marks.len());
            for (at, all) in index.marks.iter().enumerate() {
                let mut own: Vec<u32> =
                    all.iter().filter_map(|own| numbers.get(own)).copied().collect();
                own.sort_unstable();
                own.dedup();
                own.iter().for_each(|own| with[*own as usize].push(at as u32));
                marks.push(own);
            }
            let sums = index.marks.iter().map(|all| all.iter().map(weight).sum()).collect();
            Side { marks, with, sums }
        };
        let sides = thread::scope(|scope| {
            let one = scope.spawn(|| side(ours));
            let other = side(theirs);
            [one.join().expect("the marks of an exe"), other]
        });
        Self { numbers, weights, sides }
    }
}

/// Two exes beside each other, seen from one of them.
pub struct Pair<'a> {
    pub ours: &'a Index,
    pub theirs: &'a Index,
    pub common: &'a Common,
    /// Which side of `common` ours is.
    pub side: usize,
}

impl<'a> Pair<'a> {
    /// The same, seen from the other one.
    pub fn back(&self) -> Self {
        Self { ours: self.theirs, theirs: self.ours, common: self.common, side: 1 - self.side }
    }

    fn sides(&self) -> (&'a Side, &'a Side) {
        (&self.common.sides[self.side], &self.common.sides[1 - self.side])
    }

    /// Can they be the same at all? From 0 to 1, by how long they are and by what they work with. *most*: so many times
    /// as long one of them may be.
    pub fn fit(&self, one: usize, other: usize, most: f64) -> f64 {
        const SHORT: f64 = 6.0; // instructions that make no difference
        let sizes =
            [self.ours.all[one].size as f64 + SHORT, self.theirs.all[other].size as f64 + SHORT];
        let size = (sizes[0] / sizes[1]).min(sizes[1] / sizes[0]);
        if size * most < 1.0 {
            return 0.0;
        }
        let (ours, theirs) = self.sides();
        let least = ours.sums[one].min(theirs.sums[other]);
        if least < 1.0 {
            return size.sqrt();
        }
        // Both work with rare things: with none in common they are hardly the same.
        size.sqrt() * (0.35 + 0.65 * (self.in_common(one, other) / least).min(1.0))
    }

    /// What the marks say that both have.
    fn in_common(&self, one: usize, other: usize) -> f64 {
        let (ours, theirs) = self.sides();
        let (few, many) = (&ours.marks[one], &theirs.marks[other]);
        let (few, many) = if few.len() <= many.len() { (few, many) } else { (many, few) };
        let shared = few.iter().filter(|own| many.binary_search(own).is_ok());
        shared.map(|own| self.common.weights[*own as usize]).sum()
    }

    /// The functions there that work with the same things as the one at *at* here: how alike, from 0 to 1, and how
    /// much of it there is to go by. Only marks lead to one that no more than *most* functions there have.
    pub fn like(&self, at: usize, most: usize) -> Vec<(usize, f64, f64)> {
        let (ours, theirs) = self.sides();
        let mut each: Vec<(u32, f64)> = Vec::new();
        for mark in &ours.marks[at] {
            let (weight, with) =
                (self.common.weights[*mark as usize], &theirs.with[*mark as usize]);
            if with.len() <= most {
                each.extend(with.iter().map(|own| (*own, weight)));
            }
        }
        each.sort_unstable_by_key(|own| own.0);
        let mut found: Vec<_> = each
            .chunk_by(|one, other| one.0 == other.0)
            .map(|same| {
                let own = same[0].0 as usize;
                let shared = if most < COMMON {
                    self.in_common(at, own)
                } else {
                    same.iter().map(|own| own.1).sum()
                };
                (own, shared / (ours.sums[at] * theirs.sums[own]).sqrt().max(1e-9), shared)
            })
            .collect();
        found.sort_by(|one, other| {
            (other.1 * other.2).total_cmp(&(one.1 * one.2)).then(one.0.cmp(&other.0))
        });
        found
    }

    /// The likely twins of the function at *at*, the best first, with the points of each.
    pub fn twins(&self, at: usize) -> Vec<(usize, f64)> {
        let mut points: HashMap<usize, f64> = HashMap::new();
        for (one, alike, shared) in self.like(at, COMMON) {
            *points.entry(one).or_default() += alike * shared.min(6.0);
        }
        // The more functions a neighbour is a neighbour of, the less it says.
        let mut near = |ours: Vec<usize>,
                        back: &dyn Fn(usize) -> Vec<usize>,
                        many: &dyn Fn(usize) -> usize| {
            for one in ours.into_iter().take(NEAR) {
                let share = 1.0 / (1.0 + (many(one) as f64).ln().max(0.0));
                let mut best: HashMap<usize, f64> = HashMap::new();
                for (other, alike, shared) in self.like(one, COMMON).into_iter().take(BEST) {
                    for own in back(other) {
                        let own = best.entry(own).or_default();
                        *own = own.max(alike * shared.min(3.0) * share);
                    }
                }
                best.into_iter().for_each(|(own, more)| *points.entry(own).or_default() += more);
            }
        };
        let theirs = self.theirs;
        let up =
            |own: usize| theirs.callers[own].iter().map(|own| *own as usize).collect::<Vec<_>>();
        let down = |own: usize| theirs.calls(own).collect::<Vec<_>>();
        near(self.ours.calls(at).collect(), &up, &|one| self.ours.callers[one].len());
        let callers = self.ours.callers[at].iter().map(|own| *own as usize).collect();
        near(callers, &down, &|one| self.ours.calls[one].len());
        let size = self.ours.all[at].size.max(1) as f64;
        let mut found: Vec<(usize, f64)> = points
            .into_iter()
            .map(|(own, points)| {
                let other = self.theirs.all[own].size.max(1) as f64;
                (own, points * (0.5 + 0.5 * (size / other).min(other / size)))
            })
            .collect();
        found.sort_by(|one, other| other.1.total_cmp(&one.1).then(one.0.cmp(&other.0)));
        found
    }

    /// What both have, the rarest first.
    fn shared(&self, one: usize, other: usize) -> Vec<String> {
        let (ours, theirs) = (&self.ours.all[one], &self.theirs.all[other]);
        let theirs: HashSet<&Mark> = theirs.marks.iter().collect();
        let mut both: Vec<_> = ours
            .marks
            .iter()
            .filter(|own| theirs.contains(own))
            .filter_map(|own| {
                let number = self.common.numbers.get(&mixed(own))?;
                Some((self.common.weights[*number as usize], own))
            })
            .collect();
        both.sort_by(|one, other| other.0.total_cmp(&one.0).then(one.1.cmp(other.1)));
        both.iter().take(REASONS).map(|own| own.1.told()).collect()
    }
}

/// The functions in *theirs* that are surely the twins of those around these addresses, by address.
pub fn sure(ours: &Exe, theirs: &Exe, addresses: &[u64]) -> HashMap<u64, u64> {
    let (one, other) = (Index::of(ours), Index::of(theirs));
    let common = Common::of(&one, &other);
    let pair = Pair { ours: &one, theirs: &other, common: &common, side: 0 };
    let matching = Matching::of(&pair, [&classes::all(ours), &classes::all(theirs)]);
    let there = |address: &u64| {
        let own = ours.owner(*address);
        let at = *one.places.get(&ours.jump(own).unwrap_or(own))?;
        Some((*address, other.all[matching.there[at]?.0].start))
    };
    addresses.iter().filter_map(there).collect()
}

/// The likely twins of the function around each of the *addresses*, the best *most* of them. With an address there that
/// is known to be the twin only its place among them is told: that is how the search itself is tested.
pub fn told(
    ours: &Exe,
    theirs: &Exe,
    addresses: &[(u64, Option<u64>)],
    most: usize,
) -> Result<String, String> {
    let (one, other) = thread::scope(|scope| {
        let one = scope.spawn(|| Index::of(ours));
        let other = Index::of(theirs);
        (one.join().expect("an exe"), other)
    });
    let common = Common::of(&one, &other);
    let pair = Pair { ours: &one, theirs: &other, common: &common, side: 0 };
    let tables = [classes::all(ours), classes::all(theirs)];
    let matching = Matching::of(&pair, [&tables[0], &tables[1]]);
    let start = |exe: &Exe, address: u64| {
        let own = exe.owner(address);
        exe.jump(own).unwrap_or(own)
    };
    let (mut told, mut places) = (String::new(), Vec::new());
    for &(address, known) in addresses {
        let from = start(ours, address);
        let Some(&at) = one.places.get(&from) else {
            let _ = writeln!(told, "{address:#x}: no function there that is known");
            continue;
        };
        let own = &one.all[at];
        let mut all = pair.twins(at);
        let sure = matching.there[at];
        if let Some((there, _)) = sure {
            let points = all.iter().find(|own| own.0 == there).map_or(0.0, |own| own.1);
            all.retain(|own| own.0 != there);
            all.insert(0, (there, points));
        }
        if let Some(known) = known {
            let wanted = start(theirs, known);
            if !other.places.contains_key(&wanted) {
                let _ = writeln!(told, "{from:#x} {known:#x}: no function there in the other exe");
                continue;
            }
            let place = all.iter().position(|own| other.all[own.0].start == wanted);
            let place = place.map_or("not among them".into(), |own| (own + 1).to_string());
            let how = sure.map_or("not sure".into(), |own| format!("{:?}", own.1));
            let _ = writeln!(told, "{from:#x} {wanted:#x}: {place} of {} ({how})", all.len());
            places.push(place);
            continue;
        }
        let _ = writeln!(
            told,
            "{from:#x}: {} instructions, {} marks, calls {} functions, called by {}",
            own.size,
            own.marks.len(),
            one.calls[at].len(),
            one.callers[at].len()
        );
        for (place, points) in all.iter().take(most) {
            let there = &other.all[*place];
            let shared = pair.shared(at, *place);
            let shared =
                if shared.is_empty() { "only what is around it".into() } else { shared.join(", ") };
            let _ = writeln!(
                told,
                "  {:#x}  {points:.1} points, {} instructions; both have: {shared}",
                there.start, there.size
            );
        }
        let is_clear = match (all.first(), all.get(1)) {
            (Some(best), Some(next)) => best.1 >= 2.0 && best.1 >= 1.5 * next.1,
            (Some(best), None) => best.1 >= 2.0,
            _ => false,
        };
        told += match (sure, is_clear) {
            (Some((_, Way::Marks)), _) => {
                "  the first works with the same rare things, and each is the other's best\n"
            }
            (Some(_), _) => {
                "  the first is in the same place: called or listed between the same functions\n"
            }
            (_, true) => "  the first is far ahead of the others\n",
            _ if all.is_empty() => "  none: nothing in it or around it is known there\n",
            _ => "  none is clearly ahead: compare them\n",
        };
    }
    let _ = writeln!(
        told,
        "{} of {} functions have a likely twin, {} by what they work with. Read it there before you use it",
        matching.count(|_| true),
        one.count(),
        matching.count(|own| own == Way::Marks)
    );
    if !places.is_empty() {
        let within = |most: usize| {
            places.iter().filter(|own| own.parse::<usize>().is_ok_and(|own| own <= most)).count()
        };
        let _ = writeln!(
            told,
            "{} known twins: {} found first, {} within 3, {} within 10",
            places.len(),
            within(1),
            within(3),
            within(10)
        );
    }
    Ok(told)
}

#[cfg(test)]
mod tests {
    use super::Mark;

    #[test]
    fn number_marks_keep_the_sign_even_at_the_signed_minimum() {
        for value in [i64::MIN, -256, 256, i64::MAX] {
            assert!(Mark::number(value) == Some(Mark::Number(value)));
        }
        for value in [-255, 0, 255] {
            assert!(Mark::number(value).is_none());
        }
    }
}
