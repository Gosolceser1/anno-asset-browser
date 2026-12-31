//! Watches every picture and finds what makes them slow: a diagnostic, off by default. It is for
//! the Rust program what app/frame_trace.py is for the Python one: how long the program and the
//! graphics card take for each step of a picture, and what holds the pictures up. No picture
//! waits for its numbers: those of the card are read some pictures later.
use std::collections::VecDeque;
use std::fmt::Write as _;
use std::time::Instant;

use crate::card::{address, functions};
use crate::others::{self, Others};
use crate::system::{GetMonitorInfoW, MonitorFromWindow, Pointer};

const SLOW: f64 = 25.0; // milliseconds: under 40 pictures a second
const WORST: usize = 5; // pictures that are listed one by one
const RECENT: usize = 30; // pictures that tell what is usual
const FEWEST: usize = 5;
const TIMES: f64 = 1.8; // a late one took so many times the usual,
const MORE: f64 = 8.0; // and so many milliseconds more
const TIMESTAMP: u32 = 0x8E28;
const RESULT: u32 = 0x8866;
const IS_THERE: u32 = 0x8867;
const FREE: usize = 512; // moments of the card that are asked for at one time
const RESTS: f64 = 250.0; // milliseconds without a picture: nothing moved
/// The step in which the picture goes to the screen, which may wait for it.
pub const SCREEN: &str = "to the screen";

#[link(name = "user32")]
unsafe extern "system" {
    fn EnumDisplaySettingsW(name: *const u16, which: u32, mode: *mut u32) -> i32;
}

/// Milliseconds between two pictures of the screen that *window* is on; None: Windows does not say.
pub fn refresh(window: Pointer) -> Option<f64> {
    let (mut info, mut mode) = ([0_u32; 26], [0_u32; 55]); // MONITORINFOEXW, DEVMODEW
    (info[0], mode[17]) = (size_of_val(&info) as u32, size_of_val(&mode) as u32); // their sizes
    // SAFETY: both structures have the size that stands in them, and the name in the first ends
    // with 0.
    let is_known = unsafe {
        GetMonitorInfoW(MonitorFromWindow(window, 2), info.as_mut_ptr().cast()) != 0
            && EnumDisplaySettingsW(info[10..].as_ptr().cast(), u32::MAX, mode.as_mut_ptr()) != 0
    };
    let often = mode[46]; // dmDisplayFrequency, 0 or 1: that of the hardware
    (is_known && often > 1).then(|| 1000.0 / f64::from(often))
}

functions! { Moments:
    glGenQueries(count: i32, found: *mut u32);
    glDeleteQueries(count: i32, queries: *const u32);
    glQueryCounter(query: u32, what: u32);
    glGetQueryObjectuiv(query: u32, what: u32, found: *mut u32);
    glGetQueryObjectui64v(query: u32, what: u32, found: *mut u64);
    glFinish();
}

/// The middle of many pictures, in milliseconds: from one to the next, and what the program and
/// the card took for one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Numbers {
    pub apart: f64,
    pub program: f64,
    pub card: f64,
}

/// The milliseconds of one step of a picture.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Step {
    name: &'static str,
    program: f64,
    card: f64,
}

/// A picture whose numbers of the card may still come.
struct Waiting {
    at: f64,
    /// The steps, each with the moment of the card at which it began; and when the last ended.
    steps: Vec<(Step, u32)>,
    end: u32,
}

struct Picture {
    at: f64,
    steps: Vec<Step>,
}

/// What took the time from one picture to the next beside the drawing.
const BETWEEN: &str = "between the pictures: loading, the window, or nothing moved";

impl Picture {
    fn program(&self) -> f64 {
        self.steps.iter().filter(|own| own.name != SCREEN).map(|own| own.program).sum()
    }

    fn card(&self) -> f64 {
        self.steps.iter().map(|own| own.card).sum()
    }

    fn whole(&self) -> f64 {
        self.steps.iter().map(|own| own.program).sum()
    }
}

pub struct Trace {
    moments: Moments,
    free: Vec<u32>,
    begun: Instant,
    /// When the step of now began.
    since: Instant,
    steps: Vec<(Step, u32)>,
    waiting: VecDeque<Waiting>,
    done: Vec<Picture>,
    /// Milliseconds between two pictures of the screen.
    goal: f64,
    others: Others,
}

impl Drop for Trace {
    fn drop(&mut self) {
        self.forget();
    }
}

/// The *name* of what a picture does from now on, if somebody watches.
pub fn mark(trace: &mut Option<Trace>, name: &'static str) {
    trace.iter_mut().for_each(|own| own.step(name));
}

