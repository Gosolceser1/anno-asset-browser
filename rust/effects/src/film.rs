//! What the graphics card worked out of the bodies that hit each other: app/rigid_bodies.py,
//! Film, and how a piece goes over from its effect to that: app/collisions.py, poses.
use crate::shape::{Pose, STILL, UPRIGHT};
use crate::turn;

/// Numbers for each picture and body: its place, how hard it was hit, its turn.
const EACH: usize = 8;

pub struct Film<'a> {
    data: &'a [f32],
    bodies: usize,
    last: usize,
}

/// How a piece leaves its effect.
#[repr(C)]
pub struct Leaves {
    /// The second from which on it is on its own, and in how many the film takes over.
    at: f64,
    blends: f64,
    /// Pictures a second in the film.
    frames: f64,
    /// The size of the model, and where its middle is on the ground.
    size: f64,
    zero: [f64; 3],
    /// Where the effect itself has the piece: its way, and a turn by *angle* about *axis* at
    /// *pivot*, none at all with *turns* 0.
    offset: [f64; 3],
    axis: [f64; 3],
    pivot: [f64; 3],
    angle: f64,
    turns: f64,
}

impl<'a> Film<'a> {
    pub fn new(data: &'a [f32], bodies: usize) -> Option<Self> {
        let pictures = data.len() / bodies.checked_mul(EACH).filter(|&each| each > 0)?;
        Some(Self { data, bodies, last: pictures.checked_sub(1)? })
    }

    /// The number of the last picture.
    pub fn last(&self) -> usize {
        self.last
    }

    /// The pictures in which the speed of *body* changed by more than *least*, and by how much.
    pub fn hits(&self, body: usize, least: f64) -> impl Iterator<Item = (usize, f64)> {
        let own = self.data[EACH * body + 3..].iter().step_by(EACH * self.bodies);
        own.map(|&hard| f64::from(hard)).enumerate().filter(move |own| own.1 > least)
    }

    /// The place and the turn of *body* at that picture, on a smooth curve (a cubic B-spline).
    pub fn pose(&self, body: usize, picture: f64) -> ([f64; 3], [f64; 4]) {
        let at = picture.max(0.0).min(self.last as f64);
        let first = at as usize;
        let t = at - first as f64;
        let u = 1.0 - t;
        let shares = [
            u * u * u / 6.0,
            (3.0 * t * t * t - 6.0 * t * t + 4.0) / 6.0,
            (3.0 * u * u * u - 6.0 * u * u + 4.0) / 6.0,
            t * t * t / 6.0,
        ];
        let (mut place, mut turned) = ([0.0; 3], [0.0; 4]);
        for (number, share) in shares.into_iter().enumerate() {
            let picture = (first + number).saturating_sub(1).min(self.last);
            let start = EACH * (picture * self.bodies + body);
            let own = &self.data[start..start + EACH];
            for (sum, &value) in place.iter_mut().zip(own) {
                *sum += share * f64::from(value);
            }
            let same: f64 =
                turned.iter().zip(&own[4..]).map(|(a, &b): (&f64, _)| a * f64::from(b)).sum();
            let share = if same < 0.0 { -share } else { share };
            for (sum, &value) in turned.iter_mut().zip(&own[4..]) {
                *sum += share * f64::from(value);
            }
        }
        (place, turn::even(turned))
    }
}

impl Leaves {
    /// *times*: the second from which on it is on its own, in how many the film takes over, and
    /// the pictures a second of that; *pose*: where the show itself has the piece.
    pub fn new([at, blends, frames]: [f64; 3], size: f64, zero: [f64; 3], pose: &Pose) -> Self {
        let spin = pose.spin.filter(|_| pose.angle != 0.0);
        let (axis, pivot) = spin.map_or((UPRIGHT, STILL), |own| (own.axis, own.pivot));
        let turns = f64::from(u8::from(spin.is_some()));
        Self {
            at,
            blends,
            frames,
            size,
            zero,
            offset: pose.way,
            axis,
            pivot,
            angle: pose.angle,
            turns,
        }
    }

    /// How far the chunk *body* is from *home*, and its turn.
    pub fn pose(&self, film: &Film, body: usize, home: &[f64; 3], seconds: f64) -> [f64; 7] {
        let share = ((seconds - self.at) / self.blends).min(1.0);
        let share = share * share * (3.0 - 2.0 * share);
        let (place, mut turned) = film.pose(body, seconds * self.frames);
        let mut way: [f64; 3] =
            std::array::from_fn(|at| place[at] * self.size + self.zero[at] - home[at]);
        if share < 1.0 {
            let (mut own, mut was) = ([0.0; 3], [0.0, 0.0, 0.0, 1.0]);
            if self.turns != 0.0 {
                own = turn::shift(&self.axis, self.angle, &self.pivot, home);
                was = turn::about(&self.axis, self.angle);
            }
            for (at, value) in way.iter_mut().enumerate() {
                let from = self.offset[at] + own[at];
                *value = from + (*value - from) * share;
            }
            let same: f64 = was.iter().zip(&turned).map(|(a, b)| a * b).sum();
            let same = if same >= 0.0 { 1.0 } else { -1.0 };
            for (value, a) in turned.iter_mut().zip(was) {
                *value = a + (same * *value - a) * share;
            }
            turned = turn::even(turned);
        }
        [way[0], way[1], way[2], turned[0], turned[1], turned[2], turned[3]]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_lies_still_stays_where_it_is() {
        let one = [0.25, 0.5, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        let data: Vec<f32> = one.iter().copied().cycle().take(EACH * 5).collect();
        let film = Film::new(&data, 1).unwrap();
        for picture in [-1.0, 0.0, 0.4, 3.9, 99.0] {
            let (place, turned) = film.pose(0, picture);
            assert!(place.iter().zip([0.25, 0.5, -1.0]).all(|(a, b)| (a - b).abs() < 1e-12));
            assert_eq!(turned, [0.0, 0.0, 0.0, 1.0]);
        }
    }

    #[test]
    fn a_film_without_a_picture_is_none() {
        assert!(Film::new(&[0.0; 7], 1).is_none());
        assert!(Film::new(&[0.0; 8], 0).is_none());
    }
}
