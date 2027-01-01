//! What else is heard of a sound of Anno 1800 beside itself: a copy that goes to a bus for echoes (an "auxiliary" bus of
//! the banks), is changed there by the effect of that bus and is added to the rest.
//!
//! The nearest node that says something of its own about it, or the topmost, names up to four such buses, each with a
//! level (0x144a13dc0, 0x1449f3ad0). How loud the copy is, in 0x144a81c20, as gains:
//!
//! `loud = send * own * far * bus`
//!
//! * `send`: the level of that node, decibels from its own property, its curves and its states; as a gain never above 4.
//! * `own`: how loud the sound is without its way to its own bus: neither that bus counts nor the volume towards it.
//! * `far`: of the curves by distance the one for copies, not the one for the sound itself (0x144a2db20, use 2); without
//!   one it is 1 (0x1449f4fd2).
//! * `bus`: how loud the bus for echoes and those above it are.
//!
//! So a copy can be heard from farther away than its sound, or the other way round. The effect is one equaliser for all
//! that goes to that bus: three filters, each of five factors, and a level behind them (0x1449d7150):
//!
//! `y[n] = b0 x[n] + b1 x[n-1] + b2 x[n-2] - a1 y[n-1] - a2 y[n-2]`, the level is `10^(0.05 dB)`.
//!
//! `Band::factors` has what 0x1449ab170 makes of kind, frequency, gain and Q. Its gains come from a short formula for
//! powers of ten that is up to 0.02 dB off; ours are the exact powers, as everywhere in this crate. The other effects (a
//! room, a delay) are not read whole: what goes to them is told and not played. Not for Anno 117: nothing of this was
//! read there.
//!
//! Read by files (Opus 5.6, Medium), 2027-01-01. What finds the places again: the bytes in `Numbers::read`.
use crate::bytes::Reader;
use crate::clip::RATE;
use crate::code::Code;
use crate::curves::{Curve, Drives, Values, sum};
use crate::speakers::Each;

/// The number of the equaliser among the effects of the banks.
pub const EQUALISER: u32 = 0x0069_0003;
const BANDS: usize = 3;

/// One filter of an equaliser as the banks have it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Band {
    /// 0 low pass, 1 high pass, 2 band pass, 3 notch, 4 low shelf, 5 high shelf, 6 a peak: 0x1449d6ca0 chooses by it.
    pub kind: u32,
    /// Decibels; only for the last three.
    pub gain: f64,
    pub hertz: f64,
    pub q: f64,
    pub is_on: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Equaliser {
    pub bands: [Band; BANDS],
    /// Decibels.
    pub level: f64,
}

impl Equaliser {
    /// The 56 bytes of its settings.
    pub(crate) fn read(from: &mut Reader) -> Result<Self, String> {
        let mut own = Self::default();
        for band in &mut own.bands {
            *band = Band {
                kind: from.u32()?,
                gain: from.f32()?,
                hertz: from.f32()?,
                q: from.f32()?,
                is_on: from.u8()? != 0,
            };
        }
        own.level = from.f32()?;
        from.skip(1)?; // whether the channel of the low tones goes through it, too: we have none
        Ok(own)
    }
}

/// Where a copy of a sound goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Echo {
    /// The bus for echoes.
    pub bus: u32,
    /// What that bus does to all that it gets, one after the other.
    pub effects: Vec<Equaliser>,
    /// It is a copy of what a bus gives on, not of the sound alone: its filters and its cone count, too.
    pub is_of_bus: bool,
    /// Which of the four of its node it is.
    pub slot: u8,
    /// Decibels: the level of the send.
    pub send: f64,
    /// Decibels: so much louder than the sound itself is the rest, both without what follows the camera.
    pub more: f64,
    /// All curves that follow the camera: of the send, of the loudness, and that by distance.
    pub live: Vec<Curve>,
}

impl Echo {
    /// How loud the copy is, as a gain. *gain*: how loud the sound itself is without what follows the camera.
    pub fn loud(&self, gain: f64, numbers: &Numbers, values: &Values) -> f64 {
        let of = |own: Drives| sum(&self.live, own, values);
        let send = 10_f64.powf((self.send + of(Drives::Send(self.slot))) / 20.0).min(numbers.most);
        let rest = self.more + of(Drives::Volume) + of(Drives::Fade) + of(Drives::FarSend);
        gain * send * 10_f64.powf(rest / 20.0)
    }
}

