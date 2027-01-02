//! What of a show is heard: its shots, hits and falling walls. The games have a sound for each
//! weapon and for a building that falls; when it is played, the show says. Its heavy parts that land
//! have none in the games: which sound that is, how often and how loud is ours.
use std::collections::HashSet;
use std::time::{Duration, Instant};

use anno_effects::falling::Landing;
use anno_effects::shape::Way;
use anno_sound::happens::{What, Whose};

use crate::heard;

/// Seconds that a sound is told before its moment, so that it comes in time.
pub const AHEAD: f64 = 0.35;
const HALVES: usize = 12; // so often that is halved to find the moment

/// Seconds between two landings that are both heard, and between two heavy ones, whose sound is long:
/// more of them would be one roll.
const BETWEEN: f64 = 0.11;
const HEAVY_BETWEEN: f64 = 0.3;
/// What hits softer than that, of 1, is not heard; from HEAVY on it has the sound of a heavy part.
const SOFTEST: f64 = 0.04;
const HEAVY: f64 = 0.4;

/// What of the show it comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum By {
    Shell,
    Bomb,
    Rock,
    /// The gun itself: that sound of the game stands in its track.
    Track(i64),
    /// The building in the picture.
    House,
}

/// Something that is heard, at that second of the show before it is slowed down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// The shell, bomb or rock of which it is.
    pub number: usize,
    pub at: f64,
    pub from: By,
    pub what: What,
    pub place: Way,
    /// 1: as the game has it.
    pub loud: f64,
    /// Seconds: what runs backwards is heard for so long.
    pub lasts: f64,
}

impl Moment {
    /// As loud as the game has it.
    pub fn new(number: usize, at: f64, from: By, what: What, place: Way) -> Self {
        Self { number, at, from, what, place, loud: 1.0, lasts: 0.0 }
    }
}

/// The landings that are heard, each where it is and as loud as it is hard: of those that come
/// close behind each other the hardest one. Between two heavy ones that are close the second is heard
/// like a light one.
pub fn thuds(mut all: Vec<Landing>) -> Vec<Moment> {
    all.retain(|own| own.hard >= SOFTEST);
    all.sort_by(|one, two| two.hard.total_cmp(&one.hard));
    let mut found: Vec<Moment> = Vec::new();
    for own in all {
        let near = |within: f64, heavy: bool| {
            let is_it = |other: &&Moment| !heavy || other.what == What::Lands;
            found.iter().filter(is_it).any(|other| (other.at - own.at).abs() < within)
        };
        if near(BETWEEN, false) {
            continue;
        }
        let (what, most) = match own.hard >= HEAVY && !near(HEAVY_BETWEEN, true) {
            true => (What::Lands, 1.0),
            false => (What::Knocks, HEAVY),
        };
        let loud = (own.hard.min(most) / most).sqrt();
        found.push(Moment { loud, ..Moment::new(0, own.at, By::House, what, own.place) });
    }
    found.sort_by(|one, two| one.at.total_cmp(&two.at));
    found
}

/// All of one show, the first one first.
#[derive(Default)]
pub struct Moments {
    all: Vec<Moment>,
    /// How many were told.
    next: usize,
}

impl Moments {
    pub fn new(mut all: Vec<Moment>) -> Self {
        all.sort_by(|one, two| one.at.total_cmp(&two.at));
        Self { all, next: 0 }
    }

    /// More of them that are known only now. What is over already is left out.
    pub fn adds(&mut self, more: Vec<Moment>) {
        let told = self.next.checked_sub(1).map_or(f64::NEG_INFINITY, |own| self.all[own].at);
        self.all.extend(more.into_iter().filter(|own| own.at > told));
        self.all[self.next..].sort_by(|one, two| one.at.total_cmp(&two.at));
    }

    /// Which sounds it needs, each once.
    pub fn needs(&self) -> Vec<(By, What)> {
        let mut known = HashSet::new();
        let all = self.all.iter().map(|own| (own.from, own.what));
        all.filter(|own| known.insert(*own)).collect()
    }

    /// Those that come from now on until a little later, each with the seconds until then.
    /// *played*: the second of the show so many real seconds from now; None: it is over.
    pub fn come(&mut self, played: impl Fn(f64) -> Option<f64>) -> Vec<(Moment, f64)> {
        let (Some(now), Some(then)) = (played(0.0), played(AHEAD)) else { return Vec::new() };
        let mut found = Vec::new();
        while let Some(own) = self.all.get(self.next).filter(|own| own.at <= then) {
            self.next += 1;
            // Time can slow down until it comes.
            let (mut sooner, mut later) = (0.0, if own.at > now { AHEAD } else { 0.0 });
            for _ in 0..HALVES {
                let middle = 0.5 * (sooner + later);
                if played(middle).is_some_and(|played| played < own.at) {
                    sooner = middle;
                } else {
                    later = middle;
                }
            }
            found.push((*own, later));
        }
        found
    }
}

