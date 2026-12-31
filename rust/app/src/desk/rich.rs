//! The text field of Windows with colours in it (Msftedit.dll): what the text page shows its text
//! in. It wraps, scrolls, marks and copies by itself; only to read.
use std::fmt::Write;

use super::colored::{PAINTS, Span};
use super::fields::themes;
use super::look::{Font, Letters, Theme};
use crate::system::*;

const USER: u32 = 0x400;
const SHOW_CARET: u32 = 0xB7; // EM_SCROLLCARET
const PLACE_OF: u32 = 0xD6; // EM_POSFROMCHAR
const LETTER_AT: u32 = 0xD7; // EM_CHARFROMPOS
const SELECTED: u32 = USER + 52; // EM_EXGETSEL
const LONGEST: u32 = USER + 53; // EM_EXLIMITTEXT
const SELECT: u32 = USER + 55; // EM_EXSETSEL
const BACK: u32 = USER + 67; // EM_SETBKGNDCOLOR
const FORMAT: u32 = USER + 68; // EM_SETCHARFORMAT
const TELLS: u32 = USER + 69; // EM_SETEVENTMASK
const UNDO: u32 = USER + 82; // EM_SETUNDOLIMIT
const SET_TEXT: u32 = USER + 97; // EM_SETTEXTEX
const REDRAWS: u32 = 0xB; // WM_SETREDRAW
const UPDATES: u32 = 0x2 | 0x4 | 0x0002_0000; // ENM_UPDATE, ENM_SCROLL, ENM_MOUSEEVENTS
/// WS_VSCROLL, ES_MULTILINE, ES_NOHIDESEL, ES_READONLY.
const STYLE: u32 = 0x0020_0000 | 0x4 | 0x100 | 0x800;
pub const MOUSE: u32 = 0x700; // EN_MSGFILTER, in a WM_NOTIFY

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> Pointer;
}

/// CHARFORMAT2W.
#[repr(C)]
#[derive(Default)]
struct Format {
    size: u32,
    mask: u32,
    effects: u32,
    high: i32,
    up: i32,
    color: u32,
    set: u8,
    pitch: u8,
    face: [[u16; 16]; 2],
    weight: u16,
    space: i16,
    back: u32,
    language: u32,
    unused: u32,
    style: i16,
    kerning: u16,
    lines: [u8; 4],
}

/// What it tells of the mouse: MSGFILTER, which is packed to four bytes.
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct Told {
    pub window: Pointer,
    number: usize,
    pub code: u32,
    unused: u32,
    pub kind: u32,
    pub word: usize,
    pub long: isize,
}

/// The address that NOTIFY brings, as what a text field tells of the mouse; None: it is of another
/// window, or says something else.
///
/// # Safety
/// *long* is what Windows gave with a NOTIFY that is still being answered.
pub unsafe fn told(long: isize, from: Pointer) -> Option<Told> {
    let own = long as *const Told;
    // SAFETY: every NOTIFY has an NMHDR in front: the window, its number and the code. More than
    // that is only there, and only read, when the text field *from* tells of the mouse.
    unsafe {
        let (window, code) = ((&raw const (*own).window), (&raw const (*own).code));
        let is_it = window.read_unaligned() == from && code.read_unaligned() == MOUSE;
        is_it.then(|| own.read_unaligned())
    }
}

/// The handle of a text field (RICHEDIT50W) that `with` made.
pub struct Rich(pub(super) Pointer);

/// Letters in the language of that field.
fn adds(own: &mut String, text: &str) {
    for letter in text.chars() {
        match letter {
            '\\' | '{' | '}' => own.extend(['\\', letter]),
            '\n' => *own += "\\par\n",
            '\t' => *own += "\\tab ",
            ' '..='~' => own.push(letter),
            _ => {
                for half in letter.encode_utf16(&mut [0; 2]) {
                    let _ = write!(own, "\\u{}?", *half as i16);
                }
            }
        }
    }
}

