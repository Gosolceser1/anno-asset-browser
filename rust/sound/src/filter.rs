//! What a sound loses on its way: pairs of filters, one after the other. A low pass takes its high
//! tones away, a high pass its low ones, each so much from 0 to 100.
//!
//! The first pair is that of the sound itself (Anno1800.exe 0x144a435a0, Anno117.exe 0x144fec130),
//! the second is on its way to its bus (0x144a7c050, 0x14506dca0). A bus above it whose own way out
//! has filters gives one more: there it is one for all that comes through that bus, here one for
//! each sound, which adds up to the same.
//!
//! Each filter is a Butterworth filter of the second order: the low pass in Anno1800.exe at
//! 0x144a8d700, the high pass at 0x144a8d280, both of Anno117.exe at 0x1450680b0. A new value is
//! reached in steps, and what takes next to nothing is left out (0x144a89320, 0x1450657c0).
//!
//! NOT FOUND: Anno 117 has a third stage behind each pair, which lifts or lowers the high tones as
//! a whole (0x1450642f0). Its numbers are written at the start by protected code; sounds that use
//! it are told.
use std::f32::consts::{PI, SQRT_2};

use crate::clip::RATE;
use crate::curves::{Curve, Pass, Values};

pub const PASSES: [Pass; 2] = [Pass::Low, Pass::High];

/// How much one filter takes away.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Take {
    /// What stays the same while the sound plays.
    pub fixed: f64,
    /// The curves that follow the camera.
    pub live: Vec<Curve>,
    /// By how far away it is. The larger of the two counts.
    pub far: Option<Curve>,
    /// Beside the way that the sound goes, when all of that counts: `cone`. The largest of the three counts.
    pub beside: f64,
}

impl Take {
    pub fn is_nothing(&self) -> bool {
        *self == Self::default()
    }

    fn at(&self, is_highest: bool, share: f64, values: &Values) -> f64 {
        let at = |own: &Curve| own.at(values.get(&own.parameter).copied().unwrap_or(0.0));
        let own = joined(is_highest, self.live.iter().map(at).chain([self.fixed]));
        let beside = (self.beside > 0.0).then_some(share * self.beside);
        self.far.iter().map(at).chain(beside).fold(own, f64::max)
    }
}

/// What the filters of a sound take away, for each of `PASSES`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Takes {
    /// The first pair: what the sound and all above it say.
    pub own: [Take; 2],
    /// What each start draws on top of that.
    pub ranges: [Vec<[f64; 2]>; 2],
    /// The others: on its way to its bus, and on those of the buses above it to theirs.
    pub ways: Vec<[Take; 2]>,
    /// Of several values the highest counts, not their sum.
    pub is_highest: bool,
}

/// Several values of one filter as one.
pub fn joined(is_highest: bool, all: impl IntoIterator<Item = f64>) -> f64 {
    let all = all.into_iter();
    if is_highest { all.fold(0.0, f64::max) } else { all.sum() }
}

impl Takes {
    /// What each filter takes away at those *values*, one pair after the other. *drawn*: from
    /// `ranges`; *share*: how much of what is beside its way counts (`cone`).
    pub fn at(&self, drawn: [f64; 2], share: f64, values: &Values) -> Vec<f64> {
        let at = |own: &Take| own.at(self.is_highest, share, values);
        let own = self.own.iter().zip(drawn).map(|(own, drawn)| at(own) + drawn);
        own.chain(self.ways.iter().flatten().map(at)).collect()
    }
}

