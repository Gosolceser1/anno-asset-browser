//! Small things that stand far from what they go with: the posts and pots of a pergola beside
//! a house that is one mesh with it, a pot on a chimney whose chunk is another one. On a chunk of the wall they would swing through the air when
//! that tips over, so in a show that lets it fall they fall on their own, those at one place
//! together. So does what is far broader than what it is on, like the roof of a stall that is one
//! mesh with a beam: it would stand on its edge when the beam rolls over. And like the rim around a
//! chimney, whose middle is on one stone of it: it would swing out with that and stay in the air.
use std::collections::BTreeMap;

use crate::shape::Block;

const FAR: f64 = 0.02; // of the scene's size: what is further from its piece stands on its own
const BROAD: f64 = 0.08; // of that size: what is wider, and so many
const TIMES: f64 = 3.0; // times as wide as what it is on, does not hang on that
const HOOP: f64 = 0.05; // of that size: what is wider and by so much longer than the chunk
const LONGER: f64 = 2.0; // it is on, and so many times as long, does not hang on that either
const PLACE: f64 = 0.05; // of that size: so wide is one place
const WIDER: f64 = 1.5; // times, until there are no more of them
const MOST: usize = 128; // than that
const COMPACT: f64 = 1.3; // times the longest of them: so long the box around things may be

/// A small thing: its *number*, the piece it goes with, and its box.
#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub number: usize,
    pub host: usize,
    pub block: Block,
    /// That of what it stands on, a table say, or its own: the two fall together.
    pub base: Block,
}

/// Things that fall together, and the piece whose fall sets them free.
#[derive(Clone, Debug, PartialEq)]
pub struct Outlying {
    pub host: usize,
    pub block: Block,
    pub things: Vec<usize>,
}

/// What a thing goes with, and whether that is one chunk of a broken piece.
#[derive(Clone, Copy, Debug)]
pub struct On {
    pub block: Block,
    pub is_chunk: bool,
}

/// What it goes with does not fall.
pub struct Stays;

/// How far *own* is from *other*, the longest of its ways there along one side.
fn gap(own: &Block, other: &Block) -> f64 {
    (0..3)
        .map(|axis| (own.low[axis] - other.high[axis]).max(other.low[axis] - own.high[axis]))
        .fold(0.0, f64::max)
}

/// How wide it is: the middle one of its three sides, a beam is as thin as its second.
fn width(own: &Block) -> f64 {
    let mut sides: [f64; 3] = std::array::from_fn(|axis| own.high[axis] - own.low[axis]);
    sides.sort_by(f64::total_cmp);
    sides[1]
}

/// The box around both.
fn around(one: &Block, other: &Block) -> Block {
    Block {
        low: std::array::from_fn(|axis| one.low[axis].min(other.low[axis])),
        high: std::array::from_fn(|axis| one.high[axis].max(other.high[axis])),
    }
}

/// The *broad* ones, those that touch each other together, with all of *things* that is on them.
fn roofs(broad: Vec<Thing>, things: &[Thing]) -> Vec<Outlying> {
    let mut found: Vec<Outlying> = Vec::new();
    for own in broad {
        let mut all = Outlying { host: own.host, block: own.block, things: vec![own.number] };
        while let Some(at) =
            found.iter().position(|one| one.host == all.host && gap(&one.block, &all.block) <= 0.0)
        {
            let one = found.swap_remove(at);
            all.block = around(&all.block, &one.block);
            all.things.extend(one.things);
        }
        found.push(all);
    }
    for own in &mut found {
        let is_on = |thing: &&Thing| {
            let at = thing.base.middle();
            let is_in = |axis| own.block.low[axis] <= at[axis] && at[axis] <= own.block.high[axis];
            thing.host == own.host && (0..3).all(is_in) && !own.things.contains(&thing.number)
        };
        let more: Vec<usize> = things.iter().filter(is_on).map(|own| own.number).collect();
        own.things.extend(more);
        own.things.sort_unstable();
    }
    found
}

/// The box of somebody, as wide as high: that of one mesh with all the places where they can be is
/// mostly air, and what falls would come to lie on it.
pub fn one_person(own: &Block) -> Block {
    let sides = [0, 1, 2].map(|axis| own.high[axis] - own.low[axis]);
    let half = 0.5 * sides.into_iter().fold(f64::INFINITY, f64::min);
    let middle = own.middle();
    Block { low: middle.map(|at| at - half), high: middle.map(|at| at + half) }
}

