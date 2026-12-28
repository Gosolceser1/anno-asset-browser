//! One volley at the burning hole: where the archers stand, which spots they hit and what is
//! where at each second. How many come, where they stand and what they hit is the viewer's; how
//! they shoot and how the arrow flies is the game's (`troop`, `flight`). The twin of the free
//! part of app/volley.py.
use std::f64::consts::TAU;

use anno_effects::shape::{Block, Way};
use anno_render::matrix::{Matrix, cross, dot};

use super::edge;
use super::fire::Chance;
use super::flight::{Flight, reaches};
use super::hole::{distance, minus};
use super::points::Triangle;
use super::troop::Drill;

pub const MANY: usize = 5;
const APART: f64 = 1.3; // archers' heights from one to the next
const CLEAR: f64 = 1.2; // the same between the first row and the building
const STEEP: f64 = 1.35; // times the way at which the arrow would still rise when it hits
/// They stand beside the way you look, not in it; the first where all can be seen. Degrees.
const ASIDES: [f64; 10] = [38.0, -38.0, 60.0, -60.0, 20.0, -20.0, 85.0, -85.0, 110.0, -110.0];
const LATEST: f64 = 0.55; // seconds the last archer waits before drawing the bow
const SPREAD: [f64; 2] = [0.45, 1.25]; // of the hole's radius: how far beside its middle they hit
/// Where the height map of an island has no height, as here without one, Anno 117 takes 0
/// (0x143bc41a4). A foundation reaches below it.
const GROUND: f64 = 0.0;
const FACED: f64 = 0.35; // how directly they stand in front of the wall, 1 is straight
const SAME_WALL: f64 = 0.5; // of its radius: how much nearer or farther the others may hit
const NEARER: [f64; 3] = [1.0, 0.6, 0.3]; // of that way, where there is no wall
const DEEP: f64 = 0.45; // of its half length: how far an arrow sticks in the wall
const COMES: f64 = 0.35; // seconds in which they appear
const GOES: f64 = 0.8; // and vanish
const STAYS: f64 = 1.5; // seconds after the hole is open

#[derive(Clone, Copy, Debug)]
pub struct Archer {
    pub place: Way,
    /// Around y.
    turn: f64,
    /// Seconds after the volley began.
    draws: f64,
    pub flight: Flight,
}

/// An archer at one moment.
pub struct Stance {
    pub matrix: Matrix,
    /// Whether it shoots, and the second of that or of its waiting.
    pub shoots: bool,
    pub seconds: f64,
}

/// An arrow in the air or in the wall.
pub struct Arrow {
    pub number: usize,
    pub middle: Way,
    pub way: Way,
    /// Seconds since it left the bow, and since it hit.
    pub flies: f64,
    pub sticks: Option<f64>,
}

fn turned([x, y, z]: Way, turn: f64) -> Way {
    let (sin, cos) = turn.sin_cos();
    [x * cos + z * sin, y, z * cos - x * sin]
}

/// The matrix of an arrow at *place* whose *tip* (its end on x) looks along *way*.
pub fn pointed(place: Way, way: Way, tip: f64) -> Matrix {
    let x = way.map(|own| own * tip);
    let flat = x[0].hypot(x[2]);
    let flat = if flat == 0.0 { 1.0 } else { flat };
    let z = [-x[2] / flat, 0.0, x[0] / flat];
    let y = cross(z, x);
    let mut found = [0.0; 16];
    for (column, own) in [x, y, z, place].iter().enumerate() {
        found[4 * column..4 * column + 3].copy_from_slice(own);
    }
    found[15] = 1.0;
    found
}

/// How far it is from *point* along the level *way* out of the box.
fn leaves_box(point: Way, way: Way, block: &Block) -> f64 {
    let far = [0, 2].into_iter().filter(|&axis| way[axis].abs() > 1e-9).map(|axis| {
        let end = if way[axis] > 0.0 { block.high } else { block.low };
        (end[axis] - point[axis]) / way[axis]
    });
    let far = far.fold(f64::INFINITY, f64::min);
    if far.is_finite() { far.max(0.0) } else { 0.0 }
}

/// *way* over the ground, of length 1; None when it goes up or down.
fn flat(way: Way) -> Option<Way> {
    let (long, whole) = (way[0].hypot(way[2]), dot(way, way).sqrt());
    (whole > 0.0 && long > 0.05 * whole).then(|| [way[0] / long, 0.0, way[2] / long])
}

/// How far along *way* from *start* the triangle is hit.
fn hit([a, b, c]: [Way; 3], start: Way, way: Way) -> Option<f64> {
    let (u, v) = (minus(b, a), minus(c, a));
    let p = cross(way, v);
    let under = dot(u, p);
    if under.abs() < 1e-12 {
        return None;
    }
    let s = minus(start, a);
    let first = dot(s, p) / under;
    let q = cross(s, u);
    let second = dot(way, q) / under;
    let is_in = (0.0..=1.0).contains(&first) && second >= 0.0 && first + second <= 1.0;
    is_in.then(|| dot(v, q) / under)
}

