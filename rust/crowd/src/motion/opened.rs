//! The model as the slider takes it apart: `open_to`, `turn_to` and `_rearrange` of
//! app/exploded_motion.py. This is what the program calls; the rest of `Motion` is told by
//! Python.
use super::{Clock, Motion, Plan, scaled};
use crate::cutting::room::{Ends, around, diagonal};
use crate::cutting::split::Split;
use crate::floors::Rise;
use crate::lists::Way;
use crate::opening::fronts::spins;
use crate::opening::layers::Grouping;
use crate::opening::plan;
use crate::opening::spread::at;
use crate::turning::{Point, Turn};

/// How many floors are over that of each piece that can be taken off (app/peeled_floors.py).
fn levels(group: &Grouping) -> Vec<Way> {
    let buildings = group.units.iter().zip(&group.ground).filter(|own| !own.1);
    let floors = buildings
        .flat_map(|(units, _)| units.iter().rev().enumerate().take(units.len().saturating_sub(1)));
    let all = floors.flat_map(|(over, unit)| {
        unit.iter().map(move |&piece| Way {
            way: [0.0; 3],
            more: over as f64,
            number: piece as u32,
        })
    });
    all.collect()
}

impl Motion {
    /// The closed model.
    pub fn closed(split: &Split) -> Self {
        let pieces = split.boxes.len();
        let count = pieces + split.things.len();
        let still = vec![[0.0; 3]; pieces];
        Self {
            clock: Clock {
                turn: 1.0,
                hand_share: 1.0,
                last: f64::NAN,
                air_at: f64::NAN,
                ..Clock::default()
            },
            offsets: still.clone(),
            arranged: still.clone(),
            faded: vec![0.0; pieces],
            things: vec![None; count],
            turns: vec![None; count],
            hand: vec![None; count],
            gone: vec![0.0; count],
            shows_fronts: true,
            diagonal: around(&split.boxes).map_or(0.0, |own| diagonal(&own)),
            ..Self::new(pieces, count)
        }
    }

    /// Go along that plan from where all is now.
    pub fn goes_along(&mut self, split: &Split, own: &plan::Plan) {
        self.rearranges();
        self.clock.peeled = 0.0; // the floors taken off come back
        if own.floors {
            self.levels = levels(&own.group);
        }
        let fronts = &own.fronts;
        self.plan = Plan {
            apart: own.apart.clone(),
            room: own.room.clone(),
            inside: own.inside.clone(),
            part_waits: own.part_waits.clone(),
            piece_waits: own.piece_waits.clone(),
            fronts: fronts
                .ways
                .iter()
                .map(|(&piece, &way)| Way { way, more: 0.0, number: piece as u32 })
                .collect(),
            spins: spins(split, fronts, &own.piece_waits),
            clouds: fronts.clouds.iter().map(|own| own.stays as u32).collect(),
            parts_move: own.parts_move,
            pieces_move: own.pieces_move,
            bursts: !fronts.ways.is_empty() || !fronts.things.is_empty(),
        };
        self.front_things_of(own, None);
    }

    /// The small things that come off the walls: of all, or of one *part*.
    pub(super) fn front_things_of(&mut self, own: &plan::Plan, part: Option<usize>) {
        let wait = |piece: usize| own.piece_waits[piece];
        let is_in = |piece: usize| {
            part.is_none_or(|part| own.group.units[part].iter().any(|unit| unit.contains(&piece)))
        };
        self.front_things = own
            .fronts
            .things
            .iter()
            .filter(|(_, (piece, _))| is_in(*piece))
            .map(|(&thing, &(piece, way))| Way { way, more: wait(piece), number: thing as u32 })
            .collect();
    }

    /// From where the pieces are now it goes on.
    pub(super) fn rearranges(&mut self) {
        self.rise = None;
        self.left.clone_from(&self.arranged);
        self.left_faded.clone_from(&self.faded);
        self.left_things.clone_from(&self.came_off);
        self.tipped = vec![None; self.count];
        self.clock.turn = 0.0;
    }

