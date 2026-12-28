//! From the frequencies of a block back to its samples: the inverse MDCT and the window.
use std::f64::consts::{FRAC_PI_2, PI};

type Complex = (f64, f64);

fn times(one: Complex, other: Complex) -> Complex {
    (one.0 * other.0 - one.1 * other.1, one.0 * other.1 + one.1 * other.0)
}

/// e to the power of -i * angle.
fn turned(angle: f64) -> Complex {
    (angle.cos(), -angle.sin())
}

/// The tables for blocks of one size, a power of two.
pub struct Transform {
    size: usize,
    before: Vec<Complex>,
    after: Vec<Complex>,
    reversed: Vec<usize>,
    /// One for each step of the FFT.
    turns: Vec<Vec<Complex>>,
}

impl Transform {
    pub fn new(size: usize) -> Self {
        let half = size / 2;
        let count = size / 4;
        let bits = count.trailing_zeros();
        let angle = |own: f64| turned(PI * own / half as f64);
        let step = |step: u32| {
            let length = 2_usize << step;
            (0..length / 2).map(|own| turned(2.0 * PI * own as f64 / length as f64)).collect()
        };
        Self {
            size,
            before: (0..count).map(|own| angle(own as f64)).collect(),
            after: (0..count).map(|own| angle(own as f64 + 0.25)).collect(),
            reversed: (0..count)
                .map(|own| if bits == 0 { 0 } else { own.reverse_bits() >> (usize::BITS - bits) })
                .collect(),
            turns: (0..bits).map(step).collect(),
        }
    }

    /// sum over k of x[k] cos(2 pi / N (n + 1/2 + N/4)(k + 1/2)), as `mdct_backward` of libvorbis: by an FFT of N/4.
    pub fn samples(&self, frequencies: &[f64]) -> Vec<f64> {
        let half = self.size / 2;
        let count = self.size / 4;
        let mut data: Vec<Complex> = self
            .reversed
            .iter()
            .map(|&own| {
                times((frequencies[2 * own], frequencies[half - 1 - 2 * own]), self.before[own])
            })
            .collect();
        for turns in &self.turns {
            for block in data.chunks_exact_mut(2 * turns.len()) {
                let (low, high) = block.split_at_mut(turns.len());
                for ((one, other), turn) in low.iter_mut().zip(high).zip(turns) {
                    let turned = times(*other, *turn);
                    *other = (one.0 - turned.0, one.1 - turned.1);
                    *one = (one.0 + turned.0, one.1 + turned.1);
                }
            }
        }
        let mut folded = vec![0.0; half];
        for (at, (own, after)) in data.iter().zip(&self.after).enumerate() {
            let own = times(*own, *after);
            folded[2 * at] = own.0;
            folded[half - 1 - 2 * at] = -own.1;
        }
        let mut all = Vec::with_capacity(self.size);
        all.extend_from_slice(&folded[count..]);
        all.extend(folded.iter().rev().map(|own| -own));
        all.extend(folded[..count].iter().map(|own| -own));
        all
    }
}

/// How a block of that size fades in and out. *short*: the size of the short blocks; *sides*: whether the block before
/// and the one after it are long.
pub fn window(size: usize, short: usize, sides: [bool; 2]) -> Vec<f64> {
    let side = |is_long: bool| {
        // Where the fade begins, and how long it is.
        if size == short || is_long { (0, size / 2) } else { ((size - short) / 4, short / 2) }
    };
    let fade = |at: usize, (start, length): (usize, usize)| {
        if at < start {
            return 0.0;
        }
        if at >= start + length {
            return 1.0;
        }
        let own = ((at - start) as f64 + 0.5) / length as f64;
        let own = (own * FRAC_PI_2).sin();
        (FRAC_PI_2 * own * own).sin()
    };
    let (left, right) = (side(sides[0]), side(sides[1]));
    (0..size)
        .map(|at| if at < size / 2 { fade(at, left) } else { fade(size - 1 - at, right) })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_transform_is_its_sum() {
        const SIZE: usize = 32;
        let own: Vec<f64> = (0..SIZE / 2).map(|own| ((own * 7 + 3) % 11) as f64 - 5.0).collect();
        for (at, found) in Transform::new(SIZE).samples(&own).into_iter().enumerate() {
            let angle = |k: usize| {
                2.0 * PI / SIZE as f64
                    * (at as f64 + 0.5 + SIZE as f64 / 4.0)
                    * (k as f64 + 0.5)
            };
            let sum: f64 = own.iter().enumerate().map(|(k, value)| value * angle(k).cos()).sum();
            assert!((sum - found).abs() < 1e-9, "{at}: {sum} {found}");
        }
    }

    #[test]
    fn two_windows_add_up() {
        let (one, other) = (window(64, 16, [true, false]), window(64, 16, [true, true]));
        assert_eq!((one[32], one[35], one[63]), (1.0, 1.0, 0.0));
        for at in 0..32 {
            let sum = other[at].powi(2) + other[at + 32].powi(2);
            assert!((sum - 1.0).abs() < 1e-12);
        }
    }
}
