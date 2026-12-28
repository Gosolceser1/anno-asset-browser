//! Whether a building is open in the middle, as an arena or a courtyard is, and the room in there,
//! for a camera that flies in over the rim: app/open_middle.py.
//!
//! Found from the shape alone, for both games: the model seen from above is a map of heights, and
//! water poured on it stays where walls stand all around. Where it would stand deep over much of
//! the building there is a room inside. How deep and how much is the viewer's choice.
use std::borrow::Cow;
use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

use crate::inside::Room;
use crate::shape::{Block, Way};

const CELLS: usize = 56; // of the map along the longer side
const LOOKS: usize = 60000; // triangles that are looked at, besides all large ones
const DEEP: f64 = 0.25; // of the building's height the water has to stand
const WIDE: f64 = 0.06; // of the building's ground it has to cover
const FLAT: f64 = 0.12; // of the height: so far above the lowest it is still the floor
const LOWEST: f64 = 0.2; // the share of the room that is lower than what counts as its lowest
const EDGE: f64 = 0.05; // the share of the floor at each end that does not count for its length
const SIDES: usize = 9; // ways beside each other through the room that are tried

/// The highest point of the model over each square of the ground, minus infinity where there is
/// none.
struct Map {
    low: [f64; 2],
    size: f64,
    wide: usize,
    deep: usize,
    heights: Vec<f64>,
}

impl Map {
    /// *many*: how many *triangles* there are.
    fn new(triangles: impl Iterator<Item = [Way; 3]>, many: usize, block: &Block) -> Self {
        let long = [0, 2].map(|axis| block.high[axis] - block.low[axis]);
        let size = long[0].max(long[1]).max(1e-6) / CELLS as f64;
        // One empty square around it all.
        let [wide, deep] = long.map(|own| (own / size) as usize + 3);
        let low = [block.low[0], block.low[2]];
        let mut own = Self { low, size, wide, deep, heights: vec![f64::NEG_INFINITY; wide * deep] };
        let step = (many / LOOKS).max(1);
        for (number, corners) in triangles.enumerate() {
            let along = |axis: usize| {
                let own = corners.map(|corner| corner[axis]);
                own[0].max(own[1]).max(own[2]) - own[0].min(own[1]).min(own[2])
            };
            let reach = along(0).max(along(2));
            if reach > size || number % step == 0 {
                own.cover(corners, reach);
            }
        }
        own
    }

    fn cover(&mut self, [a, b, c]: [Way; 3], reach: f64) {
        let many = (2.0 * reach / self.size) as usize + 1;
        for i in 0..=many {
            for j in 0..=many - i {
                let (u, v) = (i as f64 / many as f64, j as f64 / many as f64);
                let w = 1.0 - u - v;
                let [x, y, z]: Way =
                    std::array::from_fn(|axis| a[axis] * w + b[axis] * u + c[axis] * v);
                let at = self.at([x, z]);
                self.heights[at] = self.heights[at].max(y);
            }
        }
    }

    fn at(&self, place: [f64; 2]) -> usize {
        let square = |axis: usize, many: usize| {
            (1 + ((place[axis] - self.low[axis]) / self.size) as i64).clamp(0, many as i64 - 1)
                as usize
        };
        square(1, self.deep) * self.wide + square(0, self.wide)
    }

    fn place(&self, at: usize) -> [f64; 2] {
        let [column, row] = [at % self.wide, at / self.wide].map(|own| own as f64 - 0.5);
        [self.low[0] + column * self.size, self.low[1] + row * self.size]
    }

    fn beside(&self, at: usize) -> impl Iterator<Item = usize> + use<> {
        let (column, row) = (at % self.wide, at / self.wide);
        [
            (column > 0).then(|| at - 1),
            (column < self.wide - 1).then(|| at + 1),
            (row > 0).then(|| at - self.wide),
            (row < self.deep - 1).then(|| at + self.wide),
        ]
        .into_iter()
        .flatten()
    }

    fn is_built(&self, at: usize) -> bool {
        self.heights[at] > f64::NEG_INFINITY
    }

