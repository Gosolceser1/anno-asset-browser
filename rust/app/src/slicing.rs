//! Where the slicing plane and the round hole lie: what they leave of what is shown. The twin of
//! app/slice_plane.py and app/slice_hole.py; the shaders cut by the same two (u_slice, u_hole).
//! A tool of the viewer, not something the games do: the games' walls are thin shells, and that
//! is what a cut shows.
use crate::burn::edge::Burn;
use crate::burn::hole::Hole;
use anno_render::matrix::{cross, dot, unit};
use anno_render::scene::{Settings, Value};

type Place = [f64; 3];
type Line = [Place; 2];

/// What is cut away when it is switched on: a look inside at once.
pub const FIRST_AMOUNT: f64 = 0.5;
/// The same for the hole: about a sixth of the model's diagonal.
pub const FIRST_HOLE: f64 = 0.4;

/// Where the cut comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Above,
    Side,
    Front,
    /// The way of the camera when it was chosen.
    Facing,
}

impl Direction {
    /// In the order of the list.
    pub const ALL: [Self; 4] = [Self::Above, Self::Side, Self::Front, Self::Facing];

    pub fn name(self) -> &'static str {
        match self {
            Self::Above => "From above",
            Self::Side => "Side to side",
            Self::Front => "Front to back",
            Self::Facing => "Facing you",
        }
    }
}

/// What the user chose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cut {
    /// *away*: the unit direction in which the left out side lies; *amount*: how much of the way
    /// through is left out, 0 (nothing) to 1 (all).
    Plane { away: Place, amount: f64 },
    /// *amount*: 0 (no hole) to 1 (as large as the model). Small holes take more of the slider's
    /// way than large ones. *only*: what is in it is shown alone. *burns*: it burns open.
    Hole { centre: Place, amount: f64, only: bool, burns: bool },
}

impl Default for Cut {
    fn default() -> Self {
        Self::Plane { away: [0.0, 1.0, 0.0], amount: FIRST_AMOUNT }
    }
}

impl Cut {
    pub fn amount(&self) -> f64 {
        match *self {
            Self::Plane { amount, .. } | Self::Hole { amount, .. } => amount,
        }
    }

    pub fn resized(self, amount: f64) -> Self {
        match self {
            Self::Plane { away, .. } => Self::Plane { away, amount },
            Self::Hole { centre, only, burns, .. } => Self::Hole { centre, amount, only, burns },
        }
    }

    /// A plane from that *direction*. *to_eye*: from the model to the camera, of length 1. A
    /// standing cut opens the side that faces it. After a hole it begins anew.
    pub fn turned(self, direction: Direction, to_eye: Place) -> Self {
        let away = match direction {
            Direction::Above => [0.0, 1.0, 0.0],
            Direction::Side => [1.0, 0.0, 0.0],
            Direction::Front => [0.0, 0.0, 1.0],
            Direction::Facing => to_eye,
        };
        let is_behind = direction != Direction::Above && dot(away, to_eye) < 0.0;
        let amount = match self {
            Self::Plane { amount, .. } => amount,
            Self::Hole { .. } => FIRST_AMOUNT,
        };
        Self::Plane { away: if is_behind { away.map(|own| -own) } else { away }, amount }
    }

    /// The other side is left out; of a hole: what is in it is shown alone, or the rest again.
    pub fn flipped(self) -> Self {
        match self {
            Self::Plane { away, amount } => {
                Self::Plane { away: away.map(|own| -own), amount: 1.0 - amount }
            }
            Self::Hole { centre, amount, only, burns } => {
                Self::Hole { centre, amount, only: !only, burns }
            }
        }
    }

