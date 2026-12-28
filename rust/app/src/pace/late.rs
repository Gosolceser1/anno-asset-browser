//! Pictures that come late: each is told in the journal with the part that took the time. Our own numbers: a picture is
//! late when one sees it stop.
use std::collections::VecDeque;
use std::time::Instant;

use anno_render::program::{Spent, slowest, spent};

use crate::trace::middle;

const LATE: f64 = 50.0; // milliseconds from one picture to the next
const TIMES: f64 = 2.0; // and so many times what is usual
const RECENT: usize = 30; // pictures that tell what is usual
const MOST: u32 = 40; // lines for one object
const PARTS: [&str; 4] = ["between the pictures", "movement", "drawing", "to the screen"];

/// The pictures of one object, from its first.
pub struct Late {
    begun: Instant,
    since: Instant,
    /// Milliseconds of each of the parts, of the picture that is made now.
    took: [f64; PARTS.len()],
    spent: Spent,
    recent: VecDeque<f64>,
    pictures: u32,
    told: u32,
}

impl Late {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            begun: now,
            since: now,
            took: [0.0; PARTS.len()],
            spent: spent(),
            recent: VecDeque::new(),
            pictures: 0,
            told: 0,
        }
    }

    /// Until now it slept, for nothing moved.
    pub fn wakes(&mut self) {
        (self.since, self.took) = (Instant::now(), [0.0; PARTS.len()]);
    }

    /// All since the last call was the part with that number.
    pub fn did(&mut self, part: usize) {
        let now = Instant::now();
        self.took[part] += (now - self.since).as_secs_f64() * 1000.0;
        self.since = now;
    }

    /// The picture was handed to the screen; what there is to say of it.
    pub fn ends(&mut self) -> Option<String> {
        self.did(PARTS.len() - 1);
        let (before, now) = (self.spent, spent());
        let shaders =
            ((now.time - before.time).as_secs_f64() * 1000.0, now.programs - before.programs);
        self.spent = now;
        let at = (self.since - self.begun).as_secs_f64();
        let took = std::mem::take(&mut self.took);
        let slowest =
            slowest().map(|(time, by)| (time.as_secs_f64() * 1000.0, by.file(), by.line()));
        let line = self.takes(at, took, shaders)?;
        let slowest = slowest.filter(|own| own.0 >= LATE);
        Some(match slowest {
            Some((ms, file, row)) => format!("{line}; the longest {ms:.0}, wanted at {file}:{row}"),
            None => line,
        })
    }

    fn takes(&mut self, at: f64, took: [f64; PARTS.len()], shaders: (f64, u32)) -> Option<String> {
        self.pictures += 1;
        if self.pictures == 1 {
            self.begun = self.since;
            return None; // the line of the opening has it
        }
        let all: f64 = took.iter().sum();
        let usual = middle(self.recent.iter().copied().collect());
        self.recent.push_back(all);
        if self.recent.len() > RECENT {
            self.recent.pop_front();
        }
        if all < LATE || all < TIMES * usual || self.told >= MOST {
            return None;
        }
        self.told += 1;
        let parts: Vec<_> =
            PARTS.iter().zip(took).map(|(name, took)| format!("{name} {took:.0}")).collect();
        let (ms, many) = shaders;
        let shaders = if many > 0 || ms >= LATE {
            format!("; {ms:.0} of it for {many} shaders")
        } else {
            String::new()
        };
        let last = if self.told == MOST { "; no more are told for this object" } else { "" };
        Some(format!(
            "LATE picture {} of this object, {at:.2} s after its first: {all:.0} ms, usual {usual:.0}: {}{shaders}{last}",
            self.pictures,
            parts.join(", "),
        ))
    }
}

#[test]
fn only_a_picture_that_one_sees_stop_is_told() {
    let mut own = Late::new();
    let mut takes = |ms: f64| own.takes(1.5, [1.0, 2.0, ms - 4.0, 1.0], (0.0, 0));
    assert_eq!(takes(900.0), None); // the first
    assert!((0..20).all(|_| takes(6.0).is_none()));
    assert_eq!(takes(49.0), None);
    assert_eq!(
        takes(180.0).unwrap(),
        "LATE picture 23 of this object, 1.50 s after its first: 180 ms, usual 6: between the pictures 1, movement 2, \
         drawing 176, to the screen 1"
    );
    // On an object that is slow all the time only what is much slower.
    assert!((0..30).filter(|_| takes(60.0).is_some()).count() < 20);
    assert_eq!(takes(100.0), None);
}
