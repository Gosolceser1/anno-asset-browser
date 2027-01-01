//! Which function of one exe is which one of another, from the sure ones outwards.
//!
//! Sure are those that work with the same rare things. From there it goes on over what is in the same place: the
//! functions that two twins call one after the other, those in the same slot of a table of functions, the only caller
//! that is left. In each round a pair counts when both sides choose each other and nothing else is as near.
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use crate::classes::Table;
use crate::twins::{Index, Pair};

const ROUNDS: usize = 12;
const SURE: f64 = 2.5; // so much rare work two functions have to share to begin with
const ALIKE: f64 = 0.45; // and this part of all that either of them does
const LEAD: f64 = 1.5; // so many times the points of the next one
const LEAST: f64 = 0.9; // points of a pair that is found over its place
const RUN: usize = 12; // calls between two known ones that are laid beside each other
const FEW: usize = 6; // callers that are looked at
const SIZES: f64 = 4.0; // one may be so many times as long as the other
const RARE: usize = 24; // a mark that more functions have does not lead to a twin
const PART: usize = 256; // functions that one core takes at once
const COMMON: usize = 200; // tables that a function may stand in and still say something of one

/// How a twin was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// By what both work with.
    Marks,
    /// By its place, in that round.
    Place(usize),
}

pub struct Matching {
    /// By the number of our function: the one there.
    pub there: Vec<Option<(usize, Way)>>,
    back: Vec<Option<usize>>,
}

type Votes = HashMap<(usize, usize), f64>;

/// Do *each* for the numbers up to *count*, on all cores.
pub fn all<T: Send>(count: usize, each: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let cores = thread::available_parallelism().map_or(1, |cores| cores.get());
    let (each, next) = (&each, &AtomicUsize::new(0));
    // Some take long: small parts share them out better.
    let work = || {
        let mut own = Vec::new();
        loop {
            let from = PART * next.fetch_add(1, Ordering::Relaxed);
            if from >= count {
                return own;
            }
            own.push((from, (from..(from + PART).min(count)).map(each).collect::<Vec<T>>()));
        }
    };
    let mut done: Vec<_> = thread::scope(|scope| {
        let running: Vec<_> = (0..cores).map(|_| scope.spawn(work)).collect();
        running.into_iter().flat_map(|own| own.join().expect("a part")).collect()
    });
    done.sort_by_key(|own| own.0);
    done.into_iter().flat_map(|own| own.1).collect()
}

/// The tables of functions of both exes, by the numbers of the functions.
struct Tables {
    ours: Vec<Vec<Option<usize>>>,
    theirs: Vec<Vec<Option<usize>>>,
    /// Where each function of theirs stands: table and slot.
    places: HashMap<usize, Vec<(usize, usize)>>,
}

impl Tables {
    fn of(pair: &Pair, tables: [&[Table]; 2]) -> Self {
        let numbered = |index: &Index, all: &[Table]| -> Vec<Vec<Option<usize>>> {
            all.iter().map(|own| own.slots.iter().map(|at| index.number(*at)).collect()).collect()
        };
        let (ours, theirs) = (numbered(pair.ours, tables[0]), numbered(pair.theirs, tables[1]));
        let mut places: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
        for (table, slots) in theirs.iter().enumerate() {
            for (slot, own) in slots.iter().enumerate() {
                own.iter().for_each(|own| places.entry(*own).or_default().push((table, slot)));
            }
        }
        // What stands in very many tables is no class's own, as what every class has for "nothing".
        places.retain(|_, own| own.len() <= COMMON);
        Self { ours, theirs, places }
    }
}

/// The best of some choices, if it is far enough ahead of the next one.
fn clear(mut choices: Vec<(usize, f64)>, least: f64) -> Option<(usize, f64)> {
    choices.sort_by(|one, other| other.1.total_cmp(&one.1).then(one.0.cmp(&other.0)));
    let best = *choices.first().filter(|own| own.1 >= least)?;
    let next = choices.get(1).map_or(0.0, |own| own.1);
    (best.1 >= LEAD * next).then_some(best)
}

impl Matching {
    pub fn of(forth: &Pair, tables: [&[Table]; 2]) -> Self {
        let (ours, theirs, back) = (forth.ours, forth.theirs, forth.back());
        let mut own = Self { there: vec![None; ours.count()], back: vec![None; theirs.count()] };
        let sure = |pair: &Pair, at: usize| {
            let like = pair.like(at, RARE).into_iter().filter(|own| own.1 >= ALIKE);
            clear(like.map(|own| (own.0, own.1 * own.2)).collect(), ALIKE * SURE)
        };
        let from = all(ours.count(), |at| sure(forth, at));
        let to = all(theirs.count(), |at| sure(&back, at));
        for (at, found) in from.iter().enumerate() {
            if let Some((there, _)) = found
                && to[*there].is_some_and(|own| own.0 == at)
            {
                own.take(at, *there, Way::Marks);
            }
        }
        let tables = Tables::of(forth, tables);
        for round in 1..=ROUNDS {
            let mut votes = Votes::new();
            own.by_calls(ours, theirs, &mut votes);
            own.by_tables(&tables, &mut votes);
            if own.elect(forth, votes, round) == 0 {
                break;
            }
        }
        own
    }

