//! The page with old and new small copies of replaced pictures: `write_image_diffs` of app/anno_rda_extract.py. The
//! circles and their numbers are drawn over the picture by the page, not into it.
use std::fmt::Write;
use std::sync::atomic::{AtomicBool, Ordering};

use anno_files::game::Game;
use anno_files::inspect::changes::{Changes, Replaced, version};
use anno_files::png;
use anno_render::unpacked::Pixels;

use super::ending;
use super::scaled::{Curve, resized, small};
use super::words::{base64, filled, more, plain, thousands};
use crate::any::any;

const PICTURES: usize = 24; // on the page
const LARGEST: u64 = 24_000_000;
const PIXELS: usize = 40_000_000;
const SIDE: usize = 480; // of a small copy
const FAINT: u8 = 18; // a change of a colour that nobody sees
const FULL: f64 = 0.04; // so much of a cell has to change
const REGIONS: usize = 8;

/// Those that can be read here come first; the others need a decoder that this program does not have.
const KNOWN: [&str; 9] = ["dds", "png", "tga", "bmp", "jpg", "jpeg", "tif", "tiff", "webp"];
const UNKNOWN: [&str; 3] = ["ctt", "exr", "hdr"];

/// How many replaced pictures there are, how many are on the page, and which are not.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Images {
    pub all: usize,
    pub shown: usize,
    pub failed: usize,
    pub large: usize,
}

fn is_picture(name: &str) -> bool {
    let own = ending(name);
    KNOWN.contains(&&*own) || UNKNOWN.contains(&&*own)
}

/// A small copy of a picture, and the size of the picture.
fn copy(file: &[u8]) -> Option<([usize; 2], Pixels)> {
    let own = any(file, usize::MAX)?.1;
    let size = [own.across, own.down];
    (own.across * own.down <= PIXELS).then(|| (size, small(&own, SIDE)))
}

/// Where something changed: how many cells, and left, top, right and bottom of the place.
type Region = (usize, [usize; 4]);

struct Seen {
    changed: Vec<bool>,
    share: f64,
    is_whole: bool,
    regions: Vec<Region>,
}

fn compared(old: &Pixels, new: &Pixels) -> Seen {
    let (across, down) = (old.across, old.down);
    let is_changed =
        |(old, new): (&[u8; 4], &[u8; 4])| (0..4).any(|at| old[at].abs_diff(new[at]) > FAINT);
    let changed: Vec<bool> = old.own.iter().zip(&new.own).map(is_changed).collect();
    let share = changed.iter().filter(|own| **own).count() as f64 / (across * down) as f64;
    let cell = (across.min(down) / 24).max(8);
    let (columns, rows) = (across.div_ceil(cell), down.div_ceil(cell));
    let mut open: Vec<bool> = (0..columns * rows)
        .map(|at| {
            let (left, top) = (at % columns * cell, at / columns * cell);
            let (right, bottom) = ((left + cell).min(across), (top + cell).min(down));
            let own =
                (top..bottom).flat_map(|row| &changed[row * across + left..row * across + right]);
            let count = own.filter(|own| **own).count();
            count as f64 / ((right - left) * (bottom - top)) as f64 > FULL
        })
        .collect();
    let mut regions: Vec<Region> = Vec::new();
    for first in 0..open.len() {
        if !std::mem::take(&mut open[first]) {
            continue;
        }
        let (mut stack, mut count) = (vec![first], 0);
        let (mut least, mut most) = ([usize::MAX; 2], [0; 2]);
        while let Some(at) = stack.pop() {
            let own = [at % columns, at / columns];
            count += 1;
            for side in 0..2 {
                least[side] = least[side].min(own[side]);
                most[side] = most[side].max(own[side]);
            }
            let beside = [
                (own[1] + 1 < rows).then_some(at + columns),
                at.checked_sub(columns),
                (own[0] + 1 < columns).then_some(at + 1),
                (own[0] > 0).then(|| at - 1),
            ];
            stack.extend(beside.into_iter().flatten().filter(|&at| std::mem::take(&mut open[at])));
        }
        let start = least.map(|own| (own * cell).saturating_sub(4));
        let end = |own: usize, side: usize| ((own + 1) * cell + 4).min(side - 1);
        regions.push((count, [start[0], start[1], end(most[0], across), end(most[1], down)]));
    }
    regions.sort_unstable_by(|one, other| other.cmp(one));
    regions.truncate(REGIONS);
    let is_large = regions.first().is_some_and(|(_, own)| {
        ((own[2] - own[0]) * (own[3] - own[1])) as f64 > 0.85 * across as f64 * down as f64
    });
    let is_whole = share > 0.6 || is_large;
    if is_whole {
        regions.clear();
    }
    Seen { changed, share, is_whole, regions }
}

