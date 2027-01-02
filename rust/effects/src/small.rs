//! The small things round a big moment: lamps flicker before a building breaks and go on again
//! once one is put together, and the hardest hits throw up the ground. app/small_feedback.py.
//! When, where, how large and how much of it is the viewer's own.
use std::f64::consts::{PI, TAU};

use crate::falling::Landing;
use crate::raised::Chance;
use crate::shape::{Way, length, minus};

/// Of the show's hardest hit: from there on a hit throws up the ground.
const HARD: f64 = 0.6;
const MANY: usize = 4; // at most at once,
const APART: f64 = 0.1; // so many seconds after each other,
const NEAR: f64 = 0.2; // and none nearer to another, of the model's diagonal
const REACHES: f64 = 1.3; // times as wide as what hit,
const LARGEST: f64 = 0.22; // but of the model's diagonal at most, to one side
/// So light a hit raises nothing, even as the hardest of the show.
pub const LIGHT: f64 = 0.03;
// Lamps flicker from so long before the first piece goes until so long after.
const FLICKERS: f64 = 1.1;
const STEADY: f64 = 0.5;
// While a building is put together they are dark, and go on one by one in so many seconds.
const LAMPS_ON: f64 = 1.6;

/// What gives the light: each game has its own, and they do not go out alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lamps {
    /// The gas and electric light of Anno 1800: it drops out, and jumps on after a try or two.
    Electric,
    /// The open flames of Anno 117: they duck and come up again, and grow.
    Flames,
}

impl Lamps {
    /// Seconds from one dip to the next, how much darker at most, how long one lasts.
    fn dips(self) -> [f64; 3] {
        match self {
            Self::Electric => [0.45, 0.6, 0.12],
            Self::Flames => [0.6, 0.45, 0.42],
        }
    }

    /// Seconds that one takes to go on.
    fn takes(self) -> f64 {
        match self {
            Self::Electric => 0.3,
            Self::Flames => 0.55,
        }
    }

    /// How bright the lamp with that number is, 1 as ever, *seconds* into a show whose first
    /// piece goes at *breaks*.
    pub fn flicker(self, seconds: f64, breaks: f64, lamp: u32) -> f64 {
        let since = seconds - (breaks - FLICKERS);
        if !(0.0..=FLICKERS + STEADY).contains(&since) || seconds <= 0.0 {
            return 1.0;
        }
        let [apart, darker, lasts] = self.dips();
        let at = since + apart * share_of(lamp);
        let (dip, within) = ((at / apart).floor(), at.rem_euclid(apart));
        let own = share_of(lamp.wrapping_add(7919u32.wrapping_mul(dip as u32 + 1)));
        let share = (within - own * (apart - lasts)) / lasts;
        if share > 0.0 && share < 1.0 { 1.0 - darker * own * (PI * share).sin() } else { 1.0 }
    }

    /// How bright it is, 0 to 1, in a show that puts a building together and is over at *calm*.
    pub fn goes_on(self, seconds: f64, calm: f64, lamp: u32) -> f64 {
        let takes = self.takes();
        let since = seconds - (calm - LAMPS_ON + (LAMPS_ON - takes) * share_of(lamp));
        let share = (since / takes).clamp(0.0, 1.0);
        match self {
            Self::Electric if share > 0.7 => 1.0,
            Self::Electric if share <= 0.0 => 0.0,
            Self::Electric if share < 0.2 => 0.6,
            Self::Electric => 0.1,
            Self::Flames => share * share * (3.0 - 2.0 * share),
        }
    }
}

/// What the lamps of a building do in a show.
#[derive(Clone, Copy, Debug)]
pub enum Lights {
    /// Its first piece goes at *breaks*.
    Flicker { seconds: f64, breaks: f64 },
    /// It is put together until *calm*.
    GoOn { seconds: f64, calm: f64 },
}

impl Lights {
    /// How bright the lamp with that number is, 1 as ever.
    pub fn of(self, kind: Lamps, lamp: u32) -> f64 {
        match self {
            Self::Flicker { seconds, breaks } => kind.flicker(seconds, breaks, lamp),
            Self::GoOn { seconds, calm } => kind.goes_on(seconds, calm, lamp),
        }
    }
}

/// 0 to 1, always the same for the same number.
fn share_of(number: u32) -> f64 {
    f64::from(number.wrapping_mul(2_654_435_761)) / 4_294_967_296.0
}

/// The ground that a hit throws up.
#[derive(Clone, Copy, Debug)]
pub struct Thrown {
    pub place: Way,
    /// How far it reaches to each side.
    pub room: f64,
    pub turn: f64,
    pub starts: f64,
    /// The body that hit there: its dust has that colour.
    pub body: usize,
}

/// What *hit* throws up beside what is *there*; *strongest*: the show's hardest hit.
pub fn thrown(
    there: &[Thrown],
    (body, hit): (usize, &Landing),
    strongest: f64,
    diagonal: f64,
    clock: f64,
    chance: Chance,
) -> Option<Thrown> {
    let hard = if strongest == 0.0 { 0.0 } else { hit.hard / strongest };
    if hit.hard < LIGHT
        || hard < HARD
        || there.len() >= MANY
        || there.last().is_some_and(|last| clock - last.starts < APART)
        || there.iter().any(|own| length(minus(own.place, hit.place)) < NEAR * diagonal)
    {
        return None;
    }
    let room = (LARGEST * diagonal).min(REACHES * hit.half[0].max(hit.half[1]));
    Some(Thrown { place: hit.place, room, turn: TAU * chance(), starts: clock, body })
}

impl Thrown {
    /// How many times as large as its file says it is drawn, whose effect reaches *extents* and
    /// is drawn *own_scale* times as large by the file: never larger than in the game.
    pub fn size(&self, extents: Way, own_scale: f64) -> f64 {
        (self.room / (extents[0].max(extents[2]) * own_scale)).min(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lamps_are_steady_outside_the_moment_and_never_dark_in_it() {
        for lamps in [Lamps::Electric, Lamps::Flames] {
            assert_eq!(lamps.flicker(1.0, 5.0, 3), 1.0);
            assert_eq!(lamps.flicker(6.0, 5.0, 3), 1.0);
            assert!((0..160).all(|at| lamps.flicker(3.9 + 0.01 * f64::from(at), 5.0, 3) > 0.3));
            assert_eq!(lamps.goes_on(3.0, 5.0, 3), 0.0);
            assert_eq!(lamps.goes_on(5.0, 5.0, 3), 1.0);
        }
    }

    #[test]
    fn only_a_hard_hit_throws_up_the_ground_and_not_twice_at_one_place() {
        let hit = |hard| Landing {
            contact: None,
            at: 0.0,
            hard,
            place: [1.0, 0.0, 2.0],
            half: [1.0, 2.0],
            dusty: 1.0,
            way: None,
        };
        let mut chance = || 0.5;
        assert!(thrown(&[], (0, &hit(0.5)), 1.0, 20.0, 0.0, &mut chance).is_none());
        let first = thrown(&[], (0, &hit(0.7)), 1.0, 20.0, 0.0, &mut chance).unwrap();
        assert_eq!(first.room, 2.6);
        assert!(thrown(&[first], (0, &hit(0.7)), 1.0, 20.0, 9.0, &mut chance).is_none());
    }
}
