//! What a show does to somebody who stands on the ground: app/swept_away.py.
use std::f64::consts::{FRAC_PI_2, TAU};

use crate::scene::{PULL, Scene, smooth};
use crate::shape::{Pose, Spin, UPRIGHT, Way};
use crate::told::Numbers;

const FALLEN: f64 = FRAC_PI_2; // who has fallen lies flat
const SPREADS: f64 = 1.6; // lengths a second: how fast the wave of a blast is
pub const FELT: f64 = 0.75; // so far away nobody is thrown any more
const STUMBLES: f64 = 0.012; // how far somebody stumbles in an earthquake,
const STAGGERS: f64 = 0.3; // and how far that leans them over
const TOPPLES: f64 = 1.5; // when it brings the house down they fall one after another within so many
const TOPPLING: f64 = 0.75; // seconds, each of them in so many,
const CROOKED: f64 = 0.12; // and this much less than flat
const SWEEPS: f64 = 1.4; // how far the storm carries them,
const SWEPT: f64 = 1.7; // in so many seconds,
const SPREAD_OUT: f64 = 1.6; // and one after another within so many
const LIFTS: f64 = 0.45; // how high they float without their weight, the lightest of all,
const HAULS: [f64; 3] = [0.1, 0.3, 0.22]; // and how high gravity lifts them each time
const RAISED: f64 = 0.9; // and so high they are carried off (as ground.rs)
const ROUNDS: f64 = 1.4; // how often they go round
const SLIDES: f64 = 0.6; // so far around the house that is swallowed they slide to it,
const SLIDING: f64 = 1.8; // in so many seconds,
const SINKS: f64 = 0.06; // and sink so deep
const GONE: f64 = 0.8; // of the way: from then on they fade

/// How all of those are moved who stand there.
#[derive(Clone, Copy, Debug)]
pub enum Sweep {
    Nobody,
    /// A wave from *middle* throws them so *far* out and over; they fall and stay lying.
    /// From so many sizes on (*felt*) nobody is thrown any more.
    Throws {
        begins: f64,
        far: f64,
        up: f64,
        middle: [f64; 2],
        felt: f64,
    },
    /// The ground goes from under their feet: they stagger to and fro, more and more, and from the
    /// second on at which the house *falls* they fall too, and stay lying.
    Stumbles {
        begins: f64,
        falls: f64,
        ends: f64,
    },
    /// By the storm, over and over, from the left to the right of the picture.
    Swept(f64),
    /// Round and round, up and out.
    Whirled(f64),
    /// Straight up, turning slowly, one after another.
    Raised(f64),
    /// Round and round, closer and up, into the hole.
    Sucked(f64),
    /// The ground gives in: who stands near slides to the middle and sinks, the nearest first.
    Slides(f64),
    /// They have no weight: each floats up and turns, and falls down again at *crash*.
    Lifted {
        begins: f64,
        crash: f64,
    },
    /// Gravity lifts them each time and slams them down; from the second time on they lie.
    Slammed {
        lifts: [f64; 3],
        rises: f64,
        slams: f64,
        hammers: f64,
    },
}

/// 0 to 1, the same each time for that place.
pub fn by_chance([x, _, z]: Way) -> f64 {
    (x * 12.9898 + z * 78.233).rem_euclid(1.0)
}

/// (how far *feet* are from the *middle*, the unit way (x, z) from there).
fn out(feet: Way, middle: [f64; 2]) -> (f64, f64, f64) {
    let (x, z) = (feet[0] - middle[0], feet[2] - middle[1]);
    let far = x.hypot(z);
    if far > 1e-6 { (far, x / far, z / far) } else { (0.0, 1.0, 0.0) }
}

/// The way of who goes round the *middle*, so much *wider* than before.
fn round(feet: Way, middle: [f64; 2], turned: f64, wider: f64) -> (f64, f64) {
    let (x, z) = (feet[0] - middle[0], feet[2] - middle[1]);
    let (cos, sin) = (wider * turned.cos(), wider * turned.sin());
    (x * cos - z * sin - x, x * sin + z * cos - z)
}

fn faded(share: f64) -> f64 {
    ((share - GONE) / (1.0 - GONE)).max(0.0)
}

impl Sweep {
    pub fn told(numbers: &mut Numbers) -> Option<Self> {
        let kind = numbers.count()?;
        let one = |numbers: &mut Numbers| numbers.some().map(|[begins]| begins);
        Some(match kind {
            0 => Self::Nobody,
            1 => {
                let [begins, far, up, x, z] = numbers.some()?;
                Self::Throws { begins, far, up, middle: [x, z], felt: FELT }
            }
            2 => {
                let [begins, ends] = numbers.some()?;
                Self::Stumbles { begins, falls: f64::INFINITY, ends }
            }
            3 => Self::Swept(one(numbers)?),
            4 => Self::Whirled(one(numbers)?),
            5 => Self::Sucked(one(numbers)?),
            6 => Self::Slides(one(numbers)?),
            7 => {
                let [begins, crash] = numbers.some()?;
                Self::Lifted { begins, crash }
            }
            8 => {
                let (lifts, [rises, slams, hammers]) = (numbers.some()?, numbers.some()?);
                Self::Slammed { lifts, rises, slams, hammers }
            }
            _ => return None,
        })
    }

