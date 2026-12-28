//! Window panes that burst when the wall around them breaks loose: small flat shards that fly out
//! of the frame, tumble fast and fall. How many there are and how they fly is the viewer's own;
//! where a pane is says the model (panes.rs of the app).
use std::f64::consts::TAU;

use crate::chips::{Chip, Kind};
use crate::debris::Bit;
use crate::shape::{Way, length};

pub const MOST: usize = 96; // shards of one show
const EACH: usize = 3; // of one place on a pane, at the most
// Shares of the building's diagonal, but never longer than the last:
const SIZE: [f64; 2] = [0.012, 0.03];
const LONGEST: f64 = 0.5;
const OUT: [f64; 2] = [0.06, 0.26]; // a second
const ASIDE: [f64; 2] = [-0.08, 0.08];
const UP: [f64; 2] = [-0.02, 0.12];
const PULL: f64 = 1.45;
const BOUNCE: f64 = 0.12;
const SPIN: [f64; 2] = [6.0, 16.0]; // radians a second
const LATE: f64 = 0.16; // seconds until the last of a wall's shards goes

/// A place on a pane, and the unit way out of its wall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pane {
    pub place: Way,
    pub out: Way,
}

/// So many of *all* the panes of a building, over all of it, that no more shards fly than there
/// may be, and how many of them come out of each.
pub fn chosen(all: usize) -> (usize, usize) {
    (all.div_ceil(MOST).max(1), (MOST / all.max(1)).clamp(1, EACH))
}

/// The shards of the *panes* that burst at the second *starts*, *each* so many, of the *kinds*
/// with those *numbers*, off a building of that *diagonal* that is taken apart, whose ground is
/// at 0. *chance*: 0 to 1.
pub fn thrown(
    panes: &[Pane],
    each: usize,
    (kinds, numbers): (&[Kind], &[usize]),
    (diagonal, starts): (f64, f64),
    chance: &mut impl FnMut() -> f64,
) -> Vec<Chip> {
    if numbers.is_empty() {
        return Vec::new();
    }
    let mut within = |[low, high]: [f64; 2]| low + (high - low) * chance();
    let mut found = Vec::with_capacity(panes.len() * each);
    for pane in panes.iter().flat_map(|own| std::iter::repeat_n(own, each)) {
        let [x, _, z] = pane.out;
        let [out, side, up] = [OUT, ASIDE, UP].map(|span| diagonal * within(span));
        let kind = numbers[(within([0.0, numbers.len() as f64]) as usize).min(numbers.len() - 1)];
        let size = (diagonal * within(SIZE)).min(LONGEST);
        let way = (pane.place[1] - 0.2 * size).max(0.0);
        let pull = PULL * diagonal;
        let (turn, tilt) = (TAU * within([0.0, 1.0]), within([-1.0, 1.0]));
        let level = (1.0 - tilt * tilt).sqrt();
        let bit = Bit {
            place: pane.place,
            push: [out * x - side * z, up, out * z + side * x],
            axis: [level * turn.cos(), tilt, level * turn.sin()],
            spin: within(SPIN),
            size,
            starts: starts + within([0.0, LATE]),
            falls: (up + (up * up + 2.0 * pull * way).sqrt()) / pull,
            rests: 0.5,
            pull: PULL,
            bounce: BOUNCE,
            late: within([0.0, 1.0]),
            stays: 1.0,
            back: 0.0,
            long: kinds[kind].long,
            middle: kinds[kind].middle,
        };
        found.push(Chip { kind, bit });
    }
    found
}

/// The corners of the shards of glass, three of each triangle, each shard 1 long: flat, with
/// sharp corners, seen from both sides.
pub fn shapes() -> Vec<Vec<[Way; 3]>> {
    const LIKE: [&[[f64; 2]]; 3] = [
        &[[-0.5, -0.12], [0.5, -0.05], [-0.18, 0.24]],
        &[[-0.5, 0.05], [-0.1, -0.2], [0.5, -0.02], [0.08, 0.22]],
        &[[-0.5, -0.02], [0.42, -0.3], [0.5, 0.2]],
    ];
    let one = |own: &[[f64; 2]]| {
        let corner = |at: usize| [own[at][0], own[at][1], 0.0];
        let front = (2..own.len()).map(|at| [corner(0), corner(at - 1), corner(at)]);
        front.flat_map(|own @ [a, b, c]| [own, [a, c, b]]).collect()
    };
    LIKE.into_iter().map(one).collect()
}

/// The unit way that a triangle of `shapes` looks.
pub fn looks([a, b, c]: &[Way; 3]) -> Way {
    let [u, v] = [b, c].map(|own| std::array::from_fn::<f64, 3, _>(|at| own[at] - a[at]));
    let up = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let long = length(up).max(1e-12);
    up.map(|own| own / long)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shards_fly_out_of_their_window_and_end_on_the_ground() {
        let pane = Pane { place: [3.0, 2.0, 0.0], out: [1.0, 0.0, 0.0] };
        let kinds = [Kind { long: 1.0, middle: [0.0; 3], is_tile: false }; 2];
        let mut own = 7_u64;
        let mut chance = || {
            own = own.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963);
            (own >> 11) as f64 / (1_u64 << 53) as f64
        };
        let found = thrown(&[pane], 40, (&kinds, &[1]), (10.0, 5.0), &mut chance);
        assert_eq!(found.len(), 40);
        for Chip { kind, bit } in &found {
            assert!(*kind == 1 && bit.push[0] > 0.0 && (5.0..5.2).contains(&bit.starts));
            let at = |seconds: f64| bit.stands(bit.starts + seconds, 10.0, 0.0);
            assert_eq!(at(0.0)[12..15], [3.0, 2.0, 0.0].map(|own: f64| own));
            let lies = at(bit.falls + 1.0);
            assert!(lies[12] > 3.0 && lies[13].abs() < 0.1, "{lies:?}");
            assert!((length(bit.axis) - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn there_are_never_too_many_of_them() {
        for all in [0, 1, 7, 48, 49, 3000] {
            let (step, each) = chosen(all);
            assert!(all.div_ceil(step) * each <= MOST, "{all}");
        }
        assert_eq!(chosen(2), (1, EACH));
        for own in shapes() {
            assert!(own.iter().all(|own| looks(own)[2].abs() > 0.999));
        }
    }
}
