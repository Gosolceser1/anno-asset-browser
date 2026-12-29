//! The cloth of a model: flags, sails, awnings and ropes. `woven` makes the fine meshes that the
//! games step near the camera, `swings` steps them beside the pictures, and here is what the
//! pieces of a show do to them (app/viewer_cloth.py, app/cloth_rides.py).
use anno_cloth::moving::Felt;
use anno_cloth::solver::Carry;
use anno_cloth::strips::Look;
use anno_crowd::cutting::split::Split;
use anno_effects::air::Air;
use anno_effects::chunks::turned;
use anno_effects::shape::{minus, plus};
use anno_files::hurt::Hurt;
use anno_render::matrix::{Matrix, back};
use anno_render::renderer::Renderer;

use crate::carried::{Carried, Moved};

mod swings;
pub mod woven;

use swings::{Drawn, Swings, on_bone, seen};
pub use woven::Woven;

/// The viewer's: pictures do not come evenly, so the speed of a piece is a mean of so many
/// seconds; and what is thrown faster than so many metres a second trails no further.
const SMOOTH: f64 = 0.06;
const MOST: f64 = 18.0;
/// Metres a second: a torn cloth that goes no faster along any axis has landed.
const SLOW: f64 = 0.3;
/// Slower than that share of its pace no time runs, but when it stands still.
const LEAST: f64 = 1e-3;
const AXES: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// The blasts of a show, and the second that it is in.
pub struct Blasts<'a>(pub &'a Air, pub f64);

pub struct Cloths {
    drawn: Vec<Drawn>,
    swings: Swings,
    /// Where each that is on a bone stands in the game now.
    stands: Vec<Option<Carry>>,
    /// Where each is at home, in the view, and how it moves with its piece.
    homes: Vec<[f64; 3]>,
    carried: Option<Carried>,
    away: Vec<([f64; 3], [f64; 4])>,
    /// The same for the shapes that they hang on, which stand on pieces of their own: which cloth and
    /// which of its shapes, where that is at home, and how it moves.
    shapes: Vec<(usize, usize, [f64; 3])>,
    held: Option<Carried>,
    off: Vec<([f64; 3], [f64; 4])>,
    rides: Vec<Ride>,
    /// -1: the view sees the game from the other side.
    side: f64,
    clock: Option<f64>,
    /// The camera that the ropes face.
    look: Option<Look>,
    /// `Woven::camera`, and where it stands in the game with how much its angle brings things nearer.
    camera: Option<[f64; 2]>,
    seen: Option<([f64; 3], f64)>,
    /// How much of its hit points the object lost, 0 to 1: that makes cloth dark and full of holes, and tears it off.
    pub wear: f64,
    /// How fast time runs, 1 for as always.
    pub pace: f64,
    hurt: Option<Hurt>,
}

#[derive(Clone, Copy, Default)]
struct Ride {
    was: Option<[f64; 3]>,
    speed: [f64; 3],
}

/// A cloth and a shape, at *homes* once and at *places* now: how the shape is carried off as seen
/// from the cloth, a 4x4 in columns; None: it is where it was.
fn beside(homes: [[f64; 3]; 2], places: [([f64; 3], [f64; 4]); 2]) -> Option<Matrix> {
    let [(own, [x, y, z, w]), (shape, turn)] = places;
    let back = [-x, -y, -z, w];
    let goes = |point: [f64; 3]| {
        let there = plus(turned(minus(point, homes[1]), turn), shape);
        plus(turned(minus(there, own), back), homes[0])
    };
    let rest = goes([0.0; 3]);
    let axis = |at: usize| {
        let mut one = [0.0; 3];
        one[at] = 1.0;
        minus(goes(one), rest)
    };
    let all = [(axis(0), 0.0), (axis(1), 0.0), (axis(2), 0.0), (rest, 1.0)];
    let own: Matrix = std::array::from_fn(|at| {
        let (way, last) = all[at / 4];
        way.get(at % 4).copied().unwrap_or(last)
    });
    let is_so = |at: usize| own[at] - if at % 5 == 0 { 1.0 } else { 0.0 };
    (0..16).any(|at| is_so(at).abs() > 1e-9).then_some(own)
}

/// What was drawn into the corners of a model: how many numbers one has, and all of them.
pub struct Laid<'a> {
    pub each: usize,
    pub numbers: &'a [f32],
    /// How many of its first bones hold what stands still.
    pub still: usize,
    /// The corners that are there once more, on another piece: from, new.
    pub again: &'a [(u32, u32)],
}

