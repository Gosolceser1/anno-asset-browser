//! Anno 1800: the tractor, the harvester and the fertilizer cart on the fields of a farm. How many
//! come, how fast they are and when they stop is the game's (`anno_files::farm_vehicles`), the
//! rows and their ends are its own (`farm_rows`), and where they may drive is what the `.ifo` of
//! the farm and its fields say.
//!
//! The ground, as 0x140ef89b0 paints it (read whole 2026-12-30): quarters of tiles. An object
//! frees what lies in its `FeedbackBlocker` outlines, which against their name say where people
//! and carts may go; one without any frees a strip a quarter wide along its four sides
//! (0x140caafb0), or all of its ground with `DisableFeedbackArea`. The farm, its barn and its silo
//! are closed to vehicles. Of all that only what hangs together stays, from the free quarter that
//! is nearest to a point between the farm and the middle of it all (0x140ef9547).
//!
//! Each vehicle has a band of the rows for itself and drives it up and down (0x14186a710).
//!
//! OURS: the way from the end of a row to the next one is the shortest with right angles and few
//! turns (the game's search 0x141bef410 was not read to its end; it makes right angles, too,
//! 0x14186b4c0); all of it repeats when a vehicle is back at its first row; when it stops there is
//! drawn once for all rounds; where in it a vehicle is at first.
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

use anno_files::cfg::Node;
use anno_files::farm_vehicles::lays::Lays;
use anno_files::farm_vehicles::{Drives, Limits, Vehicle};
use anno_files::game::Game;
use anno_files::markers::Markers;
use anno_files::mounts::Mounts;
use anno_files::people::{Actor, Step, Timeline};
use anno_files::scene::Stand;
use anno_files::sequence::Sequences;

use crate::cast::smoothed;
use crate::chain_carts::picked;
use crate::dice::Dice;
use crate::farm_rows::{Free, are_along_x};
use crate::field_workers::{around, covers, there};

/// The outlines in which one may go.
const MAY_GO: &str = "FeedbackBlocker";

/// What stands of a farm, as the farm sees it.
pub struct Yard<'a> {
    pub cfg: &'a str,
    pub fields: &'a [Stand],
    /// The tractor barn and the silo: the kind of the module, and where.
    pub added: &'a [(String, Stand)],
}

/// The ground of an object: its four corners there, and what of it is free in its own space.
struct Plot {
    corners: [[f64; 2]; 4],
    /// Its own box: the least and the most x and z.
    sides: [[f64; 2]; 2],
    frees: Frees,
}

enum Frees {
    All,
    Strips,
    Inside(Vec<Vec<[f64; 2]>>),
}

/// Whether a point lies in the outline: an odd number of its sides are to the right of it.
fn is_inside(outline: &[[f64; 2]], [x, z]: [f64; 2]) -> bool {
    let mut is_in = false;
    let last = outline.iter().cycle().skip(outline.len().saturating_sub(1));
    for (a, b) in outline.iter().zip(last) {
        if (a[1] > z) != (b[1] > z) && x < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) + a[0] {
            is_in = !is_in;
        }
    }
    is_in
}

impl Frees {
    fn read(game: &Game, cfg: &str) -> Self {
        let markers = Markers::read(cfg, game);
        let outlines = markers.outlines.into_iter().filter(|own| own.0 == MAY_GO);
        let outlines: Vec<_> = outlines.map(|own| own.1).collect();
        if !outlines.is_empty() {
            return Self::Inside(outlines);
        }
        let text = game.bytes(&markers.path).unwrap_or_default();
        let info = Node::read(&String::from_utf8_lossy(&text));
        let says = info.find("disablefeedbackarea").map(|own| own.text.trim().to_owned());
        if says.is_some_and(|own| own != "0") { Self::All } else { Self::Strips }
    }

    /// *strip*: so wide is that along the sides.
    fn is_free(&self, [x, z]: [f64; 2], [xs, zs]: [[f64; 2]; 2], strip: f64) -> bool {
        match self {
            Self::All => true,
            Self::Strips => [(x, xs), (z, zs)]
                .iter()
                .any(|(own, side)| own - side[0] < strip || side[1] - own < strip),
            Self::Inside(all) => all.iter().any(|own| is_inside(own, [x, z])),
        }
    }
}