/// Tell the sounds that these come. *whose*: the asset of the game behind each.
pub fn tells(come: Vec<(Moment, f64)>, whose: impl Fn(By) -> Option<Whose>) {
    for (own, left) in come {
        heard::happens(heard::Noise {
            number: own.number,
            whose: whose(own.from),
            what: own.what,
            place: own.place,
            loud: own.loud,
            lasts: own.lasts,
            at: Instant::now() + Duration::from_secs_f64(left),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moment(at: f64) -> Moment {
        Moment::new(0, at, By::Shell, What::Launch, [0.0; 3])
    }

    fn landing(at: f64, hard: f64) -> Landing {
        Landing {
            contact: None,
            at,
            hard,
            place: [at, 0.0, 0.0],
            half: [1.0; 2],
            dusty: 1.0,
            way: None,
        }
    }

    #[test]
    fn of_landings_close_together_the_hardest_is_heard() {
        let all =
            [(1.0, 0.3), (1.05, 0.9), (1.1, 0.4), (1.5, 0.1), (2.0, 0.01), (0.2, 4.0), (1.25, 0.8)];
        let own = thuds(all.map(|(at, hard)| landing(at, hard)).into());
        assert!(own.iter().all(|own| own.place[0] == own.at));
        let told: Vec<_> = own.iter().map(|own| (own.at, own.what, own.loud)).collect();
        let (heavy, light) = (What::Lands, What::Knocks);
        let loud = [1.0, 0.9_f64.sqrt(), 1.0, 0.5];
        assert_eq!(
            told,
            [
                (0.2, heavy, loud[0]),
                (1.05, heavy, loud[1]),
                (1.25, light, loud[2]), // too close behind the heavy one
                (1.5, light, loud[3]),
            ]
        );
        // A roll of a thousand is no more than nine in a second, and three of them heavy.
        let all = (0..1000).map(|own| landing(f64::from(own) * 0.002, 0.5)).collect();
        let own = thuds(all);
        assert!((14..=19).contains(&own.len()), "{}", own.len());
        let heavy = own.iter().filter(|own| own.what == heavy).count();
        assert!((4..=7).contains(&heavy), "{heavy}");
    }

    #[test]
    fn what_is_known_later_comes_too_but_not_what_is_over() {
        let mut own = Moments::new(vec![moment(1.0), moment(3.0)]);
        let at = |seconds: f64| move |more: f64| Some(seconds + more);
        assert_eq!(own.come(at(0.9)).len(), 1);
        own.adds(vec![moment(2.5), moment(0.5), moment(2.0)]);
        let left: Vec<_> = own.come(at(5.0)).iter().map(|own| own.0.at).collect();
        assert_eq!(left, [2.0, 2.5, 3.0]);
    }

    #[test]
    fn each_is_told_once_and_a_little_before() {
        let mut own = Moments::new(vec![moment(2.0), moment(1.0)]);
        assert_eq!(own.needs(), [(By::Shell, What::Launch)]);
        // Half as fast as a clock.
        let at = |seconds: f64| move |more: f64| Some(0.5 * (seconds + more));
        assert!(own.come(at(1.0)).is_empty());
        let found = own.come(at(1.8));
        assert_eq!(found[0].0.at, 1.0);
        assert!((found[0].1 - 0.2).abs() < 1e-3, "{found:?}");
        assert!(own.come(at(1.81)).is_empty()); // told already
        assert_eq!(own.come(at(5.0)).len(), 1); // late: at once
        assert!(own.come(|_| None).is_empty());
    }

    #[test]
    fn what_comes_as_time_slows_down_is_told_with_its_real_moment() {
        // A tenth of a second from now time all but stops.
        let played = |more: f64| Some(more.min(0.1) + 0.02 * (more - 0.1).max(0.0));
        let found = Moments::new(vec![moment(0.05), moment(0.104)]).come(played);
        let left: Vec<f64> = found.iter().map(|own| own.1).collect();
        assert!((left[0] - 0.05).abs() < 1e-3 && (left[1] - 0.3).abs() < 1e-3, "{left:?}");
    }
}
