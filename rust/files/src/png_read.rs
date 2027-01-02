//! Reads PNG files as the games and this program ship them: eight bits a colour, with or without alpha.
use crate::inflate::inflate;

pub struct Picture {
    pub size: [usize; 2],
    /// 3: red, green, blue; 4: and alpha.
    pub channels: usize,
    pub pixels: Vec<u8>,
}

/// None: damaged, or another sort of PNG.
pub fn read(file: &[u8]) -> Option<Picture> {
    let mut rest = file.strip_prefix(b"\x89PNG\r\n\x1a\n")?;
    let (mut size, mut channels, mut packed) = ([0_u32; 2], 0, Vec::new());
    let mut key = None;
    let mut saw_data = false;
    while let Some((length, after)) = rest.split_first_chunk::<4>() {
        let length = u32::from_be_bytes(*length) as usize;
        let (chunk, next) = after.split_at_checked(length.checked_add(4)?)?;
        let (kind, own) = chunk.split_first_chunk::<4>()?;
        let (checksum, next) = next.split_first_chunk::<4>()?;
        match kind {
            b"IHDR" if channels == 0 => {
                let (sizes, sort) = own.split_at_checked(8)?;
                channels = match sort {
                    [8, 2, 0, 0, 0] => 3,
                    [8, 6, 0, 0, 0] => 4,
                    _ => return None,
                };
                let side = |own: &[u8]| own.try_into().map_or(0, u32::from_be_bytes);
                size = [side(&sizes[..4]), side(&sizes[4..])];
            }
            b"IHDR" => return None,
            b"PLTE" if key.is_some() => return None,
            b"tRNS" => {
                // PNG 3 §§5.6, 11.3.1.1 (https://www.w3.org/TR/png-3/#11tRNS).
                // Eight-bit samples use only the low byte of each big-endian pair.
                let &[_, r, _, g, _, b] = own else { return None };
                if channels != 3
                    || key.is_some()
                    || saw_data
                    || crate::extract::crc32(chunk) != u32::from_be_bytes(*checksum)
                {
                    return None;
                }
                key = Some([r, g, b]);
            }
            b"IDAT" => {
                saw_data = true;
                packed.extend_from_slice(own);
            }
            b"IEND" if !saw_data => return None,
            _ => {}
        }
        rest = next;
    }
    let size = size.map(|own| own as usize);
    let row = size[0].checked_mul(channels).filter(|&row| row > 0)?;
    let lines = inflate(&packed, (row + 1).checked_mul(size[1])?)?;
    let mut pixels = vec![0; row * size[1]];
    for (at, line) in lines.chunks_exact(row + 1).enumerate() {
        let (done, own) = pixels.split_at_mut(at * row);
        let above = if at == 0 { &[][..] } else { &done[(at - 1) * row..] };
        restore(line[0], &line[1..], above, &mut own[..row], channels)?;
    }
    // Filtering uses the original RGB stride. Expand only after restoring every row.
    if let Some(key) = key {
        drop(lines);
        let colors = pixels.as_chunks::<3>().0;
        let mut rgba = Vec::new();
        rgba.try_reserve_exact(colors.len().checked_mul(4)?).ok()?;
        for rgb in colors {
            rgba.extend_from_slice(rgb);
            rgba.push(if *rgb == key { 0 } else { 255 });
        }
        return Some(Picture { size, channels: 4, pixels: rgba });
    }
    Some(Picture { size, channels, pixels })
}

