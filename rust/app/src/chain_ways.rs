//! The ways of the carts in a production chain (`chain_scene`): who delivers to whom, and along
//! which streets. In a game the player lays the streets and its search finds the way; here every
//! tile between the buildings can become street, so the way is ours: the shortest, with few corners,
//! round the land that a building needs free, and over the streets that are laid already. What a
//! cart drives over is laid with its way: no cart goes where there is no street, as in the games
//! (Anno 1800 0x140c8570a: the search for the way enters no tile whose kind of street has not bit 0
//! at +0x34, `IsLogicRoad`; read 2026-12-30).
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// OURS: a corner is as bad as so many more tiles.
const CORNER: usize = 2;
/// OURS: and so is a tile that a building needs free.
const LAND: usize = 3;
/// OURS: and so is a tile without a street yet, so that carts share theirs.
const NEW: usize = 1;
/// OURS, tiles: where a cart is unloaded no other one is loaded or unloaded within that, so that
/// none stands in another,
const APART: f64 = 2.5;
/// and so far from the middle of the street it stands, towards the building.
const BESIDE: f64 = 0.3;
/// So much of a tile may be taken without closing it: what is only rounding.
const LITTLE: f64 = 0.01;
/// The four sides, x and z.
const SIDES: [[isize; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];

/// The tiles between what is built, and one row around all of it: there streets can be laid.
pub struct Streets {
    /// The corner of the first tile, and how many tiles there are along x and z.
    low: [f64; 2],
    size: [usize; 2],
    is_street: Vec<bool>,
    /// The tiles that a building needs free (`chain_land`): a way goes round them where it can.
    is_land: Vec<bool>,
    /// Where one is laid.
    is_laid: Vec<bool>,
    /// Whether that street goes on to the next tile along x and along z: two streets side by side are two.
    goes_on: Vec<[bool; 2]>,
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
        let none = vec![false; size[0] * size[1]];
        let goes_on = vec![[false; 2]; none.len()];
        let is_street = none.clone();
        let mut own = Self { low, size, is_street, is_land: none.clone(), is_laid: none, goes_on };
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

    /// The tiles whose middle the *land* holds are to be left free.
    pub fn spare(&mut self, land: impl Fn([f64; 2]) -> bool) {
        self.is_land = (0..self.is_street.len()).map(|own| land(self.middle(own))).collect();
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

    /// The middles of all tiles where a street is laid.
    pub fn laid(&self) -> Vec<[f64; 2]> {
        let all = (0..self.is_laid.len()).filter(|own| self.is_laid[*own]);
        all.map(|own| self.middle(own)).collect()
    }

    /// The straight parts of what is laid, each from the middle of its first tile to that of its last one. A street
    /// on one tile alone begins and ends there.
    pub fn links(&self) -> Vec<[[f64; 2]; 2]> {
        let mut found = Vec::new();
        for axis in 0..2 {
            let goes = |own: usize| self.goes_on[own][axis];
            let back = |own: usize| self.beside(own, axis + 2);
            for first in (0..self.goes_on.len()).filter(|own| goes(*own)) {
                if back(first).is_some_and(goes) {
                    continue; // it began before
                }
                let next = |own: &usize| self.beside(*own, axis).filter(|_| goes(*own));
                let last = std::iter::successors(Some(first), next).last().unwrap_or(first);
                found.push([self.middle(first), self.middle(last)]);
            }
        }
        let is_alone = |own: &usize| {
            let comes = |axis: usize| {
                self.beside(*own, axis + 2).is_some_and(|before| self.goes_on[before][axis])
            };
            self.is_laid[*own] && !(0..2).any(|axis| self.goes_on[*own][axis] || comes(axis))
        };
        let alone = (0..self.is_laid.len()).filter(is_alone);
        found.extend(alone.map(|own| [self.middle(own); 2]));
        found
    }

    /// The way *from* one point *to* another: both, and between them the first street, every corner
    /// and the last street. Its street is laid with it.
    pub fn way(&mut self, from: [f64; 2], to: [f64; 2]) -> Option<Vec<[f64; 2]>> {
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
                let land = usize::from(self.is_land[beside]) * LAND;
                let new = usize::from(!self.is_laid[beside]) * NEW;
                let cost = cost + 1 + land + new + if next == side { 0 } else { CORNER };
                let into = &mut known[place(beside, next)];
                if cost < into.0 {
                    *into = (cost, Some(place(tile, side)));
                    waiting.push(Reverse((cost, beside, next)));
                }
            }
        }
        let mut all: Vec<usize> = std::iter::successors(Some(end?), |own| known[*own].1).collect();
        all.reverse();
        all.iter().for_each(|own| self.is_laid[own / SIDES.len()] = true);
        for own in all.windows(2) {
            let [from, to] = [own[0], own[1]].map(|own| own / SIDES.len());
            // The next tile along x has the next number, that along z one that is a row further.
            let axis = usize::from(from.abs_diff(to) != 1 || self.size[0] == 1);
            self.goes_on[from.min(to)][axis] = true;
        }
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
    pub fn way_to_stop(&mut self, from: [f64; 2], stop: [f64; 2]) -> Option<Vec<[f64; 2]>> {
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
/// right and z to the viewer. Both ends stay where they are; how it takes the corners is the game's
/// (`anno_files::people::UnitWays`). *aside*: how far beside the middle, by the game
/// (`anno_files::cart_traffic`).
pub fn driven(way: &[[f64; 2]], aside: f64) -> Vec<[f64; 2]> {
    let last = way.len().saturating_sub(1);
    // The parts from a gate to the street are no street: they go straight to its lane.
    let right = |at: usize| match at {
        0 => None,
        _ if at + 1 >= last => None,
        _ => Some(towards(way[at], way[at + 1]).0).map(|[x, z]| [-z * aside, x * aside]),
    };
    let mut found: Vec<[f64; 2]> = way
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
    fn a_cart_goes_round_land_that_is_to_stay_free() {
        let mut streets = Streets::between(&TOWN);
        // The four tiles behind both buildings, over which the way of the next test goes.
        let land = |[x, z]: [f64; 2]| z < 0.0 && 1.0 < x && x < 5.0;
        streets.spare(land);
        let way = streets.way([1.0, 0.1], [4.9, 4.0]).unwrap();
        assert!(!driven(&way, ASIDE).iter().any(|own| land(*own)), "{way:?}");
        assert!(way.contains(&[-0.5, 2.5]), "{way:?}");
    }

    #[test]
    fn a_cart_goes_by_the_streets_with_few_corners() {
        let mut streets = Streets::between(&TOWN);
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
    fn carts_share_the_street_that_is_laid() {
        let mut streets = Streets::between(&[[[0.0, 6.0], [0.0, 4.0]]]);
        assert!(streets.laid().is_empty());
        // Half around the house both sides are as long: the second goes where the first went.
        let way = streets.way([0.0, 2.1], [6.0, 2.1]).unwrap();
        let first = streets.laid();
        assert_eq!(first.len(), 12, "{first:?}");
        assert!(way[1..way.len() - 1].iter().all(|own| first.contains(own)), "{way:?}");
        streets.way([6.0, 2.1], [0.0, 1.9]).unwrap();
        assert!(streets.laid().len() <= first.len() + 1, "{:?}", streets.laid());
    }

    #[test]
    fn the_street_is_one_net_of_straight_parts() {
        let mut streets = Streets::between(&[[[0.0, 6.0], [0.0, 4.0]]]);
        streets.way([0.0, 2.1], [6.0, 2.1]).unwrap();
        // Along three sides of the house.
        let links = streets.links();
        assert_eq!(links.len(), 3, "{links:?}");
        let long = |own: &[[f64; 2]; 2]| (own[1][0] - own[0][0]) + (own[1][1] - own[0][1]);
        let long: f64 = links.iter().map(long).sum();
        // Each tile but the last one goes on to the next.
        assert_eq!(long, (streets.laid().len() - 1) as f64, "{links:?}");
        // One tile alone.
        let mut streets = Streets::between(&[[[0.0, 6.0], [0.0, 4.0]]]);
        streets.way([-0.5, 2.1], [-0.4, 2.2]).unwrap();
        assert_eq!(streets.links(), [[[-0.5, 2.5]; 2]]);
    }

    #[test]
    fn a_cart_keeps_to_the_right() {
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
        // The way back is the other lane.
        let mut back = way;
        back.reverse();
        let back = driven(&back, ASIDE);
        assert!(back.iter().any(|own| (own[1] - (1.5 - ASIDE)).abs() < 1e-6));
        assert_eq!((found.len(), back.len()), (5, 5));
        assert_eq!(driven(&[[0.0; 2], [1.0, 0.0]], ASIDE), [[0.0; 2], [1.0, 0.0]]);
    }

    #[test]
    fn each_cart_is_unloaded_at_a_place_of_its_own() {
        let mut streets = Streets::between(&TOWN);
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
        let mut streets = Streets::between(&ring);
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
