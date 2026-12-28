//! How long each step of opening an object took: `--check --steps` tells it, to see what the next
//! saving is.
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use crate::system::Pointer;

/// The steps with their milliseconds, in the order in which they came first.
#[derive(Default)]
struct Steps(Vec<(&'static str, f64)>);

impl Steps {
    fn adds(&mut self, name: &'static str, took: f64) {
        match self.0.iter_mut().find(|own| own.0 == name) {
            Some(known) => known.1 += took,
            None => self.0.push((name, took)),
        }
    }

    fn told(&self) -> String {
        let all: f64 = self.0.iter().map(|own| own.1).sum();
        let each: Vec<_> = self.0.iter().map(|own| format!("{}={:.0}", own.0, own.1)).collect();
        format!("STEPS {all:.0} ms: {}", each.join("; "))
    }
}

/// When the last step ended, and all until then; None: nothing is opened.
static TAKEN: Mutex<Option<(Instant, Steps)>> = Mutex::new(None);

fn taken() -> MutexGuard<'static, Option<(Instant, Steps)>> {
    TAKEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// An object is opened from now on.
pub fn starts() {
    *taken() = Some((Instant::now(), Steps::default()));
}

/// All since the last call was the step *name*.
pub fn took(name: &'static str) {
    if let Some((since, steps)) = taken().as_mut() {
        steps.adds(name, since.elapsed().as_secs_f64() * 1000.0);
        *since = Instant::now();
    }
}

/// All steps together and each, of the object that was opened last, and the most memory so far.
pub fn told() -> String {
    let steps = taken().take().map_or_else(|| "STEPS none".into(), |own| own.1.told());
    format!("{steps}\nMEMORY {} MB at most", most_memory())
}

/// The most that the program had for itself since it began, in MB; 0: Windows does not say it.
fn most_memory() -> usize {
    /// PROCESS_MEMORY_COUNTERS; the last of its numbers is the peak of what is promised to it.
    #[repr(C)]
    struct Counters {
        size: u32,
        faults: u32,
        numbers: [usize; 8],
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> Pointer;
        fn K32GetProcessMemoryInfo(process: Pointer, counters: *mut Counters, size: u32) -> i32;
    }
    let size = size_of::<Counters>() as u32;
    let mut own = Counters { size, faults: 0, numbers: [0; 8] };
    let is_told = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut own, size) } != 0;
    if is_told { own.numbers[7] >> 20 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_that_comes_again_is_added_to_itself() {
        let mut own = Steps::default();
        for (name, took) in [("parts", 20.0), ("pictures", 300.4), ("parts", 5.0)] {
            own.adds(name, took);
        }
        assert_eq!(own.told(), "STEPS 325 ms: parts=25; pictures=300");
    }
}
