//! How something heavy comes down and comes to rest: app/falling.py, app/heaps.py.
use std::f64::consts::{FRAC_PI_2, TAU};

use crate::shape::{Block, Turn, UNTURNED, UPRIGHT, Way, about, axis_angle, squared, then};

const FLIES: f64 = 0.86; // of its way over the ground: the rest of it slides
const LEAST: f64 = 0.3; // seconds even the shortest fall takes
const STAYS: f64 = 0.85; // of its height: what would not get lower than that does not tip over
const TOWARDS: f64 = 0.02; // of its diagonal: so much counts to which side it falls
const FIELDS: usize = 24; // a heap is measured in so many squares each way
const HOLDS: f64 = 0.25; // the share of the ground under a piece that is as high as it lies

/// Something hits what is under it: see falling.Landing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landing {
    pub at: f64,
    pub hard: f64,
    pub place: Way,
    pub half: [f64; 2],
    pub dusty: f64,
    pub way: Option<Way>,
}

/// The Landing of *block* where it stands; what reaches into the *ground* hits that.
pub fn landing(block: &Block, at: f64, hard: f64, ground: f64, dusty: f64) -> Landing {
    let ([x, _, z], [wide, _, deep]) = (block.middle(), block.halves(UNTURNED));
    let place = [x, block.low[1].max(ground), z];
    Landing { at, hard, place, half: [wide, deep], dusty, way: None }
}

/// (the turn, how high its middle is over what it lies on) of what is in *block* at rest: on its
/// broad side. *turn*: with which it comes; *out*: the way (x, z) it tips over, if it does;
/// *askew*: radians about the upright.
pub fn rest(block: &Block, turn: Turn, out: [f64; 2], askew: f64) -> (Turn, f64) {
    let (turn, high) = (squared(turn), block.diagonal());
    let sides = [[0.0, 0.0], [1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]];
    let mut found = sides.map(|[x, z]| {
        let tips = x != 0.0 || z != 0.0;
        let own = if tips { then(turn, about([z, 0.0, -x], FRAC_PI_2)) } else { turn };
        let half = block.halves(own)[1];
        let counts = half * if tips { 1.0 } else { STAYS };
        let worse = counts - TOWARDS * high * (x * out[0] + z * out[1]);
        [worse, half, own[0], own[1], own[2], own[3]]
    });
    found.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let [_, half, x, y, z, w] = found[0];
    (then([x, y, z, w], about(UPRIGHT, askew)), half)
}

/// From one turn to another, the shorter way round, and *over* whole turns more.
#[derive(Clone, Copy, Debug)]
pub struct Turning {
    turn: Turn,
    axis: Way,
    angle: f64,
}

impl Turning {
    pub fn new(turn: Turn, rests: Turn, over: f64) -> Self {
        let mut between = then([-turn[0], -turn[1], -turn[2], turn[3]], rests);
        if between[3] < 0.0 {
            between = between.map(|value| -value);
        }
        let (axis, angle) = axis_angle(between);
        Self { turn, axis, angle: angle + TAU * over }
    }

    /// The turn after that *share* of it.
    pub fn at(&self, share: f64) -> Turn {
        then(self.turn, about(self.axis, self.angle * share))
    }
}

/// How a fall begins: off its place by *way*, thrown *up* so fast, *over* whole turns.
#[derive(Clone, Copy, Debug)]
pub struct Begins {
    pub way: Way,
    pub turn: Turn,
    pub up: f64,
    pub over: f64,
}

/// See falling.Fall.
#[derive(Clone, Copy, Debug)]
pub struct Fall {
    start: Way,
    end: Way,
    pull: f64,
    up: f64,
    slides: f64,
    turning: Turning,
    pub lasts: f64,
}

impl Fall {
    pub fn new(begins: &Begins, end: Way, rests: Turn, pull: f64) -> Self {
        let (down, up) = (end[1] - begins.way[1], begins.up);
        let lasts = LEAST.max((up + (up * up - 2.0 * pull * down).max(0.0).sqrt()) / pull);
        Self {
            start: begins.way,
            end,
            pull,
            up: down / lasts + 0.5 * pull * lasts,
            slides: 2.0 * (1.0 - FLIES) / FLIES * lasts,
            turning: Turning::new(begins.turn, rests, begins.over),
            lasts,
        }
    }

