//! What of the open model can have a name, where that is, and the lines that show where each part
//! came from: `named_keys`, `box_of` and `guides` of app/exploded_motion.py, app/plumb_lines.py
//! and `land_of` of app/exploded_labels.py.
use super::alone::Alone;
use super::{Motion, moved};
use crate::cutting::ground::{ground_of, is_flat};
use crate::cutting::room::{
    Ends, around, diagonal, first_least, first_most, height, length, middle,
};
use crate::cutting::split::Split;
use crate::opening::plan::Plan;
use crate::opening::spread::at;
use crate::turning::Point;

/// A line, from and to.
pub type Line = [Point; 2];
/// The number of a part, and of a unit in it or None for all of the part.
pub type Key = (usize, Option<usize>);

/// Guide lines; where there are more, only what has a name gets one.
const MOST_LINES: usize = 12;
/// Of the model's diagonal: a shorter way gets no line.
const SHORT: f64 = 0.01;
/// Of the building's diagonal: the dashes between two floors.
const DASH: f64 = 0.012;
const SPACE: f64 = 0.008;
/// Of it: less room between two floors gets none.
const SHORTEST: f64 = 0.02;
/// Of the floors' width: so far in from the corners they are.
const INSIDE: f64 = 0.03;
/// Of the model's height: what is higher is no ground to look at.
const GROUND_RISE: f64 = 0.5;

/// The open model as it is now.
#[derive(Clone, Copy)]
pub struct Opened<'a> {
    pub split: &'a Split,
    pub plan: &'a Plan,
    pub motion: &'a Motion,
    pub alone: &'a Alone,
}

impl Plan {
    /// The largest part that comes apart and is no ground: a hedge in one piece may well be
    /// longer than the house.
    pub fn largest(&self) -> Option<usize> {
        let flat = ground_of(&self.group.whole);
        let is_house = |&part: &usize| {
            !self.group.ground[part] && !flat[part] && self.group.units[part].len() > 1
        };
        let parts = (0..self.group.units.len()).filter(is_house);
        first_most(parts, |&part| diagonal(&self.group.whole[part]))
    }

    /// Whether the units are floors, wherever they go.
    pub fn is_by_floor(&self) -> bool {
        self.floors || self.plans
    }

    /// One group of the plan can be several parts of the model.
    pub fn pieces_of(&self, (part, unit): Key) -> Vec<usize> {
        match unit {
            Some(unit) => self.group.units[part][unit].clone(),
            None => self.group.units[part].concat(),
        }
    }

    /// Those of *pieces* that do not burst off their floor; all, if every one does.
    pub fn staying(&self, pieces: &[usize]) -> Vec<usize> {
        let stays = |own: &&usize| !self.fronts.ways.contains_key(own);
        let found: Vec<usize> = pieces.iter().filter(stays).copied().collect();
        if found.is_empty() { pieces.to_vec() } else { found }
    }

    /// Whether that part lies flat under the model: a fence is as low as ground beside the field
    /// it stands on, but the highest thing there.
    pub fn is_ground(&self, split: &Split, part: usize) -> bool {
        let own = around(self.pieces_of((part, None)).iter().map(|&piece| &split.boxes[piece]));
        let Some((own, whole)) = own.zip(around(&split.boxes)) else { return false };
        is_flat(&own, &whole) && height(&own) <= GROUND_RISE * height(&whole)
    }
}

impl Motion {
    /// The way of each piece once everything has arrived: what is laid out by it, like the names,
    /// does not jump about while the pieces glide.
    pub fn goal(&self) -> Vec<Point> {
        let (mut found, _) = self.ways(self.clock.target, None);
        if self.clock.hand_share == 1.0 {
            for (own, way) in found.iter_mut().zip(&self.hand) {
                *own = moved(*own, way.unwrap_or_default());
            }
        }
        found
    }

    /// Whether nothing of *pieces* is drawn.
    pub fn is_hidden(&self, pieces: &[usize]) -> bool {
        pieces.iter().all(|&own| self.hidden.contains(&(own as u32)) || self.is_gone(own))
    }
}

