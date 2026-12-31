//! Who goes from a building to the trees of its work area (`areas`): out to one, fells it or gathers
//! what it has, and home again. When each tree falls says whoever makes the trees fall.
//!
//! Who they are, what they play, how fast they go, how long they are at the tree before it falls
//! and how far from it they stop is the game's (`anno_files::woodcutters`). OURS: they go straight
//! and only round their own building, not round the trees, and they come and go in a moment
//! (`FADES`): the way that the game finds for them was not read.
use std::collections::HashMap;

use anno_files::carts::Look;
use anno_files::cfg::{Node, Place};
use anno_files::game::Game;
use anno_files::markers::{BUILDS, Markers};
use anno_files::people::{Actor, Step, Timeline};
use anno_files::sequence::Sequences;
use anno_files::woodcutters::{self, Plays, Task, Woodcutters};

use crate::cast::fitted;
use crate::chain_carts::picked;
use crate::chain_scene::GATE;
use crate::dice::Dice;
use crate::grove::Round;

/// OURS, thousandths of a second: so long they take to appear and to be gone.
const FADES: i64 = 300;
/// So many falls are told in the log.
const TOLD: usize = 6;
/// OURS, tiles: so far from the walls of their building they go.
pub(crate) const BESIDE: f64 = 0.3;

/// A tree that somebody fells, or gathers from. All places are those of the game, x and z from the middle of the
/// building; times are thousandths of a second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Felled {
    pub worker: usize,
    pub tree: [f64; 2],
    /// Then they are done, and it falls if they fell it.
    pub falls: f64,
}

/// The trees that these *rounds* fell, whose tiles have these *places*. Anno 117 says of nobody when
/// they are home again, and counts them free once the tree falls: whoever is seen goes home first,
/// as long as the way out takes, and somebody else goes meanwhile. Nobody is seen for a tree that
/// is too young: Anno 1800 sends nobody there (0x140d61500).
pub fn felled(rounds: &[Round], places: &[[f64; 3]]) -> Vec<Felled> {
    let mut busy: Vec<f64> = Vec::new();
    let mut found = Vec::new();
    for own in rounds {
        let (Some(falls), Some([x, _, z])) = (own.works, places.get(own.tile)) else { continue };
        let free = busy.iter().position(|until| *until <= own.leaves);
        let worker = free.unwrap_or(busy.len());
        busy.resize(busy.len().max(worker + 1), 0.0);
        busy[worker] = own.home.max(falls + own.arrives - own.leaves);
        found.push(Felled { worker, tree: [*x, *z], falls });
    }
    found
}

/// Where they come from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hut {
    pub gate: [f64; 2],
    /// The least and the most x, and z, of the ground that it stands on.
    pub ground: Option<[[f64; 2]; 2]>,
}

pub(crate) fn far(one: [f64; 2], other: [f64; 2]) -> f64 {
    (one[0] - other[0]).hypot(one[1] - other[1])
}

pub(crate) fn between(one: [f64; 2], other: [f64; 2], share: f64) -> [f64; 2] {
    [0, 1].map(|axis| one[axis] + (other[axis] - one[axis]) * share)
}

/// Whether the straight line goes through the inside of the *ground*.
fn crosses(one: [f64; 2], other: [f64; 2], ground: [[f64; 2]; 2]) -> bool {
    let (mut from, mut until) = (0.0_f64, 1.0_f64);
    for axis in [0, 1] {
        let (start, goes) = (one[axis], other[axis] - one[axis]);
        let [low, high] = ground[axis];
        if goes.abs() < 1e-9 {
            if start <= low || start >= high {
                return false;
            }
            continue;
        }
        let [a, b] = [(low - start) / goes, (high - start) / goes];
        (from, until) = (from.max(a.min(b)), until.min(a.max(b)));
    }
    until - from > 1e-6
}

