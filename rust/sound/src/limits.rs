//! How many sounds of one kind may play at once, and which of them go when there are more. As Anno 1800 does it, over
//! and over while they play (`Mixer`): 0x1449fa290 goes through all groups that are limited, and 0x144a03590 through the
//! voices of one, those that count most first. The first of them stay, as many as the group allows; what is not heard is not
//! counted. All others end, or are silent until the next time (0x1449f64a0), when it is decided anew. So a new one drives
//! out an old one, or is driven out itself.
//!
//! Which counts most (0x144a006a0): the higher rank, `Rank`; of the same rank the newer one, or where the group says so
//! (bit 0 of its flags) the older one.
//!
//! Not here: the limit for all sounds together (512, from the same bank), limits and ranks that follow a value or a state of
//! the game, and what a silent one does when it is heard again: here its time goes on. Not for Anno 117: which one goes
//! there is not known.
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use crate::bank::Crowd;
use crate::ear::Stands;

/// All that share a limit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Group {
    /// The object of the bank that says so.
    pub node: u32,
    pub most: usize,
    /// Of the same rank the older one stays, not the newer.
    pub older_stay: bool,
    /// What is too much goes as the sound itself says; else it ends.
    pub can_wait: bool,
    /// For all objects together, not for each one.
    pub for_all: bool,
}

impl Group {
    /// None: it has no limit.
    pub fn of(node: u32, own: &Crowd) -> Option<Self> {
        let Crowd { most, older_stay, can_wait, for_all, .. } = *own;
        (most > 0).then_some(Self { node, most: most.into(), older_stay, can_wait, for_all })
    }
}

/// What becomes of a sound that is too much where its group lets it wait.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Below {
    #[default]
    GoesOn,
    Ends,
    Waits,
}

impl Below {
    /// 0x144a148a0 gives the number. 3: one that never ends waits, any other ends (0x1449f64df to 0x1449f64f8).
    pub fn of(number: u8, is_endless: bool) -> Self {
        match (number, is_endless) {
            (1, _) | (3, false) => Self::Ends,
            (2, _) | (3, true) => Self::Waits,
            _ => Self::GoesOn,
        }
    }
}

/// How much a sound counts: 0 to *highest* (0x1449fa8d0).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rank {
    pub own: f64,
    /// What is added where the sound ends by distance, and a share of it nearer by.
    pub afar: f64,
    /// Where it ends; None: no distance counts.
    pub reach: Option<f64>,
    pub highest: f64,
}

impl Rank {
    /// `clamp(own + min(far / reach, 1) * afar)`.
    pub fn at(&self, far: Option<f64>) -> f64 {
        let afar = far.zip(self.reach).map_or(0.0, |(far, reach)| match far < reach {
            true => far / reach * self.afar,
            false => self.afar,
        });
        (self.own + afar).clamp(0.0, self.highest)
    }
}

/// One start of a sound, with all its rounds.
#[derive(Debug)]
pub struct Life {
    /// The later it began the higher.
    number: u64,
    /// The second in which it was ended before its time.
    over: Mutex<Option<f64>>,
}

impl Default for Life {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self { number: NEXT.fetch_add(1, Ordering::Relaxed), over: Mutex::default() }
    }
}

