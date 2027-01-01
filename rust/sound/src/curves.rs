//! What a value of the game (Wwise: RTPC) does to a sound: the curves in the banks.
//!
//! The lookup is `CAkConversionTable` in Anno1800.exe, 0x1449c5540, with the shapes of its jump tables there and at
//! 0x144a04ac0; the engine writes the sines as polynomials that differ from them by less than 0.001. Anno117.exe has
//! its own at 0x144fd2a80 and 0x14507a1f0: the same nine shapes in the same order with the same numbers, and scaling 2
//! is decibels there too (0x144fd2f09). Only its silence is another number: -127 * 6.0206 = -764.6 (0x144fd2f9e, 0x144fd2fa6), not
//! -4096 (0x1449c59f0).
//! The scalings 3 (10^x) and 4 (10^(x/20)) that both have are used by no shipped bank for what is played here.
//!
//! A value that nobody has set has its default from the banks (`Settings::values`), else 0, and its curves count as ever.
//! Anno1800.exe: 0x144a1e170 gives it, 0 without an entry (0x144a1e1b9), and 0x1449c8db7 to 0x1449c8dfd looks the curve
//! up with it. Anno117.exe: 0x1562f2d60, used at 0x144fdd91b to 0x144fdd97c.
use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, PI};

/// The values that a game sets on an object, by the number of the parameter.
pub type Values = HashMap<u32, f64>;

/// How a value goes to a new one, up and down. Anno1800.exe: 0x144a21690 and its twin 0x144a219f0 make the way out of
/// the kinds 1 and 2, 0x144a04e60 and 0x144a04722 go it. Anno117.exe: 0x145053e50 and 0x1563fe4b0. The others: at once.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Ramp {
    #[default]
    AtOnce,
    /// So much in each second.
    Rate([f64; 2]),
    /// In so many seconds, the slower the nearer it comes.
    Glide([f64; 2]),
}

impl Ramp {
    /// The *kind* as the banks number it.
    pub fn of(kind: u32, ways: [f64; 2]) -> Self {
        match kind {
            1 => Self::Rate(ways),
            2 => Self::Glide(ways),
            _ => Self::AtOnce,
        }
    }

    /// Where a value that is *now* on its way to *wanted* is after so many *seconds*. *bend*: how fast a glide closes
    /// in, a number of the exe.
    pub fn after(self, now: f64, wanted: f64, seconds: f64, bend: f64) -> f64 {
        let way = |own: [f64; 2]| if wanted > now { own[0] } else { own[1] };
        match self {
            Self::Rate(own) if way(own) > 0.0 => {
                let most = way(own) * seconds;
                now + (wanted - now).clamp(-most, most)
            }
            Self::Glide(own) if way(own) > 0.0 => {
                wanted + (now - wanted) * (-bend * seconds / way(own)).exp()
            }
            _ => wanted,
        }
    }
}

/// What a value is at first, and how it follows a change.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Usual {
    pub value: f64,
    pub ramp: Ramp,
    /// What the engine itself puts in for each object, one of `built_in`; 0: nothing.
    pub built_in: u8,
}

/// Set for each object and ear at 0x144a58220 (Anno1800.exe).
pub mod built_in {
    /// How far the object is from the ear.
    pub const DISTANCE: u8 = 1;
    /// How many degrees to the right of where the ear looks.
    pub const AZIMUTH: u8 = 2;
}

/// What a curve changes. The numbers of a bank version are named in its reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drives {
    Volume,
    Pitch,
    /// How often a container starts its next sound, in seconds: added to its own time, times 1000
    /// (Anno1800.exe 0x144a4d93a, Anno117.exe 0x14500be3c).
    Transition,
    /// The crossfade of a layer: a linear gain.
    Fade,
    /// How much a filter takes away, 0 to 100.
    Filter(Filter),
    /// How much louder the high tones are as a whole (Anno 117): not played, filter.rs says why.
    Shelf,
    /// Percent: how far a sound spreads around where it comes from, and how far its channels move together.
    Width,
    Focus,
    /// Decibels: the level of a copy to one of the buses for echoes, and what the distance makes of all those (`echo`).
    Send(u8),
    FarSend,
    /// All else: not played here.
    Other,
}

