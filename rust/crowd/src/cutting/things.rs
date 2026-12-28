//! The small things of a model, numbered after its pieces: a basket on a wall
//! (app/small_things.py).
use std::collections::HashMap;

use super::room::{Ends, around, diagonal, middle, sort_by_size};
use crate::woven::{self, Alike};

/// Of the part's diagonal: a smaller bit stays with its piece.
pub const LEAST: f64 = 0.005;
/// Of the part's diagonal: larger bits stay the pieces that they are.
pub const WOVEN: f64 = 0.1;
/// Things of one model; the largest get a number.
const MOST: usize = 6000;
/// The picking has two bytes for a piece or a thing.
const NUMBERS: usize = (1 << 16) - 2;
/// Bits can be one thing from this share of the larger one's diagonal on, and are when so much
/// of the smaller one's room is shared; even flat ones count as this thick.
const ALIKE: Alike = Alike { size: 0.4, shared: 0.5, thick: 0.01 };

/// Of the model's size: so near to a table top is on it.
const NEAR: f64 = 0.002;
/// So many times as large at the most is what something lies in, not under.
const BOWL: f64 = 8.0;

pub struct Thing {
    pub room: Ends,
    pub triangles: Vec<u32>,
    /// The piece that it goes with.
    pub piece: usize,
    /// The number of the thing that this one is, drawn again on another piece.
    pub like: Option<usize>,
    /// The room of what it stands on, a table say, or its own: where that goes, it goes.
    pub base: Ends,
}

/// *bits* on one *piece*, with those in one that share their room.
pub fn joined(mut bits: Vec<Thing>, piece: usize) -> Option<Vec<Thing>> {
    bits.sort_by(|one, two| one.room[0].total_cmp(&two.room[0]));
    let boxes: Vec<Ends> = bits.iter().map(|bit| bit.room).collect();
    let sizes: Vec<f64> = boxes.iter().map(diagonal).collect();
    let mut groups = vec![0; bits.len()];
    woven::join(&boxes, &sizes, &ALIKE, &mut groups)?;
    let mut found: Vec<Thing> = Vec::new();
    let mut places: HashMap<u32, usize> = HashMap::new();
    for (bit, group) in bits.into_iter().zip(groups) {
        let place = *places.entry(group).or_insert(found.len());
        if let Some(own) = found.get_mut(place) {
            own.room = around([&own.room, &bit.room])?;
            own.triangles.extend(bit.triangles);
        } else {
            found.push(Thing { piece, ..bit });
        }
    }
    found.iter_mut().for_each(|own| own.base = own.room);
    Some(found)
}

/// The *people* before the others, the largest first, as many as get a number after those of the
/// *pieces*.
pub fn numbered(mut people: Vec<Thing>, mut others: Vec<Thing>, pieces: usize) -> Vec<Thing> {
    sort_by_size(&mut people, |own| diagonal(&own.room));
    sort_by_size(&mut others, |own| diagonal(&own.room));
    people.extend(others);
    people.truncate(MOST.min(NUMBERS.saturating_sub(pieces)));
    people
}

/// Find out what each of the *things*, all of a model of that *size*, stands on; the first
/// *people* of them carry nothing. The *tiny* bits that lie on one or in it become part of it.
pub fn settle(things: &mut [Thing], tiny: Vec<Thing>, people: usize, size: f64) {
    let near = NEAR * size;
    let mut order: Vec<usize> = (people.min(things.len())..things.len()).collect();
    order.sort_by(|&a, &b| things[a].room[0].total_cmp(&things[b].room[0]));
    let lows: Vec<f64> = order.iter().map(|&own| things[own].room[0]).collect();
    let widest = order.iter().map(|&own| things[own].room[3] - things[own].room[0]);
    let widest = widest.fold(0.0, f64::max);
    // What carries that room: the one whose top, or whose inside, is nearest to its underside.
    let carrier = |own: &Thing, things: &[Thing]| {
        let [x, _, z] = middle(&own.room);
        let long = diagonal(&own.room);
        let first = lows.partition_point(|&low| low < x - widest - near);
        let last = lows.partition_point(|&low| low <= x + near);
        let step = |&other: &usize| {
            let it = &things[other];
            let ([left, low, back, right, high, front], its) = (it.room, diagonal(&it.room));
            let is_over = it.piece == own.piece
                && its > long
                && (left - near..=right + near).contains(&x)
                && (back - near..=front + near).contains(&z);
            let step = (own.room[1] - high).abs();
            let is_in =
                own.room[1] >= low - near && own.room[4] <= high + long && its < BOWL * long;
            (is_over && (step <= near || is_in)).then_some((step, other))
        };
        let all = order.get(first..last.max(first))?.iter().filter_map(step);
        all.min_by(|one, two| one.0.total_cmp(&two.0)).map(|own| own.1)
    };
    let on: Vec<Option<usize>> = things.iter().map(|own| carrier(own, things)).collect();
    for own in 0..things.len() {
        // Each stands on a larger one: that ends.
        let mut last = own;
        while let Some(next) = on[last] {
            last = next;
        }
        things[own].base = things[last].room;
    }
    let bits: Vec<_> =
        tiny.into_iter().filter_map(|own| Some((carrier(&own, things)?, own))).collect();
    for (at, own) in bits {
        things[at].triangles.extend(own.triangles);
    }
}

/// Whether there is a number left when there are *many* pieces and things.
pub fn is_room(many: usize) -> bool {
    many < NUMBERS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bowl_goes_with_its_table_and_the_fruit_with_the_bowl() {
        let thing = |room: Ends, triangle: u32, piece: usize| Thing {
            room,
            triangles: vec![triangle],
            piece,
            like: None,
            base: room,
        };
        let table = [0.0, 0.0, 0.0, 2.0, 1.0, 1.0];
        let mut all = vec![
            thing([0.2, 0.0, 0.2, 0.6, 1.8, 0.6], 0, 0), // somebody at the table
            thing(table, 1, 0),
            thing([1.6, 1.0, 0.4, 1.9, 1.1, 0.7], 2, 0), // the bowl
            thing([1.6, 1.0, 0.4, 1.9, 1.1, 0.7], 3, 1), // the same on another piece
            thing([5.0, 0.0, 0.0, 5.2, 0.4, 0.2], 4, 0),
        ];
        let apple = thing([1.7, 1.05, 0.5, 1.75, 1.12, 0.55], 5, 0);
        let lost = thing([9.0, 3.0, 0.5, 9.1, 3.1, 0.6], 6, 0);
        settle(&mut all, vec![apple, lost], 1, 10.0);
        assert_eq!((all[2].base, all[1].base), (table, table));
        assert_eq!((all[3].base, all[4].base), (all[3].room, all[4].room));
        assert_eq!(all[2].triangles, [2, 5]);
        assert!(all.iter().all(|own| !own.triangles.contains(&6)));
    }
}
