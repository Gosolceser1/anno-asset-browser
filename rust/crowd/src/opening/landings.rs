//! Which floors of the open model come home, and which burst in the air: the picture gives a
//! little there (`bodies`, `floors`, `gap` and `_pop` of app/floor_dust.py).
use super::plan::Plan;
use super::spread::Direction;
use crate::cutting::room::{Ends, around, diagonal};
use crate::cutting::split::Split;
use crate::motion::Motion;

// The viewer's own sizes, of the model's diagonal:
const TOUCHES: f64 = 0.002; // nearer than this to its place, something stands on it
const OFF: f64 = 0.035; // further than this it has left; between the two nothing changes
const LARGE: f64 = 0.12; // what is smaller lands unheard
const MOST: usize = 24; // things that land, the largest
const KICK: f64 = 0.35; // of the weight of a floor is felt when it bursts in the air

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Happens {
    Leaves,
    Lands,
    Bursts,
}

/// What a floor has just done.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub happens: Happens,
    pub pieces: Vec<usize>,
    /// Its box at home.
    pub block: Ends,
    /// The piece whose way it has gone along with: that of the floor below, or its own.
    pub on: Option<usize>,
    /// How heavy that is felt, 0 to 1 of the whole model.
    pub felt: f64,
}

/// Something that leaves its place in one: a piece of it, and the one on whose floor it stands.
#[derive(Clone, Debug, PartialEq)]
struct Body {
    piece: usize,
    pieces: Vec<usize>,
    block: Ends,
    on: Option<usize>,
    /// How large it is beside the whole model.
    weight: f64,
    is_off: bool,
}

/// A floor whose walls and roofs fly off once it is up.
#[derive(Clone, Debug, PartialEq)]
struct Bursts {
    stays: usize,
    pieces: Vec<usize>,
    block: Ends,
    wait: f64,
    weight: f64,
    share: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Landings {
    diagonal: f64,
    bodies: Vec<Body>,
    floors: Vec<Bursts>,
}

fn bodies(split: &Split, plan: &Plan, direction: Direction, whole: f64) -> Vec<Body> {
    let (group, is_layers) = (&plan.group, direction == Direction::Layers);
    let mut found = Vec::new();
    for (part, units) in group.units.iter().enumerate().filter(|own| !group.ground[own.0]) {
        let mut below = None;
        for (number, unit) in units.iter().enumerate() {
            // What moves as the floor does, not what comes off its walls.
            let stays = |own: &&usize| !plan.fronts.ways.contains_key(own);
            let Some(&piece) = unit.iter().find(stays).or(unit.first()) else { continue };
            let weight = diagonal(&group.boxes[part][number]) / whole;
            if (!is_layers || below.is_some()) && weight >= LARGE {
                let (pieces, block) = (unit.to_vec(), group.boxes[part][number]);
                found.push(Body { piece, pieces, block, on: below, weight, is_off: false });
            }
            below = is_layers.then_some(piece);
        }
    }
    found.sort_by(|a, b| b.weight.total_cmp(&a.weight));
    found.truncate(MOST);
    debug_assert!(found.iter().all(|own| own.piece < split.boxes.len()));
    found
}

fn floors(plan: &Plan, whole: f64) -> Vec<Bursts> {
    let group = &plan.group;
    let one = |stays: usize| {
        let all = group.units.iter().zip(&group.boxes);
        let mut units = all.flat_map(|(units, boxes)| units.iter().zip(boxes));
        let (pieces, block) = units.find(|own| own.0.contains(&stays))?;
        let wait = plan.piece_waits[stays];
        let (pieces, block) = (pieces.to_vec(), *block);
        Some(Bursts { stays, pieces, block, wait, weight: diagonal(&block) / whole, share: 0.0 })
    };
    plan.fronts.clouds.iter().filter_map(|own| one(own.stays)).collect()
}

impl Landings {
    /// Of the model that goes along the *plan* from where the *motion* has it.
    pub fn new(split: &Split, plan: &Plan, direction: Direction, motion: &Motion) -> Self {
        let whole = around(&split.boxes).map_or(0.0, |own| diagonal(&own));
        if whole <= 0.0 {
            return Self::default();
        }
        let bodies = bodies(split, plan, direction, whole);
        let mut found = Self { diagonal: whole, bodies, floors: floors(plan, whole) };
        for number in 0..found.bodies.len() {
            found.bodies[number].is_off = found.gap(&found.bodies[number], motion) > OFF;
        }
        found.floors.iter_mut().for_each(|own| own.share = motion.front_share(own.wait));
        found
    }

    /// How far it is from what it stands on.
    fn gap(&self, own: &Body, motion: &Motion) -> f64 {
        let under = own.on.map_or([0.0; 3], |piece| motion.offsets[piece]);
        let way = motion.offsets[own.piece];
        let far: Ends = [way[0], way[1], way[2], under[0], under[1], under[2]];
        diagonal(&far) / self.diagonal
    }

    /// What has just happened. While one part is open *alone* the others are not there to land.
    pub fn events(&mut self, motion: &Motion, alone: bool) -> Vec<Event> {
        let mut found = Vec::new();
        for number in 0..self.bodies.len() {
            let (away, was) = (self.gap(&self.bodies[number], motion), self.bodies[number].is_off);
            let is_off = away > if was { TOUCHES } else { OFF };
            self.bodies[number].is_off = is_off;
            if was == is_off || alone {
                continue;
            }
            let own = &self.bodies[number];
            let (happens, felt) =
                if is_off { (Happens::Leaves, 0.0) } else { (Happens::Lands, own.weight) };
            let (pieces, block, on) = (own.pieces.clone(), own.block, own.on);
            found.push(Event { happens, pieces, block, on, felt });
        }
        for own in &mut self.floors {
            let before = std::mem::replace(&mut own.share, motion.front_share(own.wait));
            if before == 0.0 && own.share > 0.0 {
                let (pieces, block) = (own.pieces.clone(), own.block);
                let (happens, on, felt) = (Happens::Bursts, Some(own.stays), KICK * own.weight);
                found.push(Event { happens, pieces, block, on, felt });
            }
        }
        found
    }
}