    /// The second at which it comes to somebody with their *feet* there; None: it never does, or
    /// it is no blast.
    pub fn comes_to(&self, scene: &Scene, feet: Way) -> Option<f64> {
        let Self::Throws { begins, middle, felt, .. } = *self else { return None };
        let far = out(feet, middle).0 / scene.size;
        (far < felt).then_some(begins + far / SPREADS)
    }

    /// Where somebody with their *feet* there is at that second of the show, None when they are
    /// not moved.
    pub fn push(&self, scene: &Scene, seconds: f64, feet: Way) -> Option<Pose> {
        self.push_one(scene, seconds, feet, feet)
    }

    /// The same for somebody who walks: chance goes by the place where they were *first*, or it
    /// would change with each step.
    pub fn push_one(&self, scene: &Scene, seconds: f64, feet: Way, first: Way) -> Option<Pose> {
        let whole = scene.whole.middle();
        let (size, middle, chance) = (scene.size, [whole[0], whole[2]], by_chance(first));
        let about = |x: f64, z: f64| Spin { axis: [x, 0.0, z], pivot: feet };
        let pose = |way: Way, spin: Spin, angle: f64, faded: f64| {
            Some(Pose { way, angle, faded, spin: Some(spin) })
        };
        // One after another is taken for good.
        let taken = |begins: f64| {
            let share = (seconds - begins - SPREAD_OUT * chance) / SWEPT;
            (seconds > begins && share > 0.0).then_some(share.min(1.0))
        };
        match *self {
            Self::Nobody => None,
            Self::Throws { begins, far: throws, up, middle, felt } => {
                let (gone, (far, x, z)) = (seconds - begins, out(feet, middle));
                let (flies, near) = (gone - far / (SPREADS * size), 1.0 - far / (felt * size));
                if gone <= 0.0 || flies <= 0.0 || near <= 0.0 {
                    return None;
                }
                let hard = near.sqrt() * (0.75 + 0.5 * chance);
                let (up, pull) = (up * hard, PULL * size);
                let share = (flies / (2.0 * up / pull)).min(1.0);
                let high = if share < 1.0 { (up - 0.5 * pull * flies) * flies } else { 0.0 };
                let way = throws * hard * near * share;
                let angle = FALLEN * smooth(share * 1.3);
                pose([x * way, high, z * way], about(z, -x), angle, 0.0)
            }
            Self::Stumbles { begins, falls, ends } => {
                let over = ((seconds - falls - TOPPLES * chance) / TOPPLING).clamp(0.0, 1.0);
                let hard = smooth((seconds - begins) / 2.4)
                    * smooth((ends - seconds) / 0.7)
                    * (1.0 - smooth(over));
                if hard == 0.0 && over == 0.0 {
                    return None;
                }
                let (far, beat) = (STUMBLES * size * hard, TAU * 0.9 * (seconds - begins));
                let own = beat * (0.8 + 0.4 * chance) + TAU * chance;
                let (aside, deep) = (own.sin(), (0.7 * own).cos());
                let angle = STAGGERS * hard * (1.3 * own).sin();
                let way = [far * aside, 0.0, far * deep];
                if over == 0.0 {
                    return pose(way, about(deep, -aside), angle, 0.0);
                }
                // Slowly at first, as all that topples; two turns are one about both of their axes.
                let falls = (FALLEN - CROOKED * chance) * over * over;
                let (z, x) = (97.0 * chance * TAU).sin_cos();
                let [x, z] = [falls * x + angle * deep, falls * z - angle * aside];
                let angle = x.hypot(z);
                pose(way, about(x / angle.max(1e-9), z / angle.max(1e-9)), angle, 0.0)
            }
            Self::Swept(begins) => {
                let share = taken(begins)?;
                let [z, x] = [-scene.toward[0], scene.toward[1]];
                let (far, rises) = (SWEEPS * size * share * share, share.powf(1.5));
                let high = 0.25 * size * rises * (0.3 + chance);
                let angle = 9.0 * rises * (0.5 + chance);
                pose([x * far, high, z * far], about(z, -x), angle, faded(share))
            }
            Self::Whirled(begins) => {
                let share = taken(begins)?;
                let turned = TAU * ROUNDS * share * share;
                let (x, z) = round(feet, middle, turned, 1.0 + 0.8 * share * share);
                let high = 0.9 * size * share * share * (0.6 + 0.4 * chance);
                let spin = Spin { axis: UPRIGHT, pivot: feet };
                pose([x, high, z], spin, -2.0 * turned, faded(share))
            }
            Self::Raised(begins) => {
                let share = taken(begins)?;
                let spin = Spin { axis: UPRIGHT, pivot: feet };
                let high = RAISED * size * share.powf(2.6);
                pose([0.0, high, 0.0], spin, 1.5 * share * share * (chance - 0.5), faded(share))
            }
            Self::Sucked(begins) => {
                let share = taken(begins)?;
                let (pulled, turned) = (share.powf(2.4), TAU * ROUNDS * share.powi(3));
                let (x, z) = round(feet, middle, turned, 1.0 - pulled);
                let spin = Spin { axis: UPRIGHT, pivot: feet };
                let high = (whole[1] - feet[1]) * pulled;
                pose([x, high, z], spin, 12.0 * share.powi(3), faded(share))
            }
            Self::Slides(begins) => {
                let (gone, reach, (far, x, z)) =
                    (seconds - begins, SLIDES * size, out(feet, middle));
                let share = smooth((gone - SLIDING * far / reach) / SLIDING);
                if gone <= 0.0 || far >= reach || share == 0.0 {
                    return None;
                }
                let way = -far * 0.8 * share;
                let deep = -SINKS * size * share.powi(3);
                pose([x * way, deep, z * way], about(-z, x), 0.6 * share, faded(share))
            }
            Self::Lifted { begins, crash } => {
                if seconds <= begins {
                    return None;
                }
                let share = smooth((seconds - begins) / (crash - begins));
                let fallen = 0.5 * PULL * size * (seconds - crash).max(0.0).powi(2);
                let most = LIFTS * size * (0.35 + 0.65 * chance);
                let (down, around) = ((fallen / most).min(1.0), TAU * chance);
                // In the air it turns slowly, and it comes down flat.
                let angle = 1.1 * share * (1.0 - down) + FALLEN * down;
                let high = (most * share - fallen).max(0.0);
                pose([0.0, high, 0.0], about(around.cos(), around.sin()), angle, 0.0)
            }
            Self::Slammed { lifts, rises, slams, hammers } => {
                let number = lifts.iter().rposition(|&begins| seconds > begins)?;
                let gone = seconds - lifts[number];
                let rising = smooth(gone / rises);
                let up = if gone < rises {
                    rising
                } else {
                    1.0 - ((gone - rises) / slams).min(1.0).powf(hammers)
                };
                let most = HAULS[number] * size * up;
                let leans = FALLEN * [0.0, rising, 1.0][number];
                if most == 0.0 && leans == 0.0 {
                    return None;
                }
                let around = TAU * chance;
                let way = [0.0, most * (0.6 + 0.4 * chance), 0.0];
                pose(way, about(around.cos(), around.sin()), leans + 0.5 * up, 0.0)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::Block;

    #[test]
    fn a_blast_throws_who_is_near_and_not_who_is_far() {
        let whole = Block { low: [-5.0, 0.0, -5.0], high: [5.0, 10.0, 5.0] };
        let scene = Scene { whole, ground: 0.0, size: 10.0, toward: [0.0, 1.0], throws: vec![] };
        let sweep = Sweep::Throws { begins: 1.0, far: 4.0, up: 4.0, middle: [0.0; 2], felt: FELT };
        assert!(sweep.push(&scene, 0.9, [2.0, 0.0, 0.0]).is_none());
        assert!(sweep.push(&scene, 9.0, [90.0, 0.0, 0.0]).is_none());
        let lies = sweep.push(&scene, 9.0, [2.0, 0.0, 0.0]).unwrap();
        assert!(lies.way[0] > 0.0 && lies.way[1] == 0.0 && lies.angle == FALLEN);
    }

    #[test]
    fn an_earthquake_brings_them_down_with_the_house() {
        let whole = Block { low: [-5.0, 0.0, -5.0], high: [5.0, 10.0, 5.0] };
        let scene = Scene { whole, ground: 0.0, size: 10.0, toward: [0.0, 1.0], throws: vec![] };
        let sweep = Sweep::Stumbles { begins: 0.3, falls: 2.0, ends: 5.0 };
        for feet in [[2.0, 0.0, 0.0], [-3.1, 0.0, 1.7], [0.4, 0.0, -4.2]] {
            let turned = |at: f64| {
                let own = sweep.push(&scene, at, feet);
                own.map_or([0.0; 3], |own| own.spin.unwrap().axis.map(|axis| axis * own.angle))
            };
            let leans = |at: f64| turned(at).iter().map(|own| own * own).sum::<f64>().sqrt();
            assert!(leans(1.9) <= STAGGERS && leans(4.4) > 1.4 && leans(60.0) > 1.4, "{feet:?}");
            for step in 0..600 {
                let [now, next] = [0.0, 0.01].map(|more| turned(f64::from(step) * 0.01 + more));
                let far = (0..3).map(|axis| (next[axis] - now[axis]).powi(2)).sum::<f64>().sqrt();
                assert!(far < 0.08, "{feet:?} jumps at {step}: {far}");
            }
        }
    }
}
