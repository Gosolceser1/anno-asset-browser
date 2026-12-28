//! When a picture of a movement is begun, and when it is handed over to the screen.
//!
//! Every picture stays on the screen for the same number of refreshes. Without that a picture
//! that takes a little longer than one refresh stays for two and the next for one, by turns, and
//! a model that turns seems to tear. So all pictures stay as long as the slower ones need, and
//! each is handed over while Windows waits for it (refresh.rs); beat.rs keeps Windows in step.
//!
//! The program and the graphics card work one after the other as long as a picture is soon enough
//! done that way: then it is newest when it is shown. Where that takes too long they work side by
//! side: the program begins the next picture while the card draws this one, and waits only for the
//! one before. So it is never more than one picture ahead, or the mouse would be answered late.
mod beat;
mod card_clock;
mod refresh;
#[cfg(test)]
mod tests;
mod window;

use std::collections::VecDeque;

pub use beat::pixel;
use refresh::Refresh;
pub use window::{Paced, VSync};

const BETWEEN: f64 = 0.002; // seconds between two pictures for the mouse, the keys and a late start
const FAST_ENOUGH: f64 = 0.021; // seconds: up to that all stay as long as the slower ones need
const SLOW: f64 = 0.051; // up to that too, when they need most of it; then each as it is ready
const FILLED: f64 = 0.75; // "most of it"
const FEW: usize = 8; // pictures after which all may stay longer,
const MANY: usize = 48; // and shorter
const MOST: usize = 16 * MANY; // the same, when shorter turned out too short again and again
const LATE: f64 = 0.12; // share of the pictures that may be late before all stay longer
const SURE: f64 = 0.03; // share that may be late when they shall stay shorter
const AIR: f64 = 0.08; // of a refresh: with this to spare the shorter time must fit
const WORTH: f64 = 0.9; // side by side when a picture then takes at most this share of the time
const COPYING: f64 = 0.0005; // seconds the card needs beside a picture, to put it into the window
const MIDDLE: f64 = 0.5; // as LATE: half of the pictures take longer
const CARD_WAITS: f64 = 0.1; // seconds: the longest wait for the graphics card
const WATCHED: f64 = 0.0007; // seconds before a moment: too short to sleep exactly

/// What the pace asks for: the clock, the screen, and the graphics card.
trait World {
    /// A point behind all that the card was asked for.
    type Mark;
    fn now(&mut self) -> f64;
    fn sleep(&mut self, seconds: f64);
    /// None: Windows does not say.
    fn screen(&mut self) -> Option<Refresh>;
    /// Keep Windows in step; false as long as that is not so.
    fn awake(&mut self) -> bool;
    fn mark(&mut self) -> Self::Mark;
    /// Wait until the card is there, so many seconds at the longest: when it came there.
    fn reached(&mut self, mark: Self::Mark, seconds: f64) -> f64;
    fn forget(&mut self, mark: Self::Mark);
}

/// For how many refreshes of *step* seconds pictures stay that need *needed* seconds.
fn refreshes(needed: f64, step: f64) -> u32 {
    let needed = needed + BETWEEN;
    let stays = (needed / step).ceil();
    let seconds = stays * step;
    let is_even = seconds <= FAST_ENOUGH || seconds <= SLOW && needed >= FILLED * seconds;
    if is_even { stays as u32 } else { 1 }
}

/// Seconds from one such picture to the next.
fn lasts(needed: f64, step: f64) -> f64 {
    (f64::from(refreshes(needed, step)) * step).max(needed + BETWEEN)
}

/// What one picture took, in seconds.
#[derive(Clone, Copy)]
struct Work {
    /// Until all of it was asked for.
    program: f64,
    /// From then on, or from when the card was free for it, until it was drawn.
    card: f64,
}

impl Work {
    /// Seconds until the next one can follow; *ahead*: when both work side by side.
    fn needs(&self, ahead: bool) -> f64 {
        match ahead {
            true => self.program.max(self.card + COPYING - BETWEEN),
            false => self.program + self.card,
        }
    }
}

/// A picture that the card may still draw.
struct Asked<M> {
    mark: M,
    program: f64,
    /// When the card was free for it.
    free: f64,
}

