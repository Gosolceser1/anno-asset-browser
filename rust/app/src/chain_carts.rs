//! The carts of a production chain (`chain_scene`): each takes a good from who makes it to who
//! needs it, is unloaded there, goes back empty and is loaded again.
//!
//! What they are, how often each look comes, how fast they go, how long they are loaded and what
//! they play standing and going, with a load and without one, is that of the game
//! (`anno_files::carts`), and so is how far beside the middle of a street they drive and how they
//! keep behind one another (`chain_traffic`). OURS: the way (`chain_ways`), that one cart serves one maker, that no two
//! begin at the same moment, and how long a cart of Anno 117 stands, whose files say no such time.
use std::collections::HashMap;

use anno_effects::chain_ride::{Ride, Stop};
use anno_files::cart_traffic::{self, Paces};
use anno_files::carts::{Cart, Look, To};
use anno_files::cfg::{Node, Place};
use anno_files::game::Game;
use anno_files::people::{Actor, Step, Timeline, Unit, UnitWays, stretched};
use anno_files::sequence::Sequences;
use anno_files::way_times::WayTimes;
use anno_files::whole_chain::Chains;

use crate::cast;
use crate::chain_tour::{Run, Tour};
use crate::chain_traffic::{self, Whole};
use crate::chain_ways::driven;
use crate::dice::Dice;

/// OURS, seconds: a cart of Anno 117 is loaded and unloaded so long.
const STANDS: [f64; 2] = [4.0, 4.0];

/// Where one maker's cart goes: by turns to each that takes the good. The ways are those of the
/// picture, x to the right.
pub struct Trip {
    /// The number of the building that sends it.
    pub maker: i64,
    pub ways: Vec<Vec<[f64; 2]>>,
    /// Its place in the list of the buildings, and that of who takes the good, for each way.
    pub from: usize,
    pub to: Vec<usize>,
}

/// The carts, where they are put, and what is to be said of them.
#[derive(Default)]
pub struct Carts {
    pub goes: Vec<(Actor, Place)>,
    pub said: Vec<String>,
    /// The way of the film camera with them.
    pub ride: Option<Ride>,
}

/// What a cart plays: standing empty, going empty, standing with a load, going with one.
pub type Plays = [Option<i64>; 4];

/// The sequences of the model *cfg* for those *numbers*: a model without those of a load plays the
/// ones without it, as in the game. None: it has none of them, and stays as it is.
fn plays(cfg: &str, numbers: [i64; 4], game: &Game) -> Plays {
    let text = game.bytes(&game.loaded_cfg(cfg)).unwrap_or_default();
    let all = Sequences::read(&Node::read(&String::from_utf8_lossy(&text))).all;
    let has: Vec<i64> = all.iter().map(|own| own.id).collect();
    fitting(numbers, &has)
}

fn fitting(numbers: [i64; 4], has: &[i64]) -> Plays {
    let [stands, goes, stands_full, goes_full] = numbers;
    let first = |all: &[i64]| all.iter().copied().find(|own| has.contains(own));
    [first(&[stands]), first(&[goes]), first(&[stands_full, stands]), first(&[goes_full, goes])]
}

/// One of the *looks* by how often each comes, for that *roll* of the dice.
pub fn picked(looks: &[Look], roll: u32) -> Option<&Look> {
    let all: f64 = looks.iter().map(|own| own.weight.max(0.0)).sum();
    let mut left = f64::from(roll) / (f64::from(u32::MAX) + 1.0) * all;
    let own = looks.iter().find(|own| {
        left -= own.weight.max(0.0);
        left < 0.0
    });
    own.or(looks.last())
}

/// The point of the picture in the game's own space, whose x goes the other way.
fn in_game([x, z]: [f64; 2]) -> [f64; 3] {
    [-x, 0.0, z]
}

pub fn far(one: [f64; 2], other: [f64; 2]) -> f64 {
    (one[0] - other[0]).hypot(one[1] - other[1])
}