/// *text* in the language of that field (RTF), with these colours.
fn written(text: &str, spans: &[Span], (theme, points): (&Theme, i32)) -> Vec<u8> {
    let is_light = theme.name == "light";
    let mut own = String::with_capacity(text.len() * 2 + 1024);
    own += r"{\rtf1\ansi\deff0{\fonttbl{\f0\fmodern Consolas;}}{\colortbl;";
    let [red, green, blue] = [0, 8, 16].map(|shift| theme.text >> shift & 0xFF);
    let _ = write!(own, r"\red{red}\green{green}\blue{blue};"); // into a String it always works
    for (_, colors) in PAINTS {
        let color = colors[usize::from(is_light)];
        let [red, green, blue] = [16, 8, 0].map(|shift| color >> shift & 0xFF);
        let _ = write!(own, r"\red{red}\green{green}\blue{blue};");
    }
    // A tab is as wide as two spaces: at eight, deep XML left no room for its text.
    let tab = points * 22;
    let _ = write!(own, "}}\\uc1\\deftab{tab}\\pard\\f0\\fs{}\\cf1 ", 2 * points);
    let mut at = 0;
    for (span, paint) in spans {
        let color = 2 + PAINTS.iter().position(|own| own.0 == *paint).unwrap_or(0);
        adds(&mut own, &text[at..span.start]);
        let _ = write!(own, "\\cf{color} ");
        adds(&mut own, &text[span.clone()]);
        own += "\\cf1 ";
        at = span.end;
    }
    adds(&mut own, &text[at..]);
    own.push('}');
    own.into_bytes()
}

impl Rich {
    pub fn make(owner: Pointer) -> Result<Self, String> {
        Self::with(owner, STYLE)
    }

    /// One that is hidden, with that *style*.
    pub fn with(owner: Pointer, style: u32) -> Result<Self, String> {
        let (library, class) = (wide("Msftedit.dll"), wide("RICHEDIT50W"));
        // SAFETY: the name ends with a 0 and lives through the call.
        let own = unsafe {
            if LoadLibraryW(library.as_ptr()).is_null() {
                return Err(crate::window::failed("the text field"));
            }
            let style = CHILD & !0x1000_0000 | style;
            makes_window(&class, "", [0, style], [0, 0, 0, 0], owner)
        };
        if own.is_null() {
            return Err(crate::window::failed("the text field"));
        }
        // SAFETY: these messages carry numbers, no address.
        unsafe {
            SendMessageW(own, LONGEST, 0, i32::MAX as isize);
            SendMessageW(own, UNDO, 0, 0);
            SendMessageW(own, TELLS, 0, UPDATES as isize);
        }
        Ok(Self(own))
    }

    pub fn window(&self) -> Pointer {
        self.0
    }

    pub fn set(&self, text: &str, spans: &[Span], theme: &Theme, letters: &Letters) {
        let mut own = written(text, spans, (theme, letters.points_of(Font::Fixed)));
        own.push(0);
        let how = [0_u32; 2]; // ST_DEFAULT, CP_ACP
        themes(self.0, if theme.name == "light" { "Explorer" } else { "DarkMode_Explorer" });
        // SAFETY: the text ends with a 0, and the SETTEXTEX and the text live through the calls;
        // the other messages carry numbers.
        unsafe {
            SendMessageW(self.0, BACK, 0, theme.field as isize);
            SendMessageW(self.0, SET_TEXT, how.as_ptr() as usize, own.as_ptr() as isize);
            // The settings of a new text are those of the field again.
            SendMessageW(self.0, TELLS, 0, UPDATES as isize);
        }
        self.selects([0, 0]);
    }

    /// The first and the last letter that are marked, counted as Windows counts them.
    pub fn selected(&self) -> [i32; 2] {
        let mut own = [0; 2];
        // SAFETY: the field writes a CHARRANGE, which is these two numbers.
        unsafe { SendMessageW(self.0, SELECTED, 0, own.as_mut_ptr() as isize) };
        own
    }