    /// What cuts a model in the box *low* to *high*; None when nothing is left out. *opened*: the
    /// share of its size that a hole has now.
    pub fn shape(&self, low: Place, high: Place, opened: f64) -> Option<Shape> {
        if self.amount() <= 0.0 {
            return None;
        }
        Some(match *self {
            Self::Plane { away, amount } => {
                let far = corners(low, high).map(|own| dot(away, own));
                let most = far.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let least = far.iter().copied().fold(f64::INFINITY, f64::min);
                let [x, y, z] = away.map(|own| -own);
                Shape::Plane([x, y, z, most - amount * (most - least)])
            }
            Self::Hole { centre, amount, only, burns } => {
                let diagonal = distance(low, high);
                let radius = amount * amount * diagonal;
                let burn = burns.then(|| Burn::of(diagonal, radius, opened));
                Shape::Hole { centre, radius: radius * opened, only, burn }
            }
        })
    }
}

/// What cuts one picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// A point stays when its place times the first three plus the fourth is not below 0.
    Plane([f64; 4]),
    /// The ball around *centre*; *only*: it alone is shown; *burn*: its edge burns. What is asked
    /// here about points leaves out how ragged that makes it.
    Hole { centre: Place, radius: f64, only: bool, burn: Option<Burn> },
}

impl Shape {
    pub fn burn(&self) -> Option<Burn> {
        match *self {
            Self::Plane(_) => None,
            Self::Hole { burn, .. } => burn,
        }
    }

    /// The hole that burns.
    pub fn burning(&self) -> Option<Hole> {
        match *self {
            Self::Hole { centre, radius, burn, .. } => {
                burn.map(|burn| Hole { centre, radius, burn })
            }
            Self::Plane(_) => None,
        }
    }

    /// How far a point is inside what stays; below 0: it is cut off.
    pub fn left(&self, point: Place) -> f64 {
        match *self {
            Self::Plane([x, y, z, w]) => dot([x, y, z], point) + w,
            Self::Hole { centre, radius, only, .. } => {
                let away = distance(point, centre) - radius;
                if only { -away } else { away }
            }
        }
    }

    /// The shares of the way from *a* to *b* at which it is cut, in rising order.
    fn crossings(&self, a: Place, b: Place) -> Vec<f64> {
        let inside = match *self {
            Self::Plane(_) => {
                let (here, there) = (self.left(a), self.left(b));
                vec![here / (here - there)].into_iter().filter(|own| own.is_finite()).collect()
            }
            Self::Hole { centre, radius, .. } => {
                let way: Place = std::array::from_fn(|axis| b[axis] - a[axis]);
                let start: Place = std::array::from_fn(|axis| a[axis] - centre[axis]);
                let (square, half) = (dot(way, way), dot(way, start));
                let under = half * half - square * (dot(start, start) - radius * radius);
                match square > 0.0 && under > 0.0 {
                    true => [-1.0, 1.0].map(|own| (own * under.sqrt() - half) / square).to_vec(),
                    false => Vec::new(),
                }
            }
        };
        inside.into_iter().filter(|own| *own > 0.0 && *own < 1.0).collect()
    }

    /// What it leaves of lines, each from one of the *ends* to the next.
    pub fn rest_of(&self, ends: &[[f32; 3]]) -> Vec<[f32; 3]> {
        let mut rest = Vec::with_capacity(ends.len());
        for [from, to] in ends.as_chunks::<2>().0 {
            let (a, b) = (from.map(f64::from), to.map(f64::from));
            let at = |share: f64| -> Place {
                std::array::from_fn(|axis| a[axis] + (b[axis] - a[axis]) * share)
            };
            let mut begins = 0.0;
            for ends in self.crossings(a, b).into_iter().chain([1.0]) {
                if self.left(at(0.5 * (begins + ends))) >= 0.0 {
                    rest.extend([begins, ends].map(|own| at(own).map(|own| own as f32)));
                }
                begins = ends;
            }
        }
        rest
    }

