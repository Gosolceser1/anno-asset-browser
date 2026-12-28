//! Looks how deep the bodies of a film are in each other and in the ground: a check of what the
//! card worked out (rigid_bodies.glsl), with the same boxes and points as there.
use crate::chunks::turned;
use crate::film::Film;
use crate::rigid_bodies::{FRAMES, Job};
use crate::shape::{Way, minus, plus};

const THINNER: f64 = 0.96; // the boxes are that much smaller than what they stand for, as there
const LEAST: f64 = 0.003;
const FORGETS: f64 = 0.7; // seconds in which what stood in each other at the start comes apart
const EACH: usize = 6; // it looks at every so many-th picture

type Stands = (Way, [f64; 4]);

/// In shares of the size of the building.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Overlaps {
    /// The deepest of two bodies at any time, and when all is over.
    pub ever: f64,
    pub last: f64,
    /// The mean of all that touch, when all is over.
    pub mean: f64,
    /// How deep one is in the ground then.
    pub under: f64,
}

/// The 8 corners, and the middles of the sides.
fn points(half: Way) -> impl Iterator<Item = Way> {
    let corner = |n: usize| [0, 1, 2].map(|axis| if n >> axis & 1 == 1 { 1.0 } else { -1.0 });
    let side = |n: usize| {
        let mut way = [0.0; 3];
        way[n / 2] = if n % 2 == 1 { 1.0 } else { -1.0 };
        way
    };
    let all = (0..8).map(corner).chain((0..6).map(side));
    all.map(move |way| std::array::from_fn(|axis| way[axis] * half[axis]))
}

/// How deep a point of one is in the box of the other.
fn within(a: Way, one: &Stands, b: Way, other: &Stands) -> f64 {
    let back = [-other.1[0], -other.1[1], -other.1[2], other.1[3]];
    let deep = |own: Way| {
        let at = turned(minus(plus(turned(own, one.1), one.0), other.0), back);
        (0..3).map(|axis| b[axis] - at[axis].abs()).fold(f64::INFINITY, f64::min)
    };
    points(a).map(deep).fold(0.0, f64::max)
}

/// None when the *film* is not that of the *job*.
pub fn of(job: &Job, film: &[f32]) -> Option<Overlaps> {
    let many = job.bodies.len();
    let film = Film::new(film, many)?;
    let halves: Vec<Way> =
        job.bodies.iter().map(|own| own.half.map(|side| (side * THINNER).max(LEAST))).collect();
    let deep = |all: &[Stands], one: usize, other: usize| {
        let (a, b) = (halves[one], halves[other]);
        within(a, &all[one], b, &all[other]).max(within(b, &all[other], a, &all[one]))
    };
    let stands = |picture: usize| -> Vec<Stands> {
        (0..many).map(|body| film.pose(body, picture as f64)).collect()
    };
    let first = stands(0);
    let pairs = || (0..many).flat_map(|one| (one + 1..many).map(move |other| (one, other)));
    let stood: Vec<f64> = pairs().map(|(one, other)| deep(&first, one, other)).collect();
    let (mut found, last) = (Overlaps::default(), job.pictures() - 1);
    for picture in (0..last).step_by(EACH).chain([last]) {
        let (now, seconds) = (stands(picture), picture as f64 / FRAMES as f64);
        let (mut sum, mut touch) = (0.0, 0);
        found.last = 0.0;
        for ((one, other), stood) in pairs().zip(&stood) {
            let free = [one, other].map(|body| job.bodies[body].free);
            let Some(since) = free.into_iter().flatten().reduce(f64::max) else { continue };
            if seconds < since {
                continue;
            }
            let own = deep(&now, one, other) - stood * (-(seconds - since) / FORGETS).exp();
            if own > 0.0 {
                (sum, touch, found.last) = (sum + own, touch + 1, own.max(found.last));
            }
        }
        found.ever = found.ever.max(found.last);
        found.mean = sum / f64::from(touch.max(1));
        let lowest = (0..many).filter(|&body| job.bodies[body].free.is_some()).flat_map(|body| {
            let (at, turn) = now[body];
            points(halves[body]).map(move |own| turned(own, turn)[1] + at[1])
        });
        found.under = (job.ground - lowest.fold(f64::INFINITY, f64::min)).max(0.0);
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_corner_is_as_deep_as_it_went_in() {
        let upright = [0.0, 0.0, 0.0, 1.0];
        let (one, other) = (([0.0; 3], upright), ([1.7, 0.1, 0.0], upright));
        let deep = within([1.0; 3], &one, [1.0; 3], &other);
        assert!((deep - 0.3).abs() < 1e-12, "{deep}");
        assert_eq!(within([1.0; 3], &one, [1.0; 3], &([2.5, 0.0, 0.0], upright)), 0.0);
    }
}
