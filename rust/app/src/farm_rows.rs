//! Anno 1800: the rows that the tractors of a farm drive up and down, as the game lays them
//! (0x140bebe00, read whole 2026-12-30; the rules in short words stand in
//! docs/shared/plans/show-effects-polish.md, "What drives on the fields"). Its numbers and tables come
//! from the exe (`anno_files::farm_vehicles::lays`).
//!
//! All of it is in tiles, in the space of the game, from the middle of the farm and turned with it.

use anno_files::farm_vehicles::lays::Lays;

/// Where a farm vehicle may drive, by quarters of a tile. The first of them begins at *from*, a
/// corner of a tile.
#[derive(Clone, Debug, PartialEq)]
pub struct Free {
    pub lays: Lays,
    pub from: [f64; 2],
    /// Whole tiles along x and z.
    pub tiles: [i32; 2],
    pub quarters: Vec<bool>,
}

/// So many quarters are a side of a tile.
const FINE: i32 = 4;
/// The four in its middle: all of them have to be free where one turns (0x140bed2e0 to 0x140bed445).
const INNER: [[i32; 2]; 4] = [[1, 1], [1, 2], [2, 1], [2, 2]];

/// A row of tiles from its first to its last, as it is driven.
type Row = [[i32; 2]; 2];

impl Free {
    pub fn new(lays: Lays, from: [f64; 2], tiles: [i32; 2]) -> Self {
        let many = (tiles[0] * tiles[1] * FINE * FINE).max(0) as usize;
        Self { lays, from, tiles, quarters: vec![false; many] }
    }

    /// The place of a quarter in the list. None: it is outside.
    pub fn at(&self, [x, z]: [i32; 2]) -> Option<usize> {
        let [wide, high] = self.tiles.map(|own| own * FINE);
        let is_in = x >= 0 && z >= 0 && x < wide && z < high;
        is_in.then_some((z * wide + x) as usize)
    }

    pub fn is_free(&self, quarter: [i32; 2]) -> bool {
        self.at(quarter).is_some_and(|own| self.quarters[own])
    }

    /// The middle of a quarter, in tiles from the farm.
    pub fn middle(&self, quarter: [i32; 2]) -> [f64; 2] {
        let own = self.within(quarter);
        [0, 1].map(|axis| self.from[axis] + own[axis])
    }

    /// The middle of a quarter of a tile, from the corner of that tile.
    fn within(&self, quarter: [i32; 2]) -> [f64; 2] {
        quarter.map(|own| f64::from(own) * self.lays.quarter + self.lays.eighth)
    }

    /// A tile counts when a quarter in the middle of one of its sides is free (0x140bec3f6).
    fn counts(&self, tile: [i32; 2]) -> bool {
        self.lays.sides.iter().flatten().any(|own| self.is_free(plus(corner(tile), *own, 1)))
    }

    /// The points of the rows, two for each, in the order in which they are driven. *is_along_x*:
    /// so the rows lie. *start*: the tractor barn, or else the farm.
    pub fn rows(&self, is_along_x: bool, start: [f64; 2]) -> Vec<[f64; 2]> {
        let mut rows = self.runs(is_along_x);
        if rows.is_empty() {
            return Vec::new();
        }
        let far = |tile: [i32; 2]| -> f64 {
            [0, 1]
                .map(|at| start[at] - self.from[at] - f64::from(tile[at]))
                .map(|own| own * own)
                .iter()
                .sum()
        };
        if far(rows[0][0]) > far(rows[0][1]) {
            rows[0].reverse();
        }
        in_order(&self.lays, &mut rows, usize::from(!is_along_x));
        without_short(&self.lays, &mut rows);
        self.points(&rows)
    }

    /// The tiles that count, row after row (0x140bec4a0).
    fn runs(&self, is_along_x: bool) -> Vec<Row> {
        let [along, across] = if is_along_x { self.tiles } else { [self.tiles[1], self.tiles[0]] };
        let tile = |own: i32, row: i32| if is_along_x { [own, row] } else { [row, own] };
        let mut found = Vec::new();
        for row in 0..across {
            let mut first = None;
            for own in 0..=along {
                let counts = own < along && self.counts(tile(own, row));
                match (first, counts) {
                    (None, true) => first = Some(own),
                    (Some(from), false) => {
                        found.push([tile(from, row), tile(own - 1, row)]);
                        first = None;
                    }
                    _ => {}
                }
            }
        }
        found
    }