/// Where a point of the space of the farm is for an object there: `there` the other way round.
fn from_there(stand: &Stand, [x, z]: [f64; 2]) -> [f64; 2] {
    let (sin, cos) = stand.turn.to_radians().sin_cos();
    let [x, z] = [x + stand.x, z - stand.z];
    [x * cos + z * sin, z * cos - x * sin]
}

/// The plots of the files, each read once.
struct Plots<'a>(&'a Game, HashMap<String, Option<Plot>>);

impl Plots<'_> {
    fn of(&mut self, stand: &Stand) -> Option<Plot> {
        let game = self.0;
        let own = self.1.entry(stand.cfg.clone()).or_insert_with(|| {
            let corners = around(game, &stand.cfg)?;
            let sides = [[corners[0][0], corners[2][0]], [corners[0][1], corners[2][1]]];
            Some(Plot { corners, sides, frees: Frees::read(game, &stand.cfg) })
        });
        let own = own.as_ref()?;
        let frees = match &own.frees {
            Frees::All => Frees::All,
            Frees::Strips => Frees::Strips,
            Frees::Inside(all) => Frees::Inside(all.clone()),
        };
        Some(Plot { corners: own.corners.map(|at| there(stand, at)), sides: own.sides, frees })
    }
}

/// The least and the most of the points, for x and for z.
fn sides(points: impl Iterator<Item = [f64; 2]> + Clone) -> [[f64; 2]; 2] {
    [0, 1].map(|axis| {
        let all = points.clone().map(|own| own[axis]);
        [all.clone().fold(f64::INFINITY, f64::min), all.fold(f64::NEG_INFINITY, f64::max)]
    })
}

/// Where a vehicle may drive in the *yard*. None: the farm or its fields have no ground.
fn free(game: &Game, yard: &Yard, lays: &Lays) -> Option<Free> {
    let mut plots = Plots(game, HashMap::new());
    let farm = Stand { cfg: yard.cfg.into(), ..Stand::default() };
    let closed = [&farm].into_iter().chain(yard.added.iter().map(|own| &own.1));
    let closed: Vec<_> = closed.filter_map(|own| Some((own, plots.of(own)?))).collect();
    let fields: Vec<_> = yard.fields.iter().filter_map(|own| Some((own, plots.of(own)?))).collect();
    let own = &closed.iter().find(|own| own.0 == &farm)?.1;
    fields.first()?;
    let [xs, zs] =
        sides(closed.iter().chain(&fields).flat_map(|own| own.1.corners.iter().copied()));
    // The tiles lie as the corner of the farm does.
    let lies = [own.sides[0][0], own.sides[1][0]].map(|own| own.rem_euclid(1.0));
    let first = |least: f64, lies: f64| (least - lies + 1e-6).floor() + lies;
    let from = [first(xs[0], lies[0]), first(zs[0], lies[1])];
    let tiles = [xs[1] - from[0], zs[1] - from[1]].map(|own| (own - 1e-6).ceil() as i32);
    let mut found = Free::new(*lays, from, tiles);
    let quarters = |found: &Free, corners: &[[f64; 2]; 4]| {
        let [xs, zs] = sides(corners.iter().copied());
        let to = |own: f64, axis: usize| (own - found.from[axis]) * 4.0;
        let [x, z] = [(xs, 0), (zs, 1)].map(|(own, axis)| {
            (to(own[0], axis) + 1e-6).floor() as i32..(to(own[1], axis) - 1e-6).ceil() as i32
        });
        let all = z.flat_map(move |z| x.clone().map(move |x| [x, z]));
        all.filter_map(|own| Some((found.at(own)?, found.middle(own)))).collect::<Vec<_>>()
    };
    for (stand, plot) in &fields {
        let [a, b, c, d] = plot.corners;
        for (at, middle) in quarters(&found, &plot.corners) {
            if covers(&[a, b, c], middle) || covers(&[a, c, d], middle) {
                found.quarters[at] =
                    plot.frees.is_free(from_there(stand, middle), plot.sides, lays.strip);
            }
        }
    }
    for (_, plot) in &closed {
        for (at, _) in quarters(&found, &plot.corners) {
            found.quarters[at] = false;
        }
    }
    let middle = |[least, most]: [f64; 2]| f64::midpoint(least, most);
    let [own_xs, own_zs] = own.sides;
    let begins = [(own_xs, xs), (own_zs, zs)]
        .map(|(own, all)| lays.farm * middle(own) + lays.all * middle(all));
    connected(&mut found, begins);
    Some(found)
}

