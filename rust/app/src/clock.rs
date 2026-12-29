//! The time line of the player bar: where the loop is that the object plays, and how it is
//! written. The twin of app/scrub_bar.py.
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use anno_files::clock::Clock;
use anno_files::game::Which;

use crate::daylight;
use crate::wishes::{Time, Wishes};

const LAST: f64 = 0.999; // of the whole: at its very end a loop is at its start again
const SHORT: f64 = 10.0; // seconds: a loop up to this long is read in tenths
/// Pictures a second when it is moved one by one (TIMELINE_FPS in app/mesh_viewer.py).
pub const FRAMES: f64 = 30.0;

/// The second that is in the picture; the thread that draws tells it to that of the window.
static SHOWN: AtomicU64 = AtomicU64::new(0);

pub fn shows(seconds: f64) {
    SHOWN.store(seconds.to_bits(), Ordering::Relaxed);
}

pub fn shown() -> f64 {
    f64::from_bits(SHOWN.load(Ordering::Relaxed))
}

/// The day of a game, in thousandths of a second: how long it is, and when its named times are.
#[derive(Clone)]
struct DayOf {
    which: Which,
    long: u32,
    named: Vec<(Time, u32)>,
}

/// Of each game that was opened and whose clock was found.
static DAYS: Mutex<Vec<DayOf>> = Mutex::new(Vec::new());
/// Where the day is that goes on by itself.
static COME_TO: AtomicU32 = AtomicU32::new(0);

/// A step of both games takes this long, in thousandths of a second (`Clock::day` names the places
/// in the exes): so often the light is asked for while the day goes on.
const STEP: f64 = 100.0;
const MINUTES: u16 = 1440;

pub fn knows(which: Which, clock: &Clock) {
    let Some(long) = clock.day.map(|own| (own * 1000.0) as u32).filter(|own| *own > 0) else {
        return;
    };
    let mut days = DAYS.lock().unwrap_or_else(PoisonError::into_inner);
    if !days.iter().any(|own| own.which == which) {
        days.push(DayOf { which, long, named: daylight::named_times(clock) });
    }
}

fn day_of(which: Option<Which>) -> Option<DayOf> {
    let days = DAYS.lock().unwrap_or_else(PoisonError::into_inner);
    days.iter().find(|own| Some(own.which) == which).cloned()
}

impl DayOf {
    /// So long after midnight that *time* is.
    fn at(&self, time: Time) -> Option<u32> {
        match time {
            Time::At(own) => Some(own % self.long),
            _ => self.named.iter().find(|own| own.0 == time).map(|own| own.1),
        }
    }

    fn minute(&self, at: u32) -> u16 {
        (u64::from(at) * u64::from(MINUTES) / u64::from(self.long)) as u16
    }

    /// The first moment of that minute.
    fn moment(&self, minute: u16) -> u32 {
        (u64::from(minute) * u64::from(self.long)).div_ceil(u64::from(MINUTES)) as u32
    }
}

/// The time that the light of the game is drawn for. None: a studio lights the object, or the
/// clock of the game was not found.
pub fn time(which: Option<Which>, wishes: &Wishes) -> Option<Time> {
    let (day, time) = (day_of(which)?, wishes.time()?);
    let at = if wishes.runs { COME_TO.load(Ordering::Relaxed) } else { day.at(time)? };
    Some(Time::At(at))
}

/// The day will go on from the time of *wishes*.
pub fn begins(which: Option<Which>, wishes: &Wishes) {
    let mut stands = *wishes;
    stands.runs = false;
    if let Some(Time::At(own)) = time(which, &stands) {
        COME_TO.store(own, Ordering::Relaxed);
    }
}

/// The same as the minute of a day of 24 hours.
pub fn minute(which: Option<Which>, wishes: &Wishes) -> Option<u16> {
    let day = day_of(which)?;
    Some(day.minute(day.at(time(which, wishes)?)?))
}

/// The time at which that minute begins.
pub fn at_minute(which: Option<Which>, minute: u16) -> Option<Time> {
    Some(Time::At(day_of(which)?.moment(minute)))
}