/// Where the wall at *target* looks, over the ground, on the side of the camera; None for a roof
/// or a floor or when none of *triangles* is there.
pub fn faces(triangles: &[Triangle], target: Way, toward: Way) -> Option<Way> {
    let hits = triangles.iter().filter_map(|own| Some((hit(own.corners, target, toward)?, own)));
    let (_, own) = hits.min_by(|one, two| one.0.abs().total_cmp(&two.0.abs()))?;
    let [a, b, c] = own.corners;
    let facing = cross(minus(b, a), minus(c, a));
    if facing[1].abs() > facing[0].hypot(facing[2]) {
        return None;
    }
    let sign = if dot(facing, toward) >= 0.0 { 1.0 } else { -1.0 };
    flat(facing.map(|own| own * sign))
}

/// The ways aside from which they see a wall that looks to *wall* (`faces`), in radians.
pub fn sides(toward: Way, wall: Option<Way>) -> Vec<f64> {
    let toward = flat(toward).unwrap_or([0.0, 0.0, 1.0]);
    let all = ASIDES.map(f64::to_radians);
    let sees = |own: &f64| wall.is_none_or(|wall| dot(turned(toward, *own), wall) >= FACED);
    let found: Vec<f64> = all.into_iter().filter(sees).collect();
    if found.is_empty() { all.to_vec() } else { found }
}

/// Those who shoot at *target*, *aside* of the way *toward* the camera and outside the box of the
/// building.
pub fn line_up(own: &Drill, target: Way, toward: Way, block: &Block, aside: f64) -> [Archer; MANY] {
    let way = turned(flat(toward).unwrap_or([0.0, 0.0, 1.0]), aside);
    let beside = [way[2], 0.0, -way[0]];
    let ground = if block.high[1] > GROUND { block.low[1].max(GROUND) } else { block.low[1] };
    let height = target[1] - ground - own.bow[1];
    let far = leaves_box(target, way, block) + CLEAR * own.tall;
    let far = far.max(STEEP * reaches(height, own.angle));
    let mut chance = Chance::new();
    std::array::from_fn(|number| {
        let side = if number % 2 == 1 { 1.0 } else { -1.0 };
        let row = number.div_ceil(2) as f64 * side;
        let behind = 0.5 * (number % 2) as f64 + chance.within(0.0, 0.25);
        let (back, along) = (far + own.tall * behind, row * APART * own.tall);
        let at = |axis: usize| target[axis] + way[axis] * back + beside[axis] * along;
        let later = if number > 0 { chance.within(0.1, LATEST) } else { 0.0 };
        aimed(own, [at(0), ground, at(2)], COMES + later, target)
    })
}

/// An archer at *place*, turned to *target*, with the way of the arrow.
fn aimed(own: &Drill, place: Way, draws: f64, target: Way) -> Archer {
    let turn = (place[2] - target[2]).atan2(target[0] - place[0]) - own.turned;
    let bow = turned(own.bow, turn);
    let start = [0, 1, 2].map(|axis| place[axis] + bow[axis]);
    let flight = Flight { start, target, speed: own.speed, angle: own.angle };
    Archer { place, turn, draws, flight }
}

/// A spot on the wall for each but the first, who hits *target* along *way*; None: there is no
/// wall. The first one looks for all: the outer ones see the wall too much from the side.
pub fn spots(
    triangles: &[Triangle],
    target: Way,
    radius: f64,
    way: Way,
) -> [Option<Way>; MANY - 1] {
    let long = way[0].hypot(way[2]);
    let long = if long == 0.0 { 1.0 } else { long };
    let beside = [-way[2] / long, 0.0, way[0] / long];
    let mut chance = Chance::new();
    std::array::from_fn(|number| {
        let turn = TAU * (number + 1) as f64 / (MANY - 1) as f64 + chance.within(-0.5, 0.5);
        let wide = radius * chance.within(SPREAD[0], SPREAD[1]);
        NEARER.iter().find_map(|share| {
            let (up, along) = (wide * share * turn.sin(), wide * share * turn.cos());
            let spot = [0, 1, 2]
                .map(|axis| target[axis] + beside[axis] * along + if axis == 1 { up } else { 0.0 });
            let hits = triangles.iter().filter_map(|own| hit(own.corners, spot, way));
            let away = hits.min_by(|one, two| one.abs().total_cmp(&two.abs()))?;
            let is_near = away.abs() <= SAME_WALL * radius;
            is_near.then(|| [0, 1, 2].map(|axis| spot[axis] + way[axis] * away))
        })
    })
}

pub struct Volley {
    own: Drill,
    /// The middle of the hole.
    target: Way,
    pub archers: [Archer; MANY],
    /// The second at which the first arrow hits.
    pub hits: f64,
}

impl Volley {
    pub fn new(own: Drill, target: Way, archers: [Archer; MANY]) -> Self {
        let first = &archers[0];
        let hits = first.draws + own.leaves + first.flight.seconds();
        Self { own, target, archers, hits }
    }