const NEXT: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];

fn beside([x, z]: [i32; 2], way: usize) -> [i32; 2] {
    [x + NEXT[way][0], z + NEXT[way][1]]
}

fn far(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Only what one reaches from the free quarter nearest to *begins* stays free.
fn connected(own: &mut Free, begins: [f64; 2]) {
    let [wide, high] = own.tiles.map(|own| own * 4);
    let all = (0..high).flat_map(|z| (0..wide).map(move |x| [x, z]));
    let first = all
        .filter(|at| own.is_free(*at))
        .min_by(|a, b| far(own.middle(*a), begins).total_cmp(&far(own.middle(*b), begins)));
    let mut stays = vec![false; own.quarters.len()];
    let mut next: VecDeque<_> = first.into_iter().collect();
    while let Some(at) = next.pop_front() {
        let Some(place) = own.at(at).filter(|at| own.quarters[*at] && !stays[*at]) else {
            continue;
        };
        stays[place] = true;
        next.extend((0..NEXT.len()).map(|way| beside(at, way)));
    }
    own.quarters = stays;
}

/// OURS: the points of the shortest way with right angles, without *from*; a turn counts as much as
/// two quarters. None: there is no way.
fn way(ground: &Free, from: [f64; 2], to: [f64; 2]) -> Option<Vec<[f64; 2]>> {
    let quarter = |own: [f64; 2]| {
        [0, 1].map(|axis| ((own[axis] - ground.from[axis]) * 4.0 - 1e-6).floor() as i32)
    };
    let (first, last) = (quarter(from), quarter(to));
    let axis = usize::from(from[0] == to[0]);
    if from[1 - axis] == to[1 - axis] {
        let (a, b) = (first[axis].min(last[axis]), first[axis].max(last[axis]));
        let is_free = |own: i32| {
            let mut at = first;
            at[axis] = own;
            ground.is_free(at)
        };
        if (a..=b).all(is_free) {
            return Some(vec![to]);
        }
    }
    const TURN: i32 = 2;
    let left = |at: [i32; 2]| (at[0] - last[0]).abs() + (at[1] - last[1]).abs();
    // How far it is to each quarter, looking each way, and from which way one came.
    let mut known: HashMap<([i32; 2], usize), (i32, usize)> = HashMap::new();
    let mut open: BinaryHeap<_> =
        (0..NEXT.len()).map(|look| Reverse((left(first), 0, first, look, look))).collect();
    let mut end = None;
    while let Some(Reverse((_, long, at, look, came))) = open.pop() {
        if known.contains_key(&(at, look)) {
            continue;
        }
        known.insert((at, look), (long, came));
        if at == last {
            end = Some((at, look));
            break;
        }
        for next in 0..NEXT.len() {
            let there = beside(at, next);
            if ground.is_free(there) && !known.contains_key(&(there, next)) {
                let long = long + 1 + if next == look { 0 } else { TURN };
                open.push(Reverse((long + left(there), long, there, next, look)));
            }
        }
    }
    let (mut at, mut look) = end?;
    let mut turns = Vec::new();
    while at != first {
        let came = known[&(at, look)].1;
        at = beside(at, (look + 2) % 4);
        if came != look && at != first {
            turns.push(at);
        }
        look = came;
    }
    turns.reverse();
    // The first and the last turn lie in line with where it begins and ends.
    let mut found: Vec<[f64; 2]> = turns.iter().map(|own| ground.middle(*own)).collect();
    if let [one] = turns[..] {
        found[0] = if one[1] == first[1] { [to[0], from[1]] } else { [from[0], to[1]] };
    } else if let [one, .., other] = turns[..] {
        let many = found.len();
        let axis = usize::from(one[1] == first[1]);
        found[0][axis] = from[axis];
        let axis = usize::from(other[1] == last[1]);
        found[many - 1][axis] = to[axis];
    }
    found.push(to);
    Some(found)
}

/// Which of the *points* the vehicle *own* of so *many* drives to: from, and up to but without
/// (0x14186a80d).
fn band(points: usize, own: usize, many: usize) -> std::ops::Range<usize> {
    let each = points / 2 / many.max(1) * 2;
    if each == 0 {
        return 0..points;
    }
    each * own..if own + 1 == many { points } else { each * (own + 1) }
}

/// What a file plays: on its way, and where it stops.
fn plays(game: &Game, cfg: &str, [walks, rests]: [i64; 2]) -> [Option<i64>; 2] {
    let text = game.bytes(&game.loaded_cfg(cfg)).unwrap_or_default();
    let all = Sequences::read(&Node::read(&String::from_utf8_lossy(&text))).all;
    [walks, rests].map(|own| all.iter().any(|known| known.id == own).then_some(own))
}

/// A part of the round of a vehicle: along these points, and then it stops or goes on.
struct Leg {
    points: Vec<[f64; 2]>,
    stops: bool,
}

fn timeline(
    start: [f64; 2],
    legs: &[Leg],
    speed: f64,
    stops: f64,
    [walks, rests]: [Option<i64>; 2],
) -> Option<Timeline> {
    let mut steps = Vec::new();
    for leg in legs {
        steps.extend(leg.points.iter().map(|&[x, z]| Step::Goes {
            to: [x, 0.0, z],
            speed,
            sequence: walks,
        }));
        if leg.stops {
            steps.push(Step::Stands { seconds: stops / 1000.0, sequence: rests });
        }
    }
    Timeline::of_steps([start[0], 0.0, start[1]], 0.0, &steps)
}

/// What of the game the drivers go by.
pub struct Rules<'a> {
    pub drives: &'a Drives,
    pub limits: Limits,
    /// The numbers of the sequences on the way and where one stops.
    pub plays: [i64; 2],
    /// How large the game draws them, against their models.
    pub size: f64,
    pub mounts: Option<&'a Mounts>,
}