/// How one game makes a filter of what it takes away.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Numbers {
    /// What takes no more than that is left out.
    pub least: f32,
    /// The most that one takes.
    pub most: f32,
    /// Up to that much the frequency goes down evenly: from the first of `even`, by the second for
    /// each one.
    pub bend: f32,
    pub even: [f32; 2],
    /// From there on it goes down by so much of an octave for each one. The exe makes that of the
    /// bits of a number: what it multiplies with, what it adds, the three of the curve between two
    /// octaves, and the last factor.
    pub octaves: [f32; 2],
    pub curve: [f32; 3],
    pub hertz: f32,
    /// It is never higher than this part of the samples in a second.
    pub highest: f32,
    /// What stands for the tangent while a value changes: its third, fifth, seventh and ninth
    /// power. None: the tangent.
    pub tangent: Option<[f32; 4]>,
    /// A new value is reached in so many steps of so many samples.
    pub steps: usize,
    pub step: usize,
    /// How a filter ends that has no more to take away.
    pub ends: Ends,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ends {
    /// It goes there in its steps. Then what is left of a difference fades (Anno1800.exe
    /// 0x144a8a5f0).
    Fades,
    /// It stays as it is and gives way to the sound as it came in (Anno117.exe 0x145064da0).
    GivesWay,
}

/// What multiplies the sample that comes in and the two before it, and, taken away, the last two
/// that went out.
type Factors = [f64; 5];

impl Numbers {
    /// Without a step nothing goes on.
    pub fn checked(self) -> Result<Self, String> {
        let is_right = self.steps > 0 && self.step > 0;
        is_right.then_some(self).ok_or_else(|| "a new value has no steps".into())
    }

    /// The frequency from which on a low pass that takes that much lets nothing through:
    /// 0x144a9c8c0 of Anno1800.exe, 0x145065ae0 of Anno117.exe.
    fn frequency(&self, value: f32) -> f32 {
        let own = if value < self.bend {
            self.even[0] - self.even[1] * value
        } else {
            let [grade, first] = self.octaves;
            let bits = ((self.most - value) * grade + first) as u32;
            let within = (1 << (f32::MANTISSA_DIGITS - 1)) - 1;
            let part = f32::from_bits((bits & within) + 1.0_f32.to_bits());
            let [square, plain, more] = self.curve;
            ((part * square + plain) * part + more) * f32::from_bits(bits & !within) * self.hertz
        };
        own.min(self.highest * RATE as f32)
    }

    fn factors(&self, pass: Pass, value: f32, tangent: Option<[f32; 4]>) -> Factors {
        let own = match pass {
            Pass::Low => self.frequency(value),
            // It is the low pass that lets through what this one takes.
            Pass::High => self.frequency(self.most - value),
        };
        let angle = PI / RATE as f32 * own;
        let own = tangent.map_or_else(
            || angle.tan(),
            |powers| {
                let mut power = angle;
                let mut next = |factor: f32| {
                    power *= angle * angle;
                    power * factor
                };
                angle + powers.map(&mut next).iter().sum::<f32>()
            },
        );
        let own = match pass {
            Pass::Low => own.recip(),
            Pass::High => own,
        };
        let square = own * own;
        let all = (1.0 + SQRT_2 * own + square).recip();
        let last = (1.0 - SQRT_2 * own + square) * all;
        let (middle, before) = match pass {
            Pass::Low => (2.0 * all, 2.0 * (1.0 - square) * all),
            Pass::High => (-2.0 * all, -2.0 * (1.0 - square) * all),
        };
        [all, middle, all, before, last].map(f64::from)
    }
}

/// A sample of both sides.
type Both = [f64; 2];

/// One filter while a sound goes through it.
struct Stage {
    pass: Pass,
    /// What it takes away, what it shall take, and how many steps of the way are done.
    now: f32,
    wanted: f32,
    done: usize,
    is_out: bool,
    /// It was just left out, and a difference is left.
    fades: bool,
    factors: Factors,
    /// The last two samples that came in and the last two that went out, the later ones first.
    before: [Both; 4],
}

impl Stage {
    fn new(pass: Pass, wanted: f32, numbers: &Numbers) -> Self {
        let wanted = wanted.clamp(0.0, numbers.most);
        Self {
            pass,
            now: wanted,
            wanted,
            done: numbers.steps,
            is_out: wanted <= numbers.least,
            fades: false,
            factors: numbers.factors(pass, wanted, None),
            before: [[0.0; 2]; 4],
        }
    }

