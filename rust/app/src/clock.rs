//! The time line of the player bar: where the loop is that the object plays, and how it is
//! written. The twin of app/scrub_bar.py.
use std::sync::atomic::{AtomicU64, Ordering};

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

    #[test]
    fn times_are_written_as_players_do() {
        let text = |length, at| Loop { length, lead: 0.0 }.text(at);
        assert_eq!(text(4.0, 1.31), "1.3 / 4.0 s");
        assert_eq!(text(125.0, 42.9), "0:42 / 2:05");
        assert_eq!(text(3725.0, 61.0), "1:01 / 1:02:05");
    }
}
