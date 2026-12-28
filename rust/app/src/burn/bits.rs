//! Bits that break off the edge of the burning hole and fall: the twin of app/burn_bits.py. Each
//! is a piece of the model itself, a small slab with the texture of the wall it was part of, from
//! the very place where it leaves a gap. It tumbles down, lands on what lies below, and crumbles.
use std::collections::BTreeSet;
use std::f64::consts::TAU;

use anno_effects::shape::Way;
use anno_render::bits::{self, FLOATS};
use anno_render::matrix::{cross, dot};

use super::fire::Chance;
use super::hole::{Hole, minus};
use super::points::Triangle;

const CORNERS: usize = 5; // of a bit
// Of the hole's radius:
const SIZES: [f64; 2] = [0.035, 0.10]; // from the middle to a corner, the smallest and the largest
const PUSH: f64 = 0.35; // how fast it leaves the wall, a second
/// A second and second.
pub const GRAVITY: f64 = 3.2;
const THICK: f64 = 0.25; // of its size
const SPIN: [f64; 2] = [1.5, 5.0]; // turns by so much a second (radians)
const RESTS: [f64; 2] = [0.5, 1.3]; // seconds it lies there while it crumbles

#[derive(Clone, Debug)]
pub struct Bit {
    material: usize,
    place: Way,
    facing: Way,
    /// Its corners from *place*, around *facing*.
    outline: [Way; CORNERS],
    /// Of the middle, then of the corners.
    uvs: [[f64; 2]; CORNERS + 1],
    size: f64,
    push: Way,
    axis: Way,
    spin: f64,
    /// Seconds after the hole was lit.
    pub starts: f64,
    rests: f64,
    floor: f64,
    /// Seconds until it lands.
    falls: f64,
}

/// Two unit ways across *way* and each other.
fn across(way: Way) -> [Way; 2] {
    let other = if way[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let first = cross(other, way);
    let long = dot(first, first).sqrt();
    let first = first.map(|own| own / long);
    [first, cross(way, first)]
}

/// The texture's place at *point* in the plane of a triangle; None: it has no area.
fn texture_at(own: &Triangle, point: Way) -> Option<[f64; 2]> {
    let [a, b, c] = own.corners;
    let (u, v, w) = (minus(b, a), minus(c, a), minus(point, a));
    let (uu, uv, vv, wu, wv) = (dot(u, u), dot(u, v), dot(v, v), dot(w, u), dot(w, v));
    let area = uu * vv - uv * uv;
    if area <= 1e-18 {
        return None;
    }
    let (second, third) = ((vv * wu - uv * wv) / area, (uu * wv - uv * wu) / area);
    let [p, q, r] = own.uvs;
    Some([0, 1].map(|at| p[at] + (q[at] - p[at]) * second + (r[at] - p[at]) * third))
}

/// A bit out of a triangle; None where its texture has no direction.
pub fn broken(
    place: Way,
    facing: Way,
    triangle: &Triangle,
    radius: f64,
    starts: f64,
    chance: &mut Chance,
) -> Option<Bit> {
    let size = radius * (SIZES[0] + (SIZES[1] - SIZES[0]) * chance.random().powf(1.5));
    let [right, up] = across(facing);
    let outline = std::array::from_fn(|number| {
        let turn = TAU * (number as f64 + chance.within(-0.3, 0.3)) / CORNERS as f64;
        let far = size * chance.within(0.6, 1.0);
        [0, 1, 2].map(|at| far * (turn.cos() * right[at] + turn.sin() * up[at]))
    });
    let mut uvs = [texture_at(triangle, place)?; CORNERS + 1];
    for (uv, way) in uvs[1..].iter_mut().zip(&outline) {
        *uv = texture_at(triangle, [0, 1, 2].map(|at| place[at] + way[at]))?;
    }
    let speed = radius * PUSH * chance.within(0.3, 1.0);
    let push = [
        facing[0] * speed + radius * chance.within(-0.1, 0.1),
        facing[1] * speed * 0.4,
        facing[2] * speed + radius * chance.within(-0.1, 0.1),
    ];
    // Any way at all: a sum of six is close to the bell of random.gauss.
    let mut any = || (0..6).map(|_| chance.within(-0.5, 0.5)).sum::<f64>() * 2.0_f64.sqrt() + 1e-6;
    let [axis, _] = across([any(), any(), any()]);
    Some(Bit {
        material: triangle.material,
        place,
        facing,
        outline,
        uvs,
        size,
        push,
        axis,
        spin: chance.within(SPIN[0], SPIN[1]),
        starts,
        rests: chance.within(RESTS[0], RESTS[1]),
        floor: f64::NEG_INFINITY,
        falls: 0.0,
    })
}

/// *bits* with what lies under each of them; *ground*: under what nothing is.
pub fn landed(mut bits: Vec<Bit>, triangles: &[Triangle], hole: &Hole, ground: f64) -> Vec<Bit> {
    let seconds = (2.0 / GRAVITY).sqrt(); // near enough, whatever it lands on
    let spot = |own: &Bit| [0, 2].map(|at| own.place[at] + own.push[at] * seconds);
    let spots: Vec<[f64; 2]> = bits.iter().map(spot).collect();
    bits.iter_mut().for_each(|own| own.floor = ground);
    for own in triangles.iter().filter(|own| !own.moved) {
        let [a, b, c] = own.corners;
        let area = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0]);
        if area.abs() < 1e-12 {
            continue; // upright: nothing lies on it
        }
        for (bit, &[x, z]) in bits.iter_mut().zip(&spots) {
            let second = ((x - a[0]) * (c[2] - a[2]) - (z - a[2]) * (c[0] - a[0])) / area;
            let third = ((b[0] - a[0]) * (z - a[2]) - (b[2] - a[2]) * (x - a[0])) / area;
            if second < 0.0 || third < 0.0 || second + third > 1.0 {
                continue;
            }
            let height = a[1] + (b[1] - a[1]) * second + (c[1] - a[1]) * third;
            let is_under = bit.floor < height && height < bit.place[1] - 2.0 * bit.size;
            if is_under && hole.burnt_away([x, height, z]) > 0.0 {
                bit.floor = height;
            }
        }
    }
    let falls = GRAVITY * hole.radius;
    for own in &mut bits {
        let way = (own.place[1] - own.floor).max(0.0);
        own.falls = (own.push[1] + (own.push[1].powi(2) + 2.0 * falls * way).sqrt()) / falls;
    }
    bits
}

