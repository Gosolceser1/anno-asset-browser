//! Where on the model the edge of the burning hole lies: places for its flames. The twin of
//! app/burn_points.py, but all at once, in a thread of its own.
use std::collections::HashMap;
use std::ops::Range;

use anno_effects::shape::Way;
use anno_render::matrix::{cross, dot};
use anno_render::renderer::Walls;

use super::hole::{Hole, distance, minus};

const FINE: f64 = 0.10; // of the hole's radius: how closely the edge is followed
const COARSE: f64 = 0.20; // the same for what lies in the hole and burns away
const LITTLE: f32 = 1e-4;

/// The model as it stands now.
pub struct Solid {
    pub walls: Walls,
    /// Those of the bones, and how far each piece is from its place; None: all are at home.
    pub bones: Vec<[f32; 16]>,
    pub ways: Option<Vec<Way>>,
}

/// A triangle that is near.
#[derive(Clone, Copy, Debug)]
pub struct Triangle {
    pub corners: [Way; 3],
    pub uvs: [[f64; 2]; 3],
    pub material: usize,
    /// Joints put it there: it gets char, but no flames.
    pub moved: bool,
}

fn is_still(own: &[f32; 16]) -> bool {
    let whole = |at: usize| if at.is_multiple_of(5) { 1.0 } else { 0.0 };
    own.iter().enumerate().all(|(at, own)| (own - whole(at)).abs() < LITTLE)
}

/// Place and normal of each corner, and three of them for each triangle.
pub type Part = (Vec<([f32; 3], [f32; 3])>, Vec<u32>);

impl Solid {
    /// The walls of each material that is *wanted*, one block after the other.
    pub fn parts(&self, wanted: impl Fn(usize) -> bool) -> Vec<Part> {
        let still: Vec<bool> = self.bones.iter().map(is_still).collect();
        let own = &self.walls;
        let part = |(_, range): &(usize, Range<usize>)| {
            let mut numbers = HashMap::new();
            let (mut corners, mut list) = (Vec::new(), Vec::new());
            for &corner in &own.list[range.clone()] {
                let number = *numbers.entry(corner).or_insert_with(|| {
                    corners.push(self.with_normal(corner as usize, &still));
                    corners.len() as u32 - 1
                });
                list.push(number);
            }
            (corners, list)
        };
        own.blocks.iter().filter(|own| wanted(own.0)).map(part).collect()
    }

    /// The place of a corner now and which way it looks.
    fn with_normal(&self, number: usize, still: &[bool]) -> ([f32; 3], [f32; 3]) {
        let own = &self.walls;
        let looks = [0, 1, 2].map(|axis| own.numbers[number * own.each + 5 + axis]);
        let (place, moved) = self.corner(number, still);
        let place = place.map(|own| own as f32);
        if !moved {
            return (place, looks);
        }
        let shift = own.pieces.get(3 * number).map_or(0.0, |own| *own) as usize;
        let mut turned = [0.0_f32; 3];
        for part in 8..12 {
            let joint = own.numbers[number * own.each + part] as usize + shift;
            let weight = own.numbers[number * own.each + part + 4];
            let Some(bone) = self.bones.get(joint).filter(|_| weight > 0.0) else { continue };
            for (axis, turned) in turned.iter_mut().enumerate() {
                let along = |row: usize| looks[row] * bone[4 * row + axis];
                *turned += weight * (along(0) + along(1) + along(2));
            }
        }
        let long = turned.iter().map(|own| own * own).sum::<f32>().sqrt();
        (place, if long > 0.0 { turned.map(|own| own / long) } else { looks })
    }

