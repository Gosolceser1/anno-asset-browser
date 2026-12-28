//! What comes from far away while a show waits for the camera, such as an airship. It has to be
//! there when the camera is, and how long that takes can change: a key ends the round that the
//! camera makes first. Then it comes faster for a while, but it never leaps. A look of the viewer.

const LEAST: f64 = 2.0; // seconds that it comes, at least: one has to see that
const FASTER: f64 = 1.0; // it comes at first so many times as fast as in the show more: it brakes
const HURRIES: f64 = 2.5; // never faster than so many times as in the show,
const LINGERS: f64 = 0.5; // nor slower
const BRAKES: f64 = 3.0; // seconds of the show before it is there for each such time more
const HEAVY: f64 = 0.4; // seconds in which it changes its speed, about
const SOFTLY: f64 = 1.0; // seconds at the end in which it does not try harder to be there in time

/// How far it still is, in seconds of the show at the speed that it has there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nearing {
    first: f64,
    left: f64,
    /// How fast it comes, 1 as in the show.
    runs: f64,
}

impl Nearing {
    /// *until*: the seconds until the camera is there.
    pub fn new(until: f64) -> Self {
        let until = until.max(LEAST);
        let faster = FASTER.min(until / BRAKES);
        let first = until * (1.0 + 0.5 * faster); // what is more goes down evenly
        Self { first, left: first, runs: 1.0 + faster }
    }

    /// Go on by so many *seconds*. *until*: those until the camera is there, None: nobody films
    /// any more.
    pub fn step(&mut self, until: Option<f64>, seconds: f64) {
        let until = until.unwrap_or(0.0);
        let most = HURRIES.min(1.0 + self.left.max(0.0) / BRAKES);
        let wanted = 1.0 + 2.0 * (self.left - until) / until.max(SOFTLY);
        self.runs += (wanted.clamp(LINGERS, most) - self.runs) * (1.0 - (-seconds / HEAVY).exp());
        self.left -= self.runs * seconds;
    }

    /// The seconds of the show until it is there; when it had to go on, less than none.
    pub fn left(&self) -> f64 {
        self.left
    }

    /// How many those were when it was first seen.
    pub fn first(&self) -> f64 {
        self.first
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PICTURE: f64 = 1.0 / 60.0;

    /// (seconds until it is there, the largest change of its speed in a picture, that at the end)
    /// when the camera needs *until* of so many seconds.
    fn comes(first: f64, until: impl Fn(f64) -> Option<f64>) -> [f64; 3] {
        let (mut own, mut now, mut kick) = (Nearing::new(first), 0.0, 0.0_f64);
        while (own.left() > 0.0 || until(now).is_some_and(|own| own > 0.0)) && now < 90.0 {
            let before = own.runs;
            now += PICTURE;
            own.step(until(now), PICTURE);
            kick = kick.max((own.runs - before).abs());
        }
        assert!(own.left() > -0.1, "it goes past");
        [now, kick, own.runs]
    }

    #[test]
    fn it_is_there_when_the_camera_is_and_as_fast_as_the_show_goes_on() {
        for first in [2.0, 5.0, 16.0, 40.0] {
            let [now, kick, runs] = comes(first, |now| Some((first - now).max(0.0)));
            assert!((now - first).abs() < 0.2 && kick < 0.03, "{first}: {now} {kick}");
            assert!((runs - 1.0).abs() < 0.05, "{first}: {runs}");
        }
    }

    #[test]
    fn it_never_leaps_when_the_round_is_ended_or_somebody_takes_the_camera() {
        // After 2 seconds a key is pressed, and the camera is there in 1.
        let ended = |now: f64| Some((if now < 2.0 { 17.0 } else { 3.0 } - now).max(0.0));
        for [now, kick, runs] in
            [comes(17.0, ended), comes(17.0, |now| ended(now).filter(|_| now < 2.0))]
        {
            assert!(
                (5.0..14.0).contains(&now) && kick < 0.07 && runs < 1.25,
                "{now} {kick} {runs}"
            );
        }
        // The way through an open building takes longer than one thought.
        let longer = |now: f64| Some((if now < 14.0 { 36.0 } else { 42.0 } - now).max(0.0));
        let [now, kick, runs] = comes(36.0, longer);
        assert!((now - 42.0).abs() < 0.2 && kick < 0.03 && runs < 1.25, "{now} {kick} {runs}");
    }
}
