//! Saves what is seen as a PNG file, as save_render in app/mesh_viewer.py does (F12).
use std::path::{Path, PathBuf};

use anno_files::png;

use crate::card::{BYTES, Card, RGBA};
use crate::desk::views;
use crate::system::{
    CloseClipboard, EmptyClipboard, GlobalAlloc, GlobalFree, GlobalLock, GlobalUnlock,
    OpenClipboard, Pointer, SetClipboardData,
};
use crate::tour;

const FOLDER: [&str; 2] = ["Pictures", "Anno Asset Browser"];

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClipboardFormatW(name: *const u16) -> u32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    /// Year, month, day of the week, day, hour, minute, second, thousandths.
    fn GetLocalTime(now: *mut [u16; 8]);
}

/// The pixels of the picture that was just drawn, its lowest row first.
fn seen(card: &Card, [wide, high]: [i32; 2]) -> Vec<[u8; 4]> {
    let mut pixels = vec![[0_u8; 4]; wide.max(0) as usize * high.max(0) as usize];
    if !pixels.is_empty() {
        let into = pixels.as_mut_ptr().cast();
        // SAFETY: it writes 4 bytes for each pixel, and the list has that many; the rows need no
        // filling up, since each is a multiple of 4 bytes. The card is that of this thread.
        unsafe { (card.gl.glReadPixels)(0, 0, wide, high, RGBA, BYTES, into) };
    }
    pixels
}

/// A bitmap as the clipboard wants it (CF_DIB): its head, then blue, green and red of each pixel,
/// the lowest row first and each row filled up to four bytes. It is on white where one sees
/// through: other programs know nothing of that here.
fn bitmap(pixels: &[[u8; 4]], wide: usize) -> Vec<u8> {
    let high = pixels.len() / wide.max(1);
    let row = (wide * 3).next_multiple_of(4);
    let mut own = Vec::with_capacity(40 + row * high);
    for number in [40, wide as u32, high as u32, 1 | 24 << 16, 0, (row * high) as u32, 0, 0, 0, 0] {
        own.extend(number.to_le_bytes());
    }
    for line in pixels.chunks_exact(wide.max(1)) {
        let on_white = |own: &[u8; 4], part: usize| {
            let share = u32::from(own[3]);
            ((u32::from(own[part]) * share + 255 * (255 - share) + 127) / 255) as u8
        };
        own.extend(line.iter().flat_map(|own| [2, 1, 0].map(|part| on_white(own, part))));
        own.resize(own.len().next_multiple_of(4), 0); // the head has a multiple of four, too
    }
    own
}

/// The picture that was just drawn, small, for its tile on the start page. Another thread writes
/// it, as nobody waits for that.
pub fn keep(card: &Card, size: [i32; 2], to: PathBuf) {
    let (pixels, size) = (seen(card, size), size.map(|own| own.max(0) as usize));
    std::thread::spawn(move || views::keep(&pixels, size, &to));
}

/// The picture that was just drawn into the clipboard of the window *owner*; what to tell the
/// user.
pub fn copy(card: &Card, size: [i32; 2], owner: isize) -> String {
    let mut pixels = seen(card, size);
    if pixels.is_empty() {
        return "Nothing rendered yet to copy".into();
    }
    pixels.iter_mut().for_each(|own| own[3] = 255); // what the window shows is never clear
    to_clipboard(&pixels, size, owner)
}

/// *text* for other programs; false: one of them has the clipboard just now.
pub fn text_to_clipboard(owner: Pointer, text: &str) -> bool {
    if tour::instead("into the clipboard", text) {
        return true;
    }
    let letters = crate::system::wide(text);
    let bytes: Vec<u8> = letters.iter().flat_map(|own| own.to_le_bytes()).collect();
    // SAFETY: the clipboard is open, as `puts` asks, and is closed after it.
    unsafe {
        if !opens_clipboard(owner) {
            return false;
        }
        EmptyClipboard();
        let is_there = puts(13, &bytes); // CF_UNICODETEXT
        CloseClipboard();
        is_there
    }
}

