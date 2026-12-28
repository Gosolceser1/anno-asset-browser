//! What stands in the storm: disassembly_ways.Carried, PushedOver.
use super::comes::{Comes, Falls};
use super::{Core, GONE, Leaving, leaves};
use crate::falling::Heap;
use crate::scene::{Mover, chance, level_axis, shaking, smooth};
use crate::shape::{HOME, Pose, UNTURNED, Way, length, plus};

pub const CARRIES: f64 = 0.27; // what weighs more it only pushes over
const STORM: f64 = 1.5; // how far the storm blows what it can carry,
const STORM_LIFTS: f64 = 0.4; // how high,
const STORM_TURNS: f64 = 8.0; // and by how many radians it turns
const STORM_PUSHES: f64 = 0.36; // and how far that comes which it cannot,
const STORM_THROWS: f64 = 0.12; // thrown up at so many lengths a second
const BENDS: f64 = 0.02; // how far the building bends in its gusts

/// 0 to 1: how hard the storm blows then, in gusts that get stronger.
fn gust(seconds: f64) -> f64 {
    smooth(seconds / 2.5) * (0.65 + 0.35 * (4.2 * seconds).sin())
}

/// How far the building bends there in its gusts, the more the higher.
fn bent(core: &Core, seconds: f64) -> Way {
    let ([x, z], size) = (core.scene.across(), core.scene.size);
    let far = BENDS * size * core.high().powf(1.5) * gust(seconds);
    plus([x * far, 0.0, z * far], shaking(core.number, seconds - core.starts, size))
}

fn before(core: &Core, seconds: f64) -> Pose {
    if seconds > 0.0 { Pose::new(bent(core, seconds), 0.0, 0.0) } else { HOME }
}

/// Light enough: the storm tears it off and carries it away.
pub struct Carried(Core);

impl Carried {
    pub fn new(mut core: Core) -> Self {
        let [x, _, z] = level_axis(core.number);
        let axis = [x, 0.6, z];
        core.turns_about(axis.map(|value| value / length(axis)));
        Self(core)
    }
}

impl Leaving for Carried {
    fn core(&self) -> &Core {
        &self.0
    }
    fn core_mut(&mut self) -> &mut Core {
        &mut self.0
    }
    fn before(&self, seconds: f64) -> Pose {
        before(&self.0, seconds)
    }
    fn goes(&self, seconds: f64) -> Pose {
        let (core, share) = (&self.0, self.0.share(seconds));
        let ([x, z], size, number) = (core.scene.across(), core.scene.size, core.number);
        let away = STORM * size * share * share;
        let aside = 0.3 * away * (chance(number, 2.0) - 0.5);
        let light = 1.0 - core.weight / CARRIES;
        let up =
            STORM_LIFTS * size * share * share * (0.2 + 0.8 * light) * (0.4 + chance(number, 3.0));
        let from = bent(core, core.starts);
        let way = [x * away + z * aside + from[0], up, z * away - x * aside + from[2]];
        let turns = STORM_TURNS * share.powf(1.6) * (0.3 + light) * (0.4 + chance(number, 5.0));
        Pose::new(way, turns, leaves(share, GONE))
    }
}

/// Too heavy for the storm: it is pushed off, crashes down beside the house and lies.
pub struct PushedOver(Comes);

impl PushedOver {
    pub fn new(core: Core, mover: &Mover) -> Self {
        let mut comes = Comes::new(core, mover, 0.0);
        let (core, out) = (&comes.core, comes.core.scene.across());
        let (middle, size, starts) = (core.block.middle(), core.scene.size, core.starts);
        let far =
            STORM_PUSHES * size * (0.7 + 0.5 * chance(core.number, 2.0)) * (1.2 - core.weight);
        let place = [middle[0] + out[0] * far, middle[2] + out[1] * far];
        let falls = Falls::new(starts, bent(core, starts), UNTURNED, place, out);
        comes.falls(falls.thrown(STORM_THROWS * size));
        Self(comes)
    }
}

impl Leaving for PushedOver {
    fn core(&self) -> &Core {
        &self.0.core
    }
    fn core_mut(&mut self) -> &mut Core {
        &mut self.0.core
    }
    fn before(&self, seconds: f64) -> Pose {
        before(&self.0.core, seconds)
    }
    fn goes(&self, seconds: f64) -> Pose {
        self.0.goes(seconds)
    }
    fn settles(&mut self, heap: &mut Heap) {
        self.0.settles(heap);
    }
}
