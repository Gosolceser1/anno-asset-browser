//! What is worth looking at on a building, for the film camera: its tower or dome, a group of
//! people, lamps. All found from where these things are; the games name none of it:
//! app/subjects.py, where a fire counts as well, but nobody ever told it of one.
//!
//! The sizes are the viewer's own.
use std::collections::BTreeMap;

use crate::shape::{Block, Way, length, minus};

const PEOPLE: f64 = 0.8; // so much a group is worth, where a tower is worth 1,
const LAMPS: f64 = 0.5;
const CELLS: f64 = 24.0; // the building seen from above, in so many squares along its longer side
const LOOKED_AT: usize = 60_000; // so many of its triangles are enough for that
const BUILT: f64 = 0.1; // of its height: what is lower is ground
const HIGH: f64 = 0.72; // of its height: what reaches over this may be a tower,
const NARROW: f64 = 0.35; // when it is no more than this share of the building seen from above
const TOGETHER: f64 = 0.12; // of the building's diagonal: what is so near belongs to one group
const FEW: f64 = 3.0; // people from here on are a group; fewer are worth less

/// The place of the best of a building in the box *whole*. *triangles*: *many* of the building
/// without its people; *people*, *lamps*: where they are.
pub fn best(
    whole: &Block,
    triangles: impl Iterator<Item = [Way; 3]>,
    many: usize,
    people: &[Way],
    lamps: &[Way],
) -> Option<Way> {
    let near = TOGETHER * whole.diagonal();
    if near <= 0.0 {
        return None;
    }
    if let Some(found) = tower(whole, triangles.step_by((many / LOOKED_AT).max(1))) {
        return Some(found);
    }
    let mut best: Option<(f64, Way)> = None;
    for (points, worth, enough) in [(people, PEOPLE, FEW), (lamps, LAMPS, 1.0)] {
        // The largest group is worth the most of its kind.
        let Some(group) = largest(points, near) else { continue };
        let many = group.len() as f64;
        let worth = worth * (many / enough).min(1.0);
        if best.is_none_or(|(other, _)| worth > other) {
            let sum = |axis: usize| group.iter().map(|own| own[axis]).sum::<f64>();
            best = Some((worth, [0, 1, 2].map(|axis| sum(axis) / many)));
        }
    }
    best.map(|(_, place)| place)
}

/// The most of the *points* that are *near* the first one of their group.
fn largest(points: &[Way], near: f64) -> Option<Vec<Way>> {
    let mut groups: Vec<Vec<Way>> = Vec::new();
    for &point in points {
        let of = groups.iter_mut().find(|own| length(minus(own[0], point)) <= near);
        match of {
            Some(own) => own.push(point),
            None => groups.push(vec![point]),
        }
    }
    groups.into_iter().rev().max_by_key(Vec::len)
}

/// The middle of the narrow part of the building that reaches highest.
fn tower(whole: &Block, triangles: impl Iterator<Item = [Way; 3]>) -> Option<Way> {
    let ground = whole.low[1].max(whole.high[1].min(0.0));
    let high = whole.high[1] - ground;
    let cell = (whole.high[0] - whole.low[0]).max(whole.high[2] - whole.low[2]) / CELLS;
    if cell <= 0.0 || high <= 0.0 {
        return None;
    }
    let mut tops: BTreeMap<[i32; 2], f64> = BTreeMap::new();
    for corners in triangles {
        let at = [0, 2].map(|axis| {
            let middle = corners.iter().map(|own| own[axis]).sum::<f64>() / 3.0;
            ((middle - whole.low[axis]) / cell) as i32
        });
        let top = corners.iter().map(|own| own[1]).fold(ground, f64::max);
        let own = tops.entry(at).or_insert(top);
        *own = own.max(top);
    }
    let built = tops.values().filter(|&&top| top > ground + BUILT * high).count();
    let mut tall = tops;
    tall.retain(|_, top| *top > ground + HIGH * high);
    let (&first, &top) = tall.iter().max_by(|a, b| a.1.total_cmp(b.1))?;
    let (mut ends, mut seen) = (vec![first], Vec::new());
    while let Some(at) = ends.pop() {
        if tall.remove(&at).is_some() {
            seen.push(at);
            let beside = |own: i32| [-1, 0, 1].map(|by| own + by);
            ends.extend(beside(at[0]).iter().flat_map(|&x| beside(at[1]).map(|z| [x, z])));
        }
    }
    if seen.len() as f64 > NARROW * built as f64 {
        return None;
    }
    let middle = |place: usize, axis: usize| {
        let sum: f64 = seen.iter().map(|own| f64::from(own[place])).sum();
        whole.low[axis] + cell * (sum / seen.len() as f64 + 0.5)
    };
    let low = ground + HIGH * (top - ground);
    Some([middle(0, 0), (low + top) / 2.0, middle(1, 2)])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The roof of a building of 24 by 24, 10 high, or as high as *high* says.
    fn roof(high: impl Fn(f64, f64) -> f64) -> Vec<[Way; 3]> {
        let at = |own: usize| (f64::from(own as u32 % 24) + 0.5, f64::from(own as u32 / 24) + 0.5);
        (0..576).map(|own| at(own)).map(|(x, z)| [[x, high(x, z), z]; 3]).collect()
    }

    #[test]
    fn a_tower_comes_before_people_and_those_before_lamps() {
        let whole = Block { low: [0.0; 3], high: [24.0, 30.0, 24.0] };
        let look = |own: Vec<[Way; 3]>, people: &[Way], lamps: &[Way]| {
            best(&whole, own.into_iter(), 576, people, lamps)
        };
        let lamps = [[20.0, 5.0, 20.0]];
        let people = [[1.0, 0.0, 1.0], [2.0, 0.0, 1.0], [3.0, 0.0, 1.0], [23.0, 0.0, 1.0]];
        let towers = roof(|x, z| if x < 3.0 && z < 3.0 { 30.0 } else { 10.0 });
        let [x, y, z] = look(towers, &people, &lamps).unwrap();
        assert!((x - 1.5).abs() < 1e-9 && (z - 1.5).abs() < 1e-9 && y > 25.0);
        assert_eq!(look(roof(|_, _| 30.0), &people, &lamps), Some([2.0, 0.0, 1.0]));
        assert_eq!(look(roof(|_, _| 30.0), &people[..1], &lamps), Some(lamps[0]));
        assert_eq!(look(roof(|_, _| 30.0), &[], &[]), None);
    }
}
