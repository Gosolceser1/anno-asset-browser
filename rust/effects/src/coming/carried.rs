//! Something strong brings it over its place, a heavy one slowly, and lets it go: FlyIn, Whirl,
//! Orbit, Rebuild.
use std::f64::consts::TAU;

use super::{Comer, Coming, Core, appears};
use crate::falling::rest;
use crate::scene::{HEAVY, PULL, body, chance, clamped, fall_time, shaking, smooth};
use crate::shape::{Pose, STILL, Spin, UNTURNED, UPRIGHT, Way, axis_angle, minus};

const HANGS: f64 = 0.09; // how high over its place what is carried is let go
const FAR: f64 = 0.5; // how far from outside a piece is swung in,
const RISES: f64 = 0.3; // and how much higher than its place it comes from
const ROPE: f64 = 0.35; // how long the rope is that something hangs from,
const BEATS_OF_ROPE: f64 = 2.6; // and how many radians a second it swings
const ORBIT_WIDE: f64 = 0.42; // the radius of the ring the pieces circle in,
const ORBIT_HIGH: f64 = 0.15; // its height over the middle, a share of the model's own height,
const ORBIT_SPEED: f64 = 0.8; // radians a second,
const ORBIT_SWAYS: f64 = 0.04; // and how far it is from being flat
const RUIN_WIDE: [f64; 2] = [0.2, 0.48]; // the nearest and the furthest piece of the ruin
const HAULED: f64 = 0.6; // of its way: until then what has to go up is as high as its place

/// The Pose of what is *brought* there: (its way over its place, its angle) for a share of the
/// way; *faded*: the share that is not drawn; *hung*: on a rope.
fn carried(
    core: &Core,
    seconds: f64,
    faded: f64,
    hung: bool,
    brought: impl Fn(f64) -> (Way, f64),
) -> Pose {
    let (left, size, drops) = (core.hits - seconds, core.size(), fall_time(HANGS));
    if left <= drops {
        let fallen = drops - left;
        let high = (HANGS - 0.5 * PULL * fallen * fallen) * size;
        return Pose::new([0.0, high, 0.0], 0.0, faded);
    }
    let share = clamped((seconds - core.starts) / (core.lasts - drops));
    let ([mut x, y, mut z], angle) = brought(share);
    if hung && core.site.swings != 0.0 {
        let [a, b] = swings(core, share, seconds);
        (x, z) = (x + a, z + b);
    }
    Pose::new([x, y + HANGS * size, z], angle, faded)
}

/// How far (x, z) it is off the line of its rope; it hangs still when it is let go.
fn swings(core: &Core, share: f64, seconds: f64) -> [f64; 2] {
    let far = core.site.swings
        * ROPE
        * core.size()
        * (1.1 - core.weight)
        * smooth(share / 0.3)
        * smooth((1.0 - share) / 0.35);
    let (around, beat) = (TAU * chance(core.number, 8.0), BEATS_OF_ROPE * seconds);
    let swung = far * (beat + TAU * chance(core.number, 9.0)).sin();
    [swung * around.cos(), swung * around.sin()]
}

/// Swung in from outside and above.
pub struct FlyIn {
    core: Core,
    from: Way,
}

impl FlyIn {
    pub fn new(core: Core) -> Self {
        let scene = &core.site.scene;
        let (aside, angle) = scene.aside(&core.block);
        let away = aside > 1e-6 * scene.size;
        let level = if away { FAR * scene.size * scene.room_towards(angle) } else { 0.0 };
        let up = if level != 0.0 { RISES } else { FAR } * scene.size;
        let from = [level * angle.cos(), up, level * angle.sin()];
        Self { core, from }
    }
}

impl Coming for FlyIn {
    fn core(&self) -> &Core {
        &self.core
    }
    fn comes(&self, seconds: f64) -> Pose {
        carried(&self.core, seconds, self.core.faded(seconds), true, |share| {
            let left = 1.0 - smooth(share);
            (self.from.map(|value| value * left), 0.0)
        })
    }
}

/// Round and round the model, closer and lower each time.
pub struct Whirl(Core);

impl Whirl {
    pub fn new(core: Core) -> Self {
        Self(core.turns_about(UPRIGHT))
    }
}

