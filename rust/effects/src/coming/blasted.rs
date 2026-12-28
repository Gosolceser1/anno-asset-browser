//! Out of an explosion: the blast throws all pieces up at once, and each one comes down onto its
//! place, what carries the others first. They fly as anything thrown does, so nothing hangs in the
//! air. How many blasts there are, when and where is a look of the viewer; what one sees and which
//! explosion of the game it is: app/src/explosions.rs.
use std::f64::consts::TAU;

use super::{Comer, Coming, Core, Kind, appears};
use crate::falling::{Landing, landing};
use crate::scene::{PULL, Scene, chance, level_axis, smooth};
use crate::shape::{Pose, Way, length};

/// Seconds until the first one, from when on the place is empty.
pub const FIRST: f64 = 0.1;
const NEXT: f64 = 1.25; // seconds from one to the next,
const MANY: usize = 3; // of so many
const LEAST: f64 = 1.0; // seconds that something is in the air at the least
const BESIDE: f64 = 0.5; // so far from the middle they are, in diagonals of the model
const BEHIND: f64 = 0.9; // radians from straight behind it to that of the first and the second
const WIDE: [f64; 2] = [1.0, 0.6]; // how wide one alone is, in diagonals, and one of several
const SPREADS: f64 = 0.35; // of its way: so far from the blast a piece may begin
const SEEN: f64 = 0.12; // seconds until it is out of the flash
const TUMBLES: f64 = 4.5; // radians the lightest turns on its way,
const LESS: f64 = 2.6; // how much less the heavy ones,
const FLAT_FROM: f64 = 0.9; // of the way: from then on it lies as it stands later
const HARD: [f64; 2] = [1.0, 0.6]; // how hard one hits the ground, alone or one of several

/// One explosion: the second of the show, before that is slowed down, where on the ground, and how
/// wide it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blast {
    pub at: f64,
    pub place: Way,
    pub wide: f64,
}

/// Those of a show of that *kind*; empty: it has none.
pub fn blasts(kind: Kind, scene: &Scene) -> Vec<Blast> {
    let [middle, _, deep] = scene.whole.middle();
    match kind {
        Kind::Blast => {
            let place = [middle, scene.ground, deep];
            vec![Blast { at: FIRST, place, wide: WIDE[0] * scene.size }]
        }
        Kind::Blasts => {
            // To the left and the right behind it, and straight behind: none hides the building.
            let behind = (-scene.toward[1]).atan2(-scene.toward[0]);
            let angles = [behind - BEHIND, behind + BEHIND, behind];
            let one = |(number, angle): (usize, f64)| Blast {
                at: FIRST + NEXT * number as f64,
                place: scene.around(BESIDE * scene.size, angle, scene.ground),
                wide: WIDE[1] * scene.size,
            };
            angles.into_iter().take(MANY).enumerate().map(one).collect()
        }
        _ => Vec::new(),
    }
}

pub struct Thrown {
    core: Core,
    from: Way,
    turns: f64,
    /// The blows of the blasts themselves; the first piece has them.
    blows: Vec<Landing>,
}

impl Thrown {
    /// It hits when *core* says; the last blast before that has thrown it. None: there is none.
    pub fn new(core: Core, comer: &Comer, kind: Kind) -> Option<Self> {
        let site = core.site.clone();
        let (scene, number) = (&site.scene, core.number);
        let all = blasts(kind, scene);
        let own = all.iter().rfind(|own| own.at + LEAST <= core.hits).or(all.first())?;
        let mut core = core.turns_about(level_axis(number));
        core.starts = own.at;
        core.lasts = (core.hits - own.at).max(f64::MIN_POSITIVE);
        let (block, middle) = (core.block, core.block.middle());
        let near = SPREADS * chance(number, 3.0);
        let from = [
            (1.0 - near) * (own.place[0] - middle[0]),
            // On the ground, and not in it.
            scene.ground - block.low[1],
            (1.0 - near) * (own.place[2] - middle[2]),
        ];
        let falls = 0.5 * PULL * scene.size * core.lasts;
        let speed = [-from[0] / core.lasts, -from[1] / core.lasts - falls, -from[2] / core.lasts];
        let fast = length(speed);
        if fast > 0.0 {
            core.along = speed.map(|own| own / fast);
        }
        let side = if chance(number, 5.0) < 0.5 { -1.0 } else { 1.0 };
        let turns = side * (TUMBLES * (1.1 - LESS * core.weight)).clamp(0.05, TAU);
        let hard = HARD[usize::from(all.len() > 1)];
        let blow = |own: &Blast| {
            let mut found = landing(&scene.whole, own.at, hard, scene.ground, 1.0);
            found.place = own.place;
            found.half = [0.25 * own.wide; 2];
            found
        };
        let blows = if comer.storey == 0 { all.iter().map(blow).collect() } else { Vec::new() };
        Some(Self { core, from, turns, blows })
    }
}

impl Coming for Thrown {
    fn core(&self) -> &Core {
        &self.core
    }
    fn comes(&self, seconds: f64) -> Pose {
        let core = &self.core;
        let (gone, share) = ((seconds - core.starts).max(0.0), core.share(seconds));
        let high = 0.5 * PULL * core.size() * gone * (core.lasts - gone).max(0.0);
        let [x, y, z] = self.from.map(|own| own * (1.0 - share));
        let turned = self.turns * (1.0 - smooth(share / FLAT_FROM));
        let faded = appears((seconds - core.starts) * crate::scene::APPEARS / SEEN);
        Pose::new([x, y + high, z], turned, faded)
    }
    fn strikes(&self) -> Vec<Landing> {
        let core = &self.core;
        let own = landing(&core.block, core.hits, core.weight, core.site.scene.ground, 1.0);
        self.blows.iter().copied().chain([own]).collect()
    }
}
