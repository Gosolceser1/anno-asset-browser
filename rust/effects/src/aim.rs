//! What is filmed, and from where the camera sees all of it: the geometry of film_camera.rs.
use std::f64::consts::{FRAC_PI_8, TAU};
use std::sync::Arc;

use crate::barrage;
use crate::flown::Flown;
use crate::home::soft;
use crate::inside::Room;
use crate::shape::{Block, Way, length, minus, shorter};
use crate::shell_ride::{View, beside};
use crate::shots::{Rig, Shot};
use crate::space::apart;

const FILLS: f64 = 0.88; // the share of the picture that the model takes, wherever the camera is
const VIEWS: usize = 9; // so many places on its way are looked at for that
const DEEP: f64 = 0.15; // of the model's height: so much of what is under the ground is filmed
pub const EYES: f64 = 0.14; // of the model's height over the ground: from there somebody looks
const FLAT: f64 = 0.36; // radians: from so high at least one looks at what is flat,
const MOST_UP: f64 = 0.35; // so steeply it looks up at a tower,
const ROUNDS: f64 = 0.25; // of the way up or down: so near to where the user looks it goes over
const ABOVE: f64 = 1.05; // from so high at a model from high above,
const MOST_DOWN: f64 = 0.65; // and so far it goes down from where the user looks at it
const HIGHER: f64 = 0.05; // of the way there it goes up at a time, until one sees over the rim,
const MORE: usize = 2; // and so many times more, or else
const ASIDE: f64 = 0.1; // radians aside at a time,
const ASIDES: usize = 8; // and so many times at the most
const AHEAD: f64 = 0.06; // of the time of a way through it: so far ahead it looks,
const TURNS_BACK: [f64; 2] = [-0.12, 0.26]; // and so long after the middle it turns to look back
pub const NEAREST: f64 = 0.05; // tiles: the camera of a show is no nearer to anything
pub const LOOKS: usize = 180; // so many looks along it are found before,
const EVENS: f64 = 0.11; // each the mean of those so far around it: it never turns at once
const LOOKS_DOWN: f64 = 0.45; // radians, in the middle of that turn
const HEEDS: f64 = 0.6; // how much it looks at the most of the pieces while it comes, not ahead
const WIDE: f64 = 1.6; // times as wide as high is a picture, about: so much of it one sees,
const FEW: f64 = 0.02; // and with less of the pieces in it there is nothing to see
pub const GETS_CLOSE: f64 = 0.2; // of the time of that way: then it is inside
const NO_GUN: f64 = 0.25; // diagonals of the model: so large a gun counts that is not there

/// Half of the height of the picture, one unit away from the camera.
pub fn picture_edge() -> f64 {
    FRAC_PI_8.tan() // half of the 45 degrees that one sees
}

/// A gun that stands at some place and fires in some direction.
#[derive(Clone, Copy)]
pub struct Gun {
    pub middle: Way,
    pub muzzle: Way,
    pub size: f64,
}

impl Gun {
    /// What counts where the game has none, at *place*, for a model with that *diagonal*.
    pub fn missing(place: Way, diagonal: f64) -> Self {
        let size = NO_GUN * diagonal;
        let middle = [place[0], place[1] + 0.5 * size, place[2]];
        Self { middle, muzzle: middle, size }
    }
}

/// The Gun of a game at a place, when it fires in the level direction (x, z).
pub type Artillery = Arc<dyn Fn(Way, [f64; 2]) -> Gun + Send + Sync>;

/// What is filmed.
#[derive(Clone)]
pub struct Stage {
    /// Around all that is seen of it, with what is under the ground.
    pub block: Block,
    pub ground: f64,
    /// Those of an open model, whose large block is empty at its corners.
    pub blocks: Vec<Block>,
    /// The room inside, if there is one.
    pub room: Option<Arc<Room<'static>>>,
    /// Of the whole model with all that is small or deep, if that is another one.
    pub whole: Option<Block>,
    /// What fires at it, None where the game has no such gun.
    pub gun: Option<Artillery>,
    /// Where the camera waits for a show that it rides along with, if not beside the gun.
    pub begins: Option<View>,
}

impl Stage {
    /// How high it is over the ground.
    pub fn high(&self) -> f64 {
        (self.block.high[1] - self.ground).max(1e-6)
    }

    /// 0 for a tower, up to 1 for what has no height.
    fn flat(&self) -> f64 {
        let wide = |axis: usize| self.block.high[axis] - self.block.low[axis];
        (1.0 - self.high() / wide(0).max(wide(2)).max(1e-6)).max(0.0)
    }