impl Cloths {
    /// None: nothing of it moves.
    pub fn new(woven: Woven, laid: &Laid, side: f64) -> Option<Self> {
        let (camera, hurt) = (woven.camera, woven.hurt);
        let (drawn, stepped) = swings::laid(woven, laid, side)?;
        let homes = drawn.iter().map(|own| own.home).collect();
        let each = |(cloth, own): (usize, &Drawn)| {
            let all = own.shapes.clone().into_iter().enumerate();
            all.filter_map(move |(shape, at)| Some((cloth, shape, at?)))
        };
        let shapes = drawn.iter().enumerate().flat_map(each).collect();
        let rides = vec![Ride::default(); drawn.len()];
        let (away, carried, clock, look) = Default::default();
        Some(Self {
            swings: Swings::new(stepped),
            stands: vec![None; drawn.len()],
            drawn,
            homes,
            carried,
            away,
            shapes,
            held: None,
            off: Vec::new(),
            rides,
            side,
            clock,
            look,
            camera,
            seen: None,
            wear: 0.0,
            pace: 1.0,
            hurt,
        })
    }

    /// The pieces are elsewhere.
    pub fn goes(&mut self, split: &Split, moved: &Moved) {
        let homes = self.homes.iter().map(|&own| (own, false));
        let carried = self.carried.get_or_insert_with(|| Carried::new(split, homes));
        self.away.clear();
        self.away.extend(carried.now(moved).map(|own| (own.place, own.turn)));
        let shapes = self.shapes.iter().map(|own| (own.2, false));
        let held = self.held.get_or_insert_with(|| Carried::new(split, shapes));
        self.off.clear();
        self.off.extend(held.now(moved).map(|own| (own.place, own.turn)));
    }

    /// How each cloth has its shapes carried off (`beside`).
    fn carries(&self) -> Vec<Vec<Option<Matrix>>> {
        if self.away.len() < self.homes.len() || self.off.is_empty() {
            return Vec::new();
        }
        let mut found: Vec<_> = self.drawn.iter().map(|own| vec![None; own.shapes.len()]).collect();
        for (&(cloth, shape, home), &there) in self.shapes.iter().zip(&self.off) {
            found[cloth][shape] = beside([self.homes[cloth], home], [self.away[cloth], there]);
        }
        found
    }

    /// All pieces are at their places.
    pub fn home(&mut self) {
        self.away.clear();
        self.off.clear();
    }

    /// What the shader of its game makes of the wear, 0 to 1: always 0 where that was NOT FOUND.
    pub fn looks_torn(&self) -> f64 {
        self.hurt.map_or(0.0, |own| own.seen(self.wear))
    }

    /// Go on to that second in that *wind* (x and z of the game, as long as it is strong), and
    /// bring the card what is ready. A picture never waits for a step: it shows the last one.
    pub fn step(&mut self, card: &mut Renderer, now: f64, wind: [f64; 2], air: Option<Blasts>) {
        let is_first = self.clock.is_none() && self.swings.is_folded;
        let gone = self.clock.replace(now).map_or(0.0, |own| now - own);
        if gone > 0.0 || is_first {
            let felt = self.feels(gone, air);
            let damage = self.hurt.map_or(0, |own| own.byte(self.wear));
            let feels = (self.stands.clone(), felt);
            let gone = [gone, gone / self.pace.clamp(LEAST, 1.0)];
            self.swings.go(gone, wind, self.seen, feels, self.carries(), damage);
        }
        if self.swings.fetch(&mut self.drawn) {
            let last = self.drawn.len().saturating_sub(1);
            for (at, own) in self.drawn.iter_mut().enumerate() {
                own.faces(self.look.as_ref());
                own.brings(card, false, at == last); // one new shadow for all of them
            }
        }
    }

    /// The *bones* are so now, in the view: the cloths on them stand elsewhere, and their ropes see the camera from
    /// there. Who is not seen has none.
    pub fn stand(&mut self, bones: &[[f32; 16]]) {
        for (own, stands) in self.drawn.iter_mut().zip(&mut self.stands) {
            let bone = own.bone.and_then(|at| bones.get(at));
            let Some(now) = bone.and_then(|bone| on_bone(bone, self.side)) else { continue };
            if own.has_ropes() && *stands != Some(now) {
                own.back = back(&seen(&now, self.side)).unwrap_or(own.back);
                own.turned = true;
            }
            *stands = Some(now);
        }
    }

