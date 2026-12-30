//! Anno 1800: what colour the building has that one holds, by what may be done with it there.
//!
//! `0x140b33f90` (called for the object on the mouse) takes a state of 0 to 5 and leads it through a jump table to the
//! colour of that state; `0x141067530` keeps it as four bytes and raises bit 31 of the object, and with that the game
//! draws `GhostSolid` and `GhostLines` in the place of the model. State 4 takes the colour away: the building stands
//! there as it always is. Which state it is says `0x140b33f20` by the bits of the test (not read here).
//!
//! `beat = sin((ms % 750 / 750 - 0.5) * 2 pi)`, and with it
//! - 0: (1, 0.25, 0.25), forbidden;
//! - 1: `p = 0.75 - (beat + 1) * 0.5 * 0.5` for all three, a grey that beats;
//! - 2: (1, p, p), a red that beats;
//! - 3: `t = (beat + 1) * 0.5 * 0.2 + 0.4`: (1, t, t);
//! - 5: (0.8, 1, 0.8).
//!
//! All cover wholly (alpha 1). Every number is read at the instruction that takes it, found again by its bytes.
use crate::operands::{loads, place, written};
use crate::plans::{color_of, packed};
use crate::program::Program;

type Color = [f32; 4];

/// How the numbers of a colour go with the beat: `base + share * (beat + 1) / 2`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Beats {
    base: f64,
    share: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct InHand {
    /// Milliseconds, and how much of an angle that is.
    lasts: f64,
    round: f64,
    half: f64,
    forbidden: Color,
    allowed_there: Color,
    /// Of the states 1 and 2, and of 3.
    deep: Beats,
    light: Beats,
    /// The red of the states 2 and 3, and how much all of them cover.
    full: f64,
    covers: f64,
}

// xmm7 = 0.5; ms % 750
const HALF: (u64, &str) = (0x1_40B3_401B, "f30f103d????????0f57c0448bc0");
const BEAT: (u64, &str) = (0x1_40B3_4045, "f30f5e05????????f30f5cc7f30f5905????????e8");
const FORBIDDEN: (u64, &str) = (0x1_40B3_40E8, "0f2805????????bb02000000eb46f30f1005");
const THERE: (u64, &str) = (0x1_40B3_4130, "0f2805????????bb010000000f1145c0");
const DEEP: (u64, &str) = (0x1_40B3_40B9, "f30f1005????????f30f59f7c745c0????????f30f5cc6");
const GREY: (u64, &str) = (0x1_40B3_40F6, "f30f1005????????f30f59f7f30f5cc6f30f1145c0eb");
const LIGHT: (u64, &str) =
    (0x1_40B3_410D, "f30f5935????????c745c0????????f30f5835????????f30f1175c4");
const COVERS: (u64, &str) = (0x1_40B3_40DA, "c745cc????????bb02000000eb");

fn four(program: &Program, (address, code): (u64, &str)) -> Option<Color> {
    let (at, code) = program.located(address, code)?;
    let raw: [u8; 16] = program.exactly(place(at, &code, 7, 7)?)?;
    let own = [0, 4, 8, 12];
    Some(own.map(|at| f32::from_le_bytes([raw[at], raw[at + 1], raw[at + 2], raw[at + 3]])))
}

impl InHand {
    /// None: a number of it was NOT FOUND.
    pub(crate) fn read(program: &Program) -> Option<Self> {
        let [half] = loads(program, HALF.0, HALF.1, [8])?;
        let [lasts, round] = loads(program, BEAT.0, BEAT.1, [8, 20])?;
        let [deep] = loads(program, DEEP.0, DEEP.1, [8])?;
        let [grey] = loads(program, GREY.0, GREY.1, [8])?;
        let [share, base] = loads(program, LIGHT.0, LIGHT.1, [8, 23])?;
        let number = |own| f64::from(f32::from_le_bytes(own));
        let [full] = written(program, DEEP.0, DEEP.1, [15])?.map(number);
        let [covers] = written(program, COVERS.0, COVERS.1, [3])?.map(number);
        let (forbidden, allowed_there) = (four(program, FORBIDDEN)?, four(program, THERE)?);
        let found = Self {
            lasts,
            round,
            half,
            forbidden,
            allowed_there,
            deep: Beats { base: deep, share: -half },
            light: Beats { base, share },
            full,
            covers,
        };
        let is_color = |own: &f32| (0.0..=1.0).contains(own);
        let is_good = lasts > 0.0
            && deep == grey
            && found.forbidden.iter().chain(&found.allowed_there).all(is_color)
            && [full, covers, deep, base, share].iter().all(|own| (0.0..=1.0).contains(own));
        is_good.then_some(found)
    }

    /// The colour of that *state* so many *seconds* on the clock. None: that state has none, and
    /// the building is drawn as it always is.
    pub fn color(&self, state: u8, seconds: f64) -> Option<Color> {
        let gone = (seconds * 1000.0).floor().rem_euclid(self.lasts) / self.lasts;
        let beat = ((gone - self.half) * self.round).sin();
        let now = |own: Beats| own.base + own.share * (beat + 1.0) * self.half;
        let red = |own: f64| [self.full, own, own, self.covers].map(|own| own as f32);
        let own = match state {
            0 => self.forbidden,
            1 => {
                let own = now(self.deep);
                [own, own, own, self.covers].map(|own| own as f32)
            }
            2 => red(now(self.deep)),
            3 => red(now(self.light)),
            5 => self.allowed_there,
            _ => return None,
        };
        Some(color_of(packed(own)))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn shipped() -> InHand {
        InHand {
            lasts: 750.0,
            round: std::f64::consts::TAU,
            half: 0.5,
            forbidden: [1.0, 0.25, 0.25, 1.0],
            allowed_there: [0.8, 1.0, 0.8, 1.0],
            deep: Beats { base: 0.75, share: -0.5 },
            light: Beats { base: 0.4, share: 0.2 },
            full: 1.0,
            covers: 1.0,
        }
    }

    /// Whether these are the numbers of today's exe; false: there are none.
    pub(crate) fn same(own: Option<&InHand>) -> bool {
        let Some(own) = own else { return false };
        for step in 0..75 {
            for state in 0..=6 {
                let at = f64::from(step) / 100.0;
                let [one, two] = [own, &shipped()].map(|own| own.color(state, at));
                let far = one
                    .zip(two)
                    .map(|(one, two)| (0..4).any(|at| (one[at] - two[at]).abs() > 0.005));
                assert!(
                    one.is_some() == two.is_some() && far != Some(true),
                    "{state} {one:?} {two:?}"
                );
            }
        }
        true
    }

    #[test]
    fn the_colours_beat_between_their_ends() {
        let own = shipped();
        let near = |one: f32, two: f64| (f64::from(one) - two).abs() < 0.005;
        // A quarter of the time after the start the sine is at its lowest, at three quarters at its highest.
        let [low, high] =
            [0.1875, 0.5625].map(|at| [1, 2, 3].map(|own_| own.color(own_, at).unwrap()));
        assert!(near(low[0][0], 0.75) && near(high[0][0], 0.25));
        assert!(low[0][0] == low[0][1] && low[0][1] == low[0][2], "a grey, no yellow");
        assert!(low[1][0] == 1.0 && near(low[1][1], 0.75) && near(high[1][2], 0.25));
        assert!(near(low[2][1], 0.4) && near(high[2][1], 0.6));
        assert_eq!(own.color(0, 0.0), Some([1.0, 63.0 / 255.0, 63.0 / 255.0, 1.0]));
        assert_eq!([4, 6, 200].map(|state| own.color(state, 0.0)), [None; 3]);
    }
}
