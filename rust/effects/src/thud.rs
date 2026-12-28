//! The bump of the picture when something heavy lands (app/thud.py): it gives way like on a
//! spring, softly and without a jerk, comes back and settles.
//!
//! Only for Anno 1800, which never shakes its camera: there the picture sinks once, softly, and
//! comes back. How far it moves is the viewer's own. Anno 117 has a shake of its own
//! (../../app/src/camera_shake.rs).
use std::f64::consts::TAU;

const SINKS: f64 = 0.14; // Anno 1800: seconds until about a third of it is left,
const SINKING: f64 = 0.4; // and swings a second, so few that it is back before the first ends
const LONGER: f64 = 0.6; // how much longer for each time it is harder than the whole building
const HIGH_1800: f64 = 0.005; // of the picture's height, for the whole building
const LEAST: f64 = 0.3; // pixels: less than that is over
const MOST: f64 = 2.2; // times as high as that: many heavy things in the same moment
/// Of all that while a building is taken apart: there the ground itself gives way at each hit.
const SOFTER: f64 = 0.35;
const RUMBLES: f64 = 0.0022; // of that height, up and down while the ground shakes all the time,
const RUMBLING: [f64; 2] = [7.3, 4.6]; // with these two beats a second
const FELT: f64 = 0.1; // how hard a hit of a show is at least that shakes the picture
const SLAMS: f64 = 2.2; // how hard the hardest one does,
const LIGHTER: f64 = 1.1; // and how fast that falls off for softer ones

#[derive(Default)]
pub struct Thud {
    hard: f64,
    since: f64,
    rumbles: f64,
    clock: f64,
    /// Of the spring, in heights of the whole building's.
    at: f64,
    speed: f64,
}

impl Thud {
    pub fn new() -> Self {
        Self::default()
    }

    /// Something of *weight* lands, 0 to 1 of the whole building.
    pub fn hit(&mut self, weight: f64) {
        let left = self.left();
        self.push(left.max(1.0).min(left + weight.max(0.0).sqrt()));
    }

    /// Something of a show hits so *hard* (`Landing::hard`); while the building is taken
    /// *apart* the ground moves too, so the picture feels the hardest one alone and not the sum.
    pub fn slam(&mut self, hard: f64, apart: bool) {
        if hard < FELT {
            return;
        }
        let (hard, left) = (SLAMS * hard.powf(LIGHTER), self.left());
        if !apart {
            self.push(MOST.min(left + hard));
        } else if hard * SOFTER > left {
            self.push(MOST.min(hard) * SOFTER);
        }
    }

    /// From now on the ground shakes all the time, 0 to 1.
    pub fn rumble(&mut self, hard: f64, apart: bool) {
        self.rumbles = if apart { hard * SOFTER } else { hard };
    }

    /// From now on it shakes so *hard*: the spring gets the speed for what is new of that.
    fn push(&mut self, hard: f64) {
        let new = hard - self.left();
        (self.hard, self.since) = (hard, 0.0);
        let (beat, fades) = self.spring();
        let first = beat.atan2(fades) / beat; // until it is furthest from its place
        self.speed += new * beat / ((-fades * first).exp() * (beat * first).sin());
    }

    /// How many radians a second it swings, and how fast that fades.
    fn spring(&self) -> (f64, f64) {
        (TAU * SINKING, 1.0 / self.settles())
    }

    fn settles(&self) -> f64 {
        SINKS * (1.0 + LONGER * (self.hard - 1.0).max(0.0))
    }

    /// How hard it still shakes.
    fn left(&self) -> f64 {
        self.hard * (-self.since / self.settles()).exp()
    }

    /// Go on by so many *seconds*: how many pixels the picture, *tall* pixels high, is lower now
    /// than without it. None: it stands still.
    pub fn step(&mut self, seconds: f64, tall: f64) -> Option<f64> {
        let high = HIGH_1800 * tall;
        self.since += seconds;
        let (beat, fades) = self.spring();
        let swings = (self.speed + fades * self.at) / beat;
        let ((sine, cosine), left) = ((beat * seconds).sin_cos(), (-fades * seconds).exp());
        let at = left * (self.at * cosine + swings * sine);
        self.speed = left * beat * (swings * cosine - self.at * sine) - fades * at;
        self.at = at;
        if high * (at.abs() + self.speed.abs() / beat) < LEAST && seconds != 0.0 {
            (self.at, self.speed, self.hard) = (0.0, 0.0, 0.0);
        }
        self.clock += seconds;
        let wave: f64 = RUMBLING.iter().map(|own| (TAU * own * self.clock).sin()).sum();
        let now = high * self.at + RUMBLES * tall * self.rumbles * wave;
        (self.hard != 0.0 || self.rumbles != 0.0).then_some(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deepest(mut thud: Thud) -> f64 {
        (0..600).filter_map(|_| thud.step(1.0 / 160.0, 2000.0)).fold(0.0, f64::max)
    }

    #[test]
    fn the_whole_building_sinks_as_far_as_said_and_comes_back() {
        let mut thud = Thud::new();
        thud.hit(1.0);
        assert!((deepest(thud) - 0.005 * 2000.0).abs() < 0.05);
        let mut thud = Thud::new();
        thud.hit(1.0);
        for _ in 0..800 {
            thud.step(1.0 / 160.0, 2000.0);
        }
        assert_eq!(thud.step(1.0 / 160.0, 2000.0), None);
    }

    #[test]
    fn what_is_taken_apart_shakes_it_less() {
        let of = |apart| {
            let mut thud = Thud::new();
            thud.slam(1.0, apart);
            deepest(thud)
        };
        assert!(of(true) < 0.5 * of(false));
    }
}