impl Trace {
    pub fn new(goal: f64) -> Result<Self, String> {
        let (moments, mut free) = (Moments::load()?, vec![0; FREE]);
        // SAFETY: the context of the Card is current on this thread; the list has room for FREE
        // names.
        unsafe { (moments.glGenQueries)(FREE as i32, free.as_mut_ptr()) };
        let now = Instant::now();
        let (steps, waiting, done) = (Vec::new(), VecDeque::new(), Vec::new());
        Ok(Self {
            moments,
            free,
            begun: now,
            since: now,
            steps,
            waiting,
            done,
            goal,
            others: Others::new(),
        })
    }

    /// Those that wait too long give theirs back.
    fn moment(&mut self) -> u32 {
        if self.free.is_empty()
            && let Some(own) = self.waiting.pop_front()
        {
            self.free.extend(own.steps.iter().map(|own| own.1));
            self.free.push(own.end);
        }
        let own = self.free.pop().unwrap_or(0);
        if own != 0 {
            // SAFETY: the context of the Card is current on this thread; numbers only.
            unsafe { (self.moments.glQueryCounter)(own, TIMESTAMP) };
        }
        own
    }

    fn ends_step(&mut self) {
        let now = Instant::now();
        if let Some((step, _)) = self.steps.last_mut() {
            step.program = (now - self.since).as_secs_f64() * 1000.0;
        }
        self.since = now;
    }

    /// From now on it is the step with that *name*.
    pub fn step(&mut self, name: &'static str) {
        self.ends_step();
        let moment = self.moment();
        self.steps.push((Step { name, program: 0.0, card: 0.0 }, moment));
    }

    /// The picture is on the screen.
    pub fn ends(&mut self) {
        self.ends_step();
        let end = self.moment();
        let at = self.begun.elapsed().as_secs_f64();
        let steps = std::mem::take(&mut self.steps);
        self.waiting.push_back(Waiting { at, steps, end });
        self.reads();
    }

    /// Take the numbers of the card that are there.
    fn reads(&mut self) {
        while let Some(own) = self.waiting.front() {
            let mut is_there = 0;
            // SAFETY: the context of the Card is current on this thread; the driver writes one
            // number.
            unsafe { (self.moments.glGetQueryObjectuiv)(own.end, IS_THERE, &mut is_there) };
            if is_there == 0 && own.end != 0 {
                return;
            }
            let Some(own) = self.waiting.pop_front() else { return };
            let read = |query: u32| {
                let mut found = 0;
                // SAFETY: the context of the Card is current on this thread; the driver writes one
                // number.
                unsafe { (self.moments.glGetQueryObjectui64v)(query, RESULT, &mut found) };
                found
            };
            let moments: Vec<u64> =
                own.steps.iter().map(|own| own.1).chain([own.end]).map(read).collect();
            let steps = own.steps.iter().zip(moments.windows(2)).map(|((step, _), at)| {
                let card = at[1].saturating_sub(at[0]) as f64 * 1e-6;
                Step { card, ..*step }
            });
            self.done.push(Picture { at: own.at, steps: steps.collect() });
            self.free.extend(own.steps.iter().map(|own| own.1).chain([own.end]));
        }
    }

    /// While its context is there.
    fn forget(&mut self) {
        let waiting = self.waiting.drain(..);
        let own = waiting.flat_map(|own| own.steps.into_iter().map(|own| own.1).chain([own.end]));
        self.free.extend(own);
        // SAFETY: the context of the Card is current on this thread; the driver reads as many names
        // as the list has.
        unsafe { (self.moments.glDeleteQueries)(self.free.len() as i32, self.free.as_ptr()) };
        self.free.clear();
    }

    /// How many pictures were measured.
    pub fn seen(&self) -> usize {
        self.done.len()
    }

    /// Those of the pictures from *first* on, but how far they are apart only of those before
    /// *alone*; None: too few.
    pub fn numbers(&self, first: usize, alone: usize) -> Option<Numbers> {
        let free = self.done.get(first..alone.min(self.done.len()));
        let apart = numbers(free.filter(|own| own.len() > 2)?).apart;
        let own = if alone < self.done.len() { alone } else { first };
        Some(Numbers { apart, ..numbers(&self.done[own..]) })
    }

    /// Wait until the card has nothing left to draw: its driver waits within any call when it lags
    /// behind, which looks like work of the program.
    pub fn waits_for_card(&self) {
        // SAFETY: the context of the Card is current on this thread.
        unsafe { (self.moments.glFinish)() };
    }