impl Opened<'_> {
    fn part(&self) -> Option<usize> {
        self.alone.now.map(|own| own.part)
    }

    fn unit(&self) -> Option<usize> {
        self.alone.now.and_then(|own| own.unit)
    }

    /// What can have a name, in the order of the numbers: a whole part, unless one looks at what
    /// is in it, it is the only building there, or it is the largest one and its pieces go apart
    /// too.
    pub fn keys(&self) -> Vec<Key> {
        let (plan, part) = (self.plan, self.part());
        if self.alone.now.is_some_and(|own| own.thing.is_some()) {
            return part.map(|part| (part, self.unit())).into_iter().collect();
        }
        let units = &plan.group.units;
        let target = self.motion.target();
        let is_apart = part.is_none() && plan.pieces_move && target > plan.parts_apart();
        let opened = is_apart.then(|| plan.largest()).flatten();
        let grounds = plan.group.ground.iter().filter(|own| **own).count();
        let is_only = units.len() - grounds == 1;
        let mut found = Vec::new();
        for (number, own) in units.iter().enumerate() {
            if part.is_some_and(|part| part != number) || self.motion.is_hidden(&own.concat()) {
                continue;
            }
            let is_inside = own.len() > 1
                && (part == Some(number)
                    || is_only
                    || opened == Some(number)
                    || plan.beside && target > 0.0);
            if !is_inside {
                found.push((number, None));
                continue;
            }
            let shown = (0..own.len()).filter(|&unit| {
                self.unit().is_none_or(|own| own == unit) && !self.motion.is_hidden(&own[unit])
            });
            found.extend(shown.map(|unit| (number, Some(unit))));
        }
        found
    }

    /// The box of a part or unit where it is with *offsets*, without the small things that go
    /// with it. Where its pieces went different ways, that around all of them.
    pub fn box_of(&self, (part, unit): Key, offsets: &[Point]) -> Option<Ends> {
        let group = &self.plan.group;
        let mut found = Vec::new();
        for number in unit.map_or(0..group.units[part].len(), |own| own..own + 1) {
            let pieces = self.plan.staying(&group.units[part][number]);
            let way = offsets[*pieces.first()?];
            if pieces.iter().all(|&piece| offsets[piece] == way) {
                found.push(at(&group.boxes[part][number], way));
            } else {
                found.extend(pieces.iter().map(|&own| at(&self.split.boxes[own], offsets[own])));
            }
        }
        around(&found)
    }

    /// The box of a small thing where it is now.
    pub fn thing_box(&self, thing: usize) -> Option<Ends> {
        let own = self.split.things.get(thing.checked_sub(self.split.boxes.len())?)?;
        let way = self.motion.things[thing].unwrap_or_default();
        let room = self.motion.room_of(self.split, thing)?;
        Some(at(&room, moved(self.motion.offsets[own.piece], way)))
    }

    /// The lines that show where each part and unit came from. A piece that is alone stays where
    /// it is. Of many only those of the *named*: fifty side by side show nothing.
    pub fn guides(&self, named: &[Key]) -> Vec<Line> {
        if self.alone.now.is_some_and(|own| own.piece.is_some()) {
            return Vec::new();
        }
        if self.plan.floors {
            return self.between_floors();
        }
        let (split, offsets) = (self.split, &self.motion.offsets);
        let shortest = SHORT * around(&split.boxes).map_or(0.0, |own| diagonal(&own));
        let size = |&piece: &usize| diagonal(&split.boxes[piece]);
        let (mut lines, mut chosen) = (Vec::new(), Vec::new());
        for (part, units) in self.plan.group.units.iter().enumerate() {
            if self.part().is_some_and(|own| own != part) {
                continue;
            }
            let heads: Vec<usize> =
                if self.part().is_some() && (self.unit().is_some() || units.len() == 1) {
                    units[self.unit().unwrap_or(0)].clone()
                } else {
                    units.iter().filter_map(|own| first_most(own.iter().copied(), size)).collect()
                };
            let largest = first_most(heads.iter().copied(), size);
            let stays = first_least(heads.iter().copied(), |&own| length(self.inner_way(own)));
            let Some(stays) = stays else { continue };
            for (number, &piece) in heads.iter().enumerate() {
                if self.motion.hidden.contains(&(piece as u32)) {
                    continue;
                }
                let is_still = piece == stays || self.plan.beside;
                let start = if is_still { [0.0; 3] } else { offsets[stays] };
                let way: Point = std::array::from_fn(|axis| start[axis] - offsets[piece][axis]);
                if length(way) <= shortest {
                    continue;
                }
                let home = middle(&split.boxes[piece]);
                let line = [moved(home, start), moved(home, offsets[piece])];
                lines.push(line);
                if named.contains(&(part, Some(number)))
                    || Some(piece) == largest && named.contains(&(part, None))
                {
                    chosen.push(line);
                }
            }
        }
        if lines.len() <= MOST_LINES { lines } else { chosen }
    }

    fn inner_way(&self, piece: usize) -> Point {
        if self.part().is_none() {
            return self.plan.inside[piece];
        }
        let own = self.motion.alone.iter().find(|own| own.number as usize == piece);
        own.map_or([0.0; 3], |own| own.way)
    }

    /// The dashes from floor to floor of each building that is shown.
    fn between_floors(&self) -> Vec<Line> {
        if self.unit().is_some() {
            return Vec::new();
        }
        let whole = around(&self.split.boxes).map_or(0.0, |own| diagonal(&own));
        let mut found = Vec::new();
        for (part, units) in self.plan.group.units.iter().enumerate() {
            if units.len() < 2 || self.part().is_some_and(|own| own != part) {
                continue;
            }
            let shown = (0..units.len()).filter(|&unit| !self.motion.is_hidden(&units[unit]));
            let floors: Vec<Ends> = shown
                .filter_map(|unit| self.box_of((part, Some(unit)), &self.motion.offsets))
                .collect();
            for pair in floors.windows(2) {
                found.extend(dashes(&pair[0], &pair[1], whole));
            }
        }
        found
    }
}

