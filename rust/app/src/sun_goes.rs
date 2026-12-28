//! How the sun of a game goes with the camera (`Light::goes_with`): at once as in the games, but it holds still while a
//! show or a film plays and comes after it smoothly. Holding and coming are the viewer's own.
use std::f64::consts::{PI, TAU};

use anno_effects::scene::smooth;

/// Seconds that the sun takes to come to the camera again. Not a value of a game.
const COMES: f64 = 2.5;

#[derive(Clone, Copy, Debug, Default)]
pub struct SunGoes {
    /// The side that the sun goes by now, in radians; None: no picture yet.
    side: Option<f64>,
    holds: bool,
    /// How far it was away when it was let go, and when that was.
    behind: f64,
    since: f64,
}

impl SunGoes {
    /// The side that the sun goes by in a picture whose camera has *side* at *now*.
    pub fn goes(&mut self, side: f64, holds: bool, now: f64) -> f64 {
        let stood = self.side.unwrap_or(side);
        if self.holds && !holds {
            // The shorter way round.
            self.behind = (stood - side + PI).rem_euclid(TAU) - PI;
            self.since = now;
        }
        self.holds = holds;
        let own = if holds { stood } else { side + self.behind * self.left(now) };
        self.side = Some(own);
        own
    }

    /// Whether the next picture has another sun although the camera stands.
    pub fn glides(&self, holds: bool, now: f64) -> bool {
        !holds && (self.holds || self.behind != 0.0 && now < self.since + COMES)
    }

    fn left(&self, now: f64) -> f64 {
        1.0 - smooth(((now - self.since) / COMES).clamp(0.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_with_the_camera_at_once() {
        let mut own = SunGoes::default();
        for side in [0.3, 1.2, -2.0] {
            assert_eq!(own.goes(side, false, 1.0), side);
            assert!(!own.glides(false, 1.0));
        }
    }

    #[test]
    fn after_a_show_it_comes_without_a_jump_and_the_shorter_way() {
        let mut own = SunGoes::default();
        own.goes(3.0, false, 0.0);
        assert_eq!(own.goes(-1.0, true, 1.0), 3.0, "it holds");
        assert!(own.glides(false, 2.0), "the show ended");
        // The camera went on to -3: from 3 that is 0.28 over the back and not 6 round the front.
        let mut last = own.goes(-3.0, false, 2.0);
        assert!((last.rem_euclid(TAU) - 3.0).abs() < 1e-9);
        let most = 0.3 * 2.0 / COMES / 60.0;
        for frame in 1..=150 {
            let now = 2.0 + f64::from(frame) / 60.0;
            let next = own.goes(-3.0, false, now);
            assert!((next - last).abs() <= most, "{frame}: {last} {next}");
            last = next;
        }
        assert!((last + 3.0).abs() < 1e-9 && !own.glides(false, 4.6));
    }

    #[test]
    fn a_show_that_begins_on_the_way_holds_it_there() {
        let mut own = SunGoes::default();
        own.goes(0.0, true, 0.0);
        own.goes(1.0, false, 0.0);
        let there = own.goes(1.0, false, 1.0);
        assert_eq!(own.goes(2.0, true, 1.1), there);
    }
}
