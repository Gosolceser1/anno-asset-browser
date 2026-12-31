//! When a part or a lamp is there while the object works, for Blender: the gates of the games (`anno_files::gate`) asked
//! through one whole round, and only what changes is kept. `tools/blender-scripts/blender_comes.py` makes keys of it.
use anno_files::daylight::Hour;
use anno_files::gate::{self, Gate, Shown};
use anno_files::json::Json;

use crate::glb::object;

/// Seconds from one look to the next. The viewer's choice: a frame of Blender's usual 24 a second is no shorter.
const EVERY: f64 = 1.0 / 30.0;
/// No round is longer; one that is stays as it begins.
const LONGEST: f64 = 600.0;

/// What comes and goes.
pub struct Comes {
    /// After so many seconds it begins again; 0: it goes through it once.
    round: f64,
    /// When, and how much of it is there from then on.
    keys: Vec<[f64; 2]>,
    /// What the gates let through when it is there the most.
    pub most: Shown,
}

/// None: nothing of it changes with what the object does. *much*: how much is there by what the gates let through.
pub fn of(gates: &[Gate], hour: &Hour, much: impl Fn(&Shown) -> f64) -> Option<Comes> {
    let clocks = || gates.iter().flat_map(|own| &own.clocks);
    // Somebody with a script has times of their own.
    if clocks().any(|own| own.script.is_some()) {
        return None;
    }
    let long = clocks().map(|own| own.length / own.speed).fold(0.0, f64::max);
    if !(long > 0.0 && long <= LONGEST) {
        return None;
    }
    let is_round = clocks().all(|own| own.is_looped);
    let mut runs = Vec::new();
    let mut at =
        |seconds: f64| gate::through(gates, &mut runs, seconds, seconds, |own| hour.shows(own));
    let steps = (long / EVERY).ceil() as usize;
    // The first round leads in: what fades is then as it is in every other one.
    let begins = if is_round { steps } else { 0 };
    let mut all: Vec<(f64, Shown)> = Vec::new();
    for step in 0..=begins + steps {
        let shown = at(step as f64 * long / steps as f64);
        if step >= begins {
            all.push(((step - begins) as f64 * long / steps as f64, shown));
        }
    }
    if is_round {
        all.pop(); // the next one begins there
    }
    let most = all.iter().map(|own| own.1).max_by(|a, b| much(a).total_cmp(&much(b)))?;
    let whole = much(&most);
    let mut keys: Vec<[f64; 2]> = Vec::new();
    for (seconds, shown) in all {
        let share = if whole > 0.0 { much(&shown) / whole } else { 0.0 };
        if keys.last().is_none_or(|own| (own[1] - share).abs() > 1e-3) {
            keys.push([seconds, share]);
        }
    }
    (keys.len() > 1).then_some(Comes { round: if is_round { long } else { 0.0 }, keys, most })
}

impl Comes {
    pub fn told(&self) -> Json {
        let keys = self.keys.iter().map(|own| own.iter().copied().collect::<Json>()).collect();
        object([("round", self.round.into()), ("keys", Json::List(keys))])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_files::sequence::{Clock, Raised};

    #[test]
    fn it_is_there_while_its_bit_is_up() {
        let raised = vec![Raised { bits: 8, start: 1.0, end: 2.0 }];
        let clock = Clock { script: None, length: 4.0, is_looped: true, speed: 2.0, raised };
        let gate = Gate { need: 8, clocks: vec![clock.into()], ..Gate::default() };
        let own = of(&[gate], &Hour::plain(false), |own| own.color[3]).unwrap();
        assert_eq!(own.round, 2.0);
        assert_eq!(own.keys.iter().map(|own| own[1]).collect::<Vec<_>>(), [0.0, 1.0, 0.0]);
        assert!((own.keys[1][0] - 0.5).abs() < EVERY && (own.keys[2][0] - 1.0).abs() < EVERY);
        assert!(of(&[], &Hour::plain(false), |own| own.scale).is_none());
    }
}
