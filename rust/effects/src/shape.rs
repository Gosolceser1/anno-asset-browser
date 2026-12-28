//! Boxes, turns and the pose of a piece: app/exploded_layout.py, app/tumbling.py.
use std::f64::consts::{FRAC_PI_2, TAU};

use crate::turn;

pub type Way = [f64; 3];
pub type Turn = [f64; 4];

pub const STILL: Way = [0.0; 3];
pub const UPRIGHT: Way = [0.0, 1.0, 0.0];
pub const UNTURNED: Turn = [0.0, 0.0, 0.0, 1.0];
/// The unit ways (x, z) along the axes.
pub const AXES: [[f64; 2]; 4] = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub low: Way,
    pub high: Way,
}

impl Block {
    pub fn middle(&self) -> Way {
        std::array::from_fn(|axis| (self.low[axis] + self.high[axis]) * 0.5)
    }

    pub fn diagonal(&self) -> f64 {
        length(minus(self.high, self.low))
    }

    /// How far it is from a *point*; 0: that is inside.
    pub fn far(&self, point: Way) -> f64 {
        length(std::array::from_fn(|axis| {
            (self.low[axis] - point[axis]).max(point[axis] - self.high[axis]).max(0.0)
        }))
    }

    /// Half of how wide, high and deep it is with that *turn*.
    pub fn halves(&self, turn: Turn) -> Way {
        let [x, y, z, w] = turn;
        let rows = [
            [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - w * z), 2.0 * (x * z + w * y)],
            [2.0 * (x * y + w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - w * x)],
            [2.0 * (x * z - w * y), 2.0 * (y * z + w * x), 1.0 - 2.0 * (x * x + y * y)],
        ];
        let sizes = minus(self.high, self.low);
        rows.map(|row| {
            0.5 * summed(std::array::from_fn::<f64, 3, _>(|at| row[at].abs() * sizes[at]))
        })
    }

    /// It without what is under the *ground*: a wall on a deep foundation is not high.
    pub fn over(&self, ground: f64) -> Self {
        let mut found = *self;
        if self.low[1] < ground && ground < self.high[1] {
            found.low[1] = ground;
        }
        found
    }
}

/// What turns about the line *axis* through *pivot*.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spin {
    pub axis: Way,
    pub pivot: Way,
}

impl Spin {
    /// How far *point*, where it is at home, goes when it has turned by *angle*.
    pub fn shift(&self, angle: f64, point: Way) -> Way {
        turn::shift(&self.axis, angle, &self.pivot, &point)
    }
}

/// Where a piece is: its way off its place, the radians it is turned, the share of it that is not
/// drawn, and what it turns about, None for that of its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub way: Way,
    pub angle: f64,
    pub faded: f64,
    pub spin: Option<Spin>,
}

pub const HOME: Pose = Pose { way: STILL, angle: 0.0, faded: 0.0, spin: None };

impl Pose {
    pub fn new(way: Way, angle: f64, faded: f64) -> Self {
        Self { way, angle, faded, spin: None }
    }

    /// What is off its place by *way* and has that *turn* about the *middle* of its box.
    pub fn turned(way: Way, turn: Turn, middle: Way) -> Self {
        let (axis, angle) = axis_angle(turn);
        let spin = (angle != 0.0).then_some(Spin { axis, pivot: middle });
        Self { way, angle, faded: 0.0, spin }
    }
}

/// The sum as Python has it, with what gets lost on the way (Neumaier): two sides on which a
/// piece may come to lie are often equally good, and the last digit chooses.
pub fn summed<const N: usize>(values: [f64; N]) -> f64 {
    let (mut sum, mut lost) = (0.0_f64, 0.0);
    for value in values {
        let more = sum + value;
        lost += if sum.abs() >= value.abs() { (sum - more) + value } else { (value - more) + sum };
        sum = more;
    }
    sum + lost
}

pub fn minus(point: Way, other: Way) -> Way {
    std::array::from_fn(|axis| point[axis] - other[axis])
}

pub fn plus(point: Way, other: Way) -> Way {
    std::array::from_fn(|axis| point[axis] + other[axis])
}

pub fn length(way: Way) -> f64 {
    way[0].hypot(way[1]).hypot(way[2])
}

/// The turn *first* and after it *second*.
pub fn then(first: Turn, second: Turn) -> Turn {
    let ([a, b, c, d], [x, y, z, w]) = (first, second);
    [
        w * a + x * d + y * c - z * b,
        w * b - x * c + y * d + z * a,
        w * c + x * b - y * a + z * d,
        w * d - x * a - y * b - z * c,
    ]
}

pub fn about(axis: Way, angle: f64) -> Turn {
    turn::about(&axis, angle)
}

/// The unit way and the angle of a turn.
pub fn axis_angle(turn: Turn) -> (Way, f64) {
    let [x, y, z, w] = turn;
    let long = length([x, y, z]);
    if long < 1.0e-9 {
        return (UPRIGHT, 0.0);
    }
    ([x / long, y / long, z / long], 2.0 * long.atan2(w))
}

/// The one of all turns after which the sides of a box are level and upright that is the
/// nearest to *turn*.
pub fn squared(turn: Turn) -> Turn {
    let quarters = [0.0, 1.0, 2.0, 3.0].map(|number| FRAC_PI_2 * number);
    let (mut best, mut most) = (UNTURNED, f64::NEG_INFINITY);
    for turned in quarters {
        for axis in [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0]] {
            for tipped in quarters {
                let one = then(about(UPRIGHT, turned), about(axis, tipped));
                let near = summed(std::array::from_fn::<f64, 4, _>(|at| one[at] * turn[at])).abs();
                if near > most {
                    (best, most) = (one, near);
                }
            }
        }
    }
    best
}

/// What turns about the edge of *block* on its side *to*, one of AXES, at that *height*.
pub fn hinge(block: &Block, height: f64, to: [f64; 2]) -> Spin {
    let ahead = if to[0] != 0.0 { 0 } else { 2 };
    let mut pivot = block.middle();
    pivot[1] = height;
    pivot[ahead] = if to[0] + to[1] > 0.0 { block.high[ahead] } else { block.low[ahead] };
    Spin { axis: [to[1], 0.0, -to[0]], pivot }
}

/// *angle* less all whole turns, the shorter way round.
pub fn shorter(angle: f64) -> f64 {
    angle - TAU * (angle / TAU).round_ties_even()
}