    /// Let all but the first aim at their *spots*; those without one hit his. Who has shot by
    /// *seconds* does not turn any more.
    pub fn aims(&mut self, spots: &[Option<Way>; MANY - 1], seconds: f64) {
        for (archer, spot) in self.archers[1..].iter_mut().zip(spots) {
            if let Some(spot) = spot.filter(|_| seconds < archer.draws) {
                *archer = aimed(&self.own, archer.place, archer.draws, spot);
            }
        }
    }

    /// The second at which the last archer has gone.
    pub fn ends(&self) -> f64 {
        self.hits + edge::SECONDS + STAYS + GOES
    }

    /// 0 to 1: how much of the archers there is.
    pub fn shown(&self, seconds: f64) -> f64 {
        (seconds / COMES).min((self.ends() - seconds) / GOES).clamp(0.0, 1.0)
    }

    pub fn stances(&self, seconds: f64) -> Vec<Stance> {
        if self.shown(seconds) <= 0.0 {
            return Vec::new();
        }
        let stance = |own: &Archer| {
            let since = (seconds - own.draws).max(0.0);
            let shoots = since < self.own.shoots;
            let seconds = if shoots { since } else { since - self.own.shoots };
            Stance {
                matrix: crate::shipped::placed(own.place, 1.0, own.turn, 1.0),
                shoots,
                seconds,
            }
        };
        self.archers.iter().map(stance).collect()
    }

    /// Every arrow in the air or in the wall. *gone*: how far the hole has burned open.
    pub fn arrows(&self, seconds: f64, gone: f64) -> Vec<Arrow> {
        let arrow = |(number, own): (usize, &Archer)| {
            let flies = seconds - own.draws - self.own.leaves;
            let sticks = flies - own.flight.seconds();
            let has_burned = sticks >= 0.0 && distance(own.flight.target, self.target) < gone;
            if flies < 0.0 || has_burned {
                return None;
            }
            let (place, way) = own.flight.at(flies);
            // The place is the tip's: it is what hits.
            let back = self.own.half * if sticks >= 0.0 { 1.0 - DEEP } else { 1.0 };
            let middle = [0, 1, 2].map(|axis| place[axis] - way[axis] * back);
            Some(Arrow { number, middle, way, flies, sticks: (sticks >= 0.0).then_some(sticks) })
        };
        self.archers.iter().enumerate().filter_map(arrow).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DRILL: Drill = Drill {
        shoots: 2.0,
        leaves: 1.0,
        bow: [0.5, 1.4, 0.0],
        turned: 0.0,
        tall: 1.8,
        speed: 10.0,
        angle: 40.0,
        half: 0.4,
        tip: -1.0,
    };
    const BLOCK: Block = Block { low: [-3.0, -1.0, -3.0], high: [3.0, 6.0, 3.0] };
    const TARGET: Way = [0.0, 3.0, 3.0];
    const EYE: Way = [0.0, 0.0, 1.0];

    fn wall() -> [Triangle; 1] {
        let corners = [[-90.0, -90.0, 3.0], [90.0, -90.0, 3.0], [0.0, 90.0, 3.0]];
        [Triangle { corners, uvs: [[0.0; 2]; 3], material: 0, moved: false }]
    }

    #[test]
    fn they_stand_outside_on_the_ground_and_hit_the_wall() {
        let wall = wall();
        assert_eq!(faces(&wall, TARGET, EYE), Some(EYE));
        assert!(!sides(EYE, Some(EYE)).contains(&110.0_f64.to_radians()));
        let archers = line_up(&DRILL, TARGET, EYE, &BLOCK, 0.6);
        assert!(archers.iter().all(|own| own.place[1] == 0.0 && own.place[2] > 3.0));
        let first = archers[0].flight;
        let way = first.at(first.seconds()).1;
        let spots = spots(&wall, TARGET, 1.0, way);
        assert!(spots.iter().all(|own| own.is_some_and(|own| (own[2] - 3.0).abs() < 1e-9)));
        let mut volley = Volley::new(DRILL, TARGET, archers);
        volley.aims(&spots, 0.0);
        assert!(volley.archers[1].flight.target != TARGET);
        // The arrow leaves where the bow is.
        let [x, y, z] = turned(DRILL.bow, volley.archers[1].turn);
        let [a, b, c] = volley.archers[1].place;
        assert_eq!(volley.archers[1].flight.start, [a + x, b + y, c + z]);
        assert!(volley.arrows(COMES + 0.9, 0.0).is_empty());
        let hits = volley.hits;
        assert!(volley.arrows(hits - 0.01, 0.0)[0].sticks.is_none());
        assert_eq!(volley.arrows(hits + 9.0, 0.0).len(), MANY);
        assert!(volley.arrows(hits + 9.0, 5.0).is_empty());
        assert!(volley.shown(hits) == 1.0 && volley.stances(volley.ends()).is_empty());
    }
}
