//! Where the bits are that break off a building: the moving part of app/debris.py.
use crate::home::{LASTS, left, soft};
use crate::shape::{Pose, STILL, Way, minus, plus, shorter};

const GOES: f64 = 0.25; // of the time that a bit lies there it needs to vanish
const TREMBLES: f64 = 0.12; // of its size: how far it does before it flies into its joint
const HOME: f64 = 0.85; // of its way back: from there on it goes into its wall

/// A bit as Python tells it, see debris.Chip and Feel; *long* and *middle* are of its model.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Bit {
    pub place: Way,
    pub push: Way,
    pub axis: Way,
    pub spin: f64,
    pub size: f64,
    pub starts: f64,
    pub falls: f64,
    pub rests: f64,
    pub pull: f64,
    pub bounce: f64,
    pub late: f64,
    pub stays: f64, // 1: until its building is home again
    pub back: f64,  // 1: it comes from the ground and is in its wall at *starts*
    pub long: f64,
    pub middle: Way,
}

impl Bit {
    /// Its matrix, column by column, at *clock*, in a building of that *diagonal*, after the
    /// share *gone* of the way home.
    pub fn stands(&self, clock: f64, diagonal: f64, gone: f64) -> [f64; 16] {
        let back = self.back != 0.0;
        let since = if back { self.starts - clock } else { clock - self.starts }.max(0.0);
        let pull = self.pull * diagonal;
        let (air, rest) = (since.min(self.falls), (since - self.falls).max(0.0));
        let jump = self.bounce * (pull * self.falls - self.push[1]).max(0.0); // one small one
        let hop = (jump * rest - 0.5 * pull * rest * rest).max(0.0);
        let along = air + self.bounce * rest.min(2.0 * jump / pull);
        let mut place = [
            self.place[0] + self.push[0] * along,
            self.place[1] + self.push[1] * air - 0.5 * pull * air * air + hop,
            self.place[2] + self.push[2] * along,
        ];
        let mut there = ((self.rests - rest) / (GOES * self.rests)).clamp(0.0, 1.0);
        let mut turn = self.spin * along;
        if self.stays != 0.0 {
            let home = soft((gone - (1.0 - LASTS) * self.late) / LASTS);
            let lies = Pose { way: minus(place, self.place), angle: 0.0, faded: 0.0, spin: None };
            place = plus(self.place, left(&lies, home).way);
            turn = shorter(turn) * (1.0 - home);
            there = 1.0 - soft((home - HOME) / (1.0 - HOME));
        }
        if back {
            there *= (since / (GOES * self.falls)).min(1.0); // it is swallowed by its joint
            let shakes = TREMBLES * self.size * rest / self.rests;
            for (axis, at) in place.iter_mut().enumerate() {
                *at += shakes * (clock * (47.0 + 9.0 * axis as f64) + self.spin * 31.0).sin();
            }
        } else if clock < self.starts {
            there = 0.0;
        }
        self.matrix(place, turn, there * self.size / self.long)
    }

    fn matrix(&self, place: Way, turn: f64, scale: f64) -> [f64; 16] {
        let ((sin, cos), [x, y, z]) = (turn.sin_cos(), self.axis);
        let less = 1.0 - cos;
        let columns = [
            [cos + x * x * less, x * y * less + z * sin, x * z * less - y * sin],
            [x * y * less - z * sin, cos + y * y * less, y * z * less + x * sin],
            [x * z * less + y * sin, y * z * less - x * sin, cos + z * z * less],
        ]
        .map(|column| column.map(|value| scale * value));
        let mut middle = STILL;
        for (column, own) in columns.iter().zip(self.middle) {
            middle = plus(middle, column.map(|value| value * own));
        }
        let ([a, b, c], shift) = (columns, minus(place, middle));
        let mut found = [0.0; 16];
        for (four, own) in found.as_chunks_mut::<4>().0.iter_mut().zip([a, b, c, shift]) {
            four[..3].copy_from_slice(&own);
        }
        found[15] = 1.0;
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bit_flies_lies_there_and_vanishes() {
        let bit = Bit {
            place: [0.0, 5.0, 0.0],
            axis: [0.0, 1.0, 0.0],
            size: 1.0,
            starts: 1.0,
            falls: 1.0,
            rests: 1.0,
            pull: 1.0,
            long: 2.0,
            ..Bit::default()
        };
        assert_eq!(bit.stands(0.5, 10.0, 0.0)[0], 0.0);
        let lies = bit.stands(2.0, 10.0, 0.0);
        assert!((lies[13] - 0.0).abs() < 1e-12 && lies[0] == 0.5);
        assert_eq!(bit.stands(3.0, 10.0, 0.0)[0], 0.0);
    }
}
