//! One formula written out whole: the values that stand in other lines and other blocks of the function are put in, down to
//! what it is given, what it reads, its numbers and its calls. What cannot be put in is named as such.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

use crate::blocks::End;
use crate::brief::{Brief, Line};
use crate::exe::Exe;
use crate::formula::{Form, How, Id, Kind, Node, One, Place, Pool, Two};
use crate::lift::{Event, Target};
use crate::worded::{given_name, own_place};

const STEPS: usize = 400; // blocks that are gone through for one value
const CASES: usize = 8; // conditions that one value may hang on; with more its ways are listed one by one
const TWICE: u32 = 12; // parts that are written again, from which on a term gets a name
const LONG: usize = 700; // letters of what a loop does to a value
const MOST: usize = 12; // formulas of one place

/// What comes out of a way through the function.
#[derive(Clone, Copy, PartialEq)]
enum Comes {
    Value(Id),
    /// This way does not lead there.
    Never,
    /// It cannot be told.
    Lost,
}

struct Whole<'a, 'b> {
    brief: &'b mut Brief<'a>,
    /// For each block the one that every way to it goes through last.
    above: BTreeMap<u64, u64>,
    done: HashMap<Id, Id>,
    under: BTreeSet<Id>,
    /// What a loop changes: what it begins with, what each round makes of it.
    rounds: BTreeMap<Id, [Vec<Id>; 2]>,
    /// What comes by several ways that do not say which one it is.
    ways: BTreeMap<Id, Vec<(u64, Id)>>,
    /// What is read from memory, by whether and where it is put away before something writes.
    reads: BTreeMap<Id, BTreeSet<Option<u64>>>,
    kept: Option<u64>,
}

/// For each block the last one that every way to it goes through.
fn above(brief: &Brief) -> BTreeMap<u64, u64> {
    let read = &brief.words.read;
    let all: BTreeSet<u64> = read.blocks.keys().copied().collect();
    let mut over: BTreeMap<u64, BTreeSet<u64>> =
        all.iter().map(|own| (*own, all.clone())).collect();
    over.insert(read.start, BTreeSet::from([read.start]));
    loop {
        let mut is_same = true;
        for (at, block) in read.blocks.iter().filter(|own| *own.0 != read.start) {
            let mut from = block.from.iter().filter_map(|own| over.get(own));
            let first = from.next().cloned().unwrap_or_default();
            let mut own = from.fold(first, |own, next| own.intersection(next).copied().collect());
            own.insert(*at);
            if over[at] != own {
                over.insert(*at, own);
                is_same = false;
            }
        }
        if is_same {
            break;
        }
    }
    // The nearest is the one that has the most above it.
    let nearest = |at: &u64| {
        let own = over[at].iter().filter(|own| *own != at);
        Some((*at, *own.max_by_key(|own| over[own].len())?))
    };
    all.iter().filter_map(nearest).collect()
}

impl Whole<'_, '_> {
    fn node(&self, id: Id) -> Node {
        self.brief.words.read.lifter.pool.node(id)
    }

    fn add(&mut self, node: Node) -> Id {
        self.brief.words.read.lifter.pool.add(node)
    }

    fn is_above(&self, one: u64, mut at: u64) -> bool {
        while at != one {
            let Some(next) = self.above.get(&at) else { return false };
            at = *next;
        }
        true
    }

    /// The same value with everything put in.
    fn put_in(&mut self, id: Id) -> Id {
        if let (Some(own), None) = (self.done.get(&id), self.kept) {
            return *own;
        }
        if !self.under.insert(id) {
            return id;
        }
        let own = self.made(id);
        self.under.remove(&id);
        if self.kept.is_none() {
            self.done.insert(id, own);
        }
        if let Some(many) = self.brief.words.uses.ids.get(&id).copied() {
            let now = self.brief.words.uses.ids.entry(own).or_insert(many);
            *now = (*now).max(many);
        }
        own
    }