    /// From now on it shall take that much.
    fn wants(&mut self, wanted: f32, numbers: &Numbers) {
        let wanted = wanted.clamp(0.0, numbers.most);
        if wanted == self.wanted {
            return;
        }
        self.now = self.reached(numbers);
        self.wanted = wanted;
        self.is_out = self.now <= numbers.least && wanted <= numbers.least;
        self.done = if self.is_out { numbers.steps } else { 0 };
    }

    fn reached(&self, numbers: &Numbers) -> f32 {
        self.now + (self.wanted - self.now) * self.done as f32 / numbers.steps as f32
    }

    fn run(&mut self, samples: &mut [Both], numbers: &Numbers) {
        // The exe has as many samples at once as a new value takes.
        for samples in samples.chunks_mut(numbers.steps * numbers.step) {
            if self.is_out {
                self.rests(samples);
            } else if numbers.ends == Ends::GivesWay && self.wanted <= numbers.least {
                self.gives_way(samples);
                self.is_out = true;
            } else {
                for samples in samples.chunks_mut(numbers.step) {
                    if self.done < numbers.steps {
                        self.done += 1;
                        let own = self.reached(numbers);
                        self.factors = numbers.factors(self.pass, own, numbers.tangent);
                    }
                    self.takes_away(samples);
                }
                self.is_out = self.done == numbers.steps && self.wanted <= numbers.least;
                self.fades = self.is_out;
            }
            if self.is_out || self.done == numbers.steps {
                (self.now, self.done) = (self.wanted, numbers.steps);
            }
        }
    }

    fn takes_away(&mut self, samples: &mut [Both]) {
        let [f0, f1, f2, f3, f4] = self.factors;
        let [mut in1, mut in2, mut out1, mut out2] = self.before;
        for own in samples {
            let next = [0, 1].map(|side| {
                f0 * own[side] + f1 * in1[side] + f2 * in2[side] - f3 * out1[side] - f4 * out2[side]
            });
            (in2, in1, out2, out1) = (in1, *own, out1, next);
            *own = next;
        }
        self.before = [in1, in2, out1, out2];
    }

    /// The sound goes by; the last of it stands for what came in and for what went out.
    fn rests(&mut self, samples: &mut [Both]) {
        let count = samples.len();
        if count < 2 {
            return;
        }
        if std::mem::take(&mut self.fades) {
            let [came, _, went, _] = self.before;
            for (number, own) in samples.iter_mut().enumerate() {
                let left = 1.0 - (number + 1) as f64 / count as f64;
                *own = [0, 1].map(|side| own[side] + (went[side] - came[side]) * left);
            }
        }
        let [before, last] = [samples[count - 2], samples[count - 1]];
        self.before = [last, before, last, before];
    }

    fn gives_way(&mut self, samples: &mut [Both]) {
        let count = samples.len() as f64;
        let came = samples.to_vec();
        self.takes_away(samples);
        for (number, (own, came)) in samples.iter_mut().zip(came).enumerate() {
            let part = number as f64 / count;
            *own = [0, 1].map(|side| own[side] * (1.0 - part) + came[side] * part);
        }
    }
}

/// All filters of one sound, one after the other.
#[derive(Default)]
pub struct Chain {
    all: Vec<Stage>,
}