struct Pace<W: World> {
    world: W,
    on: bool,
    /// While the pictures are measured.
    rests: bool,
    /// Refreshes that each picture stays.
    stays: u32,
    /// The program and the card work side by side.
    ahead: bool,
    in_step: bool,
    /// Of the screen that was learned from.
    step: Option<f64>,
    works: VecDeque<Work>,
    /// Pictures since a change; so many before a shorter one.
    since: usize,
    sure: usize,
    /// The last change was to a shorter one.
    tried: bool,
    /// When the work on the picture began that is not shown yet.
    begun: Option<f64>,
    /// The refresh that the last picture was handed over for.
    shown: Option<f64>,
    /// When the card is done with that one.
    drawn: f64,
    /// The last picture, when the card may be at it.
    before: Option<Asked<W::Mark>>,
}

impl<W: World> Pace<W> {
    fn new(world: W) -> Self {
        Self {
            world,
            on: true,
            rests: false,
            stays: 1,
            ahead: false,
            in_step: false,
            step: None,
            works: VecDeque::with_capacity(MANY),
            since: 0,
            sure: MANY,
            tried: false,
            begun: None,
            shown: None,
            drawn: 0.0,
            before: None,
        }
    }

    /// The work on a picture of a movement begins.
    fn begin(&mut self) {
        self.begun = Some(self.world.now());
    }

    /// It is over, also when nothing was drawn.
    fn end(&mut self) {
        self.begun = None;
    }

    /// Seconds until the next picture is begun, *shortest* at least, so that it is ready when
    /// Windows waits for it; None when that is not known.
    fn waits(&mut self, shortest: f64) -> Option<f64> {
        let screen = if self.in_step { self.world.screen()? } else { return None };
        let now = self.world.now();
        let stays = f64::from(self.stays) * screen.step;
        let Some(shown) = self.shown.filter(|_| !self.works.is_empty()) else {
            return Some(shortest);
        };
        if now - shown > FAST_ENOUGH + stays {
            return Some(shortest); // nothing moved lately
        }
        // When a longer time was just chosen, it would be waited for twice.
        Some((self.begins(&screen, shown) - now).min(stays).max(shortest))
    }

    /// When to begin the next picture.
    fn begins(&self, screen: &Refresh, shown: f64) -> f64 {
        let next = self.next(screen, shown);
        if !self.ahead {
            return next + screen.wants - self.needs(SURE, false);
        }
        if self.needs(LATE, true) + BETWEEN > f64::from(self.stays) * screen.step {
            // Each as it is ready: asked for when the card is free, or it would only grow old.
            return self.drawn - self.usual(SURE, |own| own.program);
        }
        // Nobody holds it any more when it is drawn: so it comes in the middle of its time.
        next + (screen.opens + screen.closes) / 2.0 - self.needs(MIDDLE, false)
    }

    /// All of the picture is asked for: wait until it can be handed over. False when it has no
    /// moment of its own: then the driver may wait for the screen by itself.
    fn hold(&mut self) -> bool {
        let begun = self.begun.take();
        self.in_step = begun.is_some() && self.on && !self.rests && self.world.awake();
        let screen = if self.in_step { self.world.screen() } else { None };
        let (Some(begun), Some(screen)) = (begun, screen) else {
            // A single picture is shown at once.
            self.forget();
            self.shown = None;
            return false;
        };
        let (asked, mark) = (self.world.now(), self.world.mark());
        let free = asked.max(self.finish_before(screen.step));
        if self.ahead {
            self.before = Some(Asked { mark, program: asked - begun, free });
            let card = if self.works.is_empty() { 0.0 } else { self.usual(MIDDLE, |own| own.card) };
            self.drawn = free + card;
        } else {
            self.world.reached(mark, CARD_WAITS);
            self.drawn = self.world.now();
            let work = Work { program: asked - begun, card: self.drawn - asked };
            self.learn(work, screen.step);
        }
        let first = screen.after(self.drawn - screen.closes);
        let mut planned = self.shown.map_or(first, |own| first.max(self.next(&screen, own)));
        if self.ahead && planned - first > 0.5 * f64::from(self.stays) * screen.step {
            // The mouse asked for one in between. Nobody holds it, so it is seen when it is
            // drawn, and the next one is not to wait for the time that was planned.
            planned = first;
        }
        self.shown = Some(planned);
        if !self.ahead {
            self.until(planned + screen.opens);
        }
        true
    }

