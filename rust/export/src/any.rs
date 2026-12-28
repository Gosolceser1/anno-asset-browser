//! Every flat picture of both games as one to look at: also those with more than 8 bits a colour, and the maps of
//! an island's materials (app/dds_packed.py, `decode_image` of app/anno_asset_browser.py). What is brighter than white is
//! white here. A map shows three of its six numbers: it is not written to a file (`flat`).
//!
//! Of a cube its first side is seen, and of a volume its first layer, as there. BC6H are the waves, two files in each
//! game, which Python did not read. (Pillow gets their signed numbers wrong: it leaves out the sign of a sum.)
use std::borrow::Cow;

use anno_files::{bc6h, png_read};
use anno_render::dds::Dds;
use anno_render::unpacked::Pixels;

use crate::{images, jpeg};

const HEADER: usize = 128;
const FURTHER_HEADER: usize = 20; // with "DX10"
const CUBE_OR_VOLUME: u32 = 0x200 | 0x20_0000;
const FLAT: u32 = 3;
const CUBE: u32 = 4;

/// How the numbers of a pixel are stored. The numbers are those of dxgiformat.h, and of d3d9types.h for older files.
#[derive(Clone, Copy)]
enum Form {
    /// So many whole numbers of 32 bits, each a float.
    Floats(usize),
    /// So many halves of 16 bits.
    Halves(usize),
    /// Red and green in a byte each.
    Bytes,
    /// The same, from -1 to 1.
    Signed,
    /// Six numbers of 5 bits (SampleMaterialIDs in functions_terrain_internal.fxh); three are seen, as colours.
    Packed,
}

const NEW: [(u32, Form); 7] = [
    (2, Form::Floats(4)),
    (10, Form::Halves(4)),
    (34, Form::Halves(2)),
    (36, Form::Packed),
    (42, Form::Packed),
    (49, Form::Bytes),
    (51, Form::Signed),
];
/// BC6H without and with a sign.
const BLOCKS: [u32; 2] = [95, SIGNED_BLOCKS];
const SIGNED_BLOCKS: u32 = 96;
const OLD: [(u32, Form); 2] = [(113, Form::Halves(4)), (116, Form::Floats(4))];

impl Form {
    fn bytes(self) -> usize {
        match self {
            Self::Floats(many) => 4 * many,
            Self::Halves(many) => 2 * many,
            Self::Bytes | Self::Signed => 2,
            Self::Packed => 4,
        }
    }

    fn pixel(self, own: &[u8]) -> [u8; 4] {
        let mut found = [0, 0, 0, u8::MAX];
        match self {
            Self::Floats(_) => {
                let all = own.as_chunks::<4>().0.iter().map(|own| f32::from_le_bytes(*own));
                found.iter_mut().zip(all).for_each(|(to, own)| *to = seen(own));
            }
            Self::Halves(_) => {
                let all = own.as_chunks::<2>().0.iter().map(|own| half(u16::from_le_bytes(*own)));
                found.iter_mut().zip(all).for_each(|(to, own)| *to = seen(own));
            }
            Self::Bytes => found[..2].copy_from_slice(own),
            Self::Signed => {
                let all = own.iter().map(|&own| f32::from(own as i8).max(-127.0) / 127.0);
                found.iter_mut().zip(all).for_each(|(to, own)| *to = seen(own * 0.5 + 0.5));
            }
            Self::Packed => {
                let own = own.iter().rev().fold(0_u32, |all, &own| all << 8 | u32::from(own));
                let part = |at: u32| (((own >> (5 * at) & 31) * 255 + 15) / 31) as u8;
                found = [part(0), part(1), part(2), u8::MAX];
            }
        }
        found
    }
}

/// From 0 to 1 as a byte; what is no number is black.
fn seen(own: f32) -> u8 {
    (own * 255.0 + 0.5) as u8
}

fn half(own: u16) -> f32 {
    let (sign, power, rest) = (own >> 15, i32::from(own >> 10 & 31), f32::from(own & 1023));
    let size = match power {
        0 => rest / 1024.0 * 2_f32.powi(-14),
        31 if rest > 0.0 => f32::NAN,
        31 => f32::INFINITY,
        _ => (1.0 + rest / 1024.0) * 2_f32.powi(power - 15),
    };
    if sign == 1 { -size } else { size }
}

