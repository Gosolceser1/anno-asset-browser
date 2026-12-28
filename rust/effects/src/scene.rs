//! The model that a show is about, and the curves that all ways share: app/assembly_ways.py.
use std::f64::consts::{PI, TAU};

use crate::shape::{Block, STILL, Way};

const GOLDEN: f64 = 0.618034; // spreads the numbers evenly
pub const APPEARS: f64 = 0.4; // seconds until all of a piece is there
pub const PULL: f64 = 0.95; // how fast all things fall: lengths a second, each second
pub const HEAVY: f64 = 0.5; // from this weight on something needs all of the time
const LIGHT: f64 = 0.7; // of the time a heavy one needs: the lightest
const SHAKES: f64 = 0.0015; // how far something shakes that is about to give in,
const SHAKEN: f64 = 0.6; // and for how many seconds before,
const BEATS: f64 = 52.0; // in radians a second: what is heavy does not buzz
const LEAST_HIGH: f64 = 0.35; // what the height of a flat model counts as
pub const DEEP: f64 = 0.02; // so far under the ground is what went into it
pub const JERKS: f64 = 6.0; // so many as that needs for the highest building,
const PUSHES: f64 = 0.6; // and how much of each it moves; then it rests
pub const JERKY: f64 = 1.7; // the power of the time by which it does: a slow start, a hard stop
const WHIRL_WIDE: f64 = 0.55; // how much further out the whirlwind is than the place of a piece,
const WHIRL_HIGH: f64 = 0.4; // how much higher,
const WHIRL_TURNS: f64 = 0.9; // and how often it goes round
const MASS: f64 = 3.0; // how much less far a blast throws the heavy ones
const LEANS_FAR: f64 = 1.6; // what goes with a piece and is so much longer says how that lies
const BEHIND_TO: f64 = 1.2; // radians to either side at most of what waits behind the place
pub const BEHIND: f64 = 0.3; // what weighs more waits there, or it would hide the rest
const NEARER: f64 = 0.45; // how much less far out things are towards the camera

/// How a game throws a piece off: lengths a second *up* and *out*, and radians.
#[derive(Clone, Copy, Debug)]
pub struct Throw {
    pub up: f64,
    pub out: f64,
    pub spin: f64,
}

/// What a shell does to a piece: how *hard*, where it goes in (None: it only loses what carried
/// it), and the unit way it comes.
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    pub hard: f64,
    pub place: Option<Way>,
    pub way: Way,
}

/// One storey of what stands in one: how high its *foot* is, and the number of its largest piece.
#[derive(Clone, Copy, Debug)]
pub struct Storey {
    pub foot: f64,
    pub number: f64,
}

/// What is the same for all pieces: see assembly_ways.Scene.
#[derive(Clone, Debug)]
pub struct Scene {
    pub whole: Block,
    pub ground: f64,
    pub size: f64,
    pub toward: [f64; 2],
    pub throws: Vec<Throw>,
}

/// One piece, or several that move in one, and what it stands in one with.
#[derive(Clone, Debug)]
pub struct Mover {
    pub number: f64,
    pub weight: f64,
    pub block: Block,
    pub reach: Block,
    pub stack: Block,
    pub storeys: Vec<Storey>,
    /// Which of these it is in.
    pub storey: usize,
    /// Nothing stands on it.
    pub bare: bool,
    pub struck: Option<Strike>,
}

impl Scene {
    pub fn height(&self) -> f64 {
        (self.whole.high[1] - self.whole.low[1]).max(LEAST_HIGH * self.size)
    }

    /// (how far the middle of *block* is from the model's upright axis, at what angle).
    pub fn aside(&self, block: &Block) -> (f64, f64) {
        let (own, all) = (block.middle(), self.whole.middle());
        let (x, z) = (own[0] - all[0], own[2] - all[2]);
        (x.hypot(z), z.atan2(x))
    }

    /// The unit way (x, z) out of the middle of the model to *block*, by chance from there.
    pub fn out(&self, block: &Block, number: f64) -> [f64; 2] {
        let (aside, mut angle) = self.aside(block);
        if aside < 0.05 * self.size {
            angle = TAU * chance(number, 2.0);
        }
        [angle.cos(), angle.sin()]
    }

    /// The share of a way out at that *angle* that stays in the picture: the camera is near.
    pub fn room_towards(&self, angle: f64) -> f64 {
        let near = angle.cos() * self.toward[0] + angle.sin() * self.toward[1];
        1.0 - NEARER * 0.5 * (near + (near * near + 0.1).sqrt())
    }

