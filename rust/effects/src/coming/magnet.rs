//! A cloud of pieces hangs around the place and slams home: Magnet, and Unblast, a blast that
//! runs backwards.
use std::f64::consts::TAU;

use super::{Coming, Core, appears};
use crate::scene::{chance, clamped, level_axis, shaking, thrown};
use crate::shape::{Pose, Way, length, minus};

const CLOUD_WIDE: f64 = 0.5; // the radius of the cloud that waits for the magnet,
const CLOUD_HIGH: f64 = 0.75; // and its height, a share of the model's own
const CLOUD_LEANS: f64 = 1.3; // radians its pieces are tipped over at the most
const CLOUD_SWAYS: f64 = 0.02; // how far they drift up and down,
const CLOUD_ROCKS: f64 = 0.22; // how many radians they rock meanwhile,
const CLOUD_BEATS: [f64; 2] = [1.7, 0.9]; // and how fast; how much slower the heaviest
const PULLED: f64 = 3.2; // the power of the time by which the magnet draws
const UNBLAST_OUT: f64 = 0.62; // how far out the lightest hangs before the blast runs backwards,
const UNBLAST_UP: f64 = 0.6; // how high over its place, but the top stays in the picture,
const UNBLAST_LEANS: f64 = 2.2; // by how many radians it is turned,
const UNBLASTS: f64 = 3.4; // and the power of the time by which all come in

pub struct Magnet {
    core: Core,
    /// All at once, from the second 0 on.
    at_once: bool,
    from: Way,
    leans: f64,
}

impl Magnet {
    /// Evenly over the upper half of a ball; one after another gives in.
    pub fn drawn(core: Core) -> Self {
        let (scene, number) = (&core.site.scene, core.number);
        let up = 0.05 + 0.9 * chance(number, 2.0);
        let angle = scene.waiting(number, core.weight);
        let radius =
            CLOUD_WIDE * scene.size * scene.room_towards(angle) * (0.8 + 0.4 * chance(number, 3.0));
        let high = scene.ground + CLOUD_HIGH * scene.height() * up;
        let there = scene.around(radius * (1.0 - up * up).sqrt(), angle, high);
        let from = minus(there, core.block.middle());
        Self::hangs(core, from, CLOUD_LEANS, false)
    }

    /// All hang where a blast threw them, the light ones far out.
    pub fn blown(core: Core) -> Self {
        let (scene, number) = (&core.site.scene, core.number);
        let far = thrown(core.weight) * scene.size;
        let [x, z] = scene.out(&core.block, number);
        let out = UNBLAST_OUT * far * (0.5 + chance(number, 3.0)) * scene.room_towards(z.atan2(x));
        let high = clamped((core.block.high[1] - scene.ground) / scene.height());
        let up = UNBLAST_UP * far * (0.1 + chance(number, 2.0) * (1.0 - high));
        let from = [x * out, up, z * out];
        Self::hangs(core, from, UNBLAST_LEANS, true)
    }

    fn hangs(core: Core, from: Way, leans: f64, at_once: bool) -> Self {
        let axis = level_axis(core.number);
        let mut core = core.turns_about(axis);
        let leans = leans * (1.1 - core.weight) * (2.0 * chance(core.number, 5.0) - 1.0);
        let far = length(from);
        if far != 0.0 {
            core.along = from.map(|value| -value / far);
        }
        Self { core, at_once, from, leans }
    }
}

impl Coming for Magnet {
    fn core(&self) -> &Core {
        &self.core
    }
    fn comes(&self, seconds: f64) -> Pose {
        let (core, size) = (&self.core, self.core.size());
        let left = if self.at_once {
            1.0 - clamped(seconds / core.hits).powf(UNBLASTS)
        } else {
            1.0 - core.share(seconds).powf(PULLED)
        };
        let beats = CLOUD_BEATS[0] - CLOUD_BEATS[1] * core.weight;
        let beat = beats * seconds + TAU * chance(core.number, 3.0);
        let sways = CLOUD_SWAYS * size * beat.sin();
        let ([x, y, z], rocks) = (self.from, CLOUD_ROCKS * (1.1 - core.weight));
        let [a, b, c] = shaking(core.number, seconds - core.starts, 3.0 * size);
        let way = [x * left + a, (y + sways) * left + b, z * left + c];
        Pose::new(way, (self.leans + rocks * beat.cos()) * left, appears(seconds))
    }
}
