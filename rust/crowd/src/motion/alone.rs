//! One part of the open model alone: a part, a floor, a piece or one small thing, all others gone
//! and the camera close (`open_alone`, `next_alone` and `next_inside` of app/exploded_motion.py).
use std::collections::HashMap;

use super::hand::piece_with;
use super::named::Key;
use super::{Motion, ease};
use crate::cutting::room::{Ends, around, diagonal};
use crate::cutting::split::Split;
use crate::lists::Way;
use crate::opening::plan::Plan;
use crate::opening::spread::at;
use crate::turning::Point;

const LEAST_LOOK: f64 = 0.2; // of the model's diagonal the camera shows around a small thing
const AROUND: f64 = 3.0; // or so many times the thing, where that is less
const CLOSEST_LOOK: f64 = 0.04; // but no less than this of the model's diagonal
const LEASH: f64 = 0.1; // of what the camera shows: so far a man walks before it follows
const WAY_OFF: f64 = 0.2; // of the piece's diagonal: how far its things come off it

/// What is alone: a part of the plan, a unit of it (a floor), a piece of that.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Place {
    pub part: usize,
    pub unit: Option<usize>,
    pub piece: Option<usize>,
    /// One small thing of that, by its number after the pieces.
    pub thing: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct Alone {
    pub now: Option<Place>,
    /// The box that the camera looks at, and the one before.
    looks_at: Option<Ends>,
    looked_at: Option<Ends>,
}

/// The number of the part of a *piece*, and of its unit in there.
pub(super) fn place_of(plan: &Plan, piece: usize) -> Option<(usize, usize)> {
    let mut parts = plan.group.units.iter().enumerate();
    parts.find_map(|(part, units)| {
        units.iter().position(|own| own.contains(&piece)).map(|unit| (part, unit))
    })
}

impl Plan {
    /// The number of the part of a piece or small thing, and of its unit in there.
    pub fn place_of(&self, split: &Split, number: usize) -> Option<(usize, usize)> {
        place_of(self, piece_with(split, number))
    }
}

/// Each thing's way off its *piece*: out through the side it is nearest to, all equally far, so
/// that they keep their places among each other.
fn ways_off(split: &Split, piece: usize) -> Vec<(usize, Point)> {
    let own = &split.boxes[piece];
    let length = WAY_OFF * diagonal(own);
    let things = (split.boxes.len()..).zip(&split.things).filter(|own| own.1.piece == piece);
    let way = |(number, thing): (usize, &crate::cutting::things::Thing)| {
        let mut away: Point = std::array::from_fn(|axis| {
            let middle = |own: &Ends| 0.5 * (own[axis] + own[axis + 3]);
            (middle(&thing.room) - middle(own)) / ((own[axis + 3] - own[axis]) * 0.5).max(1e-6)
        });
        away[1] = away[1].max(0.0); // nothing goes down into the ground
        let mut out = 0;
        for axis in 1..3 {
            if away[axis].abs() > away[out].abs() {
                out = axis;
            }
        }
        let mut way = [0.0; 3];
        way[out] = length.copysign(away[out]);
        (number, way)
    };
    things.map(way).filter(|own| !split.people.contains(&own.0)).collect()
}

/// The box *own* that the camera looks at, moved so far that what is at *there* now is no more
/// than the leash away from its middle.
fn led(own: &Ends, there: &Ends) -> Ends {
    let way: Point = std::array::from_fn(|axis| {
        0.5 * (there[axis] + there[axis + 3] - own[axis] - own[axis + 3])
    });
    let far = way.iter().map(|own| own * own).sum::<f64>().sqrt();
    let free = LEASH * diagonal(own);
    if far <= free {
        return *own;
    }
    std::array::from_fn(|at| own[at] + way[at % 3] * (1.0 - free / far))
}

impl Alone {
    /// The plan is another one: all parts are shown again.
    pub fn turns(&mut self, motion: &mut Motion) {
        (self.now, self.looked_at, self.looks_at) = (None, self.looks_at, None);
        motion.alone.clear();
        motion.off.clear();
        (motion.part_alone, motion.thing_alone, motion.shows_fronts) = (false, false, true);
    }

