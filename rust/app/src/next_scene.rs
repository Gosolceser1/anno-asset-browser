//! The next object is made on a thread of its own, on a context of the card of its own, while the one before goes on
//! moving. OURS: the games leave out what is not there yet and never make a whole scene at once.
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, SendError, Sender, TryRecvError};
use std::thread;
use std::time::Duration;

use crate::Told;
use crate::card::{Card, Resting};
use crate::clock::Loop;
use crate::model::Model;
use crate::opening_times::{self, Times};
use crate::picture::Scene;
use crate::same_piece::Mark;
use crate::stand_in;
use crate::window::Place;

/// How long the loop may sleep while one is made, when nothing moves.
pub const LOOKS: Duration = Duration::from_millis(10);

/// What the loop has to know of a model that is in its scene already.
#[derive(Clone)]
pub struct About {
    times: Times,
    /// The house that is there before the first model.
    pub is_own: bool,
    pub is_same: bool,
    pub is_wider: bool,
    pub playing: Option<i64>,
    pub loops: Option<Loop>,
    pub seen: Option<crate::camera::SeenAs>,
}

impl About {
    fn of(model: &Model) -> Self {
        let plays = &model.plays;
        Self {
            times: model.times.clone(),
            is_own: model.which.is_none(),
            is_same: plays.is_same,
            is_wider: plays.is_wider,
            playing: plays.picks.sequence,
            loops: plays.loops,
            seen: model.seen,
        }
    }
}

/// An object with its scene, ready for the first picture, on the thread that has its card. The scene is too large to be
/// handed from one to the other on the stack.
pub struct Ready {
    pub card: Card,
    pub scene: Box<Scene>,
    pub about: About,
}

impl Ready {
    /// *clicked*: in the view before this one.
    #[inline(never)] // or its room is taken from the stack of the loop that draws, all the time
    pub fn make(place: Place, model: Box<Model>, clicked: Option<&Mark>) -> Result<Self, String> {
        let about = About::of(&model);
        let card = Card::new(place)?;
        opening_times::took("a new context of the card");
        let scene = Box::new(Scene::new(&card, *model, clicked)?);
        opening_times::took("rest of the scene");
        Ok(Self { card, scene, about })
    }

    fn rests(self) -> Made {
        Made { scene: self.scene, card: self.card.rests(), about: self.about }
    }

    /// It is not shown any more. What it had on the card takes up to a quarter of a second to go: not the next one's.
    pub fn goes(mut self) {
        self.scene.gives_up_hand(); // only this thread can
        let own = self.rests();
        LEAVES.does(Box::new(|| own.leaves()));
    }
}

/// The same on its way from one thread to another. The scene goes before its card, also when it is dropped.
pub struct Made {
    scene: Box<Scene>,
    card: Resting,
    about: About,
}

// SAFETY: it goes whole, and nobody keeps a part of it. All owners of its shared plans are in it (`Opening`,
// `Beside`), and so is the memory that its films and shards point to; the fence belongs to its card, which goes with
// it. The letters of the names, which Windows ties to a thread, are made while it is drawn, never here, and may be
// given back by any thread.
unsafe impl Send for Made {}

impl Made {
    /// This thread shows it from now on.
    pub fn comes(self) -> Result<Ready, String> {
        opening_times::goes_on(&self.about.times);
        let card = self.card.comes()?;
        opening_times::took(opening_times::COMES);
        Ok(Ready { card, scene: self.scene, about: self.about })
    }

    /// Parts of a scene give back what they have on the card when they go: it has to be current for that.
    fn leaves(self) {
        let card = self.card.comes();
        drop(self.scene);
        drop(card);
    }
}

/// What is to be shown next: made by the one that shows it, or made already.
pub enum Wanted {
    Model(Box<Model>),
    Made(Box<Made>),
}

impl Wanted {
    pub fn is_own(&self) -> bool {
        match self {
            Self::Model(own) => own.which.is_none(),
            Self::Made(own) => own.about.is_own,
        }
    }

    pub fn is_same(&self) -> bool {
        match self {
            Self::Model(own) => own.plays.is_same,
            Self::Made(own) => own.about.is_same,
        }
    }

    pub fn playing(&self) -> Option<i64> {
        match self {
            Self::Model(own) => own.plays.picks.sequence,
            Self::Made(own) => own.about.playing,
        }
    }

    pub fn ready(self, place: Place, clicked: Option<&Mark>) -> Result<Ready, String> {
        match self {
            Self::Model(own) => {
                opening_times::goes_on(&own.times);
                opening_times::took(opening_times::GOES);
                Ready::make(place, own, clicked)
            }
            Self::Made(own) => own.comes(),
        }
    }
}

