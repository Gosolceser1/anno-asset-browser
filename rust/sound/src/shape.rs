//! How a sound is made, told in numbers and drawn as a picture: for the tests that list sounds to choose from and for
//! `--check <file> --sounds`, where nobody hears them.
use std::f64::consts::{SQRT_2, TAU};

use crate::clip::Clip;

/// Seconds between two columns of a drawing, its rows, its lowest tone and how many of them make an octave.
const COLUMN: f64 = 0.02;
pub const ROWS: usize = 96;
const LOWEST: f64 = 25.0;
const EACH: f64 = 10.5;
/// The decibels below full that are black.
const BLACK: f64 = -84.0;

/// Both channels in one.
fn mixed(own: &Clip) -> Vec<f64> {
    own.frames.iter().map(|own| 0.5 * (f64::from(own[0]) + f64::from(own[1]))).collect()
}

/// What is left of *all* below that many hertz: two filters of second order, one behind the other.
fn below(all: &[f64], hertz: f64, rate: f64) -> Vec<f64> {
    let turn = TAU * hertz / rate;
    let (cos, wide) = (turn.cos(), turn.sin() / SQRT_2);
    let into = 0.5 * (1.0 - cos) / (1.0 + wide);
    let (one, two) = (-2.0 * cos / (1.0 + wide), (1.0 - wide) / (1.0 + wide));
    (0..2).fold(all.to_vec(), |all, _| {
        let (mut before, mut after) = ([0.0; 2], [0.0; 2]);
        let step = |now: f64| {
            let own = into * (now + 2.0 * before[0] + before[1]) - one * after[0] - two * after[1];
            (before, after) = ([now, before[0]], [own, after[0]]);
            own
        };
        all.into_iter().map(step).collect()
    })
}

fn power(all: &[f64]) -> f64 {
    all.iter().map(|own| own * own).sum::<f64>().max(1e-9)
}

/// Decibels below full of so many samples with that power together.
fn decibels(power: f64, count: usize) -> f64 {
    10.0 * (power / count.max(1) as f64 / f64::from(i16::MAX).powi(2)).log10()
}

/// How loud each part of it is that lasts so many seconds.
pub fn louds(own: &Clip, seconds: f64) -> Vec<f64> {
    let each = ((seconds * f64::from(own.rate)) as usize).max(1);
    mixed(own).chunks(each).map(|own| decibels(power(own), each)).collect()
}

/// The shares of its power below 120, 500 and 2,000 hertz; at which second it is loudest, and from which one on it stays 20
/// decibels below that; how loud its loudest twentieth of a second is.
pub fn shape(own: &Clip) -> [f64; 6] {
    let (rate, all) = (f64::from(own.rate), mixed(own));
    let whole = power(&all);
    let [low, middle, high] =
        [120.0, 500.0, 2000.0].map(|own| power(&below(&all, own, rate)) / whole);
    let blocks = louds(own, 0.05);
    let most = blocks.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let first = blocks.iter().position(|own| *own == most).unwrap_or(0);
    let last = blocks.iter().rposition(|own| *own > most - 20.0).unwrap_or(0);
    [low, middle, high, 0.05 * first as f64, 0.05 * (last + 1) as f64, most]
}

/// How strong each tone is over the time, at most for so many *seconds*, as a grey picture: its width, and its rows from the
/// highest tone down. *volume*: decibels on top.
pub fn drawn(own: &Clip, volume: f64, seconds: f64) -> (usize, Vec<u8>) {
    let (rate, all) = (f64::from(own.rate), mixed(own));
    let count = ((all.len() as f64 / rate).min(seconds) / COLUMN).ceil() as usize;
    let mut found = Vec::with_capacity(count * ROWS);
    for row in (0..ROWS).rev() {
        let hertz = LOWEST * 2f64.powf(row as f64 / EACH);
        // Six rounds of the tone, but not less than a column and not more than a fifth of a second.
        let long = ((6.0 / hertz).clamp(COLUMN, 0.2) * rate) as usize;
        let wave: Vec<[f64; 2]> = (0..long)
            .map(|at| {
                let soft = 0.5 - 0.5 * (TAU * at as f64 / long as f64).cos();
                let (sine, cosine) = (TAU * hertz * at as f64 / rate).sin_cos();
                [soft * cosine, soft * sine]
            })
            .collect();
        for column in 0..count {
            let middle = ((column as f64 + 0.5) * COLUMN * rate) as usize;
            let from = middle.saturating_sub(long / 2).min(all.len());
            let sum = all[from..].iter().zip(&wave).fold([0.0; 2], |sum, (own, wave)| {
                [sum[0] + own * wave[0], sum[1] + own * wave[1]]
            });
            let strong = 4.0 * sum[0].hypot(sum[1]) / long as f64 / f64::from(i16::MAX);
            let decibels = 20.0 * strong.max(1e-9).log10() + volume;
            found.push((255.0 * (1.0 - decibels / BLACK)).clamp(0.0, 255.0) as u8);
        }
    }
    (count, found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clip::RATE;

    #[test]
    fn a_deep_tone_is_deep() {
        let tone = |at: usize| (12_000.0 * (TAU * 60.0 * at as f64 / f64::from(RATE)).sin()) as i16;
        let frames: Vec<_> = (0..RATE as usize).map(|at| [tone(at); 2]).collect();
        let own = Clip { rate: RATE, frames: frames.into(), is_mono: false };
        let [low, middle, .., loud] = shape(&own);
        assert!(low > 0.85 && middle > 0.99, "{low} {middle}"); // its filter is a soft one
        // 12,000 of 32,767, and a sine has half the power of what is as high all the time.
        assert!((loud - (20.0 * (12_000.0_f64 / 32_767.0).log10() - 3.01)).abs() < 0.1, "{loud}");
        let (wide, all) = drawn(&own, 0.0, 0.5);
        assert_eq!((wide, all.len()), (25, 25 * ROWS));
        let row = |own: usize| all[own * wide + wide / 2];
        let loudest = (0..ROWS).max_by_key(|&own| row(own)).unwrap();
        let hertz = LOWEST * 2f64.powf((ROWS - 1 - loudest) as f64 / EACH);
        assert!((50.0..72.0).contains(&hertz), "{hertz}");
    }
}
