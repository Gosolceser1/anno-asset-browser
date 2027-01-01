//! What an update of a game changed in its exe: each function of the old one beside its own in the new one.
//!
//! First those whose instructions are the same when everything is left out that moves with an update (calls, jumps, places
//! in the data, `sign.rs`), and that take the same texts and constants. Of several equal ones each goes to the one in the same place in the row. What is left over is laid beside
//! each other by what it works with and by its place (`twins.rs`, `matching.rs`); of these the short form is compared line by
//! line. A number that is typed in the code and became another one is said first. Nobody is left out: who has no partner
//! is told as such, with why.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;
use std::thread;

use crate::brief;
use crate::classes;
use crate::exe::Exe;
use crate::flow;
use crate::matching::{self, Matching};
use crate::notes::{self, Notes};
use crate::sign;
use crate::twins::{Common, Index, Pair};

const HEAD: &str =
    "state\told\tnew\tname\tnumbers that changed\ttexts\tlines gone\tlines new\twhat changed";
const MOST: usize = 4_000_000; // comparisons for one function; above it the whole middle counts as changed
const TEXTS: usize = 8; // of a function that are told
const LINES: usize = 40; // of what changed in a function that are shown

/// What became of a function.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum State {
    Changed,
    /// Other instructions, but its short form says the same and no number in them is another.
    Built,
    /// The same instructions, and one of its calls goes to another function.
    Calls,
    OnlyOld,
    OnlyNew,
    /// There are likely partners, and none is sure; or several that are equal.
    Undecided,
}

impl State {
    fn said(self) -> &'static str {
        match self {
            Self::Changed => "changed",
            Self::Built => "built differently, says the same",
            Self::Calls => "the same, calls another function",
            Self::OnlyOld => "only in the old",
            Self::OnlyNew => "only in the new",
            Self::Undecided => "not decided",
        }
    }
}

/// Who is who, by the numbers of the functions in both.
#[derive(Default)]
struct Paired {
    same: Vec<(usize, usize)>,
    changed: Vec<(usize, usize)>,
    /// Which of the two exes, the function, and why it has no partner.
    alone: Vec<(usize, usize, State, String)>,
}

/// The instructions of a function without what an update moves.
fn masked(exe: &Exe, start: u64) -> Vec<u8> {
    let mut all = Vec::new();
    for (at, code) in flow::instructions(exe, start) {
        let bytes = exe.offset(at).and_then(|at| exe.data.get(at..at + code.length));
        let Some(bytes) = bytes else { break };
        let from = all.len();
        all.extend_from_slice(bytes);
        if let Some(open) = sign::open(bytes, &code) {
            all[from + open..from + open + 4].fill(0);
        }
    }
    all
}

/// Two exes while their functions are being paired, by the numbers of the functions.
struct Pairing {
    /// The functions of each by their address: an update keeps most of them in their order.
    order: [Vec<usize>; 2],
    /// Where each stands in that order.
    at: [Vec<usize>; 2],
    /// Functions with the same number have the same instructions and work with the same.
    kind: [Vec<usize>; 2],
    there: [Vec<Option<usize>>; 2],
}

impl Pairing {
    fn of(exes: [&Exe; 2], indexes: [&Index; 2]) -> Self {
        let mut numbers: HashMap<(Vec<u8>, Vec<u64>), usize> = HashMap::new();
        let sides = [0, 1].map(|side| {
            let index = indexes[side];
            let keys = matching::all(index.count(), |at| {
                (masked(exes[side], index.start(at)), index.marks(at).to_vec())
            });
            let mut number = |key| {
                let next = numbers.len();
                *numbers.entry(key).or_insert(next)
            };
            let kind: Vec<usize> = keys.into_iter().map(&mut number).collect();
            let mut order: Vec<usize> = (0..index.count()).collect();
            order.sort_by_key(|at| index.start(*at));
            let mut at = vec![0; order.len()];
            order.iter().enumerate().for_each(|(place, own)| at[*own] = place);
            (order, at, kind)
        });
        let there = [0, 1].map(|side| vec![None; indexes[side].count()]);
        let [(one, one_at, one_kind), (two, two_at, two_kind)] = sides;
        Self { order: [one, two], at: [one_at, two_at], kind: [one_kind, two_kind], there }
    }

