//! How busy the processor is with other programs: they make every measurement worse
//! (app/processor_load.py).
use crate::system::Pointer;

const MOST: f64 = 0.2; // of the processor: with others that busy, measure again

#[link(name = "kernel32")]
unsafe extern "system" {
    /// The kernel's time has the idle one in it. All in 100 ns.
    fn GetSystemTimes(idle: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    fn GetCurrentProcess() -> Pointer;
    fn GetProcessTimes(
        process: Pointer,
        begun: *mut u64,
        ended: *mut u64,
        kernel: *mut u64,
        user: *mut u64,
    ) -> i32;
}

/// Since the start: the busy time of all programs, all time there was, and that of this program.
fn times() -> Option<[u64; 3]> {
    let (mut idle, mut kernel, mut user) = (0, 0, 0);
    let (mut own, mut of_no_use) = ([0; 2], [0; 2]);
    let [begun, ended] = &mut of_no_use;
    let [mine, more] = &mut own;
    // SAFETY: each is one number of 64 bits, as a FILETIME is.
    let is_told = unsafe {
        GetSystemTimes(&mut idle, &mut kernel, &mut user) != 0
            && GetProcessTimes(GetCurrentProcess(), begun, ended, mine, more) != 0
    };
    is_told.then(|| [kernel + user - idle, kernel + user, own[0] + own[1]])
}

fn share([busy, whole, own]: [u64; 3]) -> Option<f64> {
    (whole > 0).then(|| busy.saturating_sub(own) as f64 / whole as f64)
}

/// Counts from its making on.
pub struct Others(Option<[u64; 3]>);

impl Others {
    pub fn new() -> Self {
        Self(times())
    }

    /// Their share of the whole processor since then, 0 to 1; None: Windows does not say.
    pub fn share(&self) -> Option<f64> {
        let (before, now) = (self.0?, times()?);
        share([0, 1, 2].map(|at| now[at].saturating_sub(before[at])))
    }
}

/// Put what that means for the numbers into the *answer*.
pub fn tell(answer: &mut Vec<String>, share: Option<f64>) {
    let Some(share) = share else { return };
    let percent = share * 100.0;
    if share > MOST {
        let own = format!(
            "MEASURE AGAIN: other programs took {percent:.0}% of the processor, so the \
             milliseconds are too high."
        );
        answer.insert(0, own);
    } else {
        answer.push(format!("Other programs took {percent:.0}% of the processor."));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn busy_others_come_first() {
        assert_eq!(share([60, 200, 10]), Some(0.25));
        assert_eq!(share([5, 0, 5]), None);
        let mut said = vec!["fast".to_owned()];
        tell(&mut said, Some(0.05));
        assert_eq!(said, ["fast", "Other programs took 5% of the processor."]);
        tell(&mut said, Some(0.25));
        assert!(said[0].starts_with("MEASURE AGAIN: other programs took 25%"));
        assert!(times().is_some_and(|own| own[1] >= own[0]));
    }
}