/// What the cart does from the first loading to the next one, and where each step begins. *seconds*:
/// how long it takes for so many tiles. *aside*: how far beside the middle of the street it drives.
/// None: *units* knows no way through the points.
fn round(
    ways: &[Vec<[f64; 2]>],
    (units, unit): (&UnitWays, Unit),
    aside: f64,
    seconds: impl Fn(f64) -> f64,
    [loads, unloads]: [f64; 2],
    [stands, goes, stands_full, goes_full]: Plays,
) -> Option<Round> {
    let mut found = Vec::new();
    for way in ways {
        let (there, mut back) = (driven(way, aside), way.clone());
        back.reverse();
        let back = driven(&back, aside);
        // The game counts the tiles of the road from the first one to the last.
        let steps = way[1..]
            .windows(2)
            .map(|own| (own[1][0] - own[0][0]).abs() + (own[1][1] - own[0][1]).abs());
        let takes = seconds(steps.sum::<f64>().round());
        for (way, seconds, stands, goes) in
            [(&there, loads, stands, goes_full), (&back, unloads, stands_full, goes)]
        {
            let points: Vec<[f64; 3]> = way.iter().map(|own| in_game(*own)).collect();
            let [first, next] = *points.first_chunk()?;
            found.push((first, Step::Stands { seconds, sequence: stands }));
            // As in the game it looks along its way when it begins, and the time of the whole way
            // says how fast it goes: its place is the share of the time that is over.
            let yaw = (next[2] - first[2]).atan2(next[0] - first[0]);
            let speed = way.windows(2).map(|own| far(own[0], own[1])).sum::<f64>() / takes;
            let pieces = units.way(unit, &points, yaw, speed)?;
            let all = stretched(&pieces, (takes * 1000.0).round() as i64);
            found.extend(all.map(|piece| (piece.start, Step::Moves { piece, sequence: goes })));
        }
    }
    Some(found)
}

pub type Round = Vec<([f64; 3], Step)>;

/// The seconds that a step takes.
pub fn long(own: &([f64; 3], Step)) -> f64 {
    match own.1 {
        Step::Stands { seconds, .. } => seconds,
        Step::Goes { to, speed, .. } => (to[0] - own.0[0]).hypot(to[2] - own.0[2]) / speed,
        Step::Moves { piece, .. } => piece.ms as f64 / 1000.0,
    }
}

/// The ways of that *cart* with its load, by the seconds since its *round* begins.
fn runs(cart: usize, trip: &Trip, round: &Round) -> Vec<Run> {
    let (mut all, mut now, mut goes_on) = (Vec::<Vec<(f64, [f64; 2])>>::new(), 0.0, false);
    let at = |[x, _, z]: [f64; 3]| [-x, z];
    for own in round {
        let goes = matches!(own.1, Step::Moves { .. });
        if let Step::Moves { piece, .. } = own.1 {
            if !goes_on {
                all.push(vec![(now, at(piece.start))]);
            }
            let marks = all.last_mut();
            marks.into_iter().for_each(|all| all.push((now + long(own), at(piece.end))));
        }
        goes_on = goes;
        now += long(own);
    }
    // It goes there and back by turns.
    let there = all.into_iter().step_by(2).zip(&trip.to);
    there.map(|(marks, to)| Run { cart, from: trip.from, to: *to, marks }).collect()
}