    fn pairs(&mut self, old: usize, new: usize) {
        (self.there[0][old], self.there[1][new]) = (Some(new), Some(old));
    }

    /// The function that stands in the new exe beside the partner of the one before (or behind) that *place* in the old
    /// one, where it is free.
    fn beside(&self, place: usize, is_before: bool) -> Option<usize> {
        let step = |at: usize, back: bool| if back { at.checked_sub(1) } else { Some(at + 1) };
        let near = self.there[0][*self.order[0].get(step(place, is_before)?)?]?;
        let own = *self.order[1].get(step(self.at[1][near], !is_before)?)?;
        self.there[1][own].is_none().then_some(own)
    }

    /// Those that are still alone, kind by kind.
    fn alone(&self) -> Vec<[Vec<usize>; 2]> {
        let mut by: BTreeMap<usize, [Vec<usize>; 2]> = BTreeMap::new();
        for side in 0..2 {
            for at in self.order[side].iter().filter(|at| self.there[side][**at].is_none()) {
                by.entry(self.kind[side][*at]).or_default()[side].push(*at);
            }
        }
        by.into_values().collect()
    }

    /// Equal ones: first those that are the only ones of their kind, then from these to their neighbours, then those of
    /// which as many are left here as there.
    fn equal(&mut self) {
        for own in self.alone() {
            if let [[old], [new]] = [&own[0][..], &own[1][..]] {
                self.pairs(*old, *new);
            }
        }
        loop {
            let mut found = 0;
            for is_before in [true, false] {
                let count = self.order[0].len();
                for step in 0..count {
                    let place = if is_before { step } else { count - 1 - step };
                    let old = self.order[0][place];
                    if self.there[0][old].is_some() {
                        continue;
                    }
                    let new = self.beside(place, is_before);
                    if let Some(new) = new.filter(|own| self.kind[1][*own] == self.kind[0][old]) {
                        self.pairs(old, new);
                        found += 1;
                    }
                }
            }
            if found == 0 {
                break;
            }
        }
        for [old, new] in self.alone() {
            if old.len() == new.len() {
                old.into_iter().zip(new).for_each(|(old, new)| self.pairs(old, new));
            }
        }
    }
}

fn paired(exes: [&Exe; 2], indexes: [&Index; 2]) -> Paired {
    let mut own = Pairing::of(exes, indexes);
    own.equal();
    let pairs = |own: &Pairing| -> Vec<(usize, usize)> {
        own.there[0].iter().enumerate().filter_map(|(at, there)| Some((at, (*there)?))).collect()
    };
    let mut found = Paired { same: pairs(&own), ..Paired::default() };
    if own.alone().is_empty() {
        return found;
    }
    let common = Common::of(indexes[0], indexes[1]);
    let pair = Pair { ours: indexes[0], theirs: indexes[1], common: &common, side: 0 };
    let back = pair.back();
    let tables = [classes::all(exes[0]), classes::all(exes[1])];
    let matching = Matching::of(&pair, [&tables[0], &tables[1]]);
    for at in 0..indexes[0].count() {
        if own.there[0][at].is_none()
            && let Some((there, _)) = matching.there[at]
            && own.there[1][there].is_none()
        {
            own.pairs(at, there);
        }
    }
    // One that stands alone between two whose partners also have one between them.
    for place in 0..own.order[0].len() {
        let at = own.order[0][place];
        if own.there[0][at].is_none()
            && let (Some(one), Some(other)) = (own.beside(place, true), own.beside(place, false))
            && one == other
        {
            own.pairs(at, one);
        }
    }
    let same: HashSet<usize> = found.same.iter().map(|own| own.0).collect();
    found.changed = pairs(&own).into_iter().filter(|own| !same.contains(&own.0)).collect();
    for kind in own.alone() {
        let many = [&kind[0], &kind[1]].map(Vec::len);
        for (side, at) in (0..2).flat_map(|side| kind[side].iter().map(move |at| (side, *at))) {
            if many[1 - side] > 0 {
                let why =
                    format!("{} equal ones are left in the old, {} in the new", many[0], many[1]);
                found.alone.push((side, at, State::Undecided, why));
                continue;
            }
            let likely = [&pair, &back][side].twins(at).into_iter().map(|own| own.0);
            let likely: Vec<String> = likely
                .filter(|there| own.there[1 - side][*there].is_none())
                .take(3)
                .map(|there| format!("{:#x}", indexes[1 - side].start(there)))
                .collect();
            let (state, why) = match (likely.is_empty(), side) {
                (true, 0) => (State::OnlyOld, String::new()),
                (true, _) => (State::OnlyNew, String::new()),
                _ => (State::Undecided, format!("perhaps {}", likely.join(" or "))),
            };
            found.alone.push((side, at, state, why));
        }
    }
    found
}

