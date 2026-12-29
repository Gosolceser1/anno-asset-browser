//! What a shot at a building meets first: points on its real walls, not on the boxes around its
//! pieces, which are mostly air where a wall is round or has a yard behind it: app/targets.py.
use std::collections::HashMap;

use crate::scene::chance;
use crate::shape::{Block, Way, length, minus};
use crate::weights::in_turn;

const MOST: usize = 6000; // points on a model, at the most
const CLOSER: usize = 4; // times as many where each small thing has its own
const SIDE: [usize; 2] = [3, 16]; // so many to a side of a box: with many boxes, and with few
const CLOSE: f64 = 0.03; // of the model's size: what is so near to a shot is in its way
/// Where on a triangle the first are.
const CORNERS: [[f64; 2]; 3] = [[1.0 / 3.0, 1.0 / 3.0], [0.6, 0.2], [0.2, 0.6]];

/// Where on a triangle that point is: the further ones lie evenly, however many there are.
fn spot(number: usize) -> [f64; 2] {
    if let Some(&own) = CORNERS.get(number) {
        return own;
    }
    let [s, t] = [0.754877666, 0.569840291].map(|step| (0.5 + number as f64 * step) % 1.0);
    if s + t > 1.0 { [1.0 - s, 1.0 - t] } else { [s, t] }
}

/// The points of each of so many *pieces* on the triangles of a model; *piece_of*: of each
/// triangle, a larger number for none. The larger ones have more.
pub fn on_walls(
    pieces: usize,
    piece_of: &[usize],
    triangle: impl Fn(usize) -> [Way; 3],
) -> Vec<Vec<Way>> {
    spread(MOST, pieces, piece_of, triangle)
}

/// The same with the points of each small thing apart from those of its piece: *number_of* is of
/// each triangle the piece, or the thing after all pieces, of so *many* together.
pub fn on_each(
    many: usize,
    number_of: &[usize],
    triangle: impl Fn(usize) -> [Way; 3],
) -> Vec<Vec<Way>> {
    spread(CLOSER * MOST, many, number_of, triangle)
}

