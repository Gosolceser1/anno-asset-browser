//! Blown up, and shelled: disassembly_ways.Blast, Struck.
use std::f64::consts::TAU;

use super::comes::{Comes, Falls};
use super::{Core, Leaving};
use crate::falling::{Heap, Landing, landing};
use crate::scene::{Mover, PULL, chance, clamped, fall_time, hill, thrown};
use crate::shape::{HOME, Pose, STILL, UNTURNED, Way, length, minus};

const BLAST_OUT: f64 = 0.6; // how far out the lightest piece would be blown,
const BLAST_UP: f64 = 0.95; // and up at how many lengths a second
const SWELLS: f64 = 0.012; // how far the building swells before,
const RIPPLES: f64 = 0.022; // and how far each piece is pushed out by the wave in it:
const RIPPLED: f64 = 0.15; // for so many seconds,
const RIPPLING: f64 = 0.24; // and so much later the furthest one
const BANG: f64 = 0.75; // of its weight: how hard a piece is thrown off
const ROLLS: f64 = 0.12; // what is lighter turns over once more
const STRUCK: f64 = 0.06; // how large the place is where a shell hits a piece,
const ALONG: f64 = 1.4; // and how much more it goes the shell's way than out of the building

pub struct Blast {
    comes: Comes,
    out: [f64; 2],
    waves: f64,
}

impl Blast {
    pub fn new(core: Core, mover: &Mover) -> Self {
        Self::thrown_off(core, mover, true)
    }

    fn thrown_off(core: Core, mover: &Mover, swells: bool) -> Self {
        let mut comes = Comes::new(core, mover, 0.0);
        (comes.core.bursts, comes.core.shatters) = (false, true);
        let (scene, block) = (comes.core.scene.clone(), comes.core.block);
        let (number, weight, starts) = (comes.core.number, comes.core.weight, comes.core.starts);
        let [x, z] = scene.out(&block, number);
        let turn = chance(number, 3.0) - 0.5;
        let mut out = [x * turn.cos() - z * turn.sin(), x * turn.sin() + z * turn.cos()];
        if let Some(struck) = &mover.struck {
            // Half the way that the shell came, half out.
            let [x, z] = [out[0] + ALONG * struck.way[0], out[1] + ALONG * struck.way[2]];
            let long = x.hypot(z);
            let long = if long == 0.0 { 1.0 } else { long };
            out = [x / long, z / long];
        }
        let light = thrown(weight);
        let mut far = BLAST_OUT * light * (0.7 + 0.6 * chance(number, 2.0));
        let mut up = BLAST_UP * light * (0.8 + 0.4 * chance(number, 5.0));
        let mut over = f64::from(u8::from(weight < ROLLS));
        if let Some(shown) = scene.throw(light * light) {
            // As the game itself throws its debris.
            up = light * shown.up;
            let falls = fall_time((block.low[1] - scene.ground).max(0.0) / scene.size);
            let flies = 2.0 * up / PULL + falls;
            (far, over) = (light * shown.out * flies, (shown.spin * flies / TAU).round_ties_even());
        }
        let (aside, _) = scene.aside(&block);
        far = (0.7 * aside + far * scene.size) * scene.room_towards(out[1].atan2(out[0]));
        // The wave comes from the foot of the building.
        let middle = scene.whole.middle();
        let foot = [middle[0], scene.ground, middle[2]];
        let near = length(minus(block.middle(), foot)) / scene.size;
        let waves = RIPPLED + RIPPLING * (1.0 - clamped(near));
        let first = match &mover.struck {
            Some(crate::scene::Strike { hard, place: Some(place), way }) => {
                let wide = 0.5 * STRUCK * scene.size; // it breaks where the shot goes in
                let (half, way) = ([wide, wide], Some(*way));
                Landing {
                    contact: None,
                    at: starts,
                    hard: *hard,
                    place: *place,
                    half,
                    dusty: 1.0,
                    way,
                }
            }
            _ => landing(&block, starts, BANG * weight, scene.ground, 1.0),
        };
        comes.core.strikes = vec![first];
        let way = if swells { swollen(scene.size, out, 1.0) } else { STILL };
        let place = [middle[0] + out[0] * far, middle[2] + out[1] * far];
        let mut falls = Falls::new(starts, way, UNTURNED, place, out).thrown(up * scene.size);
        falls.begins.over = over;
        comes.falls(falls);
        Self { comes, out, waves }
    }
}

fn swollen(size: f64, out: [f64; 2], share: f64) -> Way {
    let far = SWELLS * size * share * share;
    [out[0] * far, 0.5 * far, out[1] * far]
}

impl Leaving for Blast {
    fn core(&self) -> &Core {
        &self.comes.core
    }
    fn core_mut(&mut self) -> &mut Core {
        &mut self.comes.core
    }
    fn goes(&self, seconds: f64) -> Pose {
        self.comes.goes(seconds)
    }
    fn before(&self, seconds: f64) -> Pose {
        let (core, gone) = (&self.comes.core, seconds - self.comes.core.starts);
        let (mut pose, size) = (core.before(seconds), core.scene.size);
        let swells = swollen(size, self.out, clamped(1.0 + gone / 0.35));
        let waves = RIPPLES * size * hill(clamped((gone + self.waves) / RIPPLED));
        for (axis, along) in [self.out[0], 0.3, self.out[1]].into_iter().enumerate() {
            pose.way[axis] = pose.way[axis] + swells[axis] + along * waves;
        }
        pose
    }
    fn settles(&mut self, heap: &mut Heap) {
        self.comes.settles(heap);
    }
}

/// It stands still until a shell meets it or what carries it.
pub struct Struck(Blast);

impl Struck {
    pub fn new(core: Core, mover: &Mover) -> Option<Self> {
        let mut blast = Blast::thrown_off(core, mover, false);
        if mover.struck.as_ref()?.place.is_none() {
            blast.comes.core.strikes.remove(0);
        }
        Some(Self(blast))
    }
}

impl Leaving for Struck {
    fn core(&self) -> &Core {
        self.0.core()
    }
    fn core_mut(&mut self) -> &mut Core {
        self.0.core_mut()
    }
    fn goes(&self, seconds: f64) -> Pose {
        self.0.goes(seconds)
    }
    fn before(&self, _seconds: f64) -> Pose {
        HOME
    }
    fn settles(&mut self, heap: &mut Heap) {
        self.0.settles(heap);
    }
}