/// A sound goes through pairs of filters, one after the other (filter.rs). A low pass takes its high tones away, a high
/// pass its low ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    /// The first pair: what the sound and all above it say, the buses too.
    Own(Pass),
    /// The second pair is on the way to its bus: what the nearest above it that has a bus of its own says. A bus that has
    /// this is one pair more.
    Bus(Pass),
    /// On the way to its bus too: by how far away it is.
    Far(Pass),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pass {
    Low,
    High,
}

/// The scaling of a curve that holds its volumes as gains.
const IN_GAINS: u8 = 2;
#[derive(Clone, Debug, PartialEq)]
pub struct Curve {
    pub parameter: u32,
    pub drives: Drives,
    pub scaling: u8,
    /// Value, result, and the shape of the piece that starts there.
    pub points: Vec<(f64, f64, u32)>,
    /// The decibels of no sound at all, which each game has as its own number (`Unsaid::silent`).
    pub silent: f64,
}

fn bent(shape: u32, t: f64) -> f64 {
    match shape {
        0 => 1.0 - (1.0 - t).powi(3),
        1 => (t * FRAC_PI_2).sin(),
        2 => t * (3.0 - t) / 2.0,
        3 if t <= 0.5 => (PI * t).sin() / 2.0,
        3 => 1.0 - (PI * t).sin() / 2.0,
        5 => (1.0 - (PI * t).cos()) / 2.0,
        6 => t * (t + 1.0) / 2.0,
        7 => 1.0 - (t * FRAC_PI_2).cos(),
        8 => t.powi(3),
        9 => 0.0,
        _ => t,
    }
}

/// Decibels of a gain in a curve: -1 is silence, 0 leaves the sound alone.
fn decibels(gain: f64, silent: f64) -> f64 {
    if gain <= -1.0 {
        silent
    } else if gain < 0.0 {
        20.0 * (1.0 + gain).log10()
    } else if gain < 1.0 {
        -20.0 * (1.0 - gain).log10()
    } else {
        -silent
    }
}

impl Curve {
    fn result(&self, value: f64) -> f64 {
        let (Some(first), Some(last)) = (self.points.first(), self.points.last()) else {
            return 0.0;
        };
        if value <= first.0 {
            return first.1;
        }
        let piece = self.points.windows(2).find(|own| own[0].0 <= value && value < own[1].0);
        piece.map_or(last.1, |own| {
            let ((x0, y0, shape), (x1, y1, _)) = (own[0], own[1]);
            y0 + (y1 - y0) * bent(shape, (value - x0) / (x1 - x0))
        })
    }

    /// It changes how loud something is.
    pub fn is_loudness(&self) -> bool {
        matches!(self.drives, Drives::Volume | Drives::Fade)
    }

    /// What it adds at that value: decibels, cents or seconds, or how much a filter takes away.
    pub fn at(&self, value: f64) -> f64 {
        self.made(self.result(value))
    }

    /// The most that it adds: no shape leaves the results of its two points.
    pub fn most(&self) -> f64 {
        let all = self.points.iter().map(|own| self.made(own.1));
        all.reduce(f64::max).unwrap_or_else(|| self.made(0.0))
    }

    fn made(&self, result: f64) -> f64 {
        match (self.drives, self.scaling) {
            (Drives::Fade, _) if result > 0.0 => 20.0 * result.log10(),
            (Drives::Fade, _) => self.silent,
            (_, IN_GAINS) => decibels(result, self.silent),
            _ => result,
        }
    }
}