    /// An effect is broken off: from where it has put everything the pieces go on, closed. *all*:
    /// of each piece and small thing how far it is, how much of it is gone, and its turn.
    pub fn begins_at(&mut self, all: &[(Point, f64, Option<Turn>)]) {
        for (number, &(way, faded, turn)) in all.iter().enumerate() {
            if number < self.pieces {
                (self.offsets[number], self.faded[number]) = (way, faded);
            } else {
                self.things[number] = (way != [0.0; 3]).then_some(way);
            }
            self.turns[number] = turn;
        }
        self.arranged.clone_from(&self.offsets);
        self.came_off.clone_from(&self.things);
        (self.clock.shown, self.clock.target, self.clock.speed) = (0.0, 0.0, 0.0);
        self.rearranges();
        self.tipped.clone_from(&self.turns);
    }

    /// Glide to *amount*, 0 (together, also what a hand moved) to 1 (all pieces apart). *floors*: how many the highest
    /// building of the plan has, when they are over each other: they lift off one after the other,
    /// and fall when all is closed.
    pub fn open_to(&mut self, amount: f64, floors: Option<usize>, at_once: bool) {
        if amount == 0.0 {
            self.put_back();
        }
        if self.rise.is_some() && amount != self.clock.target {
            self.rearranges(); // on from where the floors are now
            self.clock.shown = self.clock.target;
        }
        if let (Some(floors), false, None) = (floors, at_once, &self.rise) {
            let is_open = self.clock.shown == 1.0 && self.clock.target == 1.0;
            if amount == 1.0 && self.clock.shown == 0.0 {
                self.rise = Some(Rise::opens(floors, self.plan.parts_move));
            } else if amount == 0.0 && is_open && self.clock.turn >= 1.0 {
                self.rise = Some(Rise::closes(floors, self.plan.parts_move));
            }
        }
        self.clock.target = amount;
        if at_once {
            (self.clock.shown, self.clock.turn, self.rise) = (amount, 1.0, None);
            self.place();
        }
    }

    /// Let so many of the top floors be off, all but one at the most. How many that are.
    pub fn takes_off(&mut self, floors: usize) -> usize {
        let floors = floors.min(self.most_off());
        self.clock.peeled = floors as f64;
        floors
    }

    /// How many floors can be off: one stays.
    pub fn most_off(&self) -> usize {
        self.levels.iter().map(|own| own.more as usize + 1).max().unwrap_or(0)
    }

    pub fn taken_off(&self) -> usize {
        self.clock.peeled as usize
    }

    /// While the floors lift off: how many seconds that takes.
    pub fn lifts(&self) -> Option<f64> {
        self.rise.as_ref().filter(|own| own.falls == 0).map(|own| own.seconds)
    }

    /// Exactly these pieces and small things are not drawn, whatever else happens.
    pub fn hides(&mut self, numbers: Vec<u32>) {
        self.hidden = numbers;
        self.place();
    }

    /// Whether that *piece* is on a floor that is off.
    pub fn is_gone(&self, piece: usize) -> bool {
        let is_off = |own: &Way| own.number as usize == piece && own.more < self.clock.peeled;
        self.levels.iter().any(is_off)
    }

    /// How far it is open now.
    pub fn amount(&self) -> f64 {
        self.clock.shown
    }

    pub fn target(&self) -> f64 {
        self.clock.target
    }

    /// Whether it is on its way from one plan to another.
    pub fn is_turning(&self) -> bool {
        self.clock.turn < 1.0
    }

    /// Whether everything is at its place and stays there.
    pub fn is_home(&self) -> bool {
        self.clock.shown == 0.0
            && self.clock.target == 0.0
            && self.clock.turn >= 1.0
            && self.rise.is_none()
            && !self.part_alone
            && self.clock.peeled == 0.0
            && self.clock.peeled_shown == 0.0
            && !self.is_moved()
    }

