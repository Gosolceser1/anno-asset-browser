//! Which pieces are flat, like a roof or a wall, and how they lie. The solver knows them as boxes,
//! in which a roof goes from corner to corner: by its box it would stand on its edge for ever.
use crate::shape::{Block, Way};

/// What is no slab but a little thing that nothing in a heap carries.
pub const LOOSE: Slab = Slab { normal: [0.0; 3], wide: -1.0 };
const FLAT: f64 = 0.55; // so many times as thick as it is wide at the most: hip roofs too
const KNOWN: usize = 12; // points: fewer tell nothing
/// From how far its points are from the middle, as a rule, to how wide it is.
const WIDE: f64 = 3.464_101_615_137_754_6; // the square root of 12

/// The way through a flat piece, one long, and how wide that is; below 0: only a chunk of it is
/// flat, which tips when it is alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slab {
    pub normal: Way,
    pub wide: f64,
}

/// What the piece with those *points* on it is if it is flat.
pub fn slab(points: &[Way]) -> Option<Slab> {
    if points.len() < KNOWN {
        return None;
    }
    let many = points.len() as f64;
    let middle: Way =
        std::array::from_fn(|axis| points.iter().map(|own| own[axis]).sum::<f64>() / many);
    let mut spread = [[0.0; 3]; 3];
    for own in points {
        for (a, row) in spread.iter_mut().enumerate() {
            for (b, value) in row.iter_mut().enumerate() {
                *value += (own[a] - middle[a]) * (own[b] - middle[b]) / many;
            }
        }
    }
    let ways = turned_straight(&mut spread);
    let mut order = [0, 1, 2];
    order.sort_by(|&a, &b| spread[a][a].total_cmp(&spread[b][b]));
    let [thick, wide] = [order[0], order[1]].map(|at| spread[at][at].max(0.0).sqrt() * WIDE);
    (thick < FLAT * wide)
        .then(|| Slab { normal: std::array::from_fn(|axis| ways[axis][order[0]]), wide })
}

/// The same of what fills its *block*.
pub fn flat(block: &Block) -> Option<Slab> {
    let side = |axis: usize| block.high[axis] - block.low[axis];
    let mut order = [0, 1, 2];
    order.sort_by(|&a, &b| side(a).total_cmp(&side(b)));
    let [thick, wide] = [order[0], order[1]];
    let normal = std::array::from_fn(|axis| if axis == thick { 1.0 } else { 0.0 });
    (side(thick) < FLAT * side(wide)).then(|| Slab { normal, wide: side(wide) })
}

/// Turn *own* so that only its diagonal is left (Jacobi); the columns are the ways of it.
fn turned_straight(own: &mut [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut ways = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for [a, b] in [[0, 1], [0, 2], [1, 2]].repeat(8) {
        if own[a][b].abs() < 1e-15 {
            continue;
        }
        let (sin, cos) = (0.5 * (2.0 * own[a][b]).atan2(own[b][b] - own[a][a])).sin_cos();
        for row in own.iter_mut().chain(&mut ways) {
            (row[a], row[b]) = (cos * row[a] - sin * row[b], sin * row[a] + cos * row[b]);
        }
        for at in 0..3 {
            let (one, two) = (own[a][at], own[b][at]);
            (own[a][at], own[b][at]) = (cos * one - sin * two, sin * one + cos * two);
        }
    }
    ways
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(at: impl Fn(f64, f64) -> Way) -> Vec<Way> {
        (0..64).map(|own| at(f64::from(own % 8), f64::from(own / 8))).collect()
    }

    #[test]
    fn a_roof_lies_as_it_slopes() {
        let own = slab(&grid(|x, z| [x, 0.5 * x, z])).expect("it is flat");
        let long = 1.25_f64.sqrt();
        let along = own.normal[0] / long + 0.5 * own.normal[1] / long;
        assert!(along.abs() < 1e-9 && own.normal[2].abs() < 1e-9, "{own:?}");
        assert!((own.wide - 8.0).abs() < 0.1, "{own:?}");
    }

    #[test]
    fn a_post_and_a_house_are_not_flat() {
        assert_eq!(slab(&grid(|x, z| [0.1 * (x % 2.0), x + 8.0 * z, 0.1 * (z % 2.0)])), None);
        assert_eq!(slab(&grid(|x, z| [x, 3.0 * ((x + z) % 2.0), z])), None);
        assert_eq!(slab(&[[0.0; 3]; 4]), None);
    }
}