/// A line of the short form in a shape that two builds share.
struct Shape {
    /// With its numbers, the names of values only by their kind, functions by their place in the new exe.
    own: String,
    /// The same without numbers.
    bare: String,
    numbers: Vec<String>,
}

impl Shape {
    /// *there*: what stands for an address. None: it only moved.
    fn of(line: &str, there: impl Fn(u64) -> Option<u64>) -> Self {
        let mut shape = Self { own: String::new(), bare: String::new(), numbers: Vec::new() };
        let mut rest = line.trim();
        // The place of the line itself.
        if let Some((first, behind)) = rest.split_once([' ', ':'])
            && address(first).is_some()
        {
            rest = behind.trim_start();
        }
        while !rest.is_empty() {
            let is_word = |own: char| own.is_alphanumeric() || own == '_' || own == '.';
            let end = rest.find(|own| !is_word(own)).unwrap_or(rest.len());
            if end == 0 {
                let own = rest.chars().next().map_or(1, char::len_utf8);
                shape.adds(&rest[..own]);
                rest = &rest[own..];
                continue;
            }
            let word = &rest[..end];
            rest = &rest[end..];
            if let Some(own) = address(word) {
                shape.adds(&there(own).map_or("~".into(), |own| format!("{own:#x}")));
            } else if word.starts_with(|own: char| own.is_ascii_digit()) {
                shape.own.push_str(word);
                shape.bare.push('#');
                shape.numbers.push(word.to_owned());
            } else if is_value(word) {
                shape.adds(&word[..1]);
            } else {
                shape.adds(word);
            }
        }
        shape
    }

    fn adds(&mut self, text: &str) {
        self.own.push_str(text);
        self.bare.push_str(text);
    }
}

/// An address of an exe of the games.
fn address(word: &str) -> Option<u64> {
    let digits = word.strip_prefix("0x")?;
    let own = (digits.len() == notes::DIGITS).then(|| u64::from_str_radix(digits, 16).ok())?;
    own.filter(|_| digits.starts_with('1'))
}

/// A value that the short form numbers as it comes: `t12`, `v3`, `r1`, `f4`.
fn is_value(word: &str) -> bool {
    let digits = word.strip_prefix(['t', 'v', 'r', 'f']).unwrap_or_default();
    !digits.is_empty() && digits.bytes().all(|own| own.is_ascii_digit())
}

