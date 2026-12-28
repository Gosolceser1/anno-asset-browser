//! The camera's slow move while the floors of a building lift off: a little around it and up, so
//! that one looks into them (app/opening_shot.py). It ends at once when somebody else moves the
//! camera.
use crate::camera::Camera;

const AROUND: f64 = 0.75; // radians it goes around the building
const LOOKS_DOWN: f64 = 0.46; // radians: from here one sees into the floors
const LONGER: f64 = 1.25; // times the opening: the camera settles last
const LONGEST_STEP: f64 = 0.05; // seconds: a slow picture does not make it jump

/// Where the camera was, where it was left, and the seconds since then.
struct Way {
    begun: (f64, f64),
    left: (f64, f64),
    seconds: f64,
    played: f64,
    last: f64,
}

#[derive(Default)]
pub struct OpeningShot {
    /// The floors lift off, and this knows of it.
    lifts: bool,
    way: Option<Way>,
}

impl OpeningShot {
    /// Go on to the second *now*; *lifts*: so many seconds the floors that lift off now take in
    /// all. While the film camera has it, the *camera* stays. True while it moves.
    pub fn step(&mut self, lifts: Option<f64>, films: bool, now: f64, camera: &mut Camera) -> bool {
        let at = (camera.yaw, camera.pitch);
        let begins = lifts.filter(|_| !self.lifts);
        self.lifts = lifts.is_some();
        if let Some(seconds) = begins {
            self.way = Some(Way { begun: at, left: at, seconds, played: 0.0, last: now });
        }
        let Some(way) = self.way.as_mut().filter(|own| !films && own.left == at) else {
            self.way = None;
            return false;
        };
        way.played += (now - way.last).min(LONGEST_STEP);
        way.last = now;
        let share = (way.played / (LONGER * way.seconds)).min(1.0);
        let eased = share * share * share * (share * (6.0 * share - 15.0) + 10.0);
        let (yaw, pitch) = way.begun;
        camera.yaw = yaw + AROUND * eased;
        camera.pitch = pitch + (LOOKS_DOWN - pitch).max(0.0) * eased;
        way.left = (camera.yaw, camera.pitch);
        if share == 1.0 {
            self.way = None;
        }
        true
    }
}
