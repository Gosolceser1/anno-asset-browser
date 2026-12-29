//! The people on the ground while a building is taken apart: where its show throws, sweeps or
//! staggers them (app/pushed_people.py). Who stands on a floor flies with that.
use std::collections::HashMap;
use std::sync::Arc;

use crate::flight::{Flight, Piece};
use crate::rise::Rise;
use crate::scene::Scene;
use crate::shape::{Block, HOME, Pose, Way, length, plus};
use crate::weights::{FLOOR, beside};

const EDGE: f64 = 0.13; // of its width: so far within the ground people come to lie; towards the
// edge many a ground fades away until nothing is seen of it
const PARTS: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0]; // of a body that lies: what is looked at
const SLIDES: u32 = 8; // steps in which one is looked for beside a stage
const HEAVY: f64 = 0.6; // of the way of a person: so far a crate goes

/// The boards of a low stage, and how far their top is over the ground.
pub type Stage = (Vec<Block>, f64);

/// Somebody who can be thrown over.
#[derive(Clone, Debug)]
pub struct Stander {
    /// The number of the piece that is this one, or of the small thing.
    pub number: usize,
    /// For a small thing the piece it is on; None: it is a piece alone.
    pub host: Option<usize>,
    /// Where it was when the model was cut, and how far it has walked since.
    pub block: Block,
    pub gone: Way,
    /// The low stage or step that they stand on.
    pub stage: Option<Arc<Stage>>,
    /// It is no person but a crate.
    pub is_solid: bool,
}

/// A show that people stand in.
pub trait Pushes {
    fn scene(&self) -> &Scene;
    fn pieces(&self) -> &[Piece];
    /// `Flight::push`.
    fn push(&self, then: f64, gone: f64, feet: Way, first: Way) -> Option<Pose>;
}

impl Pushes for Flight {
    fn scene(&self) -> &Scene {
        &self.scene
    }
    fn pieces(&self) -> &[Piece] {
        &self.pieces
    }
    fn push(&self, then: f64, gone: f64, feet: Way, first: Way) -> Option<Pose> {
        Flight::push(self, then, gone, feet, first)
    }
}

impl Pushes for Rise {
    fn scene(&self) -> &Scene {
        Rise::scene(self)
    }
    fn pieces(&self) -> &[Piece] {
        &self.pieces
    }
    fn push(&self, then: f64, _gone: f64, feet: Way, _first: Way) -> Option<Pose> {
        Rise::push(self, then, feet)
    }
}

const AWAY: f64 = 0.1; // of somebody's height: a floor so far off its place is not there

/// The piece under each of those who walk; the model was cut when they stood elsewhere.
#[derive(Default)]
pub struct Floors {
    last: HashMap<usize, Option<usize>>,
    /// Those who have come to where the floor is gone: they walk no further.
    pub stops: Vec<usize>,
}

impl Floors {
    /// What *own* stands on with their *feet* there. Whose next or last floor is away stays on the last.
    fn under(
        &mut self,
        own: &Stander,
        feet: Way,
        (scene, pieces): (&Scene, &[Piece]),
        poses: &[Pose],
    ) -> Option<usize> {
        let first = pieces[own.number].rides;
        let near = FLOOR * scene.size;
        let last = *self.last.entry(own.number).or_insert(first);
        let is_home = length(own.gone) <= near;
        let next = if is_home { first } else { floor(pieces, own, feet, [near, scene.ground]) };
        if next == last {
            return last;
        }
        let high = own.block.high[1] - own.block.low[1];
        let is_away = |at: usize| {
            length(poses[at].way) > AWAY * high
                || poses[at].angle.abs() > 0.05
                || poses[at].faded > 0.0
        };
        // Who flies with a floor does not leap down from it either.
        if [next, last].into_iter().flatten().any(is_away) {
            self.stops.push(own.number);
            return last;
        }
        self.last.insert(own.number, next);
        next
    }
}

/// The piece under those *feet*, as `weights::riders` finds it; None: the plain ground.
fn floor(pieces: &[Piece], own: &Stander, feet: Way, [near, ground]: [f64; 2]) -> Option<usize> {
    let is_up = feet[1] > ground + near;
    let around = || {
        pieces.iter().enumerate().filter(move |(_, own)| {
            let block = &own.block;
            (own.uncut || is_up && own.way.is_some())
                && (block.low[0]..=block.high[0]).contains(&feet[0])
                && (block.low[2]..=block.high[2]).contains(&feet[2])
                && block.low[1] <= feet[1] + near
        })
    };
    let floors = around().filter(|own| (own.1.block.high[1] - feet[1]).abs() <= near);
    let inside = around().filter(|own| own.1.block.high[1] > feet[1] + near);
    floors
        .min_by(|a, b| b.1.block.high[1].total_cmp(&a.1.block.high[1]))
        .or_else(|| inside.min_by(|a, b| a.1.block.diagonal().total_cmp(&b.1.block.diagonal())))
        .map(|own| own.0)
        .or_else(|| {
            let all = pieces.iter().enumerate();
            let all = all.filter(|(_, own)| is_up && (own.uncut || own.way.is_some()));
            beside(all.map(|(number, own)| (number, &own.block)), &own.block, feet)
        })
}

