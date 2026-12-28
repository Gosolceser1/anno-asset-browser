//! The slicing plane, the burning hole and the archers.

use anno_effects::shape::Block;
use anno_sound::happens::What;

use crate::burn::crew::Aim;
use crate::slice_tool::Slices;
use crate::slicing::{Cut, Shape};

use super::Scene;
use super::feels::goes_on;

impl Scene {
    /// What the user does with the slicing plane or the round hole.
    pub fn slices(&mut self, own: Slices) {
        let (_, view) = self.camera.matrices();
        let begins =
            matches!(own, Slices::With(with) if with.is_hole()) && !self.slice.with.is_hole();
        let place = if begins { self.near_middle() } else { None };
        let middle = place.unwrap_or_else(|| self.block.middle());
        self.slice.takes(own, [view[2], view[6], view[10]], || middle);
        if matches!(own, Slices::With(_)) {
            self.archers.dismiss();
        }
    }

    /// Let archers light the burning hole: it opens when their first arrow hits.
    pub fn calls_archers(&mut self) {
        if let (true, Cut::Hole { centre, .. }) = (self.slice.burns(), self.slice.cut) {
            self.archers.call(centre, self.folder.as_ref());
            self.slice.holds(self.archers.waits());
        }
    }

    /// Let the archers go on; whether the picture has to because of them.
    pub(super) fn shoots(&mut self, now: f64) -> bool {
        let hole = self.slice.cut.shape(self.block.low, self.block.high, 1.0);
        match hole.and_then(|own| own.burning()).filter(|_| self.slice.burns()) {
            Some(hole) if self.archers.is_busy() => {
                let poses = match &self.show {
                    Some(_) => Some(&self.poses),
                    None => (!self.opening.is_home()).then_some(&self.opening.poses),
                };
                let ways = || poses.map(|all| all.iter().map(|own| own.way).collect());
                let solid = || self.model.solid(self.lived, ways());
                let aim = Aim { block: self.block, hole, solid: &solid };
                let opened = self.slice.burning().map(|_| self.slice.opened());
                let with = (&mut self.camera, self.particles.as_mut());
                let waits = self.archers.step(aim, opened, with, now);
                self.slice.holds(waits);
            }
            _ => {
                self.archers.dismiss();
                self.slice.holds(false);
            }
        }
        if let Some(says) = self.archers.says.take() {
            self.says = Some(says);
        }
        self.archers.is_busy()
    }

    /// What cuts the model now. A plane goes through all that is taken apart; a hole keeps its
    /// size.
    pub(super) fn cut(&self) -> Option<Shape> {
        let is_there = self.slice.is_on && !self.slice.is_held();
        let own = is_there.then_some(self.slice.cut)?;
        let room = match own {
            Cut::Plane { .. } => self.opening.room(),
            Cut::Hole { .. } => None,
        };
        let Block { low, high } = room.unwrap_or(self.block);
        own.shape(low, high, self.slice.opened())
    }

    /// Let the fire of a burning hole go on.
    pub(super) fn burns(&mut self) -> Result<(), String> {
        let Block { low, high } = self.block;
        // While the archers come, the fire is read and laid out.
        let burnt = self.slice.burning().map(|own| own.0);
        let burnt = burnt.or(self.slice.is_held().then_some(0.0));
        let hole = burnt.and_then(|_| self.slice.cut.shape(low, high, 1.0));
        let poses = match &self.show {
            Some(_) => Some(&self.poses),
            None => (!self.opening.is_home()).then_some(&self.opening.poses),
        };
        let ways = || poses.map(|all| all.iter().map(|own| own.way).collect());
        let open = if self.show.is_some() { 0.0 } else { self.opening.how_open() };
        self.fire.step(
            (hole.and_then(|own| own.burning()), burnt.unwrap_or(0.0), low[1], open),
            self.folder.as_ref(),
            (self.model.gl(), self.particles.as_mut()),
            || self.model.solid(self.lived, ways()),
        );
        if let Some((place, loud)) = burnt.and_then(|seconds| self.fire.heard(seconds)) {
            goes_on(What::Burns, place, loud);
        }
        if std::mem::take(&mut self.fire.has_new_bits) {
            self.model.sheds(&self.fire.bits)?;
        }
        if !self.fire.loose.is_empty() {
            self.hangs = Some((self.slice.cut, self.fire.loose.clone()));
        }
        // What has burned away does not come back as long as the hole is that one.
        let is_there = self.slice.is_on && self.opening.is_home();
        let hangs = self.hangs.iter().filter(|own| is_there && own.0 == self.slice.cut);
        let seconds = burnt.unwrap_or(f64::INFINITY);
        let loose = hangs.flat_map(|own| &own.1).filter_map(|own| own.now(seconds)).collect();
        self.model.burns_too(loose);
        Ok(())
    }

    /// Whether what burns is still being read or laid out.
    pub fn waits_for_fire(&self) -> bool {
        self.fire.waits() || self.archers.waits()
    }
}