    /// The block, and how high the ground is, from which it is reckoned where the guns stand.
    pub fn shelled(&self) -> (Block, f64) {
        let whole = *self.whole.as_ref().unwrap_or(&self.block);
        // What reaches under the height 0, the ground of the games, stands in that.
        let under = self.ground < 0.0 && 0.0 < whole.high[1];
        (whole, if under { 0.0 } else { self.ground })
    }

    /// Beside the first gun, in the level direction *toward* from the model.
    pub fn beside_the_gun(&self, toward: [f64; 2]) -> View {
        if let Some(own) = self.begins {
            return own;
        }
        let (whole, ground) = self.shelled();
        let ([x, _, z], diagonal) = (whole.middle(), whole.diagonal());
        let at = |far: f64| [x + toward[0] * far, ground, z + toward[1] * far];
        let there = |place| self.gun.as_ref().map(|gun| gun(place, toward.map(|value| -value)));
        // It is as large wherever it stands.
        let size = there(at(0.0)).map_or(0.0, |own| own.size);
        let place = at(barrage::far(diagonal, size));
        let gun = there(place).unwrap_or_else(|| Gun::missing(place, diagonal));
        beside(place, gun.middle, gun.muzzle, gun.size, toward)
    }

    /// The same without what reaches further into the ground than DEEP: a foundation that the
    /// games hide there would fill half of the picture.
    pub fn over_ground(mut self) -> Self {
        let least = self.ground - DEEP * self.high();
        let raise = |block: &mut Block| block.low[1] = block.low[1].max(least);
        self.blocks.retain(|block| block.high[1] > least);
        self.blocks.iter_mut().for_each(raise);
        raise(&mut self.block);
        self
    }

    /// What a Rig looks at: in the middle of the block, and so high.
    pub fn point(&self, looks: f64) -> Way {
        let [x, middle, z] = self.block.middle();
        let end = if looks < 0.0 { self.ground } else { self.block.high[1] };
        [x, middle + looks.abs() * (end - middle), z]
    }

    /// Those of all that reaches out the furthest, as ways from the middle of the block.
    fn corners(&self) -> Vec<Way> {
        let own = std::slice::from_ref(&self.block);
        let blocks = if self.blocks.is_empty() { own } else { &self.blocks };
        let (middle, sides) = (self.block.middle(), [-1.0, 0.0, 1.0]);
        let mut found: Vec<Way> = Vec::new();
        for way in (0..27).map(|at| [sides[at / 9], sides[at / 3 % 3], sides[at % 3]]) {
            let reach = |block: &Block| -> f64 {
                (0..3).map(|k| (way[k] * block.low[k]).max(way[k] * block.high[k])).sum()
            };
            let mut furthest = &blocks[0];
            for block in blocks {
                if reach(block) > reach(furthest) {
                    furthest = block;
                }
            }
            for at in 0..8 {
                let ends = [&furthest.low, &furthest.high];
                let corner = [ends[at / 4][0], ends[at / 2 % 2][1], ends[at % 2][2]];
                let corner = minus(corner, middle);
                if way != [0.0; 3] && !found.contains(&corner) {
                    found.push(corner);
                }
            }
        }
        found
    }
}

/// The unit ways to the right, up and towards the camera in a picture that is seen so.
pub fn axes(yaw: f64, pitch: f64) -> [Way; 3] {
    let ((spin, turn), (tilt, lean)) = (yaw.sin_cos(), pitch.sin_cos());
    [[turn, 0.0, -spin], [-spin * tilt, lean, -turn * tilt], [spin * lean, tilt, turn * lean]]
}

pub fn along(way: Way, axes: [Way; 3]) -> Way {
    axes.map(|axis| way[0] * axis[0] + way[1] * axis[1] + way[2] * axis[2])
}

/// *point*, and so *far* from it in the unit direction *way*.
pub fn off(point: Way, way: Way, far: f64) -> Way {
    std::array::from_fn(|axis| point[axis] + far * way[axis])
}

/// What of *low* is more than 0; near 0 it goes over into that without a corner.
fn over_zero(low: f64) -> f64 {
    if low.abs() < ROUNDS { (low + ROUNDS).powi(2) / (4.0 * ROUNDS) } else { low.max(0.0) }
}