/// The dashes from the top of the floor *below* to the foot of the one *above*, at the corners of
/// the ground that both cover, as architects draw them.
fn dashes(below: &Ends, above: &Ends, whole: f64) -> Vec<Line> {
    let (foot, head) = (below[4], above[1]);
    let ends = |axis: usize| {
        let (low, high) = (below[axis].max(above[axis]), below[axis + 3].min(above[axis + 3]));
        let room = INSIDE * (high - low);
        (low < high).then_some([low + room, high - room])
    };
    let (Some(across), Some(along)) = (ends(0), ends(2)) else { return Vec::new() };
    if head - foot < SHORTEST * whole {
        return Vec::new();
    }
    let step = (DASH + SPACE) * whole;
    let mut found = Vec::new();
    for x in across {
        for z in along {
            for number in 0..=((head - foot) / step) as usize {
                let start = foot + number as f64 * step;
                let end = head.min(start + DASH * whole);
                if end > start {
                    found.push([[x, start, z], [x, end, z]]);
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::opened::tests::house;
    use crate::opening::spread::Direction;

    #[test]
    fn the_floors_of_a_house_have_names_and_dashes_between_them() {
        let split = house();
        let plan = Plan::new(&split, Direction::Layers, [1.0, 0.0, 0.0]);
        let (mut motion, alone) = (Motion::closed(&split), Alone::default());
        motion.goes_along(&split, &plan);
        motion.open_to(1.0, plan.stories(), true);
        let opened = Opened { split: &split, plan: &plan, motion: &motion, alone: &alone };
        assert_eq!(opened.keys(), [(0, Some(0)), (0, Some(1))]);
        assert_eq!(motion.goal(), motion.offsets);
        let lines = opened.guides(&[]);
        assert!(!lines.is_empty() && lines.len() % 4 == 0);
        let top = opened.box_of((0, Some(1)), &motion.offsets).unwrap()[1];
        assert!(lines.iter().all(|[from, to]| 3.0 <= from[1] && to[1] <= top));
    }
}
