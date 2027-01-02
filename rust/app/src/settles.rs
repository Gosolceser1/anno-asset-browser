//! The dust of a model that the user opens and closes: where a floor breaks loose, where it
//! lands again, and where one bursts in the air (`_blow`, `_pop` and `_rolls` of
//! app/floor_dust.py). It stays in the air when the model is closed.
use anno_crowd::opening::landings::{Event, Happens};
use anno_effects::dust::{Body, Dust, Falls, Floor, Moment, Scenery, around};
use anno_effects::shape::{Block, Pose, Way};

use crate::colors::Color;
use crate::debris::Throw;
use crate::dusty::{Air, Made, Seen, Stuff, seen};
use crate::pieces::Pieces;

const LONGEST_STEP: f64 = 0.1; // seconds: after a slow picture the dust does not jump
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

pub struct Settles {
    dust: Dust,
    scenery: Scenery,
    /// The tint of the dust of each body.
    tints: Vec<Color>,
    last: Option<f64>,
    /// What a floor that landed since the last picture throws off.
    pub throws: Vec<Throw>,
    chance: u64,
}

impl Settles {
    pub fn new(pieces: &Pieces, stuff: &Stuff) -> Option<Self> {
        let whole = around(&pieces.blocks)?;
        let scenery = Scenery {
            blocks: pieces.blocks.clone(),
            whole,
            ground: whole.low[1],
            bodies: Vec::new(),
            breaks: Vec::new(),
            strongest: 1.0,
            apart: false,
            likes: stuff.likes(),
        };
        Some(Self {
            dust: Dust::default(),
            scenery,
            tints: Vec::new(),
            last: None,
            throws: Vec::new(),
            chance: SEED,
        })
    }

    /// Go on to the second *now*, in which these floors break loose, land or burst and the pieces
    /// have those *poses*. The clouds then.
    pub fn step(
        &mut self,
        (stuff, made): (&Stuff, &Made),
        events: &[Event],
        poses: &[Pose],
        (now, air): (f64, Air),
    ) -> Vec<Seen> {
        let seconds = (now - self.last.replace(now).unwrap_or(now)).clamp(0.0, LONGEST_STEP);
        if self.dust.puffs.is_empty() {
            self.scenery.bodies.clear();
            self.tints.clear();
        }
        let floors: Vec<Floor> =
            events.iter().map(|own| self.floor((stuff, made), own, poses)).collect();
        let lands = floors.iter().filter(|own| own.falls == Falls::Shut);
        let throw = |own: &Floor| {
            let Body { pieces, block } = &self.scenery.bodies[own.body];
            let (pieces, block, under) = (pieces.clone(), *block, own.under);
            Throw { pieces, block, under, contact: None, share: 1.0, stays: false, ahead: None }
        };
        self.throws = lands.map(throw).collect();
        let ways: Vec<Way> = poses.iter().map(|own| own.way).collect();
        let faded: Vec<f64> = poses.iter().map(|own| own.faded).collect();
        let at = Moment { ways: &ways, faded: &faded, hits: &[], home: 0.0 };
        let own = &mut self.chance;
        let mut chance = || {
            *own ^= *own << 13;
            *own ^= *own >> 7;
            *own ^= *own << 17;
            (*own >> 11) as f64 / (1_u64 << 53) as f64
        };
        self.dust.opens(&self.scenery, &at, &floors, seconds, &mut chance);
        seen(&mut self.dust, &self.scenery, (&self.tints, None), stuff, poses, air)
    }

    /// Whether some of it is in the air.
    pub fn is_seen(&self) -> bool {
        !self.dust.puffs.is_empty()
    }

    fn floor(&mut self, (stuff, made): (&Stuff, &Made), own: &Event, poses: &[Pose]) -> Floor {
        let bodies = &mut self.scenery.bodies;
        let body =
            bodies.iter().position(|known| known.pieces == own.pieces).unwrap_or_else(|| {
                let [a, b, c, d, e, f] = own.block;
                let block = Block { low: [a, b, c], high: [d, e, f] };
                bodies.push(Body { pieces: own.pieces.clone(), block });
                self.tints.extend(stuff.tints_of(made, &own.pieces));
                bodies.len() - 1
            });
        let under = own.on.and_then(|piece| poses.get(piece)).map_or([0.0; 3], |own| own.way);
        let falls = match own.happens {
            Happens::Leaves => Falls::Leaves,
            Happens::Lands => Falls::Shut,
            Happens::Bursts => Falls::Bursts,
        };
        Floor { body, falls, under }
    }
}