    fn made(&mut self, id: Id) -> Id {
        match self.node(id) {
            Node::Joined(block, place) => self.joined(id, block, place),
            Node::Kept(inside, at) => {
                let before = self.kept.replace(at);
                let own = self.put_in(inside);
                self.kept = before;
                own
            }
            Node::Load(address, kind) => {
                let address = self.put_in(address);
                let own = self.add(Node::Load(address, kind));
                self.reads.entry(own).or_default().insert(self.kept);
                if let Some(by) = self.brief.words.read.lifter.read_by.get(&id).copied() {
                    self.brief.words.read.lifter.read_by.entry(own).or_insert(by);
                }
                own
            }
            Node::One(own, inside) => {
                let inside = self.put_in(inside);
                self.one(own, inside)
            }
            Node::Two(own, one, two) => {
                let (one, two) = (self.put_in(one), self.put_in(two));
                self.add(Node::Two(own, one, two))
            }
            Node::Is(how, size, one, two) => {
                let (one, two) = (self.put_in(one), self.put_in(two));
                self.add(Node::Is(how, size, one, two))
            }
            Node::Floats(how, form, one, two) => {
                let (one, two) = (self.put_in(one), self.put_in(two));
                self.add(Node::Floats(how, form, one, two))
            }
            Node::Choice(when, one, two) => {
                let (when, one, two) = (self.put_in(when), self.put_in(one), self.put_in(two));
                self.choice(when, one, two)
            }
            Node::Lanes(all) => {
                let all = all.map(|own| self.put_in(own));
                self.add(Node::Lanes(all))
            }
            Node::Pair(one, two) => {
                let (one, two) = (self.put_in(one), self.put_in(two));
                self.add(Node::Pair(one, two))
            }
            Node::Lowest(form, one, two) => {
                let (one, two) = (self.put_in(one), self.put_in(two));
                self.add(Node::Lowest(form, one, two))
            }
            Node::Back(at, 16) => {
                let args = self.brief.words.math.get(&at).cloned();
                if let Some((name, args)) = args {
                    let args: Vec<Id> = args.into_iter().map(|own| self.put_in(own)).collect();
                    self.brief.words.math.insert(at, (name, args));
                }
                id
            }
            _ => id,
        }
    }

    /// A part of several floats: of a choice it is the choice between the parts.
    fn one(&mut self, own: One, inside: Id) -> Id {
        if let (One::Lane(_) | One::Half(_), Node::Choice(when, one, two)) =
            (own, self.node(inside))
        {
            let (one, two) = (self.one(own, one), self.one(own, two));
            return self.choice(when, one, two);
        }
        let pool = &mut self.brief.words.read.lifter.pool;
        match own {
            One::Lane(at) => pool.lane(inside, at.into()),
            One::Half(at) => pool.half(inside, at.into()),
            _ => pool.one(own, inside),
        }
    }

    fn choice(&mut self, when: Id, one: Id, two: Id) -> Id {
        if one == two {
            return one;
        }
        // `!(a >= b) ? x : y` reads easier as `a >= b ? y : x`, and is the same also for what is no number.
        if let Node::Floats(How::Below | How::NotAbove, ..) = self.node(when) {
            let when = self.not(when);
            return self.choice(when, two, one);
        }
        // `ucomiss` and two jumps: whether one is no number, then whether they are the same. The second says it all.
        if let (Node::Floats(How::Less, _, a, b), Node::Choice(second, yes, no)) =
            (self.node(when), self.node(two))
            && let Node::Floats(how, _, c, d) = self.node(second)
            && (a, b) == (c, d)
            && (how == How::Other && yes == one || how == How::Equal && no == one)
        {
            return two;
        }
        // The C library's root is asked only for what is below zero: it is the root either way.
        for (root, called) in [(one, two), (two, one)] {
            if let (Node::One(One::Root(Form::Single), own), Node::Back(at, 16)) =
                (self.node(root), self.node(called))
                && let Some((name, args)) = self.brief.words.math.get(&at)
                && name == "sqrt"
                && args.first() == Some(&own)
            {
                return root;
            }
        }
        self.add(Node::Choice(when, one, two))
    }

    /// How many conditions stand inside of each other and beside each other in a choice, up to some more than `CASES`.
    fn cases(&self, id: Id) -> usize {
        let (mut next, mut many) = (vec![id], 0);
        while let (Some(own), true) = (next.pop(), many <= CASES) {
            if let Node::Choice(_, one, two) = self.node(own) {
                many += 1;
                next.extend([one, two]);
            }
        }
        many
    }

    fn held(&self, from: u64, place: Place) -> Option<Id> {
        self.brief.words.read.held(from, place)
    }

    /// What differs by the way one came.
    fn joined(&mut self, id: Id, block: u64, place: Place) -> Id {
        let from = self.brief.words.read.blocks.get(&block).map_or(Vec::new(), |b| b.from.clone());
        let (rounds, first): (Vec<u64>, Vec<u64>) =
            from.iter().partition(|own| self.is_above(block, **own));
        if !rounds.is_empty() {
            self.rounds.insert(id, Default::default());
            let [first, each] = [first, rounds].map(|all| {
                let all: Vec<Id> = all.iter().filter_map(|own| self.held(*own, place)).collect();
                let all: BTreeSet<Id> = all.into_iter().map(|own| self.put_in(own)).collect();
                all.into_iter().collect::<Vec<_>>()
            });
            if each == [id] && first.len() == 1 {
                self.rounds.remove(&id);
                return first[0]; // no round changes it
            }
            self.rounds.insert(id, [first, each]);
            return id;
        }
        if let Some(top) = self.above.get(&block).copied() {
            let mut steps = STEPS;
            let known = &mut HashMap::new();
            if let Comes::Value(own) =
                self.through(top, block, place, &mut Vec::new(), known, &mut steps)
                && self.cases(own) <= CASES
            {
                return own;
            }
        }
        let all: Vec<(u64, Id)> =
            from.iter().filter_map(|own| Some((*own, self.held(*own, place)?))).collect();
        let all = all.into_iter().map(|(from, own)| (from, self.put_in(own))).collect();
        self.ways.insert(id, all);
        id
    }

