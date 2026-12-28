//! The room that a moving object needs over its whole loop, for the camera that frames it: the twin
//! of app/posed_extent.py. People and animals walk past and make its picture no smaller.
use std::collections::HashMap;

use anno_render::matrix::{Matrix, moved};

use crate::figure::{EACH, GONE, UNMOVED};

/// When it is looked at, as shares of the loop (`_loop_poses`); the beginning is in the model.
pub const MOMENTS: [f64; 3] = [0.25, 0.5, 0.75];

/// The bones of a corner and how much each moves it.
pub type Held = Vec<(usize, f64)>;

/// Ways to all sides: of a thing on a bone the outermost corners that way are enough.
fn ways() -> impl Iterator<Item = [f64; 3]> {
    (0..27)
        .filter(|&at| at != 13)
        .map(|at| [at % 3, at / 3 % 3, at / 9].map(|own| own as f64 - 1.0))
}

fn place(own: &[f32]) -> [f64; 3] {
    [0, 1, 2].map(|axis| f64::from(own[axis]))
}

/// Of those *corners* of all *numbers* the outermost on each bone.
fn outermost(
    numbers: &[f32],
    corners: impl Iterator<Item = u32>,
    held: impl Fn(usize) -> Held,
) -> Vec<(usize, Held)> {
    let ways: Vec<[f64; 3]> = ways().collect();
    let mut most: HashMap<usize, Vec<(f64, usize)>> = HashMap::new();
    let mut last = u32::MAX;
    for corner in corners {
        if corner == std::mem::replace(&mut last, corner) {
            continue;
        }
        let at = corner as usize;
        let own = held(at);
        let Some(&(bone, _)) = own.iter().max_by(|one, own| one.1.total_cmp(&own.1)) else {
            continue;
        };
        let point = place(&numbers[at * EACH..]);
        let all = most.entry(bone).or_insert_with(|| vec![(f64::NEG_INFINITY, 0); ways.len()]);
        for (way, own) in ways.iter().zip(all) {
            let out = way[0] * point[0] + way[1] * point[1] + way[2] * point[2];
            if out > own.0 {
                *own = (out, at);
            }
        }
    }
    let mut found: Vec<usize> = most.into_values().flatten().map(|own| own.1).collect();
    found.sort_unstable();
    found.dedup();
    found.into_iter().map(|at| (at, held(at))).collect()
}

/// Where they are in each of the *poses*. What stands still or is away then is left out.
pub fn swept(
    numbers: &[f32],
    corners: impl Iterator<Item = u32>,
    held: impl Fn(usize) -> Held,
    poses: &[Vec<Matrix>],
) -> Vec<[f32; 3]> {
    let mut found = Vec::new();
    for (at, held) in outermost(numbers, corners, held) {
        let point = place(&numbers[at * EACH..]);
        for bones in poses {
            let own = |bone: usize| bones.get(bone).copied().unwrap_or(GONE);
            if held.iter().any(|one| own(one.0) == GONE)
                || held.iter().all(|one| own(one.0) == UNMOVED)
            {
                continue;
            }
            let mut sum = [0.0; 3];
            for &(bone, weight) in &held {
                let one = moved(&own(bone), point);
                (0..3).for_each(|axis| sum[axis] += one[axis] * weight);
            }
            found.push(sum.map(|own| own as f32));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sail_that_turns_needs_room_to_both_sides() {
        let mut numbers = vec![0.0; 3 * EACH];
        numbers[EACH] = 4.0; // the tip of the sail
        numbers[2 * EACH] = 1.0; // nobody asks for this one
        let turned = {
            let mut own = UNMOVED;
            (own[0], own[10]) = (-1.0, -1.0);
            own
        };
        let poses = [vec![turned], vec![UNMOVED], vec![GONE]];
        let found = swept(&numbers, [0, 1, 1].into_iter(), |_| vec![(0, 1.0)], &poses);
        assert!(found.contains(&[-4.0, 0.0, 0.0]));
        assert!(!found.contains(&[4.0, 0.0, 0.0]) && !found.contains(&[-1.0, 0.0, 0.0]));
    }
}
