//! The program's own icon: a small house, drawn here so that no picture file is needed
//! (app/app_icon.py). All places are those of a picture of 256 pixels.
use std::ptr::null_mut;

use super::icons::bitmap;
use crate::system::*;

type Spot = [f32; 2];

const BACK: u32 = 0x2f6198;
const WALL: u32 = 0xf1e6d2;
const SHADE: u32 = 0xd3c2a4;
const ROOF: u32 = 0xc8553d;
const ROOF_SHADE: u32 = 0x9e3f2d;
const DOOR: u32 = 0x3a2f28;
const FRONT: [Spot; 5] = [[52., 128.], [92., 72.], [132., 128.], [132., 204.], [52., 204.]];
const SIDE: [Spot; 4] = [[132., 128.], [206., 128.], [206., 204.], [132., 204.]];
const TILES: [Spot; 4] = [[92., 60.], [172., 60.], [220., 134.], [140., 134.]];
const EDGE: [Spot; 3] = [[40., 138.], [92., 64.], [142., 136.]];
const OPENINGS: [[f32; 4]; 2] = [[78., 154., 106., 204.], [154., 154., 184., 180.]];
const FINE: usize = 4; // places a pixel is looked at, across and down

/// Whether the shape, which has no corner that points inward, has that place in it.
fn is_in(shape: &[Spot], [x, y]: Spot) -> bool {
    let next = shape.iter().cycle().skip(1);
    shape.iter().zip(next).all(|(a, b)| (b[0] - a[0]) * (y - a[1]) >= (b[1] - a[1]) * (x - a[0]))
}

/// How far that place is from the line between two others.
fn away([x, y]: Spot, a: Spot, b: Spot) -> f32 {
    let (across, down) = (b[0] - a[0], b[1] - a[1]);
    let share = ((x - a[0]) * across + (y - a[1]) * down) / (across * across + down * down);
    let share = share.clamp(0.0, 1.0);
    (x - a[0] - share * across).hypot(y - a[1] - share * down)
}

/// The colour there; None: outside of the icon.
fn color([x, y]: Spot) -> Option<u32> {
    let from_middle = |own: f32| ((own - 128.0).abs() - (124.0 - 46.0)).max(0.0);
    if from_middle(x).hypot(from_middle(y)) > 46.0 {
        return None;
    }
    let is_opening = |own: &[f32; 4]| own[0] <= x && x <= own[2] && own[1] <= y && y <= own[3];
    Some(match [x, y] {
        _ if OPENINGS.iter().any(is_opening) => DOOR,
        at if EDGE.windows(2).any(|own| away(at, own[0], own[1]) <= 7.5) => ROOF_SHADE,
        at if is_in(&TILES, at) => ROOF,
        at if is_in(&SIDE, at) => SHADE,
        at if is_in(&FRONT, at) => WALL,
        _ => BACK,
    })
}

/// Blue, green, red and how much it covers, for each pixel of a picture so large.
fn pixels(size: usize) -> Vec<u8> {
    let step = 256.0 / (size * FINE) as f32;
    let mut found = Vec::with_capacity(size * size * 4);
    for at in 0..size * size {
        let (mut sum, mut many) = ([0_u32; 3], 0);
        for fine in 0..FINE * FINE {
            let x = (at % size * FINE + fine % FINE) as f32 + 0.5;
            let y = (at / size * FINE + fine / FINE) as f32 + 0.5;
            if let Some(own) = color([x * step, y * step]) {
                many += 1;
                for (into, shift) in sum.iter_mut().zip([0, 8, 16]) {
                    *into += own >> shift & 0xFF;
                }
            }
        }
        found.extend(sum.map(|own| (own / many.max(1)) as u8));
        found.push((many * 255 / (FINE * FINE) as u32) as u8);
    }
    found
}

/// The icon, *size* pixels a side; nothing when Windows cannot make it.
pub fn icon(size: usize) -> Pointer {
    let Some(color) = bitmap(&pixels(size), size as i32) else { return null_mut() };
    // SAFETY: null for the pixels: they are left as they are. The icon copies both bitmaps, so they
    // may go.
    unsafe {
        // Which pixels are seen says the picture itself, so this one is only asked for.
        let mask = CreateBitmap(size as i32, size as i32, 1, 1, std::ptr::null());
        let info = IconInfo { is_icon: 1, x: 0, y: 0, mask, color };
        let icon = CreateIconIndirect(&info);
        DeleteObject(mask);
        DeleteObject(color);
        icon
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_house_stands_in_its_picture() {
        assert_eq!(color([2.0, 2.0]), None);
        assert_eq!(color([20.0, 128.0]), Some(BACK));
        assert_eq!(color([90.0, 180.0]), Some(DOOR));
        assert_eq!(color([64.0, 180.0]), Some(WALL));
        assert_eq!(color([150.0, 90.0]), Some(ROOF));
        assert_eq!(color([200.0, 190.0]), Some(SHADE));
        assert_eq!(color([92.0, 64.0]), Some(ROOF_SHADE));
    }
}
