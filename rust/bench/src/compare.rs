//! How much two pictures differ.
use crate::Asked;
use crate::picture::Picture;

/// More than that anybody sees.
const SEEN: u8 = 12;
const STRONGER: u8 = 8;

#[derive(Debug, Default, PartialEq)]
pub struct Difference {
    /// Pixels, those that differ, and those that differ by more than `SEEN` in one of their colours.
    whole: usize,
    pub any: usize,
    rgb: usize,
    alpha: usize,
    alpha_max: u8,
    alpha_seen: usize,
    seen: usize,
    most: u8,
    /// Of all pixels, the sum of their three colours.
    mean: f64,
}

impl std::fmt::Display for Difference {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.any == 0 {
            return write!(to, "the same in all {} pixels", self.whole);
        }
        let Self { whole, any, rgb, seen, most, mean, alpha, alpha_max, alpha_seen } = self;
        if *alpha > 0 {
            write!(to, "{any} of {whole} pixels differ overall; ")?;
            write!(to, "alpha differs in {alpha}, {alpha_seen} by more than {SEEN}, ")?;
            write!(to, "at most {alpha_max} of 255; RGB: ")?;
            if *rgb == 0 {
                return write!(to, "unchanged");
            }
        }
        let share = 100.0 * self.rgb as f64 / self.whole as f64;
        write!(to, "{rgb} of {whole} pixels differ ({share:.2} %), {seen} by more than {SEEN}, ")?;
        write!(to, "at most {most} of 255, {mean:.3} a pixel")
    }
}

fn apart(a: &[u8; 3], b: &[u8; 3]) -> [u8; 3] {
    std::array::from_fn(|k| a[k].abs_diff(b[k]))
}

fn opacity_delta(a: &Picture, b: &Picture, at: usize) -> u8 {
    let opacity = |image: &Picture| image.alpha.as_ref().map_or(255, |plane| plane[at]);
    opacity(a).abs_diff(opacity(b))
}

/// None: they have not the same size.
pub fn difference(a: &Picture, b: &Picture) -> Option<Difference> {
    (a.size == b.size).then_some(())?;
    let mut own = Difference { whole: a.pixels.len(), ..Difference::default() };
    let mut sum = 0;
    for (at, (left, right)) in a.pixels.iter().zip(&b.pixels).enumerate() {
        let apart = apart(left, right);
        let most = apart.into_iter().max().unwrap_or_default();
        let alpha = opacity_delta(a, b, at);
        own.any += usize::from(most > 0 || alpha > 0);
        own.rgb += usize::from(most > 0);
        own.alpha += usize::from(alpha > 0);
        own.alpha_max = own.alpha_max.max(alpha);
        own.alpha_seen += usize::from(alpha > SEEN);
        own.seen += usize::from(most > SEEN);
        own.most = own.most.max(most);
        sum += apart.map(u64::from).iter().sum::<u64>();
    }
    own.mean = sum as f64 / own.whole.max(1) as f64;
    Some(own)
}

/// Both beside each other, and what differs, stronger.
fn shown(a: &Picture, b: &Picture, diff: &Difference) -> Picture {
    let pixels = a
        .pixels
        .iter()
        .zip(&b.pixels)
        .map(|(a, b)| apart(a, b).map(|own| own.saturating_mul(STRONGER)));
    let third = Picture { size: a.size, pixels: pixels.collect(), alpha: None };
    let panels = if diff.alpha > 0 { 4 } else { 3 };
    let mut own = Picture::even([panels * a.size[0], a.size[1]], [0; 3]);
    for (at, one) in [a, b, &third].into_iter().enumerate() {
        own.takes(one, [at * a.size[0], 0]);
    }
    if diff.alpha > 0 {
        let width = a.size[0];
        for (row, pixels) in own.pixels.chunks_exact_mut(own.size[0]).enumerate() {
            for (x, pixel) in pixels[3 * width..].iter_mut().enumerate() {
                *pixel = [opacity_delta(a, b, row * width + x).saturating_mul(STRONGER); 3];
            }
        }
    }
    own
}

pub fn run(asked: &Asked) -> Result<bool, String> {
    let (pairs, []) = asked.words.as_chunks::<2>() else {
        return Err("compare needs pairs of pictures".into());
    };
    if pairs.is_empty() {
        return Err("compare needs two pictures".into());
    }
    let out = asked.switch("--out");
    if out.is_some() && pairs.len() > 1 {
        return Err("--out is for one pair".into());
    }
    let mut is_same = true;
    for [a, b] in pairs {
        let [first, second] = [Picture::read(a)?, Picture::read(b)?];
        let Some(own) = difference(&first, &second) else {
            println!("{a} {b}: {:?} and {:?} pixels", first.size, second.size);
            is_same = false;
            continue;
        };
        println!("{a} {b}: {own}");
        is_same &= own.any == 0;
        if let Some(out) = out {
            shown(&first, &second, &own).write(out)?;
        }
    }
    Ok(is_same)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opacity_counts_without_double_counting_or_changing_rgb_results() {
        let a = Picture::even([2, 2], [12; 3]);
        let mut b = a.clone();
        b.alpha = Some(vec![255; 4]);
        assert_eq!(difference(&a, &b).unwrap().any, 0);
        b.alpha = Some(vec![255, 254, 0, 255]);
        let only = difference(&a, &b).unwrap();
        assert_eq!(
            (only.any, only.rgb, only.alpha, only.alpha_seen, only.alpha_max),
            (2, 0, 2, 1, 255)
        );
        assert!(only.to_string().contains("RGB: unchanged"));
        let panels = shown(&a, &b, &only);
        assert_eq!(panels.size, [8, 2]);
        assert_eq!((panels.pixels[7], panels.pixels[14]), ([8; 3], [255; 3]));
        b.pixels[0][0] += 4;
        b.pixels[1][1] += 8;
        let both = difference(&a, &b).unwrap();
        assert_eq!((both.any, both.rgb, both.alpha, both.mean), (3, 2, 2, 3.0));
    }

    #[test]
    fn what_differs_is_counted() {
        let a = Picture::even([2, 2], [10, 20, 30]);
        let mut b = a.clone();
        assert_eq!(difference(&a, &b).unwrap().to_string(), "the same in all 4 pixels");
        b.pixels[1] = [11, 20, 30];
        b.pixels[2] = [10, 60, 29];
        let own = difference(&a, &b).unwrap();
        let expected = Difference {
            whole: 4,
            any: 2,
            rgb: 2,
            seen: 1,
            most: 40,
            mean: 10.5,
            ..Difference::default()
        };
        assert_eq!(own, expected);
        assert_eq!(shown(&a, &b, &own).pixels[5], [8, 0, 0]);
        assert_eq!(difference(&a, &Picture::even([4, 1], [0; 3])), None);
    }
}
