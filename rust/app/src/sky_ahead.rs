//! The skies of Anno 117 while its light glides from one hour to another.
//!
//! The game works its sky out again for nearly every picture, on the card (0x1425f1003). CLOSE: here the processor does it
//! beside the pictures, one sky after the other a little ahead of the light, and the card blends between two of them.
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel, sync_channel};

use anno_files::clock::Clock;
use anno_files::daylight_117::{Kept, Seen};
use anno_files::environment::{Cube, Skies};
use anno_files::hours::Glide;

/// Seconds from one sky to the next at least: half an hour of the clock.
const EACH: f64 = 0.2;
/// So many are worked out before they are needed.
const MOST: usize = 1;

pub type Even = [[f64; 3]; 9];

/// A sky and when the light is there.
struct Key {
    seconds: f64,
    even: Even,
}

pub struct Ahead {
    comes: Receiver<(f64, Seen)>,
    /// Thousandths of a second that the light is on its way.
    now: Arc<AtomicU32>,
    from: Key,
    to: Option<Key>,
    /// The place of `from` on the card; that of `to` is the other one.
    place: usize,
    /// The last one is on the card, or no more will come.
    has_last: bool,
    end: f64,
}

/// What the light has of its sky at a moment.
pub struct Now {
    pub even: Even,
    pub skies: Skies,
    /// A sky for that place, before.
    pub new: Option<(usize, Cube)>,
}

impl Ahead {
    /// *even*: the light of the sky that it begins with, which is in the first place.
    pub fn new(kept: Arc<Kept>, clock: Clock, glide: Glide, even: Even) -> Self {
        let (give, comes) = sync_channel(MOST);
        let now = Arc::new(AtomicU32::new(0));
        let seen = Arc::clone(&now);
        let work = move || {
            let (end, mut at) = (glide.seconds(), 0.0_f64);
            while at < end {
                // What the light has passed already is left out.
                let now = f64::from(seen.load(Ordering::Relaxed)) / 1e3;
                at = next(at, now, end);
                let sky = kept.sky(Some(glide.light(&clock, at)));
                if give.send((at, sky)).is_err() {
                    return; // nobody waits for it any more
                }
            }
        };
        let helper = std::thread::Builder::new().name("sky".into()).spawn(work);
        if let Err(why) = helper {
            crate::journal::tells(&format!("NOT DRAWN: the skies on the way: {why}"));
        }
        Self {
            comes,
            now,
            from: Key { seconds: 0.0, even },
            to: None,
            place: 0,
            has_last: false,
            end: glide.seconds(),
        }
    }

    /// Whether the sky of its end is seen so many *seconds* after its begin.
    pub fn has_ended(&self, seconds: f64) -> bool {
        self.has_last && self.to.as_ref().is_none_or(|own| seconds >= own.seconds)
    }

    /// The sky so many *seconds* after its begin.
    pub fn at(&mut self, seconds: f64) -> Now {
        self.now.store((seconds.max(0.0) * 1e3) as u32, Ordering::Relaxed);
        let mut new = None;
        if self.to.as_ref().is_none_or(|own| seconds >= own.seconds) && !self.has_last {
            match self.comes.try_recv() {
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => self.has_last = true,
                Ok((at, Seen { even, shining })) => {
                    self.has_last = at >= self.end;
                    if let Some(own) = self.to.take() {
                        (self.from, self.place) = (own, 1 - self.place);
                    }
                    // Where it had to wait it goes on from there, without a step.
                    self.from.seconds = seconds;
                    self.to = Some(Key { seconds: at.max(seconds + EACH / 2.0), even });
                    new = Some((1 - self.place, shining));
                }
            }
        }
        let share =
            self.to.as_ref().map_or(0.0, |own| share([self.from.seconds, own.seconds], seconds));
        let to = self.to.as_ref().map_or(&self.from.even, |own| &own.even);
        let from = &self.from.even;
        let even = std::array::from_fn(|at| {
            std::array::from_fn(|k| from[at][k] + (to[at][k] - from[at][k]) * share)
        });
        Now { even, skies: Skies { first: self.place, second: 1 - self.place, share }, new }
    }
}