    /// The camera stands there in the game, with that angle from top to bottom: from far away a cloth is stepped
    /// with fewer particles.
    pub fn seen_from(&mut self, place: [f64; 3], angle: f64) {
        self.seen = self.camera.map(|own| (place, crate::unit_scale::scale(own, angle)));
    }

    /// The camera is there now: ropes turn to it.
    pub fn looked_at(&mut self, card: &mut Renderer, look: Look) {
        let is_other = self.look.replace(look) != Some(look);
        for own in self.drawn.iter_mut().filter(|own| own.has_ropes()) {
            if std::mem::take(&mut own.turned) || is_other {
                own.faces(Some(&look));
                own.brings(card, true, false);
            }
        }
    }

    /// What each feels on its piece, *seconds* after the last time.
    fn feels(&mut self, seconds: f64, air: Option<Blasts>) -> Vec<Option<Felt>> {
        let share = 1.0 - (-seconds / SMOOTH).exp();
        let (side, wear) = (self.side, self.wear);
        let waves = air.map(|Blasts(air, now)| (air, air.waves(now)));
        let rides = self.rides.iter_mut().zip(&self.homes).enumerate();
        let each = rides.map(|(number, (ride, home))| {
            let Some(&(place, turn)) = self.away.get(number) else {
                *ride = Ride::default();
                return None;
            };
            let was = ride.was.replace(place).unwrap_or(*home);
            let speed: [f64; 3] = std::array::from_fn(|axis| (place[axis] - was[axis]) / seconds);
            let fast = speed.iter().map(|own| own * own).sum::<f64>().sqrt();
            let less = if fast > MOST { MOST / fast } else { 1.0 };
            for (own, new) in ride.speed.iter_mut().zip(speed) {
                *own += (new * less - *own) * share;
            }
            let [x, z] = waves
                .as_ref()
                .map_or([0.0; 2], |(air, waves)| air.push(waves, [place[0], place[2]]));
            let is_still = ride.speed.iter().all(|own| own.abs() < 1e-3);
            if turn == [0.0, 0.0, 0.0, 1.0] && x == 0.0 && z == 0.0 && is_still {
                return None;
            }
            let back = [-turn[0], -turn[1], -turn[2], turn[3]];
            let own = |way: [f64; 3]| {
                let [x, y, z] = turned(way, back);
                [side * x, y, z]
            };
            let lies =
                wear > 0.0 && ride.speed.iter().all(|own| own.abs() < SLOW) && place[1] < home[1];
            // The first axis of the game is that of the view, or the other way round.
            let axes = AXES.map(|[x, y, z]| own([side * x, y, z]));
            Some(Felt { push: own([x, 0.0, z]), speed: own(ride.speed), axes, lies })
        });
        each.collect()
    }
}

#[cfg(test)]
mod tests {
    use anno_render::matrix::moved;

    use super::*;

    const STILL: [f64; 4] = [0.0, 0.0, 0.0, 1.0];

    fn near(own: [f64; 3], other: [f64; 3]) -> bool {
        minus(own, other).iter().all(|own| own.abs() < 1e-9)
    }

    #[test]
    fn a_shape_goes_as_the_cloth_sees_it() {
        let homes = [[1.0, 2.0, 0.0], [1.0, 1.0, 0.0]];
        // Both go along: nothing changes between them.
        let same = [([4.0, 2.0, 0.0], STILL), ([4.0, 1.0, 0.0], STILL)];
        assert_eq!(beside(homes, same), None);
        // The mast alone falls by two.
        let falls = beside(homes, [(homes[0], STILL), ([1.0, -1.0, 0.0], STILL)]).unwrap();
        let [x, y, z, _] = moved(&falls, homes[1]);
        assert!(near([x, y, z], [1.0, -1.0, 0.0]));
        // The sail alone is turned a quarter about z where it hangs: the mast below it is beside it then.
        let quarter = [0.0, 0.0, 0.5_f64.sqrt(), 0.5_f64.sqrt()];
        let own = beside(homes, [(homes[0], quarter), (homes[1], STILL)]).unwrap();
        let [x, y, z, _] = moved(&own, homes[1]);
        let down = turned([0.0, -1.0, 0.0], [0.0, 0.0, -quarter[2], quarter[3]]);
        assert!(near([x, y, z], plus(homes[0], down)));
        // And both turned about one place are as before.
        let below = plus(homes[0], turned([0.0, -1.0, 0.0], quarter));
        assert_eq!(beside(homes, [(homes[0], quarter), (below, quarter)]), None);
    }
}
