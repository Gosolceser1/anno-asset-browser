//! The time of a show: it runs as always, brakes, nearly stands still, runs faster:
//! app/slow_motion.py. Which show does what, and when, is app/effect_pace.py.
use crate::told::Numbers;

const HALVES: usize = 50; // so often the time is halved in which something has played

/// When so many seconds of the show have *played*, it runs *pace* times as fast; that is so after
/// so many *real* ones.
#[derive(Clone, Copy)]
struct Knot {
    played: f64,
    pace: f64,
    real: f64,
}

/// Runs from one knot to the next, evenly before and after them; all takes *longer* so many times.
pub struct Clock {
    knots: Vec<Knot>,
    pub longer: f64,
    /// So many real seconds go by before it begins.
    waits: f64,
}

/// What is under the curve 3 x^2 - 2 x^3 from 0 to *share*, which is 0 to 1.
fn area(share: f64) -> f64 {
    share.powi(3) * (1.0 - 0.5 * share)
}

impl Clock {
    /// *knots*: (played, pace); one that comes too early waits for the one before.
    pub fn new(knots: &[[f64; 2]], longer: f64) -> Self {
        let (mut found, mut late): (Vec<Knot>, f64) = (Vec::new(), 0.0);
        for &[played, pace] in knots {
            let last = found.last().copied();
            late = late.max(last.map_or(0.0, |last| last.played) - played);
            let played = played + late;
            // From one to the next time runs, on average, as fast as between their two paces.
            let real = last.map_or(played / pace, |last| {
                last.real + 2.0 * (played - last.played) / (last.pace + pace)
            });
            found.push(Knot { played, pace, real });
        }
        Self { knots: found, longer, waits: 0.0 }
    }

    pub fn waits(self, waits: f64) -> Self {
        Self { waits, ..self }
    }

    /// How fast the show runs then, 1 for as always; that it takes longer is not in it.
    pub fn runs(&self, seconds: f64) -> f64 {
        let seconds = (seconds - self.waits).max(0.0) / self.longer;
        let (Some(first), Some(last)) = (self.knots.first(), self.knots.last()) else {
            return 1.0;
        };
        if seconds < first.real {
            return first.pace;
        }
        if seconds >= last.real {
            return last.pace;
        }
        let next = self.knots.partition_point(|knot| knot.real <= seconds);
        let (one, two) = (self.knots[next - 1], self.knots[next]);
        let share = (seconds - one.real) / (two.real - one.real);
        one.pace + (two.pace - one.pace) * share * share * (3.0 - 2.0 * share)
    }

    /// How many seconds of the show have played after so many real ones.
    pub fn played(&self, seconds: f64) -> f64 {
        let seconds = (seconds - self.waits).max(0.0) / self.longer;
        let (Some(first), Some(last)) = (self.knots.first(), self.knots.last()) else {
            return seconds;
        };
        if seconds < first.real {
            return seconds * first.pace;
        }
        if seconds >= last.real {
            return last.played + (seconds - last.real) * last.pace;
        }
        let next = self.knots.partition_point(|knot| knot.real <= seconds);
        let (one, two) = (self.knots[next - 1], self.knots[next]);
        let takes = two.real - one.real;
        let share = (seconds - one.real) / takes;
        one.played + takes * (one.pace * share + (two.pace - one.pace) * area(share))
    }

    /// The other way round: after how many real seconds so much of the show has *played*.
    pub fn shown(&self, played: f64) -> f64 {
        self.waits + self.runs_for(played)
    }

    fn runs_for(&self, played: f64) -> f64 {
        let (Some(first), Some(last)) = (self.knots.first(), self.knots.last()) else {
            return played * self.longer;
        };
        if played <= first.played {
            return self.longer * played / first.pace;
        }
        if played >= last.played {
            return self.longer * (last.real + (played - last.played) / last.pace);
        }
        let next = self.knots.partition_point(|knot| knot.played <= played);
        let (mut low, mut high) = (self.knots[next - 1].real, self.knots[next].real);
        for _ in 0..HALVES {
            let middle = 0.5 * (low + high);
            if self.played(self.waits + middle * self.longer) < played {
                low = middle;
            } else {
                high = middle;
            }
        }
        high * self.longer
    }

    /// The second in the middle of when it runs the slowest.
    pub fn stands(&self) -> f64 {
        let slowest = self.knots.iter().map(|knot| knot.pace).fold(f64::INFINITY, f64::min);
        let own = || self.knots.iter().filter(|knot| knot.pace == slowest).map(|knot| knot.real);
        match (own().next(), own().next_back()) {
            (Some(first), Some(last)) => self.waits + 0.5 * (first + last) * self.longer,
            _ => 0.0,
        }
    }

