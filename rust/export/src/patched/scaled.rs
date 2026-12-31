//! Pictures in another size, with the same numbers as Pillow, which made them for the Python program.
use std::f64::consts::PI;

use anno_render::unpacked::Pixels;

type Pixel = [u8; 4];

/// How the colours of several pixels become one.
#[derive(Clone, Copy)]
pub enum Curve {
    Cubic,
    Lanczos,
}

impl Curve {
    /// So many pixels on each side count.
    fn reach(self) -> f64 {
        match self {
            Self::Cubic => 2.0,
            Self::Lanczos => 3.0,
        }
    }

    fn at(self, x: f64) -> f64 {
        const BEND: f64 = -0.5;
        let sinc = |x: f64| if x == 0.0 { 1.0 } else { (x * PI).sin() / (x * PI) };
        match (self, x.abs()) {
            (Self::Cubic, x) if x < 1.0 => ((BEND + 2.0) * x - (BEND + 3.0)) * x * x + 1.0,
            (Self::Cubic, x) if x < 2.0 => (((x - 5.0) * x + 8.0) * x - 4.0) * BEND,
            (Self::Lanczos, x) if x < 3.0 => sinc(x) * sinc(x / 3.0),
            _ => 0.0,
        }
    }
}

/// The shares are whole numbers with so many bits behind the point.
const BITS: u32 = 22;

/// For each pixel of the new side the first one of the old side that counts, and their shares.
fn shares(old: usize, long: f32, new: usize, curve: Curve) -> Vec<(usize, Vec<i64>)> {
    let step = f64::from(long) / new as f64;
    let wide = step.max(1.0);
    let reach = curve.reach() * wide;
    let one = |at: usize| {
        let center = (at as f64 + 0.5) * step;
        let first = (center - reach + 0.5).max(0.0) as usize;
        let last = ((center + reach + 0.5) as usize).min(old);
        let own: Vec<f64> =
            (first..last).map(|at| curve.at((at as f64 - center + 0.5) * (1.0 / wide))).collect();
        let sum: f64 = own.iter().sum();
        let whole = |own: f64| {
            let own = own / sum * f64::from(1 << BITS);
            (if own < 0.0 { own - 0.5 } else { own + 0.5 }) as i64
        };
        (first, own.into_iter().map(|own| if sum == 0.0 { 0 } else { whole(own) }).collect())
    };
    (0..new).map(one).collect()
}

fn mixed(shares: &[i64], pixel: impl Fn(usize) -> Pixel) -> Pixel {
    let mut sums = [1_i64 << (BITS - 1); 4];
    for (at, share) in shares.iter().enumerate() {
        let own = pixel(at);
        (0..4).for_each(|part| sums[part] += i64::from(own[part]) * share);
    }
    sums.map(|sum| (sum >> BITS).clamp(0, 255) as u8)
}

/// Each *across* x *down* pixels become their mean.
fn blocks(own: &Pixels, [across, down]: [usize; 2]) -> Pixels {
    let (wide, high) = (own.across.div_ceil(across), own.down.div_ceil(down));
    let mean = |at: usize| {
        let (left, top) = (at % wide * across, at / wide * down);
        let (right, bottom) = ((left + across).min(own.across), (top + down).min(own.down));
        let count = ((right - left) * (bottom - top)) as u32;
        let mut sums = [count / 2; 4];
        for row in top..bottom {
            for pixel in &own.own[row * own.across..][left..right] {
                (0..4).for_each(|part| sums[part] += u32::from(pixel[part]));
            }
        }
        let share = (1 << 24) / count;
        sums.map(|sum| ((u64::from(sum) * u64::from(share)) >> 24) as u8)
    };
    Pixels { across: wide, down: high, own: (0..wide * high).map(mean).collect() }
}

