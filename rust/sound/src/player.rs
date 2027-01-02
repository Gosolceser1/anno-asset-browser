//! Plays something on a thread of its own, as long as it may.
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::clip::{Clip, Frame, RATE};
use crate::output::{BLOCK, Output};
use crate::speakers::{self, Speakers, Wide};

/// What the output plays.
pub trait Feed: Send + 'static {
    /// The next samples, for two speakers.
    fn render(&mut self, count: usize, volume: f64) -> Vec<Frame>;

    /// Before the first samples: what it plays on.
    fn plays_on(&mut self, _on: Speakers) {}

    /// The next samples, for the speakers that it plays on. Two channels are in front on every arrangement.
    fn wide(&mut self, count: usize, volume: f64) -> Vec<Wide> {
        self.render(count, volume).into_iter().map(speakers::in_front).collect()
    }

    /// Whether what waits in the output, so many seconds, still belongs to the picture.
    fn fits(&mut self, _waiting: f64) -> bool {
        true
    }

    /// What waited was thrown away: begin again at what is in the picture now.
    fn begin_again(&mut self) {}

    /// The next *block* seconds will be heard after those that wait.
    fn place(&mut self, _waiting: f64, _block: f64) {}

    /// Whether it has nothing more to play.
    fn is_over(&self) -> bool {
        false
    }

    /// So many seconds may wait in the output.
    fn most(&self) -> f64 {
        f64::INFINITY
    }
}

impl Feed for crate::mixer::Mixer {
    fn render(&mut self, count: usize, volume: f64) -> Vec<Frame> {
        Self::render(self, count, volume)
    }

    fn plays_on(&mut self, on: Speakers) {
        Self::plays_on(self, on);
    }

    fn wide(&mut self, count: usize, volume: f64) -> Vec<Wide> {
        Self::wide(self, count, volume)
    }

    fn is_over(&self) -> bool {
        Self::is_over(self)
    }
}

/// What the player and its thread both have.
#[derive(Default)]
struct Shared {
    /// Whether it may play, and whether it is to end.
    state: Mutex<(bool, bool)>,
    changed: Condvar,
    /// The bits of a number.
    volume: AtomicU64,
    submitted: AtomicBool,
    signal: AtomicBool,
    is_over: AtomicBool,
    error: Mutex<String>,
}

pub struct Player {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Player {
    /// It waits until `runs(true)`.
    pub fn new(feed: impl Feed, volume: f64) -> Self {
        let shared = Arc::new(Shared::default());
        shared.volume.store(volume.to_bits(), Ordering::Relaxed);
        let own = shared.clone();
        let work = move || {
            if let Err(why) = own.play(feed) {
                *own.error.lock().unwrap_or_else(PoisonError::into_inner) = why;
            }
        };
        let thread = std::thread::Builder::new().name("sound".into()).spawn(work);
        Self::started(shared, thread)
    }

    fn started(shared: Arc<Shared>, thread: std::io::Result<JoinHandle<()>>) -> Self {
        let thread = match thread {
            Ok(own) => Some(own),
            Err(why) => {
                *shared.error.lock().unwrap_or_else(PoisonError::into_inner) =
                    format!("Cannot start sound thread: {why}");
                None
            }
        };
        Self { shared, thread }
    }

    fn change(&self, change: impl FnOnce(&mut (bool, bool))) {
        change(&mut self.shared.state.lock().unwrap_or_else(PoisonError::into_inner));
        self.shared.changed.notify_all();
    }

    pub fn runs(&self, may: bool) {
        self.change(|own| own.0 = may);
    }

    /// 1: as loud as it is.
    pub fn set_volume(&self, volume: f64) {
        self.shared.volume.store(volume.to_bits(), Ordering::Relaxed);
    }

    /// Whether all of it was played.
    pub fn is_over(&self) -> bool {
        self.shared.is_over.load(Ordering::Relaxed)
    }

    /// Whether Windows has accepted a block and, if so, whether any submitted sample
    /// was nonzero. This cannot tell whether the device or app session is muted.
    pub fn submitted_signal(&self) -> Option<bool> {
        self.shared
            .submitted
            .load(Ordering::Acquire)
            .then(|| self.shared.signal.load(Ordering::Relaxed))
    }

    /// Why nothing is heard; "": it is well.
    pub fn error(&self) -> String {
        let stopped = self.thread.as_ref().is_some_and(JoinHandle::is_finished);
        let why = self.shared.error.lock().unwrap_or_else(PoisonError::into_inner);
        if stopped && why.is_empty() {
            "Sound thread stopped unexpectedly".into()
        } else {
            why.clone()
        }
    }
}

impl Drop for Player {
    /// The thread ends by itself; nobody waits for it.
    fn drop(&mut self) {
        self.change(|own| own.1 = true);
        drop(self.thread.take());
    }
}

impl Shared {
    /// Wait until it may play; false: it is to end.
    fn waits(&self) -> bool {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let is_idle = |own: &mut (bool, bool)| !own.0 && !own.1;
        let state = self.changed.wait_while(state, is_idle);
        !state.unwrap_or_else(PoisonError::into_inner).1
    }

