//! A window for a long report, to scroll, to search and to copy from: app/report_dialog.py with
//! the search bar of app/text_find.py.
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

use super::colored::{Paint, Span};
use super::does::Does;
use super::list::thousands;
use super::look::{Font, Letters, Theme};
use super::part::{Brush, Kind, Part, Side, holds};
use super::popup::class;
use super::rich::Rich;
use super::text_of;
use super::texts::{MARKED, places};
use crate::system::*;
use crate::tour;
use crate::window::failed;

const LARGE: [i32; 2] = [760, 520]; // at 100 %
const LEAST: [i32; 2] = [500, 320];
const AROUND: i32 = 10;
const STATIC_COLORS: u32 = 0x138; // WM_CTLCOLORSTATIC
const EDIT_COLORS: u32 = 0x133; // WM_CTLCOLOREDIT
const HINT_TEXT: u32 = 0x1501; // EM_SETCUEBANNER
const SELECT: u32 = 0xB1; // EM_SETSEL
const COMMAND: u32 = 0x111;
const CHANGED: usize = 0x300; // EN_CHANGE
const GONE: u32 = 0x82; // WM_NCDESTROY
/// A key for this window or one inside it: which, and whether Shift and Ctrl are down.
const KEY: u32 = 0x8010;
const COPIED: usize = 1; // the timer that puts the word on the button back
const COPIED_MS: u32 = 1200;
const ENTER: usize = 0x0D;
const ESCAPE: usize = 0x1B;
const F3: usize = 0x72;

/// A button of this window is no action of the main one: only that it can be pressed counts.
const USED: Option<Does> = Some(Does::Info);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Act {
    Copy,
    Opens,
    Folder,
    Close,
    Steps(bool),
}

