//! An earthquake brings the house down storey by storey: shaken_ways.Shaken.
use std::f64::consts::TAU;

use super::comes::{Comes, Falls};
use super::{Core, Leaving};
use crate::falling::{Heap, landing};
use crate::scene::{Mover, PULL, Storey, chance, clamped};
use crate::shape::{Block, Pose, Spin, UNTURNED, Way, about};

const QUAKES: f64 = 0.3; // the second at which the ground begins to shake,
const FAILS: f64 = 2.5; // that at which the lowest storey gives in,
const LATER: f64 = 0.5; // and how much later at the most that of another house
const SWINGS: f64 = 2.25; // how often the house has swung to and fro by then: it leans most
const SWAYS: f64 = 0.05; // how far its top goes,
const LAGS: f64 = 0.9; // by how many radians that is behind its foot at first,
const DEEPER: f64 = 7.0 / 9.0; // and how often it goes towards the camera meanwhile
const CRUSHED: f64 = 0.85; // of its height: so much lower a storey is that has given in
const HOLDS: f64 = 0.16; // seconds the next one holds,
const SHORTER: f64 = 0.6; // and how much less each time
const TILTS: f64 = 0.055; // radians by which what is above leans more with each storey
const TRICKLES: f64 = 0.45; // the share of the pieces that lose dust and small stones before,
const LOOSENS: f64 = 0.5; // but not before it has swung for so much of the time,
const TRICKLE: f64 = 0.04; // as hard as something so light hits,
const DUSTY: f64 = 5.0; // and how dusty that is
const CRACKS: f64 = 0.5; // of its weight: how hard the lowest storey breaks
const STOUT: f64 = 0.3; // what weighs more does not fall over, it is pressed into the ground
const LOOSE: f64 = 0.25; // what is lighter,
const UP_THERE: f64 = 0.45; // higher up, bare and near the edge falls off before,
const FALLS_OFF: [f64; 2] = [0.9, 1.9]; // in these seconds,
const BESIDE: [f64; 2] = [0.1, 0.35]; // so far from the house, of the half of its diagonal,
const THROWN: f64 = 0.15; // thrown up so fast

/// From the second *at* on it drops so *far*, from so far *down*.
struct Drop {
    at: f64,
    down: f64,
    far: f64,
}

pub struct Shaken {
    comes: Comes,
    leaning: Spin,
    drops: Vec<Drop>,
    pub fails: f64,
}

impl Shaken {
    pub fn new(core: Core, mover: &Mover) -> Option<Self> {
        let mut comes = Comes::new(core, mover, 0.0);
        let (scene, house) = (comes.core.scene.clone(), mover.stack);
        comes.core.bursts = false; // the dust would hang in the air over the heap
        let ([x, z], middle) = (scene.across(), house.middle());
        let pivot = [middle[0], scene.ground, middle[2]];
        let leaning = Spin { axis: [z, 0.0, -x], pivot };
        comes.core.turns_about(leaning.axis);
        let fails = FAILS + LATER * chance(mover.storeys.first()?.number, 1.0);
        let mut own = Self { comes, leaning, drops: Vec::new(), fails };
        own.plan(mover)?;
        let (number, core) = (own.comes.core.number, &mut own.comes.core);
        if chance(number, 9.0) < TRICKLES {
            // Dust and small stones come off before.
            let at = QUAKES + (fails - QUAKES) * (LOOSENS + (0.95 - LOOSENS) * chance(number, 8.0));
            core.strikes.insert(0, landing(&core.block, at, TRICKLE, scene.ground, DUSTY));
        }
        Some(own)
    }

    /// When it gives in, how it stands until then and how it falls.
    fn plan(&mut self, mover: &Mover) -> Option<()> {
        let (scene, own) = (self.comes.core.scene.clone(), mover.storey);
        let (block, weight) = (self.comes.core.block, self.comes.core.weight);
        let out = scene.out(&block, self.comes.core.number);
        if own > 0 && weight < LOOSE && self.comes.core.high() > UP_THERE && mover.bare {
            let far = to_the_edge(&mover.stack, &block, out);
            if far < block.low[1] - scene.ground {
                self.falls_off(far, out);
                return Some(());
            }
        }
        let (mut at, mut down, mut hits) = (self.fails, 0.0, 0.0);
        for number in 0..own {
            (hits, down) = self.gives_in(&mover.storeys, number, at, down)?;
            at = hits + HOLDS * SHORTER.powi(number as i32);
        }
        self.comes.core.starts = at;
        let (way, leans) = self.stands(at);
        let turn = about(self.leaning.axis, leans);
        let (when, hard) = if own > 0 { (hits, 1.0) } else { (at, CRACKS) };
        self.comes.core.strikes = vec![self.comes.core.landing(when, hard, way, turn, 1.0)];
        if weight > STOUT && own + 1 < mover.storeys.len() {
            let (ends, down) = self.gives_in(&mover.storeys, own, at, down)?;
            if block.low[1] - down <= scene.ground {
                (self.comes.core.starts, self.comes.core.ends) = (f64::INFINITY, ends);
                return Some(());
            }
            self.drops.pop(); // it would hang over the ground: it falls like the others
        }
        let place = self.comes.spills(way, out);
        self.comes.falls(Falls::new(at, way, turn, place, out));
        Some(())
    }