    /// The box around what is left of that one; None: all of it is gone.
    pub fn box_left(&self, [a, b, c, d, e, f]: [f64; 6]) -> Option<[f64; 6]> {
        let (low, high) = ([a, b, c], [d, e, f]);
        let around = |low: Place, high: Place| [low[0], low[1], low[2], high[0], high[1], high[2]];
        match *self {
            Self::Plane(_) => {
                let mut points: Vec<Place> =
                    corners(low, high).into_iter().filter(|&own| self.left(own) >= 0.0).collect();
                if points.is_empty() {
                    return None;
                }
                points.extend(self.outline(low, high).into_iter().flatten());
                let end = |most: fn(f64, f64) -> f64| {
                    points
                        .iter()
                        .copied()
                        .reduce(|one, two| std::array::from_fn(|axis| most(one[axis], two[axis])))
                };
                Some(around(end(f64::min)?, end(f64::max)?))
            }
            Self::Hole { centre, only: false, .. } => {
                let farthest = std::array::from_fn(|axis| {
                    let is_low = centre[axis] - low[axis] > high[axis] - centre[axis];
                    if is_low { low[axis] } else { high[axis] }
                });
                (self.left(farthest) >= 0.0).then(|| around(low, high))
            }
            Self::Hole { centre, radius, only: true, .. } => {
                let nearest =
                    std::array::from_fn(|axis| centre[axis].max(low[axis]).min(high[axis]));
                let ends = [0, 1, 2].map(|axis| {
                    let [least, most] = [centre[axis] - radius, centre[axis] + radius];
                    (low[axis].max(least), high[axis].min(most))
                });
                (self.left(nearest) >= 0.0)
                    .then(|| around(ends.map(|own| own.0), ends.map(|own| own.1)))
            }
        }
    }

    /// The lines around the plane where it goes through the box, to see where it is. None around
    /// a hole: its edge on the walls shows it.
    pub fn outline(&self, low: Place, high: Place) -> Vec<Line> {
        let Self::Plane([x, y, z, _]) = *self else { return Vec::new() };
        let all = corners(low, high);
        let mut points = Vec::new();
        for (number, &a) in all.iter().enumerate() {
            // Corners with one bit apart have an edge between them.
            for other in (number + 1..all.len()).filter(|own| (own ^ number).count_ones() == 1) {
                let b = all[other];
                let (here, there) = (self.left(a), self.left(b));
                if (here < 0.0) != (there < 0.0) {
                    points.push(between(a, b, here / (here - there)));
                }
            }
        }
        if points.len() < 3 {
            return Vec::new();
        }
        let many = points.len() as f64;
        let middle = [0, 1, 2].map(|axis| points.iter().map(|own| own[axis]).sum::<f64>() / many);
        let first = unit(minus(points[0], middle));
        let second = cross([x, y, z], first);
        let turn = |point: &Place| {
            let way = minus(*point, middle);
            dot(second, way).atan2(dot(first, way))
        };
        points.sort_by(|one, other| turn(one).total_cmp(&turn(other)));
        let next = points.iter().cycle().skip(1);
        points.iter().zip(next).map(|(&a, &b)| [a, b]).collect()
    }
}

/// What the shaders need of it; None: nothing is cut.
pub fn settings(shape: Option<&Shape>) -> Settings {
    let (mut plane, mut hole) = ([0.0, 0.0, 0.0, 1.0], [0.0; 4]);
    match shape {
        Some(Shape::Plane(own)) => plane = *own,
        Some(Shape::Hole { centre: [x, y, z], radius, only, .. }) => {
            hole = [*x, *y, *z, if *only { -radius } else { *radius }];
        }
        None => {}
    }
    let four = |own: [f64; 4]| Value::Floats(4, own.map(|own| own as f32).to_vec());
    vec![("u_slice".into(), four(plane)), ("u_hole".into(), four(hole))]
}