    /// The steps of the first picture that took a millisecond, on the program or the card.
    pub fn first_steps(&self) -> String {
        let steps = self.done.first().map(|own| &own.steps[..]).unwrap_or_default();
        let long = steps.iter().filter(|own| own.program.max(own.card) >= 1.0);
        let line = |own: &Step| format!("\n  {:9.1} {:8.1}  {}", own.program, own.card, own.name);
        long.map(line).collect()
    }

    /// The steps of a picture, and those pictures that came late.
    pub fn steps_and_late(&self) -> String {
        let mut out = String::from("\nEVERY DRAWING STEP\n  (ms for a picture)\n");
        out += "    program     card  step\n";
        steps(&self.done).iter().for_each(|own| line(&mut out, own));
        out += "\nLATE PICTURES\n";
        let late = late(&self.done);
        if late.is_empty() {
            out += "  None in these seconds\n";
        }
        for (own, [took, usual], cause) in late {
            // Writing into a text never fails.
            _ = writeln!(out, "  {:6.2} s  {took:.1} ms instead of {usual:.1}: {cause}", own.at);
        }
        out
    }

    /// One line for the picture, and the report.
    pub fn told(&self) -> (String, String) {
        if self.done.len() < 3 {
            let own = "Too few pictures to say: let something move while it watches";
            return (own.into(), format!("{own}.\n"));
        }
        let mut answer = answer(&self.done, self.goal);
        others::tell(&mut answer, self.others.share());
        let slow = self.done.iter().filter(|own| own.whole() >= SLOW).count();
        let line = format!("{} pictures, {slow} of them slow. {}", self.done.len(), answer[0]);
        (line, report(&self.done, &answer, slow))
    }
}

pub fn middle(mut own: Vec<f64>) -> f64 {
    own.sort_by(f64::total_cmp);
    own.get(own.len() / 2).copied().unwrap_or(0.0)
}

/// The steps of all pictures by their names, in their order: of the program and of the card, per
/// picture.
fn steps(pictures: &[Picture]) -> Vec<Step> {
    let mut found: Vec<Step> = Vec::new();
    for own in pictures.iter().flat_map(|own| &own.steps) {
        match found.iter_mut().find(|step| step.name == own.name) {
            Some(step) => {
                (step.program, step.card) = (step.program + own.program, step.card + own.card);
            }
            None => found.push(*own),
        }
    }
    let many = pictures.len().max(1) as f64;
    for own in &mut found {
        (own.program, own.card) = (own.program / many, own.card / many);
    }
    found
}

fn numbers(pictures: &[Picture]) -> Numbers {
    let of = |own: fn(&Picture) -> f64| middle(pictures.iter().map(own).collect());
    let apart = pictures.windows(2).map(|own| (own[1].at - own[0].at) * 1000.0);
    let apart = middle(apart.filter(|own| *own < RESTS).collect());
    Numbers { apart, program: of(Picture::program), card: of(Picture::card) }
}

/// Those that came far later than the ones before, how long it was and what is usual, and what
/// took the most of that.
fn late(pictures: &[Picture]) -> Vec<(&Picture, [f64; 2], String)> {
    let mut found = Vec::new();
    // Each with the time since the last one was there.
    let took = |at: usize| (pictures[at].at - pictures[at - 1].at) * 1000.0;
    let pause = |at: usize| took(at) - pictures[at].whole();
    for (at, own) in pictures.iter().enumerate().skip(FEWEST) {
        let from = at.saturating_sub(RECENT).max(1);
        let before = &pictures[from..at];
        let usual = middle((from..at).map(took).collect());
        if took(at) < TIMES * usual || took(at) < usual + MORE {
            continue;
        }
        let normal = steps(before);
        let between = pause(at) - middle((from..at).map(pause).collect());
        let more = own.steps.iter().map(|step| {
            let normal = normal.iter().find(|one| one.name == step.name);
            (step.name, step.program - normal.map_or(0.0, |own| own.program))
        });
        let more = more.chain([(BETWEEN, between)]);
        let most = more.max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or(("nothing", 0.0));
        found.push((own, [took(at), usual], format!("{:.1} ms more in: {}", most.1, most.0)));
    }
    found
}

fn line(out: &mut String, own: &Step) {
    // Writing into a text never fails.
    _ = writeln!(out, "{:9.2}{:9.2}  {}", own.program, own.card, own.name);
}