/// Across and down in the file, and a copy with at most *most* pixels a side.
fn wide(file: &[u8], most: usize) -> Option<([usize; 2], Pixels)> {
    let number = |at: usize| Some(u32::from_le_bytes(file.get(at..at + 4)?.try_into().ok()?));
    if !file.starts_with(b"DDS ") || number(112)? & CUBE_OR_VOLUME != 0 {
        return None;
    }
    let (down, across) = (number(12)? as usize, number(16)? as usize);
    let count = across.checked_mul(down).filter(|&own| own > 0)?;
    let is_new = file.get(84..88)? == b"DX10";
    let (start, kind, known) = if is_new {
        if number(HEADER + 4)? != FLAT
            || number(HEADER + 8)? & CUBE != 0
            || number(HEADER + 12)? > 1
        {
            return None;
        }
        (HEADER + FURTHER_HEADER, number(HEADER)?, &NEW[..])
    } else {
        (HEADER, number(84)?, &OLD[..])
    };
    let form = known.iter().find(|own| own.0 == kind)?.1;
    let size = form.bytes();
    let pixels = file.get(start..start.checked_add(count.checked_mul(size)?)?)?;
    let one = |at: usize| form.pixel(&pixels[at * size..][..size]);
    if !matches!(form, Form::Packed) {
        let own = Pixels { across, down, own: (0..count).map(one).collect() };
        return Some(([across, down], own.smaller(most)));
    }
    // A mean of two materials is another material: every so many pixels one is taken.
    let share = (most as f64 / across.max(down) as f64).min(1.0);
    let less = |own: usize| ((own as f64 * share).round_ties_even() as usize).max(1);
    let (wide, high) = (less(across), less(down));
    let place = |at: usize| (at / wide * down / high) * across + at % wide * across / wide;
    let own = (0..wide * high).map(|at| one(place(at))).collect();
    Some(([across, down], Pixels { across: wide, down: high, own }))
}

/// The same of a picture in blocks of halves. Its signed numbers are ways of water, up to 34 long:
/// they are seen from the largest one down to the largest one up, and 0 in the middle.
fn blocks(file: &[u8], most: usize) -> Option<([usize; 2], Pixels)> {
    let number = |at: usize| Some(u32::from_le_bytes(file.get(at..at + 4)?.try_into().ok()?));
    if !file.starts_with(b"DDS ") || file.get(84..88)? != b"DX10" {
        return None;
    }
    let is_signed = SIGNED_BLOCKS == *BLOCKS.iter().find(|&&own| Some(own) == number(HEADER))?;
    let (down, across) = (number(12)? as usize, number(16)? as usize);
    let own = file.get(HEADER + FURTHER_HEADER..)?;
    let own = bc6h::unpack(own, across, down, is_signed).filter(|own| !own.is_empty())?;
    let sizes = own.as_flattened().iter().map(|&own| half(own).abs());
    let most_far = sizes.filter(|own| own.is_finite()).fold(f32::MIN_POSITIVE, f32::max);
    let one = |own: u16| match half(own) {
        own if is_signed => seen(own / most_far * 0.5 + 0.5),
        own => seen(own),
    };
    let own = own.into_iter().map(|[a, b, c]| [one(a), one(b), one(c), u8::MAX]).collect();
    Some(([across, down], Pixels { across, down, own }.smaller(most)))
}

/// A picture of a PNG, BMP, JPG, TIFF or WEBP.
fn other(file: &[u8]) -> Option<Pixels> {
    if let Some(own) = png_read::read(file) {
        let [across, down] = own.size;
        let pixel = |own: &[u8]| [own[0], own[1], own[2], *own.get(3).unwrap_or(&u8::MAX)];
        let own = own.pixels.chunks_exact(own.channels).map(pixel).collect();
        return Some(Pixels { across, down, own });
    }
    // Windows reads them: Anno 1800 has one of each. No game has a TGA, which it cannot read.
    let (across, down, pixels) = jpeg::unpacked(file).ok()?;
    let own = pixels.as_chunks::<4>().0.to_vec();
    Some(Pixels { across: across as usize, down: down as usize, own })
}

