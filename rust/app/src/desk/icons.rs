//! The pictures of the game for its objects, as small as the window shows them. A thread of its
//! own reads them; until one is there its place stays empty.
use std::cell::RefCell;
use std::collections::HashMap;
use std::ptr::null_mut;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use anno_files::bc7;
use anno_files::game::{Game, Which};
use anno_files::interface_117::Folders;
use anno_render::dds::Dds;

use super::Reporter;
use crate::shelf::Shelf;
use crate::system::*;

/// A picture for Windows: blue, green, red and how much it covers, already mixed with that.
pub struct Icon {
    bitmap: Pointer,
    size: [i32; 2],
}

/// A square picture for Windows, *size* pixels a side: blue, green, red and how much it covers.
pub fn bitmap(pixels: &[u8], size: i32) -> Option<Pointer> {
    sheet(pixels, [size; 2])
}

/// The same, of any shape.
pub fn sheet(pixels: &[u8], [wide, high]: [i32; 2]) -> Option<Pointer> {
    let head = BitmapHead {
        size: size_of::<BitmapHead>() as u32,
        wide,
        high: -high, // the first line is the upper one
        planes: 1,
        bits: 32,
        ..BitmapHead::default()
    };
    if pixels.is_empty() || pixels.len() != wide as usize * high as usize * 4 {
        return None;
    }
    let mut into = null_mut();
    // SAFETY: the head says how large it is; the pixels are as many as the list has, 4 bytes for
    // each, which was looked at above, and the bitmap is new, so the two do not overlap.
    unsafe {
        let bitmap = CreateDIBSection(null_mut(), &head, 0, &mut into, null_mut(), 0);
        if bitmap.is_null() || into.is_null() {
            return None;
        }
        into.cast::<u8>().copy_from_nonoverlapping(pixels.as_ptr(), pixels.len());
        Some(bitmap)
    }
}

impl Icon {
    fn new(own: &Pixels) -> Option<Self> {
        Self::whole(&own.pixels, [own.size as i32; 2])
    }

    /// These pixels, as `sheet` wants them.
    pub fn whole(pixels: &[u8], size: [i32; 2]) -> Option<Self> {
        sheet(pixels, size).map(|bitmap| Self { bitmap, size })
    }

    /// All of a picture, *size* pixels its longer side: red, green, blue. What covers is left out,
    /// as many pictures of the games keep something else there.
    pub fn fitted(own: &[[u8; 4]], [wide, high]: [usize; 2], size: usize) -> Option<Self> {
        let longest = wide.max(high).max(1);
        let (across, down) = ((wide * size / longest).max(1), (high * size / longest).max(1));
        if own.len() < wide * high {
            return None;
        }
        let span = |at: usize, whole: usize, into: usize| {
            let first = at * whole / into;
            first..((at + 1) * whole / into).max(first + 1)
        };
        let (left, top) = ((size - across) / 2, (size - down) / 2);
        let mut pixels = vec![0; size * size * 4];
        for y in 0..down {
            for x in 0..across {
                let (mut sum, mut many) = ([0_u32; 3], 0);
                for row in span(y, high, down) {
                    for pixel in &own[row * wide..][span(x, wide, across)] {
                        sum = [2, 1, 0].map(|at| sum[2 - at] + u32::from(pixel[at]));
                        many += 1;
                    }
                }
                let into = &mut pixels[((top + y) * size + left + x) * 4..][..4];
                into[..3].copy_from_slice(&sum.map(|own| (own / many) as u8));
                into[3] = 255;
            }
        }
        Self::whole(&pixels, [size as i32; 2])
    }

    /// In the middle of *place*.
    pub fn draw(&self, device: Pointer, place: Rect) {
        let ([wide, high], x, y) = (self.size, place.left + place.right, place.top + place.bottom);
        {
            let own = CreateCompatibleDC(device);
            let before = SelectObject(own, self.bitmap);
            let (x, y) = ((x - wide) / 2, (y - high) / 2);
            AlphaBlend(device, x, y, wide, high, own, 0, 0, wide, high, COVERS_BY_ALPHA);
            SelectObject(own, before);
            DeleteDC(own);
        }
    }
}

impl Drop for Icon {
    fn drop(&mut self) {
        DeleteObject(self.bitmap);
    }
}

/// A square picture as `Icon` wants it.
pub struct Pixels {
    size: usize,
    pixels: Vec<u8>,
}