/// What holds the pictures up, in sentences, the most important first.
fn answer(pictures: &[Picture], goal: f64) -> Vec<String> {
    let Numbers { apart, program, card } = numbers(pictures);
    let steps = steps(pictures);
    let dearest = |own: fn(&Step) -> f64| {
        let drawn = steps.iter().filter(|own| own.name != SCREEN);
        drawn.max_by(|a, b| own(a).total_cmp(&own(b))).map_or("nothing", |own| own.name)
    };
    let first = if apart <= goal * 1.1 {
        format!("As fast as the screen ({:.0} a second).", 1000.0 / goal)
    } else if card >= program && card > goal {
        format!("The graphics card is the limit, most of it in: {}.", dearest(|own| own.card))
    } else if program > goal {
        format!("The program is the limit, most of it in: {}.", dearest(|own| own.program))
    } else {
        "The wait between the pictures is the limit, not the drawing.".into()
    };
    let second = format!(
        "A picture: the program {program:.1} ms, the card {card:.1} ms, one comes every \
         {apart:.1} ms. The screen wants one every {goal:.1} ms."
    );
    vec![first, second]
}

fn report(pictures: &[Picture], answer: &[String], slow: usize) -> String {
    let mut took: Vec<f64> = pictures.iter().map(Picture::whole).collect();
    took.sort_by(f64::total_cmp);
    let share = |own: f64| took[((took.len() as f64 * own) as usize).min(took.len() - 1)];
    let mut out = String::from("ANSWER\n");
    // Writing into a text never fails.
    answer.iter().for_each(|own| _ = writeln!(out, "  {own}"));
    _ = writeln!(out, "\n{} pictures watched, {slow} slower than {SLOW:.0} ms", pictures.len());
    _ = writeln!(
        out,
        "middle {:.1} ms, 19 of 20 under {:.1} ms, worst {:.1} ms\n\nSTEPS, ms for a picture\n  \
         program     card  step",
        share(0.5),
        share(0.95),
        share(1.0)
    );
    steps(pictures).iter().for_each(|own| line(&mut out, own));
    let mut worst: Vec<&Picture> = pictures.iter().collect();
    worst.sort_by(|a, b| b.whole().total_cmp(&a.whole()));
    for own in worst.into_iter().take(WORST) {
        _ = writeln!(out, "\nWORST: {:.1} ms, {:.2} s after the start", own.whole(), own.at);
        own.steps.iter().for_each(|own| line(&mut out, own));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pictures(program: f64, card: f64, apart: f64) -> Vec<Picture> {
        let picture = |number: u32| {
            let step = |name, program, card| Step { name, program, card };
            let steps = vec![
                step("shadows", program * 0.25, card * 0.75),
                step("model", program * 0.75, card * 0.25),
                step(SCREEN, apart - program, 0.0),
            ];
            Picture { at: f64::from(number) * apart * 0.001, steps }
        };
        (0..20).map(picture).collect()
    }

    #[test]
    fn it_says_what_holds_the_pictures_up() {
        let said = |program, card, apart| answer(&pictures(program, card, apart), 6.25)[0].clone();
        assert_eq!(said(1.0, 2.0, 6.25), "As fast as the screen (160 a second).");
        assert_eq!(
            said(4.0, 12.0, 12.5),
            "The graphics card is the limit, most of it in: shadows."
        );
        assert_eq!(said(20.0, 3.0, 20.5), "The program is the limit, most of it in: model.");
        assert_eq!(
            said(1.0, 2.0, 12.5),
            "The wait between the pictures is the limit, not the drawing."
        );
    }

    #[test]
    fn the_report_lists_the_steps_and_the_worst() {
        let mut own = pictures(4.0, 12.0, 12.5);
        own[7].steps[1].program = 40.0;
        own.iter_mut().skip(7).for_each(|own| own.at += 0.037);
        let text = report(&own, &answer(&own, 6.25), 1);
        assert!(text.contains("20 pictures watched, 1 slower than 25 ms"));
        assert!(text.contains("     1.00     9.00  shadows"));
        assert!(text.contains("WORST: 49.5 ms, 0.12 s after the start"));
        let late = late(&own);
        assert_eq!((late.len(), late[0].2.as_str()), (1, "37.0 ms more in: model"));
    }

    #[test]
    fn a_pause_between_two_pictures_is_late_too() {
        let mut own = pictures(4.0, 12.0, 12.5);
        own.iter_mut().skip(9).for_each(|own| own.at += 0.1);
        let late = late(&own);
        assert_eq!((late.len(), late[0].1.map(f64::round)), (1, [113.0, 13.0]));
        assert!(late[0].2.starts_with("100.0 ms more in: between the pictures"));
    }
}
