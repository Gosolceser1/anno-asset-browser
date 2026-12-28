//! What the picture tells the sounds: its second, how fast it runs, who is at home, how much of the building is there,
//! where its camera is, and which part of the day it is.
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use anno_effects::shape::Pose;
use anno_files::clock::Period;
use anno_sound::ear::View;
use anno_sound::happens::{What, Whose};

#[derive(Clone)]
pub struct Heard {
    pub seconds: f64,
    /// So many seconds of it in one of a clock.
    pub pace: f64,
    /// When that was.
    pub when: Instant,
    /// 1: all of the building is there.
    pub share: f64,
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
    pub at: Instant,
}

/// What goes on beside the building: the airship of a show, and how loud it is.
#[derive(Clone, Debug)]
pub struct Beside {
    pub whose: Whose,
    pub place: [f64; 3],
    pub loud: f64,
    pub when: Instant,
}

/// What a show tells the sounds.
#[derive(Default)]
pub struct Noises {
    /// What will be needed.
    pub needs: Vec<(Option<Whose>, What)>,
    pub told: Vec<Noise>,
    /// The show before these is over.
    pub is_over: bool,
    pub beside: Option<Beside>,
}

static NOISES: Mutex<Noises> =
    Mutex::new(Noises { needs: Vec::new(), told: Vec::new(), is_over: false, beside: None });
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
}

pub fn happens(noise: Noise) {
    tells(|own| own.told.push(noise));
}

pub fn is_beside(beside: Beside) {
    tells(|own| own.beside = Some(beside));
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
        share: 1.0,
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

/// The camera is at *place* and looks *ahead*.
pub fn looks(place: [f64; 3], ahead: [f64; 3]) {
    change(|own| own.view = Some(View { place, ahead }));
}

/// It is that time of day.
pub fn is_at(period: Period) {
    change(|own| own.period = Some(period));
}

pub fn is_there(share: f64) {
    change(|own| own.share = share);
}

pub fn now() -> Option<Heard> {
    NOW.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// How long a box is from corner to corner: its lowest and its highest corner.
pub fn size(own: &[f64; 6]) -> f64 {
    (0..3).map(|side| (own[side + 3] - own[side]).powi(2)).sum::<f64>().sqrt()
}

/// How much of a building has not faded, by the size of its pieces (`there_of` in app/exploded_shows.py).
/// *sizes*: how long each piece is from corner to corner.
pub fn share(sizes: impl Iterator<Item = f64>, poses: &[Pose]) -> f64 {
    let each = sizes.zip(poses).map(|(size, pose)| (size * size, 1.0 - pose.faded));
    let (whole, left) = each.fold((0.0, 0.0), |sum, own| (sum.0 + own.0, sum.1 + own.0 * own.1));
    if whole > 0.0 { left / whole } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_effects::shape::HOME;

    #[test]
    fn a_large_piece_counts_more() {
        let gone = Pose { faded: 1.0, ..HOME };
        assert_eq!(share([2.0, 1.0].into_iter(), &[gone, HOME]), 0.2);
        assert_eq!(share([].into_iter(), &[]), 1.0);
    }
}