/// The first side of a cube, the first layer of a volume or the first of several pictures as a file of its own.
fn first(file: &[u8]) -> Cow<'_, [u8]> {
    let number = |at: usize| {
        file.get(at..at + 4)
            .map_or(0, |own| own.iter().rev().fold(0, |all, &own| all << 8 | u32::from(own)))
    };
    if !file.starts_with(b"DDS ") {
        return file.into();
    }
    let is_new = file.get(84..88) == Some(b"DX10") && file.len() >= HEADER + FURTHER_HEADER;
    let is_one = !is_new
        || number(HEADER + 4) == FLAT && number(HEADER + 8) & CUBE == 0 && number(HEADER + 12) <= 1;
    if number(112) & CUBE_OR_VOLUME == 0 && is_one || file.len() < HEADER {
        return file.into();
    }
    let mut own = file.to_vec();
    // Its largest size only: that of a volume is followed by its other layers.
    let whole = [(28, 1), (112, 0)];
    let further = [(HEADER + 4, FLAT), (HEADER + 8, 0), (HEADER + 12, 1)];
    for (at, value) in whole.into_iter().chain(further.into_iter().filter(|_| is_new)) {
        own[at..at + 4].copy_from_slice(&u32::to_le_bytes(value));
    }
    own.into()
}

/// A picture in blocks whose sides are no whole number of them, with its last blocks whole. The games take none of
/// these; Anno 1800 ships four. None: it is no such picture.
fn uneven(file: &[u8]) -> Option<Pixels> {
    const SIDE: usize = 4;
    let number = |at: usize| Some(u32::from_le_bytes(file.get(at..at + 4)?.try_into().ok()?));
    let [down, across] = [number(12)? as usize, number(16)? as usize];
    if !file.starts_with(b"DDS ") || across % SIDE + down % SIDE == 0 {
        return None;
    }
    let mut own = file.to_vec();
    let sides = [(12, down), (16, across)].map(|(at, own)| (at, own.next_multiple_of(SIDE)));
    for (at, value) in sides.into_iter().chain([(28, 1)]) {
        own[at..at + 4].copy_from_slice(&u32::try_from(value).ok()?.to_le_bytes());
    }
    let own = Pixels::read(&own, u32::MAX).filter(|_| Dds::read(&own).is_some())?;
    let rows = own.own.chunks_exact(own.across).take(down);
    let pixels = rows.flat_map(|row| &row[..across]).copied().collect();
    Some(Pixels { across, down, own: pixels })
}

/// The whole of a picture that `images::read` does not know, to be written to a file. An error says why it is not.
pub(crate) fn flat(file: &[u8]) -> Result<Pixels, String> {
    let kind = file.get(HEADER..HEADER + 4);
    let is_new = file.get(84..88) == Some(b"DX10");
    let of = |own: &&(u32, Form)| kind == Some(&own.0.to_le_bytes());
    if is_new && NEW.iter().find(of).is_some_and(|own| matches!(own.1, Form::Packed)) {
        return Err(
            "it holds the numbers of an island's ground and no picture; it stays a .dds".into()
        );
    }
    let own = any(file, usize::MAX).map(|own| own.1);
    own.ok_or_else(|| format!("{}; it stays a .dds", unread(file)))
}

/// Across and down in the file, and a copy with at most *most* pixels a side.
pub fn any(file: &[u8], most: usize) -> Option<([usize; 2], Pixels)> {
    let file = &*first(file);
    if let Some(own) = Dds::read(file)
        && let Some(small) = Pixels::read(file, u32::try_from(most).unwrap_or(u32::MAX))
    {
        let &(across, down, _) = own.levels.first()?;
        return Some(([across as usize, down as usize], small));
    }
    if let Some(own) = wide(file, most).or_else(|| blocks(file, most)) {
        return Some(own);
    }
    let own = images::read(file)
        .or_else(|| uneven(file))
        .or_else(|| if file.starts_with(b"DDS ") { None } else { other(file) })?;
    Some(([own.across, own.down], own.smaller(most)))
}