/// The new picture in the dark, with what changed in red.
fn heat(new: &Pixels, changed: &[bool]) -> Pixels {
    const RED: [u32; 3] = [255, 64, 64];
    const STRONG: u32 = 190; // of 255
    let pixel = |(own, is_changed): (&[u8; 4], &bool)| {
        let mut found = [own[0] / 3, own[1] / 3, own[2] / 3, 255];
        if *is_changed {
            for (own, red) in found.iter_mut().zip(RED) {
                let sum = (red * STRONG + u32::from(*own) * (255 - STRONG)) * 128 + (128 << 7);
                *own = ((((sum >> 8) + sum) >> 8) >> 7) as u8;
            }
        }
        found
    };
    let own = new.own.iter().zip(changed).map(pixel).collect();
    Pixels { across: new.across, down: new.down, own }
}

fn picture(own: &Pixels) -> String {
    let file = png::packed(own.own.as_flattened(), own.across, 4).unwrap_or_default();
    format!("data:image/png;base64,{}", base64(&file))
}

/// The picture with a circle around each region, or a frame when all of it changed.
fn marked(own: &Pixels, seen: &Seen, name: &str) -> String {
    let (across, down) = (own.across, own.down);
    let high = (across.min(down) / 22).max(11);
    let mut page = format!(
        "<svg viewBox='0 0 {across} {down}' role='img' aria-label='{name}'>\
         <image href='{}' width='{across}' height='{down}'/><g fill='none' stroke='#ff5050' stroke-width='3'>",
        picture(own)
    );
    let mut words = String::new();
    let mut says = |x: usize, y: usize, text: &str| {
        let _ = write!(words, "<text x='{x}' y='{}'>{text}</text>", y + high);
    };
    for (at, (_, [left, top, right, bottom])) in seen.regions.iter().enumerate() {
        let half = |from: &usize, to: &usize| (to - from) as f64 / 2.0;
        let (x, y) = (half(left, right), half(top, bottom));
        let _ = write!(
            page,
            "<ellipse cx='{}' cy='{}' rx='{x}' ry='{y}'/>",
            *left as f64 + x,
            *top as f64 + y
        );
        says(left + 4, top + 3, &(at + 1).to_string());
    }
    if seen.is_whole {
        let inside = |own: usize| own.saturating_sub(3);
        let _ = write!(
            page,
            "<rect x='1' y='1' width='{}' height='{}'/>",
            inside(across),
            inside(down)
        );
        says(6, 6, "whole image changed");
    }
    let _ = write!(
        page,
        "</g><g fill='#fff' stroke='#000' stroke-width='4' paint-order='stroke' font-size='{high}'>{words}</g></svg>"
    );
    page
}

/// One picture on the page, and its place: small changes first, then whole pictures, then those without a change.
fn tile(file: &Replaced, archives: [&str; 2], old: &[u8], new: &[u8]) -> Option<(usize, String)> {
    let ((old_size, old), (new_size, new)) = (copy(old)?, copy(new)?);
    let new = resized(&new, [old.across, old.down], Curve::Lanczos, None);
    let seen = compared(&old, &new);
    let many = seen.regions.len();
    let place = if many > 0 { 0 } else { 2 - usize::from(seen.is_whole) };
    let (part, says) = match place {
        0 => (format!("{many} region(s)"), format!("new · {many} changed region(s) circled")),
        1 => ("whole image".into(), "new · whole image changed (red outline)".into()),
        _ => ("0 region(s)".into(), "new · no significant pixel change".into()),
    };
    let archives = archives.map(plain);
    let page = format!(
        "<div class='tile'><div class='name'>{}</div><div class='meta'>{} → {} · {}×{} → {}×{} · {} → {} B ({}) · \
         <b>{:.1}% of pixels changed · {part}</b></div><div class='pair'>\
         <figure><img src='{}' alt='old'><figcaption>old · {}</figcaption></figure>\
         <figure>{}<figcaption>{says}</figcaption></figure>\
         <figure>{}<figcaption>difference (red = changed pixels)</figcaption></figure></div></div>",
        plain(&file.name),
        archives[0],
        archives[1],
        old_size[0],
        old_size[1],
        new_size[0],
        new_size[1],
        thousands(file.old),
        thousands(file.new),
        more(file.old, file.new),
        seen.share * 100.0,
        picture(&old),
        archives[0],
        marked(&new, &seen, "new"),
        marked(&heat(&new, &seen.changed), &seen, "difference"),
    );
    Some((place, page))
}

