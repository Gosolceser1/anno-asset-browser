//! Finds what holds the pictures up, and what would make them faster: app/bottleneck.py and
//! app/what_if.py. For some seconds it watches the pictures as they are; then it leaves out one
//! thing at a time, in turns, and looks how much sooner the pictures come. That is the proof: with
//! the graphics card as the limit, less work for the program wins nothing.
use std::collections::VecDeque;
use std::fmt::Write as _;
use std::time::{Duration, Instant};

use crate::trace::{Numbers, Trace};

const WATCHES: f64 = 4.0; // seconds of the first part
const ROUNDS: usize = 3;
const SKIPPED: usize = 3; // pictures after each change, until it has settled
const EACH: usize = 10; // pictures after that, one after the other as fast as they come
const ALONE: usize = 6; // and those before which the card has nothing left to draw
const SLOWER: f64 = 0.002; // seconds that the program works longer, to see whether that matters
const WORTH: f64 = 0.0005; // seconds: less is not worth a word
const NAMED: usize = 3;

/// What is left out for a moment, or done on top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Without {
    Pixels,
    Moving,
    /// Drawing the people.
    People,
    SunShadow,
    LampShadows,
    Corners,
    Dust,
    Cloth,
    /// Those beside an open model, with their lines.
    Names,
    SmoothEdges,
    /// Nothing: the program works longer.
    Slower,
}

impl Without {
    pub const ALL: [Self; 11] = [
        Self::Pixels,
        Self::Moving,
        Self::People,
        Self::SunShadow,
        Self::LampShadows,
        Self::Corners,
        Self::Dust,
        Self::Cloth,
        Self::Names,
        Self::SmoothEdges,
        Self::Slower,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Pixels => "three quarters of the pixels",
            Self::Moving => "working out people and moving parts",
            Self::People => "drawing the people",
            Self::SunShadow => "sun shadow",
            Self::LampShadows => "shadows of the lamps",
            Self::Corners => "darker corners",
            Self::Dust => "smoke and dust",
            Self::Cloth => "moving cloth",
            Self::Names => "names and lines",
            Self::SmoothEdges => "smooth edges",
            Self::Slower => "(the program works longer)",
        }
    }

    /// Work on for a while, for `Slower`.
    pub fn works() {
        let until = Instant::now() + Duration::from_secs_f64(SLOWER);
        while Instant::now() < until {
            std::hint::spin_loop();
        }
    }
}

/// What the picture has to do next for it.
pub enum Next {
    Goes,
    /// Leave that out from now on, and do not wait for the screen; and say so.
    Leaves(Option<Without>, String),
    /// All is over; the report.
    Ended(String),
}

pub struct Finder {
    begun: Instant,
    goal: f64,
    /// The pictures as they are, and what was found of them.
    first: Option<(Numbers, String)>,
    plan: VecDeque<Option<Without>>,
    all: usize,
    /// Pictures since the last change.
    count: usize,
    /// All that was measured, each with what was left out.
    found: Vec<(Option<Without>, Numbers)>,
}

impl Finder {
    /// *goal*: milliseconds between two pictures of the screen; *has*: what the picture has of all.
    pub fn new(goal: f64, has: impl FnMut(&Without) -> bool) -> Self {
        let tries: Vec<_> = Without::ALL.into_iter().filter(has).collect();
        let mut plan = VecDeque::new();
        for round in 0..ROUNDS {
            // Another order each time, that what changes slowly does not always hit the same one.
            for (number, at) in (0..tries.len()).enumerate() {
                if number % 3 == 0 {
                    plan.push_back(None);
                }
                plan.push_back(Some(tries[(at * 3 + round * 2) % tries.len()]));
            }
        }
        let all = plan.len();
        Self { begun: Instant::now(), goal, first: None, plan, all, count: 0, found: Vec::new() }
    }

    /// A picture is on the screen; *trace* measures them.
    pub fn picture(&mut self, trace: &mut Trace) -> Result<Next, String> {
        if self.first.is_none() {
            if self.begun.elapsed().as_secs_f64() < WATCHES {
                return Ok(Next::Goes);
            }
            let Some(own) = trace.numbers(SKIPPED, usize::MAX) else { return Ok(Next::Goes) };
            self.first = Some((own, trace.steps_and_late()));
        } else {
            self.count += 1;
            if self.count >= SKIPPED + EACH {
                trace.waits_for_card();
            }
            if trace.seen() < SKIPPED + EACH + ALONE {
                return Ok(Next::Goes);
            }
            if let (Some(own), Some(numbers)) =
                (self.plan.pop_front(), trace.numbers(SKIPPED, SKIPPED + EACH))
            {
                self.found.push((own, numbers));
            }
        }
        self.count = 0;
        *trace = Trace::new(self.goal)?;
        let Some(&next) = self.plan.front() else { return Ok(Next::Ended(self.report())) };
        let done = 100 * (self.all - self.plan.len()) / self.all.max(1);
        let what = next.map_or("as it is".into(), |own| format!("without: {}", own.name()));
        Ok(Next::Leaves(next, format!("Looking for the bottleneck: {done} %, {what}")))
    }