/// How many looks at the most follow each other in which there is next to nothing of the *pieces*.
pub fn nothing_seen(way: &Flown, looks: &[[f64; 2]], pieces: &[Way]) -> usize {
    let (up, aside) = (picture_edge(), WIDE * picture_edge());
    let sees = |(at, &[yaw, pitch]): (usize, &[f64; 2])| {
        let (eye, own) = (way.at(at as f64 / LOOKS as f64), axes(yaw, pitch));
        let is_seen = |&&point: &&Way| {
            let [x, y, near] = along(minus(point, eye), own);
            near < 0.0 && x.abs() < -near * aside && y.abs() < -near * up
        };
        pieces.iter().filter(is_seen).count() as f64 > FEW * pieces.len() as f64
    };
    let mut longest = (0, 0);
    for sees in looks.iter().enumerate().map(sees) {
        longest.1 = if sees { 0 } else { longest.1 + 1 };
        longest.0 = longest.0.max(longest.1);
    }
    longest.0
}

/// The stage, the yaw before its front, and the pitch that the user has.
#[derive(Clone)]
pub struct Aim {
    pub stage: Arc<Stage>,
    pub faces: f64,
    pub own: f64,
}

impl Aim {
    /// How high over what it looks at the camera is at *rig*, *away* from that.
    pub fn pitch(&self, rig: &Rig, away: f64) -> f64 {
        let (stage, own) = (&self.stage, self.own);
        let over = stage.ground + EYES * stage.high() - stage.point(rig.looks)[1];
        let eyes = (over / away).clamp(-1.0, 1.0).asin();
        let steep = FLAT * stage.flat() - MOST_UP * (1.0 - stage.flat());
        let lowest = eyes.max(own - MOST_DOWN).max(steep);
        let (up, down) = ((ABOVE - own).max(0.0), (own - lowest).max(0.0));
        // Over a flat model there is a long way up and hardly any down: it goes from the one over
        // into the other, and does not stop at once.
        let under = over_zero(rig.low);
        eyes.max(own + up * (under - rig.low) - down * under)
    }

    /// From how far away the model takes its share of a picture so *wide* and *high* all the
    /// time in *shot*.
    pub fn far_enough(&self, shot: &Shot, [wide, high]: [f64; 2]) -> f64 {
        let (corners, up) = (self.stage.corners(), FILLS * picture_edge());
        let across = up * wide / high.max(1.0);
        let mut far = 0.0;
        // How low it is depends a bit on how far away it is.
        for _turn in 0..2 {
            let away = if far == 0.0 { 2.0 * self.stage.block.diagonal() } else { far };
            far = f64::NEG_INFINITY;
            for view in 0..VIEWS {
                let rig = shot.begins.toward(&shot.ends, view as f64 / (VIEWS - 1) as f64);
                let axes = axes(self.faces + rig.around, self.pitch(&rig, away));
                for &corner in &corners {
                    let [x, y, near] = along(corner, axes);
                    far = far.max((x.abs() / across).max(y.abs() / up) + near);
                }
            }
        }
        // What has no size, as a ground all of whose parts are under it, is looked at from there.
        far.max(NEAREST)
    }

    /// *shot* where one has to see the floor inside: so high, or else so far beside, that nothing
    /// is before that. When it cannot be seen from anywhere there it stays as it is.
    pub fn over_rim(&self, mut shot: Shot, picture: [f64; 2]) -> Shot {
        let Some(room) = &self.stage.room else { return shot };
        let away = self.far_enough(&shot, picture);
        for (rig, wants) in [&mut shot.begins, &mut shot.ends].into_iter().zip(shot.sees_floor) {
            let from = *rig;
            let low = |ups: usize| (from.low - HIGHER * ups as f64).max(-1.0);
            let at = |aside: f64, ups| Rig { around: from.around + aside, low: low(ups), ..from };
            let ups = ((1.0 + from.low) / HIGHER).ceil() as usize;
            let all = (0..=ASIDES).flat_map(|far| [far as f64, -(far as f64)]);
            let all = all.flat_map(|aside| (0..=ups).map(move |up| (ASIDE * aside, up)));
            let mut free =
                all.filter(|&(aside, up)| room.shows_floor(self.eye(&at(aside, up), away)));
            if let Some((aside, up)) = free.next().filter(|_| wants) {
                *rig = at(aside, up + MORE);
            }
        }
        shot
    }

    /// Where the camera is at *rig*, *away* from what it looks at where that is not nearer.
    pub fn eye(&self, rig: &Rig, away: f64) -> Way {
        let away = away * (1.0 - rig.nearer);
        let near = axes(self.faces + rig.around, self.pitch(rig, away))[2];
        off(self.stage.point(rig.looks), near, away)
    }