impl Hut {
    /// Where its carts begin (its .ifo); without that they come out of its middle.
    pub fn of(markers: &Markers) -> Self {
        let gate = markers.boxes.iter().find(|own| own.name == GATE);
        let gate = gate.map_or([0.0; 2], |own| [own.place[0], own.place[2]]);
        let mut corners = markers.of_kind(BUILDS).flatten().peekable();
        let ground = corners.peek().is_some().then(|| {
            corners.fold([[f64::INFINITY, f64::NEG_INFINITY]; 2], |own, at| {
                [0, 1].map(|axis| [own[axis][0].min(at[axis]), own[axis][1].max(at[axis])])
            })
        });
        Self { gate, ground }
    }

    /// The way to a point: straight, or by the corners of the building if that is in the way.
    pub(crate) fn way(&self, to: [f64; 2]) -> Vec<[f64; 2]> {
        let straight = vec![self.gate, to];
        let Some([[left, right], [near, far_side]]) = self.ground else { return straight };
        // Out of the gate they step off the ground first.
        let sides = [
            (self.gate[0] - left, [left - BESIDE, self.gate[1]]),
            (right - self.gate[0], [right + BESIDE, self.gate[1]]),
            (self.gate[1] - near, [self.gate[0], near - BESIDE]),
            (far_side - self.gate[1], [self.gate[0], far_side + BESIDE]),
        ];
        let is_in = sides.iter().all(|own| own.0 > 0.0);
        let least = sides.iter().min_by(|a, b| a.0.total_cmp(&b.0)).map(|own| own.1);
        let out = least.filter(|_| is_in).unwrap_or(self.gate);
        let ground = [[left, right], [near, far_side]];
        let (low, high) = ([left - BESIDE, near - BESIDE], [right + BESIDE, far_side + BESIDE]);
        let corners = [low, [high[0], low[1]], high, [low[0], high[1]]];
        let mut ways = vec![vec![out, to]];
        for first in 0..4 {
            ways.push(vec![out, corners[first], to]);
            for step in [1, 3] {
                let second = (first + step) % 4;
                ways.push(vec![out, corners[first], corners[second], to]);
                ways.push(vec![
                    out,
                    corners[first],
                    corners[second],
                    corners[(second + step) % 4],
                    to,
                ]);
            }
        }
        let long = |own: &Vec<[f64; 2]>| own.windows(2).map(|own| far(own[0], own[1])).sum::<f64>();
        let is_free =
            |own: &Vec<[f64; 2]>| own.windows(2).all(|own| !crosses(own[0], own[1], ground));
        let free = ways.into_iter().filter(is_free).min_by(|a, b| long(a).total_cmp(&long(b)));
        let mut own = free.unwrap_or(straight);
        if own[0] != self.gate {
            own.insert(0, self.gate);
        }
        own
    }
}

/// A part of what somebody does: from when until when, from where to where, and what they play.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Leg {
    pub from: f64,
    pub until: f64,
    pub ends: [[f64; 2]; 2],
    pub plays: i64,
}

/// What one model does: how fast it goes, in tiles a second, the numbers of its sequences on the
/// way and at the tree, and `Plays::waits` and `stops`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Does {
    speed: f64,
    walks: i64,
    fells: i64,
    waits: f64,
    stops: f64,
}

/// To the tree, there, and home.
fn trip(hut: &Hut, felled: &Felled, does: &Does) -> Vec<Leg> {
    let Does { speed, walks, fells, waits, stops } = *does;
    let mut way = hut.way(felled.tree);
    // They stop before the tree, and look at it.
    let last = way.len() - 1;
    let away = far(way[last - 1], way[last]);
    let share = if away > stops { 1.0 - stops / away } else { 0.0 };
    way[last] = between(way[last - 1], way[last], share);
    let long: f64 = way.windows(2).map(|own| far(own[0], own[1])).sum();
    let arrives = felled.falls - waits;
    let mut now = arrives - long / speed * 1000.0;
    let mut found = Vec::new();
    let mut goes = |now: &mut f64, one, other| {
        let until = *now + far(one, other) / speed * 1000.0;
        found.push(Leg { from: *now, until, ends: [one, other], plays: walks });
        *now = until;
    };
    way.windows(2).for_each(|own| goes(&mut now, own[0], own[1]));
    let mut home = felled.falls;
    way.reverse();
    way.windows(2).for_each(|own| goes(&mut home, own[0], own[1]));
    let there = [way[0]; 2];
    let (from, until) = (arrives, felled.falls);
    found.insert(last, Leg { from, until, ends: there, plays: fells });
    found
}

