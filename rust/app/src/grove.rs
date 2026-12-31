//! The trees of a work area while its building works: one after another is felled, and another grows in its place. What
//! happens to which tree and when is told once, for a while, and then begins again: `grove_1800`, `grove_117`.
//!
//! Here is what one tree goes through and how it stands at a moment. Times in thousandths of a second since the object
//! was opened, by the clock of what moves for itself.
use anno_files::{felling_117, felling_1800};
use anno_render::matrix::{Matrix, times};

use crate::figure::{GONE, UNMOVED};

/// How a tree falls over, by its game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Falls {
    Of1800(felling_1800::Felling),
    Of117(felling_117::Felling),
}

/// A tree that falls over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    pub at: f64,
    /// To which side.
    pub side: f64,
    pub falls: Falls,
}

impl Cut {
    fn leans(&self, now: f64) -> f64 {
        match &self.falls {
            Falls::Of1800(own) => own.leans(now - self.at),
            Falls::Of117(own) => own.leans(now - self.at),
        }
    }
}

/// One tree, or a stump, from its planting until the next stands on its tile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Life {
    /// When it was planted; None: before all that is told here.
    pub planted: Option<f64>,
    /// When it began to grow and how long it takes; None: it stays as large as it is.
    pub grows: Option<[f64; 2]>,
    /// How large it is in the end, of its size.
    pub size: f64,
    pub cut: Option<Cut>,
    /// When it is cleared away.
    pub cleared: Option<f64>,
    /// After so long everything begins again.
    pub lasts: f64,
}

impl Life {
    /// One of that *size* to which nothing happens.
    pub fn still(size: f64, lasts: f64) -> Self {
        Self { planted: None, grows: None, size, cut: None, cleared: None, lasts }
    }

    /// How large it is then; None: it is not there.
    fn large(&self, now: f64) -> Option<f64> {
        if self.planted.is_some_and(|own| now < own) || self.cleared.is_some_and(|own| now >= own) {
            return None;
        }
        let part = self.grows.map_or(1.0, |[began, takes]| ((now - began) / takes).clamp(0.0, 1.0));
        Some(self.size * part)
    }

    /// How much of it is there at that second, 0 to 1: Anno 117 lets a tree that lies fade.
    pub fn is_there(&self, seconds: f64) -> f64 {
        let now = (seconds * 1000.0).rem_euclid(self.lasts);
        match self.cut {
            Some(Cut { at, falls: Falls::Of117(own), .. }) => own.is_there(now - at),
            _ => 1.0,
        }
    }

    /// What brings it from full size, upright, to how it is at that second.
    pub fn stands(&self, seconds: f64) -> Matrix {
        let now = (seconds * 1000.0).rem_euclid(self.lasts);
        let Some(large) = self.large(now).filter(|own| *own > 0.0) else { return GONE };
        let mut found = UNMOVED;
        [0, 5, 10].into_iter().for_each(|at| found[at] = large);
        let Some(cut) = self.cut.filter(|own| now > own.at) else { return found };
        // About a line on the ground through its foot.
        let ((z, x), (sin, cos)) = (cut.side.sin_cos(), cut.leans(now).sin_cos());
        let rest = 1.0 - cos;
        let turned = [
            [cos + x * x * rest, z * sin, x * z * rest, 0.0],
            [-z * sin, cos, x * sin, 0.0],
            [x * z * rest, -x * sin, cos + z * z * rest, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        times(&turned.concat().try_into().unwrap_or(UNMOVED), &found)
    }

    /// Whether anything of it changes while it is told.
    pub fn is_moving(&self) -> bool {
        let is_growing = self.grows.is_some_and(|[began, takes]| began + takes > 0.0);
        is_growing || self.planted.is_some() || self.cut.is_some() || self.cleared.is_some()
    }
}

/// A way of a worker to a tree and back. In the same time as `Life`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    pub worker: usize,
    /// The number of the tile among those that are for trees.
    pub tile: usize,
    pub leaves: f64,
    pub arrives: f64,
    /// Until when they are at work there, and then the tree falls, unless they only gather; None: it
    /// was too young, and they left it.
    pub works: Option<f64>,
    /// Anno 117 knows no way home: it is when they arrive.
    pub home: f64,
}

/// What stands on a tile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stands {
    pub tile: usize,
    /// Anno 117: no tree, but what is left of one.
    pub is_stump: bool,
    pub life: Life,
}

/// What happens on all tiles.
pub struct Grove {
    /// All that stands there in that time.
    pub lives: Vec<Stands>,
    /// In the order in which they begin.
    pub rounds: Vec<Round>,
    pub lasts: f64,
}

impl Grove {
    /// Of all that is known only what is seen from 0 until it *lasts*.
    pub fn told_from_0(mut lives: Vec<Stands>, mut rounds: Vec<Round>, lasts: f64) -> Self {
        lives.retain(|own| {
            let own = &own.life;
            own.cleared.is_none_or(|own| own > 0.0) && own.planted.is_none_or(|own| own < lasts)
        });
        for Stands { life, .. } in &mut lives {
            life.planted = life.planted.filter(|own| *own > 0.0);
            life.cut = life.cut.filter(|own| own.at < lasts);
            life.cleared = life.cleared.filter(|own| *own < lasts);
        }
        rounds.retain(|own| own.home > 0.0);
        Self { lives, rounds, lasts }
    }

    /// For the log.
    pub fn told(&self) -> String {
        let cuts = self.rounds.iter().filter_map(|own| own.works);
        let cuts = cuts.filter(|own| (0.0..self.lasts).contains(own));
        let first = cuts.clone().fold(self.lasts, f64::min) / 1000.0;
        if self.lives.iter().all(|own| own.life.cut.is_none()) {
            let (many, minutes) = (cuts.count(), self.lasts / 60_000.0);
            return format!(
                "{many} trees are gathered from in {minutes:.0} minutes, the first until {first:.0} s"
            );
        }
        let at_first = |own: &&Stands| own.life.large(0.0).is_some_and(|own| own < 0.75);
        let (stumps, trees) = self.lives.iter().partition::<Vec<_>, _>(|own| own.is_stump);
        let small = trees.into_iter().filter(at_first).count();
        let stumps = stumps.iter().filter(|own| own.life.large(0.0).is_some()).count();
        format!(
            "{} trees are felled in {:.0} minutes, the first after {first:.0} s; {small} are small and {stumps} \
             stumps when it is opened",
            cuts.count(),
            self.lasts / 60_000.0
        )
    }

    /// What stands on a *tile* then, the last that came there: whether it is a stump, and how large it is.
    #[cfg(test)]
    pub fn on(&self, tile: usize, now: f64) -> Option<(bool, f64)> {
        let mut found = self.lives.iter().rev().filter(|own| own.tile == tile);
        found.find_map(|own| Some((own.is_stump, own.life.large(now)?)))
    }

    #[cfg(test)]
    pub fn each_tile_has_one(&self, tiles: usize) {
        for tile in 0..tiles {
            let own: Vec<_> = self.lives.iter().filter(|own| own.tile == tile).collect();
            for now in (0..(self.lasts / 1000.0) as u32).map(|own| f64::from(own) * 1000.0) {
                let there: Vec<_> =
                    own.iter().filter(|own| own.life.large(now).is_some()).collect();
                // Beside its stump a tree still falls.
                let falls = |own: &Stands| own.life.cut.is_some_and(|own| own.at < now);
                let is_well = match there[..] {
                    [_] => true,
                    [tree, stump] => falls(tree) && stump.is_stump,
                    _ => false,
                };
                assert!(is_well, "{tile} at {now}");
            }
        }
    }
}
