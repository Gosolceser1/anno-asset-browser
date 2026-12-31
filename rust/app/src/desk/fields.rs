//! The fields that the user writes into on the pages Extract, Tools and Output. Each is a window of
//! Windows inside a `Kind::Field`; a page says where its own are, and the others are hidden.
use std::cell::Cell;
use std::ptr::{null, null_mut};

use super::look::{Font, Letters, THEMES, Theme};
use super::rich::Rich;
use crate::system::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    SaveTo,
    Folders,
    LeaveOut,
    Types,
    LeaveOutTypes,
    Archives,
    /// What the jobs say, and the files that they wrote: only to read.
    Messages,
    Files,
    Find,
    /// Looks for words in the text on show.
    InText,
    /// On the page Tools: a part of a name, and the path of a file.
    FindFile,
    Layers,
    /// Searches the list of parts.
    Parts,
    /// The line for a terminal at the foot of the Extract page: only to read and to mark.
    Command,
    /// The Details of the list of parts: only to read and to mark, as in the Python window.
    Facts,
}

const ALL: [Field; 15] = [
    Field::SaveTo,
    Field::Folders,
    Field::LeaveOut,
    Field::Types,
    Field::LeaveOutTypes,
    Field::Archives,
    Field::Messages,
    Field::Files,
    Field::Find,
    Field::InText,
    Field::FindFile,
    Field::Layers,
    Field::Parts,
    Field::Command,
    Field::Facts,
];
const LINES: u32 = 0x4 | 0x40 | 0x100 | 0x0020_0000; // ES_MULTILINE, AUTOVSCROLL, NOHIDESEL, VSCROLL
const WRITES_LINES: u32 = 0x1000; // ES_WANTRETURN
/// A long line stays one line and moves along, as in the Python window; it is not broken.
const ALONG: u32 = 0x80; // ES_AUTOHSCROLL
const SIDEWAYS: u32 = 0x0010_0000 | 0x80; // WS_HSCROLL, ES_AUTOHSCROLL
/// Lines that go on in the next one, without a bar: the wheel moves them.
const WRAPPED: u32 = 0x4 | 0x40; // ES_MULTILINE, ES_AUTOVSCROLL
const SCROLL_LINES: u32 = 0xB6; // EM_LINESCROLL
const ONLY_READ: u32 = 0x800 | SIDEWAYS; // ES_READONLY
const SET_LIMIT: u32 = 0xC5; // EM_SETLIMITTEXT
const SELECTED: u32 = 0xB0; // EM_GETSEL
const SHOW_SELECTED: u32 = 0xB7; // EM_SCROLLCARET

#[link(name = "uxtheme")]
unsafe extern "system" {
    fn SetWindowTheme(window: Pointer, name: *const u16, of: *const u16) -> i32;
}

/// The *window* looks as those of Windows with that *name* do ("DarkMode_Explorer").
pub fn themes(window: Pointer, name: &str) {
    let name = wide(name);
    // SAFETY: the name ends with a 0 and lives through the call; null is allowed for the parts.
    unsafe { SetWindowTheme(window, name.as_ptr(), null()) };
}

#[link(name = "user32")]
unsafe extern "system" {}

impl Field {
    fn style(self) -> u32 {
        match self {
            Self::Folders | Self::LeaveOut => EDIT | LINES | WRITES_LINES | ALONG,
            Self::Messages | Self::Files => EDIT | LINES | ONLY_READ,
            Self::Command => EDIT | ALONG | 0x800, // ES_READONLY
            Self::Facts => EDIT | WRAPPED | 0x800,
            _ => EDIT,
        }
    }

    /// By the name that it has here.
    pub fn named(name: &str) -> Option<Self> {
        ALL.into_iter().find(|own| format!("{own:?}") == name)
    }

    fn has_lines(self) -> bool {
        self.style() & LINES == LINES
    }

    fn hint(self) -> &'static str {
        match self {
            Self::Types => "dds,cfg,rdm",
            Self::Parts => "Search parts",
            Self::InText => "Find in this text (Ctrl+F)",
            _ => "",
        }
    }
}