/// Which lines are in both, in order: the numbers of the lines here and there.
fn kept(old: &[String], new: &[String]) -> Vec<(usize, usize)> {
    let begin = old.iter().zip(new).take_while(|own| own.0 == own.1).count();
    let (one, two) = (&old[begin..], &new[begin..]);
    let end = one.iter().rev().zip(two.iter().rev()).take_while(|own| own.0 == own.1).count();
    let (one, two) = (&one[..one.len() - end], &two[..two.len() - end]);
    let mut found: Vec<_> = (0..begin).map(|at| (at, at)).collect();
    if one.len() * two.len() <= MOST {
        let wide = two.len() + 1;
        // The longest row of equal lines from there on.
        let mut long = vec![0_u32; (one.len() + 1) * wide];
        for at in (0..one.len()).rev() {
            for there in (0..two.len()).rev() {
                long[at * wide + there] = if one[at] == two[there] {
                    long[(at + 1) * wide + there + 1] + 1
                } else {
                    long[(at + 1) * wide + there].max(long[at * wide + there + 1])
                };
            }
        }
        let (mut at, mut there) = (0, 0);
        while at < one.len() && there < two.len() {
            if one[at] == two[there] {
                found.push((begin + at, begin + there));
                (at, there) = (at + 1, there + 1);
            } else if long[(at + 1) * wide + there] >= long[at * wide + there + 1] {
                at += 1;
            } else {
                there += 1;
            }
        }
    }
    found.extend((0..end).rev().map(|own| (old.len() - 1 - own, new.len() - 1 - own)));
    found
}

/// What is different between two functions.
#[derive(Default)]
struct Differs {
    /// `25 -> 26`
    numbers: Vec<String>,
    gone: usize,
    new: usize,
    lines: Vec<String>,
}

/// Compares the short forms. *there*: where a function of the old exe is in the new one, *known*: those of the new one
/// that have one in the old.
fn compared(old: &str, new: &str, there: &HashMap<u64, u64>, known: &HashSet<u64>) -> Differs {
    let (old, new): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    let before: Vec<Shape> =
        old.iter().map(|own| Shape::of(own, |own| there.get(&own).copied())).collect();
    let after: Vec<Shape> =
        new.iter().map(|own| Shape::of(own, |own| known.contains(&own).then_some(own))).collect();
    let words = |all: &[Shape]| all.iter().map(|own| own.own.clone()).collect::<Vec<_>>();
    let mut kept = kept(&words(&before), &words(&after));
    kept.push((old.len(), new.len()));
    let (mut from, mut begin) = (0, 0);
    let mut found = Differs::default();
    for (at, other) in kept {
        let mut free: Vec<usize> = (begin..other).collect();
        for gone in from..at {
            found.lines.push(format!("- {}", old[gone].trim_end()));
            let own = &before[gone];
            let Some(like) = free.iter().position(|own_| after[*own_].bare == own.bare) else {
                continue;
            };
            let like = &after[free.remove(like)];
            for (one, two) in own.numbers.iter().zip(&like.numbers).filter(|own| own.0 != own.1) {
                let told = format!("{one} -> {two}");
                if !found.numbers.contains(&told) {
                    found.numbers.push(told);
                }
            }
        }
        found.lines.extend(new[begin..other].iter().map(|own| format!("+ {}", own.trim_end())));
        found.gone += at - from;
        found.new += other - begin;
        (from, begin) = (at + 1, other + 1);
    }
    found
}

/// An instruction: what it is without what moves, its number if it has one of its own, and its bytes.
struct Step {
    at: u64,
    own: String,
    number: Option<i64>,
}

fn steps(exe: &Exe, start: u64) -> Vec<Step> {
    let one = |(at, code): (u64, crate::decode::Code)| {
        let bytes = exe.data.get(exe.offset(at)?..)?.get(..code.length)?;
        let is_jump = matches!(
            (code.map, code.opcode),
            (0, 0x70..=0x7F | 0xE0..=0xE3 | 0xE8 | 0xE9 | 0xEB) | (1, 0x80..=0x8F)
        );
        let mut own = bytes.to_vec();
        if is_jump {
            own = vec![code.map, code.opcode & if code.opcode == 0xEB { 0xFD } else { 0xFF }];
        } else if let Some(open) = sign::open(bytes, &code) {
            own[open..open + 4].fill(0);
        }
        let own = own.iter().map(|own| format!("{own:02x}")).collect::<Vec<_>>().join(" ");
        Some(Step { at, own, number: (!is_jump).then_some(code.value) })
    };
    flow::instructions(exe, start).into_iter().filter_map(one).collect()
}

