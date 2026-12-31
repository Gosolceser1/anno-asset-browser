//! How the pictures come, for the line over the view: how many, what one costs the program and
//! the graphics card (app/speed_line.py, app/card_load.py). Nothing here makes a picture wait.
use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

use crate::system::{Pointer, wide};

const EVERY: f64 = 0.5; // seconds that one line sums up: shorter ones cannot be read
const RESTS: f64 = 0.25; // seconds without a picture: nothing moved, so that is not counted
const AS_NUMBER: u32 = 0x200; // PDH_FMT_DOUBLE
const MORE: u32 = 0x8000_07D2; // PDH_MORE_DATA
pub const NOTHING_YET: &str = "Times come as soon as something moves";
const ENGINE: &str = "engtype_3D"; // the part of the card that draws

/// PDH_FMT_COUNTERVALUE_ITEM_W
#[repr(C)]
struct Item {
    name: *const u16,
    status: u32,
    number: f64,
}

#[link(name = "pdh", kind = "raw-dylib")]
unsafe extern "system" {
    fn PdhOpenQueryW(source: *const u16, user: usize, query: *mut Pointer) -> u32;
    fn PdhAddEnglishCounterW(
        query: Pointer,
        path: *const u16,
        user: usize,
        counter: *mut Pointer,
    ) -> u32;
    fn PdhCollectQueryData(query: Pointer) -> u32;
    fn PdhGetFormattedCounterArrayW(
        counter: Pointer,
        format: u32,
        size: *mut u32,
        count: *mut u32,
        items: *mut c_void,
    ) -> u32;
    fn PdhCloseQuery(query: Pointer) -> u32;
}

/// How long the graphics card was at work for this program: Windows' own count, as in the Task
/// Manager.
pub struct CardLoad {
    query: Pointer,
    counter: Pointer,
}

impl CardLoad {
    /// None: Windows does not say.
    pub fn new() -> Option<Self> {
        let path = format!("\\GPU Engine(pid_{}_*)\\Utilization Percentage", std::process::id());
        let mut own = Self { query: null_mut(), counter: null_mut() };
        // SAFETY: the texts end with 0 and live until the calls are over; the query is used only when it
        // was opened.
        unsafe {
            if PdhOpenQueryW(std::ptr::null(), 0, &mut own.query) != 0 {
                own.query = null_mut();
                return None;
            }
            if PdhAddEnglishCounterW(own.query, wide(&path).as_ptr(), 0, &mut own.counter) != 0 {
                return None;
            }
            PdhCollectQueryData(own.query);
        }
        Some(own)
    }

    /// The share of the time since the last call that it drew for us, 0 to 1.
    pub fn share(&mut self) -> Option<f64> {
        let (mut size, mut count) = (0, 0);
        // SAFETY: the query and the counter are those of `new`; the room has as many bytes as Windows
        // asked for, and *count* items stand at its beginning, with names that end with a zero.
        unsafe {
            PdhCollectQueryData(self.query);
            let ask = PdhGetFormattedCounterArrayW;
            if ask(self.counter, AS_NUMBER, &mut size, &mut count, null_mut()) != MORE {
                return None;
            }
            // The names stand behind the items; numbers of 8 bytes keep both at their places.
            let mut room = vec![0_u64; (size as usize).div_ceil(8)];
            let into = room.as_mut_ptr().cast();
            if ask(self.counter, AS_NUMBER, &mut size, &mut count, into) != 0 {
                return None;
            }
            let items = std::slice::from_raw_parts(room.as_ptr().cast::<Item>(), count as usize);
            let drawing = items.iter().filter(|own| own.status == 0 && is_drawing(own.name));
            drawing.map(|own| own.number / 100.0).reduce(f64::max)
        }
    }
}

/// # Safety
/// *name* is null or ends with a zero.
unsafe fn is_drawing(name: *const u16) -> bool {
    if name.is_null() {
        return false;
    }
    // SAFETY: the caller holds that it ends with a zero.
    let long = (0..).take_while(|&at| unsafe { *name.add(at) } != 0).count();
    // SAFETY: so many letters were just counted.
    let name = unsafe { std::slice::from_raw_parts(name, long) };
    String::from_utf16_lossy(name).ends_with(ENGINE)
}