/// The eight bytes of colours in a block: BC1, and the second half of BC2 and BC3.
fn colors_of(block: &[u8], is_bc1: bool) -> [[u8; 4]; 16] {
    let half = |at: usize| u16::from_le_bytes([block[at], block[at + 1]]);
    let (a, b) = (half(0), half(2));
    let full = |own: u16| {
        let part = |shift: u32, bits: u32| {
            let most = (1_u32 << bits) - 1;
            (((u32::from(own) >> shift) & most) * 255 + most / 2) / most
        };
        [part(11, 5), part(5, 6), part(0, 5)]
    };
    let (first, second) = (full(a), full(b));
    let mix = |one: u32, other: u32| {
        let share = one + other;
        let own = |at: usize| ((first[at] * one + second[at] * other) / share) as u8;
        [own(0), own(1), own(2), 255]
    };
    let table = if !is_bc1 || a > b {
        [mix(1, 0), mix(0, 1), mix(2, 1), mix(1, 2)]
    } else {
        [mix(1, 0), mix(0, 1), mix(1, 1), [0; 4]]
    };
    let which = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
    std::array::from_fn(|at| table[(which >> (2 * at) & 3) as usize])
}

/// How much each pixel covers: the first half of BC3.
fn covers_of(block: &[u8]) -> [u8; 16] {
    let (a, b) = (u32::from(block[0]), u32::from(block[1]));
    let mut table = [a, b, 0, 0, 0, 0, 0, 255];
    let steps = if a > b { 7 } else { 5 };
    for at in 1..steps {
        table[at as usize + 1] = ((steps - at) * a + at * b) / steps;
    }
    let bits = (0..6).fold(0_u64, |own, at| own | u64::from(block[2 + at]) << (8 * at));
    std::array::from_fn(|at| table[(bits >> (3 * at) & 7) as usize] as u8)
}

/// Red, green, blue, alpha of one size of the picture; None: in no format that icons have.
fn unpacked(format: u32, wide: usize, high: usize, blocks: &[u8]) -> Option<Vec<u8>> {
    let mut pixels = vec![0; wide * high * 4];
    let long = match format {
        0x83F1 | 0x8C4D => 8,
        0x83F3 | 0x8C4F => 16,
        0x8E8C | 0x8E8D => return bc7::unpack(blocks, wide, &mut pixels).map(|()| pixels),
        _ => return None,
    };
    for (number, block) in blocks.chunks_exact(long).enumerate() {
        let (across, down) = (number % wide.div_ceil(4) * 4, number / wide.div_ceil(4) * 4);
        let mut colors = colors_of(&block[long - 8..], long == 8);
        if long == 16 {
            for (color, cover) in colors.iter_mut().zip(covers_of(block)) {
                color[3] = cover;
            }
        }
        for (at, color) in colors.iter().enumerate() {
            let (x, y) = (across + at % 4, down + at / 4);
            if x < wide && y < high {
                pixels[(y * wide + x) * 4..][..4].copy_from_slice(color);
            }
        }
    }
    Some(pixels)
}

/// That picture *size* pixels a side; each pixel is the middle of those that it covers.
fn shrunk(from: &[u8], wide: usize, high: usize, size: usize) -> Pixels {
    let mut pixels = Vec::with_capacity(size * size * 4);
    let span = |at: usize, whole: usize| {
        let first = at * whole / size;
        first..((at + 1) * whole / size).max(first + 1)
    };
    for y in 0..size {
        for x in 0..size {
            let (mut sum, mut many) = ([0_u32; 4], 0);
            for row in span(y, high) {
                for column in span(x, wide) {
                    let own = &from[(row * wide + column) * 4..][..4];
                    let cover = u32::from(own[3]);
                    for (into, at) in sum.iter_mut().zip([2, 1, 0]) {
                        *into += u32::from(own[at]) * cover / 255;
                    }
                    sum[3] += cover;
                    many += 1;
                }
            }
            pixels.extend(sum.map(|own| (own / many) as u8));
        }
    }
    Pixels { size, pixels }
}