/// The sky of Anno 117 under a day that runs, or under a clock that is turned a little: its light goes on in small steps of
/// which nobody knows the last. A helper works out one sky after the other, each a little further in the way that the
/// light goes, and the card goes over from what is seen to the next. OURS, and CLOSE, as `Ahead`.
pub struct RunningSky {
    asks: Sender<f64>,
    comes: Receiver<(f64, Seen)>,
    /// Where the light was when `to` came, and the light of the sky that was seen then.
    from: (f64, Even),
    /// The sky in the second place.
    to: Option<(f64, Even)>,
    waits: bool,
    even: Even,
    /// The part of the day that the sky is wholly of; None: it lies between two.
    is_of: Option<f64>,
    /// As the card has it.
    skies: Skies,
}

/// What it says for a picture.
pub struct Followed {
    pub even: Even,
    pub skies: Skies,
    /// Before: what is seen goes into the first place (`SkyMix::begins`), and this into the second.
    pub new: Option<Cube>,
}

/// From one sky to the next, as a part of the day: half an hour.
const FURTHER: f64 = 0.5 / 24.0;

impl RunningSky {
    /// The card shows *skies*, whose light is *even*, for that *part* of the day.
    pub fn new(kept: Arc<Kept>, part: f64, even: Even, skies: Skies) -> Self {
        let ((asks, asked), (give, comes)) = (channel::<f64>(), channel());
        let work = move || {
            for part in asked {
                if give.send((part, kept.sky(Some(part)))).is_err() {
                    return;
                }
            }
        };
        let helper = std::thread::Builder::new().name("sky".into()).spawn(work);
        if let Err(why) = helper {
            crate::journal::tells(&format!("NOT DRAWN: the skies of a running day: {why}"));
        }
        Self::of((asks, comes), part, even, skies)
    }

    fn of(
        (asks, comes): (Sender<f64>, Receiver<(f64, Seen)>),
        part: f64,
        even: Even,
        skies: Skies,
    ) -> Self {
        let is_of = Some(part);
        Self { asks, comes, from: (part, even), to: None, waits: false, even, is_of, skies }
    }

    /// The light is at that *part* of the day now and goes that *way*, forwards or backwards. *rests*: it stays there.
    pub fn at(&mut self, part: f64, way: f64, rests: bool) -> Followed {
        let mut new = None;
        match self.comes.try_recv() {
            Ok((key, Seen { even, shining })) => {
                (self.from, self.to) = ((part, self.even), Some((key, even)));
                (self.waits, new) = (false, Some(shining));
            }
            // Without its helper the sky stays as it is.
            Err(TryRecvError::Disconnected) => (self.waits, self.is_of) = (true, Some(part)),
            Err(TryRecvError::Empty) => {}
        }
        let mut is_over = true;
        if let Some((key, to)) = &self.to {
            let [whole, gone] = [*key, part].map(|own| between(self.from.0, own));
            let share = if whole.abs() < NEAR { 1.0 } else { (gone / whole).clamp(0.0, 1.0) };
            self.even = mixed(&self.from.1, to, share);
            self.skies = Skies { first: 0, second: 1, share };
            is_over = share >= 1.0 || gone / whole < 0.0 || whole * way < 0.0;
            self.is_of = Some(*key).filter(|_| share >= 1.0);
        }
        let wanted = match rests {
            true => Some(part).filter(|_| !self.is_at(part)),
            false => Some((part + FURTHER.copysign(way)).rem_euclid(1.0)).filter(|_| is_over),
        };
        if let Some(own) = wanted.filter(|_| !self.waits) {
            self.waits = self.asks.send(own).is_ok();
        }
        Followed { even: self.even, skies: self.skies, new }
    }

    /// Whether the sky is that of this *part* of the day.
    pub fn is_at(&self, part: f64) -> bool {
        self.is_of.is_some_and(|own| between(own, part).abs() < NEAR)
    }
}

/// Parts of the day that are the same: less than a tenth of a second of 24 hours.
const NEAR: f64 = 1e-6;

/// The shorter way around the day.
pub fn between(from: f64, to: f64) -> f64 {
    (to - from + 0.5).rem_euclid(1.0) - 0.5
}

fn mixed(from: &Even, to: &Even, share: f64) -> Even {
    std::array::from_fn(|at| {
        std::array::from_fn(|k| from[at][k] + (to[at][k] - from[at][k]) * share)
    })
}

/// When the next sky is wanted after the one *at*.
fn next(at: f64, now: f64, end: f64) -> f64 {
    let next = (at + EACH).max(now + EACH);
    if end - next < EACH / 2.0 { end } else { next }
}

