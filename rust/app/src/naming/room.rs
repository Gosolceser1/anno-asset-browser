//! The room that the card and the names take beside the open model: app/exploded_room.py. It
//! changes at once, when other names stand there; the camera makes way for it in a glide.

const QUICKNESS: f64 = 9.0; // of the glide, per second: it settles in about 0.6 s
const SETTLED: f64 = 0.0005;
const LONGEST_STEP: f64 = 0.05; // seconds; a slow picture does not make it jump

/// A number that follows its target smoothly.
#[derive(Clone, Copy, Debug, Default)]
struct Glide {
    target: f64,
    shown: f64,
    speed: f64,
}

impl Glide {
    /// Whether it moves.
    fn step(&mut self, seconds: f64) -> bool {
        let away = self.shown - self.target;
        if away.abs() < SETTLED && self.speed.abs() < SETTLED {
            (self.shown, self.speed) = (self.target, 0.0);
            return away != 0.0;
        }
        // A critically damped spring: no jump at the start, no swinging past.
        let fall = (-QUICKNESS * seconds).exp();
        let pull = (self.speed + QUICKNESS * away) * seconds;
        self.speed = (self.speed - QUICKNESS * pull) * fall;
        self.shown = (self.target + (away + pull) * fall).clamp(0.0, 1.0);
        true
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Room {
    /// On the left and on the right, in shares of the width; None: the model is closed.
    sides: Option<[Glide; 2]>,
    /// What was wanted last, in pixels, and the second of the last picture while it moves.
    wanted: Option<[f64; 2]>,
    last: Option<f64>,
}

impl Room {
    /// Go on to so many pixels as are *wanted* of a picture that is *width* wide; whether it
    /// moves. None: the model is closed, and the next room is taken at once. While pieces do not
    /// *move* it goes on to where it was going, or a click would move the camera; only a card
    /// that comes where none was gets its room.
    pub fn step(&mut self, wanted: Option<[f64; 2]>, moves: bool, width: f64, now: f64) -> bool {
        let Some(wanted) = wanted else {
            *self = Self::default();
            return false;
        };
        let kept = match self.wanted {
            Some(before) if !moves && before[0] == 0.0 => [wanted[0], before[1]],
            Some(before) if !moves => before,
            _ => wanted,
        };
        self.wanted = Some(kept);
        let share = kept.map(|own| (own / width.max(1.0)).min(1.0));
        let Some(sides) = &mut self.sides else {
            self.sides = Some(share.map(|own| Glide { target: own, shown: own, speed: 0.0 }));
            return true;
        };
        let seconds = self.last.map_or(0.0, |last| (now - last).clamp(0.0, LONGEST_STEP));
        let mut goes_on = false;
        for (side, target) in sides.iter_mut().zip(share) {
            side.target = target;
            goes_on |= side.step(seconds);
        }
        self.last = goes_on.then_some(now);
        goes_on
    }

    /// The pixels now.
    pub fn pixels(&self, width: f64) -> [f64; 2] {
        self.sides.map_or([0.0; 2], |own| own.map(|side| side.shown * width.max(1.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_is_made_in_a_glide_and_a_click_does_not_change_it() {
        let mut own = Room::default();
        assert!(own.step(Some([0.0, 100.0]), true, 1000.0, 0.0));
        assert_eq!(own.pixels(1000.0), [0.0, 100.0]);
        own.step(Some([0.0, 300.0]), false, 1000.0, 0.1);
        assert_eq!(own.pixels(1000.0), [0.0, 100.0]);
        let mut now = 0.2;
        while own.step(Some([200.0, 100.0]), false, 1000.0, now) {
            now += 0.02;
            assert!(now < 3.0);
        }
        assert_eq!(own.pixels(1000.0), [200.0, 100.0]);
        assert!(!own.step(None, false, 1000.0, now));
    }
}
