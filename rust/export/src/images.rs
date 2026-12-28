//! Textures of the games as pictures for other programs: PNG, TGA, JPG or BMP beside the .dds, in its largest size. Colours
//! stay as they are stored. The twin of `convert_dds_tree` in app/anno_rda_extract.py, which has texconv do it.
//!
//! Not the same as there: what is to be done with the alpha is done. texconv keeps it in the PNG when it is to be left
//! out, makes no file of its own for it, and makes pictures that are marked as sRGB darker.
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;

use anno_files::png;
use anno_render::dds::Dds;
use anno_render::unpacked::{Pixels, blended};

use crate::{any, jpeg};

const AT_ONCE: usize = 8; // a picture of 4096 x 4096 takes 64 MB while it is read

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Png,
    Tga,
    Jpg,
    Bmp,
}

/// What becomes of the alpha.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alpha {
    /// It stays in the picture where that can have one: all but JPG.
    Kept,
    LeftOut,
    /// A grey picture of its own, `..._alpha`; none when all of it is full.
    Apart,
    /// The colours are multiplied by it. The picture has it too where it can.
    MultipliedIn,
}

#[derive(Clone, Copy, Debug)]
pub struct Way {
    pub kind: Kind,
    pub alpha: Alpha,
    pub deletes_source: bool,
}

#[derive(Debug, Default)]
pub struct Made {
    /// How many .dds have become pictures, and how many alphas have a file of their own.
    pub pictures: usize,
    pub alphas: usize,
    pub bytes: u64,
    /// Those that stay as they are, and why.
    pub failed: Vec<(PathBuf, String)>,
    pub is_stopped: bool,
}

const HEADER: usize = 128;
const FURTHER_HEADER: usize = 20; // with "DX10"
const RGBA8: [u32; 2] = [28, 29]; // DXGI_FORMAT_R8G8B8A8_UNORM, and sRGB
const GREY: u32 = 0x8DBB; // BC4
const SIDE: usize = 4;

/// Its largest size. None: no flat picture, or of another kind than colours or grey with 8 bits.
pub(crate) fn read(file: &[u8]) -> Option<Pixels> {
    if let Some(own) = Dds::read(file) {
        if own.format != GREY {
            return Pixels::read(file, u32::MAX);
        }
        let &(across, down, blocks) = own.levels.first()?;
        return greys(blocks, across as usize, down as usize);
    }
    plain(file)
}

fn greys(blocks: &[u8], across: usize, down: usize) -> Option<Pixels> {
    let wide = across.div_ceil(SIDE);
    let blocks = blocks.as_chunks::<8>().0;
    (blocks.len() >= wide * down.div_ceil(SIDE)).then_some(())?;
    let one = |at: usize| {
        let (x, y) = (at % across, at / across);
        let grey = blended(&blocks[y / SIDE * wide + x / SIDE], y % SIDE * SIDE + x % SIDE);
        [grey, grey, grey, u8::MAX]
    };
    Some(Pixels { across, down, own: (0..across * down).map(one).collect() })
}

