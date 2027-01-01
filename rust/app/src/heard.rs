//! What the picture tells the sounds: its second, how fast it runs, who is at home, how much of the building works,
//! where its camera is, and which part of the day it is.
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use anno_files::clock::Period;
use anno_sound::ear::View;
use anno_sound::happens::{What, Whose};
use anno_sound::slowed::Gone;

#[derive(Clone)]
pub struct Heard {
    pub seconds: f64,
    /// So many seconds of it in one of a clock.
    pub pace: f64,
    /// When that was.
    pub when: Instant,
    /// How much of its own sounds is heard, 0 to 1: a building in pieces does not work.
    pub works: f64,
    /// The numbers of those who are at home, in the order of `Parts::people`.
    pub homes: Arc<HashSet<usize>>,
    /// Those who are too far away to be seen.
    pub unseen: Arc<HashSet<usize>>,
    /// None: nothing was drawn yet.
    pub view: Option<View>,
    /// None: nothing was shown yet.
    pub period: Option<Period>,
}

static NOW: Mutex<Option<Heard>> = Mutex::new(None);

/// Something of a show that is heard once. *whose*: None is the building in the picture.
#[derive(Clone, Debug)]
pub struct Noise {
    /// What ends with a hit has the same number as the shot before it.
    pub number: usize,
    pub whose: Option<Whose>,
    pub what: What,
    pub place: [f64; 3],
    /// 1: as the game has it.
    pub loud: f64,
    /// Seconds: what runs backwards is heard for so long.
    pub lasts: f64,
    pub at: Instant,
}

/// What goes on for a while in a show, and how loud it is: its airship flies, the ground shakes.
/// It is told with every picture.
#[derive(Clone, Debug)]
pub struct Beside {
    /// None: the building in the picture.
    pub whose: Option<Whose>,
    pub what: What,
    pub place: [f64; 3],
    pub loud: f64,
    pub when: Instant,
}

impl Beside {
    /// What tells one from another.
    pub fn of(&self) -> (&Option<Whose>, What) {
        (&self.whose, self.what)
    }
}

/// What a show tells the sounds.
#[derive(Default)]
pub struct Noises {
    /// What will be needed.
    pub needs: Vec<(Option<Whose>, What)>,
    pub told: Vec<Noise>,
    /// The show before these is over.
    pub is_over: bool,
    /// Each only once, as it was told last.
    pub beside: Vec<Beside>,
    /// Where what was shot, dropped or thrown is now, each with its number.
    pub flying: Vec<(usize, [f64; 3])>,
    /// How the time of the show runs, None is as always, and when it began; None: that was not told.
    pub runs: Option<(Option<Gone>, Instant)>,
}

static NOISES: Mutex<Noises> = Mutex::new(Noises {
    needs: Vec::new(),
    told: Vec::new(),
    is_over: false,
    beside: Vec::new(),
    flying: Vec::new(),
    runs: None,
});
/// Whether somebody takes them.
static LISTENS: AtomicBool = AtomicBool::new(false);

pub fn listens(own: bool) {
    LISTENS.store(own, Ordering::Relaxed);
}

fn tells(change: impl FnOnce(&mut Noises)) {
    if LISTENS.load(Ordering::Relaxed) {
        change(&mut NOISES.lock().unwrap_or_else(PoisonError::into_inner));
    }
}

/// A show will need these.
pub fn needs(all: Vec<(Option<Whose>, What)>) {
    is_over();
    tells(|own| own.needs.extend(all));
}

/// The show is over, or was stopped.
pub fn is_over() {
    tells(|own| (own.is_over, own.told) = (true, Vec::new()));
    runs(None, 0.0);
}

/// The time of the show runs so, and *since* so many seconds.
pub fn runs(own: Option<&Gone>, since: f64) {
    let now = Instant::now();
    let began = now.checked_sub(Duration::from_secs_f64(since.max(0.0))).unwrap_or(now);
    tells(|told| told.runs = Some((own.cloned(), began)));
}

pub fn happens(noise: Noise) {
    tells(|own| own.told.push(noise));
}

pub fn flies(all: Vec<(usize, [f64; 3])>) {
    tells(|own| own.flying = all);
}

pub fn is_beside(beside: Beside) {
    tells(|own| {
        own.beside.retain(|other| other.of() != beside.of());
        own.beside.push(beside);
    });
}

/// What was told since the last call.
pub fn noises() -> Noises {
    std::mem::take(&mut NOISES.lock().unwrap_or_else(PoisonError::into_inner))
}

fn change(change: impl FnOnce(&mut Heard)) {
    let mut own = NOW.lock().unwrap_or_else(PoisonError::into_inner);
    change(own.get_or_insert_with(|| Heard {
        seconds: 0.0,
        pace: 1.0,
        when: Instant::now(),
        works: 1.0,
        homes: Arc::default(),
        unseen: Arc::default(),
        view: None,
        period: None,
    }));
}

/// The second that is in the picture.
pub fn shows(seconds: f64, pace: f64) {
    change(|own| (own.seconds, own.pace, own.when) = (seconds, pace, Instant::now()));
}

/// Those who are at home, and those who are too far away to be seen.
pub fn has_at_home([homes, unseen]: [HashSet<usize>; 2]) {
    change(|own| (own.homes, own.unseen) = (Arc::new(homes), Arc::new(unseen)));
}

/// The camera is at *place* and looks *ahead*, and sees as its *projection* says.
pub fn looks(place: [f64; 3], ahead: [f64; 3], projection: &[f64; 16]) {
    let edges = (projection[11] != 0.0).then(|| [1.0 / projection[0], 1.0 / projection[5]]);
    change(|own| own.view = Some(View { place, ahead, edges }));
}

/// It is that time of day.
pub fn is_at(period: Period) {
    change(|own| own.period = Some(period));
}

pub fn works(share: f64) {
    change(|own| own.works = share);
}

pub fn now() -> Option<Heard> {
    NOW.lock().unwrap_or_else(PoisonError::into_inner).clone()
}
