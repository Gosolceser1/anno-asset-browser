//! How what has burst off a floor turns and hangs in the air (app/tumbling.py, app/adrift.py),
//! and what a click or a push does to it (app/picked_up.py). All sizes are the viewer's.
use std::f64::consts::{PI, TAU};

pub type Point = [f64; 3];
pub type Quaternion = [f64; 4];

const ENDS: f64 = 0.3;
const LATE: f64 = 3.0;

const WAVES: Point = [0.5, 0.9, 0.7];
const SECONDS: Point = [9.0, 6.5, 11.0];
const FAR: Point = [0.008, 0.016, 0.008];
const HEAVY: f64 = 0.45;
const SWAYS: f64 = 0.3;
const SWAY_SECONDS: f64 = 8.0;
const BEGINS: f64 = 2.5;
const TURNS: f64 = 0.32;
const TOO_HEAVY: f64 = 0.45;

const OUT: f64 = 0.5;
const LIFT_SECONDS: f64 = 0.6;

/// What turns about the line `axis` through `pivot`, by `angle`.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Turn {
    pub axis: Point,
    pub angle: f64,
    pub pivot: Point,
}

/// How something that bursts off its floor turns (tumbling.Spin); `wait`: that of its floor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Spin {
    pub axis: Point,
    pub pivot: Point,
    pub most: f64,
    pub light: f64,
    pub whole: f64,
    pub wait: f64,
    pub number: u32,
}

/// Python rounds the length of a way in another manner: the last digit can differ.
pub fn long(way: &[f64]) -> f64 {
    way.iter().map(|value| value * value).sum::<f64>().sqrt()
}

pub fn ease(share: f64) -> f64 {
    share * share * (3.0 - 2.0 * share)
}

/// How far it is tipped over, 0 to 1, after a *share* of its way.
pub fn lean(share: f64) -> f64 {
    let share = share.clamp(0.0, 1.0);
    let top = LATE / (LATE + 1.0);
    let most = (share / top).powf(LATE) * (1.0 - share) / (1.0 - top);
    most.max(ENDS * share.powf(LATE))
}

pub fn quaternion(axis: Point, angle: f64) -> Quaternion {
    let half = (0.5 * angle).sin();
    [half * axis[0], half * axis[1], half * axis[2], (0.5 * angle).cos()]
}

pub fn axis_angle([x, y, z, w]: Quaternion) -> (Point, f64) {
    let far = long(&[x, y, z]);
    if far < 1.0e-9 {
        return ([0.0, 1.0, 0.0], 0.0);
    }
    ([x / far, y / far, z / far], 2.0 * far.atan2(w))
}

/// The turn *first* and after it *second*.
pub fn then([a, b, c, d]: Quaternion, [x, y, z, w]: Quaternion) -> Quaternion {
    [
        w * a + x * d + y * c - z * b,
        w * b - x * c + y * d + z * a,
        w * c + x * b - y * a + z * d,
        w * d - x * a - y * b - z * c,
    ]
}

/// How far *point*, where it is at home, goes with the *turn*.
pub fn shift(turn: &Turn, point: Point) -> Point {
    let arm: Point = std::array::from_fn(|axis| point[axis] - turn.pivot[axis]);
    let ([x, y, z], (sine, cosine)) = (turn.axis, turn.angle.sin_cos());
    let along = (1.0 - cosine) * (x * arm[0] + y * arm[1] + z * arm[2]);
    let cross = [y * arm[2] - z * arm[1], z * arm[0] - x * arm[2], x * arm[1] - y * arm[0]];
    std::array::from_fn(|axis| {
        (cosine - 1.0) * arm[axis] + sine * cross[axis] + along * turn.axis[axis]
    })
}

/// Its way and its angle, *seconds* after the building burst.
pub fn adrift(spin: &Spin, seconds: f64) -> (Point, f64) {
    let begun = (seconds / BEGINS).min(1.0);
    let [x, y, z] = spin.pivot;
    let place = TAU * (x * WAVES[0] + y * WAVES[1] + z * WAVES[2]) / spin.whole;
    let far = begun * spin.whole * (HEAVY + (1.0 - HEAVY) * spin.light);
    let wave =
        |axis: usize, place: f64| far * FAR[axis] * (place - TAU * seconds / SECONDS[axis]).sin();
    let way = [wave(0, place), wave(1, place * 1.3), wave(2, place * 1.6)];
    let angle = begun * SWAYS * spin.light * (place - TAU * seconds / SWAY_SECONDS).sin();
    let lighter = (spin.light - TOO_HEAVY).max(0.0) / (1.0 - TOO_HEAVY);
    let turned = TURNS * lighter * seconds;
    (way, angle + (turned + PI).rem_euclid(TAU) - PI)
}

/// What was clicked (picked_up.Lift).
#[derive(Clone)]
pub struct Lift {
    /// Which one of those that Python told.
    pub place: u32,
    pub numbers: Vec<u32>,
    pub toward: Point,
    pub front: Quaternion,
    pub share: f64,
    pub out: bool,
}

impl Lift {
    /// True while it moves.
    pub fn step(&mut self, seconds: f64) -> bool {
        let goal = if self.out { 1.0 } else { 0.0 };
        if self.share == goal {
            return false;
        }
        let by = seconds / LIFT_SECONDS;
        self.share = if self.out { (self.share + by).min(1.0) } else { (self.share - by).max(0.0) };
        true
    }

    /// Its turn and its way for those that it had while adrift.
    pub fn moved(&self, spin: &Spin, turn: Turn, way: Point) -> (Turn, Point) {
        let (share, back) = (ease(self.share), 1.0 - ease(self.share));
        let (axis, angle) =
            axis_angle(between(quaternion(turn.axis, turn.angle), self.front, share));
        let far = OUT * spin.whole * share;
        let way = std::array::from_fn(|axis| way[axis] * back + self.toward[axis] * far);
        (Turn { axis, angle, pivot: spin.pivot }, way)
    }
}

/// The turn a *share* of the shorter way from *old* to *new*.
fn between(old: Quaternion, mut new: Quaternion, share: f64) -> Quaternion {
    let mut dot: f64 = old.iter().zip(&new).map(|(a, b)| a * b).sum();
    if dot < 0.0 {
        dot = -dot;
        new = new.map(|value| -value);
    }
    let apart = dot.min(1.0).acos();
    if apart < 1.0e-4 {
        return new;
    }
    let (first, second) = (((1.0 - share) * apart).sin(), (share * apart).sin());
    std::array::from_fn(|axis| (old[axis] * first + new[axis] * second) / apart.sin())
}

/// What a hand let go at a speed: it glides on (picked_up.Push).
#[derive(Clone)]
pub struct Push {
    pub place: u32,
    pub pieces: Vec<u32>,
    pub speed: Point,
    pub glides: f64,
    pub least: f64,
}

impl Push {
    /// The way of this step, None once it rests.
    pub fn step(&mut self, seconds: f64) -> Option<Point> {
        if long(&self.speed) < self.least {
            return None;
        }
        let left = (-seconds / self.glides).exp();
        let way = self.speed.map(|value| value * self.glides * (1.0 - left));
        self.speed = self.speed.map(|value| value * left);
        Some(way)
    }
}