/// The same by the instructions themselves, for what the short form leaves out, as how memory is given back.
fn by_steps(old: &[Step], new: &[Step]) -> Differs {
    let words = |all: &[Step]| all.iter().map(|own| own.own.clone()).collect::<Vec<_>>();
    let mut kept = kept(&words(old), &words(new));
    kept.push((old.len(), new.len()));
    let (mut from, mut begin) = (0, 0);
    let mut found = Differs::default();
    for (at, other) in kept {
        let (gone, more) = (&old[from..at], &new[begin..other]);
        // As many here as there, and each as long as its own: only numbers in them can be others.
        if gone.len() == more.len() {
            for (one, two) in gone.iter().zip(more).filter(|own| own.0.own.len() == own.1.own.len())
            {
                if let (Some(one), Some(two)) = (one.number, two.number)
                    && one != two
                {
                    found.numbers.push(format!("{one} -> {two}"));
                }
            }
        }
        found.lines.extend(gone.iter().map(|own| format!("- {:#x}  {}", own.at, own.own)));
        found.lines.extend(more.iter().map(|own| format!("+ {:#x}  {}", own.at, own.own)));
        found.gone += gone.len();
        found.new += more.len();
        (from, begin) = (at + 1, other + 1);
    }
    found
}

/// A function as it is told.
struct Row {
    state: State,
    old: Option<u64>,
    new: Option<u64>,
    name: String,
    texts: Vec<String>,
    differs: Differs,
    why: String,
}

impl Row {
    fn has(&self, wanted: &str) -> bool {
        let is_there = |own: Option<u64>| own.is_some_and(|own| format!("{own:#x}") == wanted);
        let all = self.texts.iter().chain(&self.differs.numbers).chain(&self.differs.lines);
        is_there(self.old)
            || is_there(self.new)
            || std::iter::once(&self.name).chain(all).any(|own| own.to_lowercase().contains(wanted))
    }

    fn places(&self) -> [String; 2] {
        [self.old, self.new].map(|own| own.map_or(String::new(), |own| format!("{own:#x}")))
    }
}