    /// What *place* has at *to* when one goes on from the end of *at*.
    fn through(
        &mut self,
        at: u64,
        to: u64,
        place: Place,
        on: &mut Vec<u64>,
        known: &mut HashMap<u64, Comes>,
        steps: &mut usize,
    ) -> Comes {
        if let Some(own) = known.get(&at) {
            return *own;
        }
        if on.contains(&at) {
            return Comes::Never; // round once more: it comes out by another way
        }
        let Some(left) = steps.checked_sub(1) else { return Comes::Lost };
        *steps = left;
        let Some(end) = self.brief.words.read.blocks.get(&at).map(|own| own.end.clone()) else {
            return Comes::Lost;
        };
        on.push(at);
        let mut go = |own: &mut Self, next: u64| match next == to {
            true => own.held(at, place).map_or(Comes::Lost, |id| Comes::Value(own.put_in(id))),
            false => own.through(next, to, place, on, known, steps),
        };
        let found = match end {
            End::On(next) => go(self, next),
            End::Either { when, there, next, .. } => match (go(self, there), go(self, next)) {
                (Comes::Lost, _) | (_, Comes::Lost) => Comes::Lost,
                (Comes::Never, own) | (own, Comes::Never) => own,
                (Comes::Value(one), Comes::Value(two)) if one == two => Comes::Value(one),
                (Comes::Value(one), Comes::Value(two)) => {
                    let when = self.put_in(when);
                    Comes::Value(self.choice(when, one, two))
                }
            },
            End::Table { by, ways, .. } => {
                let each: Vec<Comes> = ways.iter().map(|own| go(self, *own)).collect();
                let values: BTreeSet<Id> = each
                    .iter()
                    .filter_map(|own| if let Comes::Value(own) = own { Some(*own) } else { None })
                    .collect();
                if each.contains(&Comes::Lost) || values.len() > CASES {
                    Comes::Lost
                } else {
                    let by = self.put_in(by);
                    let mut all: Option<Id> = None;
                    for (number, own) in each.iter().enumerate().rev() {
                        let Comes::Value(own) = own else { continue };
                        all = Some(match all {
                            None => *own,
                            Some(rest) => {
                                let number = self.add(Node::Number(number as u64));
                                let when = self.add(Node::Is(How::Equal, 8, by, number));
                                self.choice(when, *own, rest)
                            }
                        });
                    }
                    all.map_or(Comes::Never, Comes::Value)
                }
            }
            End::Back { .. } | End::Stops => Comes::Never,
            End::Unknown { .. } => Comes::Lost,
        };
        on.pop();
        // Inside of a loop the answer belongs to the way one came.
        if on.is_empty() || found != Comes::Never {
            known.insert(at, found);
        }
        found
    }

    /// Whether *to* can be reached from *from* without *without*.
    fn reaches(&self, from: u64, to: u64, without: u64) -> bool {
        let (mut seen, mut next) = (BTreeSet::from([without]), vec![from]);
        while let Some(at) = next.pop() {
            if at == to {
                return true;
            }
            if seen.insert(at)
                && let Some(block) = self.brief.words.read.blocks.get(&at)
            {
                next.extend(ways(&block.end));
            }
        }
        false
    }

    /// The conditions that hold wherever one comes to *block*, each with the place that asks it.
    fn conditions(&mut self, block: u64) -> Vec<(u64, Id)> {
        let (mut found, mut at) = (Vec::new(), block);
        while let Some(top) = self.above.get(&at).copied() {
            let end = self.brief.words.read.blocks.get(&top).map(|own| own.end.clone());
            if let Some(End::Either { at: place, when, there, next }) = end {
                let both = [there, next].map(|own| self.reaches(own, block, top));
                if both[0] != both[1] {
                    let when = if both[0] { when } else { self.not(when) };
                    found.push((place, self.put_in(when)));
                }
            }
            at = top;
        }
        found.reverse();
        // That two are numbers says nothing where they are compared as well.
        let pairs: Vec<(Id, Id)> = found
            .iter()
            .filter_map(|own| match self.node(own.1) {
                Node::Floats(How::Less | How::AtLeast, ..) => None,
                Node::Floats(_, _, one, two) => Some((one, two)),
                _ => None,
            })
            .collect();
        found.retain(|own| match self.node(own.1) {
            Node::Floats(How::AtLeast, _, one, two) => !pairs.contains(&(one, two)),
            _ => true,
        });
        found
    }