/// The bits of a corner's number say on which axis it is at the *high* end.
fn corners(low: Place, high: Place) -> [Place; 8] {
    std::array::from_fn(|at| [2, 1, 0].map(|bit| (at >> bit) & 1 == 1)).map(|is_high: [bool; 3]| {
        std::array::from_fn(|axis| if is_high[axis] { high[axis] } else { low[axis] })
    })
}

fn minus(a: Place, b: Place) -> Place {
    [0, 1, 2].map(|axis| a[axis] - b[axis])
}

fn between(a: Place, b: Place, share: f64) -> Place {
    [0, 1, 2].map(|axis| a[axis] + (b[axis] - a[axis]) * share)
}

fn distance(a: Place, b: Place) -> f64 {
    dot(minus(a, b), minus(a, b)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOW: Place = [0.0; 3];
    const HIGH: Place = [2.0, 4.0, 6.0];

    #[test]
    fn a_plane_leaves_out_as_much_as_the_slider_says() {
        let own = Cut::default().resized(0.25).shape(LOW, HIGH, 1.0).unwrap();
        assert_eq!(own, Shape::Plane([-0.0, -1.0, -0.0, 3.0]));
        assert!(own.left([1.0, 2.9, 1.0]) > 0.0 && own.left([1.0, 3.1, 1.0]) < 0.0);
        assert_eq!(own.outline(LOW, HIGH).len(), 4);
        assert_eq!(Cut::default().resized(0.0).shape(LOW, HIGH, 1.0), None);
    }

    #[test]
    fn a_standing_cut_opens_the_side_that_faces_the_camera() {
        let own = Cut::default().turned(Direction::Side, [-1.0, 0.0, 0.0]);
        assert_eq!(own, Cut::Plane { away: [-1.0, -0.0, -0.0], amount: FIRST_AMOUNT });
    }

    #[test]
    fn a_hole_and_what_is_in_it() {
        let hole = Cut::Hole { centre: LOW, amount: 0.5, only: false, burns: false };
        let near = hole.shape(LOW, HIGH, 1.0).unwrap().left([1.0, 0.0, 0.0]);
        assert_eq!(hole.flipped().shape(LOW, HIGH, 1.0).unwrap().left([1.0, 0.0, 0.0]), -near);
        assert!(near < 0.0 && hole.shape(LOW, HIGH, 1.0).unwrap().outline(LOW, HIGH).is_empty());
    }

    #[test]
    fn what_is_left_of_a_box() {
        let room = [0.0, 0.0, 0.0, 2.0, 4.0, 6.0];
        let above = |high| Shape::Plane([0.0, -1.0, 0.0, high]);
        assert_eq!(above(3.0).box_left(room), Some([0.0, 0.0, 0.0, 2.0, 3.0, 6.0]));
        assert_eq!((above(5.0).box_left(room), above(-1.0).box_left(room)), (Some(room), None));
        let ball = |radius, only| Shape::Hole { centre: LOW, radius, only, burn: None };
        assert_eq!(ball(1.0, true).box_left(room), Some([0.0, 0.0, 0.0, 1.0, 1.0, 1.0]));
        assert_eq!(
            (ball(1.0, false).box_left(room), ball(9.0, false).box_left(room)),
            (Some(room), None)
        );
    }

    #[test]
    fn lines_are_cut_too() {
        let line = [[-3.0_f32, 0.0, 0.0], [3.0, 0.0, 0.0]];
        let plane = Shape::Plane([1.0, 0.0, 0.0, 0.0]);
        assert_eq!(plane.rest_of(&line), [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0]]);
        let hole = Shape::Hole { centre: LOW, radius: 1.0, only: false, burn: None };
        let ends = hole.rest_of(&line).into_iter().map(|own| own[0]).collect::<Vec<_>>();
        assert_eq!(ends, [-3.0, -1.0, 1.0, 3.0]);
        let only = Shape::Hole { centre: LOW, radius: 1.0, only: true, burn: None };
        assert_eq!(only.rest_of(&line).len(), 2);
    }
}