/// The same round from another moment on: so many seconds after its beginning.
fn begun(mut round: Round, from: f64) -> Option<Timeline> {
    let (mut gone, mut first) = (0.0, 0);
    while first + 1 < round.len() && gone + long(&round[first]) <= from {
        gone += long(&round[first]);
        first += 1;
    }
    round.rotate_left(first);
    // What is left of this step comes first, and what is gone of it at the end.
    let (at, step) = *round.first()?;
    let done = from - gone;
    if done > 0.0 {
        match step {
            Step::Stands { seconds, sequence } => {
                round[0].1 = Step::Stands { seconds: seconds - done, sequence };
                round.push((at, Step::Stands { seconds: done, sequence }));
            }
            Step::Goes { to, speed, sequence } => {
                let share = done * speed / far([at[0], at[2]], [to[0], to[2]]);
                let here = std::array::from_fn(|axis| at[axis] + (to[axis] - at[axis]) * share);
                round[0].0 = here;
                round.push((at, Step::Goes { to: here, speed, sequence }));
            }
            Step::Moves { piece, sequence } => {
                let ms = (done * 1000.0).round() as i64;
                let part = |from: i64, until: i64| {
                    let piece = piece.part([from, until].map(|own| own as f64), until - from);
                    (piece.start, Step::Moves { piece, sequence })
                };
                round[0] = part(ms, piece.ms);
                round.push(part(0, ms));
            }
        }
    }
    let start = round.first()?.0;
    let steps: Vec<Step> = round.into_iter().map(|own| own.1).collect();
    // Whoever stands at first looks where it goes then.
    let yaw = steps.iter().find_map(|own| match own {
        Step::Goes { to, .. } if *to != start => Some((to[2] - start[2]).atan2(to[0] - start[0])),
        Step::Moves { piece, .. } => Some(piece.yaw),
        _ => None,
    })?;
    Timeline::of_steps(start, yaw, &steps)
}

/// A cart that was chosen for a *trip*.
struct Sent<'a> {
    trip: &'a Trip,
    look: &'a Look,
    speed: f64,
    stands: [f64; 2],
}

impl Sent<'_> {
    fn round(&self, times: &WayTimes, units: &UnitWays, aside: f64) -> Option<Round> {
        let seconds = |own| times.seconds(own, self.speed);
        round(&self.trip.ways, (units, self.look.unit?), aside, seconds, self.stands, PLACES)
    }
}

/// The places in `Plays`, in place of the sequences of a model.
const PLACES: Plays = [Some(0), Some(1), Some(2), Some(3)];

/// The *round* with `PLACES` as a model with these *plays* shows it.
fn shown(round: &Round, plays: Plays) -> Round {
    let of = |own: Option<i64>| own.and_then(|own| plays.get(own as usize).copied().flatten());
    let step = |own: &([f64; 3], Step)| match own.1 {
        Step::Stands { seconds, sequence } => {
            (own.0, Step::Stands { seconds, sequence: of(sequence) })
        }
        Step::Goes { to, speed, sequence } => {
            (own.0, Step::Goes { to, speed, sequence: of(sequence) })
        }
        Step::Moves { piece, sequence } => (own.0, Step::Moves { piece, sequence: of(sequence) }),
    };
    round.iter().map(step).collect()
}

/// Puts in place of each of the *rounds* what is left of it when all drive together.
fn keep_apart(paces: &Paces, rounds: &mut [Round], froms: &[f64]) -> Vec<Whole> {
    let cart = |(round, from): (&mut Round, &f64)| chain_traffic::Cart {
        round: std::mem::take(round),
        from: *from,
    };
    let carts: Vec<chain_traffic::Cart> = rounds.iter_mut().zip(froms).map(cart).collect();
    let mut all = chain_traffic::together(paces, &carts);
    rounds.iter_mut().zip(&mut all).for_each(|(own, all)| *own = std::mem::take(&mut all.round));
    all
}