    /// The angle at which the piece *number* waits for its turn.
    pub fn waiting(&self, number: f64, weight: f64) -> f64 {
        let by_chance = chance(number, 1.0);
        if weight <= BEHIND {
            return TAU * by_chance;
        }
        (-self.toward[1]).atan2(-self.toward[0]) + BEHIND_TO * (2.0 * by_chance - 1.0)
    }

    /// The point at *radius* and *angle* about the upright axis.
    pub fn around(&self, radius: f64, angle: f64, height: f64) -> Way {
        let middle = self.whole.middle();
        [middle[0] + radius * angle.cos(), height, middle[2] + radius * angle.sin()]
    }

    /// (the way, the angle) of *block* in a whirlwind: at home for 0 of *left*, as far out as it
    /// gets for 1.
    pub fn whirled(&self, block: &Block, left: f64) -> (Way, f64) {
        let (radius, angle) = self.aside(block);
        let turned = TAU * WHIRL_TURNS * left;
        let out = WHIRL_WIDE * self.size * left * self.room_towards(angle + turned);
        let middle = block.middle();
        let high = middle[1] + WHIRL_HIGH * self.size * left;
        let there = self.around(radius + out, angle + turned, high);
        (crate::shape::minus(there, middle), -turned)
    }

    /// The Throw of what is so *light*, 0 to 1; None where the game shows none.
    pub fn throw(&self, light: f64) -> Option<Throw> {
        let many = self.throws.len();
        let at = (light * many as f64) as usize;
        self.throws.get(at.min(many.checked_sub(1)?)).copied()
    }

    /// The unit way (x, z) from the left to the right of the picture.
    pub fn across(&self) -> [f64; 2] {
        [self.toward[1], -self.toward[0]]
    }
}

/// 0 to 1, the same each time for the piece *number*.
pub fn chance(number: f64, salt: f64) -> f64 {
    ((number + 1.0) * (GOLDEN * salt + 0.137 * salt * salt)) % 1.0
}

pub fn clamped(share: f64) -> f64 {
    share.clamp(0.0, 1.0)
}

pub fn smooth(share: f64) -> f64 {
    let share = clamped(share);
    share * share * (3.0 - 2.0 * share)
}

pub fn level_axis(number: f64) -> Way {
    let angle = TAU * chance(number, 2.0);
    [angle.cos(), 0.0, angle.sin()]
}

/// The seconds something needs to fall so many lengths.
pub fn fall_time(high: f64) -> f64 {
    (2.0 * high / PULL).sqrt()
}

/// How long something that carries pieces needs for one of that *weight*.
pub fn by_weight(seconds: f64, weight: f64) -> f64 {
    seconds * (LIGHT + (1.0 - LIGHT) * (weight / HEAVY).min(1.0))
}

/// The one of the boxes of a piece that says how it lies on the ground: see assembly_ways.body.
pub fn body(block: &Block, reach: &Block) -> Block {
    if reach.diagonal() > LEANS_FAR * block.diagonal() { *reach } else { *block }
}

/// How far a blast throws what is so heavy, 1 for what weighs nothing.
pub fn thrown(weight: f64) -> f64 {
    1.0 / (1.0 + MASS * weight)
}

/// The way something shakes that gives in at 0 of *gone*.
pub fn shaking(number: f64, gone: f64, size: f64) -> Way {
    if !(-SHAKEN < gone && gone < 0.0) {
        return STILL;
    }
    let grown = 1.0 + gone / SHAKEN;
    let far = SHAKES * size * smooth(grown / 0.75) * smooth((1.0 - grown) / 0.25);
    let beat = BEATS * gone + TAU * chance(number, 6.0);
    [far * beat.sin(), 0.5 * far * (1.7 * beat).sin(), far * (1.3 * beat).cos()]
}

/// 0 to 1 for a *share* of the time in which something is moved by so many jerks.
pub fn jerks(share: f64, count: f64) -> f64 {
    let at = clamped(share) * (count - 1.0 + PUSHES);
    let (done, within) = (at.floor(), at % 1.0);
    ((done + (within / PUSHES).min(1.0).powf(JERKY)) / count).min(1.0)
}

/// The shares of that time at which it stops.
pub fn jerk_ends(count: usize) -> impl Iterator<Item = f64> {
    (0..count).map(move |number| (number as f64 + PUSHES) / (count as f64 - 1.0 + PUSHES))
}

/// A hill from 0 at 0 over 1 back to 0 at 1.
pub fn hill(share: f64) -> f64 {
    (PI * share).sin().powi(2)
}