    fn take(&mut self, at: usize, there: usize, way: Way) {
        self.there[at] = Some((there, way));
        self.back[there] = Some(at);
    }

    pub fn count(&self, is_wanted: impl Fn(Way) -> bool) -> usize {
        self.there.iter().flatten().filter(|own| is_wanted(own.1)).count()
    }

    /// Lay what lies between known twins beside each other: from both ends, as something can be missing in the middle.
    fn beside(&self, ours: &[usize], theirs: &[usize], weight: f64, votes: &mut Votes) {
        let (mut from, mut start) = (0, 0);
        let mut ends: Vec<(usize, usize)> = Vec::new();
        let mut places: HashMap<usize, Vec<usize>> = HashMap::new();
        theirs.iter().enumerate().for_each(|(at, own)| places.entry(*own).or_default().push(at));
        for (at, own) in ours.iter().enumerate() {
            let Some(all) = self.there[*own].and_then(|own| places.get(&own.0)) else { continue };
            if let Some(place) = all.get(all.partition_point(|own| *own < start)) {
                ends.push((at, *place));
                start = place + 1;
            }
        }
        ends.push((ours.len(), theirs.len()));
        start = 0;
        for (end, stop) in ends {
            let free = |all: &[usize], known: &dyn Fn(usize) -> bool| -> Vec<usize> {
                all.iter().copied().filter(|own| !known(*own)).collect()
            };
            let one = free(&ours[from..end], &|own| self.there[own].is_some());
            let other = free(&theirs[start..stop], &|own| self.back[own].is_some());
            let (size, most) = (one.len().min(other.len()), one.len().max(other.len()));
            if size > 0 && most <= RUN {
                // Of the same length they are most likely the same calls.
                let share = weight * if size == most { 1.0 } else { 0.35 };
                for at in 0..size {
                    *votes.entry((one[at], other[at])).or_default() += share / 2.0;
                    let last = (one[one.len() - 1 - at], other[other.len() - 1 - at]);
                    *votes.entry(last).or_default() += share / 2.0;
                }
            }
            (from, start) = (end + 1, stop + 1);
        }
    }

    fn by_calls(&self, ours: &Index, theirs: &Index, votes: &mut Votes) {
        for (at, found) in self.there.iter().enumerate() {
            let Some((there, _)) = *found else { continue };
            self.beside(&ours.in_order(at), &theirs.in_order(there), 1.0, votes);
            // The only caller that is not known yet.
            let (one, other) = (ours.callers(at), theirs.callers(there));
            if one.len() <= FEW && other.len() <= FEW {
                let one: Vec<_> = one.iter().filter(|own| self.there[**own].is_none()).collect();
                let other: Vec<_> = other.iter().filter(|own| self.back[**own].is_none()).collect();
                if let ([one], [other]) = (&one[..], &other[..]) {
                    *votes.entry((**one, **other)).or_default() += 1.0;
                }
            }
        }
    }

    fn by_tables(&self, tables: &Tables, votes: &mut Votes) {
        for slots in &tables.ours {
            let mut like: HashMap<usize, f64> = HashMap::new();
            for (slot, own) in slots.iter().enumerate() {
                let there = own.and_then(|own| self.there[own]);
                let Some(there) = there.and_then(|own| tables.places.get(&own.0)) else { continue };
                // What stands in the tables of many classes says little of one.
                let share = 1.0 / there.len() as f64;
                let same = there.iter().filter(|own| own.1 == slot);
                same.for_each(|own| *like.entry(own.0).or_default() += share);
            }
            let Some((table, points)) = clear(like.into_iter().collect(), 1.0) else { continue };
            for (own, there) in slots.iter().zip(&tables.theirs[table]) {
                if let (Some(own), Some(there)) = (own, there)
                    && self.there[*own].is_none()
                    && self.back[*there].is_none()
                {
                    *votes.entry((*own, *there)).or_default() += points.min(3.0) / 2.0;
                }
            }
        }
    }

    /// The pairs that chose each other; how many there are.
    fn elect(&mut self, pair: &Pair, votes: Votes, round: usize) -> usize {
        let (mut forth, mut back): (HashMap<usize, Vec<_>>, HashMap<usize, Vec<_>>) =
            Default::default();
        for ((one, other), points) in votes {
            let points = points * pair.fit(one, other, SIZES);
            if points > 0.0 {
                forth.entry(one).or_default().push((other, points));
                back.entry(other).or_default().push((one, points));
            }
        }
        let back: HashMap<usize, usize> = back
            .into_iter()
            .filter_map(|(own, choices)| Some((own, clear(choices, LEAST)?.0)))
            .collect();
        let chosen: Vec<(usize, usize)> = forth
            .into_iter()
            .filter_map(|(own, choices)| Some((own, clear(choices, LEAST)?.0)))
            .filter(|(own, there)| back.get(there) == Some(own))
            .collect();
        chosen.iter().for_each(|(own, there)| self.take(*own, *there, Way::Place(round)));
        chosen.len()
    }
}