    /// The triangles in the box *reach* around *centre*.
    pub fn near(&self, centre: Way, reach: Way) -> Vec<Triangle> {
        let still: Vec<bool> = self.bones.iter().map(is_still).collect();
        let (low, high) = (minus(centre, reach), [0, 1, 2].map(|at| centre[at] + reach[at]));
        let own = &self.walls;
        let mut found = Vec::new();
        for (material, range) in &own.blocks {
            for three in own.list[range.clone()].as_chunks::<3>().0 {
                let mut moved = false;
                let corners = [0, 1, 2].map(|at| {
                    let (place, moves) = self.corner(three[at] as usize, &still);
                    moved |= moves;
                    place
                });
                let is_beside = (0..3).any(|axis| {
                    corners.iter().all(|own| own[axis] < low[axis])
                        || corners.iter().all(|own| own[axis] > high[axis])
                });
                if is_beside || corners.iter().flatten().any(|own| !own.is_finite()) {
                    continue;
                }
                let uvs = [0, 1, 2].map(|at| {
                    let at = three[at] as usize * own.each;
                    [3, 4].map(|part| f64::from(own.numbers[at + part]))
                });
                found.push(Triangle { corners, uvs, material: *material, moved });
            }
        }
        found
    }

    /// Where a corner is now, and whether joints put it there.
    fn corner(&self, number: usize, still: &[bool]) -> (Way, bool) {
        let own = &self.walls;
        let at = number * own.each;
        let mut place = [0, 1, 2].map(|axis| f64::from(own.numbers[at + axis]));
        // Shift of its bones, share of the ground, number of its piece from 1.
        let more = own.pieces.get(3 * number..3 * number + 3);
        let mut moved = false;
        if own.each == 16 && !self.bones.is_empty() {
            let shift = more.map_or(0.0, |own| own[0]) as usize;
            let joints = [8, 9, 10, 11].map(|part| own.numbers[at + part] as usize + shift);
            let weights = [12, 13, 14, 15].map(|part| f64::from(own.numbers[at + part]));
            let is_moved = |(&joint, &weight): (&usize, &f64)| {
                weight > 0.0 && still.get(joint) == Some(&false)
            };
            moved = joints.iter().zip(&weights).any(is_moved);
            if moved {
                place = posed(place, joints, weights, &self.bones);
            }
        }
        let piece = more.map_or(0.0, |own| own[2]) as usize;
        let way = self.ways.as_ref().and_then(|own| own.get(piece.checked_sub(1)?));
        (way.map_or(place, |way| [0, 1, 2].map(|axis| place[axis] + way[axis])), moved)
    }
}

fn posed([x, y, z]: Way, joints: [usize; 4], weights: [f64; 4], bones: &[[f32; 16]]) -> Way {
    let whole: f64 = weights.iter().sum();
    let mut found = [0.0; 3];
    for (joint, weight) in joints.into_iter().zip(weights).filter(|own| own.1 > 0.0) {
        let Some(bone) = bones.get(joint) else { continue };
        for (axis, found) in found.iter_mut().enumerate() {
            let part = |at: usize| f64::from(bone[at + axis]);
            *found += (x * part(0) + y * part(4) + z * part(8) + part(12)) * weight / whole;
        }
    }
    found
}

/// The unit way in which the front of a triangle looks.
fn facing([a, b, c]: [Way; 3]) -> Way {
    let way = cross(minus(b, a), minus(c, a));
    let long = dot(way, way).sqrt();
    if long > 0.0 { way.map(|own| own / long) } else { [0.0, 1.0, 0.0] }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The hole has its edge there.
    Edge,
    /// It takes that away.
    Inside,
}