/// The *blocks* of the pieces as they lie on the ground: a beam that falls with *things* across it
/// is as broad as those, but not thicker. By itself it would roll onto its side, and they would
/// stand up like a fence. *beside*: what falls on its own; *is_beam*: what falls in one piece.
pub fn carried(
    blocks: &[Block],
    things: impl Iterator<Item = Thing>,
    beside: &[Outlying],
    is_beam: impl Fn(usize) -> bool,
) -> Vec<Block> {
    let mut found = blocks.to_vec();
    for own in things {
        let is_alone = beside.iter().any(|one| one.things.contains(&own.number));
        if let Some(block) = found.get_mut(own.host).filter(|_| !is_alone && is_beam(own.host)) {
            let all = around(block, &own.block);
            for axis in [0, 2] {
                (block.low[axis], block.high[axis]) = (all.low[axis], all.high[axis]);
            }
        }
    }
    for (own, was) in found.iter_mut().zip(blocks) {
        if width(own) <= TIMES * width(was) {
            *own = *was;
        }
    }
    found
}

/// Those of the *things* that are not on what they go with. *on*: the box of the chunk, or of the
/// whole piece, that one would go with, None: nothing is seen of that; Err: it does not fall.
pub fn outlying(
    things: impl Iterator<Item = Thing>,
    on: impl Fn(&Thing) -> Result<Option<On>, Stays>,
    size: f64,
) -> Vec<Outlying> {
    let is_far = |own: &Thing| {
        on(own).is_ok_and(|at| at.is_none_or(|at| gap(&own.base, &at.block) > FAR * size))
    };
    let is_broad = |own: &Thing| {
        let wide = width(&own.block);
        let hangs = |at: On| {
            let longer = |axis: usize| {
                let long = |own: &Block| own.high[axis] - own.low[axis];
                let (own, chunk) = (long(&own.block), long(&at.block));
                own > LONGER * chunk && own - chunk > HOOP * size
            };
            wide > BROAD * size && wide > TIMES * width(&at.block)
                || at.is_chunk && wide > HOOP * size && [0, 2].into_iter().any(longer)
        };
        on(own).is_ok_and(|at| at.is_some_and(hangs))
    };
    let all: Vec<Thing> = things.collect();
    let roofs = roofs(all.iter().filter(|own| is_broad(own)).copied().collect(), &all);
    let is_taken = |own: &Thing| roofs.iter().any(|roof| roof.things.contains(&own.number));
    let things: Vec<Thing> = all.into_iter().filter(|own| !is_taken(own) && is_far(own)).collect();
    let mut wide = PLACE * size;
    loop {
        let mut places: BTreeMap<(usize, [i64; 3], usize), Outlying> = BTreeMap::new();
        for own in &things {
            let at = own.base.middle().map(|own| (own / wide).floor() as i64);
            // A long pole does not make a box with what is beside it that is mostly air.
            let fits = |place: &Outlying| {
                let longest = place.block.diagonal().max(own.block.diagonal());
                around(&place.block, &own.block).diagonal() <= (COMPACT * longest).max(wide)
            };
            let is_free = |&number: &usize| places.get(&(own.host, at, number)).is_none_or(fits);
            let number = (0..).find(is_free).unwrap_or(0);
            let place = places.entry((own.host, at, number)).or_insert_with(|| Outlying {
                host: own.host,
                block: own.block,
                things: Vec::new(),
            });
            for axis in 0..3 {
                place.block.low[axis] = place.block.low[axis].min(own.block.low[axis]);
                place.block.high[axis] = place.block.high[axis].max(own.block.high[axis]);
            }
            place.things.push(own.number);
        }
        // With one place for each piece it cannot get less.
        if places.len() <= MOST || wide > 4.0 * size {
            return roofs.into_iter().chain(places.into_values()).take(MOST).collect();
        }
        wide *= WIDER;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::Way;

    fn whole(block: Block) -> On {
        On { block, is_chunk: false }
    }

    fn thing(number: usize, x: f64) -> Thing {
        let block = Block { low: [x, 0.0, 0.0], high: [x + 0.2, 1.0, 0.2] };
        Thing { number, host: 0, block, base: block }
    }

    #[test]
    fn the_roof_of_a_stall_does_not_hang_on_a_beam() {
        let beam = Block { low: [0.0, 2.0, 0.0], high: [6.0, 2.1, 0.1] };
        let part = |number: usize, low: Way, high: Way| {
            let block = Block { low, high };
            Thing { number, host: 0, block, base: block }
        };
        let things = [
            part(1, [5.0, 2.0, 0.0], [6.5, 2.5, 1.5]),
            part(2, [5.1, 1.9, 0.1], [6.4, 2.1, 1.4]),
            part(3, [5.5, 2.3, 0.5], [5.6, 2.4, 0.6]), // a tile on it
            part(4, [1.0, 1.8, 0.0], [2.0, 2.3, 0.4]), // leaves on the beam
        ];
        let found = outlying(things.into_iter(), |_| Ok(Some(whole(beam))), 10.0);
        assert_eq!(found.iter().map(|own| &own.things).collect::<Vec<_>>(), [&vec![1, 2, 3]]);
        assert_eq!((found[0].block.low[1], found[0].block.high[1]), (1.9, 2.5));
        let wall = Block { low: [0.0; 3], high: [6.0, 3.0, 0.3] };
        assert!(outlying(things.into_iter(), |_| Ok(Some(whole(wall))), 10.0).is_empty());
        assert!(outlying(things.into_iter(), |_| Err(Stays), 10.0).is_empty());
    }

    #[test]
    fn the_rim_of_a_chimney_does_not_swing_with_one_stone_of_it() {
        // Sizes of `residence_tier02_01` of Anno 1800, in parts of the whole building.
        let block = Block { low: [0.18, 0.37, 0.04], high: [0.244, 0.44, 0.088] };
        let stone = On { block, is_chunk: true };
        let part = |number: usize, low: Way, high: Way| {
            let block = Block { low, high };
            Thing { number, host: 0, block, base: block }
        };
        let rim = part(1, [0.18, 0.43, 0.035], [0.25, 0.445, 0.17]);
        let bit = part(2, [0.19, 0.41, 0.05], [0.22, 0.425, 0.09]);
        let found = outlying([rim, bit].into_iter(), |_| Ok(Some(stone)), 1.0);
        assert_eq!(found.iter().map(|own| &own.things).collect::<Vec<_>>(), [&vec![1]]);
        let all = |_: &Thing| Ok(Some(whole(block)));
        assert!(outlying([rim, bit].into_iter(), all, 1.0).is_empty(), "on the whole of it");
    }

    #[test]
    fn somebody_is_no_wider_than_high() {
        // A row of the audience of `theatre_01` of Anno 117: one mesh, 0.2 of the building wide.
        let row = Block { low: [-0.1, 0.1, 0.0], high: [0.1, 0.14, 0.1] };
        let own = one_person(&row);
        let sides = [0, 1, 2].map(|axis| own.high[axis] - own.low[axis]);
        assert!(sides.iter().all(|own| (own - 0.04).abs() < 1e-9), "{sides:?}");
        assert_eq!(own.middle(), row.middle());
    }

    #[test]
    fn a_long_pole_makes_no_box_of_air_with_what_is_beside_it() {
        let part = |number: usize, low: Way, high: Way| {
            let block = Block { low, high };
            Thing { number, host: 0, block, base: block }
        };
        // Two poles that cross in one place, and a pot at the first one.
        let things = [
            part(1, [0.0, 0.0, 0.01], [0.4, 0.01, 0.02]),
            part(2, [0.2, 0.0, -0.2], [0.21, 0.01, 0.22]),
            part(3, [0.21, 0.0, 0.01], [0.23, 0.02, 0.03]),
        ];
        let found = outlying(things.into_iter(), |_| Ok(None), 1.0);
        assert_eq!(
            found.iter().map(|own| &own.things).collect::<Vec<_>>(),
            [&vec![1, 3], &vec![2]]
        );
    }

    #[test]
    fn a_beam_is_as_broad_as_what_lies_across_it() {
        let beam = Block { low: [0.0, 2.0, 0.0], high: [6.0, 2.1, 0.05] };
        let wall = Block { low: [0.0; 3], high: [6.0, 3.0, 1.0] };
        let across = |number: usize, host: usize, x: f64| {
            let block = Block { low: [x, 2.1, -0.4], high: [x + 0.1, 2.2, 0.4] };
            Thing { number, host, block, base: block }
        };
        let things = [across(2, 0, 1.0), across(3, 0, 5.0), across(4, 1, 1.0)];
        let own = carried(&[beam, wall], things.into_iter(), &[], |_| true);
        assert_eq!((own[0].low, own[0].high), ([0.0, 2.0, -0.4], [6.0, 2.1, 0.4]));
        assert_eq!(own[1], wall, "broad enough by itself");
        assert_eq!(carried(&[beam], things.into_iter(), &[], |_| false), [beam], "it stays");
        let alone = Outlying { host: 0, block: beam, things: vec![2, 3] };
        assert_eq!(carried(&[beam], things.into_iter(), &[alone], |_| true), [beam]);
    }

    #[test]
    fn what_stands_far_from_its_wall_falls_on_its_own() {
        let wall = [Block { low: [0.0; 3], high: [4.0, 3.0, 0.3] }];
        let things = [thing(1, 4.1), thing(2, 8.0), thing(3, 8.25), thing(4, 12.0)];
        let on = |own: &Thing| wall.get(own.host).map(|own| Some(whole(*own))).ok_or(Stays);
        let found = outlying(things.into_iter(), on, 10.0);
        let numbers: Vec<_> = found.iter().map(|own| own.things.clone()).collect();
        assert_eq!(numbers, [vec![2, 3], vec![4]]);
        assert_eq!((found[0].block.low[0], found[0].block.high[0]), (8.0, 8.45));
        assert!(outlying(things.into_iter(), |_| Err(Stays), 10.0).is_empty());
        let found = outlying(things.into_iter().take(1), |_| Ok(None), 10.0);
        assert_eq!(found[0].things, [1], "on a chunk with nothing in it");
        let many = (0..500).map(|own| thing(own, 6.0 + 3.0 * own as f64));
        let found = outlying(many, on, 10.0);
        assert!(!found.is_empty() && found.len() <= MOST);
    }
}