    fn not(&mut self, when: Id) -> Id {
        let node = match self.node(when) {
            Node::Is(how, size, one, two) => Node::Is(other(how), size, one, two),
            Node::Floats(how, form, one, two) => Node::Floats(other(how), form, one, two),
            _ => {
                let zero = self.add(Node::Number(0));
                Node::Is(How::Equal, 1, when, zero)
            }
        };
        self.add(node)
    }

    /// All that stands in these formulas, each once, also what the named calls are given.
    fn parts(&self, from: &[Id]) -> BTreeMap<Id, usize> {
        let mut found: BTreeMap<Id, usize> = BTreeMap::new();
        let mut next: Vec<Id> = from.to_vec();
        let words = &self.brief.words;
        while let Some(id) = next.pop() {
            let id = words.uses.written(&words.read.lifter.pool, id);
            let own = found.entry(id).or_default();
            *own += 1;
            if *own > 1 {
                continue;
            }
            next.extend(words.read.lifter.pool.parts(id));
            if let Node::Back(at, 16) = words.read.lifter.pool.node(id) {
                next.extend(words.math.get(&at).map_or(&[][..], |own| &own.1));
            }
        }
        found
    }

    /// How many parts it has when everything is written wherever it is used.
    fn size(&self, id: Id, known: &mut HashMap<Id, u32>) -> u32 {
        let words = &self.brief.words;
        let id = words.uses.written(&words.read.lifter.pool, id);
        if let Some(own) = known.get(&id) {
            return *own;
        }
        if let Node::Load(address, _) = self.node(id) {
            return 1 + self.size(address, known) / 4; // it reads as one thing
        }
        let mut parts: Vec<Id> = words.read.lifter.pool.parts(id).collect();
        if let Node::Back(at, 16) = self.node(id) {
            parts.extend(words.math.get(&at).map_or(&[][..], |own| &own.1));
        }
        let all =
            parts.into_iter().fold(1_u32, |all, own| all.saturating_add(self.size(own, known)));
        known.insert(id, all);
        all
    }

    /// What a leaf is, where that is more than its name; None: it says everything by itself.
    fn leaf(&mut self, id: Id) -> Option<String> {
        let node = self.node(id);
        let words = &mut self.brief.words;
        match node {
            Node::Given(own) => {
                let what = match own {
                    1 => "given in rcx".into(),
                    2 => "given in rdx".into(),
                    8 | 9 => format!("given in r{own}"),
                    16..=19 => format!("given in xmm{}", own - 16),
                    _ => "what its caller left in that register".into(),
                };
                Some(format!("{}  {what}", given_name(own)))
            }
            Node::GivenOn(place) => {
                Some(format!("arg{}  given on the stack", (place - 0x28) / 8 + 5))
            }
            Node::Load(address, kind) => {
                if words.constant(address, kind).is_some() {
                    return None; // told with the numbers
                }
                let own = words.at_place(address, kind);
                let by = words.read.lifter.read_by.get(&id).copied().flatten();
                let by =
                    by.map_or("read at several places".into(), |at| format!("read at {at:#x}"));
                let what = match kind {
                    Kind::Byte => "1 byte",
                    Kind::Word => "2 bytes",
                    Kind::Int => "4 bytes, whole",
                    Kind::Long => "8 bytes",
                    Kind::Float => "float",
                    Kind::Double => "double",
                    Kind::Four => "4 floats",
                    Kind::Eight => "8 floats",
                };
                let is_own = matches!(words.read.lifter.pool.node(address), Node::Stack(_));
                let is_own =
                    if is_own { ", its own stack: who put it there is not seen" } else { "" };
                Some(format!("{own}  {what}, {by}{is_own}"))
            }
            Node::Stack(place) => Some(format!("{}  a place on its own stack", own_place(place))),
            Node::Back(at, 16) if words.math.contains_key(&at) => {
                let name = words.math[&at].0.clone();
                let target = self.target(at).map_or(String::new(), |own| format!(" {own}"));
                Some(format!("{name}  the C library's, called at {at:#x}:{target}"))
            }
            Node::Back(at, register) => {
                let own = words.back(at, register);
                let group = words.group(at).map_or(String::new(), |own| format!(", gives {own}"));
                let target =
                    self.target(at).unwrap_or_else(|| "a function found at run time".into());
                let given = self.brief.words.uses.handed.get(&at).cloned().unwrap_or_default();
                let given: Vec<String> =
                    given.iter().map(|own| self.brief.words.told(*own, Kind::Long).0).collect();
                Some(format!("{own} = {target}({})  called at {at:#x}{group}", given.join(", ")))
            }
            Node::Lost(at, own) => {
                let own = given_name(own.min(31));
                Some(format!("?{}  not known behind {at:#x}", own.trim_end_matches('0')))
            }
            _ => None,
        }
    }