/// A picture whose pixels are not packed: four bytes or one for each.
fn plain(file: &[u8]) -> Option<Pixels> {
    const CUBE_OR_VOLUME: u32 = 0x200 | 0x20_0000;
    let number = |at: usize| Some(u32::from_le_bytes(file.get(at..at + 4)?.try_into().ok()?));
    if !file.starts_with(b"DDS ") || number(4)? != 124 || number(112)? & CUBE_OR_VOLUME != 0 {
        return None;
    }
    let (down, across) = (number(12)? as usize, number(16)? as usize);
    let count = across.checked_mul(down).filter(|&own| own > 0)?;
    let masks = [number(92)?, number(96)?, number(100)?, number(104)?];
    let is_new = file.get(84..88)? == b"DX10";
    let has_name = number(80)? & 4 != 0;
    let start = HEADER + if is_new { FURTHER_HEADER } else { 0 };
    // Which byte of a pixel has red, green, blue and alpha.
    let order = match (is_new, has_name, number(88)?, masks) {
        (true, ..) if RGBA8.contains(&number(HEADER)?) => Some([0, 1, 2, 3]),
        (false, false, 32, [0xFF, 0xFF00, 0xFF_0000, 0xFF00_0000]) => Some([0, 1, 2, 3]),
        (false, false, 32, [0xFF_0000, 0xFF00, 0xFF, 0xFF00_0000]) => Some([2, 1, 0, 3]),
        (false, false, 8, _) => None,
        _ => return None,
    };
    let own = match order {
        Some(order) => {
            let pixels =
                file.get(start..start.checked_add(count.checked_mul(4)?)?)?.as_chunks::<4>().0;
            pixels.iter().map(|own| order.map(|at| own[at])).collect()
        }
        None => {
            let pixels = file.get(start..start.checked_add(count)?)?;
            pixels.iter().map(|&own| [own, own, own, u8::MAX]).collect()
        }
    };
    Some(Pixels { across, down, own })
}

fn times([red, green, blue, alpha]: [u8; 4]) -> [u8; 4] {
    let part = |own: u8| ((u32::from(own) * u32::from(alpha) + 127) / 255) as u8;
    [part(red), part(green), part(blue), alpha]
}

/// 24 bits for each pixel, the lowest line first; 32 with alpha, whose place a longer head tells
/// (BITMAPV4HEADER: without it other programs leave the alpha out).
fn bmp<const N: usize>(pixels: &[[u8; N]], across: usize) -> Option<Vec<u8>> {
    const FILE: usize = 14;
    const MASKS: [u32; 4] = [0xFF << 16, 0xFF << 8, 0xFF, 0xFF << 24]; // red, green, blue, alpha
    const S_RGB: [u8; 4] = *b"BGRs";
    let has_alpha = N == 4;
    let head = if has_alpha { 108 } else { 40 };
    let line = (across * N).next_multiple_of(4);
    let size = line.checked_mul(pixels.len() / across)?;
    let long = |own: usize| u32::try_from(own).ok().map(u32::to_le_bytes);
    let before = FILE + head;
    let mut found = Vec::with_capacity(before + size);
    found.extend(b"BM");
    for own in [before + size, 0, before, head, across, pixels.len() / across] {
        found.extend(long(own)?);
    }
    found.extend([1, 0, 8 * N as u8, 0]); // one plane
    let kind = if has_alpha { 3 } else { 0 }; // as the masks say, or plain
    for own in [kind, size, 0, 0, 0, 0] {
        found.extend(long(own)?);
    }
    if has_alpha {
        MASKS.iter().for_each(|own| found.extend(own.to_le_bytes()));
        found.extend(S_RGB);
        found.resize(before, 0);
    }
    for row in pixels.chunks_exact(across).rev() {
        for &(mut pixel) in row {
            pixel.swap(0, 2);
            found.extend(pixel);
        }
        found.resize(found.len() + line - across * N, 0);
    }
    Some(found)
}

/// A TGA without compression, its first row at the top.
fn tga<const N: usize>(pixels: &[[u8; N]], across: usize) -> Option<Vec<u8>> {
    let sides = [across, pixels.len() / across.max(1)].map(u16::try_from);
    let [Ok(wide), Ok(high)] = sides else { return None };
    let alpha_bits = if N == 4 { 8 } else { 0 };
    let mut own = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    own.extend(wide.to_le_bytes());
    own.extend(high.to_le_bytes());
    own.extend([8 * N as u8, 0x20 | alpha_bits]);
    for pixel in pixels {
        let mut pixel = *pixel;
        pixel.swap(0, 2);
        own.extend(pixel);
    }
    Some(own)
}

/// A picture with its alpha, of a kind that can have one.
fn whole(pixels: &[[u8; 4]], across: usize, kind: Kind) -> Result<Vec<u8>, String> {
    let own = match kind {
        Kind::Tga => tga(pixels, across),
        Kind::Bmp => bmp(pixels, across),
        _ => png::packed(pixels.as_flattened(), across, 4),
    };
    own.ok_or("it is no whole picture".into())
}

