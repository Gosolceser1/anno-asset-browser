//! Full screen: the bar of the player lies over the picture and goes away while the mouse rests,
//! as in a video player. The twin of app/auto_hide_bar.py.
use std::cell::Cell;
use std::ptr::null_mut;
use std::sync::atomic::Ordering;
use std::time::Instant;

use crate::system::*;
use crate::window::RESTS;

const REST_SECONDS: f32 = 2.5;
pub const CHECK_MS: u32 = 150;
/// So many of the lowest rows of the screen the picture leaves free in full screen. A graphics
/// driver takes an OpenGL window that covers a screen exactly as exclusive full screen: it takes
/// the screen away from Windows and gives it back at each change (into full screen, out of it,
/// the bar that comes and goes), and the screen is black for that moment. This is the window's
/// own doing, no rule of a game.
const FREE_ROWS: i32 = 1;

/// What the picture gets of the *inside* of the window in full screen.
pub fn picture_of(inside: Rect) -> Rect {
    Rect { bottom: inside.bottom - FREE_ROWS, ..inside }
}

/// Whether the bar is there, and since when the mouse stands where it is.
pub struct Rests {
    pub sees_bar: Cell<bool>,
    pointer: Cell<Option<[i32; 2]>>,
    moved: Cell<Instant>,
}

impl Rests {
    pub fn new() -> Self {
        Self { sees_bar: Cell::new(false), pointer: Cell::new(None), moved: Instant::now().into() }
    }

    /// Full screen begins with the bar, or ends.
    pub fn turns(&self, is_full: bool) {
        self.sees_bar.set(is_full);
        self.pointer.set(None);
        self.moved.set(Instant::now());
        RESTS.store(false, Ordering::Relaxed);
    }

    /// Look at the mouse; whether the bar came or went. One on the bar or in a menu keeps it.
    pub fn looks(&self, picture: Pointer) -> bool {
        let mut at = Point::default();
        let is_over = unsafe { GetCursorPos(&mut at) != 0 && WindowFromPoint(at) == picture };
        let is_other = self.goes_on([at.x, at.y], is_over);
        if is_other {
            let is_away = !self.sees_bar.get();
            RESTS.store(is_away, Ordering::Relaxed);
            if is_over {
                let cursor = if is_away { null_mut() } else { arrow() };
                unsafe { SetCursor(cursor) };
            }
        }
        is_other
    }

    fn goes_on(&self, at: [i32; 2], is_over: bool) -> bool {
        let sees = self.sees_bar.get();
        if self.pointer.replace(Some(at)) != Some(at) {
            self.moved.set(Instant::now());
            self.sees_bar.set(true);
            return !sees;
        }
        let goes = sees && is_over && self.moved.get().elapsed().as_secs_f32() >= REST_SECONDS;
        if goes {
            self.sees_bar.set(false);
        }
        goes
    }
}

fn arrow() -> Pointer {
    unsafe { LoadCursorW(null_mut(), ARROW) }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn the_bar_goes_when_the_mouse_rests_over_the_picture() {
        let own = Rests::new();
        own.turns(true);
        assert!(!own.goes_on([5, 5], true) && !own.goes_on([5, 5], true));
        own.moved.set(Instant::now().checked_sub(Duration::from_secs(3)).unwrap());
        assert!(!own.goes_on([5, 5], false)); // on the bar
        assert!(own.goes_on([5, 5], true) && !own.sees_bar.get());
        assert!(!own.goes_on([5, 5], true));
        assert!(own.goes_on([6, 5], true) && own.sees_bar.get());
    }

    #[test]
    fn the_picture_never_covers_the_whole_screen() {
        let screen = Rect { left: 0, top: 0, right: 3840, bottom: 2400 };
        let own = picture_of(screen);
        assert_eq!((own.left, own.top, own.right), (0, 0, 3840));
        assert!(own.bottom < screen.bottom && own.bottom >= screen.bottom - 2);
    }
}
