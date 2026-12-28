//! The cells between the pieces of a building that hangs in the air, and the way through them:
//! Space of app/flown_through.py.
use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, VecDeque};

use crate::shape::{Way, length, minus};

const CELLS: f64 = 24.0; // so many in the longest direction
const NARROW: f64 = 6.0; // how much longer a way seems that touches something
pub const WIDE: u8 = 4; // cells: from so far away nothing is near
const UNSEEN: u8 = u8::MAX;

pub type Cell = [i32; 3];

/// Those closed in which a piece is, or that are under the ground.
pub struct Space {
    pub cell: f64,
    pub low: Way,
    pub counts: Cell,
    /// No cell is under that one.
    pub lowest: i32,
    /// How many cells it is to the nearest closed one.
    far: Vec<u8>,
}

/// A cell that waits, and how long the way to it seems.
#[derive(PartialEq)]
struct Waits(f64, Cell);

impl Eq for Waits {}

impl Ord for Waits {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0).then_with(|| self.1.cmp(&other.1))
    }
}

impl PartialOrd for Waits {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn apart(one: Way, two: Way) -> f64 {
    length(minus(one, two))
}

/// All steps to a neighbour, but for those over a corner.
fn steps() -> impl Iterator<Item = Cell> {
    (0..27)
        .map(|number| [number / 9 - 1, number / 3 % 3 - 1, number % 3 - 1])
        .filter(|step: &Cell| (1..3).contains(&step.iter().map(|side| side.abs()).sum::<i32>()))
}

fn stepped(cell: Cell, step: Cell) -> Cell {
    std::array::from_fn(|axis| cell[axis] + step[axis])
}

impl Space {
    pub fn new(triangles: &[[Way; 3]], low: Way, high: Way, ground: f64) -> Self {
        let sides = minus(high, low);
        let cell = sides[0].max(sides[1]).max(sides[2]) / CELLS;
        let low = low.map(|value| value - 2.0 * cell);
        let counts = sides.map(|side| (side / cell) as i32 + 5);
        let lowest = ((ground - low[1]) / cell) as i32 + 1;
        let cells = counts.iter().map(|&count| count as usize).product();
        let mut found = Self { cell, low, counts, lowest, far: vec![UNSEEN; cells] };
        let mut closed = VecDeque::new();
        for corners in triangles {
            found.close(corners, &mut closed);
        }
        found.how_far(closed);
        found
    }

    fn number(&self, [x, y, z]: Cell) -> usize {
        ((x * self.counts[1] + y) * self.counts[2] + z) as usize
    }

    /// The cell that *point* is in, or the nearest one.
    pub fn of(&self, point: Way) -> Cell {
        std::array::from_fn(|axis| {
            (((point[axis] - self.low[axis]) / self.cell) as i32).clamp(0, self.counts[axis] - 1)
        })
    }

    pub fn middle(&self, cell: Cell) -> Way {
        std::array::from_fn(|axis| self.low[axis] + (f64::from(cell[axis]) + 0.5) * self.cell)
    }

    /// Close the cells with points of a triangle, which are no further apart than a cell.
    fn close(&mut self, &[a, b, c]: &[Way; 3], closed: &mut VecDeque<Cell>) {
        let long = apart(a, b).max(apart(b, c)).max(apart(c, a));
        let parts = (1.0 + (long / (0.5 * self.cell)).floor()).min(2.0 * CELLS) as i32;
        for one in 0..=parts {
            for two in 0..=parts - one {
                let (u, v) = (f64::from(one) / f64::from(parts), f64::from(two) / f64::from(parts));
                let cell = self.of(std::array::from_fn(|axis| {
                    a[axis] + (b[axis] - a[axis]) * u + (c[axis] - a[axis]) * v
                }));
                let number = self.number(cell);
                if self.far[number] != 0 {
                    self.far[number] = 0;
                    closed.push_back(cell);
                }
            }
        }
    }