/// The numbers of the exe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Numbers {
    /// A frequency is never higher than this part of the samples in a second.
    highest: f64,
    half_turn: f64,
    turn: f64,
    root: f64,
    half: f64,
    /// What makes a tenth power of the decibels of a shelf or a peak.
    grade: f64,
    /// The most that a send gives, as a gain.
    pub most: f64,
    /// What makes a tenth power of the decibels of the level.
    level: f64,
}

impl Numbers {
    pub(crate) fn read(code: &Code) -> Result<Self, String> {
        let float = |at, form| code.float(at, form);
        Ok(Self {
            highest: float(0x1_449A_B1A1, "f30f5935????????488bf2488be9440f2940c80f57ff")?,
            half_turn: float(0x1_449A_B1FC, "f30f5935????????f30f5ef10f28c6e8????????410f28c9")?,
            root: float(0x1_449A_B22B, "f30f5915????????440f28c1f30f5cd9f3450f58c1")?,
            turn: float(0x1_449A_B2E3, "f30f5935????????f30f5ef10f28c6e8????????f30f100d")?,
            half: float(0x1_449A_B2F7, "f30f100d????????440f28d0f30f5e8c24f80000000f28d8")?,
            grade: float(0x1_449A_B3AC, "f30f5905????????0f2f05????????726df30f5905")?,
            most: float(0x1_449F_3B88, "f30f103d????????f30f118424300100000f84")?,
            level: float(0x1_449D_790C, "f30f590d????????e8????????440fb64b480f28d0")?,
        })
    }

    fn gain(&self, level: f64) -> f64 {
        10_f64.powf(level * self.level)
    }
}

/// b0, b1, b2, a1, a2.
type Factors = [f64; 5];

impl Band {
    /// 0x1449ab170. None: a kind that the exe does not have either.
    fn factors(&self, numbers: &Numbers) -> Option<Factors> {
        let rate = f64::from(RATE);
        let hertz = self.hertz.min(rate * numbers.highest);
        let tangent = || (hertz * numbers.half_turn / rate).tan();
        let (sine, cosine) = (hertz * numbers.turn / rate).sin_cos();
        let narrow = sine * (numbers.half / self.q);
        // The root of the gain.
        let a = 10_f64.powf(self.gain * numbers.grade);
        let bend = sine * a.sqrt() * numbers.root;
        let (own, by) = match self.kind {
            0 => {
                let t = 1.0 / tangent();
                let (square, across) = (t * t, t * numbers.root);
                let rest = square + 1.0 - across;
                ([1.0, 2.0, 1.0, 2.0 * (1.0 - square), rest], square + 1.0 + across)
            }
            1 => {
                let t = tangent();
                let (square, across) = (t * t, t * numbers.root);
                let rest = square + 1.0 - across;
                ([1.0, -2.0, 1.0, -2.0 * (1.0 - square), rest], square + 1.0 + across)
            }
            2 => ([narrow, 0.0, -narrow, -2.0 * cosine, 1.0 - narrow], 1.0 + narrow),
            3 => ([1.0, -2.0 * cosine, 1.0, -2.0 * cosine, 1.0 - narrow], 1.0 + narrow),
            4 => {
                let (up, down) = ((a + 1.0) * cosine, (a - 1.0) * cosine);
                let (low, high) = (a + 1.0 + down, a + 1.0 - down);
                let middle = 2.0 * a * (a - 1.0 - up);
                let back = -2.0 * (a - 1.0 + up);
                ([(high + bend) * a, middle, (high - bend) * a, back, low - bend], low + bend)
            }
            5 => {
                let (up, down) = ((a + 1.0) * cosine, (a - 1.0) * cosine);
                let (low, high) = (a + 1.0 + down, a + 1.0 - down);
                let middle = -2.0 * a * (a - 1.0 + up);
                let back = 2.0 * (a - 1.0 - up);
                ([(low + bend) * a, middle, (low - bend) * a, back, high - bend], high + bend)
            }
            6 => {
                let (up, down) = (narrow * a, narrow / a);
                let middle = -2.0 * cosine;
                ([1.0 + up, middle, 1.0 - up, middle, 1.0 - down], 1.0 + down)
            }
            _ => return None,
        };
        Some(own.map(|own| own / by))
    }
}