    /// (yaw, pitch) at evenly spread moments of a *way*: it looks where it goes and at the most
    /// of the pieces, and back to them once it is by the middle, on the side where there is more to
    /// see. *pieces*: some points of what hangs there.
    pub fn looks_along(
        &self,
        way: &Flown,
        shot: &Shot,
        away: f64,
        pieces: &[Way],
    ) -> Vec<[f64; 2]> {
        let turns = shot.ends.around - shot.begins.around;
        let round = |ends: f64| {
            let looks = self.looks_by(way, shot, away, ends);
            (nothing_seen(way, &looks, pieces), looks)
        };
        let (one, other) = (round(turns), round(turns - TAU.copysign(turns)));
        if other.0 < one.0 { other.1 } else { one.1 }
    }

    /// The same when it turns by so much *round* from its beginning to its end.
    fn looks_by(&self, way: &Flown, shot: &Shot, away: f64, round: f64) -> Vec<[f64; 2]> {
        let pitch = |rig: &Rig| self.pitch(rig, away * (1.0 - rig.nearer));
        let first = self.faces + shot.begins.around;
        let (begins, ends) = ([first, pitch(&shot.begins)], [first + round, pitch(&shot.ends)]);
        let look = |number: usize| {
            let share = number as f64 / LOOKS as f64;
            let (eye, on) = (way.at(share), way.at((share + AHEAD).min(1.0)));
            let heeds = HEEDS * soft(apart(eye, way.heart) / way.near - 0.3);
            let goes: Way = std::array::from_fn(|axis| {
                eye[axis] - on[axis] - (way.heart[axis] - on[axis]) * heeds
            });
            let far = length(goes);
            let far = if far == 0.0 { 1.0 } else { far };
            let there = begins[0] + shorter(goes[0].atan2(goes[2]) - begins[0]);
            let looks = soft(share / GETS_CLOSE);
            let yaw = begins[0] + (there - begins[0]) * looks;
            let pitch = begins[1] + ((goes[1] / far).asin() - begins[1]) * looks;
            let since = share - way.inside - TURNS_BACK[0];
            let turns = soft(since / (TURNS_BACK[1] - TURNS_BACK[0]));
            // While it turns it looks down: beside the pieces there is only air.
            let down = 4.0 * LOOKS_DOWN * turns * (1.0 - turns);
            [yaw + (ends[0] - yaw) * turns, pitch + (ends[1] - pitch) * turns + down]
        };
        let mut found: Vec<[f64; 2]> = (0..=LOOKS).map(look).collect();
        // Two times the mean of its neighbours.
        let was = [found[0], found[LOOKS]];
        let wide = (EVENS * LOOKS as f64).round_ties_even() as usize;
        for _time in 0..2 {
            let even = |at: usize| {
                let mut sum = [0.0; 2];
                for number in at..=at + 2 * wide {
                    let own = found[number.saturating_sub(wide).min(LOOKS)];
                    sum = [sum[0] + own[0], sum[1] + own[1]];
                }
                sum.map(|value| value / (2 * wide + 1) as f64)
            };
            found = (0..=LOOKS).map(even).collect();
        }
        // That has moved both ends too: it begins and ends as it did, or the camera would kick.
        let by = |axis: usize| [was[0][axis] - found[0][axis], was[1][axis] - found[LOOKS][axis]];
        let by = [by(0), by(1)];
        for (at, look) in found.iter_mut().enumerate() {
            let share = at as f64 / LOOKS as f64;
            let near = [share, 1.0 - share].map(|own| 1.0 - soft(own / GETS_CLOSE));
            for (value, by) in look.iter_mut().zip(by) {
                *value += near[0] * by[0] + near[1] * by[1];
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::chance;
    use crate::shots::EFFECTS;
    use crate::through;

    #[test]
    fn it_takes_its_way_between_the_pieces_without_a_kick() {
        const AWAY: f64 = 26.0;
        let block = Block { low: [-6.0, 0.0, -5.0], high: [6.0, 8.0, 5.0] };
        let (blocks, room, whole) = (Vec::new(), None, None);
        let stage = Stage { block, ground: 0.0, blocks, room, whole, gun: None, begins: None };
        let shot = EFFECTS.iter().find(|own| own.1.through).unwrap().1;
        for faces in [0.0, 1.3, 2.9] {
            let aim = Aim { stage: Arc::new(stage.clone()), faces, own: 0.5 };
            // Pieces that hang all around where the house was.
            let hangs: Vec<[Way; 3]> = (0..300)
                .map(|number| {
                    let at = |kind: f64| chance(f64::from(number), kind);
                    let [x, y, z] = [24.0 * at(1.0) - 12.0, 13.0 * at(2.0), 24.0 * at(3.0) - 12.0];
                    [[x, y, z], [x + 0.4, y, z], [x, y + 0.4, z]]
                })
                .collect();
            let (first, last) = (aim.eye(&shot.begins, AWAY), aim.eye(&shot.ends, AWAY));
            let way = Flown::new(&through::find(&hangs, 0.5, first, last).unwrap());
            let looks = aim.looks_along(&way, &shot, AWAY, &through::some(&hangs, 0.5));
            let begins = [faces + shot.begins.around, aim.pitch(&shot.begins, AWAY)];
            assert!((0..2).all(|axis| (looks[0][axis] - begins[axis]).abs() < 1e-9));
            // It sets off slowly, and never turns all at once.
            for (at, pair) in looks.windows(2).enumerate() {
                let turns = (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]);
                assert!(turns < if at < 3 { 0.01 } else { 0.1 }, "{turns} at {at}");
            }
        }
    }

    /// Down to what is flat it goes far, and hardly any farther: it gets slower for that.
    #[test]
    fn it_comes_down_to_what_is_flat_without_a_kick() {
        const STEP: f64 = 0.01;
        let block = Block { low: [-4.0, 0.0, -4.0], high: [4.0, 0.2, 4.0] };
        let (blocks, room, whole) = (Vec::new(), None, None);
        let stage = Stage { block, ground: 0.0, blocks, room, whole, gun: None, begins: None };
        let aim = Aim { stage: Arc::new(stage), faces: 0.0, own: 0.38 };
        let pitch = |low: f64| aim.pitch(&Rig { low, ..EFFECTS[0].1.begins }, 20.0);
        let all: Vec<f64> = (-100..=100).map(|at| pitch(f64::from(at) * STEP)).collect();
        for own in all.windows(3) {
            let slopes = [own[1] - own[0], own[2] - own[1]].map(|own| own / STEP);
            assert!((slopes[1] - slopes[0]).abs() < 0.03, "{slopes:?}");
        }
        // From the highest and to the lowest it is as it was.
        assert!((all[0] - ABOVE).abs() < 1e-9 && all[200] < 0.38 && all[200] > 0.3);
    }

    /// It flies by a heap: it looks back at that and not into the empty air beside it.
    #[test]
    fn it_turns_to_the_side_where_there_is_something_to_see() {
        const AWAY: f64 = 26.0;
        let block = Block { low: [-6.0, 0.0, -5.0], high: [6.0, 8.0, 5.0] };
        let (blocks, room, whole) = (Vec::new(), None, None);
        let stage = Stage { block, ground: 0.0, blocks, room, whole, gun: None, begins: None };
        let shot = EFFECTS.iter().find(|own| own.1.through).unwrap().1;
        let turns = shot.ends.around - shot.begins.around;
        for faces in [0.0, 1.3, 2.9, 4.4] {
            let aim = Aim { stage: Arc::new(stage.clone()), faces, own: 0.5 };
            for side in [-1.0, 1.0] {
                // All that hangs there is on one side of the way.
                let hangs: Vec<[Way; 3]> = (0..300)
                    .map(|number| {
                        let at = |kind: f64| chance(f64::from(number), kind);
                        let (aside, on) = (side * (1.0 + 7.0 * at(1.0)), 12.0 * at(3.0) - 6.0);
                        let (sin, cos) = (faces + shot.begins.around).sin_cos();
                        let (x, z) = (aside * cos + on * sin, on * cos - aside * sin);
                        [[x, 9.0 * at(2.0), z]; 3]
                    })
                    .collect();
                let (first, last) = (aim.eye(&shot.begins, AWAY), aim.eye(&shot.ends, AWAY));
                let way = Flown::new(&through::find(&hangs, 0.5, first, last).unwrap());
                let pieces = through::some(&hangs, 0.5);
                let blind = |looks: &[[f64; 2]]| nothing_seen(&way, looks, &pieces);
                let chosen = blind(&aim.looks_along(&way, &shot, AWAY, &pieces));
                for round in [turns, turns - TAU.copysign(turns)] {
                    let other = blind(&aim.looks_by(&way, &shot, AWAY, round));
                    assert!(chosen <= other, "{chosen} and {other} of {LOOKS}");
                }
            }
        }
    }
}