/// The page about the pictures that the archive *step* replaced.
pub fn page(game: &Game, own: &Changes, step: usize, stop: &AtomicBool) -> (String, Images) {
    let now = &own.steps[step];
    let mut files: Vec<&Replaced> =
        now.replaced.iter().filter(|own| is_picture(&own.name)).collect();
    let mut types: Vec<(String, u64)> = Vec::new();
    for file in &files {
        let kind = ending(&file.name);
        match types.iter_mut().find(|own| own.0 == kind) {
            Some(own) => own.1 += 1,
            None => types.push((kind, 1)),
        }
    }
    types.sort_by_key(|own| std::cmp::Reverse(own.1));
    files.sort_by_key(|own| std::cmp::Reverse(own.old));
    let mut told = Images { all: files.len(), ..Images::default() };
    files.retain(|own| KNOWN.contains(&&*ending(&own.name)));
    let unknown = told.all - files.len();
    let before = files.len();
    files.retain(|own| own.old <= LARGEST && own.new <= LARGEST);
    told.large = before - files.len();
    let (mut tiles, mut left) = (Vec::new(), 0);
    for (at, file) in files.iter().enumerate() {
        if told.shown >= PICTURES || stop.load(Ordering::Relaxed) {
            left = files.len() - at;
            break;
        }
        let archives = [file.before, file.now].map(|at| own.steps[at.0].name.as_str());
        let both = version(game, own, file.before).ok().zip(version(game, own, file.now).ok());
        match both.and_then(|(old, new)| tile(file, archives, &old, &new)) {
            Some((place, page)) => {
                told.shown += 1;
                tiles.push((place, std::cmp::Reverse(file.old), page));
            }
            None => told.failed += 1,
        }
    }
    tiles.sort_by_key(|own| (own.0, own.1));
    let mut all: String = tiles.into_iter().map(|own| own.2).collect();
    if all.is_empty() {
        all = "<div class='sub'>no image changes found in this selection</div>".into();
    }
    let types: Vec<String> =
        types.iter().map(|own| format!("{} {}", own.0, thousands(own.1))).collect();
    let many = |own: usize| thousands(own as u64);
    let page = filled(
        include_str!("images.html"),
        &[
            ("replaced", &many(told.all)),
            ("types", &types.join(", ")),
            ("shown", &many(told.shown)),
            ("left", &many(left)),
            ("big", &many(told.large)),
            ("failed", &many(told.failed)),
            ("unknown", &many(unknown)),
            ("new", &many(now.added.iter().filter(|own| is_picture(own)).count())),
            ("gone", &many(now.gone.iter().filter(|own| is_picture(&own.0)).count())),
            ("tiles", &all),
        ],
    );
    (page, told)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_is_circled() {
        let old = Pixels { across: 96, down: 96, own: vec![[90; 4]; 96 * 96] };
        let mut own = old.own.clone();
        (40..48).for_each(|row| own[row * 96 + 40..][..8].fill([190, 90, 90, 90]));
        let new = Pixels { own, ..old };
        let seen = compared(&old, &new);
        assert_eq!((seen.is_whole, &seen.regions[..]), (false, &[(1, [36, 36, 52, 52])][..]));
        assert_eq!(heat(&new, &seen.changed).own[40 * 96 + 40], [206, 55, 55, 255]);
        assert!(
            compared(&old, &Pixels { across: 96, down: 96, own: vec![[0; 4]; 96 * 96] }).is_whole
        );
    }

    /// ANNO_PICTURES: a folder with the BMP, JPG, TIFF and WEBP of Anno 1800.
    #[test]
    #[ignore]
    fn the_few_other_pictures_are_read() {
        for own in std::fs::read_dir(std::env::var("ANNO_PICTURES").unwrap()).unwrap() {
            let own = own.unwrap().path();
            let found = copy(&std::fs::read(&own).unwrap());
            println!("{} {:?}", own.display(), found.map(|own| own.0));
        }
    }
}
