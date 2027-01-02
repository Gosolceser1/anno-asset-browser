//! The ways a piece can leave its place when a building is taken apart: app/disassembly_ways.py,
//! app/shaken_ways.py.
mod blast;
mod comes;
mod felled;
pub mod floating;
pub mod gone;
mod shaken;
pub mod slammed;
mod storm;

use std::sync::Arc;

use crate::falling::{Heap, Landing};
use crate::scene::{Mover, Scene, clamped, shaking};
use crate::shape::{Block, HOME, Pose, STILL, Spin, Turn, Way, plus};

const HOLDS: f64 = 0.15; // seconds in which a piece breaks loose from the ground, or is on it again
pub(crate) const GONE: f64 = 0.65; // of its flight: from then on what flies away fades

/// Which one it is; the numbers are those of app/rust_flight.py.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Blast,
    Struck,
    Collapse,
    Felled,
    Blown,
    Floating,
    Sucked,
    Whirled,
    Lifted,
    Swallowed,
    Shaken,
    Slammed,
}

impl Kind {
    pub const ALL: [Self; 12] = [
        Self::Blast,
        Self::Struck,
        Self::Collapse,
        Self::Felled,
        Self::Blown,
        Self::Floating,
        Self::Sucked,
        Self::Whirled,
        Self::Lifted,
        Self::Swallowed,
        Self::Shaken,
        Self::Slammed,
    ];
}

/// What every one of them has: see disassembly_ways.Leaving.
pub struct Core {
    pub scene: Arc<Scene>,
    pub block: Block,
    pub number: f64,
    pub weight: f64,
    pub starts: f64,
    pub lasts: f64,
    pub ends: f64,
    pub strikes: Vec<Landing>,
    pub spin: Option<Spin>,
    pub stays: bool,
    pub bursts: bool,
    pub shatters: bool,
    /// From when on it falls freely, and when it is the highest then.
    pub lets_go: Option<f64>,
    pub top: Option<f64>,
}

impl Core {
    fn new(mover: &Mover, scene: &Arc<Scene>, starts: f64, lasts: f64) -> Self {
        Self {
            scene: scene.clone(),
            block: mover.reach,
            number: mover.number,
            weight: mover.weight,
            starts,
            lasts,
            ends: starts + lasts,
            strikes: Vec::new(),
            spin: None,
            stays: false,
            bursts: true,
            shatters: false,
            lets_go: None,
            top: None,
        }
    }

    fn turns_about(&mut self, axis: Way) {
        self.spin = Some(Spin { axis, pivot: self.block.middle() });
    }

    pub fn share(&self, seconds: f64) -> f64 {
        clamped((seconds - self.starts) / self.lasts)
    }

    /// 0 to 1: how high up it was.
    pub fn high(&self) -> f64 {
        clamped((self.block.middle()[1] - self.scene.ground) / self.scene.height())
    }

    /// The Pose while it is still in its place: it shakes before it gives in.
    fn before(&self, seconds: f64) -> Pose {
        let shaken = shaking(self.number, seconds - self.starts, self.scene.size);
        if shaken == STILL { HOME } else { Pose::new(shaken, 0.0, 0.0) }
    }

    /// The Landing on the ground, off its place by *way* and with that *turn*.
    fn landing(&self, at: f64, hard: f64, way: Way, turn: Turn, dusty: f64) -> Landing {
        let [x, _, z] = plus(self.block.middle(), way);
        let [wide, _, deep] = self.block.halves(turn);
        let (hard, place) = (hard * self.weight, [x, self.scene.ground, z]);
        Landing { contact: None, at, hard, place, half: [wide, deep], dusty, way: None }
    }

    /// 0 to 1: how much it goes with the ground, on which it stands or lies.
    pub fn held(&self, seconds: f64) -> f64 {
        if seconds <= self.starts {
            return 1.0;
        }
        let lies = match self.strikes.last() {
            Some(last) if self.stays => clamped((seconds - last.at) / HOLDS + 1.0),
            _ => 0.0,
        };
        (1.0 - clamped((seconds - self.starts) / HOLDS)).max(lies)
    }
}

pub trait Leaving: Send + Sync {
    fn core(&self) -> &Core;
    fn core_mut(&mut self) -> &mut Core;

    /// The Pose once it has left.
    fn goes(&self, seconds: f64) -> Pose;

    fn before(&self, seconds: f64) -> Pose {
        self.core().before(seconds)
    }

    /// The Pose so many *seconds* after the show began.
    fn at(&self, seconds: f64) -> Pose {
        if seconds <= self.core().starts { self.before(seconds) } else { self.goes(seconds) }
    }

    /// When it gives in, of what stands until then in an earthquake.
    fn fails(&self) -> Option<f64> {
        None
    }

    /// It comes to lie on the heap, as high as before or lower, and is part of it.
    fn settles(&mut self, _heap: &mut Heap) {}

    /// These *points* are on its walls: what goes out of sight goes no further than that.
    fn shows(&mut self, _points: &[Way]) {}

    /// The share of it that the ground has swallowed.
    fn sunk(&self, _seconds: f64) -> f64 {
        0.0
    }
}

/// The share of a piece that is not drawn at *share* of its flight out of sight.
fn leaves(share: f64, gone: f64) -> f64 {
    clamped((share - gone) / (1.0 - gone))
}

pub fn make(
    kind: Kind,
    mover: &Mover,
    scene: &Arc<Scene>,
    starts: f64,
    lasts: f64,
) -> Option<Box<dyn Leaving>> {
    let core = Core::new(mover, scene, starts, lasts);
    Some(match kind {
        Kind::Blast => Box::new(blast::Blast::new(core, mover)),
        Kind::Struck => Box::new(blast::Struck::new(core, mover)?),
        Kind::Collapse => Box::new(comes::Collapse::new(core, mover)),
        Kind::Felled if felled::tips(mover, scene) => Box::new(felled::Felled::new(core, mover)),
        Kind::Felled => Box::new(comes::Collapse::new(core, mover)),
        Kind::Blown if mover.weight < storm::CARRIES => Box::new(storm::Carried::new(core)),
        Kind::Blown => Box::new(storm::PushedOver::new(core, mover)),
        Kind::Floating => Box::new(floating::Floating::new(core, mover)),
        Kind::Sucked => Box::new(gone::Sucked::new(core)),
        Kind::Whirled => Box::new(gone::Whirled::new(core)),
        Kind::Lifted => Box::new(gone::Lifted::new(core)),
        Kind::Swallowed => Box::new(gone::Swallowed::new(core)),
        Kind::Shaken => Box::new(shaken::Shaken::new(core, mover)?),
        Kind::Slammed => Box::new(slammed::Slammed::new(core, mover)),
    })
}
