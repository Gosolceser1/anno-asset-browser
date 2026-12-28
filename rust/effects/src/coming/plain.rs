//! Up out of the ground or down from the sky: GroundRises, Drop, Rain, Wave, Grow; and what stays.
use super::{Comer, Coming, Core};
use crate::falling::{Landing, landing};
use crate::scene::{DEEP, JERKS, JERKY, PULL, fall_time, jerk_ends, jerks, level_axis, smooth};
use crate::shape::{HOME, Pose};

const SINKS: f64 = 0.06; // from how far below the ground comes up
const TUMBLES: f64 = 2.6; // radians the lightest turns while it falls,
const TUMBLES_LESS: f64 = 2.4; // how much less the heavy ones,
const FLAT_FROM: f64 = 0.85; // of the way: from then on it does not turn any more
pub const WAVE_LOW: f64 = 0.08; // where the wave takes a piece up,
pub const WAVE_HIGH: f64 = 0.2; // and how high
const WAVE_LEANS: f64 = 1.0; // how many radians it tips it over

const SETTLES: f64 = 0.5; // of its weight: how hard the ground stops,
const DUSTY: f64 = 0.2; // and how little dust it raises
pub const JERKED: f64 = 0.45; // of its weight: how hard it stops between two jerks

/// The ground, where it always was: what is built anew is what stands on it.
pub struct Stays(Core);

impl Stays {
    pub fn new(core: Core) -> Self {
        Self(Core { lasts: 0.0, hits: 0.0, hopping: 0.0, ..core })
    }
}

impl Coming for Stays {
    fn core(&self) -> &Core {
        &self.0
    }
    fn comes(&self, _: f64) -> Pose {
        HOME
    }
    fn strikes(&self) -> Vec<Landing> {
        Vec::new()
    }
}

/// Where there is nothing else, the ground comes up from just below its place.
pub struct GroundRises(pub Core);

impl Coming for GroundRises {
    fn core(&self) -> &Core {
        &self.0
    }
    fn comes(&self, seconds: f64) -> Pose {
        let up = -SINKS * self.0.size() * (1.0 - self.0.share(seconds).powf(JERKY));
        Pose::new([0.0, up, 0.0], 0.0, self.0.faded(seconds))
    }
    fn strikes(&self) -> Vec<Landing> {
        let core = &self.0;
        let hard = SETTLES * core.weight;
        vec![landing(&core.block, core.hits, hard, core.site.scene.ground, DUSTY)]
    }
}

/// How high up it still is that falls from the sky.
fn falls(core: &Core, seconds: f64) -> f64 {
    let gone = (seconds - core.starts).max(0.0);
    0.5 * PULL * core.size() * (core.lasts * core.lasts - gone * gone)
}

/// Straight down from the sky.
pub struct Drop(pub Core);

impl Coming for Drop {
    fn core(&self) -> &Core {
        &self.0
    }
    fn comes(&self, seconds: f64) -> Pose {
        Pose::new([0.0, falls(&self.0, seconds), 0.0], 0.0, self.0.faded(seconds))
    }
}

/// Down from the sky, turning over and over, the heavy ones less; it lands flat.
pub struct Rain(Core);

impl Rain {
    pub fn new(core: Core) -> Self {
        let axis = level_axis(core.number);
        Self(core.turns_about(axis))
    }
}

impl Coming for Rain {
    fn core(&self) -> &Core {
        &self.0
    }
    fn comes(&self, seconds: f64) -> Pose {
        let tumbles = TUMBLES * (1.1 - TUMBLES_LESS * self.0.weight).max(0.05);
        let left = 1.0 - smooth(self.0.share(seconds) / FLAT_FROM);
        Pose::new([0.0, falls(&self.0, seconds), 0.0], tumbles * left, self.0.faded(seconds))
    }
}

/// A wave that runs through the model takes it up, tips it over and lets it crash down.
pub struct Wave {
    core: Core,
    up: f64,
}

impl Wave {
    pub fn new(core: Core) -> Self {
        let sizes = core.site.scene.whole;
        let along = sizes.high[0] - sizes.low[0] >= sizes.high[2] - sizes.low[2];
        let axis = if along { [0.0, 0.0, 1.0] } else { [-1.0, 0.0, 0.0] };
        Self { core: core.turns_about(axis), up: fall_time(WAVE_HIGH - WAVE_LOW) }
    }
}

impl Coming for Wave {
    fn core(&self) -> &Core {
        &self.core
    }
    fn comes(&self, seconds: f64) -> Pose {
        let core = &self.core;
        let gone = (seconds - core.starts).max(0.0) - self.up;
        // The wave takes hold of it slowly, and it falls from its crest.
        let below = if gone < 0.0 {
            (WAVE_HIGH - WAVE_LOW) * smooth(-gone / self.up)
        } else {
            0.5 * PULL * gone * gone
        };
        let high = (WAVE_HIGH - below) * core.size();
        let leans = WAVE_LEANS * (1.1 - core.weight) * (1.0 - core.share(seconds));
        Pose::new([0.0, high, 0.0], leans, core.faded(seconds))
    }
}

/// The whole building is pushed up out of the ground by jerks.
pub struct Grow {
    core: Core,
    /// From its highest point down to the ground, and how deep all of it is in that at first.
    high: f64,
    depth: f64,
    jerks: f64,
}

impl Grow {
    pub fn new(core: Core, comer: &Comer) -> Self {
        let scene = &core.site.scene;
        let high = (comer.reach.high[1] - scene.ground).max(0.0);
        let depth = high + DEEP * scene.size;
        let jerks = (JERKS * (high / scene.height()).min(1.0)).round_ties_even().max(2.0);
        Self { core, high, depth, jerks }
    }
}

impl Coming for Grow {
    fn core(&self) -> &Core {
        &self.core
    }
    fn comes(&self, seconds: f64) -> Pose {
        let left = 1.0 - jerks(self.core.share(seconds), self.jerks);
        let down = self.depth * left;
        // What is still under the ground is nowhere to be seen.
        Pose::new([0.0, -down, 0.0], 0.0, f64::from(u8::from(down >= self.high)))
    }
    fn strikes(&self) -> Vec<Landing> {
        let core = &self.core;
        let hits = jerk_ends(self.jerks as usize).map(|share| {
            let hard = core.weight * if share < 1.0 { JERKED } else { 1.0 };
            let at = core.starts + core.lasts * share;
            landing(&core.block, at, hard, core.site.scene.ground, 1.0)
        });
        hits.collect()
    }
    fn ends(&self) -> f64 {
        self.core.hits
    }
}