/// A line says how each byte differs from what its neighbours let expect (PNG specification, 9.2).
fn restore(filter: u8, line: &[u8], above: &[u8], own: &mut [u8], channels: usize) -> Option<()> {
    for at in 0..own.len() {
        let left = if at < channels { 0 } else { own[at - channels] };
        let up = above.get(at).copied().unwrap_or(0);
        let corner = if at < channels { 0 } else { above.get(at - channels).copied().unwrap_or(0) };
        let expected = match filter {
            0 => 0,
            1 => left,
            2 => up,
            3 => left.midpoint(up),
            4 => {
                let [a, b, c] = [left, up, corner].map(i16::from);
                let far = |own: i16| (a + b - c - own).abs();
                if far(a) <= far(b) && far(a) <= far(c) {
                    left
                } else if far(b) <= far(c) {
                    up
                } else {
                    corner
                }
            }
            _ => return None,
        };
        own[at] = line[at].wrapping_add(expected);
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::png::packed;

    fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut bytes = (data.len() as u32).to_be_bytes().to_vec();
        bytes.extend_from_slice(kind);
        bytes.extend_from_slice(data);
        bytes.extend(crate::extract::crc32(&bytes[4..]).to_be_bytes());
        bytes
    }

    #[test]
    fn transparency_matches_all_three_restored_samples() {
        let rgb = [1, 2, 3, 2, 2, 3, 1, 3, 3, 1, 2, 4, 1, 2, 3];
        let mut file = packed(&rgb, 5, 3).unwrap();
        let key = chunk(b"tRNS", &[0, 1, 0, 2, 0, 3]);
        file.splice(33..33, key);
        let own = read(&file).unwrap();
        assert_eq!(own.channels, 4);
        assert_eq!(own.pixels, [1, 2, 3, 0, 2, 2, 3, 255, 1, 3, 3, 255, 1, 2, 4, 255, 1, 2, 3, 0]);
    }

    #[test]
    fn unused_high_bits_are_masked_and_a_palette_may_precede_the_key() {
        let mut file = packed(&[1, 2, 3], 1, 3).unwrap();
        let palette = chunk(b"PLTE", &[1, 2, 3]);
        let key = chunk(b"tRNS", &[9, 1, 8, 2, 7, 3]);
        file.splice(33..33, palette.into_iter().chain(key));
        assert_eq!(read(&file).unwrap().pixels, [1, 2, 3, 0]);
    }

    #[test]
    fn reject_broken_and_misplaced_transparency() {
        let rgb = packed(&[1, 2, 3], 1, 3).unwrap();
        let rgba = packed(&[1, 2, 3, 255], 1, 4).unwrap();
        let key = chunk(b"tRNS", &[0, 1, 0, 2, 0, 3]);
        let mut corrupt = key.clone();
        corrupt[9] ^= 1;
        let rejects = |file: &[u8], at, extra: &[u8]| {
            let mut file = file.to_vec();
            file.splice(at..at, extra.iter().copied());
            assert!(read(&file).is_none());
        };
        rejects(&rgb, 8, &key);
        rejects(&rgba, 33, &key);
        rejects(&rgb, 33, &corrupt);
        rejects(&rgb, 33, &chunk(b"tRNS", &[0; 5]));
        rejects(&rgb, 33, &chunk(b"tRNS", &[0; 7]));
        rejects(&rgb, 33, &key.repeat(2));
        rejects(&rgb, 33, &[key.clone(), chunk(b"PLTE", &[1, 2, 3])].concat());
        rejects(&rgb, 33, &[chunk(b"IDAT", &[]), key.clone()].concat());
        rejects(&rgb, rgb.len() - 12, &key);
        rejects(&rgb, rgb.len(), &key);
    }

    #[test]
    fn what_was_written_is_read_again() {
        for channels in [3, 4] {
            let pixels: Vec<u8> = (0..7 * 5 * channels).map(|at| (at * at % 251) as u8).collect();
            let own = read(&packed(&pixels, 7, channels).unwrap()).unwrap();
            assert_eq!((own.size, own.channels, own.pixels), ([7, 5], channels, pixels));
        }
    }

    #[test]
    fn every_way_to_expect_a_byte() {
        let above = [10, 20, 30, 40, 50, 60];
        let up = [11, 21, 31, 41, 51, 61];
        let wanted = [[1; 6], [1, 1, 1, 2, 2, 2], up, [6, 11, 16, 24, 31, 39], up];
        for (filter, wanted) in wanted.iter().enumerate() {
            let mut own = [0; 6];
            restore(filter as u8, &[1; 6], &above, &mut own, 3).unwrap();
            assert_eq!(own, *wanted, "{filter}");
        }
        assert!(restore(5, &[1], &[], &mut [0], 3).is_none());
    }

    #[test]
    fn a_damaged_file_is_none() {
        let file = packed(&[7; 300], 10, 3).unwrap();
        assert!(read(&file[..file.len() / 2]).is_none() && read(b"text").is_none());
    }
}
