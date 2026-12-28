//! How the sounds of a show run in its slow motion: as long and as deep as on a film that is shown so slowly. Ours: no
//! game slows a sound down.
use std::sync::Arc;

use anno_sound::slowed::Gone;

const EACH: f64 = 0.01; // seconds for which its time is taken as even
const SLOW: f64 = 0.7; // time that never runs slower than that is not slow
const HOLDS: f64 = 0.3; // seconds: what is slow for less is felt as a blow, whose sound stays as it is
const NEARLY: f64 = 0.95; // so fast it runs as always again
const ALIKE: f64 = 0.05;

/// The time in which the sounds of a show run that takes so many *seconds*. *runs*: how fast the show itself runs after
/// so many. None: as always.
pub fn of(runs: impl Fn(f64) -> f64, seconds: f64) -> Option<Gone> {
    let count = (seconds / EACH).ceil().max(0.0) as usize + 1;
    // Where the show runs faster than always its sounds do not: they would be small.
    let mut paces: Vec<f64> = (0..count).map(|own| runs(own as f64 * EACH).min(1.0)).collect();
    for own in paces.chunk_by_mut(|one, two| (*one < NEARLY) == (*two < NEARLY)) {
        let least = own.iter().copied().fold(1.0, f64::min);
        let holds = own.iter().filter(|own| **own <= least + ALIKE).count() as f64 * EACH;
        if least > SLOW || holds < HOLDS {
            own.fill(1.0);
        }
    }
    if paces.iter().all(|own| *own == 1.0) {
        return None;
    }
    let mut gone = vec![0.0];
    for (number, own) in paces.iter().enumerate() {
        gone.push(gone[number] + own * EACH);
    }
    Some(Arc::new(move |seconds| {
        let (at, last) = (seconds / EACH, gone.len() - 1);
        if at <= 0.0 {
            return seconds;
        }
        if at >= last as f64 {
            return gone[last] + (at - last as f64) * EACH;
        }
        let before = at as usize;
        gone[before] + (gone[before + 1] - gone[before]) * at.fract()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_effects::clock::Clock;

    #[test]
    fn only_slow_motion_slows_the_sounds() {
        // After a second it brakes to a tenth, stays there for two and runs on; and then there is a blow.
        let slow = [[1.0, 1.0], [1.1, 0.1], [1.3, 0.1], [1.4, 1.0]];
        let blow = [[3.0, 1.0], [3.05, 0.35], [3.08, 0.35], [3.2, 1.0]];
        let clock = Clock::new(&[slow, blow].concat(), 1.0);
        let own = of(|seconds| clock.runs(seconds), 8.0).unwrap();
        assert_eq!((own(-1.0), own(0.0)), (-1.0, 0.0));
        // So long as time runs slower both have gone on alike.
        for played in [0.5, 1.0, 1.2, 1.39, 2.9] {
            let seconds = clock.shown(played);
            assert!((own(seconds) - played).abs() < 0.02, "{played}: {}", own(seconds));
        }
        // The blow slows the show and not its sounds.
        let (before, after) = (clock.shown(2.9), clock.shown(3.5));
        assert!((own(after) - own(before) - (after - before)).abs() < 0.02);
        assert!(own(20.0) - own(19.0) == 1.0);
    }

    #[test]
    fn without_slow_motion_there_is_none() {
        for knots in [
            &[][..],
            &[[1.0, 1.0], [2.0, 1.8], [3.0, 1.0]],
            &[[1.0, 1.0], [1.05, 0.35], [1.2, 1.0]],
        ] {
            let clock = Clock::new(knots, 1.0);
            assert!(of(|seconds| clock.runs(seconds), 5.0).is_none());
        }
        // A large building takes longer for all: that is not slow motion.
        let clock = Clock::new(&[], 1.5);
        assert!(of(|seconds| clock.runs(seconds), 5.0).is_none());
    }
}
