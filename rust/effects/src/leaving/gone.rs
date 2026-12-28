//! What goes and does not come back: disassembly_ways.Lifted, Sucked, Whirled, Swallowed.
use std::f64::consts::{PI, TAU};

use super::{Core, GONE, Leaving, leaves};
use crate::falling::landing;
use crate::scene::{
    APPEARS, DEEP, JERKS, chance, clamped, hill, jerk_ends, jerks, level_axis, smooth,
};
use crate::shape::{Pose, UNTURNED, UPRIGHT, Way, minus};

const SKY: f64 = 1.1; // how high up a piece is lifted
pub const SLACK: f64 = 0.22; // of that time the rope is drawn tight,
const JERK: f64 = 1.5; // and so much further it jumps when it comes loose, then hangs back
const HOLE_TURNS: f64 = 1.6; // how often a piece goes round the black hole
const HOLE: f64 = 0.6; // how hard the hole shuts
const CAUGHT: f64 = 0.9; // of its way: from then on what is about to be in it fades
const SINKING: f64 = 0.15; // radians by which a building tilts while the ground swallows it,
const SINKS_HARD: f64 = 0.6; // and of its weight, how hard each jerk of that stops
const MOMENTS: usize = 200; // of its way, at which is looked whether one still sees it

/// The rope is drawn tight, it comes loose with a jerk, then it goes up into the sky.
pub struct Lifted(Core);

impl Lifted {
    pub fn new(core: Core) -> Self {
        Self(core)
    }
}

impl Leaving for Lifted {
    fn core(&self) -> &Core {
        &self.0
    }
    fn core_mut(&mut self) -> &mut Core {
        &mut self.0
    }
    fn goes(&self, seconds: f64) -> Pose {
        let (share, size) = (self.0.share(seconds), self.0.scene.size);
        let tight = smooth(share / SLACK) + JERK * hill(smooth((share / SLACK - 0.5) / 0.7));
        let going = (share - SLACK).max(0.0) / (1.0 - SLACK);
        let beat = 4.0 * going + TAU * chance(self.0.number, 1.0);
        let up = (0.008 * tight + SKY * going.powf(2.4)) * size;
        Pose::new([0.012 * size * going * beat.sin(), up, 0.0], 0.0, leaves(share, GONE))
    }
}

/// Round and round, faster and closer, into a black hole in the middle, which shuts.
pub struct Sucked(Core);

impl Sucked {
    pub fn new(mut core: Core) -> Self {
        core.turns_about(UPRIGHT);
        let way = minus(core.scene.whole.middle(), core.block.middle());
        core.strikes = vec![core.landing(core.ends, HOLE, way, UNTURNED, 1.0)];
        Self(core)
    }
}

impl Leaving for Sucked {
    fn core(&self) -> &Core {
        &self.0
    }
    fn core_mut(&mut self) -> &mut Core {
        &mut self.0
    }
    fn goes(&self, seconds: f64) -> Pose {
        let (share, scene, middle) = (self.0.share(seconds), &self.0.scene, self.0.block.middle());
        let (radius, angle) = scene.aside(&self.0.block);
        let (pulled, turned) = (share.powf(2.6), TAU * HOLE_TURNS * share.powi(3));
        let out = 0.12 * scene.size * (PI * share).sin(); // flung out before it is caught
        let high = middle[1] + (scene.whole.middle()[1] - middle[1]) * pulled;
        let there = scene.around((radius + out) * (1.0 - pulled), angle + turned, high);
        Pose::new(minus(there, middle), -turned, leaves(share, CAUGHT))
    }
}

/// A whirlwind tears it off and carries it up, round and round.
pub struct Whirled(Core);

impl Whirled {
    pub fn new(mut core: Core) -> Self {
        core.turns_about(UPRIGHT);
        Self(core)
    }
}

impl Leaving for Whirled {
    fn core(&self) -> &Core {
        &self.0
    }
    fn core_mut(&mut self) -> &mut Core {
        &mut self.0
    }
    fn goes(&self, seconds: f64) -> Pose {
        let share = self.0.share(seconds);
        let (way, angle) = self.0.scene.whirled(&self.0.block, share.powf(2.2));
        Pose::new(way, angle, leaves(share, GONE))
    }
}

/// The ground swallows the whole building by jerks, and it tilts.
pub struct Swallowed {
    core: Core,
    depth: f64,
    jerks: f64,
}

impl Swallowed {
    pub fn new(mut core: Core) -> Self {
        core.turns_about(level_axis(core.number));
        let scene = core.scene.clone();
        let high = (core.block.high[1] - scene.ground).max(0.0);
        let jerks = (JERKS * (high / scene.height()).min(1.0)).round_ties_even().max(2.0);
        let hard = SINKS_HARD * core.weight;
        core.strikes = jerk_ends(jerks as usize)
            .map(|share| {
                let at = core.starts + core.lasts * share;
                landing(&core.block, at, hard, scene.ground, 1.0)
            })
            .collect();
        Self { core, depth: high + (DEEP + 0.5 * SINKING) * scene.size, jerks }
    }
}

impl Leaving for Swallowed {
    fn core(&self) -> &Core {
        &self.core
    }
    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }
    fn goes(&self, seconds: f64) -> Pose {
        let sunk = self.sunk(seconds);
        let gone = clamped((seconds - self.core.ends) / APPEARS + 1.0);
        let faded = if seconds >= self.core.ends { gone } else { 0.0 };
        Pose::new([0.0, -self.depth * sunk, 0.0], SINKING * sunk, faded)
    }
    /// The last jerk pulls the last of it under the ground: a wide building leans, and its edge is
    /// a good deal lower than that of its box.
    fn shows(&mut self, points: &[Way]) {
        let Core { block, scene, spin, .. } = &self.core;
        let leans = |angle: f64, own: &Way| spin.map_or(0.0, |spin| spin.shift(angle, *own)[1]);
        let highest = |angle: f64| points.iter().map(move |own| own[1] + leans(angle, own));
        let Some(top) = highest(SINKING).reduce(f64::max) else { return };
        self.depth = top.max(block.high[1]) - scene.ground + DEEP * scene.size;
        // It is over when one sees nothing of it any more, and not when it stops down there.
        let (starts, lasts) = (self.core.starts, self.core.lasts);
        let seen = |at: &f64| {
            let sunk = self.sunk(*at);
            highest(SINKING * sunk).any(|own| own - self.depth * sunk > scene.ground)
        };
        let moments = (0..=MOMENTS).rev().map(|at| starts + lasts * at as f64 / MOMENTS as f64);
        let ends = moments.into_iter().find(seen).unwrap_or(starts) + lasts / MOMENTS as f64;
        self.core.ends = ends.min(starts + lasts);
        self.core.strikes.iter_mut().for_each(|own| own.at = own.at.min(self.core.ends));
    }
    fn sunk(&self, seconds: f64) -> f64 {
        jerks(self.core.share(seconds), self.jerks)
    }
}
