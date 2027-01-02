//! Pictures read from files, and written.
use std::path::Path;

use anno_files::{png, png_read};

/// Red, green and blue, from the top on.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub size: [usize; 2],
    pub pixels: Vec<[u8; 3]>,
    /// Opacity for comparison. RGB sources and the RGB contact sheets have no alpha plane.
    pub alpha: Option<Vec<u8>>,
}

impl Picture {
    /// All of one colour.
    pub fn even(size: [usize; 2], color: [u8; 3]) -> Self {
        Self { size, pixels: vec![color; size[0] * size[1]], alpha: None }
    }

    pub fn read(path: &str) -> Result<Self, String> {
        let file = std::fs::read(path).map_err(|why| format!("{path}: {why}"))?;
        let own =
            if file.starts_with(b"\x89PNG") { Self::of_png(&file) } else { Self::of_tga(&file) };
        own.ok_or(format!("{path}: neither a PNG nor a TGA without compression, or damaged"))
    }

    fn of_png(file: &[u8]) -> Option<Self> {
        let own = png_read::read(file)?;
        let source = own.pixels.chunks_exact(own.channels);
        let alpha = (own.channels == 4).then(|| source.clone().map(|pixel| pixel[3]).collect());
        let pixels = source.map(|pixel| [pixel[0], pixel[1], pixel[2]]).collect();
        Some(Self { size: own.size, pixels, alpha })
    }

    fn of_tga(file: &[u8]) -> Option<Self> {
        const COLORS: u8 = 2;
        const FROM_THE_TOP: u8 = 0x20;
        let head: &[u8; 18] = file.first_chunk()?;
        let [across, down] =
            [12, 14].map(|at| usize::from(u16::from_le_bytes([head[at], head[at + 1]])));
        // With zero attribute bits the fourth byte is padding, even in a 32-bit TGA.
        let (each, opacity) = match (head[16], head[17] & 15) {
            (24, 0) => (3, false),
            (32, 0) => (4, false),
            (32, 8) => (4, true),
            _ => return None,
        };
        if head[2] != COLORS || across == 0 || down == 0 {
            return None;
        }
        let first = head.len() + usize::from(head[0]);
        let bytes = file.get(first..first + across * down * each)?;
        let rows = bytes.chunks_exact(across * each);
        let rows: Vec<&[u8]> =
            if head[17] & FROM_THE_TOP == 0 { rows.rev().collect() } else { rows.collect() };
        let source = rows.into_iter().flat_map(|own| own.chunks_exact(each));
        let alpha = opacity.then(|| source.clone().map(|pixel| pixel[3]).collect());
        let pixels = source.map(|pixel| [pixel[2], pixel[1], pixel[0]]).collect();
        Some(Self { size: [across, down], pixels, alpha })
    }

    pub fn write(&self, path: &str) -> Result<(), String> {
        let file =
            png::packed(self.pixels.as_flattened(), self.size[0], 3).ok_or("an empty picture")?;
        if let Some(folder) = Path::new(path).parent() {
            std::fs::create_dir_all(folder).map_err(|why| format!("{path}: {why}"))?;
        }
        std::fs::write(path, file).map_err(|why| format!("{path}: {why}"))
    }

    /// RGB sheet preview. Each pixel is the average of those that it covers.
    pub fn as_wide_as(&self, wide: usize) -> Self {
        let [across, down] = self.size;
        let size = [wide, (down * wide).div_ceil(across).max(1)];
        let from = |at: usize, whole: usize, count: usize| {
            let first = at * whole / count;
            first..((at + 1) * whole / count).max(first + 1)
        };
        let one = |x: usize, y: usize| {
            let (mut sum, mut count) = ([0_usize; 3], 0);
            for row in from(y, down, size[1]) {
                for own in &self.pixels[row * across..][from(x, across, wide)] {
                    for (sum, own) in sum.iter_mut().zip(own) {
                        *sum += usize::from(*own);
                    }
                    count += 1;
                }
            }
            sum.map(|own| (own / count) as u8)
        };
        Self {
            size,
            alpha: None,
            pixels: (0..size[1])
                .flat_map(|y| (0..wide).map(move |x| [x, y]))
                .map(|[x, y]| one(x, y))
                .collect(),
        }
    }