    /// Seconds until it lies still.
    pub fn ends(&self) -> f64 {
        self.lasts + self.slides
    }

    /// Seconds until it is the highest.
    pub fn top(&self) -> f64 {
        (self.up / self.pull).max(0.0).min(self.lasts)
    }

    /// (its way, its turn) so many seconds after it was let go.
    pub fn at(&self, gone: f64) -> (Way, Turn) {
        let share = (gone / self.lasts).min(1.0);
        let slid = ((gone - self.lasts) / self.slides).clamp(0.0, 1.0);
        let going = FLIES * share + (1.0 - FLIES) * slid * (2.0 - slid);
        let ([x, y, z], [to_x, to_y, to_z]) = (self.start, self.end);
        let high =
            if share < 1.0 { y + self.up * gone - 0.5 * self.pull * gone * gone } else { to_y };
        ([x + (to_x - x) * going, high, z + (to_z - z) * going], self.turning.at(share))
    }
}

/// A heap of what has come down: how high the next piece comes to lie on it.
pub struct Heap {
    low: [f64; 2],
    step: f64,
    high: Vec<[f64; FIELDS]>,
}

impl Heap {
    pub fn new(middle: [f64; 2], wide: f64, ground: f64) -> Self {
        let low = middle.map(|at| at - 0.5 * wide);
        Self { low, step: wide.max(1e-6) / FIELDS as f64, high: vec![[ground; FIELDS]; FIELDS] }
    }

    /// The squares along that axis that are under what is there.
    fn under(&self, axis: usize, middle: f64, half: f64) -> std::ops::RangeInclusive<usize> {
        let square = |at: f64| {
            ((at - self.low[axis]) / self.step).trunc().clamp(0.0, FIELDS as f64 - 1.0) as usize
        };
        square(middle - half)..=square(middle + half)
    }

    /// How high something lies at the point (x, z) *place*, *half* as wide and deep.
    pub fn holds(&self, place: [f64; 2], half: [f64; 2]) -> f64 {
        let own = self.under(1, place[1], half[1]);
        let rows = &self.high[self.under(0, place[0], half[0])];
        let mut found: Vec<f64> = rows.iter().flat_map(|row| &row[own.clone()]).copied().collect();
        found.sort_by(|a, b| b.total_cmp(a));
        found[(HOLDS * (found.len() as f64 - 1.0)) as usize]
    }

    /// Something lies there from now on, up to the height *top*.
    pub fn lies(&mut self, place: [f64; 2], half: [f64; 2], top: f64) {
        let (own, rows) = (self.under(1, place[1], half[1]), self.under(0, place[0], half[0]));
        for row in &mut self.high[rows] {
            for high in &mut row[own.clone()] {
                *high = high.max(top);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WALL: Block = Block { low: [-0.1, 0.0, -2.0], high: [0.1, 3.0, 2.0] };

    #[test]
    fn a_wall_comes_to_lie_on_its_broad_side() {
        let (_, half) = rest(&WALL, UNTURNED, [1.0, 0.0], 0.3);
        assert!((half - 0.1).abs() < 1e-12);
    }

    #[test]
    fn a_fall_begins_and_ends_where_it_should() {
        let begins = Begins { way: [0.0, 5.0, 0.0], turn: UNTURNED, up: 1.0, over: 1.0 };
        let fall = Fall::new(&begins, [2.0, -1.0, 3.0], UNTURNED, 9.0);
        assert_eq!(fall.at(0.0), (begins.way, UNTURNED));
        let (way, _) = fall.at(fall.ends() + 1.0);
        assert!(way.iter().zip([2.0, -1.0, 3.0]).all(|(a, b)| (a - b).abs() < 1e-12));
        assert!(fall.at(fall.top()).0[1] > 5.0);
    }

    #[test]
    fn a_second_piece_lies_on_the_first() {
        let mut heap = Heap::new([0.0, 0.0], 10.0, 0.0);
        assert_eq!(heap.holds([1.0, 1.0], [0.5, 0.5]), 0.0);
        heap.lies([1.0, 1.0], [0.5, 0.5], 2.0);
        assert_eq!(heap.holds([1.0, 1.0], [0.5, 0.5]), 2.0);
        assert_eq!(heap.holds([-3.0, 1.0], [0.5, 0.5]), 0.0);
    }
}