/// What is shown instead of an object that cannot be drawn: *why* is said, and the house comes back.
pub fn instead(why: String, says: &impl Fn(String)) -> Wanted {
    says(format!("It cannot be drawn: {why}"));
    Wanted::Model(Box::new(stand_in::model()))
}

type Work = Box<dyn FnOnce() + Send>;

/// A thread that stays as long as the program. With a new one for each opening the memory grew by 3.3 MB every time, with
/// these by 1.2 (98 openings each, 2026-12-28). INFERRED: the driver of the card keeps it for each that had a context.
struct Lasting {
    name: &'static str,
    asks: Mutex<Option<Sender<Work>>>,
}

static MAKES: Lasting = Lasting::new("makes the next scene");
static LEAVES: Lasting = Lasting::new("the scene before goes");

impl Lasting {
    const fn new(name: &'static str) -> Self {
        Self { name, asks: Mutex::new(None) }
    }

    /// It does that after all that it was asked for before. When there can be no thread, the *work* is dropped.
    fn does(&self, work: Work) {
        const ROOM: usize = 8 << 20; // bytes of its stack: a scene is made in one piece
        let mut asks = self.asks.lock().unwrap_or_else(|own| own.into_inner());
        let work = match &*asks {
            None => work,
            Some(own) => match own.send(work) {
                Ok(()) => return,
                Err(SendError(work)) => work,
            },
        };
        let (tells, told) = mpsc::channel::<Work>();
        let works = move || {
            for own in told {
                // Whoever waits for it hears that it ended; the next one is done all the same.
                let _ = catch_unwind(AssertUnwindSafe(own));
                opening_times::leaves();
            }
        };
        let begun = thread::Builder::new().name(self.name.into()).stack_size(ROOM).spawn(works);
        if begun.is_ok() && tells.send(work).is_ok() {
            *asks = Some(tells);
        }
    }
}

type Outcome = Result<Box<Made>, String>;

/// The one that is made now, and the last of those that were asked for meanwhile.
pub struct Coming {
    place: Place,
    clicked: Option<Mark>,
    is_same: bool,
    told: Receiver<Outcome>,
    /// There is no room for two: the one that shows it makes it, when the one before is gone.
    alone: Option<Box<Model>>,
    then: Option<Box<Model>>,
}

impl Coming {
    /// *clicked*: in the view that is on the screen, of the same object.
    /// *free*: the bytes that are free on the card; None: the driver does not say it.
    pub fn new(place: Place, model: Box<Model>, clicked: Option<Mark>, free: Option<u64>) -> Self {
        let (tells, told) = mpsc::channel();
        let is_same = model.plays.is_same;
        if !has_room(&model, free) {
            let alone = Some(model);
            return Self { place, clicked, is_same, told, alone, then: None };
        }
        let mark = clicked.clone();
        let makes = move || {
            opening_times::goes_on(&model.times);
            opening_times::took(opening_times::WAITS);
            let own = Ready::make(place, model, mark.as_ref());
            let _ = tells.send(own.map(|own| Box::new(own.rests())));
        };
        MAKES.does(Box::new(makes));
        Self { place, clicked, is_same, told, alone: None, then: None }
    }

    /// Another one was asked for meanwhile: only the last one counts.
    pub fn asks(&mut self, mut next: Box<Model>) {
        // It is the same object as the one before it: that is no longer the one on the screen, when one between is not.
        let is_same = self.then.as_ref().map_or(self.is_same, |own| own.plays.is_same);
        next.plays.is_same &= is_same;
        self.then = Some(next);
    }

    /// It is made; None: not yet. *free*: as for `new`, asked only when another one is begun.
    pub fn is_there(&mut self, free: impl Fn() -> Option<u64>) -> Option<Result<Wanted, String>> {
        if let Some(own) = self.alone.take() {
            return Some(Ok(Wanted::Model(self.then.take().unwrap_or(own))));
        }
        let own = match self.told.try_recv() {
            Ok(own) => own,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("the thread that makes it has stopped".into()),
        };
        let Some(next) = self.then.take() else {
            return Some(own.map(Wanted::Made));
        };
        if let Ok(own) = own {
            LEAVES.does(Box::new(|| own.leaves()));
        }
        let clicked = self.clicked.take().filter(|_| next.plays.is_same);
        *self = Self::new(self.place, next, clicked, free());
        None
    }
}

