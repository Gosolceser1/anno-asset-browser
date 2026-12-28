//! Points in what the graphics card was asked to draw: whether it has come that far, and when.
//!
//! The card's own clock says when. Reading it waits for nothing, but it counts from a moment of
//! its own, so it is laid beside the clock of the program again and again.
use std::ffi::c_void;

use crate::card::{address, functions};
use crate::system::Pointer;

const DONE: u32 = 0x9117; // GL_SYNC_GPU_COMMANDS_COMPLETE
const FLUSH: u32 = 1;
const SIGNALED: [u32; 2] = [0x911A, 0x911C]; // GL_ALREADY_SIGNALED, GL_CONDITION_SATISFIED
const TIMESTAMP: u32 = 0x8E28;
const RESULT: u32 = 0x8866;
const STAYS_RIGHT: f64 = 1.0; // seconds: the two clocks run apart by millionths
const LOOKS: usize = 3; // the quickest of so many looks at both clocks counts

functions! { Points:
    glGenQueries(count: i32, found: *mut u32);
    glQueryCounter(query: u32, what: u32);
    glGetQueryObjectui64v(query: u32, what: u32, found: *mut u64);
    glGetInteger64v(what: u32, found: *mut i64);
    glFenceSync(when: u32, flags: u32) -> *const c_void;
    glClientWaitSync(fence: *const c_void, flags: u32, longest: u64) -> u32;
    glDeleteSync(fence: *const c_void);
}

pub struct Mark {
    fence: *const c_void,
    stamp: u32,
}

pub struct CardClock {
    gl: Points,
    /// Time stamps nobody waits for.
    free: Vec<u32>,
    /// When both clocks were read, and the seconds between them.
    apart: Option<(f64, f64)>,
}

impl CardClock {
    /// In the thread of a Card. What it made goes with that.
    pub fn new() -> Result<Self, String> {
        Ok(Self { gl: Points::load()?, free: Vec::new(), apart: None })
    }

    /// A point right behind all that the card was asked for until now.
    pub fn mark(&mut self) -> Mark {
        let stamp = self.free.pop().unwrap_or_else(|| {
            let mut made = 0;
            unsafe { (self.gl.glGenQueries)(1, &mut made) };
            made
        });
        unsafe { (self.gl.glQueryCounter)(stamp, TIMESTAMP) };
        Mark { fence: unsafe { (self.gl.glFenceSync)(DONE, 0) }, stamp }
    }

    /// Wait until the card is at *mark*, *seconds* at the longest: when it came there.
    pub fn reached(&mut self, mark: Mark, seconds: f64, clock: impl Fn() -> f64) -> f64 {
        let longest = (seconds * 1e9) as u64;
        let came = unsafe { (self.gl.glClientWaitSync)(mark.fence, FLUSH, longest) };
        let mut now = clock();
        if SIGNALED.contains(&came) {
            let mut found = 0;
            unsafe { (self.gl.glGetQueryObjectui64v)(mark.stamp, RESULT, &mut found) };
            now = now.min(found as f64 * 1e-9 + self.between(now, clock));
        }
        self.forget(mark);
        now
    }

    /// Nobody asks for *mark* any more.
    pub fn forget(&mut self, mark: Mark) {
        unsafe { (self.gl.glDeleteSync)(mark.fence) };
        self.free.push(mark.stamp);
    }

    /// Seconds that the clock of the program is ahead of the card's.
    fn between(&mut self, now: f64, clock: impl Fn() -> f64) -> f64 {
        if let Some((_, own)) = self.apart.filter(|own| now - own.0 <= STAYS_RIGHT) {
            return own;
        }
        let look = |_| {
            let (before, mut card) = (clock(), 0);
            unsafe { (self.gl.glGetInteger64v)(TIMESTAMP, &mut card) };
            let after = clock();
            (after - before, (before + after) / 2.0 - card as f64 * 1e-9)
        };
        let best = (0..LOOKS).map(look).min_by(|one, two| one.0.total_cmp(&two.0));
        let own = best.map_or(0.0, |own| own.1);
        self.apart = Some((now, own));
        own
    }
}