/// What of it lies between 0 and *lasts*, and not *before* the last one is over.
pub(crate) fn kept(legs: Vec<Leg>, before: f64, lasts: f64) -> Vec<Leg> {
    let cut = |own: Leg| {
        let (from, until) = (own.from.max(before), own.until.min(lasts));
        let at = |now: f64| {
            let share = (now - own.from) / (own.until - own.from);
            between(own.ends[0], own.ends[1], share)
        };
        (until - from >= 1.0).then(|| Leg { from, until, ends: [at(from), at(until)], ..own })
    };
    legs.into_iter().filter_map(cut).collect()
}

/// All that one does in that time; seen only on the way and at the tree, and coming and going within
/// *fades*. *yaw*: where they look before they first go; None: along the first way. None: nothing.
pub(crate) fn told(
    trips: &[Vec<Leg>],
    lasts: f64,
    fades: [i64; 2],
    yaw: Option<f64>,
) -> Option<Timeline> {
    let place = |[x, z]: [f64; 2]| [x, 0.0, z];
    let first = trips.iter().flatten().next()?;
    let (start, look) = (first.ends[0], first.ends[1]);
    let yaw = yaw.unwrap_or_else(|| (look[1] - start[1]).atan2(look[0] - start[0]));
    // In whole thousandths, as the timeline counts, so that nothing drifts from the trees.
    let (mut steps, mut opacity, mut now) = (Vec::new(), vec![(0, 0.0)], 0.0);
    for legs in trips {
        let (Some(one), Some(last)) = (legs.first(), legs.last()) else { continue };
        let from = one.from.round();
        let seconds = (from - now) / 1000.0;
        steps.push(Step::Stands { seconds, sequence: None });
        let to = place(one.ends[0]);
        steps.push(Step::Goes { to, speed: f64::INFINITY, sequence: None });
        now = from;
        for own in legs {
            let until = own.until.round();
            let (seconds, sequence) = ((until - now) / 1000.0, Some(own.plays));
            let away = far(own.ends[0], own.ends[1]);
            steps.push(if away > 1e-6 && seconds > 0.0 {
                Step::Goes { to: place(own.ends[1]), speed: away / seconds, sequence }
            } else {
                Step::Stands { seconds, sequence }
            });
            now = until;
        }
        let (from, until) = (from as i64, last.until.round() as i64);
        let [appears, vanishes] = fades.map(|own| own.min((until - from) / 2));
        // Who is on the way when everything begins is there at once.
        let comes = if from == 0 { 1.0 } else { 0.0 };
        opacity.extend([(from, comes), (from + appears, 1.0), (until - vanishes, 1.0)]);
        let goes = if until as f64 >= lasts.round() { 1.0 } else { 0.0 };
        opacity.push((until, goes));
    }
    steps.push(Step::Stands { seconds: (lasts.round() - now) / 1000.0, sequence: None });
    let own = Timeline::of_steps(place(start), yaw, &steps)?;
    Some(Timeline { opacity, ..own })
}