impl Bit {
    /// The corners of its triangles as bits.vert reads them: from its middle, texture, normal, 1
    /// on what was inside the wall, 1 at its rim, and then what all have.
    fn corners(&self, to: &mut Vec<f32>) {
        let [behind, depth] = [1.0, self.size * THICK].map(|far| self.facing.map(|own| -own * far));
        let back = self.outline.map(|own| [0, 1, 2].map(|at| own[at] + depth[at]));
        let mut same: Vec<f64> = [self.place, self.axis, self.push].concat();
        same.extend([self.spin, self.starts, self.falls, self.rests, self.floor, self.size]);
        let mut corner = |at: Way, uv: [f64; 2], normal: Way, inner: f64, rim: f64| {
            let own = at.into_iter().chain(uv).chain(normal).chain([inner, rim]);
            to.extend(own.chain(same.iter().copied()).map(|own| own as f32));
        };
        for number in 0..CORNERS {
            let after = (number + 1) % CORNERS;
            let (here, there) = (self.outline[number], self.outline[after]);
            let (uv, uv_after) = (self.uvs[number + 1], self.uvs[after + 1]);
            corner([0.0; 3], self.uvs[0], self.facing, 0.0, 0.0);
            corner(here, uv, self.facing, 0.0, 1.0);
            corner(there, uv_after, self.facing, 0.0, 1.0);
            corner(depth, self.uvs[0], behind, 1.0, 0.0);
            corner(back[after], uv_after, behind, 1.0, 1.0);
            corner(back[number], uv, behind, 1.0, 1.0);
            let side = cross(minus(there, here), self.facing);
            let long = dot(side, side).sqrt();
            let side = if long > 0.0 { side.map(|own| own / long) } else { side };
            for (at, uv) in [
                (here, uv),
                (back[number], uv),
                (back[after], uv_after),
                (here, uv),
                (back[after], uv_after),
                (there, uv_after),
            ] {
                corner(at, uv, side, 1.0, 1.0);
            }
        }
    }
}

/// All of them for the card.
pub fn drawn(all: &[Bit]) -> bits::Bits {
    let mut found = bits::Bits::default();
    let materials: BTreeSet<usize> = all.iter().map(|own| own.material).collect();
    for material in materials {
        let first = found.numbers.len() / FLOATS;
        let of = all.iter().filter(|own| own.material == material);
        of.for_each(|own| own.corners(&mut found.numbers));
        let many = found.numbers.len() / FLOATS - first;
        found.runs.push((material, first as i32, many as i32));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::super::edge::Burn;
    use super::*;

    fn triangle(corners: [Way; 3]) -> Triangle {
        let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
        Triangle { corners, uvs, material: 3, moved: false }
    }

    #[test]
    fn a_bit_falls_onto_what_lies_below() {
        let burn = Burn { ragged: 0.0, cell: 1.0, charred: 0.1 };
        let hole = Hole { centre: [0.0, 8.0, 0.0], radius: 1.0, burn };
        let wall = triangle([[0.0, 7.0, 0.0], [2.0, 7.0, 0.0], [0.0, 9.0, 0.0]]);
        let floor = triangle([[-20.0, 2.0, -20.0], [20.0, 2.0, -20.0], [0.0, 2.0, 30.0]]);
        let (place, mut chance) = ([0.2, 7.5, 0.0], Chance::new());
        let own = broken(place, [0.0, 0.0, 1.0], &wall, 1.0, 1.0, &mut chance).unwrap();
        assert!((own.uvs[0][0] - 0.1).abs() < 1e-12 && (own.uvs[0][1] - 0.25).abs() < 1e-12);
        let found = landed(vec![own], &[wall, floor], &hole, 0.0);
        assert_eq!(found[0].floor, 2.0);
        assert!((1.5..2.2).contains(&found[0].falls), "{}", found[0].falls);
        let drawn = drawn(&found);
        assert_eq!(drawn.runs, [(3, 0, 60)]);
        assert_eq!(drawn.numbers.len(), 60 * FLOATS);
    }
}