    /// How high water would stand on each square: up to the lowest way out of there.
    fn levels(&self) -> Vec<f64> {
        let mut found = vec![None; self.heights.len()];
        let mut rim = BinaryHeap::new();
        for (at, found) in found.iter_mut().enumerate() {
            let (column, row) = (at % self.wide, at / self.wide);
            if column == 0 || column == self.wide - 1 || row == 0 || row == self.deep - 1 {
                *found = Some(f64::NEG_INFINITY);
                rim.push(Reverse(Level(f64::NEG_INFINITY, at)));
            }
        }
        while let Some(Reverse(Level(level, at))) = rim.pop() {
            for other in self.beside(at) {
                if found[other].is_none() {
                    let own = level.max(self.heights[other]);
                    found[other] = Some(own);
                    rim.push(Reverse(Level(own, other)));
                }
            }
        }
        found.into_iter().map(|own| own.unwrap_or(f64::NEG_INFINITY)).collect()
    }

    /// The most of *squares* that lie together.
    fn largest(&self, mut squares: Vec<bool>) -> Vec<usize> {
        let mut best = Vec::new();
        for first in 0..squares.len() {
            if !std::mem::take(&mut squares[first]) {
                continue;
            }
            let (mut own, mut new) = (Vec::new(), vec![first]);
            while let Some(at) = new.pop() {
                own.push(at);
                new.extend(self.beside(at).filter(|&at| std::mem::take(&mut squares[at])));
            }
            if own.len() > best.len() {
                best = own;
            }
        }
        best
    }

    /// The middle of the *squares* from *from* along the *axis* and across it, and half their
    /// length and width.
    fn reach(&self, squares: &[usize], from: [f64; 2], axis: [f64; 2]) -> [[f64; 2]; 2] {
        let cut = (EDGE * squares.len() as f64) as usize;
        [axis, [-axis[1], axis[0]]].map(|[a, b]| {
            let far = |&at: &usize| {
                let [x, z] = self.place(at);
                (x - from[0]) * a + (z - from[1]) * b
            };
            let mut own: Vec<f64> = squares.iter().map(far).collect();
            own.sort_by(f64::total_cmp);
            let (first, last) = (own[cut], own[own.len() - 1 - cut]);
            [0.5 * (first + last), 0.5 * (last - first)]
        })
    }

    /// So far beside the *middle* is the way through with the least on it, of equal ones that
    /// nearest to the middle.
    fn lane(&self, middle: [f64; 2], axis: [f64; 2], [long, wide]: [f64; 2], floor: f64) -> f64 {
        let one = |number: usize| {
            let beside = 0.8 * wide * (2.0 * number as f64 / (SIDES - 1) as f64 - 1.0);
            let most = (0..=2 * CELLS).fold(floor, |most, step| {
                let far = 0.8 * long * (step as f64 / CELLS as f64 - 1.0);
                let x = middle[0] + far * axis[0] - beside * axis[1];
                let z = middle[1] + far * axis[1] + beside * axis[0];
                most.max(self.heights[self.at([x, z])])
            });
            [((most - floor) / self.size).round_ties_even(), beside.abs(), beside]
        };
        let less = |one: &[f64; 3], two: &[f64; 3]| one.partial_cmp(two).unwrap_or(Ordering::Equal);
        (0..SIDES).map(one).min_by(less).map_or(0.0, |own| own[2])
    }
}

#[derive(PartialEq)]
struct Level(f64, usize);

impl Eq for Level {}
impl PartialOrd for Level {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Level {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0).then(self.1.cmp(&other.1))
    }
}

/// The middle of the *places*, and the unit way that they reach furthest.
fn turned(places: &[[f64; 2]]) -> ([f64; 2], [f64; 2]) {
    let middle = [0, 1]
        .map(|axis| places.iter().map(|own| own[axis]).sum::<f64>() / places.len().max(1) as f64);
    let sum = |one: usize, two: usize| -> f64 {
        places.iter().map(|own| (own[one] - middle[one]) * (own[two] - middle[two])).sum()
    };
    let turn = 0.5 * (2.0 * sum(0, 1)).atan2(sum(0, 0) - sum(1, 1));
    (middle, [turn.cos(), turn.sin()])
}