    /// The storey *number* does, at that second and from so far *down*: (when what is above
    /// hits, how far down it is then).
    fn gives_in(
        &mut self,
        storeys: &[Storey],
        number: usize,
        at: f64,
        down: f64,
    ) -> Option<(f64, f64)> {
        let far = CRUSHED * (storeys.get(number + 1)?.foot - storeys[number].foot);
        self.drops.push(Drop { at, down, far });
        Some((at + (2.0 * far / (PULL * self.comes.core.scene.size)).sqrt(), down + far))
    }

    /// The swaying throws it off, on the unit way *out*; the edge is so *far* away.
    fn falls_off(&mut self, far: f64, out: [f64; 2]) {
        let (scene, number) = (self.comes.core.scene.clone(), self.comes.core.number);
        let middle = self.comes.core.block.middle();
        let starts = FALLS_OFF[0] + (FALLS_OFF[1] - FALLS_OFF[0]) * chance(number, 4.0);
        self.comes.core.starts = starts;
        let beside = self.comes.wide() * (BESIDE[0] + BESIDE[1] * chance(number, 2.0));
        let far = far + beside * scene.room_towards(out[1].atan2(out[0]));
        let (way, _) = self.stands(starts);
        let place = [middle[0] + out[0] * far, middle[2] + out[1] * far];
        let falls = Falls::new(starts, way, UNTURNED, place, out);
        self.comes.falls(falls.thrown(THROWN * scene.size));
    }

    /// How far the house has swung there; when it gives in it stays as it leans.
    fn sways(&self, seconds: f64) -> Way {
        let (core, share) = (&self.comes.core, clamped((seconds - QUAKES) / (self.fails - QUAKES)));
        let far = SWAYS * core.scene.size * core.high().powf(1.3) * share.powf(1.5);
        let beat = TAU * SWINGS * share - LAGS * core.high() * (1.0 - share);
        let (aside, deep) = (far * beat.sin(), 0.35 * far * (DEEPER * beat).sin());
        let [x, z] = core.scene.across();
        [x * aside - z * deep, 0.1 * far * (5.0 * beat).sin(), z * aside + x * deep]
    }

    /// (its way, the radians it leans) while it has not fallen over.
    fn stands(&self, seconds: f64) -> (Way, f64) {
        let (core, mut down, mut leans) = (&self.comes.core, 0.0, 0.0);
        for (number, drop) in self.drops.iter().enumerate() {
            if seconds >= drop.at {
                let fallen = 0.5 * PULL * core.scene.size * (seconds - drop.at).powi(2);
                let share = (fallen / drop.far).min(1.0);
                (down, leans) = (drop.down + drop.far * share, TILTS * (number as f64 + share));
            }
        }
        let [x, y, z] = self.leaning.shift(leans, core.block.middle());
        let [a, b, c] = self.sways(seconds);
        ([x + a, y + b - down, z + c], leans)
    }
}

/// How far it is from *block* to the edge of the *house*, on the unit way *out*.
fn to_the_edge(house: &Block, block: &Block, out: [f64; 2]) -> f64 {
    let middle = block.middle();
    [(0, out[0]), (2, out[1])]
        .into_iter()
        .filter(|(_, way)| way.abs() > 1e-6)
        .map(|(axis, way)| {
            ((if way > 0.0 { house.high } else { house.low })[axis] - middle[axis]) / way
        })
        .fold(f64::INFINITY, f64::min)
}

impl Leaving for Shaken {
    fn core(&self) -> &Core {
        &self.comes.core
    }
    fn core_mut(&mut self) -> &mut Core {
        &mut self.comes.core
    }
    fn before(&self, seconds: f64) -> Pose {
        let (way, leans) = self.stands(seconds);
        Pose::new(way, leans, 0.0)
    }
    fn goes(&self, seconds: f64) -> Pose {
        self.comes.goes(seconds)
    }
    fn fails(&self) -> Option<f64> {
        Some(self.fails)
    }
    fn settles(&mut self, heap: &mut Heap) {
        self.comes.settles(heap);
    }
}