    /// The middle of all that was measured so.
    fn of(&self, own: Option<Without>) -> Numbers {
        let own: Vec<_> = self.found.iter().filter(|one| one.0 == own).map(|one| one.1).collect();
        let middle = |of: fn(&Numbers) -> f64| crate::trace::middle(own.iter().map(of).collect());
        Numbers {
            apart: middle(|own| own.apart),
            program: middle(|own| own.program),
            card: middle(|own| own.card),
        }
    }

    fn report(&self) -> String {
        let as_it_is = self.of(None);
        let mut tried: Vec<(Without, Numbers)> = Vec::new();
        for own in Without::ALL {
            if own != Without::Slower && self.found.iter().any(|one| one.0 == Some(own)) {
                tried.push((own, self.of(Some(own))));
            }
        }
        tried.sort_by(|a, b| a.1.apart.total_cmp(&b.1.apart));
        let slower = self.of(Some(Without::Slower));
        let nothing = (as_it_is, String::new());
        let (first, steps) = self.first.as_ref().unwrap_or(&nothing);
        let mut out = told(self.goal, first, &as_it_is, &tried, slower.apart);
        out += steps;
        out
    }
}

/// All in milliseconds. *slower*: how far apart the pictures are when the program works longer.
fn told(
    goal: f64,
    first: &Numbers,
    own: &Numbers,
    tried: &[(Without, Numbers)],
    slower: f64,
) -> String {
    let often = |apart: f64| if apart > 0.0 { 1000.0 / apart } else { 0.0 };
    let is_card = own.card > own.program;
    let limit = if own.program.max(own.card) <= goal {
        let (now, screen) = (often(first.apart), often(goal));
        format!("Fast enough: {now:.0} pictures a second, the screen shows {screen:.0}")
    } else if is_card {
        "The graphics card holds the pictures up".into()
    } else {
        "The program holds the pictures up".into()
    };
    let mut out = format!(
        "{limit}\n\n  {:.0} pictures a second as you see them, {:.0} when none waits for the \
         screen.\n  For each picture the program works {:.1} ms and the graphics card {:.1} ms; \
         the screen wants one every {goal:.1} ms.\n",
        often(first.apart),
        often(own.apart),
        own.program,
        own.card
    );
    // Writing into a text never fails.
    if slower > 0.0 && own.apart > 0.0 {
        let worth = ((slower - own.apart) / (SLOWER * 1000.0)).clamp(0.0, 1.0);
        _ = writeln!(
            out,
            "  1 ms less work for the program brings each picture {worth:.1} ms earlier (tried \
             with {:.0} ms more).",
            SLOWER * 1000.0
        );
    }
    let gain = |one: &Numbers| {
        if is_card { own.card - one.card } else { own.program - one.program }
    };
    let mut best: Vec<_> = tried.iter().map(|one| (one.0.name(), gain(&one.1))).collect();
    best.retain(|one| one.1 > WORTH * 1000.0);
    best.sort_by(|a, b| b.1.total_cmp(&a.1));
    if !best.is_empty() {
        let best = best.iter().take(NAMED).map(|(name, gain)| format!("{name} ({gain:.1} ms)"));
        let side = if is_card { "on the card" } else { "in the program" };
        _ = writeln!(out, "  Most to gain {side}: {}.", best.collect::<Vec<_>>().join(", "));
    }
    out += "\nWHAT EACH THING COSTS\n  (left out for a moment, the most gained first)\n";
    out += "  pictures a second     program        card   left out\n";
    _ = writeln!(
        out,
        "  {:8.1}         {:8.1} ms {:8.1} ms   nothing",
        often(own.apart),
        own.program,
        own.card
    );
    for (what, one) in tried {
        let (now, more) = (often(one.apart), often(one.apart) - often(own.apart));
        _ = writeln!(
            out,
            "  {now:8.1} {more:+6.1}  {:+8.1} ms {:+8.1} ms   {}",
            one.program - own.program,
            one.card - own.card,
            what.name()
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_names_the_limit_and_what_is_to_gain() {
        let numbers = |apart, program, card| Numbers { apart, program, card };
        let tried = [
            (Without::SunShadow, numbers(6.0, 2.0, 5.0)),
            (Without::Dust, numbers(10.0, 1.9, 9.9)),
        ];
        let own = numbers(10.0, 2.0, 10.0);
        let text = told(6.25, &numbers(12.5, 2.0, 10.0), &own, &tried, 10.0);
        assert!(text.starts_with("The graphics card holds the pictures up\n\n  80 pictures"));
        assert!(text.contains("brings each picture 0.0 ms earlier"));
        assert!(text.contains("Most to gain on the card: sun shadow (5.0 ms).\n"));
        assert!(text.contains("     166.7  +66.7      +0.0 ms     -5.0 ms   sun shadow\n"));
        let quick = numbers(2.0, 1.0, 2.0);
        assert!(told(6.25, &numbers(6.25, 1.0, 2.0), &quick, &[], 3.0).starts_with("Fast enough"));
    }
}
