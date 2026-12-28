//! The building as a machine: folded up like a card, or screwed out of the ground.
use std::f64::consts::{FRAC_PI_2, PI};

use super::plain::JERKED;
use super::{Comer, Coming, Core};
use crate::falling::{Landing, landing};
use crate::scene::{BEHIND, DEEP, jerk_ends, jerks};
use crate::shape::{AXES, Pose, Spin, UPRIGHT, hinge, minus};

const FOLDS: [f64; 2] = [2.1, 1.3]; // the power of the time by which it folds, more when heavy
const FLAPS: f64 = 0.1; // radians the lightest piece springs back when it is shut
const NOTCHES: f64 = 9.0; // so many for the highest building
const NOTCHED: f64 = PI / 6.0; // it turns by that much with each,
const MOST: f64 = FRAC_PI_2; // and each storey by no more than this

const SCREWED: f64 = 0.5; // how little dust that raises

/// It hangs on a hinge at the outer edge of its foot and is folded up, slowly first.
pub struct Fold {
    core: Core,
    hinge: Spin,
    power: f64,
}

impl Fold {
    pub fn new(core: Core) -> Self {
        let to = outside(&core);
        let hinge = hinge(&core.block, core.block.low[1], to);
        let mut core = core.turns_about(hinge.axis);
        // Where its middle goes as it shuts.
        let arm = minus(core.block.middle(), hinge.pivot);
        let (inwards, down) = (arm[1], (arm[0] * to[0] + arm[2] * to[1]).abs());
        let long = inwards.hypot(down);
        let long = if long == 0.0 { 1.0 } else { long };
        core.along = [-to[0] * inwards / long, -down / long, -to[1] * inwards / long];
        let power = FOLDS[0] + FOLDS[1] * core.weight;
        Self { core, hinge, power }
    }

    fn folded(&self, angle: f64, faded: f64) -> Pose {
        Pose::new(self.hinge.shift(angle, self.core.block.middle()), angle, faded)
    }
}

/// The one of AXES to its side of the model, rather across a wall than along it. What is large
/// lies away from the camera, or it would hide all the others.
fn outside(core: &Core) -> [f64; 2] {
    let (block, scene) = (&core.block, &core.site.scene);
    let ([mut x, mut z], toward) = (scene.out(block, core.number), scene.toward);
    if core.weight > BEHIND && x * toward[0] + z * toward[1] > 0.0 {
        [x, z] = [-toward[0], -toward[1]];
    }
    let wide = [0, 2].map(|axis| (block.high[axis] - block.low[axis]).max(1e-6));
    let (mut best, mut most) = (AXES[0], f64::NEG_INFINITY);
    for way in AXES {
        let near = way[0] * x / wide[0] + way[1] * z / wide[1];
        if near > most {
            (best, most) = (way, near);
        }
    }
    best
}

impl Coming for Fold {
    fn core(&self) -> &Core {
        &self.core
    }
    fn comes(&self, seconds: f64) -> Pose {
        let left = 1.0 - self.core.share(seconds).powf(self.power);
        self.folded(FRAC_PI_2 * left, self.core.faded(seconds))
    }
    fn hops(&self, share: f64) -> Pose {
        self.folded(FLAPS * share, 0.0)
    }
}

/// A screw turns the building up out of the ground, notch by notch, its highest storey first.
pub struct Clockwork {
    core: Core,
    /// How far off its place all of it is, and how far this storey is turned, at each stop.
    stops: Vec<[f64; 2]>,
    /// The first of its own notches and the one after them, and the weight of it and all above.
    own: [usize; 2],
    lifts: f64,
    /// So far down its highest point is in the ground.
    deep: f64,
}

impl Clockwork {
    pub fn new(core: Core, comer: &Comer) -> Option<Self> {
        let (site, own) = (core.site.clone(), comer.storey);
        let (scene, sign) = (&site.scene, if own % 2 == 1 { 1.0 } else { -1.0 });
        let mut at = scene.ground - site.top - DEEP * scene.size;
        let (mut ways, mut turns, mut notches) = (vec![at], Vec::new(), [0; 2]);
        for (number, foot) in site.feet.iter().enumerate().rev() {
            // The foot of the lowest one may be over the ground or in it.
            let last = if number > 0 { scene.ground - foot } else { 0.0 };
            let count = (NOTCHES * (last - at) / scene.height()).round_ties_even().max(1.0);
            let turned = MOST.min(NOTCHED * count) * sign;
            if number == own {
                notches = [turns.len(), turns.len() + count as usize];
            }
            for notch in 0..count as usize {
                let notch = notch as f64;
                ways.push(at + (last - at) * (notch + 1.0) / count);
                turns.push(match number.cmp(&own) {
                    std::cmp::Ordering::Equal => turned * (1.0 - notch / count),
                    std::cmp::Ordering::Greater => turned,
                    std::cmp::Ordering::Less => 0.0,
                });
            }
            at = last;
        }
        turns.push(0.0);
        let mut core = core.turns_about(UPRIGHT);
        core.hopping = 0.0;
        let stops: Vec<_> = ways.into_iter().zip(turns).map(|(way, turn)| [way, turn]).collect();
        let (lifts, deep) = (comer.lifts, scene.ground - comer.reach.high[1]);
        (stops.len() > 1).then_some(Self { core, stops, own: notches, lifts, deep })
    }
}

impl Coming for Clockwork {
    fn core(&self) -> &Core {
        &self.core
    }
    fn comes(&self, seconds: f64) -> Pose {
        let count = self.stops.len() - 1;
        let at = jerks(self.core.share(seconds), count as f64) * count as f64;
        let done = (at as usize).min(count - 1);
        let (from, to, share) = (self.stops[done], self.stops[done + 1], at - done as f64);
        let [way, angle] = std::array::from_fn(|of| from[of] + (to[of] - from[of]) * share);
        // What is still under the ground is nowhere to be seen.
        let is_under = seconds <= self.core.starts || way <= self.deep;
        Pose::new([0.0, way, 0.0], angle, f64::from(u8::from(is_under)))
    }
    fn strikes(&self) -> Vec<Landing> {
        let (core, count) = (&self.core, self.stops.len() - 1);
        let hit = |(stop, share): (usize, f64)| {
            let hard = self.lifts * if stop == count - 1 { 1.0 } else { JERKED };
            let own = landing(&core.block, core.starts + core.lasts * share, hard, 0.0, SCREWED);
            let [x, _, z] = own.place;
            Landing { place: [x, core.site.scene.ground, z], ..own }
        };
        let ends = jerk_ends(count).enumerate();
        ends.skip(self.own[0]).take(self.own[1] - self.own[0]).map(hit).collect()
    }
}
