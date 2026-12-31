//! One line over the picture: what a switch shows, for some seconds, or how the pictures come
//! (_flash_hint in app/mesh_viewer.py, app/speed_line.py). A window of its own; a click goes
//! through it.
use std::cell::{Cell, RefCell};
use std::ptr::null_mut;

use super::look::{Font, Letters, Theme};
use super::part::{Brush, Side};
use super::popup::class;
use crate::system::*;
use crate::window::failed;

const EDGE: i32 = 12; // to the corner of the picture
const ASIDE: i32 = 8; // around the letters
const ABOVE: i32 = 4;
const HIT_TEST: u32 = 0x84;
const THROUGH: isize = -1; // HTTRANSPARENT

pub struct Note {
    window: Cell<Pointer>,
    text: RefCell<String>,
    /// The same as it stands there: a long one goes on below.
    lines: RefCell<Vec<String>>,
    look: RefCell<Option<(&'static Theme, Letters)>>,
    /// It stands in the right corner, not in the left one.
    is_right: bool,
}

impl Note {
    pub fn new(is_right: bool) -> Self {
        let (window, text) = (Cell::new(null_mut()), RefCell::default());
        Self { window, text, lines: RefCell::default(), look: RefCell::default(), is_right }
    }

    /// Makes its window; this note must stay where it is as long as that is there.
    pub fn make(&self, owner: Pointer) -> Result<(), String> {
        let class = class("AnnoNote", answers);
        {
            let style = CHILD & !0x1000_0000; // not to be seen yet
            let own = makes_window(&class, "", [0, style], [0, 0, 0, 0], owner);
            if own.is_null() {
                return Err(failed("a line over the picture"));
            }
            keeps_state(own, &raw const *self);
            self.window.set(own);
        }
        Ok(())
    }

    pub fn is_empty(&self) -> bool {
        self.text.borrow().is_empty()
    }

    /// What it says from now on, "": nothing. `lay` shows it.
    pub fn says(&self, text: &str) {
        text.clone_into(&mut self.text.borrow_mut());
    }

    /// Its place in the *picture*; that is empty: there is none.
    pub fn lay(&self, (theme, letters): (&'static Theme, Letters), picture: Rect) {
        let room = picture.right - picture.left - 2 * EDGE;
        if self.text.borrow().is_empty() || room <= 0 {
            ShowWindow(self.window.get(), 0);
            return;
        }
        let lines = broken(&self.text.borrow(), room - 2 * ASIDE - 2, &letters);
        let most = lines.iter().map(|own| letters.wide(own, Font::Usual)).max().unwrap_or(0);
        let across = (most + 2 * ASIDE + 2).min(room);
        let high = lines.len() as i32 * letters.line + 2 * ABOVE;
        self.lines.replace(lines);
        let left = if self.is_right { picture.right - EDGE - across } else { picture.left + EDGE };
        self.look.replace(Some((theme, letters)));
        {
            let (window, top) = (self.window.get(), picture.top + EDGE);
            SetWindowPos(window, null_mut(), left, top, across, high, 0x10); // SWP_NOACTIVATE
            ShowWindow(window, 4); // SW_SHOWNOACTIVATE
            draws_anew(window, None, false);
        }
    }

    /// It stands over that place of the bar below, its middle at *x*; nothing to say: it is gone.
    pub fn stands_over(&self, (theme, letters): (&'static Theme, Letters), x: i32, bar: Rect) {
        if self.text.borrow().is_empty() {
            ShowWindow(self.window.get(), 0);
            return;
        }
        self.lines.replace(vec![self.text.borrow().clone()]);
        let across = letters.wide(&self.text.borrow(), Font::Usual) + 2 * ASIDE + 2;
        let high = letters.line + 2 * ABOVE;
        self.look.replace(Some((theme, letters)));
        {
            let (window, left) = (self.window.get(), x - across / 2);
            SetWindowPos(
                window,
                null_mut(),
                left.max(0),
                bar.top - high - ABOVE,
                across,
                high,
                0x10,
            );
            ShowWindow(window, 4);
            draws_anew(window, None, false);
        }
    }

    fn draw(&self, device: Pointer, whole: Rect) {
        if let Some((theme, letters)) = &*self.look.borrow() {
            let brush = Brush { device, theme, letters };
            brush.frame(whole, theme.line, theme.panel);
            for (number, own) in self.lines.borrow().iter().enumerate() {
                let top = ABOVE + number as i32 * letters.line;
                let (right, bottom) = (whole.right - 2, top + letters.line);
                let inside = Rect { left: ASIDE, top, right, bottom };
                brush.text(own, inside, Font::Usual, theme.text, Side::Left);
            }
        }
    }
}

/// The lines of *text*: one, as it is, where it has room.
fn broken(text: &str, room: i32, letters: &Letters) -> Vec<String> {
    if letters.wide(text, Font::Usual) <= room {
        return vec![text.into()];
    }
    letters.lines(text, room)
}

impl Drop for Note {
    fn drop(&mut self) {
        forgets_state(self.window.get());
    }
}

/// # Safety
/// Only Windows calls it, with its messages for a window that keeps a `Note` or nothing.
unsafe extern "system" fn answers(window: Pointer, kind: u32, word: usize, long: isize) -> isize {
    // SAFETY: `make` gives the address of a note that stays where it is, and `drop` takes it back.
    // What this does not answer goes on to Windows as it came.
    unsafe {
        let own = state_of::<Note>(window);
        match (own, kind) {
            (Some(own), PAINT) => paints(window, |device, whole| own.draw(device, whole)),
            (Some(_), PAINT_BACKGROUND) => return 1,
            (_, HIT_TEST) => return THROUGH,
            _ => return DefWindowProcW(window, kind, word, long),
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_note_goes_on_below() {
        let letters = Letters::new(96, false);
        let text = "Night   ·   its lamps are lit now and no effect of it was left out";
        assert_eq!(broken(text, 2000, &letters), [text]);
        let all = broken(text, 150, &letters);
        assert!(all.len() > 1 && all.iter().all(|own| letters.wide(own, Font::Usual) <= 150));
        let words = |own: &str| own.split_whitespace().map(String::from).collect::<Vec<_>>();
        assert_eq!(words(&all.join(" ")), words(text));
    }
}