/// A filter with what it heard last, for each speaker.
struct Running {
    factors: Factors,
    /// The two last that came in and the two last that went out.
    before: [Each; 4],
}

/// The sum of all copies that go to one bus, and its effect.
pub struct Bus {
    pub id: u32,
    filters: Vec<Running>,
    level: f64,
    mix: Vec<Each>,
    is_fed: bool,
}

/// What is left of a sound in the filters below that, in steps of a sample, is silence.
const SILENT: f64 = 1e-3;

impl Bus {
    pub fn new(id: u32, effects: &[Equaliser], numbers: &Numbers) -> Self {
        let on = effects.iter().flat_map(|own| &own.bands).filter(|own| own.is_on);
        let filters = on
            .filter_map(|own| own.factors(numbers))
            .map(|factors| Running { factors, before: Default::default() })
            .collect();
        let level = effects.iter().map(|own| numbers.gain(own.level)).product();
        Self { id, filters, level, mix: Vec::new(), is_fed: false }
    }

    /// A new block of so many samples begins.
    pub fn begins(&mut self, count: usize) {
        self.mix.clear();
        self.mix.resize(count, Each::default());
        self.is_fed = false;
    }

    /// Where the copies of this block are added.
    pub fn takes(&mut self) -> &mut [Each] {
        self.is_fed = true;
        &mut self.mix
    }