/// These *bytes* as one *kind* of the open clipboard; whether it took them.
///
/// # Safety
/// This thread has the clipboard open, and the bytes are what *kind* says.
unsafe fn puts(kind: u32, bytes: &[u8]) -> bool {
    // SAFETY: the memory is as large as the bytes, locked while they are written, and new, so the
    // two do not overlap. It goes to Windows once, or is given back here.
    unsafe {
        let place = GlobalAlloc(0x2, bytes.len()); // GMEM_MOVEABLE
        if place.is_null() {
            return false;
        }
        let into = GlobalLock(place);
        if into.is_null() {
            GlobalFree(place);
            return false;
        }
        into.cast::<u8>().copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
        GlobalUnlock(place);
        let is_taken = !SetClipboardData(kind, place).is_null();
        if !is_taken {
            GlobalFree(place); // else it belongs to Windows
        }
        is_taken
    }
}

/// Another program may have the clipboard for a moment: a few tries.
fn opens_clipboard(owner: Pointer) -> bool {
    (0..5).any(|before| {
        if before > 0 {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        // SAFETY: Windows looks the window up in its table; null: none.
        unsafe { OpenClipboard(owner) != 0 }
    })
}

/// These, red, green, blue and alpha, the lowest row first. As a PNG file they keep what one sees
/// through, for the programs that know it (app/clip_image.py); the bitmap is for all others.
pub fn to_clipboard(pixels: &[[u8; 4]], size: [i32; 2], owner: isize) -> String {
    let across = size[0] as usize;
    let own = bitmap(pixels, across);
    let rows = pixels.chunks_exact(across.max(1)).rev();
    let file = png::packed(&rows.flatten().flatten().copied().collect::<Vec<_>>(), across, 4);
    // SAFETY: the name ends with a 0. The clipboard is open, as `puts` asks, and is closed after
    // it.
    let is_done = unsafe {
        if tour::instead("into the clipboard", "a picture") {
            true
        } else if !opens_clipboard(owner as Pointer) {
            false
        } else {
            EmptyClipboard();
            let kind = RegisterClipboardFormatW(crate::system::wide("PNG").as_ptr());
            let is_file = file.is_some_and(|own| puts(kind, &own));
            let is_bitmap = puts(8, &own); // CF_DIB
            CloseClipboard();
            is_file || is_bitmap
        }
    };
    if is_done {
        format!("Picture copied ({} × {})", size[0], size[1])
    } else {
        "The picture could not be copied; another program may be using the clipboard".into()
    }
}

/// The picture that was just drawn and is not shown yet, *wide* and *high*, as a file that is
/// called after the model *name*; what to tell the user.
pub fn save(card: &Card, [wide, high]: [i32; 2], name: &str) -> String {
    let across = wide.max(0) as usize;
    let pixels = seen(card, [wide, high]);
    if pixels.is_empty() {
        return "Nothing rendered yet to save".into();
    }
    let file = file(name);
    match writes(&pixels, across, &file) {
        Ok(()) => format!("Saved {}", file.display()),
        Err(why) => format!("Could not save {}: {why}", file.display()),
    }
}

/// These, the lowest row first, as a PNG file.
fn writes(pixels: &[[u8; 4]], across: usize, file: &Path) -> Result<(), String> {
    let rows = pixels.chunks_exact(across.max(1)).rev();
    let colors: Vec<u8> = rows.flatten().flat_map(|own| [own[0], own[1], own[2]]).collect();
    let packed = png::packed(&colors, across, 3).ok_or("it is no whole picture")?;
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    }
    std::fs::write(file, packed).map_err(|error| error.to_string())
}

/// Seconds after the first picture of an object: the next one that is drawn then is kept.
const FIRSTS: [f64; 9] = [0.0, 0.0, 0.0, 0.0, 0.1, 0.25, 0.5, 1.0, 2.0];