    /// Open only that, None: all.
    pub fn opens(&mut self, motion: &mut Motion, split: &Split, plan: &Plan, now: Option<Place>) {
        if now == self.now {
            return;
        }
        motion.rearranges();
        self.turns(motion);
        motion.front_things_of(plan, now.map(|own| own.part));
        let Some(place) = now else { return };
        self.now = now;
        let ways = match place.piece {
            Some(piece) => vec![(piece, [0.0; 3], 0.0)],
            None => plan.alone(split, place.part, place.unit),
        };
        if let &[(only, ..)] = ways.as_slice() {
            motion.off = ways_off(split, only)
                .into_iter()
                .map(|(thing, way)| Way { way, more: 0.0, number: thing as u32 })
                .collect();
        }
        let alone = |&(piece, way, more): &_| Way { way, more, number: piece as u32 };
        motion.alone = ways.iter().map(alone).collect();
        motion.part_alone = true;
        motion.thing_alone = place.thing.is_some();
        motion.shows_fronts = place.unit.is_none() && place.piece.is_none() && !motion.thing_alone;
        self.looks_at = looks_at(motion, split, plan, &ways, place.thing);
    }

    /// What is alone walks on, and the camera looks where it is now.
    pub fn follows(&mut self, motion: &Motion, split: &Split, plan: &Plan) {
        if let Some(thing) = self.now.and_then(|own| own.thing) {
            let there = looks_at(motion, split, plan, &[], Some(thing));
            self.looks_at = there.map(|there| self.looks_at.map_or(there, |own| led(&own, &there)));
        }
    }

    /// The boxes that the camera frames: while something is alone, that around it.
    pub fn framed(&self, motion: &Motion, mut boxes: Vec<Ends>) -> Vec<Ends> {
        let turn = motion.clock.turn;
        if self.looks_at.is_none() && (turn >= 1.0 || self.looked_at.is_none()) {
            return boxes;
        }
        let share = if turn >= 1.0 { 1.0 } else { ease(turn) };
        for own in &mut boxes {
            let (from, to) = (self.looked_at.unwrap_or(*own), self.looks_at.unwrap_or(*own));
            *own = if turn >= 1.0 {
                to
            } else {
                std::array::from_fn(|axis| from[axis] + (to[axis] - from[axis]) * share)
            };
        }
        boxes
    }

    /// How far the camera has come near to what is alone, 0 to 1.
    pub fn close(&self, motion: &Motion) -> f64 {
        let [now, before] = [&self.looks_at, &self.looked_at].map(|own| f64::from(own.is_some()));
        let turn = motion.clock.turn;
        before + (now - before) * if turn < 1.0 { ease(turn) } else { 1.0 }
    }

    /// What a double click on *number*, a piece or a small thing, opens alone, or beside the
    /// model (None).
    pub fn next(
        &self,
        motion: &Motion,
        split: &Split,
        plan: &Plan,
        number: Option<usize>,
    ) -> Option<Place> {
        if let Some(inside) = number.and_then(|own| self.inside(motion, split, plan, own)) {
            return Some(inside);
        }
        match self.now {
            Some(own) if own.thing.is_some() => return Some(Place { thing: None, ..own }),
            Some(own) if own.piece.is_some() => return Some(Place { piece: None, ..own }),
            _ => {}
        }
        let own = number.and_then(|own| place_of(plan, piece_with(split, own)));
        self.next_to(plan, own.map(|(part, unit)| (part, Some(unit))))
    }

    /// The same for a part or a unit of it, as by its name: first the part, then the unit, and
    /// back out again.
    pub fn next_to(&self, plan: &Plan, own: Option<Key>) -> Option<Place> {
        let units = &plan.group.units;
        if let Some((part, unit)) = own {
            let is_unit = units[part].len() > 1
                && (units.len() == 1 || self.now.is_some_and(|own| own.part == part));
            let unit = unit.filter(|_| is_unit);
            let goal = Place { part, unit, piece: None, thing: None };
            if Some(goal) != self.now && (units.len() > 1 || is_unit) {
                return Some(goal);
            }
        }
        self.now
            .filter(|own| own.unit.is_some() && units.len() > 1)
            .map(|own| Place { unit: None, ..own })
    }

    /// A small thing at once, as soon as the pieces are apart, or one piece of what is alone
    /// already when small things can come off it. None: the click means a whole part or floor, or
    /// leads out.
    fn inside(&self, motion: &Motion, split: &Split, plan: &Plan, number: usize) -> Option<Place> {
        let piece = piece_with(split, number);
        let is_there = match self.now {
            Some(own) => {
                own.thing.is_none() && motion.alone.iter().any(|own| own.number as usize == piece)
            }
            None => {
                let apart = plan.parts_apart();
                !plan.floors && !(motion.target() <= apart && apart < 1.0)
            }
        };
        let (part, unit) = place_of(plan, piece).filter(|_| is_there)?;
        let units = &plan.group.units[part];
        if plan.floors && units.len() > 1 && self.now.is_none_or(|own| own.unit.is_none()) {
            return None; // first the floor
        }
        let own = Place {
            part,
            unit: (units.len() > 1).then_some(unit),
            piece: (units[if units.len() > 1 { unit } else { 0 }].len() > 1).then_some(piece),
            thing: None,
        };
        if number != piece {
            return Some(Place { thing: Some(number), ..own });
        }
        let has_things = split.things.iter().any(|own| own.piece == piece);
        (self.now.is_some_and(|now| now != own) && has_things).then_some(own)
    }

