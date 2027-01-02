//! Whoever stands near something that hits is shaken by it: they give way to it, away from where it
//! hit, and find their feet again. In a whirlwind that brings a building they brace themselves
//! against it. A look of the viewer.
use crate::falling::Landing;
use crate::scene::smooth;
use crate::shape::{Pose, Spin, Way};
use crate::sweep::by_chance;

const FELT: f64 = 0.3; // what hits less hard shakes nobody
const REACH: f64 = 0.9; // sizes: so far away nothing is felt any more
const FAST: f64 = 1.6; // sizes a second: how fast it comes to them (as sweep.rs)
const GIVES: f64 = 0.1; // seconds until they lean the most,
const CATCHES: f64 = 0.9; // and until they stand again
const LEANS: f64 = 0.24; // how far the hardest one leans them over,
const MOST: f64 = 0.34; // and many at once at the most
const BRACES: f64 = 0.2; // how far they lean against a whirlwind,
const GUSTS: f64 = 0.35; // by up to such a share less and more
const BLOWS: f64 = 0.6; // seconds in which it comes, and goes
const STEPS: f64 = 0.004; // sizes: how far they are pushed aside for that

#[derive(Clone, Copy, Debug)]
struct Jolt {
    at: f64,
    place: [f64; 2],
    hard: f64,
}

/// The wind round the *middle*, the way of one that brings a building (`twister::clouds`), until
/// the second at which it *ends*.
#[derive(Clone, Copy, Debug)]
struct Gale {
    middle: [f64; 2],
    ends: f64,
}

impl Gale {
    /// How far (x, z) it makes somebody lean against it who has their *feet* there.
    fn leans(&self, seconds: f64, feet: Way) -> [f64; 2] {
        let blows = smooth(seconds / BLOWS).min(smooth((self.ends - seconds) / BLOWS));
        let (x, z) = (feet[0] - self.middle[0], feet[2] - self.middle[1]);
        let far = x.hypot(z);
        if blows <= 0.0 || far < 1e-6 {
            return [0.0; 2];
        }
        // Each of them feels the gusts at another moment.
        let felt = 7.0 * by_chance(feet);
        let gusts = 0.5 * ((3.1 * seconds + felt).sin() + (5.3 * seconds + 2.0 * felt).sin());
        let leans = BRACES * blows * (1.0 + GUSTS * gusts) / far;
        [-z * leans, x * leans]
    }
}

/// All that shakes them in a show, the first one first.
#[derive(Clone, Debug, Default)]
pub struct Staggers {
    jolts: Vec<Jolt>,
    gale: Option<Gale>,
}

impl Staggers {
    pub fn new<'a>(strikes: impl IntoIterator<Item = &'a Landing>) -> Self {
        let felt = strikes.into_iter().filter(|own| own.hard > FELT);
        let jolt = |own: &Landing| Jolt {
            at: own.at,
            place: [own.place[0], own.place[2]],
            hard: own.hard.min(1.0),
        };
        let mut all: Vec<Jolt> = felt.map(jolt).collect();
        all.sort_by(|a, b| a.at.total_cmp(&b.at));
        Self { jolts: all, gale: None }
    }

    /// The same in a whirlwind round the *middle* that is over at the second *ends*.
    pub fn in_gale(self, middle: [f64; 2], ends: f64) -> Self {
        Self { gale: Some(Gale { middle, ends }), ..self }
    }

    /// How far (x, z) somebody with their *feet* there leans then, in a building of that *size*.
    fn leans(&self, size: f64, seconds: f64, feet: Way) -> [f64; 2] {
        let mut found = self.gale.map_or([0.0; 2], |own| own.leans(seconds, feet));
        let late = REACH / FAST + GIVES + CATCHES;
        let first = self.jolts.partition_point(|own| own.at < seconds - late);
        for own in self.jolts[first..].iter().take_while(|own| own.at < seconds) {
            let (x, z) = (feet[0] - own.place[0], feet[2] - own.place[1]);
            let far = x.hypot(z);
            let gone = seconds - own.at - far / (FAST * size);
            let near = 1.0 - far / (REACH * size);
            if near <= 0.0 || gone <= 0.0 || gone >= GIVES + CATCHES {
                continue;
            }
            let leans = if gone < GIVES {
                smooth(gone / GIVES)
            } else {
                1.0 - smooth((gone - GIVES) / CATCHES)
            };
            let leans = LEANS * own.hard * near.sqrt() * leans / far.max(1e-6);
            found[0] += leans * x;
            found[1] += leans * z;
        }
        let all = found[0].hypot(found[1]);
        if all > 0.0 {
            // Ever less for more of them, without a kink.
            let less = MOST * (all / MOST).tanh() / all;
            found = found.map(|own| own * less);
        }
        found
    }

    /// What it does to them beside the *pose* that the show gives them; who lies feels nothing.
    pub fn with(&self, pose: Option<Pose>, size: f64, seconds: f64, feet: Way) -> Option<Pose> {
        let [x, z] = self.leans(size, seconds, feet);
        if x == 0.0 && z == 0.0 {
            return pose;
        }
        let far = STEPS * size / LEANS;
        let Some(mut own) = pose else {
            let angle = x.hypot(z);
            let spin = Some(Spin { axis: [z / angle, 0.0, -x / angle], pivot: feet });
            return Some(Pose { way: [far * x, 0.0, far * z], spin, angle, faded: 0.0 });
        };
        let stands = 1.0 - smooth(own.angle.abs() / FALLS);
        let (x, z) = (x * stands, z * stands);
        own.way = [own.way[0] + far * x, own.way[1], own.way[2] + far * z];
        // Two small turns are one about both of their axes.
        let first = own.spin.map_or([0.0; 3], |spin| spin.axis.map(|axis| axis * own.angle));
        let both = [first[0] + z, first[1], first[2] - x];
        let angle = both.iter().map(|own| own * own).sum::<f64>().sqrt();
        if angle > 0.0 {
            let pivot = own.spin.map_or(feet, |spin| spin.pivot);
            own.spin = Some(Spin { axis: both.map(|own| own / angle), pivot });
        }
        own.angle = angle;
        Some(own)
    }
}

