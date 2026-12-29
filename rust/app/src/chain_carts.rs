//! The carts of a production chain (`chain_scene`): each takes a good from who makes it to who
//! needs it, is unloaded there, goes back empty and is loaded again.
//!
//! What they are, how often each look comes, how fast they go, how long they are loaded and what
//! they play standing and going, with a load and without one, is that of the game
//! (`anno_files::carts`). OURS: the way (`chain_ways`), that one cart serves one maker, that no two
//! begin at the same moment, and how long a cart of Anno 117 stands, whose files say no such time.
use std::collections::HashMap;

use anno_files::carts::{Cart, Look, To};
use anno_files::cfg::{Node, Place};
use anno_files::game::Game;
use anno_files::people::{Actor, Step, Timeline};
use anno_files::sequence::Sequences;
use anno_files::whole_chain::Chains;

use crate::cast;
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
}

/// The carts, where they are put, and what is to be said of them.
#[derive(Default)]
pub struct Carts {
    pub goes: Vec<(Actor, Place)>,
    pub said: Vec<String>,
}

/// What a cart plays: standing empty, going empty, standing with a load, going with one.
type Plays = [Option<i64>; 4];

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

/// What the cart does from the first loading to the next one, and where each step begins.
fn round(
    ways: &[Vec<[f64; 2]>],
    speed: f64,
    [loads, unloads]: [f64; 2],
    [stands, goes, stands_full, goes_full]: Plays,
) -> Vec<([f64; 3], Step)> {
    let mut found = Vec::new();
    for way in ways {
        let (there, mut back) = (driven(way), way.clone());
        back.reverse();
        let back = driven(&back);
        for (way, seconds, stands, goes) in
            [(&there, loads, stands, goes_full), (&back, unloads, stands_full, goes)]
        {
            let Some(&first) = way.first() else { continue };
            found.push((in_game(first), Step::Stands { seconds, sequence: stands }));
            found.extend(way.windows(2).map(|own| {
                let to = in_game(own[1]);
                (in_game(own[0]), Step::Goes { to, speed, sequence: goes })
            }));
        }
    }
    found
}

/// The same round from another moment on: cart *number* of so *many*.
fn begun(mut round: Vec<([f64; 3], Step)>, number: usize, many: usize) -> Option<Timeline> {
    let long = |own: &([f64; 3], Step)| match own.1 {
        Step::Stands { seconds, .. } => seconds,
        Step::Goes { to, speed, .. } => (to[0] - own.0[0]).hypot(to[2] - own.0[2]) / speed,
    };
    let all: f64 = round.iter().map(long).sum();
    let (from, mut gone) = (all * number as f64 / many.max(1) as f64, 0.0);
    let first = round.iter().position(|own| {
        gone += long(own);
        gone > from
    });
    round.rotate_left(first.unwrap_or(0));
    let start = round.first()?.0;
    let steps: Vec<Step> = round.into_iter().map(|own| own.1).collect();
    // Whoever stands at first looks where it goes then.
    let next = steps.iter().find_map(|own| match own {
        Step::Goes { to, .. } if *to != start => Some(*to),
        _ => None,
    })?;
    let yaw = (next[2] - start[2]).atan2(next[0] - start[0]);
    Timeline::of_steps(start, yaw, &steps)
}

/// The carts of all these *trips* of the *chains* in the region with that `RegionID`.
pub fn of(game: &Game, chains: &Chains, region: &str, trips: &[Trip]) -> Carts {
    let mut found = Carts::default();
    let (Some(numbers), Some(size)) = (chains.carts.sequences(), chains.carts.size()) else {
        found.said.extend(chains.carts.lost.iter().map(|own| format!("NOT DRAWN: carts: {own}")));
        return found;
    };
    let mounts = cast::mounts(game);
    let mut dice: HashMap<i64, Dice> = HashMap::new();
    let mut ours = false;
    for (number, trip) in trips.iter().enumerate() {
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
        ours |= waits.is_none();
        let goes = |cfg: &str| {
            let plays = plays(cfg, numbers, game);
            let round = round(&trip.ways, speed, waits.unwrap_or(STANDS), plays);
            begun(round, number, trips.len()).map(|own| own.sized(size))
        };
        let Some(timeline) = goes(&look.file) else {
            found.said.push(missing("it has no way"));
            continue;
        };
        if let Some(mounts) = &mounts {
            let pulled = mounts.pulled(&look.file, game);
            found.said.extend(pulled.notes.iter().map(|own| format!("NOT DRAWN: {own}")));
            for own in pulled.all {
                let [x, _, z] = own.place.position.map(|own| own * size);
                let Some(timeline) = goes(&own.cfg) else { continue };
                let behind = timeline.behind([x, z]);
                found.goes.push((Actor::going(own.cfg, behind), Place::default()));
            }
        }
        found.goes.push((Actor::going(look.file.clone(), timeline), Place::default()));
    }
    let many = trips.len();
    let how = "as fast as the game says for a way without a road's factor";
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
        let look = |guid: i64, weight: f64| Look { guid, file: String::new(), weight };
        let all = [look(1, 1.0), look(2, 0.0), look(3, 3.0)];
        let rolls = (0..1000).map(|own| own * (u32::MAX / 1000));
        let mut many = [0; 4];
        rolls.for_each(|own| many[picked(&all, own).unwrap().guid as usize] += 1);
        assert!((240..=260).contains(&many[1]) && many[2] == 0, "{many:?}");
        assert!(picked(&[], 7).is_none());
    }

    #[test]
    fn a_cart_brings_the_good_and_comes_back_empty() {
        let way = vec![[0.0, 0.0], [0.0, 1.5], [6.0, 1.5], [6.0, 0.0]];
        let round = round(&[way], 2.0, [20.0, 10.0], fitting(NUMBERS, &NUMBERS));
        let (mut stands, mut last) = (Vec::new(), None);
        for (from, step) in &round {
            assert!(last.is_none_or(|own| own == *from), "it goes on where it was");
            last = Some(*from);
            match *step {
                Step::Stands { seconds, sequence } => stands.push((*from, seconds, sequence)),
                Step::Goes { to, sequence, .. } => {
                    let is_full = stands.len() == 1;
                    assert_eq!(sequence, Some(if is_full { 6001 } else { 2000 }));
                    last = Some(to);
                }
            }
        }
        // x goes the other way in the game.
        let (home, there) = ([-0.0, 0.0, 0.0], [-6.0, 0.0, 0.0]);
        assert_eq!(stands, [(home, 20.0, Some(1000)), (there, 10.0, Some(6000))]);
        assert_eq!(last, Some(home));
    }

    #[test]
    fn two_carts_do_not_begin_at_the_same_moment() {
        let way = vec![[0.0, 0.0], [0.0, 1.5], [6.0, 1.5], [6.0, 0.0]];
        let round = round(&[way], 2.0, [1.0, 1.0], fitting(NUMBERS, &NUMBERS));
        let own = |number| begun(round.clone(), number, 2).unwrap().start().position;
        assert_ne!(own(0), own(1));
        assert!(begun(Vec::new(), 0, 1).is_none());
    }
}