    /// All that is turned or, of the small things, off its piece: its number, how far, its turn.
    pub fn small(&self) -> impl Iterator<Item = (usize, Point, Option<Turn>)> {
        (self.pieces..self.count).filter_map(|number| {
            let (way, turn) = (self.things[number], self.turns[number]);
            (way.is_some() || turn.is_some()).then_some((number, way.unwrap_or_default(), turn))
        })
    }

    /// The boxes that the camera frames: each piece with its small things where it is laid out,
    /// and of what flew off a floor only the outermost.
    pub fn arranged_boxes(&self, own: &plan::Plan, reaches: &[Ends]) -> Vec<Ends> {
        let mut found = Vec::new();
        for cloud in own.fronts.clouds.iter().filter(|_| !self.part_alone) {
            let share = self.front_share(own.piece_waits[cloud.stays]);
            let floor = self.arranged[cloud.stays];
            found.extend(cloud.outermost.iter().map(|&(room, way)| {
                let way = scaled(way, share);
                at(&room, std::array::from_fn(|axis| floor[axis] + way[axis]))
            }));
        }
        let leaves_out = !found.is_empty() && self.clock.turn >= 1.0;
        let pieces = reaches.iter().zip(&self.arranged).enumerate();
        let shown = pieces.filter(|(piece, _)| !leaves_out || !own.fronts.ways.contains_key(piece));
        found.extend(shown.map(|(_, (room, &way))| at(room, way)));
        found
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::opening::spread::Direction;

    /// A house of two floors.
    pub fn house() -> Split {
        let floor = |low: f64| [0.0, low, 0.0, 10.0, low + 3.0, 10.0];
        Split {
            piece_of: Vec::new(),
            numbers: Vec::new(),
            parts: vec![vec![0, 1]],
            boxes: vec![floor(0.0), floor(3.0)],
            spots: Vec::new(),
            stories: Default::default(),
            plants: vec![false],
            things: Vec::new(),
            ground: vec![false; 2],
            people: Default::default(),
            copies: Vec::new(),
        }
    }

    fn plays(motion: &mut Motion, now: &mut f64) -> f64 {
        let begins = *now;
        while motion.step(*now, true, false).is_some_and(|own| own.moves != 0) {
            *now += 0.02;
            assert!(*now < begins + 20.0);
        }
        *now - begins
    }

    #[test]
    fn a_house_opens_into_its_floors_and_falls_together_again() {
        let split = house();
        let own = plan::Plan::new(&split, Direction::Layers, [1.0, 0.0, 0.0]);
        assert!(own.floors && own.pieces_move);
        let (mut motion, mut now) = (Motion::closed(&split), 1.0);
        motion.goes_along(&split, &own);
        plays(&mut motion, &mut now);
        motion.open_to(1.0, Some(2), false);
        plays(&mut motion, &mut now);
        assert_eq!(motion.offsets, own.inside);
        motion.open_to(0.0, Some(2), false);
        plays(&mut motion, &mut now);
        assert_eq!(motion.offsets, [[0.0; 3]; 2]);
        assert!(motion.is_home());
    }

    #[test]
    fn another_direction_begins_where_the_pieces_are() {
        let split = house();
        let (mut motion, mut now) = (Motion::closed(&split), 1.0);
        let own = plan::Plan::new(&split, Direction::Upward, [1.0, 0.0, 0.0]);
        motion.goes_along(&split, &own);
        motion.open_to(1.0, None, true);
        let before = motion.offsets.clone();
        let other = plan::Plan::new(&split, Direction::Sideways, [1.0, 0.0, 0.0]);
        motion.goes_along(&split, &other);
        motion.step(now, true, false);
        assert_eq!(motion.offsets, before);
        plays(&mut motion, &mut now);
        assert_eq!(motion.offsets, other.inside);
    }
}