impl Coming for Whirl {
    fn core(&self) -> &Core {
        &self.0
    }
    fn comes(&self, seconds: f64) -> Pose {
        carried(&self.0, seconds, self.0.faded(seconds), false, |share| {
            // The light ones are blown round already, a heavy one the wind has to get going first.
            let heavy = (self.0.weight / HEAVY).min(1.0);
            let blown = heavy + (1.0 - heavy) * 0.5;
            let left = (1.0 - blown) * (1.0 - share).powi(2) + blown * (1.0 - smooth(share));
            self.0.site.scene.whirled(&self.0.block, left)
        })
    }
}

/// All circle in a ring; one after another leaves it and docks.
pub struct Orbit(Core);

impl Orbit {
    pub fn new(core: Core) -> Self {
        Self(core.turns_about(UPRIGHT))
    }

    fn brought(&self, share: f64, seconds: f64) -> (Way, f64) {
        let (core, scene) = (&self.0, &self.0.site.scene);
        let (brings, middle) = (core.lasts - fall_time(HANGS), core.block.middle());
        let (raised, share) = (smooth(share / HAULED), smooth(share));
        let (radius, angle) = scene.aside(&core.block);
        // It goes round until it leaves, then on to its own place the shortest way forward.
        let going = TAU * chance(core.number, 1.0) + ORBIT_SPEED * seconds.min(core.starts);
        let still = (angle - going).rem_euclid(TAU);
        let left = brings.min((seconds - core.starts).max(0.0));
        let now = going + ORBIT_SPEED * left * (1.0 - share) + still * share;
        let sways = (2.0 * now + TAU * chance(core.number, 3.0)).sin();
        let high = scene.whole.middle()[1]
            + ORBIT_HIGH * scene.height()
            + ORBIT_SWAYS * scene.size * sways;
        let rises = middle[1] - high;
        let wide = ORBIT_WIDE * scene.size * scene.room_towards(now);
        let up = high + rises * if rises > 0.0 { raised } else { share };
        let there = scene.around(wide + (radius - wide) * share, now, up);
        (minus(there, middle), if share < 1.0 { angle - now } else { 0.0 })
    }
}

impl Coming for Orbit {
    fn core(&self) -> &Core {
        &self.0
    }
    fn comes(&self, seconds: f64) -> Pose {
        let faded = appears(seconds);
        carried(&self.0, seconds, faded, false, |share| self.brought(share, seconds))
    }
}

/// It lies about in the ruin, on its broad side; it shakes, is hauled up and put back.
pub struct Rebuild {
    core: Core,
    from: Way,
    leans: f64,
}

impl Rebuild {
    pub fn new(mut core: Core, comer: &Comer) -> Self {
        let (scene, number) = (&core.site.scene, core.number);
        let lying = body(&comer.block, &comer.reach).over(scene.ground);
        let angle = scene.waiting(number, core.weight);
        let room = scene.size * scene.room_towards(angle);
        let askew = 2.0 * (chance(number, 5.0) - 0.5);
        let (turn, half) = rest(&lying, UNTURNED, [angle.cos(), angle.sin()], askew);
        let (axis, leans) = axis_angle(turn);
        let [near, far] = RUIN_WIDE;
        let radius = room * (near + (far - near) * chance(number, 2.0));
        let there = scene.around(radius, angle, scene.ground + half);
        let mut from = minus(there, lying.middle());
        from[1] -= HANGS * scene.size;
        core.spin = Some(Spin { axis, pivot: lying.middle() });
        Self { core, from, leans }
    }
}

impl Coming for Rebuild {
    fn core(&self) -> &Core {
        &self.core
    }
    fn comes(&self, seconds: f64) -> Pose {
        let core = &self.core;
        carried(core, seconds, appears(seconds), true, |share| {
            let (level, up) = (1.0 - smooth(share), 1.0 - smooth(share / HAULED));
            let gone = seconds - core.starts;
            let shaken =
                if gone < 0.0 { shaking(core.number, gone, 2.0 * core.size()) } else { STILL };
            let left = [level, up, level];
            let way = std::array::from_fn(|axis| self.from[axis] * left[axis] + shaken[axis]);
            (way, self.leans * level)
        })
    }
}