    /// Wait until the card has drawn the picture before this one: when that was.
    fn finish_before(&mut self, step: f64) -> f64 {
        let Some(before) = self.before.take() else { return 0.0 };
        let ready = self.world.reached(before.mark, CARD_WAITS);
        self.learn(Work { program: before.program, card: ready - before.free }, step);
        ready
    }

    fn forget(&mut self) {
        if let Some(own) = self.before.take() {
            self.world.forget(own.mark);
        }
    }

    /// The refresh for the next picture, when the last one, *shown* then, has stayed long enough.
    fn next(&self, screen: &Refresh, shown: f64) -> f64 {
        screen.after(shown + (f64::from(self.stays) - 0.5) * screen.step)
    }

    fn until(&mut self, moment: f64) {
        let left = moment - self.world.now();
        if left > WATCHED {
            self.world.sleep(left - WATCHED);
        }
        while self.world.now() < moment {
            std::hint::spin_loop();
        }
    }

    /// Seconds of *what* that were enough for the last pictures but for a share of *late*.
    fn usual(&self, late: f64, what: impl Fn(&Work) -> f64) -> f64 {
        let mut found: Vec<f64> = self.works.iter().map(what).collect();
        found.sort_unstable_by(f64::total_cmp);
        found[((1.0 - late) * (found.len() - 1) as f64) as usize]
    }

    fn needs(&self, late: f64, ahead: bool) -> f64 {
        self.usual(late, |own| own.needs(ahead))
    }

    /// Fit how long the pictures stay, and who waits for whom, to one more of them.
    fn learn(&mut self, work: Work, step: f64) {
        if self.step != Some(step) {
            self.step = Some(step); // the window is on another screen now
            self.change(1, self.ahead, false);
        }
        if self.works.len() == MANY {
            self.works.pop_front();
        }
        self.works.push_back(work);
        self.since += 1;
        if self.works.len() < FEW {
            return;
        }
        let longer = self.fitting(LATE, step, 0.0);
        if self.helps(step) {
            self.change(refreshes(self.needs(LATE, true), step), true, true);
        } else if longer > self.stays {
            // Shorter was tried and soon too short: not again so soon.
            let is_too_short = self.tried && self.since < 2 * MANY;
            self.sure = if is_too_short { MOST.min(2 * self.sure) } else { MANY };
            self.change(longer, self.ahead, false);
        } else if self.since >= self.sure {
            let air = AIR * step;
            let shorter = self.fitting(SURE, step, air);
            let alone = || lasts(self.needs(SURE, false) + air, step);
            if shorter < self.stays {
                self.change(shorter, self.ahead, true);
            } else if self.ahead && alone() <= lasts(self.needs(LATE, true), step) {
                self.change(self.stays, false, false); // as many without being ahead
            }
        }
    }

    /// How many refreshes the pictures stay for all but a share of *late* to fit. When that is
    /// long and most of them need much less, each comes as it is ready: a few slow ones would
    /// cost every other a wait that can be seen.
    fn fitting(&self, late: f64, step: f64, air: f64) -> u32 {
        let stays = refreshes(self.needs(late, self.ahead) + air, step);
        let seconds = f64::from(stays) * step;
        let usual = self.needs(MIDDLE, self.ahead) + BETWEEN;
        if seconds > FAST_ENOUGH && usual < FILLED * seconds { 1 } else { stays }
    }

    /// Whether more pictures come when the program goes ahead of the card. That the card takes no
    /// longer beside the program than after it is a hope: when it was wrong, not again so soon.
    fn helps(&self, step: f64) -> bool {
        let sure = if self.sure == MANY { FEW } else { self.sure };
        !self.ahead
            && self.since >= sure
            && lasts(self.needs(LATE, true), step) < WORTH * lasts(self.needs(LATE, false), step)
    }

    fn change(&mut self, stays: u32, ahead: bool, tried: bool) {
        (self.tried, self.stays, self.ahead, self.since) = (tried, stays, ahead, 0);
        self.works.clear();
    }
}