/// A day that goes on by itself.
#[derive(Default)]
pub struct Running {
    /// The second at which it was asked last, and thousandths of ours that no step has taken yet.
    last: Option<f64>,
    left: f64,
}

impl Running {
    /// The time that it has come to at the second *now*, when that is another one: each step moves
    /// it on by a step at the speed of *wishes*, as both games do. *stands*: it does not go on now.
    pub fn goes(
        &mut self,
        (which, wishes): (Option<Which>, &Wishes),
        now: f64,
        stands: bool,
    ) -> Option<Time> {
        self.goes_in(day_of(which), wishes, now, stands)
    }

    fn goes_in(
        &mut self,
        day: Option<DayOf>,
        wishes: &Wishes,
        now: f64,
        stands: bool,
    ) -> Option<Time> {
        let gone = (now - self.last.replace(now).unwrap_or(now)).max(0.0);
        let time = wishes.time().filter(|_| wishes.runs);
        let Some((day, time)) = day.zip(time) else {
            *self = Self::default();
            return None;
        };
        let at = day.at(time)?;
        COME_TO.store(at, Ordering::Relaxed);
        if stands {
            return None;
        }
        self.left += gone * 1000.0;
        let steps = (self.left / STEP).floor();
        if steps < 1.0 {
            return None;
        }
        self.left -= steps * STEP;
        let on = steps * STEP * f64::from(wishes.pace) / 100.0;
        let at = (u64::from(at) + on.round() as u64) % u64::from(day.long);
        COME_TO.store(at as u32, Ordering::Relaxed);
        Some(Time::At(at as u32))
    }
}

/// A minute of the day as clocks show it.
pub fn of_day(minute: u16) -> String {
    format!("{}:{:02}", minute / 60, minute % 60)
}

/// The minute of the day that was typed: "13:05", "13.05" or the hour alone. None: it is none.
pub fn typed(text: &str) -> Option<u16> {
    let (hour, minute) = text.trim().split_once([':', '.', ',']).unwrap_or((text.trim(), "0"));
    let (hour, minute) = (hour.trim().parse::<u16>().ok()?, minute.trim().parse::<u16>().ok()?);
    (hour <= 24 && minute < 60 && hour * 60 + minute <= MINUTES)
        .then_some((hour * 60 + minute) % MINUTES)
}

/// What repeats after *length* seconds, but the first *lead* of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loop {
    pub length: f64,
    pub lead: f64,
}

impl Loop {
    /// Where it is after so many *seconds*; before its beginning: so far before its end.
    pub fn at(&self, seconds: f64) -> f64 {
        if self.length <= 0.0 || (0.0..self.length).contains(&seconds) {
            seconds
        } else if seconds < 0.0 {
            seconds.rem_euclid(self.length)
        } else if self.length <= self.lead {
            seconds
        } else {
            self.lead + (seconds - self.lead).rem_euclid(self.length - self.lead)
        }
    }

    /// The second at that *share* of the line.
    pub fn second(&self, share: f32) -> f64 {
        f64::from(share).clamp(0.0, LAST) * self.length
    }

    pub fn share(&self, seconds: f64) -> f32 {
        if self.length > 0.0 { (self.at(seconds) / self.length) as f32 } else { 0.0 }
    }

    /// "0:42 / 2:05", or "1.3 / 4.0 s" of a short one.
    pub fn text(&self, seconds: f64) -> String {
        let end = if self.length < SHORT { " s" } else { "" };
        let written = |own| written(own, self.length);
        format!("{} / {}{end}", written(self.at(seconds)), written(self.length))
    }
}

/// What the time says when the mouse rests on it (`_time_tip` in app/mesh_viewer.py). *moved*: how
/// many joints the clip moves; *plays*: the name and length of the animation, "": it has no name.
pub fn told(own: &Loop, seconds: f64, moved: usize, plays: &str) -> String {
    let frames = |seconds: f64| (seconds * FRAMES) as u64;
    let (at, all) = (frames(own.at(seconds)), (own.length * FRAMES).round());
    let tracks = if moved == 1 { "1 track".into() } else { format!("{moved} tracks") };
    let long = || format!("{:.1} s", own.length);
    let clip = if plays.is_empty() { long() } else { plays.into() };
    format!("Frame {at} of {all}\nClip {clip} · {tracks}")
}