impl Chain {
    /// Let *samples* through. *takes*: what `Takes::at` says now.
    pub fn run(&mut self, samples: &mut [Both], takes: &[f64], numbers: &Numbers) {
        if self.all.len() != takes.len() {
            let own = PASSES.iter().cycle().zip(takes);
            self.all = own.map(|(&pass, &own)| Stage::new(pass, own as f32, numbers)).collect();
        }
        for (stage, &own) in self.all.iter_mut().zip(takes) {
            stage.wants(own as f32, numbers);
            stage.run(samples, numbers);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::curves::Drives;

    /// What Anno1800.exe has.
    pub fn numbers() -> Numbers {
        Numbers {
            least: 0.1,
            most: 100.0,
            bend: 30.0,
            even: [20_000.0, 433.333_34],
            octaves: [1_042_939.94, 1_065_353_216.0],
            curve: [0.325_189_77, 0.020_805_772, 0.653_043_45],
            hertz: 16.797_443,
            highest: 0.45,
            tangent: None,
            steps: 8,
            step: 128,
            ends: Ends::Fades,
        }
    }

    /// What Anno117.exe has instead.
    pub fn numbers_117() -> Numbers {
        let tangent = Some([0.333_333_34, 0.133_333_34, 0.053_968_254, 0.021_869_488]);
        Numbers { tangent, ends: Ends::GivesWay, ..numbers() }
    }

    fn near(own: f32, wanted: f32) -> bool {
        (own / wanted - 1.0).abs() < 1e-6
    }

    /// 0x144a9c8c0 of Anno1800.exe, calculated by its own instructions.
    #[test]
    fn a_frequency_is_that_of_the_game() {
        let wanted = [
            (0.0, 20_000.0),
            (0.1, 19_956.668),
            (10.0, 15_666.667),
            (29.9, 7_043.333_5),
            (30.0, 7_015.957_5),
            (30.5, 6_719.726_6),
            (50.0, 1_246.517_5),
            (70.0, 223.354_69),
            (90.0, 39.694_927),
            (99.5, 17.503_262),
            (100.0, 16.781_301),
        ];
        for (value, wanted) in wanted {
            let own = numbers().frequency(value);
            assert!(near(own, wanted), "{value}: {own}, not {wanted}");
        }
    }

    #[test]
    fn the_factors_are_those_of_the_game() {
        let of = |own: &Numbers, value| own.factors(Pass::Low, value, own.tangent);
        let wanted = [
            (of(&numbers(), 30.0), [0.125_777, -0.777_398, 0.280_505]),
            (of(&numbers(), 10.0), [0.449_158, 0.567_534, 0.229_097]),
            (of(&numbers_117(), 10.0), [0.445_160, 0.554_235, 0.226_406]),
            (of(&numbers(), 50.0), [0.005_957, -1.770_109, 0.793_937]),
        ];
        for (own, wanted) in wanted {
            let found = [own[0], own[3], own[4]];
            let is_near = found.iter().zip(wanted).all(|(own, wanted)| (own - wanted).abs() < 1e-5);
            assert!(is_near, "{own:?}, not {wanted:?}");
        }
    }

    /// How loud a tone of that frequency is behind the filters, after they have settled.
    fn loudness(hertz: f64, takes: &[f64], numbers: &Numbers) -> f64 {
        let tone =
            |own: usize| (std::f64::consts::TAU * hertz * own as f64 / f64::from(RATE)).sin();
        let mut samples: Vec<Both> = (0..RATE as usize).map(|own| [tone(own); 2]).collect();
        Chain::default().run(&mut samples, takes, numbers);
        let own = samples[samples.len() / 2..].iter().map(|own| own[0].abs()).fold(0.0, f64::max);
        20.0 * own.log10()
    }

    #[test]
    fn a_low_pass_takes_the_high_tones_and_a_high_pass_the_low_ones() {
        let numbers = numbers();
        let edge = f64::from(numbers.frequency(50.0));
        // Half of its strength is gone at the edge, 12 decibels more with each octave.
        assert!((loudness(edge, &[50.0, 0.0], &numbers) + 3.01).abs() < 0.05);
        assert!((loudness(edge * 4.0, &[50.0, 0.0], &numbers) + 24.0).abs() < 1.5);
        assert!(loudness(edge / 8.0, &[50.0, 0.0], &numbers).abs() < 0.05);
        assert!((loudness(edge, &[0.0, 50.0], &numbers) + 3.01).abs() < 0.05);
        assert!((loudness(edge / 4.0, &[0.0, 50.0], &numbers) + 24.0).abs() < 0.5);
        // Two pairs, one after the other.
        assert!((loudness(edge, &[50.0, 0.0, 50.0, 0.0], &numbers) + 6.02).abs() < 0.1);
        assert_eq!(loudness(5_000.0, &[0.1, 0.0], &numbers), loudness(5_000.0, &[], &numbers));
    }

    /// A tone while the low pass goes to and fro. What a filter held back catches up when it lets
    /// go, in 21 thousandths of a second: the tone is up to twice as steep then, but never jumps.
    #[test]
    fn nothing_clicks() {
        let steepest = std::f64::consts::TAU * 200.0 / f64::from(RATE);
        for numbers in [numbers(), numbers_117()] {
            let mut chain = Chain::default();
            let mut last: Option<Both> = None;
            let mut number = 0;
            for own in [0.0, 60.0, 60.0, 20.0, 0.0, 0.0, 0.05, 90.0, 0.0, 0.0] {
                let tone = |own| f64::sin(steepest * own as f64);
                let mut samples: Vec<Both> =
                    (number..number + 2400).map(|own| [tone(own); 2]).collect();
                number += samples.len();
                chain.run(&mut samples, &[own, 0.0], &numbers);
                for own in samples {
                    let jump = last.map_or(0.0, |last| (own[0] - last[0]).abs());
                    assert!(jump < 2.0 * steepest, "{:?}: {jump}", numbers.ends);
                    last = Some(own);
                }
            }
        }
    }

    #[test]
    fn a_new_value_is_reached_in_its_steps() {
        let numbers = numbers();
        let mut own = Stage::new(Pass::Low, 0.0, &numbers);
        let run = |own: &mut Stage, count: usize| own.run(&mut vec![[1.0; 2]; count], &numbers);
        run(&mut own, 1024);
        assert!(own.is_out);
        own.wants(80.0, &numbers);
        run(&mut own, 256);
        assert_eq!((own.done, own.reached(&numbers), own.is_out), (2, 20.0, false));
        // It leaves from where it is.
        own.wants(0.0, &numbers);
        run(&mut own, 512);
        assert_eq!((own.done, own.reached(&numbers), own.is_out), (4, 10.0, false));
        run(&mut own, 512);
        assert_eq!((own.now, own.is_out, own.fades), (0.0, true, true));
        run(&mut own, 1024);
        assert!(!own.fades);
        // Anno 117 is there after one round, whatever it takes.
        let numbers = numbers_117();
        let mut own = Stage::new(Pass::Low, 80.0, &numbers);
        own.wants(0.05, &numbers);
        own.run(&mut vec![[1.0; 2]; 1024], &numbers);
        assert_eq!((own.now, own.is_out, own.fades), (0.05, true, false));
    }

    #[test]
    fn several_values_make_one() {
        let curve = |parameter, own| Curve {
            parameter,
            drives: Drives::Other,
            scaling: 0,
            silent: -99.0,
            points: vec![(0.0, 0.0, 4), (100.0, own, 4)],
        };
        let own = Take { fixed: 10.0, live: vec![curve(1, 40.0)], ..Take::default() };
        let way = Take { fixed: 5.0, live: vec![], far: Some(curve(2, 60.0)), beside: 50.0 };
        let takes = |is_highest| Takes {
            own: [own.clone(), Take::default()],
            ranges: Default::default(),
            ways: vec![[way.clone(), Take::default()]],
            is_highest,
        };
        let values = Values::from([(1, 50.0), (2, 50.0)]);
        assert_eq!(takes(false).at([1.0, 2.0], 0.0, &values), [31.0, 2.0, 30.0, 0.0]);
        assert_eq!(takes(true).at([1.0, 2.0], 0.0, &values), [21.0, 2.0, 30.0, 0.0]);
        assert_eq!(takes(true).at([0.0; 2], 0.0, &Values::new()), [10.0, 0.0, 5.0, 0.0]);
        // Beside the way that it goes: the largest of the three.
        assert_eq!(takes(true).at([0.0; 2], 0.08, &Values::new()), [10.0, 0.0, 5.0, 0.0]);
        assert_eq!(takes(true).at([0.0; 2], 0.5, &Values::new()), [10.0, 0.0, 25.0, 0.0]);
        assert_eq!(takes(false).at([1.0, 2.0], 1.0, &values), [31.0, 2.0, 50.0, 0.0]);
    }
}