/// All that drives in the *yard*, and what is to be said of it.
pub fn of(
    game: &Game,
    vehicles: &[Vehicle],
    yard: &Yard,
    rules: &Rules,
    dice: &Dice,
) -> (Vec<Actor>, Vec<String>) {
    let (mut found, mut said) = (Vec::new(), Vec::new());
    let stands = |own: &&Vehicle| yard.added.iter().any(|added| added.0 == own.kind.needs());
    let there: Vec<&Vehicle> = vehicles.iter().filter(stands).collect();
    if there.is_empty() {
        if !vehicles.is_empty() {
            said.push("nobody drives on these fields: no tractor barn or silo stands".into());
        }
        return (found, said);
    }
    let kinds: Vec<_> = there.iter().map(|own| (own.kind, own.many)).collect();
    let many = rules.drives.many(&kinds, rules.limits, yard.fields.len() as u32);
    let all: usize = many.iter().map(|own| *own as usize).sum();
    if all == 0 {
        let least = rules.drives.least;
        said.push(format!("nobody drives on these fields: the game asks for {least} of them"));
        return (found, said);
    }
    let Some(ground) = free(game, yard, &rules.drives.lays) else {
        said.push("NOT DRAWN: what drives on the fields: they have no ground".into());
        return (found, said);
    };
    let places: Vec<_> = yard.fields.iter().map(there_of).collect();
    let barn = yard.added.iter().find(|own| own.0 == "additionalmodule");
    let start = barn.map_or([0.0; 2], |own| there_of(&own.1));
    let points = ground.rows(are_along_x(&places), start);
    if points.len() < 2 {
        said.push("nobody drives on these fields: there is no row long enough".into());
        return (found, said);
    }
    let mut number = 0;
    for (own, many) in there.iter().zip(many) {
        for _ in 0..many {
            let own_points = &points[band(points.len(), number, all)];
            number += 1;
            let looks: Vec<_> = own.looks.iter().map(|own| own.0.clone()).collect();
            let Some(look) = picked(&looks, dice.roll()) else {
                said.push(format!("NOT DRAWN: a {:?} of these fields: no file", own.kind));
                continue;
            };
            let speed = own.looks.iter().find(|own| own.0 == *look).map_or(0.0, |own| own.1);
            let up = own_points.iter().skip(1);
            let down = own_points.iter().rev().skip(1);
            let (mut legs, mut at) = (Vec::new(), own_points[0]);
            for &to in up.chain(down) {
                // Where there is no way to the next one the game's driver leaves (0x14186afbf).
                let Some(points) = way(&ground, at, to) else { continue };
                let stops = dice.roll().is_multiple_of(rules.drives.of);
                legs.push(Leg { points, stops });
                at = to;
            }
            // Each somewhere in its round.
            let from = dice.roll() as usize % legs.len().max(1);
            // From where one stops, so that no way is cut in two.
            let is_halt = |own: &usize| own.checked_sub(1).is_some_and(|own| legs[own].stops);
            let from = (from..legs.len()).chain(0..from).find(is_halt).unwrap_or(from);
            let start = from.checked_sub(1).and_then(|own| legs[own].points.last());
            let start = start.copied().unwrap_or(own_points[0]);
            legs.rotate_left(from);
            let goes = |cfg: &str| {
                let plays = plays(game, cfg, rules.plays);
                let own = timeline(start, &legs, speed, rules.drives.stops, plays)?;
                Some(smoothed(game, look.unit, own)?.sized(rules.size))
            };
            let Some(timeline) = goes(&look.file) else {
                said.push(format!("NOT DRAWN: {}: it has no way", look.file));
                continue;
            };
            if let Some(mounts) = rules.mounts {
                let pulled = mounts.pulled(&look.file, game);
                said.extend(pulled.notes.iter().map(|own| format!("NOT DRAWN: {own}")));
                for part in pulled.all {
                    let [x, _, z] = part.place.position.map(|own| own * rules.size);
                    let Some(own) = goes(&part.cfg) else { continue };
                    found.push(Actor::going(part.cfg, own.behind([x, z])));
                }
            }
            if own.cuts {
                said.push("NOT DRAWN: what the harvester has cut stands lower behind it".into());
            }
            found.push(Actor::going(look.file.clone(), timeline));
        }
    }
    said.insert(0, format!("{all} drive on the fields, in {} rows", points.len() / 2));
    (found, said)
}

