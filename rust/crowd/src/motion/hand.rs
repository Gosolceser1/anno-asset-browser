//! Pieces of the open model that a hand moves: `held_with`, `pull`, `push` and `put_back` of
//! app/exploded_motion.py.
use super::alone::{Alone, place_of};
use super::{Motion, STILL, moved, scaled};
use crate::cutting::split::Split;
use crate::opening::plan::Plan;
use crate::turning::{Point, Push, Spin, long};

const GLIDES: [f64; 2] = [0.22, 0.5]; // seconds until about a third of a push is left: heavy, light
const FASTEST: f64 = 0.7; // of the building's diagonal a second
const RESTS: f64 = 0.002; // the same: slower is still
const SETTLED: f64 = 0.0005; // so much of the way back is gone at once

impl Motion {
    fn spin_of(&self, number: usize) -> Option<&Spin> {
        self.plan.spins.iter().find(|own| own.number as usize == number)
    }

    /// *number*, or else the piece it is on, when that has burst off its floor.
    pub fn afloat(&self, split: &Split, number: usize) -> Option<usize> {
        let piece = piece_with(split, number);
        let is_afloat = |own: &usize| self.turns[*own].is_some() && self.spin_of(*own).is_some();
        [number, piece].into_iter().find(is_afloat).filter(|_| self.hangs())
    }

    /// What flies with *number* in one: the tiny bits on it too.
    pub(super) fn flies_with(&self, number: usize) -> Vec<usize> {
        let Some(own) = self.spin_of(number) else { return Vec::new() };
        let like = |one: &&Spin| (one.pivot, one.axis, one.most) == (own.pivot, own.axis, own.most);
        self.plan.spins.iter().filter(like).map(|one| one.number as usize).collect()
    }

    /// The pieces that a hand on *number*, a piece or a small thing, moves: its whole part until
    /// the parts open, then its unit; the piece itself once that is open alone or has burst off
    /// its floor, with the tiny ones on it.
    pub fn held_with(
        &self,
        split: &Split,
        plan: &Plan,
        alone: &Alone,
        number: usize,
    ) -> Vec<usize> {
        if let Some(own) = self.afloat(split, number) {
            return self.flies_with(own);
        }
        let piece = piece_with(split, number);
        if piece != number && self.things[number].is_some() {
            return vec![number]; // a small thing that came off
        }
        let Some((part, unit)) = place_of(plan, piece) else { return vec![piece] };
        let units = &plan.group.units;
        match alone.now {
            None if units.len() > 1 && plan.parts_move && self.target() <= plan.parts_apart() => {
                units[part].iter().flatten().copied().collect()
            }
            Some(own) if own.unit.is_some() || units[part].len() == 1 => vec![piece],
            _ => units[part][unit].clone(),
        }
    }

    /// Move *pieces* on by *way* from where they are.
    pub fn pull(&mut self, pieces: &[usize], way: Point) {
        let share = std::mem::replace(&mut self.clock.hand_share, 1.0);
        for own in self.hand.iter_mut().flatten() {
            *own = scaled(*own, share); // they were still on their way back
        }
        self.pushes.retain(|push| !push.pieces.iter().any(|own| pieces.contains(&(*own as usize))));
        for &piece in pieces {
            self.hand[piece] = Some(moved(self.hand[piece].unwrap_or(STILL), way));
        }
        self.place();
    }

    /// A hand let *pieces* go at that *speed*: what hangs in the air glides on.
    pub fn push(&mut self, pieces: &[usize], speed: Point) {
        let lights = pieces.iter().filter_map(|&own| Some(self.spin_of(own)?.light));
        let light = lights.fold(f64::INFINITY, f64::min);
        let fast = long(&speed);
        if light.is_infinite() || fast == 0.0 {
            return;
        }
        self.pushes.push(Push {
            place: 0,
            pieces: pieces.iter().map(|&own| own as u32).collect(),
            speed: scaled(speed, (FASTEST * self.diagonal / fast).min(1.0)),
            glides: GLIDES[0] + (GLIDES[1] - GLIDES[0]) * light,
            least: RESTS * self.diagonal,
        });
    }

    /// What a hand has moved glides back.
    pub fn put_back(&mut self) {
        if self.is_moved() && self.clock.hand_share == 1.0 {
            self.clock.hand_share -= SETTLED;
        }
    }

    /// Whether a hand has moved anything.
    pub fn is_moved(&self) -> bool {
        self.hand.iter().any(Option::is_some)
    }
}

/// The piece that *number*, a piece or a small thing, is on.
pub(super) fn piece_with(split: &Split, number: usize) -> usize {
    let thing = number.checked_sub(split.boxes.len()).and_then(|own| split.things.get(own));
    thing.map_or(number, |own| own.piece)
}
