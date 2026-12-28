//! What stands in one tips over like a tree: disassembly_ways.Felled.
use std::f64::consts::FRAC_PI_2;

use super::comes::{Comes, Falls};
use super::{Core, Leaving};
use crate::falling::Heap;
use crate::scene::{Mover, Scene, chance, clamped, smooth};
use crate::shape::{AXES, Pose, Spin, Way, about, hinge};

const LATER: f64 = 0.6; // of its weight: how hard what fell over hits when it breaks up
const FELLED: f64 = 3.1; // how suddenly a building tips over: a slow start, a fast end
const LEANS: f64 = 0.6; // so far over, of a quarter turn, its pieces come off each other
const BREAKS_AT: f64 = 0.35; // of its height: above that it breaks in the middle as it falls,
const WHIPS: f64 = 0.45; // and so much the top stays behind, and is the faster in the end
const SLIPS: f64 = 0.42; // of its height: how far its foot slips back
const TIPS: f64 = 0.7; // of its depth: what is lower does not tip over, it collapses
const BREAKS: f64 = 0.05; // how far its pieces roll on when it breaks up,
const REBOUNDS: f64 = 0.16; // and how fast they are thrown up again: lengths a second

pub struct Felled {
    comes: Comes,
    to: [f64; 2],
    foot: Spin,
    slips: f64,
    lags: f64,
}

/// Whether what *mover* stands in one with is high enough for that.
pub fn tips(mover: &Mover, scene: &Scene) -> bool {
    let ahead = if falls_to(scene.toward)[0] != 0.0 { 0 } else { 2 };
    let house = &mover.stack;
    house.high[1] - scene.ground > TIPS * (house.high[ahead] - house.low[ahead])
}

/// The unit way (x, z) along an axis that goes most to the side and not to the camera.
fn falls_to(toward: [f64; 2]) -> [f64; 2] {
    let across = [-toward[1], toward[0]];
    let (mut best, mut most) = (AXES[0], f64::NEG_INFINITY);
    for way in AXES {
        let aside = (way[0] * across[0] + way[1] * across[1]).abs();
        if way[0] * toward[0] + way[1] * toward[1] <= 1e-9 && aside > most {
            (best, most) = (way, aside);
        }
    }
    best
}

impl Felled {
    pub fn new(core: Core, mover: &Mover) -> Self {
        let comes = Comes::new(core, mover, 0.0);
        let (scene, middle, house) =
            (comes.core.scene.clone(), comes.core.block.middle(), mover.stack);
        let (to, starts) = (falls_to(scene.toward), comes.core.starts);
        let high = (house.high[1] - scene.ground).max(1e-6);
        let foot = hinge(&house, scene.ground, to);
        let mut own = Self { comes, to, foot, slips: SLIPS * high, lags: 0.0 };
        let core = &mut own.comes.core;
        core.lasts *= (high / scene.height()).min(1.0).sqrt(); // as pendulums do
        core.turns_about(foot.axis);
        core.bursts = core.block.low[1] <= scene.ground; // it breaks off its foundation
        let (lasts, weight, number) = (core.lasts, core.weight, core.number);
        let (lies, up) = (own.tipped(1.0), clamped((middle[1] - scene.ground) / high));
        let down = about(foot.axis, FRAC_PI_2);
        let slams = own.comes.core.landing(starts + lasts, 0.4 + 0.6 * up, lies, down, 1.0);
        own.comes.core.strikes = vec![slams];
        own.lags = 1.0 + WHIPS * smooth((up - BREAKS_AT) / (1.0 - BREAKS_AT));
        let mut side = [middle[0] - house.middle()[0], middle[2] - house.middle()[2]];
        side[if to[0] != 0.0 { 0 } else { 1 }] = 0.0;
        let long = side[0].hypot(side[1]);
        side = if long > 0.02 * scene.size { side.map(|value| value / long) } else { [0.0; 2] };
        let on = BREAKS * scene.size * up;
        let rolls = BREAKS * scene.size * (0.3 + chance(number, 2.0));
        let there = [
            middle[0] + lies[0] + to[0] * on + side[0] * rolls,
            middle[2] + lies[2] + to[1] * on + side[1] * rolls,
        ];
        let out = [to[0] + 2.0 * side[0], to[1] + 2.0 * side[1]];
        let up = REBOUNDS * scene.size * up * (1.2 - weight);
        let mut falls = Falls::new(starts + lasts, lies, down, there, out).thrown(up);
        falls.hard = LATER;
        own.comes.falls(falls);
        // It hits the ground with all its speed, and breaks there.
        let loose = (1.0 + LEANS * (FELLED.cosh() - 1.0)).acosh() / FELLED;
        own.comes.core.lets_go = Some(starts + lasts * loose);
        own
    }

    /// How far off its place it is when the building is down by that *share*.
    fn tipped(&self, share: f64) -> Way {
        let [x, y, z] = self.foot.shift(FRAC_PI_2 * share, self.comes.core.block.middle());
        [x - self.to[0] * self.slips * share, y, z - self.to[1] * self.slips * share]
    }
}

impl Leaving for Felled {
    fn core(&self) -> &Core {
        &self.comes.core
    }
    fn core_mut(&mut self) -> &mut Core {
        &mut self.comes.core
    }
    fn goes(&self, seconds: f64) -> Pose {
        let share = self.comes.core.share(seconds);
        if share >= 1.0 {
            return self.comes.goes(seconds);
        }
        let fallen = (((FELLED * share).cosh() - 1.0) / (FELLED.cosh() - 1.0)).powf(self.lags);
        Pose::new(self.tipped(fallen), FRAC_PI_2 * fallen, 0.0)
    }
    fn settles(&mut self, heap: &mut Heap) {
        self.comes.settles(heap);
    }
}