/// Those of the *building* who fell all these trees within the time that it *lasts*, for
/// `parts::walkers`, and what is to be said of them.
pub fn of(
    game: &Game,
    cutters: &Woodcutters,
    (building, does_there): (i64, woodcutters::Does),
    hut: &Hut,
    (felled, lasts): (&[Felled], f64),
) -> (Vec<(Actor, Place)>, Vec<String>) {
    let looks = match cutters.of(building, does_there) {
        Ok(own) => own,
        Err(why) => return (Vec::new(), vec![format!("NOT DRAWN: {why}")]),
    };
    let (Some(plays), Some(size)) = (cutters.plays.as_ref(), cutters.size) else {
        let lost = cutters.lost.iter().map(|own| format!("NOT DRAWN: who fells the trees: {own}"));
        return (Vec::new(), lost.collect());
    };
    if looks.is_empty() {
        return (Vec::new(), vec!["the game sends nobody out from here".into()]);
    }
    let (mut found, mut said) = (Vec::new(), Vec::new());
    let dice = Dice::of("woodcutters");
    let many = felled.iter().map(|own| own.worker + 1).max().unwrap_or(0);
    let mut does_as = HashMap::new();
    for worker in 0..many {
        let Some(Look { file, unit, .. }) = picked(looks, dice.roll()) else { continue };
        let does = *does_as.entry(file.clone()).or_insert_with(|| {
            let task = plays.of(does_there);
            does(game, file, (plays, task), size)
        });
        let Some(does) = does else {
            said.push(format!("NOT DRAWN: {file}: it does not walk or does nothing at a tree"));
            continue;
        };
        let mut own: Vec<&Felled> = felled.iter().filter(|own| own.worker == worker).collect();
        own.sort_by(|a, b| a.falls.total_cmp(&b.falls));
        let mut before = 0.0;
        let trips = own.iter().map(|own| {
            let legs = kept(trip(hut, own, &does), before, lasts);
            before = legs.last().map_or(before, |own| own.until);
            legs
        });
        let trips: Vec<Vec<Leg>> = trips.collect();
        let told = told(&trips, lasts, [FADES; 2], None);
        if let Some(told) = told.and_then(|own| fitted(game, *unit, own)) {
            found.push((Actor::going(file.clone(), told.sized(size)), Place::default()));
        }
    }
    let mut falls: Vec<_> = felled.iter().filter(|own| own.falls > 0.0).collect();
    falls.sort_by(|a, b| a.falls.total_cmp(&b.falls));
    let first = falls.iter().take(TOLD).map(|own| {
        let (seconds, [x, z]) = (own.falls / 1000.0, own.tree);
        format!("; one until {seconds:.1} s of its clock, {x:.1} and {z:.1} from the middle")
    });
    let first: String = first.collect();
    said.insert(0, format!("{} go out to the trees{first}", found.len()));
    said.dedup();
    (found, said)
}