    /// Where the ends of the *rows* are (0x140bed0c0).
    fn points(&self, rows: &[Row]) -> Vec<[f64; 2]> {
        let mut found = Vec::new();
        // The last one lies in the middle of its tile; also at first.
        let mut is_middle = true;
        for (at, &[first, last]) in rows.iter().enumerate() {
            let [x, z] = [last[0] - first[0], last[1] - first[1]];
            let way = match (x.abs() > z.abs(), x >= 0, z >= 0) {
                (true, is_right, _) => usize::from(is_right),
                (false, _, is_far) => 2 + usize::from(is_far),
            };
            let inner =
                |tile: [i32; 2]| INNER.iter().all(|own| self.is_free(plus(corner(tile), *own, 1)));
            let is_first = inner(first) && is_middle;
            found.extend(if is_first { self.mid(first) } else { self.pushed(first, way) });
            is_middle = true;
            if !inner(last) {
                found.extend(self.pushed(last, self.lays.back[way]));
                continue;
            }
            // Going over to the next row there needs room for the turn.
            let next = rows.get(at + 1).and_then(|own| {
                let is_x = usize::from(x == 0 && z != 0);
                let step = own[0][1 - is_x] - last[1 - is_x];
                let mut over = [0, 0];
                over[1 - is_x] = step;
                (step.abs() == 1 && self.counts(plus(last, over, 1))).then_some(over)
            });
            is_middle = next.is_none_or(|over| self.has_room(last, over));
            found.extend(if is_middle {
                self.mid(last)
            } else {
                self.pushed(last, self.lays.back[way])
            });
        }
        found
    }

    /// 0x140bed461 to 0x140bed7c8: two quarters side by side, four times one further.
    fn has_room(&self, tile: [i32; 2], over: [i32; 2]) -> bool {
        let near = over.map(|own| (own + 1).clamp(1, 2));
        // The game keeps the second one to nothing: over the far side it looks one further.
        let other = over.map(|own| own + 2);
        (1..=FINE).all(|own| {
            [near, other]
                .iter()
                .all(|from| self.is_free(plus(plus(corner(tile), *from, 1), over, own)))
        })
    }

    fn mid(&self, tile: [i32; 2]) -> Option<[f64; 2]> {
        Some([0, 1].map(|axis| self.from[axis] + f64::from(tile[axis]) + self.lays.half))
    }

    /// Not in the middle of its tile, but further along the *way* (0x140bed7ec).
    fn pushed(&self, tile: [i32; 2], way: usize) -> Option<[f64; 2]> {
        let (from, over) = (corner(tile), self.lays.ways[way]);
        let is_free = |own: [i32; 2], far: i32| self.is_free(plus(plus(from, own, 1), over, far));
        let put = |own: [f64; 2], far: f64| {
            [0, 1]
                .map(|at| self.from[at] + f64::from(tile[at]) + own[at] + f64::from(over[at]) * far)
        };
        let Lays { half, nearly, eighth, .. } = self.lays;
        let sides = self.lays.sides[way];
        let own = match sides.map(|own| is_free(own, 0)) {
            [true, true] => {
                let has_more = sides.iter().all(|own| is_free(*own, 1));
                put([half, half], if has_more { half } else { nearly })
            }
            [false, false] => {
                put(self.within(*self.lays.order.iter().find(|own| is_free(**own, 0))?), 0.0)
            }
            [is_one, _] => {
                let own = sides[usize::from(!is_one)];
                put(self.within(own), if is_free(own, 1) { eighth } else { 0.0 })
            }
        };
        Some(own)
    }
}

/// The first quarter of a tile.
fn corner(tile: [i32; 2]) -> [i32; 2] {
    tile.map(|own| own * FINE)
}

fn plus(own: [i32; 2], other: [i32; 2], times: i32) -> [i32; 2] {
    [own[0] + other[0] * times, own[1] + other[1] * times]
}

/// After each row the one that is the least way from it comes, begun at its nearer end
/// (0x140bec8f0). *along*: the axis of the rows.
fn in_order(lays: &Lays, rows: &mut [Row], along: usize) {
    let across = 1 - along;
    for at in 1..rows.len() {
        let [start, end] = rows[at - 1];
        let (least, most) = (start[along].min(end[along]), start[along].max(end[along]));
        let cost = |first: [i32; 2], last: [i32; 2]| {
            let apart = (first[across] - start[across]).abs();
            let is_beside = apart <= 1
                && least <= first[along].max(last[along])
                && first[along].min(last[along]) <= most;
            let far = if is_beside { 0 } else { (apart + lays.apart) * lays.apart_times };
            let ways = |own: [i32; 2]| (start[0] - own[0]).abs() + (start[1] - own[1]).abs();
            let between = (first[along] - end[along]).abs() + far;
            between * lays.across + lays.nearer * ways(first) + ways(last)
        };
        let mut best = (i32::MAX, at, false);
        for (other, &[first, last]) in rows.iter().enumerate().skip(at) {
            for (own, is_back) in [(cost(first, last), false), (cost(last, first), true)] {
                if own < best.0 {
                    best = (own, other, is_back);
                }
            }
        }
        rows.swap(at, best.1);
        if best.2 {
            rows[at].reverse();
        }
    }
}