const FALLS: f64 = 1.0; // who leans so far is falling: nothing else shakes them

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(at: f64, x: f64, hard: f64) -> Landing {
        Landing {
            contact: None,
            at,
            hard,
            place: [x, 0.0, 0.0],
            half: [1.0; 2],
            dusty: 1.0,
            way: None,
        }
    }

    #[test]
    fn who_is_near_gives_way_and_stands_again() {
        let own = Staggers::new(&[hit(1.0, 0.0, 1.0)]);
        let at = |seconds: f64, x: f64| own.with(None, 10.0, seconds, [x, 0.0, 0.0]);
        assert!(at(0.9, 2.0).is_none() && at(1.05, 2.0).is_none(), "it has not come to them");
        let leans = at(1.25, 2.0).unwrap();
        assert!(leans.angle > 0.1 && leans.way[0] > 0.0, "{leans:?}");
        assert!(leans.spin.unwrap().axis[2] < 0.0, "with the head away from it");
        assert!(at(2.5, 2.0).is_none() && at(1.5, 9.5).is_none(), "over, and too far away");
        assert!(Staggers::new(&[hit(1.0, 0.0, 0.2)]).jolts.is_empty(), "too soft");
    }

    #[test]
    fn who_stands_in_a_whirlwind_braces_against_it() {
        let own = Staggers::default().in_gale([0.0; 2], 4.0);
        let at = |seconds: f64, x: f64| own.leans(10.0, seconds, [x, 0.0, 0.0]);
        assert_eq!((at(0.0, 2.0), at(4.0, 2.0), at(2.0, 0.0)), ([0.0; 2], [0.0; 2], [0.0; 2]));
        let leans: Vec<[f64; 2]> = (10..34).map(|own| at(f64::from(own) / 10.0, 2.0)).collect();
        // It blows to -z there, they lean to +z.
        assert!(leans.iter().all(|own| own[0].abs() < 1e-9 && own[1] > 0.08), "{leans:?}");
        assert!(at(2.0, -2.0)[1] < -0.08, "on the other side the other way");
        let steps = (0..400).map(|own| f64::from(own) / 100.0);
        let far = |now: f64| (at(now + 0.01, 2.0)[1] - at(now, 2.0)[1]).abs();
        assert!(steps.map(far).fold(0.0, f64::max) < 0.012, "nobody jumps");
    }

    #[test]
    fn nobody_jumps() {
        let hits: Vec<Landing> =
            (0..20).map(|own| hit(f64::from(own) * 0.13, f64::from(own % 5) - 2.0, 1.0)).collect();
        let own = Staggers::new(&hits);
        let mut last = [0.0; 2];
        for step in 0..500 {
            let now = own.leans(10.0, f64::from(step) / 100.0, [3.0, 0.0, 1.0]);
            let far = (now[0] - last[0]).hypot(now[1] - last[1]);
            assert!(far < 0.06 && now[0].hypot(now[1]) <= MOST, "{step}: {far}");
            last = now;
        }
        assert_eq!(last, [0.0; 2]);
    }
}