    /// The next floor or part to open alone (*by* 1) or the one before (-1), with its rank from 1
    /// and how many there are; None: there is only one.
    pub fn beside(&self, motion: &Motion, plan: &Plan, by: isize) -> Option<(Place, usize, usize)> {
        let units = &plan.group.units;
        let (part, unit) = (self.now.map(|own| own.part), self.now.and_then(|own| own.unit));
        let whole = |part| Place { part, unit: None, piece: None, thing: None };
        let (mut there, now): (Vec<(Place, usize)>, _) = if unit.is_some() || units.len() == 1 {
            let part = part.unwrap_or(0);
            let floor = |unit| (Place { unit: Some(unit), ..whole(part) }, unit);
            ((0..units[part].len()).map(floor).collect(), unit)
        } else {
            ((0..units.len()).map(|part| (whole(part), part)).collect(), part)
        };
        there.retain(|&(place, number)| {
            let floors = &units[place.part];
            let floors = place.unit.map_or(&floors[..], |unit| &floors[unit..=unit]);
            Some(number) == now || !floors.iter().flatten().all(|&own| motion.is_gone(own))
        });
        if there.len() < 2 {
            return None;
        }
        let is_now = |own: &Place| (Some(own.part), own.unit) == (part, unit);
        let many = there.len();
        let rank = match there.iter().position(|own| is_now(&own.0)) {
            Some(at) => (at as isize + by).rem_euclid(many as isize) as usize,
            None if by > 0 => 0,
            None => many - 1,
        };
        Some((there[rank].0, rank + 1, many))
    }
}

/// Around what is alone once it is open. Of a tiny thing it is larger, so that one still sees
/// where that is.
fn looks_at(
    motion: &Motion,
    split: &Split,
    plan: &Plan,
    ways: &[(usize, Point, f64)],
    only: Option<usize>,
) -> Option<Ends> {
    let reaches = split.reaches();
    let off: HashMap<usize, Point> =
        motion.off.iter().map(|own| (own.number as usize, own.way)).collect();
    let mut boxes = Vec::new();
    if let Some(number) = only {
        let room = motion.room_of(split, number)?;
        boxes.push(at(&room, off.get(&number).copied().unwrap_or_default()));
    }
    for &(piece, way, _) in ways.iter().filter(|_| only.is_none()) {
        if off.is_empty() {
            boxes.push(at(&reaches[piece], way));
            continue;
        }
        boxes.push(at(&split.boxes[piece], way));
        for (number, thing) in (split.boxes.len()..).zip(&split.things) {
            if thing.piece == piece {
                boxes
                    .push(at(&at(&thing.room, way), off.get(&number).copied().unwrap_or_default()));
            }
        }
    }
    if motion.shows_fronts {
        for cloud in &plan.fronts.clouds {
            if let Some((_, way, _)) = ways.iter().find(|own| own.0 == cloud.stays) {
                boxes.extend(cloud.outermost.iter().map(|&(room, out)| at(&at(&room, *way), out)));
            }
        }
    }
    let found = around(&boxes)?;
    let home = diagonal(&around(&split.boxes)?);
    let least = (LEAST_LOOK * home).min((CLOSEST_LOOK * home).max(AROUND * diagonal(&found)));
    if diagonal(&found) >= least {
        return Some(found);
    }
    let half = least / (2.0 * 3.0_f64.sqrt());
    let middle = |axis: usize| 0.5 * (found[axis] + found[axis + 3]);
    Some(std::array::from_fn(|axis| middle(axis % 3) + if axis < 3 { -half } else { half }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_camera_follows_on_a_leash() {
        let own = [0.0, 0.0, 0.0, 3.0, 0.0, 4.0]; // 0.5 is free
        let gone = |way: f64| [way, 0.0, 0.0, 3.0 + way, 0.0, 4.0];
        assert_eq!(led(&own, &gone(0.4)), own);
        assert!((led(&own, &gone(2.5))[0] - 2.0).abs() < 1e-9);
    }
}