/// Why `any` finds no picture in that *file*, for the user.
pub fn unread(file: &[u8]) -> String {
    if file.is_empty() {
        return "the file is empty".into();
    }
    if !file.starts_with(b"DDS ") {
        return match jpeg::unpacked(file) {
            Err(why) => format!("Windows cannot read it ({why})"),
            Ok(_) => "it holds no picture that is known here".into(),
        };
    }
    let number = |at: usize| Some(u32::from_le_bytes(file.get(at..at + 4)?.try_into().ok()?));
    let is_new = file.get(84..88) == Some(b"DX10");
    let head = if is_new { HEADER + FURTHER_HEADER } else { HEADER };
    let (Some(down), Some(across), Some(kind)) =
        (number(12), number(16), number(if is_new { HEADER } else { 84 }))
    else {
        return "the file ends before its picture begins".into();
    };
    if file.len() <= head {
        return "the file ends before its picture begins".into();
    }
    let letters = kind.to_le_bytes();
    let kind = if !is_new && letters.iter().all(u8::is_ascii_graphic) {
        String::from_utf8_lossy(&letters).into_owned()
    } else {
        format!("number {kind}")
    };
    format!("it is damaged, or its format ({kind}, {across}×{down}) is not known here")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(kind: u32, pixels: &[u8]) -> Vec<u8> {
        let mut found = vec![0; HEADER + FURTHER_HEADER];
        found[..4].copy_from_slice(b"DDS ");
        found[84..88].copy_from_slice(b"DX10");
        for (at, own) in [(12, 1), (16, 2), (HEADER, kind), (HEADER + 4, FLAT), (HEADER + 12, 1)] {
            found[at..at + 4].copy_from_slice(&own.to_le_bytes());
        }
        found.extend(pixels);
        found
    }

    #[test]
    fn every_form_is_seen() {
        let of = |kind, pixels: &[u8]| any(&file(kind, pixels), 512).unwrap().1.own;
        assert_eq!(of(49, &[1, 2, 3, 4]), [[1, 2, 0, 255], [3, 4, 0, 255]]);
        assert_eq!(of(51, &[0, 127, 129, 128]), [[128, 255, 0, 255], [0, 0, 0, 255]]);
        // 0.5 and 2; -1 and what is no number.
        assert_eq!(
            of(34, &[0, 0x38, 0, 0x40, 0, 0xBC, 1, 0x7C]),
            [[128, 255, 0, 255], [0, 0, 0, 255]]
        );
        let own = [31_u32 | 1 << 5 | 16 << 10 | 7 << 15, 0].map(u32::to_le_bytes);
        assert_eq!(of(36, own.as_flattened()), [[255, 8, 132, 255], [0, 0, 0, 255]]);
        let own = 3_u128 | 512 << 5 | 512 << 35;
        assert_eq!(of(95, &own.to_le_bytes()), [[seen(half(15887)), 0, 0, 255]; 2]);
        assert!(any(&file(95, &[0; 15]), 512).is_none());
    }

    #[test]
    fn a_picture_with_half_blocks_is_cut() {
        let mut own = vec![0; HEADER];
        own[..4].copy_from_slice(b"DDS ");
        own[84..88].copy_from_slice(b"DXT1");
        for (at, value) in [(4, 124_u32), (12, 2), (16, 6), (28, 2), (80, 4)] {
            own[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
        own.extend([0xFF, 0xFF, 0, 0, 0, 0, 0, 0]); // white
        own.extend([0, 0xF8, 0, 0, 0, 0, 0, 0]); // red
        let found = flat(&own).unwrap();
        assert_eq!((found.across, found.down, found.own.len()), (6, 2, 12));
        assert_eq!(
            [found.own[3], found.own[4], found.own[9]],
            [[255; 4], [255, 0, 0, 255], [255; 4]]
        );
        assert!(flat(&file(36, &[0; 8])).is_err_and(|why| why.contains("no picture")));
    }

    /// ANNO_ODD: a folder with files of the games and what texconv makes of each, as `Kind::Png` of `images`.
    #[test]
    #[ignore]
    fn the_same_as_texconv() {
        let folder = std::env::var("ANNO_ODD").unwrap();
        for own in std::fs::read_dir(folder).unwrap() {
            let own = own.unwrap().path();
            if own.extension().is_none_or(|own| own != "dds") {
                continue;
            }
            let name = own.file_name().unwrap().to_string_lossy().into_owned();
            let file = std::fs::read(&own).unwrap();
            let found = match images::read(&file).map_or_else(|| flat(&file), Ok) {
                Ok(found) => found,
                Err(why) => {
                    println!("{name}: {why}");
                    continue;
                }
            };
            let other = png_read::read(&std::fs::read(own.with_extension("png")).unwrap()).unwrap();
            assert_eq!([found.across, found.down], other.size, "{name}");
            let pairs = found.own.iter().zip(other.pixels.chunks_exact(other.channels));
            let most = pairs.fold([0; 4], |most: [u8; 4], (own, other)| {
                let far = |at: usize| own[at].abs_diff(*other.get(at).unwrap_or(&u8::MAX));
                std::array::from_fn(|at| most[at].max(far(at)))
            });
            println!("{name}: at most {most:?} apart");
        }
    }

    #[test]
    fn what_is_not_read_says_why() {
        let own = file(12345, &[0; 8]);
        assert!(any(&own, 512).is_none());
        assert_eq!(
            unread(&own),
            "it is damaged, or its format (number 12345, 2×1) is not known here"
        );
        assert_eq!(unread(&file(49, &[])), "the file ends before its picture begins");
        assert_eq!(unread(b"DDS "), "the file ends before its picture begins");
        assert_eq!(unread(&[]), "the file is empty");
        assert!(unread(b"no picture").starts_with("Windows cannot read it ("));
    }

    /// ANNO_GAMES: the folder with both games; ANNO_TO: where some of each kind go, to compare them. Counts what is
    /// not read among the pictures of each game.
    #[test]
    #[ignore]
    fn all_of_a_game() {
        use anno_files::archive::{live, open_all, with_bytes};
        use std::collections::BTreeMap;
        let [games, to] = ["ANNO_GAMES", "ANNO_TO"]
            .map(|own| std::path::PathBuf::from(std::env::var(own).unwrap()));
        for game in ["Anno 1800", "Anno 117 - Pax Romana"] {
            let all = open_all(&games.join(game).join("maindata")).unwrap();
            let live = live(&all, |own| own.ends_with(".dds"));
            let (mut many, mut lost) = (BTreeMap::new(), Vec::new());
            for part in live.chunks(1000) {
                let found = with_bytes(part, |file, own| {
                    let is_block = Dds::read(own).is_some();
                    let kind = own
                        .get(HEADER - 44..HEADER + 4)
                        .map_or(Vec::new(), |own| [&own[..4], &own[44..]].concat());
                    (
                        file.entry.name.clone(),
                        is_block,
                        kind,
                        (!is_block).then(|| any(own, 512)).flatten(),
                        own.len(),
                    )
                });
                for own in found {
                    let (name, is_block, kind, picture, size) = own.unwrap();
                    if is_block {
                        continue;
                    }
                    let Some((_, own)) = picture else {
                        lost.push(format!("{name} {kind:?} {size}"));
                        continue;
                    };
                    let one = many.entry(kind).or_insert(0);
                    *one += 1;
                    if *one <= 3 {
                        let stem = format!("{}_{}", &game[5..8], name.replace('/', "~"));
                        let raw = [
                            &(own.across as u32).to_le_bytes()[..],
                            &(own.down as u32).to_le_bytes(),
                            own.own.as_flattened(),
                        ];
                        std::fs::write(to.join(format!("{stem}.raw")), raw.concat()).unwrap();
                        let shipped = with_bytes(
                            &[live.iter().find(|own| own.entry.name == name).unwrap().clone()],
                            |_, own| own.to_vec(),
                        );
                        std::fs::write(to.join(stem), shipped[0].as_ref().unwrap()).unwrap();
                    }
                }
            }
            println!(
                "{game}: {} pictures, not in blocks but read: {many:?}; not read: {}",
                live.len(),
                lost.len()
            );
            lost.iter().for_each(|own| println!("  {own}"));
        }
    }
}
