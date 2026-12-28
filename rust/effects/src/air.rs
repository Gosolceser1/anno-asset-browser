//! The air that a blast or a heavy blow pushes away: the waves and `push` of app/moved_air.py.
use crate::falling::Landing;
use crate::told::Numbers;

const MOST: usize = 4; // so many waves are felt at once, the strongest ones
const FAST: f64 = 2.2; // diagonals a second that a wave runs,
const FRONT: f64 = 0.05; // seconds until it blows fully where it has come to,
const LASTS: f64 = 0.4; // and until it turns round and sucks
const BLOWS: f64 = 16.0; // the strongest one, in the strength of the games' winds
const REACH: f64 = 0.45; // so far away it is half as strong
const OVER: f64 = 8.0 * LASTS; // seconds after which nothing is left of one

const SOFT: f64 = 0.12; // what lands softer than that moves no air
const AT_ONCE: f64 = 0.12; // seconds: what hits within that is one blow
const TOGETHER: f64 = 1.4; // the hardest that many blows at once can be

// How long banners swing after a blow (app/banner_flaps.py; a look of the viewer).
const MOST_FLAPS: usize = 8; // blows that are felt at once, the strongest ones
const CALMS: f64 = 0.85; // seconds in which one swings a third as far
const HANGS: f64 = 3.6; // and after so many it hangs still
const BEGINS: f64 = 0.08; // seconds until a blow has its full strength

/// At the second *at* something hits that place, so *hard*.
#[derive(Clone, Copy)]
struct Blow {
    at: f64,
    x: f64,
    z: f64,
    hard: f64,
}

/// All blows of a show, in a model with that diagonal (*size*).
pub struct Air {
    size: f64,
    blows: Vec<Blow>,
    /// What only banners and plants feel: the ground that shakes under them.
    trembles: Vec<Blow>,
}

/// A blow on its way: from where, for how long, and how strong it began.
pub struct Wave {
    x: f64,
    z: f64,
    gone: f64,
    strong: f64,
}

impl Wave {
    /// As the shaders take it: x, z, seconds on its way, how strong it began.
    pub fn row(&self) -> [f64; 4] {
        [self.x, self.z, self.gone, self.strong]
    }
}

/// All that hits at once as one, in the middle of it.
fn as_one(strikes: &[Landing]) -> Blow {
    let whole: f64 = strikes.iter().map(|one| one.hard).sum();
    let middle =
        |axis: usize| strikes.iter().map(|one| one.place[axis] * one.hard).sum::<f64>() / whole;
    let hard = strikes.iter().map(|one| one.hard * one.hard).sum::<f64>().sqrt();
    Blow { at: strikes[0].at, x: middle(0), z: middle(2), hard: hard.min(TOGETHER) }
}

impl Air {
    /// The blows of those *strikes* in a model with that diagonal (*size*).
    pub fn of(size: f64, mut strikes: Vec<Landing>) -> Self {
        strikes.retain(|one| one.hard > SOFT);
        strikes.sort_by(|a, b| a.at.total_cmp(&b.at));
        let (mut blows, mut first) = (Vec::new(), 0);
        for next in 1..=strikes.len() {
            if next == strikes.len() || strikes[next].at - strikes[first].at > AT_ONCE {
                blows.push(as_one(&strikes[first..next]));
                first = next;
            }
        }
        Self { size, blows, trembles: Vec::new() }
    }

    /// The same where the ground shakes too: when, at which x and z, and how hard.
    pub fn trembling(mut self, all: Vec<[f64; 4]>) -> Self {
        self.trembles = all.into_iter().map(|[at, x, z, hard]| Blow { at, x, z, hard }).collect();
        self
    }

    pub fn told(numbers: &mut Numbers) -> Option<Self> {
        let ([size], many) = (numbers.some()?, numbers.count()?);
        let one = |_| numbers.some().map(|[at, x, z, hard]| Blow { at, x, z, hard });
        let blows = (0..many).map(one).collect::<Option<_>>()?;
        Some(Self { size, blows, trembles: Vec::new() })
    }

    /// Those that are on their way at that second of the show, at most MOST.
    pub fn waves(&self, seconds: f64) -> Vec<Wave> {
        Self::strongest(self.blows.iter(), seconds)
    }

    /// The same with the shaking of the ground, for what grows in it.
    pub fn shaken(&self, seconds: f64) -> Vec<Wave> {
        Self::strongest(self.blows.iter().chain(&self.trembles), seconds)
    }

    fn strongest<'a>(blows: impl Iterator<Item = &'a Blow>, seconds: f64) -> Vec<Wave> {
        let mut found: Vec<Wave> = blows
            .map(|&Blow { at, x, z, hard }| Wave { x, z, gone: seconds - at, strong: BLOWS * hard })
            .filter(|wave| wave.gone > 0.0 && wave.gone < OVER)
            .collect();
        let felt = |wave: &Wave| wave.strong * (-wave.gone / LASTS).exp();
        found.sort_by(|one, two| felt(two).total_cmp(&felt(one)));
        found.truncate(MOST);
        found
    }

    /// The blows that banners feel then: x, z, seconds since, how strong they are by now. The weakest that has no room
    /// any more is taken off all others, so that none ends with a jerk.
    pub fn flaps(&self, seconds: f64) -> Vec<[f64; 4]> {
        let mut found = Vec::new();
        for &Blow { at, x, z, hard } in self.blows.iter().chain(&self.trembles) {
            let gone = seconds - at;
            if gone > 0.0 && gone < HANGS - 1e-9 {
                let left = (-gone / CALMS).exp() * (1.0 - gone / HANGS) * (gone / BEGINS).min(1.0);
                found.push([x, z, gone, hard * left]);
            }
        }
        found.sort_by(|one, two| two[3].total_cmp(&one[3]));
        let least = found.get(MOST_FLAPS).map_or(0.0, |own| own[3]);
        found.truncate(MOST_FLAPS);
        found.iter_mut().for_each(|own| own[3] -= least);
        found
    }

    /// The wind (x, z) of the *waves* at that place.
    pub fn push(&self, waves: &[Wave], [x, z]: [f64; 2]) -> [f64; 2] {
        let mut pushed = [0.0; 2];
        for wave in waves {
            let away = [x - wave.x, z - wave.z];
            let far = away[0].hypot(away[1]);
            let since = wave.gone - far / (FAST * self.size);
            if far <= 1e-6 || since <= 0.0 {
                continue;
            }
            let reach = far / (REACH * self.size);
            let share = (since / FRONT).min(1.0) * (1.0 - since / LASTS) * (-since / LASTS).exp();
            let blown = wave.strong * (share / (1.0 + reach * reach));
            pushed[0] += blown * away[0] / far;
            pushed[1] += blown * away[1] / far;
        }
        pushed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wave_runs_out_pushes_and_then_sucks() {
        let air = Air {
            size: 10.0,
            blows: vec![Blow { at: 1.0, x: 0.0, z: 0.0, hard: 1.0 }],
            trembles: Vec::new(),
        };
        let at = |seconds: f64| air.push(&air.waves(seconds), [2.2, 0.0])[0];
        assert_eq!((at(0.9), at(1.05)), (0.0, 0.0)); // it is there after a tenth of a second
        assert!(at(1.2) > 0.0 && at(1.8) < 0.0);
        assert_eq!(at(9.0), 0.0);
        assert!(air.flaps(0.9).is_empty() && air.flaps(5.0).is_empty());
        assert_eq!(air.flaps(2.0).len(), 1); // a banner swings on after the wave
    }
}