    /// The share of a show that *ends* then which is over, for a camera that goes along with it;
    /// *hangs*: it moves only while time nearly stands still.
    pub fn told(&self, seconds: f64, ends: f64, hangs: bool) -> f64 {
        if hangs {
            let [hung, whole] = [seconds, ends].map(|at| at / self.longer - self.played(at));
            return hung / whole;
        }
        (seconds / ends.max(1e-9)).min(1.0)
    }
}

/// When a show is where, in real seconds: from *returns* on it runs back from its second *last*,
/// in so many as *back*; it *ends* when all is at home.
pub struct Times {
    pub clock: Clock,
    last: f64,
    pub returns: f64,
    back: f64,
    ends: f64,
}

impl Times {
    /// It goes back in so many seconds as *back* from *returns* on.
    pub fn new(clock: Clock, last: f64, returns: f64, back: f64) -> Self {
        Self { clock, last, returns, back, ends: returns + back }
    }

    pub fn ends(&self) -> f64 {
        self.ends
    }

    /// The second of the show from which on it runs back.
    pub fn last(&self) -> f64 {
        self.last
    }

    /// It does not run back before that second of the show: how much later it is then.
    pub fn lies_until(&mut self, second: f64) -> f64 {
        if second <= self.last {
            return 0.0;
        }
        let shown = self.clock.shown(second) - self.clock.shown(self.last);
        self.last = second;
        self.returns += shown;
        self.ends += shown;
        shown
    }

    pub fn told(data: &[f64]) -> Option<Self> {
        let mut numbers = Numbers::new(data);
        let ([longer, last, returns, back, ends], many) = (numbers.some()?, numbers.count()?);
        let knots = (0..many).map(|_| numbers.some()).collect::<Option<Vec<_>>>()?;
        let clock = Clock::new(&knots, longer);
        numbers.is_empty().then_some(Self { clock, last, returns, back, ends })
    }

    /// The same for something that asks for no poses: on the way back the last second stays.
    pub fn moment(&self, seconds: f64) -> (f64, f64) {
        if seconds < self.returns {
            return (self.clock.played(seconds), 0.0);
        }
        (self.last, ((seconds - self.returns) / self.back).clamp(0.0, 1.0))
    }

    /// The second for what turns on and on by itself, also on the way back: it never leaps, while
    /// that of the pieces does, from where the clock is at the turn to the last one.
    pub fn goes_on(&self, seconds: f64) -> f64 {
        self.clock.played(seconds.min(self.returns)) + (seconds - self.returns).max(0.0)
    }

    /// (the second of the show, the share of the way back that is over), None when it is over.
    pub fn at(&self, seconds: f64) -> Option<(f64, f64)> {
        if seconds >= self.ends {
            return None;
        }
        let gone = ((seconds - self.returns) / self.back).clamp(0.0, 1.0);
        Some(if gone > 0.0 { (self.last, gone) } else { (self.clock.played(seconds), 0.0) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_never_jumps_and_never_runs_back() {
        let knots = [[1.0, 1.0], [1.2, 0.1], [1.4, 0.1], [1.3, 1.0]];
        let clock = Clock::new(&knots, 1.2);
        let mut before = clock.played(0.0);
        assert_eq!(before, 0.0);
        for number in 1..900 {
            let now = clock.played(0.01 * f64::from(number));
            assert!(now >= before && now - before < 0.0101);
            before = now;
        }
    }

    #[test]
    fn it_waits_before_it_begins() {
        let clock = Clock::new(&[[1.0, 1.0], [1.2, 0.5]], 1.5).waits(0.4);
        assert_eq!((clock.played(0.0), clock.played(0.4), clock.shown(0.0)), (0.0, 0.0, 0.4));
        for at in [0.3, 1.1, 2.0] {
            assert!((clock.played(clock.shown(at)) - at).abs() < 1e-9);
        }
    }

    #[test]
    fn a_show_runs_back_and_is_over() {
        let times = Times::told(&[1.0, 4.0, 5.0, 2.0, 7.0, 0.0]).unwrap();
        assert_eq!(times.at(3.0), Some((3.0, 0.0)));
        assert_eq!(times.at(6.0), Some((4.0, 0.5)));
        assert_eq!(times.at(7.0), None);
    }

    #[test]
    fn what_turns_by_itself_does_not_leap_when_the_way_back_begins() {
        let times = Times::new(Clock::new(&[], 1.8), 9.0, 12.0, 4.0);
        let mut before = times.goes_on(0.0);
        for number in 1..960 {
            let now = times.goes_on(f64::from(number) / 60.0);
            assert!(now > before && now - before < 0.017, "at picture {number}");
            before = now;
        }
    }
}