    /// Lay another one over it, its left upper corner there.
    pub fn takes(&mut self, other: &Self, [x, y]: [usize; 2]) {
        for (row, own) in other.pixels.chunks_exact(other.size[0]).enumerate() {
            let first = (y + row) * self.size[0] + x;
            self.pixels[first..first + own.len()].copy_from_slice(own);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_counts_png_color_key_changes_as_opacity_only() {
        use crate::compare::difference;

        let rgb = [12, 20, 90, 12, 20, 91, 12, 20, 90, 13, 20, 90, 12, 19, 90, 12, 20, 90];
        let mut png = png::packed(&rgb, 3, 3).unwrap();
        let opaque = Picture::of_png(&png).unwrap();
        // Insert the complete key for RGB (12, 20, 90) after IHDR, including its CRC.
        let key = b"\0\0\0\x06tRNS\0\x0c\0\x14\0\x5a\x3b\xc7\x59\xd6";
        png.splice(33..33, key.iter().copied());
        let keyed = Picture::of_png(&png).unwrap();
        assert_eq!(keyed.pixels, opaque.pixels);
        assert_eq!(difference(&keyed, &opaque).unwrap().any, 3);
        let explicit = Picture { alpha: Some(vec![0, 255, 0, 255, 255, 0]), ..opaque };
        assert_eq!(difference(&keyed, &explicit).unwrap().any, 0);
    }

    #[test]
    fn opacity_follows_row_order_and_ignores_tga_padding() {
        let mut tga = vec![0; 18];
        (tga[2], tga[12], tga[14], tga[16]) = (2, 1, 2, 32);
        tga.extend([3, 2, 1, 0, 6, 5, 4, 42]);
        assert_eq!(Picture::of_tga(&tga).unwrap().alpha, None);
        tga[17] = 8;
        let picture = Picture::of_tga(&tga).unwrap();
        assert_eq!(picture.alpha, Some(vec![42, 0]));
        let bytes = png::packed(&[4, 5, 6, 42, 1, 2, 3, 0], 1, 4).unwrap();
        assert_eq!(Picture::of_png(&bytes), Some(picture));
        tga[17] = 0x28;
        assert_eq!(Picture::of_tga(&tga).unwrap().alpha, Some(vec![0, 42]));
        tga[17] = 3;
        assert_eq!(Picture::of_tga(&tga), None);
    }

    #[test]
    fn a_tga_is_read_from_the_top() {
        let mut file = vec![0; 18];
        (file[2], file[12], file[14], file[16]) = (2, 1, 2, 24);
        file.extend([1, 2, 3, 4, 5, 6]);
        assert_eq!(Picture::of_tga(&file).unwrap().pixels, [[6, 5, 4], [3, 2, 1]]);
        file[17] = 0x20;
        assert_eq!(Picture::of_tga(&file).unwrap().pixels, [[3, 2, 1], [6, 5, 4]]);
        assert_eq!(Picture::of_tga(&file[..22]), None);
    }

    #[test]
    fn a_smaller_one_has_the_average() {
        let own = Picture {
            size: [4, 2],
            alpha: None,
            pixels: [0, 2, 10, 20, 4, 6, 30, 40].map(|own| [own; 3]).to_vec(),
        };
        let half = Picture { size: [2, 1], pixels: vec![[3; 3], [25; 3]], alpha: None };
        assert_eq!(own.as_wide_as(2), half);
        assert_eq!(own.as_wide_as(4), own);
        assert_eq!(own.as_wide_as(8).size, [8, 4]);
    }
}