fn packed(pixels: &[[u8; 3]], across: usize, kind: Kind) -> Result<Vec<u8>, String> {
    match kind {
        Kind::Png => {
            png::packed(pixels.as_flattened(), across, 3).ok_or("it is no whole picture".into())
        }
        Kind::Tga => tga(pixels, across).ok_or("it is too large for a TGA".into()),
        Kind::Bmp => bmp(pixels, across).ok_or("it is too large for a BMP".into()),
        Kind::Jpg => jpeg::packed(pixels, across),
    }
}

/// Write *bytes* to *to*: all of them or nothing.
fn put(to: &Path, bytes: &[u8]) -> Result<u64, String> {
    let mut name = to.file_name().unwrap_or_default().to_owned();
    name.push(format!(".{}.part", std::process::id()));
    let part = to.with_file_name(name);
    let done = fs::write(&part, bytes).and_then(|()| fs::rename(&part, to));
    done.inspect_err(|_| drop(fs::remove_file(&part))).map_err(|why| why.to_string())?;
    Ok(bytes.len() as u64)
}

fn convert(file: &Path, way: Way, made: &mut Made) -> Result<(), String> {
    let bytes = fs::read(file).map_err(|why| why.to_string())?;
    // Of a cube the first side, of a volume the first layer, as texconv does.
    let own = read(&bytes).map_or_else(|| any::flat(&bytes), Ok)?;
    drop(bytes);
    let (ending, across) = match way.kind {
        Kind::Png => ("png", own.across),
        Kind::Tga => ("tga", own.across),
        Kind::Jpg => ("jpg", own.across),
        Kind::Bmp => ("bmp", own.across),
    };
    let to = file.with_extension(ending);
    let colors = |change: fn([u8; 4]) -> [u8; 4]| -> Vec<[u8; 3]> {
        own.own
            .iter()
            .map(|&pixel| change(pixel))
            .map(|[red, green, blue, _]| [red, green, blue])
            .collect()
    };
    let has_alpha = own.own.iter().any(|pixel| pixel[3] < u8::MAX);
    let can_keep = has_alpha && way.kind != Kind::Jpg;
    let picture = match way.alpha {
        Alpha::Kept if can_keep => whole(&own.own, across, way.kind)?,
        Alpha::MultipliedIn if can_keep => {
            let pixels: Vec<[u8; 4]> = own.own.iter().map(|&pixel| times(pixel)).collect();
            whole(&pixels, across, way.kind)?
        }
        Alpha::MultipliedIn => packed(&colors(times), across, way.kind)?,
        _ => packed(&colors(|own| own), across, way.kind)?,
    };
    made.bytes += put(&to, &picture)?;
    if way.alpha == Alpha::Apart && has_alpha {
        let greys: Vec<[u8; 3]> = own.own.iter().map(|pixel| [pixel[3]; 3]).collect();
        let stem = file.file_stem().unwrap_or_default().to_string_lossy();
        let to = file.with_file_name(format!("{stem}_alpha.{ending}"));
        made.bytes += put(&to, &packed(&greys, across, way.kind)?)?;
        made.alphas += 1;
    }
    made.pictures += 1;
    if way.deletes_source {
        fs::remove_file(file)
            .map_err(|why| format!("converted, but the .dds could not be deleted: {why}"))?;
    }
    Ok(())
}

