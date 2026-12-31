//! The ways a piece can come to its place when a building is assembled: app/assembly_ways.py,
//! app/mechanical_ways.py.
mod blasted;
mod carried;
mod magnet;
mod mechanical;
mod plain;

use std::sync::Arc;

pub use blasted::{Blast, FIRST, blasts};

use crate::falling::{Landing, landing};
use crate::scene::{APPEARS, Scene, by_weight, clamped, fall_time};
use crate::shape::{Block, HOME, Pose, Spin, Way};

const DOWN: Way = [0.0, -1.0, 0.0];
const HIGH: f64 = 0.7; // from how high up a piece falls from the sky
const HOPS: f64 = 0.022; // how high the lightest piece hops once it has hit;
const STIFF: f64 = 0.25; // what weighs more than this does not hop at all
const SEEN_OVER: f64 = 0.45; // sizes over the middle of all of it: there the picture ends,
const SEEN_ABOVE: f64 = 0.1; // or so much over its top, if that is higher
const NOTICED: f64 = 0.1; // of the height of what comes from below: so much one notices,
const NOTICED_FLAT: [f64; 2] = [0.02, 0.6]; // but so many sizes, up to so much of its height
const LOOKS: usize = 250; // at so many moments of its way: when is it over the ground

/// Which one it is; the numbers are those of app/rust_flight.py.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// The ground, where there is nothing else.
    GroundRises,
    FlyIn,
    Drop,
    Rain,
    Grow,
    Wave,
    Whirl,
    Orbit,
    Magnet,
    Rebuild,
    Fold,
    Clockwork,
    Unblast,
    /// Thrown up by one explosion, or by several.
    Blast,
    Blasts,
}

impl Kind {
    pub const ALL: [Self; 15] = [
        Self::GroundRises,
        Self::FlyIn,
        Self::Drop,
        Self::Rain,
        Self::Grow,
        Self::Wave,
        Self::Whirl,
        Self::Orbit,
        Self::Magnet,
        Self::Rebuild,
        Self::Fold,
        Self::Clockwork,
        Self::Unblast,
        Self::Blast,
        Self::Blasts,
    ];

    /// How long something of that *weight* is on its way in a show that says *seconds*.
    pub fn takes(self, seconds: f64, weight: f64) -> f64 {
        match self {
            Self::Drop | Self::Rain => fall_time(HIGH),
            Self::Wave => {
                fall_time(plain::WAVE_HIGH - plain::WAVE_LOW) + fall_time(plain::WAVE_HIGH)
            }
            Self::GroundRises | Self::Unblast | Self::Clockwork => seconds,
            Self::Blast | Self::Blasts => seconds,
            _ => by_weight(seconds, weight),
        }
    }

    /// It is pushed up out of the ground, under which nobody sees it.
    pub fn from_below(self) -> bool {
        matches!(self, Self::Grow | Self::Clockwork)
    }

    /// It falls from the sky, over the edge of the picture.
    pub fn from_above(self) -> bool {
        matches!(self, Self::Drop | Self::Rain)
    }

    /// It comes in several, which close up as it arrives.
    pub fn in_chunks(self) -> bool {
        !matches!(self, Self::GroundRises | Self::Grow | Self::Fold | Self::Clockwork)
    }
}

/// How a game lets things hop and swing, and the storeys of what is assembled: how high the
/// *feet* are, the lowest first, and the *top* of all that goes with them.
pub struct Site {
    pub scene: Scene,
    pub hops: f64,
    pub swings: f64,
    pub feet: Vec<f64>,
    pub top: f64,
}

/// What comes in one; *storey*: which of these it is; *lifts*: the weight of it and all above.
pub struct Comer {
    pub number: f64,
    pub weight: f64,
    pub block: Block,
    pub reach: Block,
    pub storey: usize,
    pub lifts: f64,
}

/// What every way has: see assembly_ways.Way.
pub struct Core {
    pub site: Arc<Site>,
    pub block: Block,
    pub number: f64,
    pub weight: f64,
    pub starts: f64,
    pub lasts: f64,
    pub hits: f64,
    /// The unit way it comes in the end.
    pub along: Way,
    pub spin: Option<Spin>,
    /// 0 to 1: how much of a hop or a rattle something so heavy still does.
    pub light: f64,
    hopping: f64,
}

impl Core {
    fn new(comer: &Comer, site: &Arc<Site>, starts: f64, lasts: f64) -> Self {
        let light = clamped(1.0 - comer.weight / STIFF);
        Self {
            site: site.clone(),
            block: comer.block,
            number: comer.number,
            weight: comer.weight,
            starts,
            lasts,
            hits: starts + lasts,
            along: DOWN,
            spin: None,
            light,
            hopping: 2.0 * fall_time(HOPS * site.hops * light),
        }
    }

