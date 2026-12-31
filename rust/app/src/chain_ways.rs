//! The ways of the carts in a production chain (`chain_scene`): who delivers to whom, and along
//! which streets. In a game the player lays the streets and its search finds the way; here every
//! tile between the buildings is street, so the way is ours: the shortest, with few corners.
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// OURS: a corner is as bad as so many more tiles.
const CORNER: usize = 2;
/// OURS: how far before a corner it begins to turn, and in how many steps it is round.
const BEND: f64 = 0.3;
const STEPS: usize = 6;
/// OURS, tiles: where a cart is unloaded no other one is loaded or unloaded within that, so that
/// none stands in another,
const APART: f64 = 2.5;
/// and so far from the middle of the street it stands, towards the building.
const BESIDE: f64 = 0.3;
/// So much of a tile may be taken without closing it: what is only rounding.
const LITTLE: f64 = 0.01;
/// The four sides, x and z.
const SIDES: [[isize; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];

/// The tiles between what is built, and one row around all of it.
pub struct Streets {
    /// The corner of the first tile, and how many tiles there are along x and z.
    low: [f64; 2],
    size: [usize; 2],
    is_street: Vec<bool>,
}

impl Streets {
    /// *grounds*: the lowest and highest x, and the lowest and highest z of all that stands there.
    pub fn between(grounds: &[[[f64; 2]; 2]]) -> Self {
        let end = |axis: usize, side: usize, pick: fn(f64, f64) -> f64| {
            grounds.iter().map(|own| own[axis][side]).reduce(pick).unwrap_or(0.0)
        };
        let low = [0, 1].map(|axis| (end(axis, 0, f64::min) + LITTLE).floor() - 1.0);
        let size = [0, 1].map(|axis| {
            let high = (end(axis, 1, f64::max) - LITTLE).ceil() + 1.0;
            (high - low[axis]).max(1.0) as usize
        });
        let mut own = Self { low, size, is_street: vec![false; size[0] * size[1]] };
        let mut is_free = vec![true; own.is_street.len()];
        for ground in grounds {
            let [xs, zs] = [0, 1].map(|axis| {
                let [from, to] = ground[axis].map(|own| own - low[axis]);
                (from + LITTLE).floor().max(0.0) as usize..(to - LITTLE).ceil().max(0.0) as usize
            });
            for z in zs {
                xs.clone().for_each(|x| is_free[z * size[0] + x] = false);
            }
        }
        // A yard that is closed on all sides is no street: nobody gets there from outside.
        let mut waiting = vec![0];
        while let Some(tile) = waiting.pop() {
            if is_free[tile] && !std::mem::replace(&mut own.is_street[tile], true) {
                waiting.extend((0..SIDES.len()).filter_map(|side| own.beside(tile, side)));
            }
        }
        own
    }

    /// The tile on that *side* of the *tile*.
    fn beside(&self, tile: usize, side: usize) -> Option<usize> {
        let [wide, deep] = self.size;
        let x = (tile % wide).checked_add_signed(SIDES[side][0]).filter(|own| *own < wide)?;
        let z = (tile / wide).checked_add_signed(SIDES[side][1]).filter(|own| *own < deep)?;
        Some(z * wide + x)
    }

    /// The middle of the *tile*.
    fn middle(&self, tile: usize) -> [f64; 2] {
        let at = [tile % self.size[0], tile / self.size[0]];
        [0, 1].map(|axis| self.low[axis] + at[axis] as f64 + 0.5)
    }

    /// The street that is nearest to the *point*.
    fn nearest(&self, point: [f64; 2]) -> Option<usize> {
        let far = |tile: &usize| {
            let [x, z] = self.middle(*tile);
            (x - point[0]).powi(2) + (z - point[1]).powi(2)
        };
        let all = (0..self.is_street.len()).filter(|own| self.is_street[*own]);
        all.min_by(|one, other| far(one).total_cmp(&far(other)))
    }

    /// The way *from* one point *to* another: both, and between them the first street, every corner
    /// and the last street.
    pub fn way(&self, from: [f64; 2], to: [f64; 2]) -> Option<Vec<[f64; 2]>> {
        let (first, last) = (self.nearest(from)?, self.nearest(to)?);
        // By the tile and the side to which one goes there.
        let place = |tile: usize, side: usize| tile * SIDES.len() + side;
        let mut known = vec![(usize::MAX, None); self.is_street.len() * SIDES.len()];
        let mut waiting = BinaryHeap::new();
        for side in 0..SIDES.len() {
            known[place(first, side)].0 = 0;
            waiting.push(Reverse((0, first, side)));
        }
        let mut end = None;
        while let Some(Reverse((cost, tile, side))) = waiting.pop() {
            if tile == last {
                end = Some(place(tile, side));
                break;
            }
            if cost > known[place(tile, side)].0 {
                continue; // a shorter way there was found later
            }
            for next in 0..SIDES.len() {
                let Some(beside) = self.beside(tile, next).filter(|own| self.is_street[*own])
                else {
                    continue;
                };
                let cost = cost + 1 + if next == side { 0 } else { CORNER };
                let into = &mut known[place(beside, next)];
                if cost < into.0 {
                    *into = (cost, Some(place(tile, side)));
                    waiting.push(Reverse((cost, beside, next)));
                }
            }
        }
        let mut all: Vec<usize> = std::iter::successors(Some(end?), |own| known[*own].1).collect();
        all.reverse();
        let is_corner = |at: &usize| {
            let side = |at: usize| all[at] % SIDES.len();
            // The side of a tile is that by which one came: a corner lies before a new one.
            *at == 0 || *at + 1 == all.len() || side(*at) != side(*at + 1)
        };
        let corners = (0..all.len()).filter(is_corner);
        let mut found = vec![from];
        found.extend(corners.map(|at| self.middle(all[at] / SIDES.len())));
        found.push(to);
        Some(found)
    }
}

impl Streets {
    /// Where one more cart is unloaded at a building with that *ground* and *gate*: at the side of
    /// the street along it, as near to its gate as those who stand at *taken* leave room.
    pub fn stop(
        &self,
        ground: &[[f64; 2]; 2],
        gate: [f64; 2],
        taken: &[[f64; 2]],
    ) -> Option<[f64; 2]> {
        let beside = |tile: usize| {
            let middle = self.middle(tile);
            let wall = [0, 1].map(|axis| middle[axis].clamp(ground[axis][0], ground[axis][1]));
            let (side, far) = towards(middle, wall);
            // Not at a corner of the building, and not across the street from it.
            let is_along = side.iter().any(|own| own.abs() > 1.0 - LITTLE);
            (is_along && far < 1.0).then(|| [0, 1].map(|axis| middle[axis] + side[axis] * BESIDE))
        };
        let streets = (0..self.is_street.len()).filter(|own| self.is_street[*own]);
        let is_free = |own: &[f64; 2]| taken.iter().all(|at| towards(*own, *at).1 >= APART);
        let far = |own: &[f64; 2]| towards(*own, gate).1;
        let free = streets.filter_map(beside).filter(is_free);
        free.min_by(|one, other| far(one).total_cmp(&far(other)))
    }

    /// The way *from* a gate to such a *stop*: it does not go over the middle of the last tile.
    pub fn way_to_stop(&self, from: [f64; 2], stop: [f64; 2]) -> Option<Vec<[f64; 2]>> {
        let mut found = self.way(from, stop)?;
        found.remove(found.len() - 2);
        Some(found)
    }
}

/// From one point towards another, and how far it is.
fn towards(from: [f64; 2], to: [f64; 2]) -> ([f64; 2], f64) {
    let [x, z] = [to[0] - from[0], to[1] - from[1]];
    let far = x.hypot(z);
    if far > 0.0 { ([x / far, z / far], far) } else { ([0.0; 2], 0.0) }
}

/// The *way* as a cart drives it: at the right side of the street, seen from above with x to the
/// right and z to the viewer, and round at the corners. Both ends stay where they are. *aside*: how
/// far beside the middle, by the game (`anno_files::cart_traffic`).
pub fn driven(way: &[[f64; 2]], aside: f64) -> Vec<[f64; 2]> {
    let last = way.len().saturating_sub(1);
    // The parts from a gate to the street are no street: they go straight to its lane.
    let right = |at: usize| match at {
        0 => None,
        _ if at + 1 >= last => None,
        _ => Some(towards(way[at], way[at + 1]).0).map(|[x, z]| [-z * aside, x * aside]),
    };
    let lane: Vec<[f64; 2]> = way
        .iter()
        .enumerate()
        .map(|(at, own)| {
            let sides =
                [at.checked_sub(1).and_then(right), (at < last).then(|| right(at)).flatten()];
            // Only half of it each, where the street goes straight on.
            let is_straight = matches!(sides, [Some(one), Some(other)] if one == other);
            let share = if is_straight { 0.5 } else { 1.0 };
            sides
                .into_iter()
                .flatten()
                .fold(*own, |own, side| [own[0] + share * side[0], own[1] + share * side[1]])
        })
        .collect();
    let mut found = Vec::new();
    for (at, own) in lane.iter().enumerate() {
        let (Some(before), Some(after)) =
            (at.checked_sub(1).map(|own| lane[own]), lane.get(at + 1))
        else {
            found.push(*own);
            continue;
        };
        let (back, on) = (towards(*own, before), towards(*own, *after));
        let bend = BEND.min(back.1 / 2.0).min(on.1 / 2.0);
        let off = |([x, z], _): ([f64; 2], f64)| [own[0] + x * bend, own[1] + z * bend];
        let (from, to) = (off(back), off(on));
        found.extend((0..=STEPS).map(|step| {
            let part = step as f64 / STEPS as f64;
            [0, 1].map(|axis| {
                let (one, two) = (
                    from[axis] + (own[axis] - from[axis]) * part,
                    own[axis] + (to[axis] - own[axis]) * part,
                );
                one + (two - one) * part
            })
        }));
    }
    found.dedup();
    found
}

/// Which of the *makers* delivers to which of the *takers*, shared out evenly; OURS: in a game the
/// player says it, or the distance. Everyone comes at least once: who has several goes to them by
/// turns.
pub fn partners(makers: usize, takers: usize) -> Vec<[usize; 2]> {
    let most = makers.max(takers);
    if makers.min(takers) == 0 {
        return Vec::new();
    }
    (0..most).map(|own| [own * makers / most, own * takers / most]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two buildings of 2 x 2 with a street between them, and a long one behind both.
    const TOWN: [[[f64; 2]; 2]; 3] =
        [[[0.0, 2.0], [0.0, 2.0]], [[3.0, 5.0], [0.0, 2.0]], [[0.0, 5.0], [3.0, 5.0]]];

    fn is_built(point: [f64; 2], town: &[[[f64; 2]; 2]]) -> bool {
        let is_in = |own: [f64; 2], at: f64| own[0] < at && at < own[1];
        town.iter().any(|own| is_in(own[0], point[0]) && is_in(own[1], point[1]))
    }

    const ASIDE: f64 = 0.25;

    #[test]
    fn a_cart_goes_by_the_streets_with_few_corners() {
        let streets = Streets::between(&TOWN);
        assert_eq!((streets.low, streets.size), ([-1.0, -1.0], [7, 7]));
        // Out at the right side of the first, in at the left side of the second: the same street.
        let way = streets.way([1.9, 1.0], [3.1, 1.0]).unwrap();
        assert_eq!((way[0], *way.last().unwrap()), ([1.9, 1.0], [3.1, 1.0]));
        assert_eq!(way.len(), 3, "{way:?}");
        // From behind the first to the far end of the long one.
        let way = streets.way([1.0, 0.1], [4.9, 4.0]).unwrap();
        assert_eq!(way, [[1.0, 0.1], [0.5, -0.5], [5.5, -0.5], [5.5, 3.5], [4.9, 4.0]]);
        for two in way[1..way.len() - 1].windows(2) {
            for part in 0..=20 {
                let at = [0, 1]
                    .map(|own| two[0][own] + (two[1][own] - two[0][own]) * f64::from(part) / 20.0);
                assert!(!is_built(at, &TOWN), "{at:?}");
            }
        }
    }

    #[test]
    fn a_cart_keeps_to_the_right_and_goes_round_corners() {
        // Along x, then along z: the right side is where z is larger, then where x is smaller.
        let way = [[0.5, 0.0], [0.5, 1.5], [5.5, 1.5], [5.5, 6.5], [6.0, 6.5]];
        let found = driven(&way, ASIDE);
        assert_eq!((found[0], *found.last().unwrap()), (way[0], way[4]));
        let is_there = |own: [f64; 2]| {
            found.windows(2).any(|two| {
                let ([on, far], [aside, _]) = {
                    let (side, far) = towards(two[0], two[1]);
                    let own = [own[0] - two[0][0], own[1] - two[0][1]];
                    let on = own[0] * side[0] + own[1] * side[1];
                    ([on, far], [own[0] * side[1] - own[1] * side[0], 0.0])
                };
                (-1e-6..=far + 1e-6).contains(&on) && aside.abs() < 1e-6
            })
        };
        assert!(is_there([3.0, 1.5 + ASIDE]) && is_there([5.5 - ASIDE, 4.0]), "{found:?}");
        // The way back is the other lane, and nobody turns by more than a step of a bend.
        let mut back = way;
        back.reverse();
        let back = driven(&back, ASIDE);
        assert!(back.iter().any(|own| (own[1] - (1.5 - ASIDE)).abs() < 1e-6));
        let sides: Vec<[f64; 2]> = found.windows(2).map(|two| towards(two[0], two[1]).0).collect();
        for two in sides.windows(2) {
            assert!(two[0][0] * two[1][0] + two[0][1] * two[1][1] > 0.85, "{two:?}");
        }
        assert_eq!(driven(&[[0.0; 2], [1.0, 0.0]], ASIDE), [[0.0; 2], [1.0, 0.0]]);
    }

    #[test]
    fn each_cart_is_unloaded_at_a_place_of_its_own() {
        let streets = Streets::between(&TOWN);
        let gate = [4.0, 3.1];
        // The gate itself is taken by the cart of the building.
        let mut taken = vec![gate];
        while let Some(stop) = streets.stop(&TOWN[2], gate, &taken) {
            assert!(!is_built(stop, &TOWN), "{stop:?}");
            let way = streets.way_to_stop([1.0, 0.1], stop).unwrap();
            assert_eq!(way.last(), Some(&stop));
            let lane = driven(&way, ASIDE);
            assert!(lane[1..].iter().all(|own| !is_built(*own, &TOWN)), "{lane:?}");
            taken.push(stop);
        }
        // The gate and two more: at so small a house a fourth cart has no room.
        assert_eq!(taken.len(), 3, "{taken:?}");
        for (at, one) in taken.iter().enumerate() {
            assert!(taken[..at].iter().all(|own| towards(*own, *one).1 >= APART));
        }
        // Nobody is in the way: right before the gate.
        assert_eq!(streets.stop(&TOWN[2], gate, &[]), Some([3.5, 2.8]));
    }

    #[test]
    fn a_closed_yard_is_no_street() {
        let ring = [
            [[0.0, 3.0], [0.0, 1.0]],
            [[0.0, 3.0], [2.0, 3.0]],
            [[0.0, 1.0], [1.0, 2.0]],
            [[2.0, 3.0], [1.0, 2.0]],
        ];
        let streets = Streets::between(&ring);
        assert_eq!(streets.is_street.iter().filter(|own| **own).count(), 5 * 5 - 9);
        assert!(streets.way([1.5, 1.5], [6.0, 1.5]).is_some());
    }

    #[test]
    fn everybody_has_a_partner() {
        assert_eq!(partners(4, 2), [[0, 0], [1, 0], [2, 1], [3, 1]]);
        assert_eq!(partners(1, 3), [[0, 0], [0, 1], [0, 2]]);
        assert_eq!(partners(0, 3), [[0; 2]; 0]);
        for (makers, takers) in [(5, 3), (3, 5), (7, 7), (1, 1)] {
            let found = partners(makers, takers);
            assert!((0..makers).all(|own| found.iter().any(|two| two[0] == own)));
            assert!((0..takers).all(|own| found.iter().any(|two| two[1] == own)));
        }
    }
}
