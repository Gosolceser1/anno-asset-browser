//! The largest programs that are no job of the queue: who takes the memory that a job waits for.
//! They are named, and nothing is done to them.
use std::collections::HashSet;
use std::mem::size_of;

use crate::{Handle, job, jobs, tested, told};

const MANY: usize = 3;
const GB: f64 = 1024.0 * 1024.0 * 1024.0;
/// What is smaller explains nothing.
const LEAST: f64 = 0.5;

/// PROCESS_MEMORY_COUNTERS: its first two numbers are of four bytes.
#[repr(C)]
#[derive(Default)]
struct Counters {
    length: u32,
    faults: u32,
    /// The most and what is used now of the computer's memory, then six others.
    sizes: [usize; 8],
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn K32GetProcessMemoryInfo(own: Handle, found: *mut Counters, length: u32) -> i32;
    fn GetProcessTimes(own: Handle, a: *mut u64, b: *mut u64, c: *mut u64, d: *mut u64) -> i32;
    fn FileTimeToLocalFileTime(own: *const u64, here: *mut u64) -> i32;
}

#[derive(Clone, Debug, PartialEq)]
struct One {
    number: u32,
    name: String,
    gb: f64,
    /// When it began: FILETIME on the user's clock.
    began: u64,
}

/// The program with that *number* that is open as *own*.
fn look(number: u32, own: Handle) -> Option<One> {
    let mut found = Counters::default();
    let length = size_of::<Counters>() as u32;
    let (mut began, mut here, mut rest) = (0, 0, [0; 3]);
    let [a, b, c] = &mut rest;
    // SAFETY: `own` is open until `tested::with` ends; Windows writes *length* bytes into `found`,
    // which has the layout of its structure, and one number into each of the others.
    let is_told = unsafe {
        K32GetProcessMemoryInfo(own, &mut found, length) != 0
            && GetProcessTimes(own, &mut began, a, b, c) != 0
            && FileTimeToLocalFileTime(&began, &mut here) != 0
    };
    let name = tested::name_of(own)?.file_stem()?.to_string_lossy().into_owned();
    is_told.then(|| One { number, name, gb: found.sizes[1] as f64 / GB, began: here })
}

fn largest(mut all: Vec<One>, of_queue: &HashSet<u32>) -> Vec<One> {
    all.retain(|own| own.gb >= LEAST && !of_queue.contains(&own.number));
    all.sort_by(|a, b| b.gb.total_cmp(&a.gb));
    all.truncate(MANY);
    all
}

/// In words: name, number, memory and since when.
pub fn told() -> String {
    let of_queue = jobs::all().iter().flat_map(|own| job::holds(own.number)).collect();
    let all = tested::all().into_iter();
    let all = all.filter_map(|own| tested::with(own, |program| look(own, program)).flatten());
    let found = largest(all.collect(), &of_queue);
    if found.is_empty() {
        return format!("no program outside the queue has more than {LEAST} GB");
    }
    let text = |own: &One| {
        let since = told::clock(own.began);
        format!("{} {} {:.1} GB since {since}", own.name, own.number, own.gb)
    };
    let all: Vec<_> = found.iter().map(text).collect();
    format!("largest outside the queue: {}", all.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_largest_three_without_the_jobs() {
        let one = |number, gb| One { number, name: "x".into(), gb, began: 0 };
        let all = vec![one(1, 0.6), one(2, 7.6), one(3, 9.0), one(4, 1.0), one(5, 0.7)];
        let found = largest(all, &HashSet::from([3]));
        assert_eq!(found.iter().map(|own| own.number).collect::<Vec<_>>(), [2, 4, 5]);
        assert_eq!(largest(vec![one(1, 0.1)], &HashSet::new()), []);
    }

    #[test]
    fn this_program_is_seen_with_its_memory() {
        let number = std::process::id();
        let own = tested::with(number, |own| look(number, own)).flatten().unwrap();
        assert!(own.gb > 0.0001 && own.gb < 30.0, "{own:?}");
        assert!(own.name.starts_with("quietly") && own.began > 0);
    }
}