fn spread(
    most: usize,
    pieces: usize,
    piece_of: &[usize],
    triangle: impl Fn(usize) -> [Way; 3],
) -> Vec<Vec<Way>> {
    let known = || (0..piece_of.len()).filter(|&number| piece_of[number] < pieces);
    let step = (known().count() / (8 * most)).max(1);
    let own = known().step_by(step);
    let sizes: Vec<(f64, usize, [Way; 3])> = own
        .map(|number| {
            let [a, b, c] = triangle(number);
            let (u, v) = (minus(b, a), minus(c, a));
            let across =
                [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            (0.5 * length(across), piece_of[number], [a, u, v])
        })
        .collect();
    let whole: f64 = sizes.iter().map(|own| own.0).sum();
    let whole = if whole == 0.0 { 1.0 } else { whole };
    let (mut found, mut wanted) = (vec![Vec::new(); pieces], 0.0_f64);
    for (area, piece, [a, u, v]) in sizes {
        wanted += most as f64 * area / whole;
        for [s, t] in (0..wanted as usize).map(spot) {
            found[piece].push(std::array::from_fn(|axis| a[axis] + s * u[axis] + t * v[axis]));
        }
        wanted -= wanted.trunc();
    }
    found
}

/// The same on the sides and the top of the *blocks*, for a model whose walls are not known.
pub fn on_boxes(blocks: &[Block]) -> Vec<Vec<Way>> {
    let each = (MOST as f64 / 5.0 / blocks.len().max(1) as f64).sqrt() as usize;
    let each = each.clamp(SIDE[0], SIDE[1]);
    let on = |block: &Block| {
        let mut own = Vec::with_capacity(5 * each * each);
        let ([left, foot, front], [right, top, back]) = (block.low, block.high);
        for i in 0..each {
            for j in 0..each {
                let [s, t] = [i, j].map(|at| (at as f64 + 0.5) / each as f64);
                let (x, y) = (left + s * (right - left), foot + t * (top - foot));
                let (z, over) = (front + s * (back - front), front + t * (back - front));
                own.extend([[x, y, front], [x, y, back], [left, y, z], [right, y, z]]);
                own.push([x, top, over]);
            }
        }
        own
    };
    blocks.iter().map(on).collect()
}

/// A point that a shot can meet: how far aside and how high up it is seen, and whose it is.
#[derive(Clone, Copy)]
struct Seen {
    u: f64,
    v: f64,
    number: usize,
    point: Way,
}

/// The building as a shot sees it that comes the unit *way*.
pub struct Sight(Vec<Seen>);

impl Sight {
    /// *points*: of each number; *size*: of the model.
    pub fn new(points: &[Vec<Way>], way: Way, size: f64) -> Self {
        let near = (CLOSE * size).max(1e-6);
        let flat = way[0].hypot(way[2]);
        let flat = if flat == 0.0 { 1.0 } else { flat };
        let side = [way[2] / flat, 0.0, -way[0] / flat];
        let up = [way[1] * side[2], way[2] * side[0] - way[0] * side[2], -way[1] * side[0]];
        let along = |a: Way, b: Way| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let (mut first, mut placed) = (HashMap::new(), Vec::new());
        for (number, own) in points.iter().enumerate() {
            for &point in own {
                let (u, v, deep) = (along(point, side), along(point, up), along(point, way));
                let cell = [(u / near).floor() as i64, (v / near).floor() as i64];
                let there = first.entry(cell).or_insert(f64::INFINITY);
                *there = there.min(deep);
                placed.push((Seen { u, v, number, point }, deep, cell));
            }
        }
        // How deep the first thing in the way to that cell is.
        let before = |[x, y]: [i64; 2]| {
            let around = (-1..=1).flat_map(|i| (-1..=1).map(move |j| [x + i, y + j]));
            around.filter_map(|cell| first.get(&cell).copied()).fold(f64::INFINITY, f64::min)
        };
        let seen = placed.into_iter().filter(|&(_, deep, cell)| deep <= before(cell) + near);
        Self(seen.map(|own| own.0).collect())
    }

    /// The seen point of that *number* over the height *high* that is nearest to the middle of
    /// those, None when nothing of it is seen.
    pub fn middle_of(&self, number: usize, high: f64) -> Option<Way> {
        let own = || self.0.iter().filter(|own| own.number == number && own.point[1] >= high);
        let many = own().count() as f64;
        let u = own().map(|own| own.u).sum::<f64>() / many;
        let v = own().map(|own| own.v).sum::<f64>() / many;
        let far = |own: &Seen| (own.u - u).hypot(own.v - v);
        own().reduce(|a, b| if far(b) < far(a) { b } else { a }).map(|own| own.point)
    }

    /// *count* seen points over the height *high* and whose they are, from one side to the other,
    /// by chance how high up.
    pub fn spread(&self, count: usize, high: f64) -> Vec<(usize, Way)> {
        let mut own: Vec<Seen> =
            self.0.iter().copied().filter(|own| own.point[1] >= high).collect();
        if own.is_empty() {
            return Vec::new();
        }
        own.sort_by(|a, b| {
            let then = a.number.cmp(&b.number);
            in_turn(&[a.u, a.v], &[b.u, b.v])
                .then(then)
                .then(in_turn(&[a.point[0], a.point[1]], &[b.point[0], b.point[1]]))
                .then(a.point[2].total_cmp(&b.point[2]))
        });
        let one = |turn: usize| {
            let part = &own[turn * own.len() / count..(turn + 1) * own.len() / count];
            let part = if part.is_empty() { &own[..] } else { part };
            let at = (chance(turn as f64, 4.0) * part.len() as f64) as usize % part.len();
            (part[at].number, part[at].point)
        };
        (0..count).map(one).collect()
    }
}

/// The unit way of what comes from *toward* (x, z) and falls at that *angle*.
pub fn way_down(toward: [f64; 2], angle: f64) -> Way {
    [-toward[0] * angle.cos(), -angle.sin(), -toward[1] * angle.cos()]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A wall with a long rope at it: with the rope's points among its own it would seem to be as
    /// long as that.
    #[test]
    fn a_small_thing_has_its_own_points() {
        let wall = |at: f64| [[at, 0.0, 0.0], [at + 1.0, 0.0, 0.0], [at, 1.0, 0.0]];
        let rope = [[0.0, 1.0, 0.0], [9.0, 1.0, 0.0], [9.0, 1.1, 0.0]];
        let all = [wall(0.0), wall(0.5), rope];
        let long = |own: &[Way]| own.iter().map(|own| own[0]).fold(0.0, f64::max);
        let together = on_walls(1, &[0, 0, 0], |at| all[at]);
        assert!(long(&together[0]) > 8.0);
        let each = on_each(2, &[0, 0, 1], |at| all[at]);
        assert!(long(&each[0]) <= 1.5 && long(&each[1]) > 8.0);
        let many = |own: &[Vec<Way>]| own.iter().map(Vec::len).sum::<usize>();
        assert!(many(&each) > 3 * many(&together), "{} {}", many(&each), many(&together));
        // Whoever belongs to no piece has none.
        assert_eq!(on_each(1, &[0, 0, usize::MAX], |at| all[at]).len(), 1);
    }
}