    fn inside(&self, cell: Cell) -> bool {
        (0..3).all(|axis| (0..self.counts[axis]).contains(&cell[axis])) && cell[1] >= self.lowest
    }

    fn how_far(&mut self, mut waits: VecDeque<Cell>) {
        while let Some(cell) = waits.pop_front() {
            let far = self.far[self.number(cell)];
            if far >= WIDE {
                continue;
            }
            for other in steps().map(|step| stepped(cell, step)) {
                if self.inside(other) && self.far[self.number(other)] == UNSEEN {
                    let number = self.number(other);
                    self.far[number] = far + 1;
                    waits.push_back(other);
                }
            }
        }
    }

    /// 0 where something is, up to WIDE far away from all.
    pub fn room(&self, cell: Cell) -> u8 {
        if self.inside(cell) { self.far[self.number(cell)].min(WIDE) } else { 0 }
    }

    /// Whether there is room on both sides of a step across: it does not cut a corner.
    fn passes(&self, cell: Cell, step: Cell) -> bool {
        let sides = || (0..3).filter(|&axis| step[axis] != 0);
        sides().count() == 1
            || sides().all(|side| {
                let mut other = cell;
                other[side] += step[side];
                self.room(other) > 0
            })
    }

    /// The cells from one to the other, None without a way.
    pub fn way(&self, first: Cell, last: Cell) -> Option<Vec<Cell>> {
        if !self.inside(first) {
            return None;
        }
        let mut came: Vec<Option<Cell>> = vec![None; self.far.len()];
        let mut best = vec![f64::INFINITY; self.far.len()];
        best[self.number(first)] = 0.0;
        let mut waits = BinaryHeap::from([Reverse(Waits(0.0, first))]);
        while let Some(Reverse(Waits(cost, cell))) = waits.pop() {
            if cell == last {
                let back = |&cell: &Cell| came[self.number(cell)];
                let mut found: Vec<_> = std::iter::successors(Some(last), back).collect();
                found.reverse();
                return Some(found);
            }
            if cost > best[self.number(cell)] {
                continue;
            }
            for step in steps() {
                let other = stepped(cell, step);
                let room = self.room(other);
                if room == 0 || !self.passes(cell, step) {
                    continue;
                }
                let long = f64::from(step.iter().map(|side| side.abs()).sum::<i32>()).sqrt();
                let narrow = NARROW * (1.0 / f64::from(room) - 1.0 / f64::from(WIDE));
                let (seems, number) = (cost + long * (1.0 + narrow), self.number(other));
                if seems < best[number] {
                    (best[number], came[number]) = (seems, Some(cell));
                    waits.push(Reverse(Waits(seems, other)));
                }
            }
        }
        None
    }

    /// The open cell with the most room around it that is no further from *middle*, None without
    /// any. If there is room under something it is there: over all of it is only air.
    pub fn widest(&self, middle: Way, within: f64) -> Option<Cell> {
        let mut best: Option<((bool, u8, f64), Cell)> = None;
        let [wide, high, deep] = self.counts;
        for x in 0..wide {
            for z in 0..deep {
                let closed = |&y: &i32| self.far[self.number([x, y, z])] == 0;
                let top = (0..high).rev().find(closed).unwrap_or(0);
                for y in 0..high {
                    let (cell, room) = ([x, y, z], self.room([x, y, z]));
                    let away = apart(self.middle(cell), middle);
                    if room == 0 || away >= within {
                        continue;
                    }
                    let own = ((room > 1 && y < top, room, -away), cell);
                    // Of two that are as good the first one, by x, then y, then z.
                    let better = best.is_none_or(|(before, at)| {
                        own.0.partial_cmp(&before).is_some_and(|order| {
                            order.then_with(|| at.cmp(&cell)) == Ordering::Greater
                        })
                    });
                    if better {
                        best = Some(own);
                    }
                }
            }
        }
        best.map(|(_, cell)| cell)
    }
}