fn rows(exes: [&Exe; 2], notes: &Notes) -> (Vec<Row>, usize, [usize; 2]) {
    let [old, new] = exes;
    let (one, two) = thread::scope(|scope| {
        let one = scope.spawn(|| Index::of(old));
        let two = Index::of(new);
        (one.join().expect("an exe"), two)
    });
    let paired = paired(exes, [&one, &two]);
    let both = paired.same.iter().chain(&paired.changed);
    let there: HashMap<u64, u64> = both.map(|own| (one.start(own.0), two.start(own.1))).collect();
    let known: HashSet<u64> = there.values().copied().collect();
    let name = |own: Option<u64>, later: Option<u64>| {
        let noted = own.and_then(|own| notes.of(own)).map(str::to_owned);
        let old = || notes::names_itself(old, own?);
        let new = || notes::names_itself(new, later?);
        noted.or_else(old).or_else(new).unwrap_or_default().replace(['\t', '\n'], " ")
    };
    let changed = matching::all(paired.changed.len(), |at| {
        let (at, other) = paired.changed[at];
        let (from, to) = (one.start(at), two.start(other));
        let mut differs =
            compared(&brief::lines(old, from), &brief::lines(new, to), &there, &known);
        let is_said = !differs.lines.is_empty();
        if !is_said {
            differs = by_steps(&steps(old, from), &steps(new, to));
        }
        Row {
            state: if is_said || !differs.numbers.is_empty() {
                State::Changed
            } else {
                State::Built
            },
            old: Some(from),
            new: Some(to),
            name: name(Some(from), Some(to)),
            texts: two.told(other),
            differs,
            why: String::new(),
        }
    });
    let partner: HashMap<usize, usize> =
        paired.same.iter().chain(&paired.changed).copied().collect();
    let calls = paired.same.iter().filter_map(|&(at, other)| {
        let (before, after) = (one.in_order(at), two.in_order(other));
        let all: Vec<String> = before
            .iter()
            .zip(&after)
            .filter(|own| partner.get(own.0) != Some(own.1))
            .map(|own| format!("{:#x} -> {:#x}", one.start(*own.0), two.start(*own.1)))
            .collect();
        let (from, to) = (Some(one.start(at)), Some(two.start(other)));
        (!all.is_empty()).then(|| Row {
            state: State::Calls,
            old: from,
            new: to,
            name: name(from, to),
            texts: one.told(at),
            differs: Differs::default(),
            why: format!("calls {}", all.join(", ")),
        })
    });
    let calls: Vec<Row> = calls.collect();
    let same = paired.same.len() - calls.len();
    let alone = paired.alone.iter().map(|(side, at, state, why)| {
        let index = [&one, &two][*side];
        let place = Some(index.start(*at));
        let (from, to) = if *side == 0 { (place, None) } else { (None, place) };
        let (name, texts) = (name(from, to), index.told(*at));
        let (state, why) = (*state, why.clone());
        Row { state, old: from, new: to, name, texts, differs: Differs::default(), why }
    });
    let mut all: Vec<Row> = changed.into_iter().chain(calls).chain(alone).collect();
    all.sort_by_key(|own| (own.state, own.differs.numbers.is_empty(), own.old, own.new));
    (all, same, [one.count(), two.count()])
}