fn share([from, to]: [f64; 2], seconds: f64) -> f64 {
    if to > from { ((seconds - from) / (to - from)).clamp(0.0, 1.0) } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(own: f64) -> Seen {
        Seen { even: [[own; 3]; 9], shining: Cube { levels: Vec::new() } }
    }

    #[test]
    fn the_skies_end_with_the_way() {
        let mut all = vec![0.0];
        while all[all.len() - 1] < 1.05 {
            all.push(next(all[all.len() - 1], 0.0, 1.05));
        }
        assert_eq!(all.len(), 6);
        assert!((all[4] - 0.8).abs() < 1e-9 && all[5] == 1.05);
        // One that is late leaves out what is over.
        assert!((next(0.2, 0.7, 5.0) - 0.9).abs() < 1e-9);
        assert_eq!(next(0.0, 0.0, 0.1), 0.1);
    }

    #[test]
    fn a_running_day_never_makes_the_sky_jump() {
        let ((asks, asked), (give, comes)) = (channel(), channel());
        let skies = Skies { first: 0, second: 1, share: 0.0 };
        // The light of a sky is its part of the day, forwards over midnight.
        let light = |part: f64| if part < 0.5 { part + 1.0 } else { part };
        let mut own = RunningSky::of((asks, comes), 0.99, [[0.99; 3]; 9], skies);
        let (mut last, mut late, mut skies) = (0.99, 0, 0);
        for step in 0..1200 {
            let part = (0.99 + f64::from(step) * 1e-4).rem_euclid(1.0);
            // Each sky takes three pictures.
            if late > 0 {
                late -= 1;
            } else if let Ok(part) = asked.try_recv() {
                give.send((part, seen(light(part)))).unwrap();
                (late, skies) = (3, skies + 1);
            }
            let now = own.at(part, 1.0, false).even[0][0];
            assert!((now - last).abs() < 3e-4 && (now - light(part)).abs() < 2e-3, "{step}: {now}");
            last = now;
        }
        assert!((5..8).contains(&skies), "{skies}");
    }

    #[test]
    fn a_clock_that_stands_gets_its_own_sky() {
        let ((asks, asked), (give, comes)) = (channel(), channel());
        let skies = Skies { first: 1, second: 0, share: 0.0 };
        let mut own = RunningSky::of((asks, comes), 0.5, [[0.5; 3]; 9], skies);
        assert!(own.is_at(0.5) && own.at(0.5, 1.0, true).new.is_none());
        assert_eq!(own.at(0.49, -1.0, true).skies, skies);
        assert!(!own.is_at(0.49));
        let part = asked.recv().unwrap();
        assert_eq!((part, asked.try_recv().is_err()), (0.49, true));
        give.send((part, seen(0.49))).unwrap();
        let now = own.at(0.49, -1.0, true);
        assert_eq!((now.even[0][0], now.skies.share, now.new.is_some()), (0.49, 1.0, true));
        assert!(own.is_at(0.49));
    }

    #[test]
    fn a_late_sky_makes_no_step() {
        let (give, comes) = sync_channel(4);
        let from = Key { seconds: 0.0, even: [[0.0; 3]; 9] };
        let now = Arc::default();
        let mut own = Ahead { comes, now, from, to: None, place: 0, has_last: false, end: 9.0 };
        let first = own.at(0.1);
        assert_eq!((first.even[0][0], first.skies.share, first.new.is_none()), (0.0, 0.0, true));
        give.send((0.3, seen(1.0))).unwrap();
        let there = own.at(0.1);
        assert_eq!((there.even[0][0], there.new.map(|own| own.0)), (0.0, Some(1)));
        assert!((own.at(0.2).even[0][0] - 0.5).abs() < 1e-9);
        // The next one comes too late: the light waits, and goes on from there.
        assert_eq!(own.at(0.4).even[0][0], 1.0);
        give.send((0.7, seen(3.0))).unwrap();
        let there = own.at(0.5);
        assert_eq!(
            (there.even[0][0], there.skies.first, there.new.map(|own| own.0)),
            (1.0, 1, Some(0))
        );
        assert!((own.at(0.6).even[0][0] - 2.0).abs() < 1e-9);
        assert_eq!(own.at(0.8).even[0][0], 3.0);
        // Also one that is over when it comes.
        give.send((0.9, seen(5.0))).unwrap();
        assert_eq!(own.at(2.0).even[0][0], 3.0);
        assert_eq!(own.at(2.2).even[0][0], 5.0);
    }
}