struct Paper {
    window: Pointer,
    rich: Rich,
    field: Pointer,
    text: String,
    file: Option<PathBuf>,
    look: (&'static Theme, Letters),
    parts: RefCell<Vec<(Part, Option<Act>)>>,
    near: Cell<Option<usize>>,
    is_copied: Cell<bool>,
    problem: RefCell<String>,
    found: RefCell<Vec<[i32; 2]>>,
    at: Cell<usize>,
}

/// The colour of each line: the first says how it went or what it is, one that is not indented
/// after an empty one is a title, and "(...)" explains.
fn spans(text: &str, has_verdict: bool) -> Vec<Span> {
    let (mut own, mut from, mut before) = (Vec::new(), 0, "");
    for (number, line) in text.split('\n').enumerate() {
        let short = line.trim();
        let paint = match number {
            0 if !has_verdict => Some(Paint::Tag),
            0 if line.starts_with("OK") => Some(Paint::Attribute),
            0 => Some(Paint::Quoted),
            _ if short.is_empty() => None,
            _ if short.starts_with('(') && short.ends_with(')') => Some(Paint::About),
            _ if number > 2 && before.trim().is_empty() && !line.starts_with(' ') => {
                Some(Paint::Tag)
            }
            _ => None,
        };
        own.extend(paint.filter(|_| !line.is_empty()).map(|own| (from..from + line.len(), own)));
        from += line.len() + 1;
        before = line;
    }
    own
}

/// Show *text* over the *owner* until the user shuts it; *file*: where it was saved.
pub fn show(
    owner: Pointer,
    (theme, letters): (&'static Theme, Letters),
    (title, text): (&str, &str),
    (file, has_verdict): (Option<&Path>, bool),
) -> Result<(), String> {
    let class = class("AnnoPaper", answers);
    let mut text = text.trim_end().replace('\r', "");
    if let Some(file) = file {
        text += &format!("\n\nSaved:\n  {}", file.display());
    }
    unsafe {
        let mut place = Rect::default();
        GetWindowRect(owner, &mut place);
        let over = [place.right - place.left, place.bottom - place.top];
        let size = [0, 1].map(|at| letters.scaled(LARGE[at]).min((over[at] - 80).max(LEAST[at])));
        let left = (place.left + place.right - size[0]) / 2;
        let top = (place.top + place.bottom - size[1]) / 2;
        let (title, none, module) = (wide(title), null_mut(), GetModuleHandleW(null()));
        let own = CreateWindowExW(
            0,
            class.as_ptr(),
            title.as_ptr(),
            OVERLAPPED,
            left,
            top,
            size[0],
            size[1],
            owner,
            none,
            module,
            none,
        );
        if own.is_null() {
            return Err(failed("the window of a report"));
        }
        let edit = wide("EDIT");
        let style = CHILD | 0x80; // ES_AUTOHSCROLL
        let field =
            CreateWindowExW(0, edit.as_ptr(), null(), style, 0, 0, 0, 0, own, none, module, none);
        let rich = match Rich::make(own) {
            Ok(rich) if !field.is_null() => rich,
            _ => {
                DestroyWindow(own);
                return Err(failed("the text of a report"));
            }
        };
        let is_dark = i32::from(theme.name != "light");
        DwmSetWindowAttribute(own, DARK_TITLE, (&raw const is_dark).cast(), 4);
        SendMessageW(field, SET_FONT, letters.font(Font::Usual) as usize, 0);
        let hint = wide("Find in this text (Ctrl+F)");
        SendMessageW(field, HINT_TEXT, 1, hint.as_ptr() as isize);
        rich.set(&text, &spans(&text, has_verdict), theme, &letters);
        ShowWindow(rich.window(), SHOWN);
        let state = Box::into_raw(Box::new(Paper {
            window: own,
            rich,
            field,
            text,
            file: file.map(Path::to_path_buf),
            look: (theme, letters),
            parts: RefCell::default(),
            near: Cell::default(),
            is_copied: Cell::default(),
            problem: RefCell::default(),
            found: RefCell::default(),
            at: Cell::default(),
        }));
        SetWindowLongPtrW(own, USER_DATA, state as isize);
        if let Some(own) = state.as_ref() {
            own.lay();
        }
        ShowWindow(own, SHOWN);
        SetFocus(own);
    }
    Ok(())
}

/// A key that came to a window inside *root*: whether that was a report, and it is done.
pub fn takes(root: Pointer, key: usize, held: [bool; 2]) -> bool {
    let mut name = [0; 16];
    let long = unsafe { GetClassNameW(root, name.as_mut_ptr(), 16) }.max(0) as usize;
    let is_one = String::from_utf16_lossy(&name[..long]) == "AnnoPaper";
    let held = isize::from(held[0]) | isize::from(held[1]) << 1;
    is_one && unsafe { SendMessageW(root, KEY, key, held) } == 1
}

impl Paper {
    /// The words of the search, its buttons, and those at the foot.
    fn lay(&self) {
        let (theme, letters) = (self.look.0, &self.look.1);
        let mut whole = Rect::default();
        unsafe { GetClientRect(self.window, &mut whole) };
        let (left, right) = (AROUND, whole.right - AROUND);
        let mut parts = Vec::new();
        let foot = Rect {
            left,
            right,
            top: whole.bottom - AROUND - letters.high,
            bottom: whole.bottom - AROUND,
        };
        let wide_of = |text: &str| letters.wide(text, Font::Usual) + 22;
        let label = |color| Kind::Label(Font::Usual, color, Side::Left);
        let copy = if self.is_copied.get() { "Copied" } else { "Copy all" };
        let mut buttons = vec![(copy, Act::Copy)];
        if self.file.is_some() {
            buttons.extend([("Open report", Act::Opens), ("Open folder", Act::Folder)]);
        }
        let mut at = left;
        for (text, act) in buttons {
            let end = at + wide_of(text).max(wide_of("Copy all"));
            parts.push((
                Part::new(Rect { left: at, right: end, ..foot }, Kind::Button, text, USED),
                Some(act),
            ));
            at = end + 6;
        }
        let close = right - wide_of("Close");
        parts.push((
            Part::new(Rect { left: close, ..foot }, Kind::Button, "Close", USED),
            Some(Act::Close),
        ));
        let place = Rect { left: at + 8, right: close - 8, ..foot };
        parts.push((
            Part::new(place, label(theme.warns), self.problem.borrow().as_str(), None),
            None,
        ));

        let bar = Rect { top: foot.top - letters.high - AROUND, bottom: foot.top - AROUND, ..foot };
        let across = 28 * letters.wide("0", Font::Usual) + 12;
        let frame = Rect { right: left + across, ..bar };
        parts.push((Part::new(frame, Kind::Field, "", None), None));
        let mut at = frame.right + 4;
        for (text, is_next) in [("‹", false), ("›", true)] {
            let end = at + letters.high;
            let part = Part::new(Rect { left: at, right: end, ..bar }, Kind::Button, text, USED);
            parts.push((part, Some(Act::Steps(is_next))));
            at = end + 4;
        }
        let many = self.text.split('\n').count();
        let lines = format!("{} line{}", thousands(many), if many == 1 { "" } else { "s" });
        let end = right - wide_of(&lines);
        parts.push((Part::new(Rect { left: end, ..bar }, label(theme.soft), lines, None), None));
        let place = Rect { left: at + 6, right: end, ..bar };
        parts.push((Part::new(place, label(theme.soft), self.count(), None), None));
        self.parts.replace(parts);
        let text = self.rich.window();
        let inset = (letters.high - letters.line) / 2;
        unsafe {
            let (wide, high) = (across - 12, letters.line);
            let top = bar.top + inset;
            SetWindowPos(self.field, null_mut(), left + 6, top, wide, high, NO_ACTIVATE_NO_ORDER);
            let (wide, high) = (right - left - 2, bar.top - 2 * AROUND - 2);
            let corner = AROUND + 1;
            SetWindowPos(text, null_mut(), corner, corner, wide, high, NO_ACTIVATE_NO_ORDER);
            InvalidateRect(self.window, null(), 0);
        }
    }

    fn count(&self) -> String {
        let many = self.found.borrow().len();
        match many {
            0 if text_of(self.field).is_empty() => String::new(),
            0 => "Not found".into(),
            _ => format!("{} of {}", thousands(self.at.get() + 1), thousands(many)),
        }
    }

    fn draw(&self, device: Pointer, whole: Rect) {
        let (theme, letters) = (self.look.0, &self.look.1);
        let brush = Brush { device, theme, letters };
        brush.fill(whole, theme.back);
        let parts = self.parts.borrow();
        for (number, (part, _)) in parts.iter().enumerate() {
            brush.draw(part, self.near.get() == Some(number));
        }
        // Around the text; it stands over the search bar.
        let bar = parts.iter().find(|own| own.0.kind == Kind::Field).map(|own| own.0.place);
        let bottom = bar.map_or(whole.bottom, |own| own.top) - AROUND + 1;
        let (left, right) = (AROUND, whole.right - AROUND);
        brush.edge(Rect { left, top: AROUND, right, bottom }, theme.line);
    }

    fn part_at(&self, x: i32, y: i32) -> Option<usize> {
        let parts = self.parts.borrow();
        parts.iter().position(|own| own.1.is_some() && holds(&own.0.place, x, y))
    }

    fn does(&self, act: Act) {
        let path = self.file.as_deref();
        let opened = match act {
            Act::Copy => {
                crate::saved::text_to_clipboard(self.window, &self.text);
                self.is_copied.set(true);
                unsafe { SetTimer(self.window, COPIED, COPIED_MS, null()) };
                None
            }
            Act::Opens => path,
            Act::Folder => path.and_then(Path::parent),
            Act::Steps(is_next) => return self.steps(is_next),
            Act::Close => {
                unsafe { PostMessageW(self.window, CLOSE, 0, 0) };
                return;
            }
        };
        let is_told = |own: &&Path| !tour::instead("opens", &own.display().to_string());
        if let Some(path) = opened.filter(is_told) {
            let (how, name) = (wide("open"), wide(&path.display().to_string()));
            let (name, none) = (name.as_ptr(), null());
            let done = unsafe { ShellExecuteW(self.window, how.as_ptr(), name, none, none, SHOWN) };
            // Up to 32 it is the number of an error.
            let is_bad = done as usize <= 32;
            let said =
                if is_bad { format!("Could not open {}", path.display()) } else { String::new() };
            self.problem.replace(said);
        }
        self.lay();
    }

    fn finds(&self) {
        let long = |text: &str| text.encode_utf16().count() as i32;
        let (mut found, mut seen, mut at) = (Vec::new(), 0, 0);
        for own in places(&self.text, &text_of(self.field)) {
            at += long(&self.text[seen..own.start]);
            let to = at + long(&self.text[own.clone()]);
            found.push([at, to]);
            (seen, at) = (own.end, to);
        }
        self.rich.marks(&found[..found.len().min(MARKED)], self.look.0.near);
        if let Some(&first) = found.first() {
            self.rich.selects(first);
        }
        self.found.replace(found);
        self.at.set(0);
        self.lay();
    }

    fn steps(&self, is_next: bool) {
        let many = self.found.borrow().len();
        if many > 0 {
            self.at.set((self.at.get() + if is_next { 1 } else { many - 1 }) % many);
            self.rich.selects(self.found.borrow()[self.at.get()]);
            self.lay();
        }
    }

    /// Whether that key was for this window.
    fn key(&self, key: usize, [is_shift, is_control]: [bool; 2]) -> bool {
        let writes = unsafe { GetFocus() } == self.field;
        match key {
            _ if is_control && key == usize::from(b'F') => unsafe {
                SetFocus(self.field);
                SendMessageW(self.field, SELECT, 0, -1);
            },
            ENTER if writes => self.steps(!is_shift),
            F3 => self.steps(!is_shift),
            ESCAPE if writes && !text_of(self.field).is_empty() => unsafe {
                SetWindowTextW(self.field, wide("").as_ptr());
                SetFocus(self.rich.window());
            },
            ESCAPE => self.does(Act::Close),
            _ => return false,
        }
        true
    }

    fn paints_field(&self, device: Pointer) -> isize {
        let theme = self.look.0;
        unsafe {
            SetTextColor(device, theme.text);
            SetBkColor(device, theme.field);
            SetDCBrushColor(device, theme.field);
            GetStockObject(DEVICE_BRUSH) as isize
        }
    }
}

unsafe extern "system" fn answers(window: Pointer, kind: u32, word: usize, long: isize) -> isize {
    unsafe {
        let at = GetWindowLongPtrW(window, USER_DATA) as *mut Paper;
        let Some(own) = at.as_ref() else { return DefWindowProcW(window, kind, word, long) };
        let (x, y) = (i32::from(long as u16 as i16), i32::from((long >> 16) as u16 as i16));
        match kind {
            crate::system::SIZE => own.lay(),
            STATIC_COLORS | EDIT_COLORS => return own.paints_field(word as Pointer),
            PAINT => paints(window, |device, whole| own.draw(device, whole)),
            PAINT_BACKGROUND => return 1,
            KEY => return own.key(word, [long & 1 != 0, long & 2 != 0]).into(),
            COMMAND if word >> 16 == CHANGED && long as Pointer == own.field => own.finds(),
            TIMER if word == COPIED => {
                KillTimer(window, COPIED);
                own.is_copied.set(false);
                own.lay();
            }
            MOUSE_MOVE => {
                let near = own.part_at(x, y);
                if own.near.replace(near) != near {
                    InvalidateRect(window, null(), 0);
                }
            }
            LEFT_UP => {
                let act = own.part_at(x, y).and_then(|at| own.parts.borrow()[at].1);
                if let Some(act) = act {
                    own.does(act);
                }
            }
            CLOSE => {
                DestroyWindow(window);
            }
            GONE => {
                SetWindowLongPtrW(window, USER_DATA, 0);
                drop(Box::from_raw(at));
            }
            _ => return DefWindowProcW(window, kind, word, long),
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_of_a_report_have_their_colours() {
        let text = "OK all is there\n\nfiles 3\nmore\n\nTextures\n  (what they are)\n  one";
        let own: Vec<_> =
            spans(text, true).into_iter().map(|(at, paint)| (&text[at], paint)).collect();
        let wanted = [
            ("OK all is there", Paint::Attribute),
            ("Textures", Paint::Tag),
            ("  (what they are)", Paint::About),
        ];
        assert!(own == wanted);
        assert!(spans("2 are missing", true)[0].1 == Paint::Quoted);
        assert!(spans("What slows it down", false)[0].1 == Paint::Tag);
    }
}
