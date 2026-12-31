//! A decoded sound, and the same as the output plays it.
use std::sync::Arc;

use crate::media::Sound;

/// Samples in a second of the output. The viewer's choice.
pub const RATE: u32 = 48_000;

/// Left and right.
pub type Frame = [i16; 2];

#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    pub rate: u32,
    pub frames: Arc<[Frame]>,
    /// It has one channel, which stands in both numbers of a frame.
    pub is_mono: bool,
}

impl Clip {
    /// One channel is heard on both sides; of more than two the first two are.
    pub fn of(own: &Sound) -> Self {
        let other = usize::from(own.channels > 1);
        let frames = own.samples.chunks_exact(own.channels).map(|all| [all[0], all[other]]);
        Self { rate: own.rate, frames: frames.collect(), is_mono: own.channels == 1 }
    }

    pub fn silence(seconds: f64) -> Self {
        let count = (seconds.max(0.0) * f64::from(RATE)).round() as usize;
        Self { rate: RATE, frames: vec![[0; 2]; count].into(), is_mono: true }
    }

    pub fn seconds(&self) -> f64 {
        self.frames.len() as f64 / f64::from(self.rate)
    }

    /// At the rate of the output, and so many *cents* higher and shorter, or lower and longer; what lies between two
    /// samples is on the line between them.
    pub fn pitched(&self, cents: f64) -> Arc<[Frame]> {
        let step = f64::from(self.rate) / f64::from(RATE) * 2_f64.powf(cents / 1200.0);
        let Some(last) = self.frames.len().checked_sub(1).filter(|_| step != 1.0) else {
            return self.frames.clone();
        };
        let count = ((self.frames.len() as f64 / step).round() as usize).max(1);
        let one = |number: usize| {
            let place = number as f64 * step;
            let before = place as usize;
            if before >= last {
                return self.frames[last];
            }
            let share = place - before as f64;
            let (from, to) = (self.frames[before], self.frames[before + 1]);
            [0, 1].map(|side| {
                let (from, to) = (f64::from(from[side]), f64::from(to[side]));
                (from + (to - from) * share) as i16
            })
        };
        (0..count).map(one).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_octave_higher_is_half_as_long() {
        let sound =
            Sound { channels: 1, rate: RATE, is_vorbis: false, samples: vec![0, 10, 20, 30] };
        let own = Clip::of(&sound);
        assert_eq!(own.pitched(0.0)[..], own.frames[..]);
        assert_eq!(own.pitched(1200.0)[..], [[0; 2], [20; 2]]);
        assert_eq!(own.pitched(-1200.0)[..4], [[0; 2], [5; 2], [10; 2], [15; 2]]);
        let slow = Clip { rate: RATE / 2, ..own };
        assert_eq!((slow.pitched(0.0).len(), Clip::silence(0.5).frames.len()), (8, 24_000));
    }
}