impl Drop for CardLoad {
    fn drop(&mut self) {
        if !self.query.is_null() {
            // SAFETY: `new` has opened it, and it is closed once.
            unsafe { PdhCloseQuery(self.query) };
        }
    }
}

pub struct Speed {
    load: Option<CardLoad>,
    since: Instant,
    last: Instant,
    pictures: u32,
    worked: f64,
}

impl Speed {
    pub fn new() -> Self {
        let now = Instant::now();
        Self { load: CardLoad::new(), since: now, last: now, pictures: 0, worked: 0.0 }
    }

    /// A picture is there just now, and the program *worked* so many seconds for it. The new line
    /// when it is time for one.
    pub fn picture(&mut self, worked: f64) -> Option<String> {
        let now = Instant::now();
        let rested = (now - self.last).as_secs_f64() > RESTS;
        self.last = now;
        if rested {
            self.begins(now);
            self.load.as_mut().and_then(CardLoad::share);
            return None;
        }
        self.pictures += 1;
        self.worked += worked;
        let gone = (now - self.since).as_secs_f64();
        if gone < EVERY {
            return None;
        }
        let each = f64::from(self.pictures);
        let card = self.load.as_mut().and_then(CardLoad::share);
        let line = told(gone / each, self.worked / each, card);
        self.begins(now);
        Some(line)
    }

    fn begins(&mut self, now: Instant) {
        (self.since, self.pictures, self.worked) = (now, 0, 0.0);
    }
}

/// The line: *every* and *program* in seconds for one picture, *card*: the share of the time that
/// the graphics card worked.
fn told(every: f64, program: f64, card: Option<f64>) -> String {
    let mut parts = vec![
        format!("{:.0} pictures a second", 1.0 / every),
        format!("one every {}", ms(every)),
        format!("program {}", ms(program)),
    ];
    parts.extend(card.map(|own| format!("card {}", ms(own * every))));
    parts.join("  ·  ")
}

/// The pictures of the object on show, for the report for a bug (`_gpu_stats` in
/// app/mesh_viewer.py): how many, and the microseconds of work for all of them and for the last.
static DRAWN: [AtomicU64; 3] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];

/// A picture is there, and the program *worked* so many seconds for it.
pub fn counts(worked: f64) {
    let own = (worked * 1e6) as u64;
    DRAWN[0].fetch_add(1, Relaxed);
    DRAWN[1].fetch_add(own, Relaxed);
    DRAWN[2].store(own, Relaxed);
}

/// Another object is on show: its pictures are counted from here.
pub fn counts_anew() {
    DRAWN.iter().for_each(|own| own.store(0, Relaxed));
}

/// How many pictures the object on show had, and what the last one and one on average cost the
/// program; None: none yet.
pub fn drawn() -> Option<(usize, String, String)> {
    let [pictures, all, last] = [0, 1, 2].map(|at| DRAWN[at].load(Relaxed));
    let seconds = |own: u64| own as f64 / 1e6;
    let mean = seconds(all) / pictures.max(1) as f64;
    (pictures > 0).then(|| (pictures as usize, ms(seconds(last)), ms(mean)))
}

fn ms(seconds: f64) -> String {
    let many = if seconds >= 0.001 { 1 } else { 2 };
    format!("{:.many$} ms", seconds * 1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_says_what_one_picture_costs() {
        assert_eq!(
            told(0.00625, 0.0005, Some(0.5)),
            "160 pictures a second  ·  one every 6.2 ms  ·  program 0.50 ms  ·  card 3.1 ms"
        );
        assert_eq!(told(0.02, 0.0125, None).matches('·').count(), 2);
    }

    #[test]
    fn the_pictures_of_an_object_are_counted_from_its_first() {
        counts_anew();
        assert_eq!(drawn(), None);
        [0.004, 0.002, 0.0005].into_iter().for_each(counts);
        let (pictures, last, mean) = drawn().unwrap();
        assert_eq!((pictures, last.as_str(), mean.as_str()), (3, "0.50 ms", "2.2 ms"));
        counts_anew();
        assert_eq!(drawn(), None);
    }
}