/// The file that holds the *icon*: assets.xml says .png, the archives have <name>_0.dds or
/// <name>.dds. *folders*: Anno 117 takes it from another folder than the one it is named in.
fn shipped(game: &Game, folders: Option<&Folders>, icon: &str) -> Option<String> {
    let low = icon.replace('\\', "/").trim_start_matches('/').to_ascii_lowercase();
    let low = folders.map_or(low.clone(), |own| own.asked(&low));
    let stem = low.rsplit_once('.').map_or(low.as_str(), |own| own.0);
    let names = [low.clone(), format!("{stem}_0.dds"), format!("{stem}.dds")];
    names.into_iter().find(|own| game.has(own))
}

fn read(game: &Game, folders: Option<&Folders>, icon: &str, size: usize) -> Option<Pixels> {
    let bytes = game.bytes(&shipped(game, folders, icon)?).ok()?;
    let picture = Dds::read(&bytes)?;
    let enough = |own: &&(u32, u32, &[u8])| own.0 as usize >= size && own.1 as usize >= size;
    let &(wide, high, blocks) =
        picture.levels.iter().rev().find(enough).or(picture.levels.first())?;
    let (wide, high) = (wide as usize, high as usize);
    Some(shrunk(&unpacked(picture.format, wide, high, blocks)?, wide, high, size))
}

/// Which picture: whether it is of Anno 117, its name in the game and how large.
type Wanted = (bool, String, usize);

pub struct Icons {
    asks: Sender<(Arc<Shelf>, Wanted)>,
    ready: Receiver<(Wanted, Option<Pixels>)>,
    /// None: it is still read, or there is none.
    kept: RefCell<HashMap<Wanted, Option<Rc<Icon>>>>,
}

impl Icons {
    pub fn new(reporter: Reporter) -> Self {
        let (asks, asked) = mpsc::channel::<(Arc<Shelf>, Wanted)>();
        let (gives, ready) = mpsc::channel();
        thread::spawn(move || {
            let mut folders = HashMap::new();
            while let Ok((shelf, wanted)) = asked.recv() {
                let game = &shelf.game;
                let folders = folders.entry(game.exe()).or_insert_with(|| {
                    let tells = |why: String| crate::journal::tells(&format!("NOT FOUND: {why}"));
                    Folders::read(game).map_err(tells).ok().flatten()
                });
                let found = read(game, folders.as_ref(), &wanted.1, wanted.2);
                if gives.send((wanted, found)).is_err() {
                    return;
                }
                reporter.redraws();
            }
        });
        Self { asks, ready, kept: RefCell::default() }
    }

    /// The picture, once it is read.
    pub fn give(&self, shelf: &Arc<Shelf>, icon: &str, size: i32) -> Option<Rc<Icon>> {
        let mut kept = self.kept.borrow_mut();
        for (wanted, found) in self.ready.try_iter() {
            kept.insert(wanted, found.as_ref().and_then(Icon::new).map(Rc::new));
        }
        if icon.is_empty() {
            return None;
        }
        let wanted = (shelf.which() == Which::Anno117, icon.to_string(), size.max(1) as usize);
        if let Some(found) = kept.get(&wanted) {
            return found.clone();
        }
        kept.insert(wanted.clone(), None);
        let _ = self.asks.send((shelf.clone(), wanted)); // its thread is there as long as this
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_of_two_colours() {
        // Red and blue; the first row has the four colours of the table, the rest is red.
        let block = [0x00, 0xF8, 0x1F, 0x00, 0b11_10_01_00, 0, 0, 0];
        let found = colors_of(&block, true);
        let row = [[255, 0, 0, 255], [0, 0, 255, 255], [170, 0, 85, 255], [85, 0, 170, 255]];
        assert_eq!(found[..4], row);
        assert_eq!(found[15], [255, 0, 0, 255]);
    }

    #[test]
    fn covers_run_from_one_to_the_other() {
        let found = covers_of(&[255, 0, 0b10_001_000, 0, 0, 0, 0, 0]);
        assert_eq!(found[..4], [255, 0, 218, 255]);
        let found = covers_of(&[0, 255, 0b11_110_010, 0, 0, 0, 0, 0]);
        assert_eq!(found[..2], [51, 0]);
    }

    #[test]
    fn a_smaller_picture_has_the_middle_of_its_pixels() {
        let from = [[200, 100, 0, 255], [100, 0, 0, 255], [0, 0, 0, 0], [0, 0, 0, 0]].concat();
        let own = shrunk(&from, 2, 2, 1);
        assert_eq!(own.pixels, [0, 25, 75, 127]);
    }
}
