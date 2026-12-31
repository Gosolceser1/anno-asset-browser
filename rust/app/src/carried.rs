//! Lamps, smoke and fire go along with the piece that they stand on: `carry`, `carried` and
//! `shows` of app/exploded_motion.py, and `piece_at` of app/model_parts.py.
//!
//! What hangs on a joint goes with what that joint moves, not with the nearest
//! (`Living::carriers`).
//!
//! Python looks for the small thing only among those that come off in layers, here all are asked.
use anno_crowd::cutting::room::{Ends, diagonal};
use anno_crowd::cutting::split::Split;
use anno_effects::chunks::turned;
use anno_effects::ruins::Ruins;
use anno_effects::shape::{Pose, Way, minus, plus};
use anno_render::matrix::Matrix;

/// How much more the way sideways counts for what rises, like smoke: that belongs to what is below
/// it rather than beside.
const ASIDE: f64 = 3.0;
const SHORT: f64 = 0.01; // of the model's diagonal: so near is on a small thing

/// What it stands on.
#[derive(Clone, Debug, PartialEq)]
pub struct Stand {
    point: Way,
    pub piece: usize,
    /// The small thing on that piece, like the lamp of a light, numbered after the pieces.
    thing: Option<usize>,
    /// That piece is the ground, which is also seen under itself.
    on_ground: bool,
}

/// Where one is now, and how much of it there is, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now {
    pub place: Way,
    pub share: f64,
    /// How it is turned, as `anno_effects::chunks::turned` takes it.
    pub turn: [f64; 4],
}

/// What moves the pieces in this picture.
pub struct Moved<'a> {
    pub poses: &'a [Pose],
    /// The small things that are elsewhere than their piece.
    pub thrown: &'a [(usize, Pose)],
    pub ruins: Option<&'a Ruins>,
    /// Under that height nothing is there that has moved.
    pub floor: Option<f64>,
}

/// How a show moves the ground of the *split*, column by column, for what lies on it and is no
/// piece, like a river of lava; None while it lies still.
pub fn ground_pose(split: &Split, poses: &[Pose]) -> Option<Matrix> {
    let ground = (0..split.boxes.len()).filter(|&own| split.ground[own]);
    let largest =
        ground.max_by(|&a, &b| diagonal(&split.boxes[a]).total_cmp(&diagonal(&split.boxes[b])))?;
    let own = poses.get(largest)?;
    let spin = own.spin.filter(|_| own.angle != 0.0);
    if own.way == [0.0; 3] && spin.is_none() {
        return None;
    }
    let goes = |point: Way| {
        let turned = spin.map_or([0.0; 3], |spin| spin.shift(own.angle, point));
        plus(plus(point, own.way), turned)
    };
    let rest = goes([0.0; 3]);
    let [x, y, z] = [0, 1, 2].map(|axis| {
        let unit = std::array::from_fn(|at| if at == axis { 1.0 } else { 0.0 });
        minus(goes(unit), rest)
    });
    let column = |[a, b, c]: Way, last: f64| [a, b, c, last];
    let all = [column(x, 0.0), column(y, 0.0), column(z, 0.0), column(rest, 1.0)];
    Some(std::array::from_fn(|at| all[at / 4][at % 4]))
}

#[derive(Default)]
pub struct Carried(Vec<Stand>);

const UNTURNED: [f64; 4] = [0.0, 0.0, 0.0, 1.0];

fn quaternion(pose: &Pose) -> Option<([f64; 4], Way)> {
    let spin = pose.spin.filter(|_| pose.angle != 0.0)?;
    let (sine, cosine) = (0.5 * pose.angle).sin_cos();
    let [x, y, z] = spin.axis.map(|own| own * sine);
    Some(([x, y, z, cosine], spin.pivot))
}

fn outside(own: &Ends, point: Way, aside: f64) -> f64 {
    let off = |axis: usize| (own[axis] - point[axis]).max(point[axis] - own[axis + 3]).max(0.0);
    (off(0) * aside).hypot(off(1)).hypot(off(2) * aside)
}

/// In thousandths, so that what is about as near counts as the same.
fn rounded(far: f64) -> f64 {
    (far * 1000.0).round_ties_even()
}

/// The piece that a *point* belongs to: that of the smallest spot around it, or of the nearest.
fn piece_at(split: &Split, point: Way, rises: bool) -> Option<usize> {
    let aside = if rises { ASIDE } else { 1.0 };
    let far = |own: &Ends| rounded(outside(own, point, aside));
    let nearest = split.spots.iter().min_by(|a, b| {
        let near = far(&a.room).total_cmp(&far(&b.room));
        near.then_with(|| diagonal(&a.room).total_cmp(&diagonal(&b.room)))
    })?;
    let Some(own) = split.stories.get(&nearest.piece) else { return Some(nearest.piece) };
    // The top story may be at the other end: then the nearest one, not that at its height.
    let there = own.pieces.get(own.cuts.partition_point(|&cut| cut <= point[1])).copied();
    own.pieces.iter().copied().min_by(|&a, &b| {
        let near = far(&split.boxes[a]).total_cmp(&far(&split.boxes[b]));
        near.then_with(|| (Some(a) != there).cmp(&(Some(b) != there)))
    })
}

