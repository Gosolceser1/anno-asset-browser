//! The graphics driver's own messages (OpenGL debug output): faults, and what it finds slow, such
//! as a shader that it builds again while drawing. In a check, and
//! in the window with `--driver`.
//!
//! They are fetched after a picture, not called back in the middle of another call.
use std::collections::HashSet;
use std::ffi::c_char;
use std::ptr::null;

use crate::card::{address, functions};
use crate::system::Pointer;

const OUTPUT: u32 = 0x92E0;
const AT_ONCE_WITH_THE_CALL: u32 = 0x8242;
const ANY: u32 = 0x1100;
const REMARK: u32 = 0x826B;
const KINDS: [(u32, &str); 6] = [
    (0x824C, "error"),
    (0x824D, "deprecated"),
    (0x824E, "undefined"),
    (0x824F, "portability"),
    (0x8250, "slow"),
    (0x8251, "other"),
];
const LEVELS: [(u32, &str); 3] = [(0x9146, "high"), (0x9147, "medium"), (0x9148, "low")];
const MANY: usize = 32; // messages in one go,
const LONG: usize = 16384; // and the room for their words

functions! { Functions:
    glEnable(what: u32);
    glDebugMessageControl(source: u32, kind: u32, level: u32, many: i32, numbers: *const u32,
        is_on: u8);
    glGetDebugMessageLog(many: u32, room: i32, sources: *mut u32, kinds: *mut u32,
        numbers: *mut u32, levels: *mut u32, lengths: *mut i32, words: *mut c_char) -> u32;
}

/// Of the OpenGL context that is current in this thread.
pub struct DriverLog {
    own: Functions,
    said: HashSet<String>,
}

fn named(own: u32, names: &[(u32, &'static str)]) -> &'static str {
    names.iter().find(|one| one.0 == own).map_or("?", |one| one.1)
}

impl DriverLog {
    /// None: this driver has no such log.
    pub fn new() -> Option<Self> {
        let own = Functions::load().ok()?;
        // SAFETY: the context of the Card is current on this thread; the list of numbers is empty.
        unsafe {
            (own.glEnable)(OUTPUT);
            (own.glEnable)(AT_ONCE_WITH_THE_CALL);
            (own.glDebugMessageControl)(ANY, ANY, ANY, 0, null(), 1);
            (own.glDebugMessageControl)(ANY, ANY, REMARK, 0, null(), 0);
        }
        Some(Self { own, said: HashSet::new() })
    }

    /// Put into the log what it said since the last time and never before; how many that are.
    pub fn tells(&mut self) -> usize {
        let before = self.said.len();
        loop {
            let [mut sources, mut kinds, mut numbers, mut levels] = [[0_u32; MANY]; 4];
            let (mut lengths, mut words) = ([0_i32; MANY], vec![0_u8; LONG]);
            // SAFETY: the context of the Card is current on this thread; each list has room for MANY, and
            // the words for LONG bytes.
            let many = unsafe {
                (self.own.glGetDebugMessageLog)(
                    MANY as u32,
                    LONG as i32,
                    sources.as_mut_ptr(),
                    kinds.as_mut_ptr(),
                    numbers.as_mut_ptr(),
                    levels.as_mut_ptr(),
                    lengths.as_mut_ptr(),
                    words.as_mut_ptr().cast(),
                )
            } as usize;
            let mut at = 0;
            for number in 0..many.min(MANY) {
                let ends = (at + lengths[number].max(0) as usize).min(LONG);
                let text = String::from_utf8_lossy(&words[at..ends]);
                at = ends;
                let kind = named(kinds[number], &KINDS);
                let level = named(levels[number], &LEVELS);
                let own = format!(
                    "the driver, {kind}, {level}: {}",
                    text.trim_matches(['\0', ' ', '\n'])
                );
                if self.said.insert(own.clone()) {
                    crate::journal::tells(&own);
                }
            }
            if many < MANY {
                return self.said.len() - before;
            }
        }
    }
}