fn there_of(stand: &Stand) -> [f64; 2] {
    there(stand, [0.0; 2])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::farm_rows::tests::LAYS;

    fn all_free(tiles: [i32; 2]) -> Free {
        let mut own = Free::new(LAYS, [0.0; 2], tiles);
        own.quarters.fill(true);
        own
    }

    #[test]
    fn each_has_its_own_rows() {
        assert_eq!(band(20, 0, 1), 0..20);
        assert_eq!([band(22, 0, 2), band(22, 1, 2)], [0..10, 10..22]);
        // Too few for all: each has them all.
        assert_eq!(band(4, 2, 3), 0..4);
    }

    #[test]
    fn it_goes_round_what_is_closed_at_right_angles() {
        let mut own = all_free([4, 4]);
        assert_eq!(way(&own, [0.5, 0.5], [3.5, 0.5]), Some(vec![[3.5, 0.5]]));
        for z in 0..8 {
            let at = own.at([8, z]).unwrap();
            own.quarters[at] = false;
        }
        let round = way(&own, [0.5, 0.5], [3.5, 0.5]).unwrap();
        let all: Vec<_> = [[0.5, 0.5]].iter().chain(&round).copied().collect();
        for own in all.windows(2) {
            assert!(own[0][0] == own[1][0] || own[0][1] == own[1][1], "{all:?}");
        }
        assert!(round.len() == 3 && round.iter().any(|own| own[1] > 2.0), "{round:?}");
        for x in 0..16 {
            let at = own.at([x, 8]).unwrap();
            own.quarters[at] = false;
        }
        assert_eq!(way(&own, [0.5, 0.5], [3.5, 0.5]), None);
    }

    #[test]
    fn only_what_hangs_together_stays() {
        let mut own = all_free([4, 1]);
        for z in 0..4 {
            let at = own.at([8, z]).unwrap();
            own.quarters[at] = false;
        }
        connected(&mut own, [0.0, 0.5]);
        assert!(own.is_free([7, 0]) && !own.is_free([9, 0]));
    }

    #[test]
    fn a_point_comes_back_from_an_object() {
        let stand = Stand { x: 3.0, z: -2.0, turn: 90.0, ..Stand::default() };
        let own = from_there(&stand, there(&stand, [0.25, 1.5]));
        assert!((own[0] - 0.25).abs() < 1e-9 && (own[1] - 1.5).abs() < 1e-9, "{own:?}");
    }

    #[test]
    fn inside_is_inside() {
        let own = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
        assert!(is_inside(&own, [1.0, 1.0]) && !is_inside(&own, [3.0, 1.0]));
    }
}
