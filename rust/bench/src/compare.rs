//! How much two pictures differ.
use crate::Asked;
use crate::picture::Picture;

/// More than that anybody sees.
const SEEN: u8 = 12;
const STRONGER: u8 = 8;

#[derive(Debug, PartialEq)]
pub struct Difference {
    /// Pixels, those that differ, and those that differ by more than `SEEN` in one of their colours.
    whole: usize,
    pub any: usize,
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
        let share = 100.0 * self.any as f64 / self.whole as f64;
        let Self { whole, any, seen, most, mean } = self;
        write!(to, "{any} of {whole} pixels differ ({share:.2} %), {seen} by more than {SEEN}, ")?;
        write!(to, "at most {most} of 255, {mean:.3} a pixel")
    }
}

fn apart(a: &[u8; 3], b: &[u8; 3]) -> [u8; 3] {
    std::array::from_fn(|k| a[k].abs_diff(b[k]))
}

/// None: they have not the same size.
pub fn difference(a: &Picture, b: &Picture) -> Option<Difference> {
    (a.size == b.size).then_some(())?;
    let mut own = Difference { whole: a.pixels.len(), any: 0, seen: 0, most: 0, mean: 0.0 };
    let mut sum = 0;
    for (a, b) in a.pixels.iter().zip(&b.pixels) {
        let apart = apart(a, b);
        let most = apart.into_iter().max().unwrap_or_default();
        own.any += usize::from(most > 0);
        own.seen += usize::from(most > SEEN);
        own.most = own.most.max(most);
        sum += apart.map(u64::from).iter().sum::<u64>();
    }
    own.mean = sum as f64 / own.whole.max(1) as f64;
    Some(own)
}

/// Both beside each other, and what differs, stronger.
fn shown(a: &Picture, b: &Picture) -> Picture {
    let pixels = a
        .pixels
        .iter()
        .zip(&b.pixels)
        .map(|(a, b)| apart(a, b).map(|own| own.saturating_mul(STRONGER)));
    let third = Picture { size: a.size, pixels: pixels.collect() };
    let mut own = Picture::even([3 * a.size[0], a.size[1]], [0; 3]);
    for (at, one) in [a, b, &third].into_iter().enumerate() {
        own.takes(one, [at * a.size[0], 0]);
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
            shown(&first, &second).write(out)?;
        }
    }
    Ok(is_same)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_differs_is_counted() {
        let a = Picture::even([2, 2], [10, 20, 30]);
        let mut b = a.clone();
        assert_eq!(difference(&a, &b).unwrap().to_string(), "the same in all 4 pixels");
        b.pixels[1] = [11, 20, 30];
        b.pixels[2] = [10, 60, 29];
        let own = difference(&a, &b).unwrap();
        assert_eq!(own, Difference { whole: 4, any: 2, seen: 1, most: 40, mean: 10.5 });
        assert_eq!(shown(&a, &b).pixels[5], [8, 0, 0]);
        assert_eq!(difference(&a, &Picture::even([4, 1], [0; 3])), None);
    }
}