impl Life {
    pub fn over(&self) -> Option<f64> {
        *self.over.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn ends(&self, at: f64) {
        self.over.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert(at);
    }
}

/// A sound that plays now.
pub struct Playing<'a> {
    pub groups: &'a [Group],
    pub below: Below,
    pub rank: f64,
    pub life: &'a Life,
    pub place: &'a Stands,
    pub is_heard: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fate {
    Stays,
    Waits,
    Ends,
}

/// What becomes of each of them now. Parts of one start may follow each other: they count once.
pub fn judged(all: &[Playing]) -> Vec<Fate> {
    let mut fates = vec![Fate::Stays; all.len()];
    let mut done: Vec<(Group, Option<&Stands>)> = Vec::new();
    for own in all {
        for &group in own.groups {
            let shares = |other: &Stands| {
                group.for_all || other.is(own.place) || other.now() == own.place.now()
            };
            if done.iter().any(|(one, place)| one.node == group.node && place.is_none_or(shares)) {
                continue;
            }
            done.push((group, (!group.for_all).then_some(own.place)));
            let is_in = |one: &Playing| {
                shares(one.place) && one.groups.iter().any(|own| own.node == group.node)
            };
            let mut members: Vec<usize> = (0..all.len()).filter(|&at| is_in(&all[at])).collect();
            members.sort_by(|&one, &other| {
                let (one, other) = (&all[one], &all[other]);
                let by_age = one.life.number.cmp(&other.life.number);
                let by_age = if group.older_stay { by_age } else { by_age.reverse() };
                other.rank.total_cmp(&one.rank).then(by_age)
            });
            let (mut count, mut last) = (0, None);
            for at in members {
                let own = &all[at];
                let is_new = last != Some(own.life.number);
                if count >= group.most && is_new {
                    let fate = match (group.can_wait, own.below) {
                        (false, _) | (true, Below::Ends) => Fate::Ends,
                        (true, Below::Waits) => Fate::Waits,
                        (true, Below::GoesOn) => continue,
                    };
                    if fates[at] != Fate::Ends {
                        fates[at] = fate;
                    }
                } else if is_new
                    && fates[at] == Fate::Stays
                    && (own.is_heard || own.below == Below::GoesOn)
                {
                    count += 1;
                    last = Some(own.life.number);
                }
            }
        }
    }
    fates
}

#[cfg(test)]
mod tests {
    use super::*;

    const GROUP: Group =
        Group { node: 7, most: 2, older_stay: false, can_wait: false, for_all: false };

    fn fates(group: Group, all: &[(f64, [f64; 3], bool)], below: Below) -> Vec<Fate> {
        let lives: Vec<(Life, Stands)> =
            all.iter().map(|own| (Life::default(), own.1.into())).collect();
        let playing = all.iter().zip(&lives).map(|(own, (life, place))| Playing {
            groups: std::slice::from_ref(&group),
            below,
            rank: own.0,
            life,
            place,
            is_heard: own.2,
        });
        judged(&playing.collect::<Vec<_>>())
    }

    #[test]
    fn the_least_goes_and_of_the_same_the_oldest() {
        use Fate::{Ends, Stays, Waits};
        let (here, there) = ([0.0; 3], [9.0, 0.0, 0.0]);
        let same = [(50.0, here, true); 3];
        assert_eq!(fates(GROUP, &same, Below::Waits), [Ends, Stays, Stays]);
        let older = Group { older_stay: true, ..GROUP };
        assert_eq!(fates(older, &same, Below::Waits), [Stays, Stays, Ends]);
        let ranks = [(50.0, here, true), (40.0, here, true), (50.0, here, true)];
        assert_eq!(fates(GROUP, &ranks, Below::Waits), [Stays, Ends, Stays]);
        let waits = Group { can_wait: true, ..GROUP };
        assert_eq!(fates(waits, &same, Below::Waits), [Waits, Stays, Stays]);
        assert_eq!(fates(waits, &same, Below::Ends), [Ends, Stays, Stays]);
        assert_eq!(fates(waits, &same, Below::GoesOn), [Stays; 3]);
        // Each object has its own, or all share it.
        let apart = [(50.0, here, true), (50.0, there, true), (50.0, here, true)];
        assert_eq!(fates(GROUP, &apart, Below::Waits), [Stays; 3]);
        let for_all = Group { for_all: true, ..GROUP };
        assert_eq!(fates(for_all, &apart, Below::Waits), [Ends, Stays, Stays]);
        // One that nobody hears takes no place.
        let quiet = [(50.0, here, true), (50.0, here, false), (50.0, here, true)];
        assert_eq!(fates(GROUP, &quiet, Below::Waits), [Stays; 3]);
    }

    #[test]
    fn who_is_far_away_counts_less() {
        let own = Rank { own: 50.0, afar: -10.0, reach: Some(20.0), highest: 100.0 };
        assert_eq!([0.0, 10.0, 90.0].map(|far| own.at(Some(far))), [50.0, 45.0, 40.0]);
        assert_eq!(own.at(None), 50.0);
        assert_eq!(Rank { own: 5.0, ..own }.at(Some(90.0)), 0.0);
        assert_eq!(Rank { own: 120.0, ..own }.at(None), 100.0);
    }
}