/// The room inside what these *many* *triangles* show, with that *block* around it, on the
/// *ground* at that height; None without one.
pub fn find(
    triangles: impl Iterator<Item = [Way; 3]>,
    many: usize,
    block: &Block,
    ground: f64,
) -> Option<Room<'static>> {
    let tall = block.high[1] - ground;
    if many == 0 || tall <= 0.0 {
        return None;
    }
    let seen = Map::new(triangles, many, block);
    let levels = seen.levels();
    let all = 0..seen.heights.len();
    let built = all.clone().filter(|&at| seen.is_built(at)).count();
    let is_deep = |at: usize| seen.is_built(at) && levels[at] - seen.heights[at] >= DEEP * tall;
    let room = seen.largest(all.map(is_deep).collect());
    if room.is_empty() || (room.len() as f64) < WIDE * built as f64 {
        return None;
    }
    let mut heights: Vec<f64> = room.iter().map(|&at| seen.heights[at]).collect();
    heights.sort_by(f64::total_cmp);
    let floor = heights[(LOWEST * heights.len() as f64) as usize];
    let is_flat = |own: &usize| seen.heights[*own] <= floor + FLAT * tall;
    let flat: Vec<usize> = room.iter().copied().filter(is_flat).collect();
    let places: Vec<[f64; 2]> = flat.iter().map(|&at| seen.place(at)).collect();
    let ([x, z], axis) = turned(&places);
    let [[a, floor_long], [b, floor_wide]] = seen.reach(&flat, [x, z], axis);
    let [[_, rim_long], [_, rim_wide]] = seen.reach(&room, [x, z], axis);
    let middle = [x + a * axis[0] - b * axis[1], z + a * axis[1] + b * axis[0]];
    let rim = room.iter().map(|&at| levels[at]).fold(f64::INFINITY, f64::min);
    let lane = seen.lane(middle, axis, [floor_long, floor_wide], floor);
    let Map { low, size, wide, deep, heights } = seen;
    Some(Room {
        middle,
        axis,
        floor_long,
        floor_wide,
        rim_long,
        rim_wide,
        floor,
        rim,
        lane,
        low,
        size,
        wide,
        deep,
        heights: Cow::Owned(heights),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The top and the sides are not needed: a roof is enough for a map of heights.
    fn roof([x, z]: [f64; 2], [to_x, to_z]: [f64; 2], y: f64) -> [[Way; 3]; 2] {
        let [a, b, c, d] = [[x, y, z], [to_x, y, z], [to_x, y, to_z], [x, y, to_z]];
        [[a, b, c], [a, c, d]]
    }

    #[test]
    fn a_yard_is_a_room_and_a_house_has_none() {
        let block = Block { low: [-20.0, 0.0, -10.0], high: [20.0, 10.0, 10.0] };
        let mut all = roof([-20.0, -10.0], [20.0, 10.0], 0.0).to_vec();
        assert!(find(all.iter().copied(), all.len(), &block, 0.0).is_none());
        for (from, to) in [
            ([-20.0, -10.0], [20.0, -7.0]),
            ([-20.0, 7.0], [20.0, 10.0]),
            ([-20.0, -10.0], [-17.0, 10.0]),
            ([17.0, -10.0], [20.0, 10.0]),
        ] {
            all.extend(roof(from, to, 10.0));
        }
        let room = find(all.iter().copied(), all.len(), &block, 0.0).unwrap();
        assert_eq!((room.floor, room.rim, room.lane), (0.0, 10.0, 0.0));
        assert!(room.axis[0].abs() > 0.99 && room.middle.iter().all(|own| own.abs() < 0.8));
        assert!((room.floor_long - 16.0).abs() < 2.0 && (room.floor_wide - 6.0).abs() < 1.5);
    }
}