/// How far what turns about the middle of its foot has to come up, so that it lies on the ground
/// and not half in it: half of how thick it is that way.
pub fn lies_on(block: &Block, pose: &Pose) -> f64 {
    let [wide, _, deep] = std::array::from_fn(|axis| block.high[axis] - block.low[axis]);
    let [x, _, z] = pose.spin.map_or([0.0; 3], |own| own.axis);
    let out = 0.5 * (wide * z.abs() + deep * x.abs());
    x.hypot(z) * out * pose.angle.sin().abs()
}

/// The way of a crate: over on its side it lies on the ground, not half in it.
fn on_its_side(block: &Block, way: Way, pose: &Pose) -> Way {
    let high = block.high[1] - block.low[1];
    let [x, _, z] = pose.spin.map_or([0.0; 3], |own| own.axis);
    let up = lies_on(block, pose) + x.hypot(z) * high * (-pose.angle.cos()).max(0.0);
    let [x, y, z] = way.map(|own| own * HEAVY);
    [x, y + up, z]
}

/// Where somebody comes to lie among the *stages*: so many times their way, and how high.
struct Rest {
    share: f64,
    high: f64,
}

/// Of who goes that way *last* from *feet* and lies with the head so far off, *over*. Most of them
/// on a stage: they lie on it. Only an end: they slide on until the edge is behind them, unless
/// *fits* says that there is no ground.
fn rest(stages: &[&Stage], feet: Way, last: Way, over: Way, fits: impl Fn(f64) -> bool) -> Rest {
    let high = |far: f64, part: f64| {
        let end = [0, 2].map(|axis| feet[axis] + far * last[axis] + part * over[axis]);
        let is_on = |own: &Block| {
            (own.low[0]..=own.high[0]).contains(&end[0])
                && (own.low[2]..=own.high[2]).contains(&end[1])
        };
        let under = stages.iter().filter(|own| own.0.iter().any(is_on));
        under.map(|own| own.1).fold(0.0, f64::max)
    };
    let most = |far: f64| PARTS.iter().map(|&part| high(far, part)).fold(0.0, f64::max);
    let on = high(1.0, 0.5);
    let all = last[0].hypot(last[2]);
    if on > 0.0 || all <= 0.0 || most(1.0) <= 0.0 {
        return Rest { share: 1.0, high: on.max(if all <= 0.0 { most(1.0) } else { 0.0 }) };
    }
    let more = over[0].hypot(over[2]) / all;
    let further = (1..=SLIDES).map(|step| 1.0 + more * f64::from(step) / f64::from(SLIDES));
    match further.into_iter().find(|&share| fits(share) && most(share) <= 0.0) {
        Some(share) => Rest { share, high: 0.0 },
        None => Rest { share: 1.0, high: most(1.0) },
    }
}

/// How high over where they stood somebody is after that share of the *way*, who ends so much
/// *higher*: they fall slowly at first, and are up before they are over a stage.
fn rises(way: f64, higher: f64) -> f64 {
    let way = way.clamp(0.0, 1.0);
    higher * if higher < 0.0 { way * way } else { way * (2.0 - way) }
}

/// The share of the *way* over the *ground* after which somebody from *feet* is still on it:
/// beyond its edge they would lie in the air. Who stands outside already goes no further.
fn held(feet: Way, way: Way, ground: &Block) -> f64 {
    [0, 2].into_iter().fold(1.0, |share: f64, axis| {
        let inside = EDGE * (ground.high[axis] - ground.low[axis]);
        let (low, high) = (ground.low[axis] + inside, ground.high[axis] - inside);
        let end = feet[axis] + way[axis];
        if way[axis] < 0.0 && end < low {
            share.min((feet[axis] - low).max(0.0) / -way[axis])
        } else if way[axis] > 0.0 && end > high {
            share.min((high - feet[axis]).max(0.0) / way[axis])
        } else {
            share
        }
    })
}

