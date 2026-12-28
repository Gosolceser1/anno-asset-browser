//! Who waits for the screen when a picture is shown: the driver, or nobody.
//!
//! Both games have one switch for it, VSync, 0 or 1: they give it to Present with every picture and wait for nothing
//! themselves (Anno 1800 0x141d453d0, Anno 117 0x14236ab00), and both ship with it on. So does this program. Until
//! v0.0.14 there was a way of our own beside it that held every picture for equally many refreshes. On the Hippodrome,
//! turning, it gave 28 to 39 pictures a second where the driver gives 36 to 47, and they were no more even (2026-12-27,
//! docs/shared/fixes/performance.md).
mod late;
mod told;

use std::sync::LazyLock;
use std::time::Instant;

use crate::card::Card;
use crate::window::Place;
pub use late::Late;
pub use told::turns;
use told::{Moment, Told};

/// Seconds since the first look at it.
fn clock() -> f64 {
    static BEGINS: LazyLock<Instant> = LazyLock::new(Instant::now);
    BEGINS.elapsed().as_secs_f64()
}

/// The switch of the games.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VSync {
    Off,
    #[default]
    On,
}

impl VSync {
    /// Its word among the settings that are kept.
    pub fn word(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::On => "on",
        }
    }

    /// Also of the words that older versions kept.
    pub fn of(word: Option<&str>) -> Self {
        if word == Some(Self::Off.word()) { Self::Off } else { Self::On }
    }
}

/// The pictures of one window on their way to the screen.
pub struct Paced {
    place: Place,
    way: VSync,
    /// What the driver was told last.
    given: Option<VSync>,
    told: Told,
}

impl Paced {
    /// For the window at *place*, in the thread that has its Card.
    pub fn new(place: Place) -> Self {
        crate::opening_times::asks(place.pointer());
        Self { place, way: VSync::default(), given: None, told: Told::default() }
    }

    pub fn takes(&mut self, way: VSync) {
        self.way = way;
    }

    /// Show what was drawn.
    pub fn shows(&mut self, card: &Card) {
        if self.given.replace(self.way) != Some(self.way) {
            card.waits(self.way == VSync::On);
        }
        let given = clock();
        card.shows();
        if turns().is_some() {
            let step = crate::trace::refresh(self.place.pointer()).map(|own| own / 1000.0);
            let own = Moment { given, back: clock() };
            let how = format!("pace {}", self.way.word());
            self.told.takes(&own, step, &how).iter().for_each(|own| crate::window::say(own));
        }
    }
}

#[test]
fn the_words_of_older_versions_are_known() {
    let of = |word| VSync::of(Some(word));
    assert_eq!([of("off"), of("driver"), of("on")], [VSync::Off, VSync::On, VSync::On]);
    assert_eq!(VSync::of(None), VSync::On);
}
