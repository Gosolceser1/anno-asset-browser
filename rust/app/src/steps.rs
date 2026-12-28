//! What the page says while an object that takes long is read (app/load_steps.py), and how far that
//! is. Python has a fifth step, "Drawing it": here the page is gone when the object is read.
use std::sync::Mutex;
use std::time::{Duration, Instant};

const SHOWN_AFTER: Duration = Duration::from_secs(2); // most are there before anyone reads it
const EACH: Duration = Duration::from_millis(100); // no more often than that
const WORDS: [&str; 4] = [
    "Finding its parts",
    "Preparing models",
    "Putting the models together",
    "Reading its pictures and light",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Finds,
    Prepares,
    Joins,
    Reads,
}

/// The words, and how far along it is, 0 to 1: every step counts the same.
pub type Says = Box<dyn Fn(String, f64) + Send>;

struct Going {
    /// Which object it is, by the count of those before it.
    turn: u64,
    since: Instant,
    told: Option<Instant>,
    /// None: nobody has said yet what is done, and the page says nothing either.
    step: Option<(Step, usize, usize)>,
    says: Says,
}

impl Going {
    fn tells(&mut self) {
        let Some((step, done, total)) = self.step else { return };
        self.told = Some(Instant::now());
        (self.says)(words(step, done, total), share(step, done, total));
    }
}

static GOING: Mutex<Option<Going>> = Mutex::new(None);

fn words(step: Step, done: usize, total: usize) -> String {
    let count = if total > 0 { format!(": {done} of {total}") } else { String::new() };
    let number = step as usize;
    format!("Step {} of {} · {}{count}", number + 1, WORDS.len(), WORDS[number])
}

fn share(step: Step, done: usize, total: usize) -> f64 {
    (step as usize as f64 + done as f64 / total.max(1) as f64) / WORDS.len() as f64
}

/// Whatever another thread left there is whole.
fn going() -> std::sync::MutexGuard<'static, Option<Going>> {
    GOING.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// An object is read from now on, until `ends`.
pub fn begins(turn: u64, says: Says) {
    *going() = Some(Going { turn, since: Instant::now(), told: None, step: None, says });
    // A long step says nothing more by itself.
    std::thread::spawn(move || {
        std::thread::sleep(SHOWN_AFTER);
        if let Some(own) = going().as_mut().filter(|own| own.turn == turn) {
            own.tells();
        }
    });
}

pub fn ends() {
    *going() = None;
}

/// *done* of *total* of that step are over; 0 of 0: they are not counted.
pub fn goes(step: Step, done: usize, total: usize) {
    if let Some(own) = going().as_mut() {
        let is_new = own.step.is_none_or(|before| before.0 != step);
        own.step = Some((step, done, total));
        let is_time = own.told.is_none_or(|told| is_new || told.elapsed() >= EACH);
        if own.since.elapsed() >= SHOWN_AFTER && is_time {
            own.tells();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_how_far_it_is() {
        assert_eq!(words(Step::Prepares, 3, 12), "Step 2 of 4 · Preparing models: 3 of 12");
        assert_eq!(words(Step::Joins, 0, 0), "Step 3 of 4 · Putting the models together");
        assert_eq!([share(Step::Finds, 0, 0), share(Step::Prepares, 1, 2)], [0.0, 0.375]);
    }
}
