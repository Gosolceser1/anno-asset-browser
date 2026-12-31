//! One picture of the video: read, brought to the size of the video, and in the colours of H.264.
use std::path::Path;

use anno_files::png_read;

/// Red, green and blue, from the top on.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub size: [usize; 2],
    pub pixels: Vec<[u8; 3]>,
}

/// For each of *wide* new pixels those of *from* old ones that it covers, with their shares, which make 1. One that covers
/// less than a pixel lies between two.
fn covers(from: usize, wide: usize) -> Vec<Vec<(usize, f32)>> {
    let step = from as f64 / wide as f64;
    let reach = step.max(1.0) / 2.0;
    let one = |at: usize| {
        let middle = (at as f64 + 0.5) * step;
        let [low, high] = [middle - reach, middle + reach].map(|own| own.clamp(0.0, from as f64));
        let last = (high.ceil() as usize).min(from);
        let share = |own: usize| (high.min(own as f64 + 1.0) - low.max(own as f64)).max(0.0);
        let whole = high - low;
        (low as usize..last).map(|own| (own, (share(own) / whole) as f32)).collect()
    };
    (0..wide).map(one).collect()
}

fn mixed(all: impl Iterator<Item = ([f32; 3], f32)>) -> [f32; 3] {
    all.fold([0.0; 3], |sum, (own, share)| [0, 1, 2].map(|at| sum[at] + own[at] * share))
}

impl Frame {
    pub fn read(path: &Path) -> Result<Self, String> {
        let file = std::fs::read(path).map_err(|why| format!("{}: {why}", path.display()))?;
        let own =
            if file.starts_with(b"\x89PNG") { Self::of_png(&file) } else { Self::of_tga(&file) };
        own.ok_or_else(|| {
            format!("{}: no PNG and no TGA without compression, or damaged", path.display())
        })
    }

    fn of_png(file: &[u8]) -> Option<Self> {
        let own = png_read::read(file)?;
        // One channel, or one and its alpha, is grey.
        let color =
            |one: &[u8]| if own.channels < 3 { [one[0]; 3] } else { [one[0], one[1], one[2]] };
        let pixels = own.pixels.chunks_exact(own.channels).map(color).collect();
        Some(Self { size: own.size, pixels })
    }

    fn of_tga(file: &[u8]) -> Option<Self> {
        const COLORS: u8 = 2;
        const FROM_THE_TOP: u8 = 0x20;
        let head: &[u8; 18] = file.first_chunk()?;
        let size = [12, 14].map(|at| usize::from(u16::from_le_bytes([head[at], head[at + 1]])));
        let each = usize::from(head[16] / 8);
        if head[2] != COLORS || !(3..=4).contains(&each) || size.contains(&0) {
            return None;
        }
        let first = head.len() + usize::from(head[0]);
        let mut rows: Vec<&[u8]> = file
            .get(first..first + size[0] * size[1] * each)?
            .chunks_exact(size[0] * each)
            .collect();
        if head[17] & FROM_THE_TOP == 0 {
            rows.reverse();
        }
        let pixels = rows.into_iter().flat_map(|own| own.chunks_exact(each));
        Some(Self { size, pixels: pixels.map(|own| [own[2], own[1], own[0]]).collect() })
    }

    /// In the middle of a black one of that *size*, as large as it fits.
    pub fn fitted(self, size: [usize; 2]) -> Self {
        let [across, down] = self.size;
        if self.size == size || self.pixels.is_empty() {
            return self;
        }
        let scale = (size[0] as f64 / across as f64).min(size[1] as f64 / down as f64);
        let fits = |own: usize, most: usize| ((own as f64 * scale).round() as usize).clamp(1, most);
        let [wide, high] = [fits(across, size[0]), fits(down, size[1])];
        let columns = covers(across, wide);
        let narrowed = |row: &[[u8; 3]]| -> Vec<[f32; 3]> {
            let one = |own: &Vec<(usize, f32)>| {
                mixed(own.iter().map(|&(at, share)| (row[at].map(f32::from), share)))
            };
            columns.iter().map(one).collect()
        };
        let rows: Vec<_> = self.pixels.chunks_exact(across).map(narrowed).collect();
        let mut pixels = vec![[0; 3]; size[0] * size[1]];
        let [left, top] = [(size[0] - wide) / 2, (size[1] - high) / 2];
        for (at, own) in covers(down, high).iter().enumerate() {
            let row = &mut pixels[(top + at) * size[0] + left..][..wide];
            for (column, to) in row.iter_mut().enumerate() {
                let sum = mixed(own.iter().map(|&(at, share)| (rows[at][column], share)));
                *to = sum.map(|own| own.round() as u8);
            }
        }
        Self { size, pixels }
    }