    pub fn selects(&self, own: [i32; 2]) {
        // SAFETY: the field reads a CHARRANGE, which is these two numbers, and it lives through the
        // call.
        unsafe {
            SendMessageW(self.0, SELECT, 0, own.as_ptr() as isize);
            SendMessageW(self.0, SHOW_CARET, 0, 0);
        }
    }

    pub fn letter_at(&self, x: i32, y: i32) -> i32 {
        let at = Point { x, y };
        // SAFETY: the field reads a POINTL, which `Point` is, and it lives through the call.
        unsafe { SendMessageW(self.0, LETTER_AT, 0, &raw const at as isize) as i32 }
    }

    /// Where that letter is.
    pub fn place_of(&self, letter: i32) -> Point {
        let mut at = Point::default();
        // SAFETY: the field writes a POINTL, which `Point` is, and there is one.
        unsafe { SendMessageW(self.0, PLACE_OF, &raw mut at as usize, letter as isize) };
        at
    }

    /// Format letters without moving what is marked or seen.
    fn formats(&self, all: &[[i32; 2]], (mask, effects): (u32, u32), color: u32) {
        let mut own = Format { size: size_of::<Format>() as u32, ..Format::default() };
        (own.mask, own.effects, own.back, own.color) = (mask, effects, color, color);
        let before = self.selected();
        let mut seen = Point::default();
        // SAFETY: the field writes one POINT, reads CHARRANGEs, which are two numbers each, and a
        // CHARFORMAT2W that says its own size; all of them live through the calls.
        unsafe {
            SendMessageW(self.0, REDRAWS, 0, 0);
            SendMessageW(self.0, USER + 221, 0, &raw mut seen as isize); // EM_GETSCROLLPOS
            for range in all {
                SendMessageW(self.0, SELECT, 0, range.as_ptr() as isize);
                SendMessageW(self.0, FORMAT, 1, &raw const own as isize); // SCF_SELECTION
            }
            SendMessageW(self.0, SELECT, 0, before.as_ptr() as isize);
            SendMessageW(self.0, USER + 222, 0, &raw const seen as isize); // EM_SETSCROLLPOS
            SendMessageW(self.0, REDRAWS, 1, 0);
            draws_anew(self.0, None, true);
        }
    }

    /// These have another ground now, and no others.
    pub fn marks(&self, all: &[[i32; 2]], back: u32) {
        const BACK_COLOR: u32 = 0x0400_0000; // CFM_BACKCOLOR, and as an effect: that of the field
        self.formats(&[[0, -1]], (BACK_COLOR, BACK_COLOR), 0);
        if !all.is_empty() {
            self.formats(all, (BACK_COLOR, 0), back);
        }
    }

    /// These letters have that colour.
    pub fn colors(&self, all: &[[i32; 2]], color: u32) {
        if !all.is_empty() {
            self.formats(all, (0x4000_0000, 0), color); // CFM_COLOR
        }
    }

    /// The colour behind all of it.
    pub fn back(&self, color: u32) {
        // SAFETY: the message carries a colour, no address.
        unsafe { SendMessageW(self.0, BACK, 0, color as isize) };
    }

    pub fn underlines(&self, own: [i32; 2], is_on: bool) {
        self.formats(&[own], (0x4, if is_on { 0x4 } else { 0 }), 0); // CFM_UNDERLINE
    }
}

#[cfg(test)]
mod tests {
    use super::super::colored::Paint;
    use super::super::look::THEMES;
    use super::*;

    #[test]
    fn the_shapes_are_those_of_windows() {
        assert_eq!((size_of::<Format>(), size_of::<Told>()), (116, 44));
    }

    #[test]
    fn colours_and_strange_letters_are_written() {
        let own = written("<a>\n\t{ä}", &[(1..2, Paint::Attribute)], (&THEMES[0], 9));
        let own = String::from_utf8(own).unwrap();
        assert!(own.ends_with("\\fs18\\cf1 <\\cf3 a\\cf1 >\\par\n\\tab \\{\\u228?\\}}"), "{own}");
    }
}