impl Drop for Coming {
    /// The program must not end while the driver works for it.
    fn drop(&mut self) {
        // It ends at once when nothing is made, or no longer.
        if let Ok(Ok(own)) = self.told.recv() {
            let (tells, told) = mpsc::channel::<()>();
            // This thread has the card of the one before.
            LEAVES.does(Box::new(move || {
                own.leaves();
                drop(tells);
            }));
            let _ = told.recv();
        }
    }
}

/// Whether an order is for the object on the screen while the next one is made. All others wait for that one: the user
/// has chosen it already.
pub fn is_for_the_one_before(order: &Told) -> bool {
    match order {
        Told::Does(_) | Told::Pulls(_) | Told::Under(_) => true,
        // These stay with the window, whatever it shows.
        Told::Sees(_) | Told::Waits(_) | Told::Counts(_) | Told::Names => true,
        Told::Plots(_) => true,
        _ => false,
    }
}

/// Whether a waiting order still counts when another object is asked for: it is about the window, not about the object.
pub fn is_for_any(order: &Told) -> bool {
    matches!(order, Told::Saves(_) | Told::Copies(_) | Told::Watches(_) | Told::FindsLimit)
}

const GIGA: u64 = 1 << 30;
/// OURS: how much of its pictures and corners an object needs, on the card and in the computer, and how much besides.
/// Measured in a window of 3840 x 2000 (2026-12-27): on the card 2.1 times and 2.4 GB (220 to 1,611 MB of them); the
/// computer has them already when the scene is begun, and needs 0.7 GB more at most. 4 GB stay for Windows.
const NEEDS: [(u64, u64); 2] = [(2, 3 * GIGA), (1, 4 * GIGA)];

/// Whether there is room for that *model* beside the one that is shown. *card*: the bytes that are free on it; None:
/// the driver does not say it.
fn has_room(model: &Model, card: Option<u64>) -> bool {
    let pictures: usize = model.pictures.values().map(Vec::len).sum();
    let own = (pictures + size_of_val(&model.numbers[..])) as u64;
    let free = [card, free_memory()];
    let is_there = fits(own, free);
    let told = |own: Option<u64>| own.map_or("?".into(), |own| (own >> 20).to_string());
    crate::journal::notes(&format!(
        "MADE {}: {} MB of pictures and corners; free: {} MB on the card, {} MB in the computer",
        if is_there { "BESIDE the one before" } else { "ALONE, when the one before is gone" },
        own >> 20,
        told(free[0]),
        told(free[1])
    ));
    is_there
}

fn fits(own: u64, free: [Option<u64>; 2]) -> bool {
    let has = |(free, (times, more)): (Option<u64>, (u64, u64))| {
        free.is_none_or(|free| free >= own * times + more)
    };
    free.into_iter().zip(NEEDS).all(has)
}

/// What the computer has left, in bytes.
fn free_memory() -> Option<u64> {
    /// MEMORYSTATUSEX; the second of its numbers is what is free.
    #[repr(C)]
    struct Status {
        size: u32,
        load: u32,
        numbers: [u64; 7],
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(own: *mut Status) -> i32;
    }
    let mut own = Status { size: size_of::<Status>() as u32, load: 0, numbers: [0; 7] };
    // SAFETY: the structure has the shape and the size that it says.
    (unsafe { GlobalMemoryStatusEx(&mut own) } != 0).then_some(own.numbers[1])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Event;

    #[test]
    fn one_that_cannot_be_made_leaves_the_house() {
        let said = std::cell::RefCell::new(Vec::new());
        let next = instead("no light".into(), &|own| said.borrow_mut().push(own));
        assert!(next.is_own() && !next.is_same()); // `run` ends only when that one fails too
        assert_eq!(said.into_inner(), ["It cannot be drawn: no light"]);
    }

    #[test]
    fn two_objects_only_where_both_have_room() {
        assert!(fits(GIGA, [Some(5 * GIGA), Some(5 * GIGA)]));
        assert!(!fits(GIGA, [Some(5 * GIGA - 1), Some(9 * GIGA)]));
        assert!(!fits(GIGA, [Some(9 * GIGA), Some(5 * GIGA - 1)]));
        assert!(fits(GIGA, [None, None])); // nobody says it
        assert!(free_memory().is_some_and(|own| own > 0));
    }

    /// What the user does with the mouse is for what they see; what they choose is for what they chose.
    #[test]
    fn orders_go_to_the_right_object() {
        assert!(is_for_the_one_before(&Told::Does(Event::Size { wide: 1, high: 1 })));
        assert!(!is_for_the_one_before(&Told::Plays("Whirlwind")));
        assert!(!is_for_the_one_before(&Told::Hides(Default::default())));
    }
}