    /// Lets the block through its effect and adds it to *mix*. No: nothing sounds in it any more.
    pub fn gives(&mut self, mix: &mut [Each], speakers: usize) -> bool {
        for filter in &mut self.filters {
            let [b0, b1, b2, a1, a2] = filter.factors;
            let [in1, in2, out1, out2] = &mut filter.before;
            for own in &mut self.mix {
                for side in 0..speakers {
                    let came = own[side];
                    let goes = b0 * came + b1 * in1[side] + b2 * in2[side]
                        - a1 * out1[side]
                        - a2 * out2[side];
                    (in2[side], in1[side]) = (in1[side], came);
                    (out2[side], out1[side]) = (out1[side], goes);
                    own[side] = goes;
                }
            }
        }
        for (to, own) in mix.iter_mut().zip(&self.mix) {
            for side in 0..speakers {
                to[side] += own[side] * self.level;
            }
        }
        let left = self.filters.iter().flat_map(|own| own.before.as_flattened());
        self.is_fed || left.fold(0.0, |most: f64, own| most.max(own.abs())) > SILENT
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// What Anno1800.exe has.
    pub fn numbers() -> Numbers {
        Numbers {
            highest: 0.45,
            half_turn: std::f64::consts::PI,
            turn: std::f64::consts::TAU,
            root: std::f64::consts::SQRT_2,
            half: 0.5,
            grade: 0.025,
            most: 4.0,
            level: 0.05,
        }
    }

    impl Numbers {
        /// The largest difference to others.
        pub fn furthest(&self, other: &Self) -> f64 {
            let all = |own: &Self| {
                let turns = [own.half_turn, own.turn, own.root, own.half];
                [turns, [own.highest, own.grade, own.most, own.level]]
            };
            let both = all(self).into_iter().flatten().zip(all(other).into_iter().flatten());
            both.map(|own| (own.0 - own.1).abs()).fold(0.0, f64::max)
        }
    }

    const fn band(kind: u32, gain: f64, hertz: f64, q: f64) -> Band {
        Band { kind, gain, hertz, q, is_on: true }
    }

    /// 0x1449ab170 of Anno1800.exe calculated these itself (`anno_research run`, 2027-01-01): 48000 samples a second,
    /// 800 Hz, -4 dB, Q 3, for each kind.
    #[test]
    fn the_factors_are_those_of_the_game() {
        let wanted = [
            [0.002_550_536, 0.005_101_072, 0.002_550_536, -1.852_146_5, 0.862_348_6],
            [0.928_623_8, -1.857_247_6, 0.928_623_8, -1.852_146_5, 0.862_348_6],
            [0.017_123_103, 0.0, -0.017_123_103, -1.954_985_3, 0.965_753_85],
            [0.982_876_96, -1.954_985_3, 0.982_876_96, -1.954_985_3, 0.965_753_85],
            [0.983_252_47, -1.836_723_8, 0.861_521_6, -1.834_398_6, 0.847_099_3],
            [0.644_640_2, -1.182_527_1, 0.546_074_27, -1.868_008_3, 0.876_195_67],
            [0.992_159_1, -1.946_451, 0.965_013_3, -1.946_451, 0.957_172_57],
        ];
        // What the exe makes of -4 dB with its short formula (0x1449ab3ac to 0x1449ab417); the exact power is 0.79433.
        let gain = 0.796_143_29_f64.log10() / numbers().grade;
        for (kind, wanted) in (0..).zip(wanted) {
            let own = band(kind, gain, 800.0, 3.0).factors(&numbers()).unwrap();
            let far = own.iter().zip(wanted).map(|(own, wanted)| (own - wanted).abs());
            let far = far.fold(0.0, f64::max);
            // The exe calculates with four bytes.
            assert!(far < 3e-6, "kind {kind}: {own:?}, not {wanted:?}");
        }
        assert_eq!(band(7, 0.0, 800.0, 3.0).factors(&numbers()), None);
    }

    /// How loud a tone is behind the bus, in decibels.
    fn behind(effects: &[Equaliser], hertz: f64) -> f64 {
        let mut bus = Bus::new(1, effects, &numbers());
        let (mut mix, count) = (Vec::new(), 4800);
        for block in 0..10 {
            bus.begins(count);
            for (number, own) in bus.takes().iter_mut().enumerate() {
                let at = (block * count + number) as f64 / f64::from(RATE);
                own[1] = 1000.0 * (std::f64::consts::TAU * hertz * at).sin();
            }
            mix = vec![Each::default(); count];
            assert!(bus.gives(&mut mix, 2));
        }
        assert!(mix.iter().all(|own| own[0] == 0.0));
        20.0 * (mix.iter().map(|own| own[1].abs()).fold(0.0, f64::max) / 1000.0).log10()
    }

    /// The echo of the park: low tones 2 dB quieter, high ones as they are.
    #[test]
    fn a_shelf_lowers_the_low_tones() {
        let bands = [band(4, -2.0, 500.0, 1.0), Band::default(), Band::default()];
        let own = [Equaliser { bands, level: 0.0 }];
        assert!((behind(&own, 50.0) + 2.0).abs() < 0.05, "{}", behind(&own, 50.0));
        assert!(behind(&own, 7900.0).abs() < 0.05);
        let louder = [Equaliser { bands, level: -6.0 }];
        assert!((behind(&louder, 7900.0) + 6.0).abs() < 0.05);
        assert!(behind(&[], 300.0).abs() < 0.05);
    }

    #[test]
    fn a_bus_goes_when_its_last_sound_is_over() {
        let bands = [band(1, 0.0, 50.0, 1.0), Band::default(), Band::default()];
        let mut bus = Bus::new(1, &[Equaliser { bands, level: 0.0 }], &numbers());
        bus.begins(480);
        bus.takes()[0][0] = 30_000.0;
        let mut mix = vec![Each::default(); 480];
        assert!(bus.gives(&mut mix, 2));
        bus.begins(480);
        assert!(bus.gives(&mut mix, 2), "the filter still swings");
        for _ in 0..100 {
            bus.begins(480);
        }
        let lasts = (0..1000).take_while(|_| {
            bus.begins(480);
            bus.gives(&mut mix, 2)
        });
        assert!(lasts.count() < 100);
    }

    #[test]
    fn a_send_is_never_louder_than_the_most() {
        let echo = |send, more| Echo {
            bus: 1,
            effects: vec![],
            is_of_bus: false,
            slot: 0,
            send,
            more,
            live: vec![],
        };
        let loud = |own: Echo| own.loud(0.5, &numbers(), &Values::new());
        assert!((loud(echo(-20.0, 0.0)) - 0.05).abs() < 1e-9);
        assert!((loud(echo(30.0, 0.0)) - 2.0).abs() < 1e-9);
        assert!((loud(echo(0.0, -20.0)) - 0.05).abs() < 1e-9);
    }
}