    /// NV12: how bright each pixel is, then the colour of each four, blue and red. By BT.709, 16 to 235 and 16 to 240; the
    /// video says so of itself. Both sides are even.
    pub fn nv12(&self) -> Vec<u8> {
        const SHARES: [f32; 3] = [0.2126, 0.7152, 0.0722];
        let bright = |own: [f32; 3]| (0..3).map(|at| own[at] * SHARES[at]).sum::<f32>() / 255.0;
        let [across, down] = self.size;
        let own = |own: &[u8; 3]| (16.0 + 219.0 * bright(own.map(f32::from))).round() as u8;
        let mut all: Vec<u8> = self.pixels.iter().map(own).collect();
        all.reserve(across * down / 2);
        for two in self.pixels.chunks_exact(2 * across) {
            let (upper, lower) = two.split_at(across);
            for (upper, lower) in upper.as_chunks::<2>().0.iter().zip(lower.as_chunks::<2>().0) {
                let four = upper.iter().chain(lower).map(|own| (own.map(f32::from), 0.25));
                let mean = mixed(four);
                let light = bright(mean);
                let color = |at: usize| {
                    let far = (mean[at] / 255.0 - light) / (2.0 * (1.0 - SHARES[at]));
                    (128.0 + 224.0 * far).round() as u8
                };
                all.extend([color(2), color(0)]);
            }
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn even(size: [usize; 2], color: [u8; 3]) -> Frame {
        Frame { size, pixels: vec![color; size[0] * size[1]] }
    }

    #[test]
    fn colors_are_those_of_bt_709() {
        // White, black and the three colours at 100 %, as the tables of the standard have them.
        let of = |color| {
            let own = even([2, 2], color).nv12();
            [own[0], own[4], own[5]]
        };
        assert_eq!(of([255; 3]), [235, 128, 128]);
        assert_eq!(of([0; 3]), [16, 128, 128]);
        assert_eq!(of([255, 0, 0]), [63, 102, 240]);
        assert_eq!(of([0, 255, 0]), [173, 42, 26]);
        assert_eq!(of([0, 0, 255]), [32, 240, 118]);
    }

    #[test]
    fn a_picture_of_another_shape_gets_bars() {
        let own = even([4, 4], [200, 100, 50]).fitted([16, 8]);
        let row: Vec<_> = own.pixels[3 * 16..4 * 16].iter().map(|own| own[0]).collect();
        assert_eq!(row, [0, 0, 0, 0, 200, 200, 200, 200, 200, 200, 200, 200, 0, 0, 0, 0]);
        // Half as large: the mean of what each covers.
        let own = Frame { size: [4, 1], pixels: [0, 100, 200, 100].map(|own| [own; 3]).to_vec() };
        assert_eq!(own.fitted([2, 1]).pixels, [[50; 3], [150; 3]]);
        for (from, wide) in [(3840, 1920), (1000, 1080), (7, 3), (3, 7)] {
            for own in covers(from, wide) {
                assert!((own.iter().map(|own| own.1).sum::<f32>() - 1.0).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn a_tga_is_read_from_the_top() {
        let mut file = vec![0; 18];
        (file[2], file[12], file[14], file[16]) = (2, 1, 2, 24);
        file.extend([1, 2, 3, 4, 5, 6]); // blue, green, red; the lowest row first
        assert_eq!(Frame::of_tga(&file).unwrap().pixels, [[6, 5, 4], [3, 2, 1]]);
        file[17] = 0x20;
        assert_eq!(Frame::of_tga(&file).unwrap().pixels, [[3, 2, 1], [6, 5, 4]]);
        assert!(Frame::of_tga(&file[..20]).is_none());
    }
}