/// None: the .cfg has no sequence for the way or for the tree.
fn does(game: &Game, file: &str, (plays, task): (&Plays, &Task), size: f64) -> Option<Does> {
    let text = game.bytes(&game.loaded_cfg(file)).ok()?;
    let all = Sequences::read(&Node::read(&String::from_utf8_lossy(&text))).all;
    let first = |wanted: &[i64]| wanted.iter().find_map(|id| all.iter().find(|own| own.id == *id));
    let (way, tree) = (first(&task.walks)?, first(&task.works)?);
    let (waits, stops) = (plays.waits, plays.stops);
    let own = Does { speed: way.speed * size, walks: way.id, fells: tree.id, waits, stops };
    (own.speed > 0.0).then_some(own)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOES: Does = Does { speed: 0.3, walks: 2000, fells: 3000, waits: 5000.0, stops: 0.15 };
    const HUT: Hut = Hut { gate: [1.5, 0.0], ground: Some([[-2.0, 2.0], [-1.5, 1.5]]) };

    #[test]
    fn who_walks_home_is_not_sent_again() {
        let one = |tile, leaves: f64, fells| {
            let arrives = leaves + 20.0;
            Round { worker: 0, tile, leaves, arrives, works: fells, home: arrives }
        };
        let rounds = [
            one(0, 0.0, Some(20.0)),
            one(1, 25.0, Some(45.0)),
            one(1, 40.0, None),
            one(0, 41.0, Some(61.0)),
        ];
        let found = felled(&rounds, &[[1.0, 0.0, 2.0], [3.0, 0.0, 4.0]]);
        let own: Vec<_> = found.iter().map(|own| (own.worker, own.tree, own.falls)).collect();
        let [near, away] = [[1.0, 2.0], [3.0, 4.0]];
        assert_eq!(own, [(0, near, 20.0), (1, away, 45.0), (0, near, 61.0)]);
    }

    fn at(own: &Timeline, ms: f64) -> [f64; 2] {
        let [x, _, z] = own.place(ms / 1000.0).position;
        [x, z]
    }

    fn plays(own: &Timeline, ms: f64) -> Option<i64> {
        own.clips.iter().rev().find(|own| own.at as f64 <= ms).and_then(|own| own.sequence)
    }

    #[test]
    fn they_are_there_before_the_tree_falls_and_leave_when_it_does() {
        let tree = Felled { worker: 0, tree: [5.0, 0.0], falls: 60_000.0 };
        let legs = kept(trip(&HUT, &tree, &DOES), 0.0, 100_000.0);
        let own = told(&[legs], 100_000.0, [FADES; 2], None).unwrap();
        assert_eq!(own.length, 100_000);
        // 3.35 tiles at 0.3 a second.
        let out = 55_000.0 - 3.35 / 0.3 * 1000.0;
        assert!(
            own.opacity((out - 50.0) / 1000.0) == 0.0 && own.opacity(out / 1000.0 + 1.0) == 1.0
        );
        assert!(far(at(&own, out + 10.0), HUT.gate) < 0.02);
        for now in [55_001.0, 59_999.0] {
            assert!(far(at(&own, now), [4.85, 0.0]) < 0.01, "{:?}", at(&own, now));
            assert_eq!(plays(&own, now), Some(3000));
        }
        assert_eq!((plays(&own, 54_000.0), plays(&own, 61_000.0)), (Some(2000), Some(2000)));
        assert!(far(at(&own, 61_000.0), [4.55, 0.0]) < 0.01);
        assert_eq!(own.opacity(90.0), 0.0);
    }

    #[test]
    fn nobody_goes_through_the_own_building() {
        let ground = HUT.ground.unwrap();
        for step in 0..72 {
            let (sin, cos) = (f64::from(step) * std::f64::consts::PI / 36.0).sin_cos();
            let tree = [6.0 * cos, 6.0 * sin];
            let way = HUT.way(tree);
            assert_eq!((way[0], *way.last().unwrap()), (HUT.gate, tree));
            // The first piece is out of the gate.
            let crossed = way[1..].windows(2).any(|own| crosses(own[0], own[1], ground));
            assert!(!crossed, "{way:?}");
            let long: f64 = way.windows(2).map(|own| far(own[0], own[1])).sum();
            assert!(long < 16.0, "{way:?}");
        }
    }

    #[test]
    fn who_is_on_the_way_at_the_beginning_is_there() {
        let trees = [([5.0, 0.0], 8_000.0), ([0.0, 6.0], 99_000.0)];
        let trips = trees.map(|(tree, falls)| {
            kept(trip(&HUT, &Felled { worker: 0, tree, falls }, &DOES), 0.0, 100_000.0)
        });
        let own = told(&trips, 100_000.0, [FADES; 2], None).unwrap();
        assert_eq!((own.opacity(0.0), own.length), (1.0, 100_000));
        assert!(far(at(&own, 0.0), HUT.gate) > 2.0);
        // Still on the way home when it begins again.
        assert_eq!(own.opacity(99.99), 1.0);
        assert_eq!(told(&[], 100_000.0, [FADES; 2], None), None);
    }
}