/// What all *curves* add to one property. A parameter that has no value is 0.
pub fn sum<'a>(curves: impl IntoIterator<Item = &'a Curve>, of: Drives, values: &Values) -> f64 {
    let own = curves.into_iter().filter(|own| own.drives == of);
    own.map(|own| own.at(values.get(&own.parameter).copied().unwrap_or(0.0))).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curve_ends_at_its_last_points() {
        let points = vec![(0.0, -1.0, 4), (1.0, 0.0, 9), (2.0, 0.5, 4)];
        let own = Curve {
            parameter: 7,
            drives: Drives::Volume,
            scaling: IN_GAINS,
            points,
            silent: -99.0,
        };
        assert_eq!([own.at(-5.0), own.at(1.0), own.at(1.5)], [-99.0, 0.0, 0.0]);
        assert!((own.at(0.5) + 6.0206).abs() < 1e-4 && (own.at(9.0) - 6.0206).abs() < 1e-4);
        assert_eq!(sum([&own], Drives::Volume, &Values::new()), -99.0);
        assert_eq!(sum([&own], Drives::Pitch, &Values::from([(7, 0.0)])), 0.0);
        assert!((own.most() - 6.0206).abs() < 1e-4);
        assert_eq!(Curve { points: vec![], ..own }.most(), 0.0);
    }

    #[test]
    fn a_value_goes_to_the_new_one_in_its_own_way() {
        let slow = Ramp::of(1, [80.0, 40.0]);
        let half = [slow.after(0.0, 100.0, 0.5, 5.0), slow.after(100.0, 0.0, 0.5, 5.0)];
        assert_eq!((half, slow.after(99.0, 100.0, 0.5, 5.0)), ([40.0, 80.0], 100.0));
        let glides = Ramp::of(2, [1.0, 2.0]);
        let once = glides.after(0.0, 10.0, 0.4, 5.0);
        assert!((once - 10.0 * (1.0 - (-2.0_f64).exp())).abs() < 1e-12);
        // It makes no difference in how many steps.
        let twice = glides.after(glides.after(0.0, 10.0, 0.1, 5.0), 10.0, 0.3, 5.0);
        assert!((once - twice).abs() < 1e-12);
        assert_eq!(Ramp::of(0, [9.0; 2]).after(0.0, 7.0, 0.01, 5.0), 7.0);
        assert_eq!(Ramp::of(2, [0.0; 2]).after(0.0, 7.0, 0.01, 5.0), 7.0);
    }

    #[test]
    fn every_shape_runs_from_0_to_1_but_the_constant() {
        for shape in 0..9 {
            assert!(bent(shape, 0.0).abs() < 1e-12 && (bent(shape, 1.0) - 1.0).abs() < 1e-12);
        }
        assert_eq!(bent(9, 1.0), 0.0);
    }

    /// ANNO_GAMES: folders of games, `;` between them. How many curves of the shipped banks have which scaling.
    #[test]
    #[ignore]
    fn the_scalings_that_the_banks_have() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = anno_files::game::Game::open(std::path::Path::new(folder)).unwrap();
            let (mut found, mut unread) = (std::collections::BTreeMap::new(), 0);
            for name in game.names().filter(|name| name.ends_with(".bnk")) {
                let data = game.bytes(name).unwrap();
                let Ok(bank) = crate::bank::Bank::read(data, name) else {
                    unread += 1;
                    continue;
                };
                for object in &bank.objects {
                    let is_bus = object.what == crate::bank::What::Bus;
                    for curve in &object.curves {
                        let key =
                            (format!("{:?}", curve.drives), curve.scaling, is_bus, curve.parameter);
                        let own =
                            found.entry(key).or_insert((0, curve.at(0.0), curve.points.clone()));
                        own.0 += 1;
                    }
                }
            }
            found.retain(|key, _| key.0 != "Other");
            found.iter().for_each(|own| println!("CURVE {own:?}"));
            println!("{:?}: {unread} banks not read", game.which);
        }
    }
}
