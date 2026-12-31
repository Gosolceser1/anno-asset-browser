//! Which part of the main screen a test has (`--test`), so that no two tests of any chat lie on
//! each other.
//!
//! A test that is by itself has the whole screen. As soon as another one starts it goes to its own
//! quarter, and the other one takes a free quarter; a fifth waits. `--test alone` is for measuring
//! speed: it waits until no other test is there, and all others wait until it is done. Windows
//! keeps the account in named locks, so a test that ends in any way gives its place back.
use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::thread::sleep;
use std::time::Duration;

use crate::system::{Pointer, Rect, SetTimer, SetWindowPos, free_place, wide};

const COLUMNS: i32 = 2;
const ROWS: i32 = 2;
const WHOLE: &str = "AnnoTest.whole";
const WAITS: &str = "AnnoTest.waits";
const GOT: [u32; 2] = [0x00, 0x80]; // free, or its owner ended without a word
const SYNCHRONIZE: u32 = 0x0010_0000;
const KEEPS: u32 = 0x4 | 0x10; // what lies over what, and no focus
const LOOKS_MS: u32 = 200; // between two looks
const LOOKS: usize = 0x7E57; // the number of the timer, which no other of the window has

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateMutexW(rights: *const c_void, owns: i32, name: *const u16) -> Pointer;
    fn CreateEventW(rights: *const c_void, by_hand: i32, is_set: i32, name: *const u16) -> Pointer;
    fn OpenEventW(access: u32, inherits: i32, name: *const u16) -> Pointer;
    fn WaitForSingleObject(own: Pointer, wait_ms: u32) -> u32;
    fn ReleaseMutex(own: Pointer) -> i32;
    fn CloseHandle(own: Pointer) -> i32;
}

/// One named lock of Windows, that one program at a time can have. It belongs to its thread.
struct Lock {
    own: Pointer,
    had: bool,
}

impl Lock {
    fn new(name: &str) -> Self {
        // SAFETY: the name ends with a 0 and lives through the call; null: the usual rights.
        Self { own: unsafe { CreateMutexW(null(), 0, wide(name).as_ptr()) }, had: false }
    }

    fn take(&mut self, wait_ms: u32) -> bool {
        // SAFETY: the handle is ours until `drop`; none is answered with an error.
        self.had = self.had || GOT.contains(&unsafe { WaitForSingleObject(self.own, wait_ms) });
        self.had
    }

    fn free(&mut self) {
        if std::mem::take(&mut self.had) {
            // SAFETY: this thread has the lock, as `had` says, and gives it back once.
            unsafe { ReleaseMutex(self.own) };
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        self.free();
        // SAFETY: the handle is ours and is closed this once.
        unsafe { CloseHandle(self.own) };
    }
}

fn somebody_waits() -> bool {
    // SAFETY: the name ends with a 0 and lives through the call.
    let own = unsafe { OpenEventW(SYNCHRONIZE, 0, wide(WAITS).as_ptr()) };
    if !own.is_null() {
        // SAFETY: the handle was just opened and is closed this once.
        unsafe { CloseHandle(own) };
    }
    !own.is_null()
}

/// Left, top, width and height of that part of the *area*.
fn quarter(number: i32, area: &Rect) -> [i32; 4] {
    let (wide, high) = ((area.right - area.left) / COLUMNS, (area.bottom - area.top) / ROWS);
    [area.left + number % COLUMNS * wide, area.top + number / COLUMNS * high, wide, high]
}

pub struct Place {
    whole: Lock,
    quarters: Vec<Lock>,
    is_alone: bool,
}

thread_local! {
    static OWN: RefCell<Option<Place>> = const { RefCell::new(None) };
}

impl Place {
    /// The place of a test that starts now, when `--test` was told; waits for it as long as it
    /// needs.
    pub fn wanted() -> Option<Self> {
        let is_test = std::env::args().any(|own| own == "--test");
        let is_alone = crate::told("--test").next().is_some_and(|own| own == "alone");
        is_test.then(|| Self::take(is_alone))
    }

    fn take(is_alone: bool) -> Self {
        let pause = || sleep(Duration::from_millis(LOOKS_MS.into()));
        let mut whole = Lock::new(WHOLE);
        let mut quarters: Vec<Lock> =
            (0..COLUMNS * ROWS).map(|own| Lock::new(&format!("AnnoTest.{own}"))).collect();
        if !whole.take(0) {
            crate::journal::tells("a test waits for a place on the screen");
            // SAFETY: the name ends with a 0 and lives through the call; null: the usual rights.
            let waits = unsafe { CreateEventW(null(), 1, 0, wide(WAITS).as_ptr()) };
            while !whole.take(LOOKS_MS) {}
            // SAFETY: the handle is ours and is closed this once.
            unsafe { CloseHandle(waits) };
        }
        // Whoever has the whole is the only one that takes quarters, so these only get free.
        loop {
            let had = quarters.iter_mut().filter_map(|own| own.take(0).then_some(())).count();
            if had == quarters.len() || had > 0 && !is_alone {
                break;
            }
            pause();
        }
        if !is_alone {
            let others = quarters.iter().any(|own| !own.had);
            quarters.iter_mut().filter(|own| own.had).skip(1).for_each(Lock::free);
            if others {
                whole.free();
            }
        }
        Self { whole, quarters, is_alone }
    }

    /// Put the *window* there, and make room when another test wants to start.
    pub fn fits(self, window: Pointer) {
        self.lies(window);
        let looks = self.whole.had && !self.is_alone;
        OWN.set(Some(self));
        if looks {
            // SAFETY: `look` has the form of a TIMERPROC, and it is there as long as the program.
            unsafe { SetTimer(window, LOOKS, LOOKS_MS, look as *const c_void) };
        }
    }

    fn lies(&self, window: Pointer) {
        let area = free_place();
        let number = self.quarters.iter().position(|own| own.had).unwrap_or(0) as i32;
        let [left, top, wide, high] = match self.whole.had {
            true => [area.left, area.top, area.right - area.left, area.bottom - area.top],
            false => quarter(number, &area),
        };
        SetWindowPos(window, null_mut(), left, top, wide, high, KEEPS);
    }
}

/// The timer: another test waits for a place, so this one goes to its quarter.
extern "system" fn look(window: Pointer, _kind: u32, _number: usize, _time: u32) {
    OWN.with_borrow_mut(|own| {
        let Some(own) = own.as_mut().filter(|own| own.whole.had && somebody_waits()) else {
            return;
        };
        // Only when it is out of the way may the other one open its window.
        let mut whole = std::mem::replace(&mut own.whole, Lock { own: null_mut(), had: false });
        own.lies(window);
        whole.free();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_quarters_fill_the_screen() {
        let area = Rect { left: 0, top: 0, right: 3840, bottom: 2112 };
        assert_eq!(quarter(0, &area), [0, 0, 1920, 1056]);
        assert_eq!(quarter(3, &area), [1920, 1056, 1920, 1056]);
    }
}