    fn play(&self, mut feed: impl Feed) -> Result<(), String> {
        const EACH: f64 = BLOCK as f64 / RATE as f64;
        const REST: Duration = Duration::from_millis(10);
        if !self.waits() {
            return Ok(());
        }
        let mut output = Output::open()?;
        feed.plays_on(output.speakers());
        loop {
            let (may, ends) = *self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if ends {
                return Ok(());
            }
            if !may {
                output.pause();
                if !self.waits() {
                    return Ok(());
                }
                output.goes_on();
            }
            let waiting = output.waiting();
            if !feed.fits(waiting) {
                output.flush();
                feed.begin_again();
            }
            let is_done = feed.is_over();
            if is_done && waiting <= 0.0 {
                self.is_over.store(true, Ordering::Relaxed);
            }
            if is_done || !output.has_room() || waiting >= feed.most() {
                std::thread::sleep(REST);
                continue;
            }
            feed.place(output.waiting(), EACH);
            let volume = f64::from_bits(self.volume.load(Ordering::Relaxed));
            let frames = feed.wide(BLOCK, volume);
            output.write(&frames)?;
            if !self.signal.load(Ordering::Relaxed) {
                let channels = output.speakers().count();
                if frames.iter().any(|frame| frame[..channels].iter().any(|&sample| sample != 0)) {
                    self.signal.store(true, Ordering::Relaxed);
                }
            }
            self.submitted.store(true, Ordering::Release);
        }
    }
}

/// A single sound to listen to, from any place in it.
#[derive(Clone)]
pub struct Listened {
    clip: Clip,
    /// Its next sample.
    at: Arc<AtomicU64>,
    /// So many samples of it wait in the output and are not heard yet.
    waits: Arc<AtomicU64>,
    /// It was set to another place: what waits belongs to the old one.
    moved: Arc<AtomicBool>,
}

impl Listened {
    pub fn new(clip: &Clip) -> Self {
        let clip = Clip { rate: RATE, frames: clip.pitched(0.0), is_mono: clip.is_mono };
        Self { clip, at: Arc::default(), waits: Arc::default(), moved: Arc::default() }
    }

    pub fn length(&self) -> f64 {
        self.clip.seconds()
    }

    /// The second that is heard now.
    pub fn seconds(&self) -> f64 {
        let at = self.at.load(Ordering::Relaxed);
        at.saturating_sub(self.waits.load(Ordering::Relaxed)) as f64 / f64::from(RATE)
    }

    pub fn goes_to(&self, seconds: f64) {
        let at = (seconds.max(0.0) * f64::from(RATE)) as u64;
        self.at.store(at.min(self.clip.frames.len() as u64), Ordering::Relaxed);
        self.waits.store(0, Ordering::Relaxed);
        self.moved.store(true, Ordering::Relaxed);
    }
}

impl Feed for Listened {
    fn render(&mut self, count: usize, volume: f64) -> Vec<Frame> {
        let at = self.at.load(Ordering::Relaxed);
        let own = self.clip.frames.get(at as usize..).unwrap_or_default();
        let loud = |own: &Frame| own.map(|own| (f64::from(own) * volume) as i16);
        let mut own: Vec<Frame> = own.iter().take(count).map(loud).collect();
        // Another place that was set in the meantime stays.
        let next = at + own.len() as u64;
        let _ = self.at.compare_exchange(at, next, Ordering::Relaxed, Ordering::Relaxed);
        own.resize(count, [0; 2]);
        own
    }

    fn fits(&mut self, waiting: f64) -> bool {
        if self.moved.swap(false, Ordering::Relaxed) {
            return false;
        }
        self.waits.store((waiting * f64::from(RATE)) as u64, Ordering::Relaxed);
        true
    }

    fn is_over(&self) -> bool {
        self.at.load(Ordering::Relaxed) >= self.clip.frames.len() as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_output_thread_that_never_starts_reports_the_reason() {
        let failure = std::io::Error::other("test failure");
        let player = Player::started(Arc::default(), Err(failure));
        assert!(player.error().contains("test failure"));
    }

    #[test]
    #[ignore = "plays silence through two players on the default Windows endpoint"]
    fn ambience_and_cues_can_run_together() {
        let make = || {
            let silence = Listened::new(&Clip::silence(6.0));
            let player = Player::new(silence.clone(), 1.0);
            player.runs(true);
            (silence, player)
        };
        let pair = [make(), make()];
        for may in [false, true, false] {
            std::thread::sleep(Duration::from_millis(700));
            for (silence, player) in &pair {
                let why = player.error();
                assert!(why.is_empty(), "{why}");
                assert_eq!(player.submitted_signal(), Some(false));
                println!("silence advanced to {} seconds", silence.seconds());
                assert!(silence.seconds() > 0.0);
                player.runs(may);
            }
        }
    }

    #[test]
    fn it_is_where_it_is_heard() {
        let mut own = Listened::new(&Clip::silence(2.0));
        let _ = own.render(BLOCK * 4, 1.0);
        assert!(own.fits(0.05));
        assert!((own.seconds() - 0.15).abs() < 1e-9);
        own.goes_to(1.5);
        assert_eq!(own.seconds(), 1.5);
        assert!(!own.fits(0.05) && own.fits(0.0));
        assert_eq!(own.render(BLOCK * 20, 1.0).len(), BLOCK * 20);
        assert!(own.is_over() && own.fits(0.0));
        assert_eq!(own.seconds(), own.length());
    }
}
