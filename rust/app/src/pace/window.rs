//! The pace of the pictures of one window.
use std::sync::LazyLock;
use std::thread;
use std::time::{Duration, Instant};

use super::beat::Beat;
use super::card_clock::{CardClock, Mark};
use super::refresh::{Refresh, Screens};
use super::{Pace, World};
use crate::card::Card;
use crate::window::Place;

/// Seconds since the first look at it.
fn clock() -> f64 {
    static BEGINS: LazyLock<Instant> = LazyLock::new(Instant::now);
    BEGINS.elapsed().as_secs_f64()
}

struct Real {
    place: Place,
    beat: Beat,
    screens: Screens,
    card: CardClock,
}

impl World for Real {
    type Mark = Mark;

    fn now(&mut self) -> f64 {
        clock()
    }

    fn sleep(&mut self, seconds: f64) {
        thread::sleep(Duration::from_secs_f64(seconds.max(0.0)));
    }

    fn screen(&mut self) -> Option<Refresh> {
        self.screens.of(self.place.pointer(), clock)
    }

    fn awake(&mut self) -> bool {
        self.beat.goes()
    }

    fn mark(&mut self) -> Mark {
        self.card.mark()
    }

    fn reached(&mut self, mark: Mark, seconds: f64) -> f64 {
        self.card.reached(mark, seconds, clock)
    }

    fn forget(&mut self, mark: Mark) {
        self.card.forget(mark);
    }
}

/// Who waits for the screen when a picture is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VSync {
    Off,
    /// The driver, with every picture, and nobody else. That is what Anno 1800 does with its
    /// VSync on: Present 0x141d453d0 hands over the level and waits for nothing itself.
    Driver,
    /// Our own: pictures of a movement stay equally long.
    #[default]
    Even,
}

impl VSync {
    /// Its word among the settings that are kept.
    pub fn word(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Driver => "driver",
            Self::Even => "on",
        }
    }

    pub fn of(word: Option<&str>) -> Self {
        let all = [Self::Off, Self::Driver];
        all.into_iter().find(|own| Some(own.word()) == word).unwrap_or_default()
    }
}

pub struct Paced {
    pace: Pace<Real>,
    way: VSync,
    /// The refreshes that the driver waits by itself.
    interval: Option<bool>,
}

impl Paced {
    /// For the window at *place*, in the thread that has its Card.
    pub fn new(place: Place) -> Result<Self, String> {
        let beat = Beat(place.pixel() as isize);
        let world = Real { place, beat, screens: Screens::default(), card: CardClock::new()? };
        Ok(Self { pace: Pace::new(world), way: VSync::default(), interval: None })
    }

    pub fn takes(&mut self, way: VSync) {
        self.way = way;
        self.pace.on = way == VSync::Even;
    }

    /// While the pictures are measured one by one nobody waits for a moment of its own.
    pub fn rests(&mut self, rests: bool) {
        self.pace.rests = rests;
    }

    /// Wait until the next picture of a movement is to be begun.
    pub fn rest(&mut self) {
        if let Some(waits) = self.pace.waits(0.0) {
            self.pace.world.sleep(waits);
        }
    }

    /// The work on a picture begins; *moves*: it is one of a movement.
    pub fn begins(&mut self, moves: bool) {
        if moves { self.pace.begin() } else { self.pace.end() }
    }

    /// Show what was drawn, at its moment.
    pub fn shows(&mut self, card: &Card) {
        let is_in_step = self.pace.hold();
        let interval = self.way == VSync::Driver || self.pace.on && !is_in_step;
        if self.interval != Some(interval) {
            self.interval = Some(interval);
            card.waits(interval);
        }
        card.shows();
        self.pace.end();
    }
}