    fn target(&self, at: u64) -> Option<String> {
        let words = &self.brief.words;
        words.read.blocks.values().flat_map(|own| &own.events).find_map(|own| match own {
            Event::Call { at: own, target: Target::Known(to), .. } if *own == at => {
                Some(format!("{:#x}", words.exe.jump(*to).unwrap_or(*to)))
            }
            _ => None,
        })
    }
}

fn ways(end: &End) -> Vec<u64> {
    match end {
        End::On(there) => vec![*there],
        End::Either { there, next, .. } => vec![*there, *next],
        End::Table { ways, .. } => ways.clone(),
        End::Back { .. } | End::Unknown { .. } | End::Stops => Vec::new(),
    }
}

/// What holds when the other does not, also for what is no number.
fn other(how: How) -> How {
    match how {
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

/// The formulas of the line at a place, whole. *asked*: `0x14...`, or `0x14...:t13` for what has that name in `short`.
pub fn told(exe: &Exe, asked: &str) -> Result<String, String> {
    let (at, name) = asked.split_once(':').map_or((asked, None), |own| (own.0, Some(own.1)));
    let at = crate::address(at)?;
    if !exe.in_code(at) {
        return Err(format!("{at:#x}: not in the code"));
    }
    let start = exe.owner(at);
    let mut brief = Brief::of(exe, start);
    let lines = brief.formulas();
    let wanted = chosen(&mut brief, lines, at, name)?;
    let above = above(&brief);
    let words = &mut brief.words;
    words.uses.repeated.clear();
    words.forget();
    let mut own = Whole {
        brief: &mut brief,
        above,
        done: HashMap::new(),
        under: BTreeSet::new(),
        rounds: BTreeMap::new(),
        ways: BTreeMap::new(),
        reads: BTreeMap::new(),
        kept: None,
    };
    let mut told = String::new();
    // What holds for one way out of a function does not for the other.
    for all in wanted.chunk_by(|one, two| one.block == two.block) {
        own.write(all, &mut told);
    }
    let _ = writeln!(told, "in function {start:#x}; what you cite, read in `code {start:#x}`");
    Ok(told)
}

/// The lines at a place, or with a name.
fn chosen(
    brief: &mut Brief,
    lines: Vec<Line>,
    at: u64,
    name: Option<&str>,
) -> Result<Vec<Line>, String> {
    if let Some(name) = name {
        if let Some(own) = lines.iter().find(|own| own.name == name) {
            return Ok(vec![own.clone()]);
        }
        let (id, at) = brief
            .words
            .named(name)
            .map(|id| (id, at))
            .ok_or_else(|| format!("{name}: no such name in `short` of this function"))?;
        let at = if let Node::Joined(block, _) = brief.words.read.lifter.pool.node(id) {
            block
        } else {
            at
        };
        let kind = Kind::Float;
        return Ok(vec![Line { at, block: at, name: name.into(), to: None, value: id, kind }]);
    }
    if at == brief.words.read.start {
        // Of a whole function what it gives back.
        let all: Vec<Line> =
            lines.into_iter().filter(|own| own.name.starts_with("gives back")).take(MOST).collect();
        return if all.is_empty() {
            let known = crate::math::names(&[at]).remove(&at);
            Err(match known {
                Some(name) => {
                    format!("{at:#x} is {name} of the C library: `run` calculates with it")
                }
                None => format!(
                    "{at:#x}: nothing that it gives back was followed; `short` tells its steps, and \
                     `run` calculates with it"
                ),
            })
        } else {
            Ok(all)
        };
    }
    let block = brief.words.read.blocks.range(..=at).next_back().map(|own| *own.0);
    let here = lines.iter().filter(|own| own.at >= at && Some(own.block) == block);
    let Some(first) = here.map(|own| own.at).min() else {
        // Nothing but what the next blocks get from it.
        let block = block.and_then(|own| brief.words.read.blocks.get(&own).cloned());
        let Some(block) = block else { return Err(format!("{at:#x}: not reached from the start")) };
        let mut found = Vec::new();
        for way in ways(&block.end) {
            for (_, name, value) in brief.words.uses.handed_on(&brief.words.read, block.start, way)
            {
                let name = format!("handed on as {}", brief.words.name(name, 'v'));
                let is_float = brief.words.read.lifter.pool.is_float(value);
                let kind = if is_float { Kind::Float } else { Kind::Long };
                found.push(Line { at, block: block.start, name, to: None, value, kind });
            }
        }
        found.dedup_by(|one, two| one.name == two.name);
        if !found.is_empty() {
            return Ok(found.into_iter().take(MOST).collect());
        }
        return Err(format!(
            "{at:#x}: nothing is worked out from there to the end of its block; `short` has the lines"
        ));
    };
    Ok(lines.into_iter().filter(|own| own.at == first).take(MOST).collect())
}

impl Whole<'_, '_> {
    /// The formulas of one line, then once for all of them what they are made of.
    fn write(&mut self, lines: &[Line], told: &mut String) {
        let Some(first) = lines.first() else { return };
        let conditions = self.conditions(first.block);
        let mut roots = Vec::new();
        self.brief.words.numbers.clear();
        for line in lines {
            let mut value = self.put_in(line.value);
            if line.kind == Kind::Float {
                value = self.one(One::Lane(0), value); // the same whether one float or four were moved
            }
            let name = match line.to {
                Some((to, kind)) => {
                    let to = self.put_in(to);
                    roots.push(to);
                    self.brief.words.at_place(to, kind)
                }
                None => line.name.clone(),
            };
            let _ = write!(told, "{:#x}  {name} = ", line.at);
            self.formula(value, line.kind, told);
            roots.push(value);
        }
        // What a loop changes, and what comes by ways that do not tell which.
        let kind = first.kind;
        let mut seen = BTreeSet::new();
        loop {
            let next = self.parts(&roots).into_keys().find(|own| {
                (self.rounds.contains_key(own) || self.ways.contains_key(own))
                    && !seen.contains(own)
            });
            let Some(id) = next else { break };
            seen.insert(id);
            let name = self.brief.words.name(id, 'v');
            let mut each = Vec::new();
            if let Some([begins, rounds]) = self.rounds.get(&id).cloned() {
                let _ = writeln!(told, "  {name}: a loop changes it, so it has no one formula");
                each.extend(begins.into_iter().map(|own| ("begins with".to_string(), own)));
                each.extend(rounds.into_iter().map(|own| ("each round".to_string(), own)));
            } else if let Some(all) = self.ways.get(&id).cloned() {
                let _ = writeln!(told, "  {name}: by the way one came, NOT PUT IN");
                each.extend(all.into_iter().map(|(at, own)| (format!("from {at:#x}"), own)));
            }
            for (what, own) in each {
                let mut one = String::new();
                self.formula(own, kind, &mut one);
                if one.len() > LONG {
                    let cut: String = one.chars().take(LONG / 4).collect();
                    let cut = cut.lines().next().unwrap_or_default();
                    let _ = writeln!(
                        told,
                        "    {what}: {cut} ... (long: `whole {:#x}:{name}`)",
                        first.at
                    );
                    continue;
                }
                let _ = write!(told, "    {what}: {one}");
                roots.push(own);
            }
        }
        if !conditions.is_empty() {
            let _ = writeln!(told, "  only when:");
        }
        for (at, when) in conditions {
            let _ = write!(told, "    at {at:#x}: ");
            self.formula(when, Kind::Long, told);
            roots.push(when);
        }
        let _ = writeln!(told, "  where:");
        let (mut leaves, mut unsure, mut between) =
            (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        let parts = self.parts(&roots);
        let addresses: BTreeSet<Id> = parts
            .keys()
            .filter_map(|own| if let Node::Load(at, _) = self.node(*own) { Some(at) } else { None })
            .collect();
        for id in parts.into_keys() {
            if matches!(self.node(id), Node::Stack(_)) && addresses.contains(&id) {
                continue; // what stands there is told
            }
            let Some(own) = self.leaf(id) else { continue };
            let places = self.reads.get(&id).filter(|own| own.len() > 1);
            let by = self.brief.words.read.lifter.read_by.get(&id).copied().flatten();
            if let (Some(places), None) = (places, by) {
                unsure.insert(own.split("  ").next().unwrap_or_default().to_string());
                between.extend(places.iter().flatten().map(|own| format!("{own:#x}")));
            }
            leaves.insert(own);
        }
        for own in leaves {
            let _ = writeln!(told, "    {own}");
        }
        for (at, own) in &self.brief.words.numbers {
            let _ = writeln!(told, "    {own}  a number of the exe, at {at:#x}");
        }
        if !unsure.is_empty() {
            let [unsure, between] =
                [unsure, between].map(|own| own.into_iter().collect::<Vec<_>>().join(", "));
            let _ = writeln!(
                told,
                "  NOT SURE: read at several places, and something is called or written between them \
                 ({between}); they stand here as the same: {unsure}"
            );
        }
    }

    /// The formula in one line; a large one with names for the terms that it has several times.
    fn formula(&mut self, value: Id, kind: Kind, told: &mut String) {
        let known = &mut HashMap::new();
        for (id, many) in self.parts(&[value]) {
            let is_term = !matches!(self.node(id), Node::Number(_) | Node::Load(..));
            let again = self.size(id, known).saturating_mul(many as u32 - 1);
            if is_term && id != value && again >= TWICE {
                self.brief.words.uses.repeated.insert(id);
            }
        }
        let own = self.brief.words.told(value, kind).0;
        let _ = writeln!(told, "{own}");
        for line in std::mem::take(&mut self.brief.words.before) {
            let _ = writeln!(told, "      with {line}");
        }
    }
}

/// Names for what is exactly that: `clamp`, `lerp`, `length`.
pub fn meant(
    pool: &Pool,
    id: Id,
    number: impl Fn(Id) -> Option<f32>,
) -> Option<(&'static str, Kind, Vec<Id>)> {
    match pool.node(id) {
        // Whole numbers with a sign: `a < b ? a : b`, and `a <= 0 ? 1 : a`, which is the same as `a < 1 ? 1 : a`.
        Node::Choice(when, one, two) => {
            let Node::Is(how, size @ (4 | 8), a, b) = pool.node(when) else { return None };
            let signed = |own: Id| {
                let own = pool.is_number(own)?;
                Some(if size == 4 { i64::from(own as u32 as i32) } else { own as i64 })
            };
            let next = |own: Id, limit: Id, more: i64| {
                own == limit || signed(own).zip(signed(limit)).is_some_and(|(x, y)| x == y + more)
            };
            let name = match how {
                How::Less | How::AtMost if one == a && two == b => "min",
                How::More | How::AtLeast if one == a && two == b => "max",
                How::Less if two == a && one == b => "max",
                How::AtMost if two == a && next(one, b, 1) => "max",
                How::More if two == a && one == b => "min",
                How::AtLeast if two == a && next(one, b, -1) => "min",
                _ => return None,
            };
            Some((name, Kind::whole(size), vec![one, two]))
        }
        // The lowest of (the highest of x and lo) and hi.
        Node::Two(Two::Least(Form::Single), one, two) => {
            let (inner, high) = match pool.node(one) {
                Node::Two(Two::Most(Form::Single), ..) => (one, two),
                _ => (two, one),
            };
            let Node::Two(Two::Most(Form::Single), a, b) = pool.node(inner) else { return None };
            let (own, low) = if number(b).is_some() { (a, b) } else { (b, a) };
            // Only with two numbers is it sure that the lower one is the lower.
            (number(low)? <= number(high)?).then(|| ("clamp", Kind::Float, vec![own, low, high]))
        }
        // `(1 - t) * a + t * b`: as a shader's `mix`, which rounds another way than `lerp`.
        Node::Two(Two::Plus(Form::Single), one, two)
            if mixed(pool, one, two, &number).is_some() =>
        {
            Some(("mix", Kind::Float, mixed(pool, one, two, &number)?))
        }
        Node::Two(Two::Plus(Form::Single), one, two) => {
            [(one, two), (two, one)].into_iter().find_map(|(from, way)| {
                let Node::Two(Two::By(Form::Single), a, b) = pool.node(way) else { return None };
                [(a, b), (b, a)].into_iter().find_map(|(far, share)| match pool.node(far) {
                    Node::Two(Two::Less(Form::Single), to, own) if own == from => {
                        Some(("lerp", Kind::Float, vec![from, to, share]))
                    }
                    _ => None,
                })
            })
        }
        Node::One(One::Root(Form::Single), sum) => {
            let (mut next, mut all) = (vec![sum], Vec::new());
            while let Some(own) = next.pop() {
                match pool.node(own) {
                    Node::Two(Two::Plus(Form::Single), one, two) => next.extend([two, one]),
                    Node::Two(Two::By(Form::Single), one, two) if one == two => all.push(one),
                    _ => return None,
                }
            }
            (all.len() > 1).then_some(("length", Kind::Float, all))
        }
        _ => None,
    }
}

fn mixed(pool: &Pool, one: Id, two: Id, number: &impl Fn(Id) -> Option<f32>) -> Option<Vec<Id>> {
    let by = |own: Id| match pool.node(own) {
        Node::Two(Two::By(Form::Single), a, b) => Some([(a, b), (b, a)]),
        _ => None,
    };
    for (rest, other) in [(one, two), (two, one)] {
        for (less, from) in by(rest)? {
            let Node::Two(Two::Less(Form::Single), whole, share) = pool.node(less) else {
                continue;
            };
            if number(whole) != Some(1.0) {
                continue;
            }
            if let Some((_, to)) = by(other)?.into_iter().find(|own| own.0 == share) {
                return Some(vec![from, to, share]);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(code: &[u8], at: u64) -> String {
        let exe = Exe::of_code(code);
        told(&exe, &format!("{:#x}", 0x1_4000_1000 + at)).unwrap()
    }

    /// `x = xmm1 > xmm0 ? xmm1 : xmm0` by a jump, then times two: the line behind it has both ways.
    #[test]
    fn two_ways_become_one_formula() {
        let code = [
            0x0F, 0x2F, 0xC8, // comiss xmm1, xmm0
            0x76, 0x03, // jbe +3
            0x0F, 0x28, 0xC1, // movaps xmm0, xmm1
            0xF3, 0x0F, 0x58, 0xC0, // addss xmm0, xmm0
            0xF3, 0x0F, 0x11, 0x01, // movss [rcx], xmm0
            0xC3,
        ];
        let own = said(&code, 12);
        assert!(own.contains("?") && own.contains("farg1") && own.contains("farg2"), "{own}");
        assert!(!own.contains("NOT PUT IN") && !own.contains("v1"), "{own}");
    }

    /// A loop that adds: its sum is named and not guessed.
    #[test]
    fn what_a_loop_changes_is_told_as_that() {
        let code = [
            0x33, 0xC0, // xor eax, eax
            0x03, 0xC1, // add eax, ecx
            0xFF, 0xC9, // dec ecx
            0x75, 0xFA, // jne -6
            0x89, 0x02, // mov [rdx], eax
            0xC3,
        ];
        let own = said(&code, 8);
        assert!(own.contains("a loop changes it") && own.contains("begins with"), "{own}");
    }

    /// A curve of a 117 projectile as we wrote it from its formula, for the numbers that the game's own code is asked with.
    fn height(x: f32, angle: f32, far: f32, up: f32) -> f32 {
        let tan = angle.tan();
        (-0.0005_f32).min((up - tan * far) / (far * far)) * x * x + tan * x
    }

    /// The formulas that the tool must give whole, of both games. ANNO_TOOLS: the folder with both exes.
    #[test]
    #[ignore = "needs the exes: ANNO_TOOLS"]
    fn formulas_of_the_games() {
        let folder = std::path::PathBuf::from(std::env::var("ANNO_TOOLS").unwrap());
        crate::math::given(&[
            (0x1_4499_a608, "atan2"),
            (0x1_44b9_bb0c, "fmod"),
            (0x1_44c0_b370, "sqrt"),
            (0x1_44c0_af48, "floor"),
            (0x1_432b_3cd0, "tan"),
        ]);
        let (mut ran, mut not, mut wrong) = (0, 0, Vec::new());
        let all = include_str!("whole_formulas.tsv");
        for game in ["1800", "117"] {
            let wanted = all.lines().filter_map(|own| {
                let own: Vec<&str> = own.split('\t').collect();
                (own[0] == game).then(|| (own[1], own[2]))
            });
            let Ok(exe) = Exe::open(&folder.join(format!("Anno{game}.exe"))) else {
                not += wanted.count();
                continue;
            };
            for (asked, formula) in wanted {
                let own = told(&exe, asked).unwrap();
                println!("WHOLE\t{game}\t{asked}\t{}", own.lines().next().unwrap_or_default());
                if !own.contains(formula) {
                    wrong.push(format!("{asked}: wanted {formula} in\n{own}"));
                }
                ran += 1;
            }
        }
        println!(
            "WHOLE: {ran} formulas as they should be, {not} not asked as their exe is not there"
        );
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// The game's own code gives what the whole formula gives.
    #[test]
    #[ignore = "needs the exes: ANNO_TOOLS"]
    fn a_formula_gives_what_the_game_gives() {
        let path =
            std::path::PathBuf::from(std::env::var("ANNO_TOOLS").unwrap()).join("Anno117.exe");
        let exe = Exe::open(&path).unwrap();
        let given = ["xmm0=0..40/4", "xmm1=0.6", "xmm2=40", "xmm3=3"].map(String::from);
        let own = crate::called::told(&exe, &path, 0x1_4328_70c0, &given).unwrap();
        let mut many = 0;
        for line in own.lines() {
            let mut words = line.split_whitespace();
            let x: f32 = words.next().unwrap().parse().unwrap();
            let theirs: f32 = words.nth(1).unwrap().trim_end_matches(',').parse().unwrap();
            let ours = height(x, 0.6, 40.0, 3.0);
            assert!(
                (ours - theirs).abs() <= 1e-4 * ours.abs().max(1.0),
                "{x}: {ours} and {theirs}"
            );
            many += 1;
        }
        assert_eq!(many, 11, "{own}");
    }

    /// The condition on the way, turned where the line is on the way that does not jump.
    #[test]
    fn a_line_says_when_it_is_reached() {
        let code = [
            0x85, 0xC9, // test ecx, ecx
            0x74, 0x03, // je +3
            0x89, 0x0A, // mov [rdx], ecx
            0x90, 0xC3,
        ];
        let own = said(&code, 4);
        assert!(own.contains("only when:") && own.contains("!= 0"), "{own}");
    }
}