/// *seconds* as players write them; tenths when the *whole* is short.
pub fn written(seconds: f64, whole: f64) -> String {
    if whole < SHORT {
        return format!("{seconds:.1}");
    }
    let all = seconds as u64;
    let (hours, minutes, left) = (all / 3600, all / 60 % 60, all % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{left:02}")
    } else {
        format!("{minutes}:{left:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loop_goes_on_after_its_lead() {
        let own = Loop { length: 10.0, lead: 4.0 };
        // As loop_clock and _record_time of the Python program have them.
        assert_eq!([3.0, 10.0, 17.0, -1.0].map(|at| own.at(at)), [3.0, 4.0, 5.0, 9.0]);
        assert_eq!((own.second(1.0), own.share(5.0)), (9.99, 0.5));
    }

    #[test]
    fn the_hint_says_which_picture_of_the_clip_it_is() {
        let own = Loop { length: 4.0, lead: 0.0 };
        let work = told(&own, 5.5, 35, "Work · 4.0 s");
        assert_eq!(work, "Frame 45 of 120\nClip Work · 4.0 s · 35 tracks");
        assert_eq!(told(&own, 0.0, 1, ""), "Frame 0 of 120\nClip 4.0 s · 1 track");
    }

    /// Made up: a day of ten minutes.
    fn day() -> DayOf {
        DayOf { which: Which::Anno1800, long: 600_000, named: vec![(Time::Dawn, 150_000)] }
    }

    #[test]
    fn each_minute_of_the_clock_comes_back_from_its_moment() {
        let own = day();
        assert!((0..MINUTES).all(|minute| own.minute(own.moment(minute)) == minute));
        assert_eq!((own.at(Time::Dawn), own.at(Time::Dusk)), (Some(150_000), None));
        assert_eq!((own.minute(150_000), own.at(Time::At(600_001))), (360, Some(1)));
    }

    #[test]
    fn a_day_goes_on_in_steps_at_the_speed_that_was_chosen() {
        let mut wishes = Wishes::default();
        wishes.time = Time::Dawn;
        let mut own = Running::default();
        assert_eq!(own.goes_in(Some(day()), &wishes, 1.0, false), None); // it does not go on
        wishes.runs = true;
        assert_eq!(own.goes_in(Some(day()), &wishes, 2.0, false), None);
        assert_eq!(own.goes_in(Some(day()), &wishes, 2.05, false), None);
        assert_eq!(own.goes_in(Some(day()), &wishes, 2.125, false), Some(Time::At(150_100)));
        // A pause and a show hold it, and nothing is made up for after them.
        assert_eq!(own.goes_in(Some(day()), &wishes, 9.0, true), None);
        (wishes.time, wishes.pace) = (Time::At(599_900), 500);
        assert_eq!(own.goes_in(Some(day()), &wishes, 9.1, false), Some(Time::At(400)));
        // Of a game whose clock was not found.
        assert_eq!(own.goes((None, &wishes), 10.0, false), None);
    }

    #[test]
    fn a_time_is_typed_as_people_write_it() {
        let all = ["13:05", " 7.30 ", "7", "24", "24:01", "12:60", "noon"].map(typed);
        assert_eq!(all, [Some(785), Some(450), Some(420), Some(0), None, None, None]);
        assert_eq!((of_day(785), of_day(5)), ("13:05".into(), "0:05".into()));
    }

    #[test]
    fn times_are_written_as_players_do() {
        let text = |length, at| Loop { length, lead: 0.0 }.text(at);
        assert_eq!(text(4.0, 1.31), "1.3 / 4.0 s");
        assert_eq!(text(125.0, 42.9), "0:42 / 2:05");
        assert_eq!(text(3725.0, 61.0), "1:01 / 1:02:05");
    }
}