impl Carried {
    /// *points*: where each is on the whole model, in the space of the view, and whether it rises
    /// like smoke.
    pub fn new(split: &Split, points: impl Iterator<Item = (Way, bool)>) -> Self {
        let whole = anno_crowd::cutting::room::around(&split.boxes);
        let near = SHORT * whole.as_ref().map_or(0.0, diagonal);
        let stand = |(point, rises)| {
            let piece = piece_at(split, point, rises)?;
            let things = split.things.iter().enumerate();
            let on = things
                .filter(|(_, own)| own.piece == piece && outside(&own.room, point, 1.0) <= near);
            let thing = on.min_by(|(_, a), (_, b)| diagonal(&a.room).total_cmp(&diagonal(&b.room)));
            let thing = thing.map(|(number, _)| split.boxes.len() + number);
            Some(Stand { point, piece, thing, on_ground: split.ground[piece] })
        };
        let still = |point| Stand { point, piece: usize::MAX, thing: None, on_ground: true };
        Self(points.map(|own| stand(own).unwrap_or_else(|| still(own.0))).collect())
    }

    /// *by*: the piece, or the small thing, that carries each of them; None: the nearest.
    pub fn held(mut self, split: &Split, by: impl Iterator<Item = Option<usize>>) -> Self {
        for (own, number) in self.0.iter_mut().zip(by) {
            let Some(number) = number else { continue };
            let thing = number.checked_sub(split.boxes.len());
            let piece =
                thing.map_or(Some(number), |own| split.things.get(own).map(|own| own.piece));
            if let Some(piece) = piece {
                (own.piece, own.thing) = (piece, thing.map(|_| number));
                own.on_ground = split.ground[piece];
            }
        }
        self
    }

    /// Where they all are, in the order in which they were given.
    pub fn now<'a>(&'a self, moved: &'a Moved<'_>) -> impl Iterator<Item = Now> + 'a {
        self.0.iter().map(|own| own.now(moved))
    }
}

impl Stand {
    /// A *point* of that *piece*, or of the small *thing* on it.
    pub fn on(point: Way, piece: usize, thing: Option<usize>) -> Self {
        Self { point, piece, thing, on_ground: false }
    }

    pub fn now(&self, moved: &Moved) -> Now {
        let Self { point, piece, thing, on_ground } = *self;
        let still = Now { place: point, share: 1.0, turn: UNTURNED };
        if let Some(&share) = moved.ruins.and_then(|own| own.carries.get(&piece)) {
            return Now { share, ..still };
        }
        let Some(pose) = moved.poses.get(piece) else { return still };
        let falls = moved.ruins.map_or(&[][..], |own| &own.beside);
        let falls = falls.iter().find(|own| Some(own.0) == thing).map(|own| &own.1);
        let broken = moved.ruins.filter(|_| falls.is_none()).and_then(|own| {
            let chunks = &own.now.iter().find(|own| own.piece == piece)?.chunks;
            chunks.get(own.breaks.chunk_at(piece, point)?)
        });
        let (way, turn) = if let Some(&[x, y, z, a, b, c, d, e, f, g]) = broken {
            let (turn, arm) = ([a, b, c, d], minus(point, [e, f, g]));
            (plus([x, y, z], minus(turned(arm, turn), arm)), turn)
        } else {
            let thrown = moved.thrown.iter().find(|own| Some(own.0) == thing).map(|own| &own.1);
            let thrown = falls.or(thrown);
            let way = thrown.map_or(pose.way, |own| plus(pose.way, own.way));
            // The turn of a small thing has that of its piece in it.
            match thrown.and_then(quaternion).or_else(|| quaternion(pose)) {
                Some((turn, pivot)) => {
                    let arm = minus(point, pivot);
                    (plus(way, minus(turned(arm, turn), arm)), turn)
                }
                None => (way, UNTURNED),
            }
        };
        let place = plus(point, way);
        let sinks = way != [0.0; 3] && !on_ground;
        let is_under = sinks && moved.floor.is_some_and(|own| place[1] < own);
        Now { place, share: if is_under { 0.0 } else { 1.0 - pose.faded }, turn }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_effects::shape::{HOME, Spin};

    fn moved<'a>(poses: &'a [Pose], thrown: &'a [(usize, Pose)]) -> Moved<'a> {
        Moved { poses, thrown, ruins: None, floor: Some(0.0) }
    }

    fn near(one: Way, other: Way) -> bool {
        minus(one, other).iter().all(|own| own.abs() < 1e-12)
    }

    #[test]
    fn it_goes_and_turns_with_its_piece() {
        let own = Carried(vec![Stand {
            point: [2.0, 1.0, 0.0],
            piece: 0,
            thing: Some(1),
            on_ground: false,
        }]);
        let turns = Spin { axis: [0.0, 1.0, 0.0], pivot: [1.0, 0.0, 0.0] };
        let spin = Some(turns);
        let quarter = std::f64::consts::FRAC_PI_2;
        let pose = Pose { way: [0.0, 3.0, 0.0], angle: quarter, faded: 0.25, spin };
        let poses = [pose];
        let now = own.now(&moved(&poses, &[])).next().unwrap();
        assert!(near(now.place, [1.0, 4.0, -1.0]), "{now:?}");
        assert_eq!(now.share, 0.75);
        // As the pieces themselves do.
        let shift = turns.shift(quarter, [2.0, 1.0, 0.0]);
        assert!(near(now.place, plus(plus([2.0, 1.0, 0.0], pose.way), shift)));
        let small = [(1, Pose { way: [5.0, 0.0, 0.0], ..HOME })];
        let now = own.now(&moved(&poses, &small)).next().unwrap();
        assert!(near(now.place, [6.0, 4.0, -1.0]), "{now:?}");
    }

    #[test]
    fn it_is_gone_under_the_ground_only_when_it_moved() {
        let own = Carried(vec![Stand {
            point: [0.0, -1.0, 0.0],
            piece: 0,
            thing: None,
            on_ground: false,
        }]);
        assert_eq!(own.now(&moved(&[HOME], &[])).next().unwrap().share, 1.0);
        let sunk = [Pose { way: [0.0, -1.0, 0.0], ..HOME }];
        assert_eq!(own.now(&moved(&sunk, &[])).next().unwrap().share, 0.0);
    }
}
