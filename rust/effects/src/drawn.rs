//! What draws the dust along that the pieces raise: a black hole swallows it, and a whirlwind takes
//! it round and up. All of it is the viewer's own.
use std::f64::consts::TAU;

use crate::scene::smooth;
use crate::shape::Way;

const FALLS: f64 = 1.5; // seconds until the hole has a cloud,
const HURRIES: f64 = 2.2; // slowly at first and faster and faster,
const ROUND: f64 = 0.6; // so often round it on its way,
const NARROW: f64 = 0.75; // so much smaller at its end,
const SHOWS: f64 = 0.65; // and from that share of its way on it goes out
const TURNS: f64 = 2.4; // radians a second with which the whirlwind takes one round,
const TAKES: f64 = 0.6; // seconds until it goes as fast as that,
const LIFTS: f64 = 0.16; // and sizes of the model a second it goes up then

/// What it is, and which way round it goes: 1 as the pieces do that go away, -1 for those that come.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Draws {
    Hole,
    Whirlwind(f64),
}

/// It, where its middle is, and the size of the scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawn {
    pub by: Draws,
    pub middle: Way,
    pub size: f64,
    /// How far the hole has shut, 0 to 1: with it goes what it has not swallowed yet.
    pub closes: f64,
}

impl Drawn {
    /// Where a cloud is that would be at *place*, so *large* and so *thick*, *age* seconds after it
    /// came; and how large and how thick it is there.
    pub fn along(&self, place: Way, [large, thick]: [f64; 2], age: f64) -> (Way, [f64; 2]) {
        let [x, y, z]: Way = std::array::from_fn(|axis| place[axis] - self.middle[axis]);
        let [low, up, deep] = self.middle;
        let round = |angle: f64, out: f64, high: f64| {
            let (sin, cos) = angle.sin_cos();
            [low + out * (x * cos - z * sin), up + high, deep + out * (x * sin + z * cos)]
        };
        match self.by {
            Draws::Hole => {
                let share = (age / FALLS).clamp(0.0, 1.0).powf(HURRIES);
                let left = (1.0 - share) * (1.0 - self.closes);
                let share = 1.0 - left;
                let goes = 1.0 - smooth((share - SHOWS) / (1.0 - SHOWS));
                let there = round(TAU * ROUND * share, left, left * y);
                (there, [large * (1.0 - NARROW * share), thick * goes])
            }
            Draws::Whirlwind(sense) => {
                // How long it has gone as fast as it gets.
                let gone = age.max(0.0) - TAKES * (1.0 - (-age.max(0.0) / TAKES).exp());
                let there = round(sense * TURNS * gone, 1.0, y + LIFTS * self.size * gone);
                (there, [large, thick])
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::{length, minus};

    const MIDDLE: Way = [1.0, 5.0, -2.0];
    const PLACE: Way = [4.0, 2.0, 1.0];

    #[test]
    fn the_hole_has_a_cloud_in_the_end_and_it_never_leaps() {
        let own = Drawn { by: Draws::Hole, middle: MIDDLE, size: 10.0, closes: 0.0 };
        assert_eq!(own.along(PLACE, [1.0, 0.5], 0.0), (PLACE, [1.0, 0.5]));
        let mut before = PLACE;
        for step in 1..=200 {
            let (at, [_, thick]) = own.along(PLACE, [1.0, 0.5], f64::from(step) * 0.01);
            assert!(length(minus(at, MIDDLE)) <= length(minus(before, MIDDLE)) + 1e-9);
            assert!(length(minus(at, before)) < 0.15 || thick == 0.0, "{step}");
            before = at;
        }
        let (at, [_, thick]) = own.along(PLACE, [1.0, 0.5], FALLS);
        assert!(length(minus(at, MIDDLE)) < 1e-9 && thick == 0.0);
    }

    #[test]
    fn nothing_hangs_there_when_the_hole_has_shut() {
        let at = |closes: f64| {
            let own = Drawn { by: Draws::Hole, middle: MIDDLE, size: 10.0, closes };
            own.along(PLACE, [1.0, 0.5], 0.1)
        };
        let far = |closes: f64| length(minus(at(closes).0, MIDDLE));
        assert!(far(0.0) > far(0.5) && far(0.5) > far(0.9));
        assert!(far(1.0) < 1e-9 && at(1.0).1[1] == 0.0);
    }

    #[test]
    fn the_whirlwind_takes_it_up_and_keeps_it_as_far_out() {
        let own = Drawn { by: Draws::Whirlwind(1.0), middle: MIDDLE, size: 10.0, closes: 0.0 };
        let (at, own) = own.along(PLACE, [1.0, 0.5], 2.0);
        let out = |at: Way| (at[0] - MIDDLE[0]).hypot(at[2] - MIDDLE[2]);
        assert!((out(at) - out(PLACE)).abs() < 1e-9 && at[1] > PLACE[1] + 1.0);
        assert_eq!(own, [1.0, 0.5]);
        // From x towards z, as `Scene::around` counts.
        let side = |at: Way| (at[2] - MIDDLE[2]).atan2(at[0] - MIDDLE[0]);
        assert!(crate::shape::shorter(side(at) - side(PLACE)).abs() > 0.5);
    }
}
