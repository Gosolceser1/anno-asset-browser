//! Strips: long, thin bits of a building, like the board at the edge of a roof (app/strips.py).
//! They reach far, but have hardly any surface; they go with what they lie against, also through
//! other strips.
use std::collections::BTreeMap;

use super::room::{Ends, between_middles, diagonal, first_least, gap, length, rounded, summed};

/// Of its part's surface: a bit with less is a strip.
const SURFACE: f64 = 0.015;
/// Of the large bits' surface: with less of it in others, the part is made of strips.
const SOLID: f64 = 0.2;
/// Of the strip's own length: with a wider gap it lies against nothing, unless it hardly sticks
/// out of the other's box.
const TOUCHES: f64 = 0.05;
const STICKS_OUT: f64 = 0.25;

/// The number of each strip among *bits*, and that of the solid bit it goes with; *sizes*: how
/// much surface each bit has. Only bits at least *least* across would go alone at all.
pub fn find(bits: &[Ends], sizes: &[f64], least: f64) -> BTreeMap<usize, usize> {
    let large: Vec<usize> =
        (0..bits.len()).filter(|&number| diagonal(&bits[number]) >= least).collect();
    let mut found = BTreeMap::new();
    if large.len() < 2 {
        return found;
    }
    let whole = summed(sizes.iter().copied());
    let (solid, mut left): (Vec<usize>, Vec<usize>) =
        large.iter().partition(|&&number| sizes[number] >= SURFACE * whole);
    let surface = |own: &[usize]| summed(own.iter().map(|&number| sizes[number]));
    if surface(&solid) < SOLID * surface(&large) {
        return found;
    }
    let mut new: Vec<(usize, usize)> = solid.iter().map(|&number| (number, number)).collect();
    left.sort_unstable();
    // A rail lies against its posts, and those against the wall.
    while !new.is_empty() && !left.is_empty() {
        let carriers = std::mem::take(&mut new);
        left.retain(|&number| {
            let own = &bits[number];
            let near = carriers.iter().filter(|(other, _)| lies_against(own, &bits[*other]));
            let next = first_least(near, |(other, _)| outside(own, &bits[*other]));
            new.extend(next.map(|&(_, carrier)| (number, carrier)));
            next.is_none()
        });
        found.extend(new.iter().copied());
    }
    found
}

/// How far *own* sticks out of the *other*, then how far their middles are apart.
fn outside(own: &Ends, other: &Ends) -> (f64, f64) {
    let out = length(std::array::from_fn(|axis| {
        (other[axis] - own[axis]).max(own[axis + 3] - other[axis + 3]).max(0.0)
    }));
    (rounded(out), between_middles(own, other))
}

fn lies_against(own: &Ends, other: &Ends) -> bool {
    let long = diagonal(own);
    gap(own, other) <= TOUCHES * long || outside(own, other).0 <= STICKS_OUT * long
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rail_goes_with_the_wall_behind_its_post() {
        let wall = [0.0, 0.0, 0.0, 10.0, 10.0, 1.0];
        let post = [10.0, 0.0, 0.0, 10.1, 10.0, 0.1];
        let rail = [10.1, 5.0, 0.0, 30.0, 5.1, 0.1];
        let far = [90.0, 0.0, 0.0, 90.1, 9.0, 0.1];
        let found = find(&[wall, post, rail, far], &[100.0, 0.5, 0.5, 0.5], 1.0);
        assert_eq!(found.into_iter().collect::<Vec<_>>(), [(1, 0), (2, 0)]);
    }
}
