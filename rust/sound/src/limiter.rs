//! Takes the loudest moments of a mix back before they would be cut off, which crackles. Both games send all that they play
//! through a plug-in of Audiokinetic on their output (`Mastering Suite`), whose settings are not decoded: this is the
//! viewer's own.
use crate::clip::RATE;

/// So many samples are looked at together, and what they may reach.
const PART: usize = 120;
const TOP: f64 = 0.98 * i16::MAX as f64;
/// Seconds after which most of it is back.
const BACK: f64 = 0.15;

pub struct Limiter {
    /// What the last part ended with; 1: as loud as it is.
    gain: f64,
}

impl Default for Limiter {
    fn default() -> Self {
        Self { gain: 1.0 }
    }
}

impl Limiter {
    pub fn holds<const N: usize>(&mut self, mix: &mut [[f64; N]]) {
        let peak =
            |own: &[[f64; N]]| own.iter().flatten().fold(0.0_f64, |most, own| most.max(own.abs()));
        let fits: Vec<f64> =
            mix.chunks(PART).map(|own| (TOP / peak(own).max(TOP)).min(1.0)).collect();
        if self.gain == 1.0 && fits.iter().all(|own| *own == 1.0) {
            return;
        }
        for (number, part) in mix.chunks_mut(PART).enumerate() {
            // It is there when the loud part begins. Only one that begins a block comes unseen.
            let from = self.gain.min(fits[number]);
            let next = fits.get(number + 1).copied().unwrap_or(1.0);
            let back = 1.0 - (1.0 - from) * (-(part.len() as f64) / f64::from(RATE) / BACK).exp();
            // So close to all of it that nobody hears the rest.
            let back = if back > 0.9999 { 1.0 } else { back };
            let to = back.min(fits[number]).min(next);
            let count = part.len() as f64;
            for (at, own) in part.iter_mut().enumerate() {
                let gain = from + (to - from) * at as f64 / count;
                *own = own.map(|own| own * gain);
            }
            self.gain = to;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(high: f64, count: usize) -> Vec<[f64; 2]> {
        (0..count).map(|at| [high * (at as f64 * 0.05).sin(), 0.5 * high]).collect()
    }

    #[test]
    fn what_fits_stays_as_it_is() {
        let mut own = tone(30_000.0, 2400);
        let before = own.clone();
        Limiter::default().holds(&mut own);
        assert_eq!(own, before);
    }

    #[test]
    fn what_is_too_loud_is_taken_back_and_comes_back() {
        let mut limiter = Limiter::default();
        let mut own = tone(20_000.0, 2400);
        own.extend(tone(100_000.0, 2400));
        own.extend(tone(20_000.0, 96_000));
        limiter.holds(&mut own);
        assert!(own.iter().flatten().all(|own| own.abs() <= f64::from(i16::MAX)));
        // Nothing changed long before it, and nothing long after it.
        assert_eq!(own[..2000], tone(20_000.0, 2400)[..2000]);
        assert_eq!(limiter.gain, 1.0);
        // No step from one sample to the next that the tone itself does not have.
        let steps = own.windows(2).map(|two| (two[1][1] - two[0][1]).abs());
        let most = steps.enumerate().filter(|own| own.0 != 2399 && own.0 != 4799);
        assert!(most.map(|own| own.1).fold(0.0, f64::max) < 400.0);
    }
}
