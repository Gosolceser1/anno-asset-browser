//! What comes down again and lies there: disassembly_ways.Comes, Collapse.
use super::{Core, Leaving};
use crate::falling::{Begins, Fall, Heap, rest};
use crate::scene::{HEAVY, Mover, PULL, body, chance};
use crate::shape::{Block, Pose, STILL, Spin, Turn, UNTURNED, Way, axis_angle, minus, plus};

const PILES: f64 = 0.16; // how high the heap is where a house stood, for what was highest up
const HEAPED: f64 = 1.3; // of the house's own half diagonal: how wide it is
pub const CRUSHED: f64 = 0.35; // of its height: how deep the heaviest is pressed into the ground
pub const ASKEW: f64 = 0.7; // radians at the most by which what fell lies askew
const SPILLS: f64 = 0.2; // how far the outer walls fall outwards in a collapse

/// How it comes down: from the second *at* on, to the point (x, z) *place*; it tips over towards
/// *out*, and hits so *hard*, a share of its weight.
#[derive(Clone, Copy)]
pub struct Falls {
    pub at: f64,
    pub begins: Begins,
    pub place: [f64; 2],
    pub out: [f64; 2],
    pub hard: f64,
}

impl Falls {
    pub fn new(at: f64, way: Way, turn: Turn, place: [f64; 2], out: [f64; 2]) -> Self {
        Self { at, begins: Begins { way, turn, up: 0.0, over: 0.0 }, place, out, hard: 1.0 }
    }

    pub fn thrown(mut self, up: f64) -> Self {
        self.begins.up = up;
        self
    }
}

pub struct Comes {
    pub core: Core,
    /// It without what is under the ground.
    pub shape: Block,
    /// What it stood in one with.
    pub stack: Block,
    pressed: f64,
    falls: Option<(Falls, Fall)>,
    half: f64,
    lies_on: f64,
}

impl Comes {
    pub fn new(mut core: Core, mover: &Mover, pressed: f64) -> Self {
        core.stays = true;
        core.block = body(&mover.block, &mover.reach);
        let (shape, stack) = (core.block.over(core.scene.ground), mover.stack);
        Self { core, shape, stack, pressed, falls: None, half: 0.0, lies_on: 0.0 }
    }

    /// Half the diagonal of the ground the stack stands on.
    pub fn wide(&self) -> f64 {
        0.5 * (self.stack.high[0] - self.stack.low[0]).hypot(self.stack.high[2] - self.stack.low[2])
    }

    /// How high over the ground it lies at that point: what was high up lies on top.
    pub fn heaped(&self, [x, z]: [f64; 2]) -> f64 {
        let (scene, middle) = (&self.core.scene, self.stack.middle());
        let aside = (x - middle[0]).hypot(z - middle[2]) / (HEAPED * self.wide()).max(1e-6);
        let high = PILES * scene.size.min(1.5 * scene.height()) * self.core.high();
        high * (1.0 - aside).max(0.0)
    }

    pub fn falls(&mut self, falls: Falls) {
        self.comes_to_lie(falls, f64::INFINITY);
    }

    fn comes_to_lie(&mut self, falls: Falls, level: f64) {
        let (scene, number) = (self.core.scene.clone(), self.core.number);
        let askew = ASKEW * (2.0 * chance(number, 6.0) - 1.0);
        let (rests, half) = rest(&self.shape, falls.begins.turn, falls.out, askew);
        self.half = half * (1.0 - 2.0 * self.pressed * (self.core.weight / HEAVY).min(1.0));
        self.lies_on = level.min(scene.ground + self.heaped(falls.place));
        let end = self.way_to(falls.place, self.lies_on + self.half, rests);
        let fall = Fall::new(&falls.begins, end, rests, PULL * scene.size);
        self.core.ends = falls.at + fall.ends();
        self.core.lets_go = Some(falls.at);
        self.core.top = Some(falls.at + fall.top());
        let (hits, _) = fall.at(fall.lasts);
        let lands = self.core.landing(falls.at + fall.lasts, falls.hard, hits, rests, 1.0);
        self.core.strikes.push(lands);
        self.falls = Some((falls, fall));
    }

    /// The way off its place of what has the *turn* and its middle *high* over that point.
    pub fn way_to(&self, [x, z]: [f64; 2], high: f64, turn: Turn) -> Way {
        let (axis, angle) = axis_angle(turn);
        let (middle, spin) = (self.shape.middle(), Spin { axis, pivot: self.core.block.middle() });
        minus([x, high, z], plus(middle, spin.shift(angle, middle)))
    }

    /// The point (x, z) on the ground where it lies that is off its place by *way* when what
    /// carries it is gone; *out*: the unit way out. It tips over: not further than its top is high.
    pub fn spills(&self, way: Way, out: [f64; 2]) -> [f64; 2] {
        let core = &self.core;
        let far = SPILLS
            * core.scene.size
            * (1.0 - 0.7 * core.high())
            * (1.0 - core.weight)
            * (0.3 + 0.7 * chance(core.number, 2.0));
        let far = far.min((core.block.high[1] - core.scene.ground).max(0.0));
        let middle = core.block.middle();
        [middle[0] + way[0] + out[0] * far, middle[2] + way[2] + out[1] * far]
    }

    pub fn goes(&self, seconds: f64) -> Pose {
        let Some((falls, fall)) = &self.falls else { return self.core.before(seconds) };
        let (way, turn) = fall.at(seconds - falls.at);
        Pose::turned(way, turn, self.core.block.middle())
    }

    pub fn settles(&mut self, heap: &mut Heap) {
        let (Some((falls, _)), Some(last)) = (self.falls, self.core.strikes.last()) else { return };
        let half = last.half;
        let level = heap.holds(falls.place, half);
        if level < self.lies_on {
            self.core.strikes.pop();
            self.comes_to_lie(falls, level);
        }
        heap.lies(falls.place, half, self.lies_on + 2.0 * self.half);
    }
}

/// What carried it is gone: it drops as a stone does and lies on the heap.
pub struct Collapse(Comes);

impl Collapse {
    pub fn new(core: Core, mover: &Mover) -> Self {
        let mut comes = Comes::new(core, mover, CRUSHED);
        comes.core.bursts = false;
        let out = comes.core.scene.out(&comes.core.block, comes.core.number);
        let (starts, place) = (comes.core.starts, comes.spills(STILL, out));
        comes.falls(Falls::new(starts, STILL, UNTURNED, place, out));
        Self(comes)
    }
}

impl Leaving for Collapse {
    fn core(&self) -> &Core {
        &self.0.core
    }
    fn core_mut(&mut self) -> &mut Core {
        &mut self.0.core
    }
    fn goes(&self, seconds: f64) -> Pose {
        self.0.goes(seconds)
    }
    fn settles(&mut self, heap: &mut Heap) {
        self.0.settles(heap);
    }
}
