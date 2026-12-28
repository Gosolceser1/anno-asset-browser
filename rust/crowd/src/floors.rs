//! When the floors of a building lift off and burst, and how they fall back (app/floors_rise.py,
//! app/floor_fronts.py). All times are the viewer's.
use crate::turning::ease;

/// Seconds after which the next floor below follows, and the last one at the latest.
const NEXT: f64 = 0.22;
const LONGEST_WAIT: f64 = 0.9;

const HANGS: f64 = 0.14;
const BURST: f64 = 4.2;
const BRAKED: f64 = 15.0;
const DRIFTS: f64 = 0.36;
const ONE: f64 = 0.62;
const PARTS_FIRST: f64 = 0.55;
const LAUNCH: f64 = 0.12;
const SLOWS: f64 = 2.6;

const DOWN: f64 = 0.85;
const HITS: f64 = 0.76;
const FASTER: f64 = 2.3;
const STAYS: f64 = 0.035;
const BACK: f64 = 0.85;
const JUMPS: f64 = 0.01;

const LIFTED: f64 = 0.45;
const BURSTS: f64 = 0.45;
const LAST: f64 = 0.2;
const BANG: f64 = 1.4;

fn within(share: f64) -> f64 {
    share.clamp(0.0, 1.0)
}

fn falls(share: f64) -> f64 {
    let share = within(share);
    if share <= HITS {
        return 1.0 - (share / HITS).powf(FASTER);
    }
    let after = (share - HITS - STAYS).max(0.0) / (1.0 - HITS - STAYS);
    JUMPS * 4.0 * after * (1.0 - after)
}

fn shoots(share: f64) -> f64 {
    let share = within(share);
    let going = (share / LAUNCH).min(1.0);
    (1.0 - (1.0 - share).powf(SLOWS)) * going * (2.0 - going)
}

fn bursts(share: f64) -> f64 {
    let share = within(share);
    let drift = share * (2.0 - share);
    (1.0 - DRIFTS) * (1.0 - (1.0 - share).powf(BRAKED)) + DRIFTS * drift
}

/// How far the floors are up with the slider at *amount*, where pieces burst off them.
pub fn lifted(amount: f64) -> f64 {
    (amount / LIFTED).min(1.0)
}

/// The share of their way of the pieces of a floor that waits *wait*, with the slider at *amount*.
pub fn share_at(amount: f64, wait: f64) -> f64 {
    let starts = BURSTS + LAST * wait;
    1.0 - (1.0 - within((amount - starts) / (1.0 - starts))).powf(BANG)
}

/// The opening of a building with floors, or their fall when it is closed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rise {
    /// After that the last floor follows, and then its parts move.
    pub last: f64,
    pub starts: f64,
    pub fallen: f64,
    pub seconds: f64,
    pub now: f64,
    pub falls: u32,
}

impl Rise {
    /// The opening, with so many *floors* in the highest building; *parts_move*: its parts go
    /// apart first.
    pub fn opens(floors: usize, parts_move: bool) -> Self {
        let last = LONGEST_WAIT.min(NEXT * floors.saturating_sub(1) as f64);
        let starts = if parts_move { PARTS_FIRST } else { 0.0 };
        let seconds = starts + last + ONE + HANGS + BURST;
        Self { last, starts, fallen: last + DOWN, seconds, now: 0.0, falls: 0 }
    }

    /// The closing: the floors fall on each other, then the parts come back.
    pub fn closes(floors: usize, parts_move: bool) -> Self {
        let own = Self::opens(floors, parts_move);
        Self { seconds: own.fallen + own.starts, falls: 1, ..own }
    }

    fn is_fall(&self) -> bool {
        self.falls != 0
    }

    /// How far the building is open.
    pub fn shown(&self) -> f64 {
        let share = (self.now / self.seconds).min(1.0);
        if self.is_fall() { 1.0 - share } else { share }
    }

    /// The share of their way of the parts.
    pub fn part(&self) -> f64 {
        if self.is_fall() {
            return 1.0 - ease(within((self.now - self.fallen) / PARTS_FIRST));
        }
        ease((self.now / (PARTS_FIRST + ONE)).min(1.0))
    }

    /// The share of its way of a floor that waits *wait*.
    pub fn floor(&self, wait: f64) -> f64 {
        if self.is_fall() {
            return falls((self.now - (1.0 - wait) * self.last) / DOWN);
        }
        shoots((self.now - self.starts - wait * self.last) / ONE)
    }

    /// The share of their way of what bursts off that floor.
    pub fn front(&self, wait: f64) -> f64 {
        if self.is_fall() {
            let gone = self.now - (1.0 - wait) * self.last;
            return 1.0 - ease(within(gone / (DOWN * BACK * HITS)));
        }
        bursts((self.now - self.starts - wait * self.last - ONE - HANGS) / BURST)
    }
}
