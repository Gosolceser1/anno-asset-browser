//! What of a show is heard: its shots, hits and falling walls. The games have a sound for each
//! weapon and for a building that falls; when it is played, the show says.
use std::collections::HashSet;
use std::time::{Duration, Instant};

use anno_effects::shape::Way;
use anno_sound::happens::{What, Whose};

use crate::heard;

/// Seconds that a sound is told before its moment, so that it comes in time.
const AHEAD: f64 = 0.35;

/// What of the show it comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum By {
    Shell,
    Bomb,
    Rock,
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
            // While time stands still nothing comes, so there is no division by nothing.
            let share = if then > now { (own.at - now) / (then - now) } else { 0.0 };
            found.push((*own, AHEAD * share.clamp(0.0, 1.0)));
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
            at: Instant::now() + Duration::from_secs_f64(left),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moment(at: f64) -> Moment {
        Moment { number: 0, at, from: By::Shell, what: What::Launch, place: [0.0; 3] }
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
        assert!((found[0].1 - 0.2).abs() < 1e-9, "{found:?}");
        assert!(own.come(at(1.81)).is_empty()); // told already
        assert_eq!(own.come(at(5.0)).len(), 1); // late: at once
        assert!(own.come(|_| None).is_empty());
    }
}
