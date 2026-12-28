//! Gravity lets go of the building and slams it down, three times: shaken_ways.Slammed.
use super::comes::{ASKEW, Comes};
use super::{Core, Leaving};
use crate::falling::{Turning, landing, rest};
use crate::scene::{HEAVY, Mover, chance, clamped, level_axis, shaking, smooth};
use crate::shape::{Pose, STILL, Turn, UNTURNED, Way, about, plus, then};

pub const LIFTS: [f64; 3] = [0.5, 2.15, 3.8]; // the seconds at which gravity lets go of all,
pub const RISES: f64 = 0.95; // how long that takes to go up,
pub const SLAMS: f64 = 0.24; // and to come down,
pub const SLAMMED: f64 = 2.4; // with this power of the time
const HIGHS: [f64; 3] = [0.09, 0.32, 0.24]; // how high the lightest goes each time,
const LOWER: f64 = 0.6; // and how much less what is at the top, or it leaves the picture
const OPENS: f64 = 0.09; // how far out it goes at the second time
const CRACKED: [f64; 2] = [0.012, 0.05]; // how far off its place it is after the first, and leans
const LEANS: [f64; 2] = [0.9, 0.5]; // radians it leans in the air at the second and at the third
const WIDER: f64 = 1.3; // how much further out all lie after the third,
const FLATTER: f64 = 0.5; // and how much lower;
const PRESSED: f64 = 0.6; // of its height: how deep in the ground the heaviest is then
const HARD: [f64; 3] = [0.6, 0.9, 1.0]; // of its weight: how hard each slam is,
const RINGS: [f64; 3] = [1.4, 1.8, 2.0]; // and how dusty

/// From one way off its place to another in so many seconds.
struct Move {
    begins: f64,
    lasts: f64,
    start: Way,
    end: Way,
    turning: Turning,
    slams: bool,
}

impl Move {
    /// Up slowly first and last, down like a hammer.
    fn at(&self, seconds: f64) -> (Way, Turn) {
        let share = clamped((seconds - self.begins) / self.lasts);
        let share = if self.slams { share.powf(SLAMMED) } else { smooth(share) };
        let way = std::array::from_fn(|axis| {
            self.start[axis] + (self.end[axis] - self.start[axis]) * share
        });
        (way, self.turning.at(share))
    }
}

/// One of the three: where it goes *up* to and how it *leans* there, where it is slammed *down*
/// and how it *rests*.
struct Slam {
    up: Way,
    leans: Turn,
    down: Way,
    rests: Turn,
}

pub struct Slammed {
    comes: Comes,
    moves: Vec<Move>,
}

impl Slammed {
    pub fn new(core: Core, mover: &Mover) -> Self {
        let mut own = Self { comes: Comes::new(core, mover, 0.0), moves: Vec::new() };
        own.comes.core.starts = LIFTS[0];
        let (scene, number) = (own.comes.core.scene.clone(), own.comes.core.number);
        let (weight, high) = (own.comes.core.weight, own.comes.core.high());
        let (middle, shape) = (own.comes.core.block.middle(), own.comes.shape);
        let [x, z] = scene.out(&own.comes.core.block, number);
        let (light, size) = (1.1 - weight, scene.size);
        let out = size * light * (0.4 + 0.6 * chance(number, 2.0));
        let lean = light * (2.0 * chance(number, 5.0) - 1.0);
        let (first, second) = (level_axis(number), level_axis(number + 1.0));
        let askew = ASKEW * (2.0 * chance(number, 6.0) - 1.0);
        // The higher it is, the further it goes up at first: all the seams open.
        let cracked = Slam {
            up: [0.0, HIGHS[0] * size * light * (0.3 + high), 0.0],
            leans: about(first, CRACKED[1] * lean),
            down: [x * CRACKED[0] * out, 0.0, z * CRACKED[0] * out],
            rests: about(second, CRACKED[1] * lean),
        };
        own.slams(0, UNTURNED, &cracked);
        let leans = about(first, LEANS[0] * lean);
        let (rests, half) = rest(&shape, leans, [x, z], askew);
        let up = HIGHS[1] * size * light * (0.5 + 0.5 * chance(number, 3.0)) * (1.0 - LOWER * high);
        let down = own.lies(own.comes.spills(STILL, [x, z]), half, 1.0, rests);
        let broken = Slam { up: [x * OPENS * out, up, z * OPENS * out], leans, down, rests };
        own.slams(1, cracked.rests, &broken);
        let (was, wide) = (broken.down, mover.stack.middle());
        let leans = then(broken.rests, about(second, LEANS[1] * lean));
        let (rests, half) = rest(&shape, leans, [x, z], 0.5 * askew);
        let further = |at: f64, to: f64| at + (to - at) * WIDER;
        let there = [further(wide[0], middle[0] + was[0]), further(wide[2], middle[2] + was[2])];
        let half = half * (1.0 - 2.0 * PRESSED * (weight / HEAVY).min(1.0));
        let up = HIGHS[2] * size * light * (0.5 + 0.5 * chance(number, 4.0));
        let down = own.lies(there, half, FLATTER, rests);
        own.slams(2, broken.rests, &Slam { up: [was[0], was[1] + up, was[2]], leans, down, rests });
        own.comes.core.ends = own.comes.core.strikes[2].at;
        own
    }

    /// The way off its place of what lies at that point with its middle *half* over what is
    /// under it, in a heap of that *share* of its height.
    fn lies(&self, there: [f64; 2], half: f64, share: f64, rests: Turn) -> Way {
        let high = self.comes.core.scene.ground + half + share * self.comes.heaped(there);
        self.comes.way_to(there, high, rests)
    }

    fn slams(&mut self, number: usize, turn: Turn, slam: &Slam) {
        let (begins, core) = (LIFTS[number], &mut self.comes.core);
        let start = self.moves.last().map_or(STILL, |last| last.end);
        let lasts = SLAMS * (0.85 + 0.3 * chance(core.number, 7.0));
        self.moves.push(Move {
            begins,
            lasts: RISES,
            start,
            end: slam.up,
            turning: Turning::new(turn, slam.leans, 0.0),
            slams: false,
        });
        self.moves.push(Move {
            begins: begins + RISES,
            lasts,
            start: slam.up,
            end: slam.down,
            turning: Turning::new(slam.leans, slam.rests, 0.0),
            slams: true,
        });
        let (at, dusty) = (begins + RISES + lasts, RINGS[number]);
        core.strikes.push(if number == 0 {
            landing(&core.block, at, HARD[0] * core.weight, core.scene.ground, dusty)
        } else {
            core.landing(at, HARD[number], slam.down, slam.rests, dusty)
        });
    }
}

impl Leaving for Slammed {
    fn core(&self) -> &Core {
        &self.comes.core
    }
    fn core_mut(&mut self) -> &mut Core {
        &mut self.comes.core
    }
    fn goes(&self, seconds: f64) -> Pose {
        let core = &self.comes.core;
        let Some(now) = self.moves.iter().rev().find(|one| seconds >= one.begins) else {
            return core.before(seconds);
        };
        let (way, turn) = now.at(seconds);
        let coming = LIFTS.into_iter().find(|&begins| begins > seconds).unwrap_or(seconds);
        let shaken = shaking(core.number, seconds - coming, core.scene.size);
        Pose::turned(plus(way, shaken), turn, core.block.middle())
    }
}
