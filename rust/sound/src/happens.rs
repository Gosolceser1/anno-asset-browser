//! What somebody tells while it plays: shots, hits, a building that falls. Each begins in its own moment, so only little may
//! wait in the output.
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Instant;

use crate::clip::Frame;
use crate::ear::Ears;
use crate::mixer::{Makes, Mixer};
use crate::player::Feed;

/// Seconds that wait in the output. Who tells something tells it earlier than that. The viewer's choice.
const MOST: f64 = 0.15;

/// Something that happens to an asset of the game, which has a list of sounds for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum What {
    /// A projectile leaves, and it hits.
    Launch,
    Impact,
    /// Those of one attack leave: once for all of them, where the attacker is. Anno 1800 alone.
    Volley,
    /// A building becomes a ruin.
    Ruined,
    /// It begins to move, or to fly.
    Moves,
}

/// Which asset.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Whose {
    Asset(i64),
    /// The first one that shows this file and has such a list.
    File(String),
}

/// What is told, each with its moment.
pub enum Told {
    Once(Makes, Instant),
    /// It is played once too, and is cut off when that number ends.
    Flies(usize, Makes, Instant),
    /// It goes on until that number ends.
    Begins(usize, Makes, Instant),
    Ends(usize, Instant),
    /// All that goes on ends now; what is played once is played to its end.
    Over,
}

/// Plays each sound at the moment that is told with it.
pub struct Happens {
    mixer: Mixer,
    told: Receiver<Told>,
    /// What still ends, and the numbers of the others: beyond those that are told.
    ends: Vec<(usize, Instant)>,
    next: usize,
    /// Those that go on.
    begun: Vec<usize>,
}

impl Happens {
    pub fn new(ears: Ears) -> (Self, Sender<Told>) {
        let (tells, told) = channel();
        let mixer = Mixer::new(vec![], ears);
        let next = usize::MAX / 2;
        (Self { mixer, told, ends: Vec::new(), next, begun: Vec::new() }, tells)
    }
}

impl Feed for Happens {
    fn render(&mut self, count: usize, volume: f64) -> Vec<Frame> {
        self.mixer.render(count, volume)
    }

    fn place(&mut self, waiting: f64, _block: f64) {
        // One that is late begins now.
        let left = |at: Instant| {
            (at.saturating_duration_since(Instant::now()).as_secs_f64() - waiting).max(0.0)
        };
        for own in self.told.try_iter() {
            let now = self.mixer.seconds();
            match own {
                Told::Once(makes, at) => {
                    self.next += 1;
                    self.mixer.start(self.next, makes, false, now + left(at));
                }
                Told::Flies(number, makes, at) => {
                    self.mixer.start(number, makes, false, now + left(at));
                }
                Told::Begins(number, makes, at) => {
                    self.begun.push(number);
                    self.mixer.start(number, makes, true, now + left(at));
                }
                Told::Ends(number, at) => self.ends.push((number, at)),
                Told::Over => {
                    self.begun.drain(..).for_each(|own| self.mixer.stop(Some(own)));
                    self.ends.clear();
                }
            }
        }
        for own in self.ends.extract_if(.., |own| left(own.1) <= 0.0) {
            self.mixer.stop(Some(own.0));
        }
    }

    fn most(&self) -> f64 {
        MOST
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use super::*;
    use crate::chance::tests::voice;
    use crate::clip::{Clip, RATE};
    use crate::timeline::{Clips, Owner, Timeline};
    use crate::tree::Playback;

    fn makes() -> Makes {
        let own = Playback { items: vec![(0.0, voice(1))], notes: vec![] };
        let clip = Clip { rate: RATE, frames: vec![[1000, 1000]; 4800].into(), is_mono: false };
        Arc::new(move |start| {
            let clip = clip.clone();
            let clips: Clips = Arc::new(move |_| Some(clip.clone()));
            Timeline::new(&own, start, None, clips, Owner::default())
        })
    }

    /// The first sample that is heard of what is told so many seconds before its moment.
    fn first(early: f64, waiting: f64) -> usize {
        let (mut own, tells) = Happens::new(Ears::new(None, None));
        let at = Instant::now() + Duration::from_secs_f64(early);
        tells.send(Told::Once(makes(), at)).unwrap();
        own.place(waiting, 0.05);
        let heard = own.render(RATE as usize, 1.0);
        heard.iter().position(|own| own[0] != 0).unwrap()
    }

    #[test]
    fn a_shot_is_heard_in_its_moment() {
        // 0.3 s ahead, and 0.1 s wait in the output: 0.2 s into what is mixed next.
        let at = first(0.3, 0.1) as f64 / f64::from(RATE);
        assert!((at - 0.2).abs() < 0.02, "{at}");
        assert_eq!(first(0.0, 0.1), 0); // late: at once
    }

    #[test]
    fn a_shot_in_the_air_is_silent_from_its_hit() {
        let (mut own, tells) = Happens::new(Ears::new(None, None));
        let now = Instant::now();
        let is_loud = |own: &[Frame]| own.iter().any(|own| own[0] != 0);
        tells.send(Told::Flies(3, makes(), now)).unwrap();
        own.place(0.0, 0.05);
        assert!(is_loud(&own.render(RATE as usize / 20, 1.0))); // half of its clip
        tells.send(Told::Ends(3, now)).unwrap();
        own.place(0.0, 0.05);
        assert!(!is_loud(&own.render(RATE as usize, 1.0)));
        // And it does not begin again by itself.
        tells.send(Told::Flies(4, makes(), Instant::now())).unwrap();
        own.place(0.0, 0.05);
        assert!(!is_loud(&own.render(RATE as usize, 1.0)[40_000..]));
    }

    #[test]
    fn what_goes_on_ends_with_its_hit() {
        let (mut own, tells) = Happens::new(Ears::new(None, None));
        let now = Instant::now();
        tells.send(Told::Begins(3, makes(), now)).unwrap();
        tells.send(Told::Ends(3, now + Duration::from_secs(60))).unwrap();
        own.place(0.0, 0.05);
        // Its clip is a tenth of a second long: it comes again and again.
        assert!(own.render(RATE as usize, 1.0)[40_000..].iter().any(|own| own[0] != 0));
        tells.send(Told::Ends(3, now)).unwrap();
        own.place(0.0, 0.05);
        assert!(own.render(RATE as usize, 1.0).iter().all(|own| own[0] == 0));
        // A show that is stopped has no hit.
        tells.send(Told::Begins(4, makes(), now)).unwrap();
        tells.send(Told::Over).unwrap();
        own.place(0.0, 0.05);
        assert!(own.render(RATE as usize, 1.0).iter().all(|own| own[0] == 0));
    }
}