/// Tell *takes* the places on *triangles*: what each is, where, how its triangle looks and which
/// it is. It says whether it wants more that lie inside.
pub fn places(
    triangles: &[Triangle],
    hole: &Hole,
    mut takes: impl FnMut(Kind, Way, Way, &Triangle) -> bool,
) {
    let (fine, coarse, ragged) = (FINE * hole.radius, COARSE * hole.radius, hole.burn.ragged);
    let mut wants_inside = true;
    for own in triangles.iter().filter(|own| !own.moved) {
        let (mut waiting, looks) = (vec![own.corners], facing(own.corners));
        while let Some([mut a, mut b, mut c]) = waiting.pop() {
            let sides = [distance(a, b), distance(b, c), distance(c, a)];
            let longest = sides.into_iter().fold(0.0, f64::max);
            let middle = [0, 1, 2].map(|axis| (a[axis] + b[axis] + c[axis]) / 3.0);
            let away = distance(middle, hole.centre) - hole.radius;
            if away > longest + ragged {
                continue;
            }
            let is_inside = away < -longest - ragged;
            if is_inside && !wants_inside {
                continue;
            }
            if longest > if is_inside { coarse } else { fine } {
                // Its longest side in two: any triangle gets small and stays plump.
                if longest == sides[1] {
                    (a, b, c) = (b, c, a);
                } else if longest == sides[2] {
                    (a, b, c) = (c, a, b);
                }
                let half = [0, 1, 2].map(|axis| (a[axis] + b[axis]) * 0.5);
                waiting.extend([[a, half, c], [half, b, c]]);
                continue;
            }
            if is_inside {
                wants_inside &= takes(Kind::Inside, middle, looks, own);
                continue;
            }
            let [one, two, three] = [a, b, c].map(|own| hole.burnt_away(own));
            for (p, q, here, there) in [(a, b, one, two), (b, c, two, three)] {
                if (here < 0.0) != (there < 0.0) {
                    let share = here / (here - there);
                    let place = [0, 1, 2].map(|axis| p[axis] + (q[axis] - p[axis]) * share);
                    wants_inside &= takes(Kind::Edge, place, looks, own);
                    break;
                }
            }
        }
    }
}

/// Places picked so that no two are closer than *apart*, *most* at the most.
pub struct Spread {
    apart: f64,
    most: usize,
    pub many: usize,
    cells: HashMap<[i64; 3], Vec<Way>>,
}

impl Spread {
    pub fn new(apart: f64, most: usize) -> Self {
        Self { apart, most, many: 0, cells: HashMap::new() }
    }

    pub fn is_full(&self) -> bool {
        self.many >= self.most
    }

    pub fn offer(&mut self, point: Way) -> bool {
        if self.is_full() {
            return false;
        }
        let cell = point.map(|own| (own / self.apart).floor() as i64);
        let around = (0..27).map(|at| [at / 9 - 1, at / 3 % 3 - 1, at % 3 - 1]);
        for by in around {
            let there = self.cells.get(&[0, 1, 2].map(|axis| cell[axis] + by[axis]));
            if there.into_iter().flatten().any(|own| distance(*own, point) < self.apart) {
                return false;
            }
        }
        self.cells.entry(cell).or_default().push(point);
        self.many += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::edge::Burn;
    use super::*;

    #[test]
    fn the_edge_is_found_on_a_wall_and_what_is_in_the_hole() {
        let burn = Burn { ragged: 0.0, cell: 1.0, charred: 0.1 };
        let hole = Hole { centre: [0.0; 3], radius: 1.0, burn };
        let corners = [[-9.0, -9.0, 0.0], [9.0, -9.0, 0.0], [0.0, 9.0, 0.0]];
        let wall = Triangle { corners, uvs: [[0.0; 2]; 3], material: 0, moved: false };
        let (mut edge, mut inside) = (Spread::new(0.2, 100), 0);
        places(&[wall], &hole, |kind, place, looks, _| {
            assert_eq!(looks, [0.0, 0.0, 1.0]);
            match kind {
                Kind::Edge => {
                    assert!((distance(place, [0.0; 3]) - 1.0).abs() < 0.01);
                    edge.offer(place);
                }
                Kind::Inside => inside += 1,
            }
            true
        });
        assert!((18..=31).contains(&edge.many) && inside > 20, "{} {inside}", edge.many);
    }

    #[test]
    fn a_piece_that_went_away_takes_its_corners_along() {
        let walls = Walls {
            each: 8,
            numbers: [[0.0; 8], [1.0; 8], [2.0; 8]].concat(),
            pieces: [[0.0, 0.0, 1.0]; 3].concat(),
            list: vec![0, 1, 2],
            blocks: vec![(4, 0..3)],
        };
        let solid = Solid { walls, bones: Vec::new(), ways: Some(vec![[0.0, 5.0, 0.0]]) };
        let found = solid.near([1.0, 6.0, 1.0], [1.0; 3]);
        assert_eq!((found.len(), found[0].material), (1, 4));
        assert_eq!(found[0].corners[1], [1.0, 6.0, 1.0]);
        assert!(solid.near([1.0, 1.0, 1.0], [1.0; 3]).is_empty());
    }
}