/// The carts of all these *trips* of the *chains* in the region with that `RegionID`. *stops*: all
/// buildings, for the film camera.
pub fn of(game: &Game, chains: &Chains, region: &str, trips: &[Trip], stops: &[Stop]) -> Carts {
    let mut found = Carts::default();
    let (Some(numbers), Some(size)) = (chains.carts.sequences(), chains.carts.size()) else {
        found.said.extend(chains.carts.lost.iter().map(|own| format!("NOT DRAWN: carts: {own}")));
        return found;
    };
    let times = match WayTimes::read(game) {
        Ok(own) => own,
        Err(why) => {
            found.said.push(format!("NOT DRAWN: carts: {why}"));
            return found;
        }
    };
    let Some(units) = cast::units(game) else { return found };
    let Some(aside) = cart_traffic::aside(game) else {
        let why = "how far beside the middle of a street the game drives";
        found.said.push(format!("NOT DRAWN: carts: NOT FOUND: {why}"));
        return found;
    };
    let mut dice: HashMap<i64, Dice> = HashMap::new();
    let (mut ours, mut sent, mut rounds) = (false, Vec::new(), Vec::<Round>::new());
    for trip in trips {
        let missing = |why: &str| format!("NOT DRAWN: the cart of building {}: {why}", trip.maker);
        let Some(Cart { own, speed, waits, looks, .. }) =
            chains.carts.of(trip.maker, region, To::Consumer, false)
        else {
            found.said.push(missing("the game sends none"));
            continue;
        };
        let dice = dice.entry(trip.maker).or_insert_with(|| Dice::of(&own.name));
        let Some(look) = picked(looks, dice.roll()) else {
            found.said.push(missing("this region has no vehicle for it"));
            continue;
        };
        let Some(speed) = speed.filter(|own| *own > 0.0) else {
            found.said.push(missing("its asset names no speed"));
            continue;
        };
        let own = Sent { trip, look, speed, stands: waits.unwrap_or(STANDS) };
        let Some(round) = own.round(&times, &units, aside) else {
            found.said.push(missing("it has no way"));
            continue;
        };
        ours |= waits.is_none();
        sent.push(own);
        rounds.push(round);
    }
    let mut runs: Vec<Run> = sent
        .iter()
        .zip(&rounds)
        .enumerate()
        .flat_map(|(at, own)| runs(at, own.0.trip, own.1))
        .collect();
    let tour = Tour::of(stops.len(), &runs);
    let begins: HashMap<usize, f64> =
        tour.0.iter().map(|(number, since)| (runs[*number].cart, *since)).collect();
    let from = |(number, round): (usize, &Round)| {
        let all: f64 = round.iter().map(long).sum();
        // No two begin alike, but those with which the camera goes wait for each other.
        let spread = all * number as f64 / sent.len() as f64;
        begins.get(&number).map_or(spread, |own| (-own).rem_euclid(all))
    };
    let froms: Vec<f64> = rounds.iter().enumerate().map(from).collect();
    match Paces::read(game) {
        Ok(None) => (), // no cart of this game knows of another
        Err(why) => found.said.push(why),
        Ok(Some(paces)) => {
            let all = keep_apart(&paces, &mut rounds, &froms);
            for (number, since) in &tour.0 {
                let cart = runs[*number].cart;
                // A cart's ways are there and back by turns, and its runs those with a load.
                let before = runs[..*number].iter().filter(|own| own.cart == cart).count();
                let (own, from) = (&all[cart], froms[cart]);
                let round = ((since + from) / own.takes).round() as usize;
                let at = (round * own.of_each + 2 * before) % own.ways.len().max(1);
                if let Some(way) = own.ways.get(at) {
                    let picture = way.iter().map(|(now, [x, z])| (*now, [-x, *z]));
                    runs[*number].marks = picture.collect();
                }
            }
        }
    }
    let mounts = cast::mounts(game);
    for (number, own) in sent.iter().enumerate() {
        let goes = |cfg: &str| {
            let round = shown(&rounds[number], plays(cfg, numbers, game));
            begun(round, froms[number]).map(|own| own.sized(size))
        };
        let file = &own.look.file;
        let Some(timeline) = goes(file) else {
            found.said.push(format!("NOT DRAWN: {file}: it has no way"));
            continue;
        };
        if let Some(mounts) = &mounts {
            let pulled = mounts.pulled(file, game);
            found.said.extend(pulled.notes.iter().map(|own| format!("NOT DRAWN: {own}")));
            for own in pulled.all {
                let [x, _, z] = own.place.position.map(|own| own * size);
                let Some(timeline) = goes(&own.cfg) else { continue };
                let behind = timeline.behind([x, z]);
                found.goes.push((Actor::going(own.cfg, behind), Place::default()));
            }
        }
        found.goes.push((Actor::going(file.clone(), timeline), Place::default()));
    }
    found.ride = tour.ride(stops, &runs);
    let many = trips.len();
    let how = "as long on their way as the game says for its first road";
    found.said.insert(0, format!("{many} makers send a cart, {how}"));
    if ours {
        let [loads, unloads] = STANDS;
        let how = format!("{loads} s to load and {unloads} s to unload are ours");
        found.said.push(format!("NOT FOUND: how long a cart stands: {how}"));
    }
    found.said.dedup();
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const NUMBERS: [i64; 4] = [1000, 2000, 6000, 6001];

    #[test]
    fn a_model_without_a_load_plays_what_it_has() {
        let all = [Some(1000), Some(2000), Some(6000), Some(6001)];
        assert_eq!(fitting(NUMBERS, &NUMBERS), all);
        let bare = [Some(1000), Some(2000), Some(1000), Some(2000)];
        assert_eq!(fitting(NUMBERS, &[1000, 2000]), bare);
        assert_eq!(fitting(NUMBERS, &[]), [None; 4]);
    }

    #[test]
    fn each_look_comes_as_often_as_its_weight_says() {
        let look = |guid: i64, weight: f64| Look { guid, file: String::new(), weight, unit: None };
        let all = [look(1, 1.0), look(2, 0.0), look(3, 3.0)];
        let rolls = (0..1000).map(|own| own * (u32::MAX / 1000));
        let mut many = [0; 4];
        rolls.for_each(|own| many[picked(&all, own).unwrap().guid as usize] += 1);
        assert!((240..=260).contains(&many[1]) && many[2] == 0, "{many:?}");
        assert!(picked(&[], 7).is_none());
    }

    /// A round of the carts of both games.
    fn rounds(loads: [f64; 2]) -> Vec<Round> {
        let folders = std::env::var("ANNO_GAMES").unwrap();
        let way = [vec![[0.0, 0.0], [0.0, 1.5], [6.0, 1.5], [6.0, 0.0]]];
        let of = |own: &str| {
            let units = UnitWays::read(&Game::open(own.as_ref()).unwrap()).unwrap();
            let plays = fitting(NUMBERS, &NUMBERS);
            round(&way, (&units, Unit::Vehicle), 0.25, |own| own / 2.0, loads, plays).unwrap()
        };
        folders.split(';').map(of).collect()
    }

    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn a_cart_brings_the_good_and_comes_back_empty() {
        for round in rounds([20.0, 10.0]) {
            let (mut stands, mut last) = (Vec::new(), None::<[f64; 3]>);
            for (from, step) in &round {
                let is_there = |own: [f64; 3]| far([own[0], own[2]], [from[0], from[2]]) < 1e-6;
                assert!(last.is_none_or(is_there), "it goes on where it was");
                last = Some(*from);
                match *step {
                    Step::Stands { seconds, sequence } => stands.push((*from, seconds, sequence)),
                    Step::Goes { .. } => panic!("it turns at once"),
                    Step::Moves { piece, sequence } => {
                        let is_full = stands.len() == 1;
                        assert_eq!(sequence, Some(if is_full { 6001 } else { 2000 }));
                        last = Some(piece.end);
                    }
                }
            }
            // x goes the other way in the game.
            let (home, there) = ([-0.0, 0.0, 0.0], [-6.0, 0.0, 0.0]);
            assert_eq!(stands, [(home, 20.0, Some(1000)), (there, 10.0, Some(6000))]);
            let last = last.unwrap();
            assert!(far([last[0], last[2]], [0.0; 2]) < 1e-6);
            let all: f64 = round.iter().map(long).sum();
            // The 7.5 tiles of its road count as 8 in the game: 4 s each way.
            assert!((all - 38.0).abs() < 1e-6, "{all}");
        }
    }

    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn a_round_can_begin_at_any_moment() {
        for round in rounds([1.0, 1.0]) {
            let all: f64 = round.iter().map(long).sum();
            let whole = begun(round.clone(), 0.0).unwrap();
            for from in [0.0, 0.4, 1.0, 2.7, 4.1, all - 0.01] {
                let own = begun(round.clone(), from).unwrap();
                for step in 0..40 {
                    let now = f64::from(step) * all / 40.0;
                    let ([x, _, z], [a, _, b]) =
                        (own.place(now).position, whole.place(now + from).position);
                    assert!(far([x, z], [a, b]) < 0.03, "{from} {now}");
                }
            }
        }
        assert!(begun(Vec::new(), 0.0).is_none());
    }
}