/// The picture with *across* x *down* pixels. *gap*: blocks of pixels are put together first, as long as that many
/// times the new size is left.
pub fn resized(own: &Pixels, [across, down]: [usize; 2], curve: Curve, gap: Option<f64>) -> Pixels {
    if [own.across, own.down] == [across, down] {
        return Pixels { across, down, own: own.own.clone() };
    }
    // What is clear has no colour of its own.
    let times = |own: u8, alpha: u8| {
        let own = u32::from(own) * u32::from(alpha) + 128;
        (((own >> 8) + own) >> 8) as u8
    };
    let full = |&[red, green, blue, alpha]: &Pixel| {
        [times(red, alpha), times(green, alpha), times(blue, alpha), alpha]
    };
    let mut now =
        Pixels { across: own.across, down: own.down, own: own.own.iter().map(full).collect() };
    let mut long = [now.across as f32, now.down as f32];
    if let Some(gap) = gap {
        let factor = |old: usize, new: usize| ((old as f64 / new as f64 / gap) as usize).max(1);
        let factors = [factor(own.across, across), factor(own.down, down)];
        if factors != [1, 1] {
            now = blocks(&now, factors);
            let part = |old: usize, factor: usize| (old as f64 / factor as f64) as f32;
            long = [part(own.across, factors[0]), part(own.down, factors[1])];
        }
    }
    if now.across != across || long[0] != now.across as f32 {
        let shares = shares(now.across, long[0], across, curve);
        let row = |row: &[Pixel]| -> Vec<Pixel> {
            shares.iter().map(|(first, shares)| mixed(shares, |at| row[first + at])).collect()
        };
        let own = now.own.chunks_exact(now.across).flat_map(row).collect();
        now = Pixels { across, down: now.down, own };
    }
    if now.down != down || long[1] != now.down as f32 {
        let shares = shares(now.down, long[1], down, curve);
        let one = |at: usize| {
            let (first, shares) = &shares[at / across];
            mixed(shares, |own| now.own[(first + own) * across + at % across])
        };
        now = Pixels { across, down, own: (0..across * down).map(one).collect() };
    }
    for pixel in &mut now.own {
        let alpha = pixel[3];
        if alpha != 0 && alpha != 255 {
            let back = |own: u8| (255 * u32::from(own) / u32::from(alpha)).min(255) as u8;
            *pixel = [back(pixel[0]), back(pixel[1]), back(pixel[2]), alpha];
        }
    }
    now
}

/// The size of a picture that fits into *most* x *most* and keeps its shape.
fn fitting([across, down]: [usize; 2], most: usize) -> [usize; 2] {
    if most >= across && most >= down {
        return [across, down];
    }
    let shape = across as f64 / down as f64;
    let side = most as f64;
    // Of the two whole numbers beside it the one with the better shape, the smaller one first.
    let whole = |own: f64, off: &dyn Fn(f64) -> f64| {
        let (less, more) = (own.floor(), own.ceil());
        (if off(more) < off(less) { more } else { less }).max(1.0) as usize
    };
    if 1.0 >= shape {
        [whole(side * shape, &|own| (shape - own / side).abs()), most]
    } else {
        let off = |own: f64| if own == 0.0 { 0.0 } else { (shape - side / own).abs() };
        [most, whole(side / shape, &off)]
    }
}

/// A small copy with at most *most* pixels a side.
pub fn small(own: &Pixels, most: usize) -> Pixels {
    resized(own, fitting([own.across, own.down], most), Curve::Cubic, Some(2.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_picture_stays_plain() {
        assert_eq!([fitting([768, 576], 480), fitting([100, 3000], 480)], [[480, 360], [16, 480]]);
        let own = Pixels { across: 9, down: 7, own: vec![[10, 200, 30, 255]; 63] };
        for (size, curve, gap) in [
            ([4, 3], Curve::Cubic, None),
            ([12, 9], Curve::Lanczos, None),
            ([2, 2], Curve::Cubic, Some(2.0)),
        ] {
            let now = resized(&own, size, curve, gap);
            assert_eq!([now.across, now.down], size);
            assert!(now.own.iter().all(|own| *own == [10, 200, 30, 255]), "{size:?}");
        }
    }
}