pub struct Fields([Cell<Pointer>; ALL.len()], Cell<&'static Theme>);

/// Whether a line of a job tells of something that went wrong (`_log_line_tag` of
/// app/anno_rda_gui.py): true, an error; false, a warning.
fn is_error(line: &str) -> Option<bool> {
    let low = line.to_lowercase();
    if low.contains("error") || low.contains("exception") {
        return Some(true);
    }
    let warns = low.contains("warning") || low.contains(" warn ") || low.starts_with("warn");
    warns.then_some(false)
}

/// The letters of these lines, as a field with colours counts them.
fn lines_that(text: &str, wanted: bool) -> Vec<[i32; 2]> {
    let mut at = 0;
    let place = |line: &str| {
        let from = at;
        at += line.encode_utf16().count() as i32 + 1;
        (is_error(line) == Some(wanted)).then_some([from, at - 1])
    };
    text.split('\n').filter_map(place).collect()
}

const LONGEST: i32 = 400_000; // letters of a list that grows
const REPLACE: u32 = 0xC2; // EM_REPLACESEL
const SCROLL: u32 = 0x115; // WM_VSCROLL
const TO_BEGIN: usize = 6; // SB_TOP
const TO_END: usize = 7; // SB_BOTTOM

impl Fields {
    pub fn new() -> Self {
        Self(ALL.map(|_| Cell::new(null_mut())), Cell::new(&THEMES[0]))
    }

    /// Make them inside the *owner*, hidden.
    pub fn make(&self, owner: Pointer) -> Result<(), String> {
        ALL.into_iter().try_for_each(|own| self.makes(own, owner, own.style()))
    }

    fn makes(&self, field: Field, owner: Pointer, style: u32) -> Result<(), String> {
        if field == Field::Messages {
            self.0[field as usize].set(Rich::with(owner, style)?.window());
            return Ok(());
        }
        let class = wide("EDIT");
        let style = CHILD & !0x1000_0000 | style; // without WS_VISIBLE
        let made = makes_window(&class, "", [0, style], [0, 0, 0, 0], owner);
        if made.is_null() {
            return Err(crate::window::failed("a field"));
        }
        self.0[field as usize].set(made);
        // SAFETY: the message carries a number, no address.
        unsafe {
            SendMessageW(made, SET_LIMIT, 0, 0); // as much as there is
            if !field.hint().is_empty() {
                hints(made, field.hint());
            }
        }
        Ok(())
    }

    /// Long lines of what the jobs say go on in the next one, or not. Windows takes this only when
    /// a field is made: so they are made anew, with what is in them. `letter` and `paint` follow.
    pub fn wraps(&self, owner: Pointer, wraps: bool) -> Result<(), String> {
        for field in [Field::Messages, Field::Files] {
            let (before, text) = (self.window(field), self.text(field));
            let style = field.style() & if wraps { !SIDEWAYS } else { u32::MAX };
            self.makes(field, owner, style)?;
            self.set(field, &text);
            DestroyWindow(before);
        }
        Ok(())
    }

    pub fn window(&self, field: Field) -> Pointer {
        self.0[field as usize].get()
    }

    /// Which one that window is.
    pub fn of(&self, window: Pointer) -> Option<Field> {
        ALL.into_iter().find(|&own| self.window(own) == window)
    }

    pub fn letter(&self, letters: &Letters) {
        for field in ALL {
            let font = if field.has_lines() { Font::Fixed } else { Font::Usual };
            let font = letters.font(font) as usize;
            gives_font(self.window(field), font as Pointer);
        }
    }

    /// Their bars to scroll with have the colours of the theme.
    pub fn paint(&self, theme: &'static Theme) {
        self.1.set(theme);
        self.colors();
        let name = if theme.name == "light" { "Explorer" } else { "DarkMode_Explorer" };
        for own in &self.0 {
            themes(own.get(), name);
            draws_anew(own.get(), None, true);
        }
    }

    /// Errors and warnings of the jobs stand out.
    fn colors(&self) {
        let (own, theme) = (Rich(self.window(Field::Messages)), self.1.get());
        let text = self.text(Field::Messages);
        own.back(theme.field);
        own.colors(&[[0, -1]], theme.text);
        if text.starts_with("$ ") {
            let end = text.find(['\r', '\n']).unwrap_or(text.len());
            own.colors(&[[0, text[..end].encode_utf16().count() as i32]], theme.soft);
        }
        own.colors(&lines_that(&text, false), theme.warns);
        own.colors(&lines_that(&text, true), theme.fails);
    }

    /// These are to be seen, in the frames at these places, and no others.
    pub fn lay(&self, seen: &[(Field, Rect)], letters: &Letters, owner: Pointer) {
        for field in ALL {
            let window = self.window(field);
            let Some((_, frame)) = seen.iter().find(|own| own.0 == field) else {
                if GetFocus() == window {
                    SetFocus(owner); // what is hidden must not get the keys
                }
                ShowWindow(window, 0);
                continue;
            };
            let up = if field.has_lines() {
                2
            } else if field == Field::Facts {
                5
            } else {
                ((frame.bottom - frame.top - letters.line) / 2).max(1)
            };
            let right = frame.right - if field.has_lines() { 2 } else { 7 };
            let (left, top) = (frame.left + 7, frame.top + up);
            let (across, high) = ((right - left).max(0), (frame.bottom - up - top).max(0));
            SetWindowPos(window, null_mut(), left, top, across, high, NO_ACTIVATE_NO_ORDER);
            ShowWindow(window, 4); // SW_SHOWNOACTIVATE
        }
    }

    /// Move the lines of it by so many, as the wheel does.
    pub fn scrolls(&self, field: Field, by: isize) {
        // SAFETY: the message carries a number, no address.
        unsafe { SendMessageW(self.window(field), SCROLL_LINES, 0, by) };
    }

    fn letters_of(&self, field: Field) -> Vec<u16> {
        let mut text = letters_in(self.window(field));
        if field == Field::Messages {
            text.retain(|&own| own != u16::from(b'\r')); // it counts one letter for the end of a line
        }
        text
    }

    pub fn text(&self, field: Field) -> String {
        String::from_utf16_lossy(&self.letters_of(field)).replace("\r\n", "\n")
    }

    /// The lines in it that say something.
    pub fn lines(&self, field: Field) -> Vec<String> {
        let text = self.text(field);
        text.lines().map(str::trim).filter(|own| !own.is_empty()).map(String::from).collect()
    }

    pub fn set(&self, field: Field, text: &str) {
        labels(self.window(field), &text.replace('\n', "\r\n"));
        if field == Field::Messages {
            self.colors();
        }
    }

    /// What stands grey in it while it is empty.
    pub fn hints(&self, field: Field, text: &str) {
        hints(self.window(field), text);
    }

    /// Write *lines* under what stands in it, and begin anew when that is too long to be read.
    pub fn adds(&self, field: Field, lines: &str) {
        let window = self.window(field);
        if GetWindowTextLengthW(window) > LONGEST {
            self.set(field, "");
        }
        let text = wide(&format!("{lines}\n").replace('\n', "\r\n"));
        let end = GetWindowTextLengthW(window);
        marks_letters(window, end as usize, end as isize);
        // The field with colours counts another way: where that is it knows itself.
        let messages = (field == Field::Messages).then_some(Rich(window));
        let at = messages.as_ref().map_or(0, |own| own.selected()[0]);
        // SAFETY: the text ends with a 0 and lives through the call, which copies it.
        unsafe { SendMessageW(window, REPLACE, 0, text.as_ptr() as isize) };
        let Some(own) = messages else { return };
        let theme = self.1.get();
        let after = |mut all: Vec<[i32; 2]>| {
            all.iter_mut().flatten().for_each(|own| *own += at);
            all
        };
        own.colors(&[[at, i32::MAX]], theme.text); // else it would go on in that of the last line
        own.colors(&after(lines_that(lines, false)), theme.warns);
        own.colors(&after(lines_that(lines, true)), theme.fails);
        // SAFETY: the message carries a number, no address.
        unsafe { SendMessageW(window, SCROLL, TO_END, 0) };
    }

    /// Its first line is to be seen.
    pub fn shows_begin(&self, field: Field) {
        // SAFETY: the message carries a number, no address.
        unsafe { SendMessageW(self.window(field), SCROLL, TO_BEGIN, 0) };
    }

    pub fn takes_keys(&self, field: Field) {
        SetFocus(self.window(field));
        self.select_all(field);
    }

    /// The keys go to the field that comes after *from* on the *owner*, or before it: line by line
    /// and from the left. All that can be written in counts, also what is not among these.
    pub fn goes_on(owner: Pointer, from: Pointer, back: bool) {
        let (class, mut own, mut all) = (wide("EDIT"), null_mut(), Vec::new());
        loop {
            // SAFETY: the name of the class ends with a 0 and lives through the call; null: any
            // title.
            own = unsafe { FindWindowExW(owner, own, class.as_ptr(), null()) };
            if own.is_null() {
                break;
            }
            let mut place = Rect::default();
            if is_seen(own) && GetWindowRect(own, &mut place) != 0 {
                all.push((place.top, place.left, own));
            }
        }
        all.sort_unstable();
        let Some(at) = all.iter().position(|own| own.2 == from) else { return };
        let next = if back { at + all.len() - 1 } else { at + 1 } % all.len();
        SetFocus(all[next].2);
        marks_letters(all[next].2, 0, -1);
    }

    pub fn select_all(&self, field: Field) {
        marks_letters(self.window(field), 0, -1);
    }

    /// In which line the mark begins, from 0; None: there is no such field.
    pub fn line_of_mark(&self, field: Field) -> Option<usize> {
        let window = self.window(field);
        if window.is_null() {
            return None;
        }
        let (mut from, mut to) = (0_u32, 0_u32);
        // SAFETY: the field writes two numbers of 32 bits, and there are two.
        unsafe {
            SendMessageW(window, SELECTED, &raw mut from as usize, &raw mut to as isize);
        }
        let text = self.letters_of(field);
        let before = &text[..text.len().min(from as usize)];
        Some(before.iter().filter(|&&own| own == u16::from(b'\n')).count())
    }

    /// Select where *what* stands next in *field*, and begin again at its top: the number of its line.
    pub fn finds(&self, field: Field, what: &str) -> Option<usize> {
        let small = |own: &[u16]| String::from_utf16_lossy(own).to_lowercase();
        let (text, what) = (self.letters_of(field), what.to_lowercase());
        if what.is_empty() {
            return None;
        }
        let (mut from, mut to) = (0_u32, 0_u32);
        let window = self.window(field);
        // SAFETY: the field writes two numbers of 32 bits, and there are two.
        unsafe {
            SendMessageW(window, SELECTED, &raw mut from as usize, &raw mut to as isize);
        }
        let to = (to as usize).min(text.len());
        let next = |part: &[u16], after: usize| {
            let part = small(part);
            let at = part.find(&what)?;
            Some(after + part[..at].encode_utf16().count())
        };
        let at = next(&text[to..], to).or_else(|| next(&text, 0))?;
        let end = at + what.encode_utf16().count();
        // SAFETY: the message carries nothing.
        unsafe {
            marks_letters(window, at, end as isize);
            SendMessageW(window, SHOW_SELECTED, 0, 0);
        }
        Some(1 + text[..at].iter().filter(|&&own| own == u16::from(b'\n')).count())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_and_warnings_are_found_by_their_words() {
        let text = "write\nWarning: \u{e4}\nerror: no\nwarnt\na warn b";
        assert_eq!(lines_that(text, true), [[17, 26]]);
        assert_eq!(lines_that(text, false), [[6, 16], [27, 32], [33, 41]]);
    }
}