/// Move the *standers* who are on the ground, beside what that does to them already in *poses*;
/// *thrown*: the small things among them with what they do beside their piece.
/// *then* and *gone*: see `Flight::at`; *calm*: the second at which all have come to rest.
pub fn push(
    flight: &impl Pushes,
    standers: &[Stander],
    floors: &mut Floors,
    [then, gone, calm]: [f64; 3],
    poses: &mut [Pose],
    thrown: &mut Vec<(usize, Pose)>,
) {
    thrown.clear();
    floors.stops.clear();
    let pieces = flight.pieces();
    let grounds = pieces.iter().filter(|own| own.uncut).map(|own| own.block);
    let ground = grounds.reduce(|one, other| Block {
        low: std::array::from_fn(|axis| one.low[axis].min(other.low[axis])),
        high: std::array::from_fn(|axis| one.high[axis].max(other.high[axis])),
    });
    let mut stages: Vec<&Stage> = Vec::new();
    for own in standers.iter().filter_map(|own| own.stage.as_deref()) {
        if !stages.iter().any(|known| known.0 == own.0) {
            stages.push(own);
        }
    }
    for own in standers {
        let [x, _, z] = own.block.middle();
        let first = [x, own.block.low[1], z];
        let feet = plus(first, own.gone);
        let stands = match own.host {
            Some(host) => pieces.get(host).is_some_and(|host| host.uncut),
            None => match pieces.get(own.number) {
                Some(piece) if piece.way.is_none() && !piece.uncut => {
                    let on = floors.under(own, feet, (flight.scene(), pieces), poses);
                    if on != piece.rides {
                        poses[own.number] = on.map_or(HOME, |on| poses[on]);
                    }
                    on.is_none_or(|on| pieces[on].uncut)
                }
                _ => false,
            },
        };
        if !stands {
            continue;
        }
        let Some(pushed) = flight.push(then, gone, feet, first) else { continue };
        let last = flight.push(calm, 0.0, feet, first).filter(|last| last.faded < 1.0);
        let share = match (last, &ground) {
            (Some(last), Some(ground)) => held(feet, last.way, ground),
            _ => 1.0,
        };
        let mut way = [pushed.way[0] * share, pushed.way[1], pushed.way[2] * share];
        if let Some(last) = last.filter(|_| !stages.is_empty()) {
            let end = [last.way[0] * share, 0.0, last.way[2] * share];
            let tall = [0.0, own.block.high[1] - own.block.low[1], 0.0];
            let over = last
                .spin
                .map_or(tall, |own| plus(tall, own.shift(last.angle, plus(own.pivot, tall))));
            let fits = |share: f64| {
                let way = end.map(|own| own * share);
                ground.as_ref().is_none_or(|ground| held(feet, way, ground) >= 1.0)
            };
            let rest = rest(&stages, feet, end, over, fits);
            let all = end[0].hypot(end[2]);
            let gone = if all > 0.0 { way[0].hypot(way[2]) / all } else { 1.0 };
            let stood = own.stage.as_ref().map_or(0.0, |own| own.1);
            (way[0], way[2]) = (way[0] * rest.share, way[2] * rest.share);
            way[1] += rises(gone, rest.high - stood);
        }
        if own.is_solid {
            way = on_its_side(&own.block, way, &pushed);
        } else {
            way[1] += lies_on(&own.block, &pushed);
        }
        let under = poses[own.host.unwrap_or(own.number)];
        if pushed.angle != 0.0 {
            // The ground tilts: its own turn goes, not its way.
            if let Some(spin) = under.spin.filter(|_| under.angle != 0.0) {
                way = plus(way, spin.shift(under.angle, feet));
            }
        }
        if own.host.is_some() {
            thrown.push((own.number, Pose { way, ..pushed }));
            continue;
        }
        let pose = &mut poses[own.number];
        if pushed.angle != 0.0 {
            (pose.spin, pose.angle) = (pushed.spin, pushed.angle);
        }
        pose.way = plus(pose.way, way);
        pose.faded = pose.faded.max(pushed.faded);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_lies_half_in_a_stage() {
        let board = |x: f64| Block { low: [x, 0.0, 0.0], high: [x + 1.0, 0.5, 2.0] };
        let stage = (vec![board(0.0), board(1.0)], 0.5);
        let lies = |x: f64, way: f64, over: f64, fits: bool| {
            let own = rest(&[&stage], [x, 0.5, 1.0], [way, 0.0, 0.0], [over, 0.0, 0.0], |_| fits);
            (own.share, own.high)
        };
        assert_eq!(lies(1.0, 3.0, 1.8, true), (1.0, 0.0), "far beside it");
        assert_eq!(lies(1.0, 0.5, 0.0, true), (1.0, 0.5), "still on it");
        assert_eq!(lies(1.0, 1.2, -1.8, true), (1.0, 0.5), "most of the body on it");
        let (share, high) = lies(1.0, 1.6, -1.0, true);
        assert!(high == 0.0 && 1.0 + 1.6 * share - 1.0 >= 2.0, "slid on until it is clear");
        assert_eq!(lies(1.0, 1.6, -1.0, false), (1.0, 0.5), "no ground beside it");
        assert_eq!(lies(4.0, -3.0, 0.0, true), (1.0, 0.5), "thrown onto it from outside");
    }

    #[test]
    fn who_is_flat_lies_on_the_ground_and_not_in_it() {
        let body = Block { low: [-0.3, 0.0, -0.2], high: [0.3, 1.8, 0.2] };
        let up = |axis: Way, angle: f64| {
            let spin = Some(crate::shape::Spin { axis, pivot: [0.0; 3] });
            lies_on(&body, &Pose { angle, spin, ..HOME })
        };
        let flat = std::f64::consts::FRAC_PI_2;
        assert_eq!(up([1.0, 0.0, 0.0], 0.0), 0.0, "who stands stays where they are");
        assert!((up([1.0, 0.0, 0.0], flat) - 0.2).abs() < 1e-12, "on their back");
        assert!((up([0.0, 0.0, 1.0], -flat) - 0.3).abs() < 1e-12, "on their side");
        assert_eq!(up([0.0, 1.0, 0.0], flat), 0.0, "who only turns round stays on their feet");
    }

    #[test]
    fn one_falls_late_and_climbs_early() {
        assert_eq!([0.0, 0.5, 1.0].map(|way| rises(way, -1.0)), [0.0, -0.25, -1.0]);
        assert_eq!([0.0, 0.5, 1.0].map(|way| rises(way, 1.0)), [0.0, 0.75, 1.0]);
    }

    #[test]
    fn who_walks_goes_with_the_floor_they_are_on_now() {
        let piece = |low: Way, high: Way, way, uncut| Piece {
            block: Block { low, high },
            way,
            uncut,
            rides: None,
        };
        let pieces = [
            piece([-9.0, -1.0, -9.0], [9.0, 0.0, 9.0], None, true),
            piece([2.0, 0.0, -1.0], [6.0, 3.0, 1.0], Some(0), false),
            Piece { rides: Some(0), ..piece([0.0; 3], [0.5, 1.8, 0.5], None, false) },
        ];
        let whole = Block { low: [-9.0, 0.0, -9.0], high: [9.0, 9.0, 9.0] };
        let scene = Scene { whole, ground: 0.0, size: 10.0, toward: [0.0, 1.0], throws: vec![] };
        let somebody = |gone: Way| Stander {
            number: 2,
            host: None,
            block: pieces[2].block,
            gone,
            stage: None,
            is_solid: false,
        };
        let mut floors = Floors::default();
        let mut poses = [HOME; 3];
        let on = |floors: &mut Floors, poses: &[Pose], gone: Way| {
            floors.stops.clear();
            let feet = plus([0.25, 0.0, 0.25], gone);
            floors.under(&somebody(gone), feet, (&scene, &pieces), poses)
        };
        assert_eq!(on(&mut floors, &poses, [0.0; 3]), Some(0));
        assert_eq!(on(&mut floors, &poses, [3.0, 3.0, 0.0]), Some(1), "up on the roof");
        poses[1].way = [0.0, 0.0, 5.0];
        assert_eq!(on(&mut floors, &poses, [3.1, 3.0, 0.0]), Some(1), "they fly with it");
        assert!(floors.stops.is_empty());
        assert_eq!(on(&mut floors, &poses, [1.0, 0.0, 0.0]), Some(1), "not back on the ground");
        assert_eq!(floors.stops, [2]);
        let mut below = Floors::default();
        assert_eq!(on(&mut below, &poses, [1.0, 0.0, 0.0]), Some(0));
        assert_eq!(on(&mut below, &poses, [3.0, 3.0, 0.0]), Some(0), "that roof is gone");
        assert_eq!(below.stops, [2]);
    }

    #[test]
    fn nobody_goes_over_the_edge() {
        let ground = Block { low: [0.0; 3], high: [10.0, 0.0, 10.0] };
        let feet = [5.0, 0.0, 5.0];
        assert_eq!(held(feet, [1.0, 0.0, 0.0], &ground), 1.0);
        assert!((held(feet, [7.4, 0.0, 0.0], &ground) - 0.5).abs() < 1e-12);
        assert!((held(feet, [0.0, 0.0, -7.4], &ground) - 0.5).abs() < 1e-12);
        assert_eq!(held([-1.0, 0.0, 5.0], [-2.0, 0.0, 0.0], &ground), 0.0);
    }
}