/// Short rows go, as long as enough of the others stays (0x140becd60).
fn without_short(lays: &Lays, rows: &mut Vec<Row>) {
    let long = |own: &Row| ((own[1][0] - own[0][0]) + (own[1][1] - own[0][1])).abs() + 1;
    let many = |wanted: i32| rows.iter().filter(|own| long(own) == wanted).count() as i32;
    let mut left = rows.len() as i32 - (1..=lays.short).map(many).sum::<i32>();
    let mut tiles: i32 = rows.iter().map(long).sum();
    let mut least = lays.short;
    for own in lays.short + 1..lays.long {
        (left, tiles) = (left - many(own), tiles - own * many(own));
        if left < lays.rows || tiles < lays.tiles {
            break;
        }
        least += 1;
    }
    rows.retain(|own| long(own) > least);
}

/// Whether the rows lie along x, by the places of the fields (0x14108a8c0): along the longer
/// side of them all, without a first or last line in which only one field stands.
pub fn are_along_x(places: &[[f64; 2]]) -> bool {
    let long = |axis: usize| {
        let mut all: Vec<i32> = places.iter().map(|own| own[axis].floor() as i32).collect();
        all.sort_unstable();
        let mut own = &all[..];
        while let [first, second, ..] = own
            && first != second
        {
            own = &own[1..];
        }
        while let [.., other, last] = own
            && other != last
        {
            own = &own[..own.len() - 1];
        }
        own.last().zip(own.first()).map_or(0, |(last, first)| last - first)
    };
    long(0) >= long(1)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// As the exe of 2026-12-30 has them.
    pub const LAYS: Lays = Lays {
        farm: 0.7,
        all: 0.3,
        strip: 0.25,
        quarter: 0.25,
        eighth: 0.125,
        half: 0.5,
        nearly: 0.375,
        nearer: 2,
        across: 1000,
        apart: 100,
        apart_times: 10,
        short: 2,
        long: 5,
        rows: 2,
        tiles: 30,
        ways: [[-1, 0], [1, 0], [0, -1], [0, 1]],
        back: [1, 0, 3, 2],
        sides: [[[0, 1], [0, 2]], [[3, 1], [3, 2]], [[1, 0], [2, 0]], [[1, 3], [2, 3]]],
        order: [
            [1, 1],
            [1, 2],
            [2, 1],
            [2, 1],
            [0, 1],
            [0, 2],
            [1, 0],
            [2, 0],
            [3, 1],
            [3, 2],
            [1, 3],
            [2, 3],
            [0, 0],
            [0, 3],
            [3, 0],
            [3, 3],
        ],
    };

    fn all_free(tiles: [i32; 2]) -> Free {
        let mut own = Free::new(LAYS, [-2.0, 1.0], tiles);
        own.quarters.fill(true);
        own
    }

    #[test]
    fn a_whole_field_is_driven_up_and_down() {
        let own = all_free([8, 4]);
        let ways = own.rows(true, [-2.0, 1.0]);
        let ends = [[-1.5, 5.5], [5.5, -1.5], [-1.5, 5.5], [5.5, -1.5]];
        assert_eq!(ways.len(), 8);
        for (row, x) in ends.iter().enumerate() {
            let z = 1.5 + row as f64;
            assert!((ways[2 * row][0] - x[0]).abs() < 0.51 && (ways[2 * row][1] - z).abs() < 1e-9);
            assert!((ways[2 * row + 1][0] - x[1]).abs() < 0.51, "{ways:?}");
        }
        // Along z it is the same thing turned, and from the other corner it begins there.
        let turned = all_free([4, 8]).rows(false, [2.0, 9.0]);
        assert_eq!(turned.len(), 8);
        assert!(turned[0][1] > turned[1][1], "{turned:?}");
    }

    #[test]
    fn nothing_is_driven_where_nothing_is_free() {
        assert!(Free::new(LAYS, [0.0; 2], [6, 6]).rows(true, [0.0; 2]).is_empty());
        // A row of two tiles is too short for it.
        assert!(all_free([2, 1]).rows(true, [0.0; 2]).is_empty());
    }

    #[test]
    fn a_row_ends_before_a_wall() {
        let mut own = all_free([8, 3]);
        // The outer half of the first tile of the row in the middle is not free.
        for z in 4..8 {
            for x in 0..2 {
                let at = own.at([x, z]).unwrap();
                own.quarters[at] = false;
            }
        }
        let ways = own.rows(true, [-2.0, 1.0]);
        let least = ways.iter().filter(|own| (own[1] - 2.5).abs() < 0.2);
        assert!(least.map(|own| own[0]).fold(9.0, f64::min) >= -1.5, "{ways:?}");
    }

    #[test]
    fn rows_lie_along_the_longer_side() {
        let own = |x: i32, z: i32| [f64::from(x), f64::from(z)];
        let all: Vec<_> = (0..4).flat_map(|x| (0..2).map(move |z| own(x, z))).collect();
        assert!(are_along_x(&all));
        let turned: Vec<_> = all.iter().map(|own| [own[1], own[0]]).collect();
        assert!(!are_along_x(&turned));
        // One alone far away does not count.
        assert!(!are_along_x(&[&turned[..], &[own(30, 0)]].concat()));
    }
}
