//! Without its weight it floats up, then all crash down: disassembly_ways.Floating.
use super::comes::{CRUSHED, Comes, Falls};
use super::{Core, Leaving};
use crate::falling::Heap;
use crate::scene::{Mover, chance, level_axis, smooth};
use crate::shape::{Pose, Way, about};

const FLOATS: f64 = 0.45; // how high the lightest piece floats without its weight,
const FLOATS_OUT: f64 = 0.2; // how far out,
const FLOATS_TURN: f64 = 1.5; // and how many radians it turns
pub const CRASH: f64 = 3.7; // the second at which all have their weight again

pub struct Floating {
    comes: Comes,
    leans: f64,
}

impl Floating {
    pub fn new(core: Core, mover: &Mover) -> Self {
        let mut comes = Comes::new(core, mover, CRUSHED);
        let core = &mut comes.core;
        let (number, axis) = (core.number, level_axis(core.number));
        core.turns_about(axis);
        core.lasts = CRASH - core.starts;
        let leans = FLOATS_TURN * (1.05 - core.weight) * (2.0 * chance(number, 5.0) - 1.0);
        let (middle, out) = (core.block.middle(), core.scene.out(&core.block, number));
        let mut own = Self { comes, leans };
        let way = own.floated(1.0);
        let place = [middle[0] + way[0], middle[2] + way[2]];
        own.comes.falls(Falls::new(CRASH, way, about(axis, leans), place, out));
        own
    }

    fn floated(&self, share: f64) -> Way {
        let core = &self.comes.core;
        let (scene, number, light) = (&core.scene, core.number, 1.1 - core.weight);
        let [x, z] = scene.out(&core.block, number);
        let out = FLOATS_OUT
            * scene.size
            * share
            * light
            * (0.4 + chance(number, 2.0))
            * scene.room_towards(z.atan2(x));
        let up = FLOATS * scene.size * share * light * (0.35 + chance(number, 3.0));
        [x * out, up, z * out]
    }
}

impl Leaving for Floating {
    fn core(&self) -> &Core {
        &self.comes.core
    }
    fn core_mut(&mut self) -> &mut Core {
        &mut self.comes.core
    }
    fn goes(&self, seconds: f64) -> Pose {
        if seconds >= CRASH {
            return self.comes.goes(seconds);
        }
        let share = smooth(self.comes.core.share(seconds));
        Pose::new(self.floated(share), self.leans * share, 0.0)
    }
    fn settles(&mut self, heap: &mut Heap) {
        self.comes.settles(heap);
    }
}