/// Make pictures of the .dds *files*, several at the same time. *told*: how many are done.
pub fn convert_all(
    files: &[PathBuf],
    way: Way,
    stop: &AtomicBool,
    told: impl FnMut(usize) + Send,
) -> Made {
    let next = AtomicUsize::new(0);
    let all = Mutex::new((Made::default(), 0, told));
    let work = || {
        while let Some(file) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            let mut own = Made::default();
            if let Err(why) = convert(file, way, &mut own) {
                own.failed.push((file.clone(), why));
            }
            let mut all = all.lock().unwrap_or_else(|own| own.into_inner());
            let (made, done, told) = &mut *all;
            made.pictures += own.pictures;
            made.alphas += own.alphas;
            made.bytes += own.bytes;
            made.failed.append(&mut own.failed);
            *done += 1;
            told(*done);
        }
    };
    let free = thread::available_parallelism().map_or(1, usize::from) / 2;
    thread::scope(|scope| {
        for _ in 0..free.clamp(1, AT_ONCE).min(files.len()) {
            scope.spawn(work);
        }
    });
    let (mut made, done, _) = all.into_inner().unwrap_or_else(|own| own.into_inner());
    made.is_stopped = done < files.len();
    made.failed.sort();
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two pixels, one of them half through.
    fn file() -> Vec<u8> {
        let mut own = vec![0; HEADER];
        own[..4].copy_from_slice(b"DDS ");
        let masks = [(92, 0xFF_u32), (96, 0xFF00), (100, 0xFF_0000), (104, 0xFF00_0000)];
        for (at, value) in
            [(4, 124), (12, 1), (16, 2), (80, 0x41), (88, 32)].into_iter().chain(masks)
        {
            own[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
        own.extend([200, 100, 50, 255, 200, 100, 50, 128]);
        own
    }

    #[test]
    fn alpha_becomes_what_is_asked_for() {
        let folder = std::env::temp_dir().join(format!("anno-pictures-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let source = folder.join("a.dds");
        let stop = AtomicBool::new(false);
        for (alpha, alphas) in [(Alpha::LeftOut, 0), (Alpha::Apart, 1), (Alpha::MultipliedIn, 0)] {
            fs::write(&source, file()).unwrap();
            let way = Way { kind: Kind::Bmp, alpha, deletes_source: alpha == Alpha::MultipliedIn };
            let made = convert_all(std::slice::from_ref(&source), way, &stop, |_| ());
            assert_eq!((made.pictures, made.alphas, made.failed.len()), (1, alphas, 0));
            let own = fs::read(folder.join("a.bmp")).unwrap();
            if alpha == Alpha::MultipliedIn {
                assert_eq!(own[122..], [50, 100, 200, 255, 25, 50, 100, 128]);
                continue;
            }
            assert_eq!((&own[54..60], own.len()), (&[50, 100, 200, 50, 100, 200][..], 62));
        }
        assert!(!source.exists());
        assert_eq!(
            fs::read(folder.join("a_alpha.bmp")).unwrap()[54..60],
            [255, 255, 255, 128, 128, 128]
        );
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_bmp_keeps_its_alpha() {
        let own = bmp(&[[200, 100, 50, 255], [9, 8, 7, 128]], 1).unwrap();
        // Where the pixels begin, the head, the bits, and where the alpha lies.
        assert_eq!((own[10], own[14], own[28], own[30]), (122, 108, 32, 3));
        assert_eq!(own[66..70], [0, 0, 0, 0xFF]);
        assert_eq!(own[122..], [7, 8, 9, 128, 50, 100, 200, 255]); // the lowest line first
    }

    #[test]
    fn a_tga_keeps_its_alpha() {
        let own = tga(&[[200, 100, 50, 255], [200, 100, 50, 128]], 2).unwrap();
        assert_eq!((own.len(), &own[12..18]), (26, &[2, 0, 1, 0, 32, 0x28][..]));
        assert_eq!(own[18..], [50, 100, 200, 255, 50, 100, 200, 128]);
    }

    #[test]
    fn a_jpg_is_made_and_other_files_stay() {
        let own = jpeg::packed(&[[10, 200, 30]; 64], 8).unwrap();
        assert!(own.starts_with(&[0xFF, 0xD8]) && own.ends_with(&[0xFF, 0xD9]));
        assert!(read(b"no picture").is_none());
    }
}
