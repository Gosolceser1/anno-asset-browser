//! A window of the program as a picture file, also when it is on a desktop that nobody sees: for `--tour`.
use std::path::Path;
use std::ptr::null_mut;

use anno_files::png;

use crate::system::*;

const CONTENT: u32 = 1 | 2; // PW_CLIENTONLY, PW_RENDERFULLCONTENT

#[link(name = "user32")]
unsafe extern "system" {
    fn PrintWindow(window: Pointer, device: Pointer, how: u32) -> i32;
}

/// Write what is inside of the *window* to the PNG file *to*; its size.
pub fn keeps(window: Pointer, to: &Path) -> Result<[i32; 2], String> {
    let mut inside = Rect::default();
    unsafe { GetClientRect(window, &mut inside) };
    let size = [inside.right, inside.bottom];
    let pixels = pixels(window, size).ok_or("the window gave no picture")?;
    let packed = png::packed(&pixels, size[0] as usize, 3).ok_or("it is no whole picture")?;
    std::fs::write(to, packed).map_err(|why| format!("{}: {why}", to.display()))?;
    Ok(size)
}

/// Its pixels: red, green and blue, the upper row first.
fn pixels(window: Pointer, [wide, high]: [i32; 2]) -> Option<Vec<u8>> {
    if wide < 1 || high < 1 {
        return None;
    }
    let head = BitmapHead {
        size: size_of::<BitmapHead>() as u32,
        wide,
        high: -high, // the first line is the upper one
        planes: 1,
        bits: 32,
        ..BitmapHead::default()
    };
    let mut bits = null_mut();
    // SAFETY: the picture has four bytes a pixel, and they are copied before it is given back.
    unsafe {
        let device = CreateCompatibleDC(null_mut());
        let picture = CreateDIBSection(device, &head, 0, &mut bits, null_mut(), 0);
        if picture.is_null() || bits.is_null() {
            DeleteDC(device);
            return None;
        }
        let before = SelectObject(device, picture);
        let is_drawn = PrintWindow(window, device, CONTENT) != 0;
        GdiFlush();
        let many = wide as usize * high as usize * 4;
        let all = std::slice::from_raw_parts(bits.cast::<u8>(), many);
        let found =
            all.as_chunks::<4>().0.iter().flat_map(|own| [own[2], own[1], own[0]]).collect();
        SelectObject(device, before);
        DeleteObject(picture);
        DeleteDC(device);
        is_drawn.then_some(found)
    }
}
