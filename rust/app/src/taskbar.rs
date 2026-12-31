//! How far a job is, in the button of the window in the bar of Windows, for whoever works in
//! another window meanwhile (TaskbarButton in app/long_job.py). Where Windows has no such bar
//! nothing is shown.
use std::cell::{Cell, OnceCell};

use crate::dialog::{Begun, Id, Own, call, made};
use crate::system::Pointer;

const BAR: Id = Id(0x56FD_F344, 0xFD6D, 0x11D0, [0x95, 0x8A, 0x00, 0x60, 0x97, 0xC9, 0xA0, 0x90]);
const LIST: Id = Id(0xEA1A_FB91, 0x9E28, 0x4B86, [0x90, 0xE9, 0x9E, 0x9F, 0x8A, 0x5E, 0xEF, 0xAF]);
const BEGIN: usize = 3; // places in the table of ITaskbarList3
const SET_VALUE: usize = 9;
const SET_STATE: usize = 10;
const WHOLE: u64 = 1000;

/// What the button shows; the numbers are those of TBPFLAG.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shows {
    Nothing = 0,
    /// It runs; how long is not known.
    Runs = 1,
    Failed = 4,
}

#[derive(Default)]
pub struct Taskbar {
    /// The object goes before what it was begun with.
    list: OnceCell<Option<(Own, Begun)>>,
    has_failed: Cell<bool>,
}

impl Taskbar {
    fn list(&self) -> Option<&Own> {
        let begins = || {
            let begun = Begun::new();
            let own = made(&BAR, &LIST)?;
            // SAFETY: ITaskbarList3 has this function (HrInit), without words.
            (unsafe { call!(own, BEGIN,) } >= 0).then_some((own, begun))
        };
        self.list.get_or_init(begins).as_ref().map(|own| &own.0)
    }

    fn shows(&self, window: Pointer, what: Shows) {
        self.has_failed.set(what == Shows::Failed);
        if let Some(own) = self.list() {
            // SAFETY: ITaskbarList3 has this function, with a window and a number.
            unsafe { call!(own, SET_STATE, window => Pointer, what as i32 => i32) };
        }
    }

    pub fn begins(&self, window: Pointer) {
        self.shows(window, Shows::Runs);
    }

    /// *share* of the job is done, of one.
    pub fn goes(&self, window: Pointer, share: f32) {
        if let Some(own) = self.list() {
            let done = (share.clamp(0.0, 1.0) * WHOLE as f32) as u64;
            // SAFETY: ITaskbarList3 has this function, with a window and two numbers.
            unsafe { call!(own, SET_VALUE, window => Pointer, done => u64, WHOLE => u64) };
        }
    }

    /// *is_told*: it failed, and nobody saw it: red until the window is used.
    pub fn ends(&self, window: Pointer, is_told: bool) {
        if is_told {
            self.goes(window, 1.0);
        }
        self.shows(window, if is_told { Shows::Failed } else { Shows::Nothing });
    }

    pub fn is_seen(&self, window: Pointer) {
        if self.has_failed.get() {
            self.shows(window, Shows::Nothing);
        }
    }
}