/// The functions that the update changed. *wanted*: only those with one of these words or addresses. *table*: where all
/// of them go as a table.
pub fn told(
    exes: [&Exe; 2],
    notes: &Notes,
    wanted: &[String],
    table: Option<&Path>,
    limit: usize,
) -> Result<String, String> {
    let (rows, same, [old, new]) = rows(exes, notes);
    let mut sums: BTreeMap<State, usize> = BTreeMap::new();
    rows.iter().for_each(|own| *sums.entry(own.state).or_default() += 1);
    let mut told = format!("{old} functions in the old exe, {new} in the new\n{same}  the same\n");
    for (state, many) in sums {
        let _ = writeln!(told, "{many}  {}", state.said());
    }
    if let Some(to) = table {
        let mut text = format!("{HEAD}\n");
        for own in &rows {
            let [old, new] = own.places();
            let what =
                if own.why.is_empty() { own.differs.lines.join("\\n") } else { own.why.clone() };
            let _ = writeln!(
                text,
                "{}\t{old}\t{new}\t{}\t{}\t{}\t{}\t{}\t{}",
                own.state.said(),
                own.name,
                own.differs.numbers.join("; "),
                own.texts.join(" ").replace(['\t', '\n'], " "),
                own.differs.gone,
                own.differs.new,
                what.replace(['\t', '\n'], " ")
            );
        }
        std::fs::write(to, text).map_err(|why| format!("{}: {why}", to.display()))?;
    }
    let small: Vec<String> = wanted.iter().map(|own| own.to_lowercase()).collect();
    // Without a word only what changed is listed: the others are in the table.
    let is_shown = |own: &&Row| match small.is_empty() {
        true => own.state == State::Changed,
        false => small.iter().any(|small| own.has(small)),
    };
    let shown: Vec<&Row> = rows.iter().filter(is_shown).collect();
    for own in shown.iter().take(limit) {
        let [old, new] = own.places();
        let _ = writeln!(told, "\n{}: {old} {new}  {}", own.state.said(), own.name);
        for (what, all) in [("numbers", own.differs.numbers.join("; ")), ("why", own.why.clone())] {
            if !all.is_empty() {
                let _ = writeln!(told, "  {what}: {all}");
            }
        }
        if !own.texts.is_empty() {
            let _ = writeln!(
                told,
                "  works with: {}",
                own.texts[..own.texts.len().min(TEXTS)].join(", ")
            );
        }
        own.differs.lines.iter().take(LINES).for_each(|own| told += &format!("  {own}\n"));
        if own.differs.lines.len() > LINES {
            let _ = writeln!(told, "  and {} lines more (--out)", own.differs.lines.len() - LINES);
        }
    }
    if shown.len() > limit {
        let _ = writeln!(told, "\n{} more not shown (--limit, --out)", shown.len() - limit);
    }
    Ok(told)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_only_moved_is_no_change() {
        let old = "0x140001000  t1 = f[arg1 + 0x10] * 2\n0x140001008  0x140005000(t1, 25)\n\
                   0x140001010  if t1 > 3 goto 0x140001000\n0x140001020  return t1\n";
        let new = "0x140001100  t4 = f[arg1 + 0x10] * 2\n0x140001108  0x140005100(t4, 26)\n\
                   0x140001110  if t4 > 3 goto 0x140001100\n0x140001118  i[arg1] = 1\n0x140001120  return t4\n";
        let there = HashMap::from([(0x1_4000_5000, 0x1_4000_5100)]);
        let own = compared(old, new, &there, &HashSet::from([0x1_4000_5100]));
        assert_eq!(own.numbers, ["25 -> 26"]);
        assert_eq!((own.gone, own.new), (1, 2));
        assert_eq!(own.lines[2], "+ 0x140001118  i[arg1] = 1");
        // Another function is called: that is a change.
        let own = compared(old, old, &there, &HashSet::new());
        assert_eq!((own.gone, own.new), (1, 1));
    }

    #[test]
    fn equal_lines_are_found_in_order() {
        let all = |own: &str| own.chars().map(String::from).collect::<Vec<_>>();
        assert_eq!(kept(&all("abcd"), &all("abcd")).len(), 4);
        assert_eq!(kept(&all("abxcd"), &all("abcyd")), [(0, 0), (1, 1), (3, 2), (4, 4)]);
        assert!(kept(&all(""), &all("ab")).is_empty());
    }

    /// An exe with one typed number changed: that function is told, and nothing else.
    #[test]
    #[ignore = "reads the exe of ANNO_EXE"]
    fn one_changed_number_is_found() {
        let path = std::env::var("ANNO_EXE").unwrap();
        let old = Exe::open(Path::new(&path)).unwrap();
        // The first comparison with a small number of its own in a function that is long enough to be told apart.
        let (start, at) = old
            .starts()
            .into_iter()
            .filter_map(|start| {
                let all = flow::instructions(&old, start);
                let is_one = |own: &&(u64, crate::decode::Code)| {
                    own.1.map == 0 && own.1.opcode == 0x83 && own.1.reg == 7 && own.1.value > 20
                };
                let own = all.iter().find(is_one).filter(|_| all.len() > 100)?;
                Some((start, old.offset(own.0)? + own.1.length - 1))
            })
            .next()
            .unwrap();
        let mut data = old.data.to_vec();
        data[at] += 1;
        let new = Exe::parse(data).unwrap();
        let begun = std::time::Instant::now();
        let (rows, same, [count, _]) = rows([&old, &new], &Notes::default());
        println!("{count} functions, {same} the same, {:?}", begun.elapsed());
        for own in &rows {
            println!(
                "{:?} {:x?} {:x?} {:?} {}",
                own.state, own.old, own.new, own.differs.numbers, own.why
            );
        }
        assert_eq!((rows.len(), rows[0].old, rows[0].state), (1, Some(start), State::Changed));
        assert!(!rows[0].differs.numbers.is_empty());
    }
}