/// Keeps the first pictures of an object on a tour (its step `firsts`) as they go to the screen:
/// nothing is drawn anew for them, so what is not ready yet is seen as the user would see it.
pub struct Firsts {
    folder: PathBuf,
    object: usize,
    kept: usize,
}

impl Firsts {
    /// None: no tour asks for them.
    pub fn begins() -> Option<Self> {
        let (folder, object) = tour::next_firsts()?;
        Some(Self { folder, object, kept: 0 })
    }

    fn is_due(&self, second: f64) -> bool {
        FIRSTS.get(self.kept).is_some_and(|own| second >= *own)
    }

    /// A picture was drawn, so many seconds after the first, and is not shown yet.
    pub fn drawn(&mut self, card: &Card, size: [i32; 2], second: f64) {
        if !self.is_due(second) {
            return;
        }
        self.kept += 1;
        let (pixels, across) = (seen(card, size), size[0].max(0) as usize);
        let thousandths = (second * 1000.0) as u64;
        let name = format!("o{}_{}_{thousandths:04}ms.png", self.object, self.kept);
        let file = self.folder.join(name);
        // Another thread writes it: the next picture is not to wait for that.
        std::thread::spawn(move || match writes(&pixels, across, &file) {
            Ok(()) => tour::tells(&format!("  first: {}", file.display())),
            Err(why) => tour::tells(&format!("  WRONG: {}: {why}", file.display())),
        });
    }
}

fn now() -> [u16; 8] {
    let mut now = [0; 8];
    // SAFETY: the call writes a SYSTEMTIME, which is these eight numbers.
    unsafe { GetLocalTime(&mut now) };
    now
}

/// Hour, minute and second.
pub fn hands() -> [f64; 3] {
    let [_, _, _, _, hour, minute, second, _] = now();
    [hour, minute, second].map(f64::from)
}

/// "2025-12-25 21:36:31"
pub fn stamp() -> String {
    let [year, month, _, day, hour, minute, second, _] = now();
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}")
}

/// "21:36:31.250"
pub fn clock() -> String {
    let [_, _, _, _, hour, minute, second, part] = now();
    format!("{hour:02}:{minute:02}:{second:02}.{part:03}")
}

/// Where that picture goes; on a tour below "Temp", as the pictures of the user are the user's.
fn file(name: &str) -> PathBuf {
    let [year, month, _, day, hour, minute, second, _] = now();
    let home = || PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default());
    let mut path = if tour::is_on() { std::env::temp_dir() } else { home() };
    path.extend(FOLDER);
    let stem = if name.is_empty() { "render" } else { name };
    path.join(format!("{stem}_{year:04}{month:02}{day:02}_{hour:02}{minute:02}{second:02}.png"))
}

#[cfg(test)]
mod tests {
    use super::{FIRSTS, Firsts, bitmap};

    #[test]
    fn the_first_pictures_are_kept_one_after_the_other_and_then_by_the_clock() {
        let mut own = Firsts { folder: "".into(), object: 1, kept: 0 };
        let mut kept = Vec::new();
        for picture in 0..400 {
            if own.is_due(f64::from(picture) / 100.0) {
                own.kept += 1;
                kept.push(picture);
            }
        }
        assert_eq!(kept, [0, 1, 2, 3, 10, 25, 50, 100, 200]);
        assert_eq!(kept.len(), FIRSTS.len());
    }

    #[test]
    fn a_bitmap_has_full_rows_of_blue_green_red() {
        let own = bitmap(&[[1, 2, 3, 255], [4, 5, 6, 255]], 1);
        assert_eq!(own.len(), 40 + 8);
        assert_eq!(own[40..], [3, 2, 1, 0, 6, 5, 4, 0]);
        assert_eq!((own[4], own[8], own[12], own[14]), (1, 2, 1, 24));
        assert_eq!(bitmap(&[[0, 100, 255, 0]], 1)[40..43], [255; 3]); // clear is white
    }
}
