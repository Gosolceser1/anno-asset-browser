//! How far something that came to rest in the rubble hangs over what one sees of that. The graphics
//! card lets boxes fall onto boxes; what is in such a box seldom reaches its corners.
use crate::chunks::turned;
use crate::shape::{Block, Turn, Way, minus};

const NET: usize = 4; // squares a side under it: in each the highest point counts
const HOLDS: usize = 4; // of these squares one part in so many carries it

/// How far under the *block* the point is, straight down, when the block is there with that turn;
/// 0: it is in it, None: it is beside or over it.
fn under(block: &Block, (middle, turn): (Way, Turn), point: Way) -> Option<f64> {
    let [x, y, z, w] = turn;
    let back = [-x, -y, -z, w];
    let from = turned(minus(point, middle), back);
    let up = turned([0.0, 1.0, 0.0], back);
    let (mut enters, mut leaves) = (f64::NEG_INFINITY, f64::INFINITY);
    for axis in 0..3 {
        let half = 0.5 * (block.high[axis] - block.low[axis]);
        if up[axis].abs() < 1e-9 {
            if from[axis].abs() > half {
                return None;
            }
            continue;
        }
        let ends = [-half, half].map(|side| (side - from[axis]) / up[axis]);
        enters = enters.max(ends[0].min(ends[1]));
        leaves = leaves.min(ends[0].max(ends[1]));
    }
    (enters <= leaves && leaves >= 0.0).then(|| enters.max(0.0))
}

/// How much lower the *block*, *at* its middle with that turn, comes to rest on the points that
/// are *seen* and on the *ground*.
pub fn lower(block: &Block, at: (Way, Turn), seen: &[Way], ground: f64) -> f64 {
    let (middle, halves) = (at.0, block.halves(at.1));
    let mut nearest = [f64::INFINITY; NET * NET];
    for point in seen {
        let place = [0, 2].map(|axis| {
            (point[axis] - middle[axis] + halves[axis]) / (2.0 * halves[axis]).max(1e-9)
        });
        if place.iter().any(|own| !(0.0..1.0).contains(own)) {
            continue;
        }
        let Some(gap) = under(block, at, *point) else { continue };
        let [x, z] = place.map(|own| ((own * NET as f64) as usize).min(NET - 1));
        nearest[x + NET * z] = nearest[x + NET * z].min(gap);
    }
    let mut gaps: Vec<f64> = nearest.into_iter().filter(|gap| gap.is_finite()).collect();
    gaps.sort_by(f64::total_cmp);
    let over = (middle[1] - halves[1] - ground).max(0.0);
    gaps.get(gaps.len() / HOLDS).map_or(over, |gap| gap.min(over))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::{UNTURNED, about};

    #[test]
    fn it_sinks_onto_what_is_seen_and_never_under_the_ground() {
        let block = Block { low: [-1.0, -0.1, -1.0], high: [1.0, 0.1, 1.0] };
        let level = |high: f64| -> Vec<Way> {
            let spot = |at: usize| [(at % 8) as f64 / 4.0 - 0.9, high, (at / 8) as f64 / 4.0 - 0.9];
            (0..64).map(spot).collect()
        };
        let at = ([0.0, 2.0, 0.0], UNTURNED);
        assert!((lower(&block, at, &level(1.5), 0.0) - 0.4).abs() < 1e-9);
        // One tip that reaches it does not hold it up, and what lies on it does not either.
        let mut tip = level(1.5);
        tip.extend([[0.1, 1.9, 0.1], [0.0, 3.0, 0.0]]);
        assert!((lower(&block, at, &tip, 0.0) - 0.4).abs() < 1e-9);
        assert_eq!(lower(&block, at, &level(1.95), 0.0), 0.0);
        assert!((lower(&block, at, &[], 0.0) - 1.9).abs() < 1e-9);
        assert!((lower(&block, at, &level(-5.0), 1.0) - 0.9).abs() < 1e-9);
        // Upright it stands on its edge.
        let upright = (at.0, about([1.0, 0.0, 0.0], std::f64::consts::FRAC_PI_2));
        let below: Vec<Way> = (0..8).map(|own| [f64::from(own) / 4.0 - 0.9, 0.5, 0.0]).collect();
        assert!((lower(&block, upright, &below, 0.0) - 0.5).abs() < 1e-6);
    }
}