    fn turns_about(mut self, axis: Way) -> Self {
        self.spin = Some(Spin { axis, pivot: self.block.middle() });
        self
    }

    fn size(&self) -> f64 {
        self.site.scene.size
    }

    fn share(&self, seconds: f64) -> f64 {
        clamped((seconds - self.starts) / self.lasts)
    }

    fn faded(&self, seconds: f64) -> f64 {
        appears(seconds - self.starts)
    }
}

/// The share that is not drawn so long after it began to be seen.
fn appears(gone: f64) -> f64 {
    1.0 - clamped(gone / APPEARS)
}

pub trait Coming: Send + Sync {
    fn core(&self) -> &Core;

    /// The Pose before it hits.
    fn comes(&self, seconds: f64) -> Pose;

    /// Each time it hits something.
    fn strikes(&self) -> Vec<Landing> {
        let core = self.core();
        vec![landing(&core.block, core.hits, core.weight, core.site.scene.ground, 1.0)]
    }

    /// The second at which it lies still.
    fn ends(&self) -> f64 {
        self.core().hits + self.core().hopping
    }

    /// The second at which the first of it is to be seen, and that at which one notices it: a part
    /// of its height is over the ground; of what falls both are when it comes into the picture.
    /// *reach*: how low and how high it reaches there. *bulk*: only a few tips of it are higher than
    /// that; None: not known, then a part of its height is guessed.
    fn comes_out(&self, [low, high]: [f64; 2], from_below: bool, bulk: Option<f64>) -> [f64; 2] {
        let core = self.core();
        let scene = &core.site.scene;
        let at = |look: usize| core.starts + core.lasts * look as f64 / LOOKS as f64;
        let first = |is_out: &dyn Fn(f64) -> bool| {
            let mut all = (0..LOOKS).map(at);
            all.find(|at| is_out(self.at(*at).way[1])).unwrap_or(core.hits)
        };
        if !from_below {
            let edge = (scene.whole.middle()[1] + SEEN_OVER * scene.size)
                .max(scene.whole.high[1] + SEEN_ABOVE * scene.size);
            return [first(&|up| low + up < edge); 2];
        }
        // Of a field a tenth is a few tips, and after its first jerk it rests.
        let high_up = high - scene.ground;
        let [least, most] = NOTICED_FLAT;
        let more = (NOTICED * high_up).max((least * scene.size).min(most * high_up));
        let bulk = bulk.unwrap_or(high - more);
        [high, bulk].map(|high| first(&|up| high + up > scene.ground))
    }

    /// The Pose at that *share* of the highest hop.
    fn hops(&self, share: f64) -> Pose {
        let site = &self.core().site;
        Pose::new([0.0, HOPS * site.hops * site.scene.size * share, 0.0], 0.0, 0.0)
    }

    /// The Pose so many *seconds* after the show began.
    fn at(&self, seconds: f64) -> Pose {
        let core = self.core();
        let gone = seconds - core.hits;
        if gone < 0.0 {
            return self.comes(seconds);
        }
        if gone >= core.hopping {
            return HOME;
        }
        let share = gone / core.hopping;
        self.hops(core.light * 4.0 * share * (1.0 - share))
    }
}

/// What stays as it is while the others come.
pub fn stays(comer: &Comer, site: &Arc<Site>) -> Box<dyn Coming> {
    Box::new(plain::Stays::new(Core::new(comer, site, 0.0, 0.0)))
}

pub fn make(
    kind: Kind,
    comer: &Comer,
    site: &Arc<Site>,
    starts: f64,
    lasts: f64,
) -> Option<Box<dyn Coming>> {
    let core = Core::new(comer, site, starts, lasts);
    Some(match kind {
        Kind::GroundRises => Box::new(plain::GroundRises(core)),
        Kind::FlyIn => Box::new(carried::FlyIn::new(core)),
        Kind::Drop => Box::new(plain::Drop(core)),
        Kind::Rain => Box::new(plain::Rain::new(core)),
        Kind::Grow => Box::new(plain::Grow::new(core, comer)),
        Kind::Wave => Box::new(plain::Wave::new(core)),
        Kind::Whirl => Box::new(carried::Whirl::new(core)),
        Kind::Orbit => Box::new(carried::Orbit::new(core)),
        Kind::Magnet => Box::new(magnet::Magnet::drawn(core)),
        Kind::Rebuild => Box::new(carried::Rebuild::new(core, comer)),
        Kind::Fold => Box::new(mechanical::Fold::new(core)),
        Kind::Clockwork => Box::new(mechanical::Clockwork::new(core, comer)?),
        Kind::Blast | Kind::Blasts => Box::new(blasted::Thrown::new(core, comer, kind)?),
        Kind::Unblast => Box::new(magnet::Magnet::blown(core)),
    })
}
