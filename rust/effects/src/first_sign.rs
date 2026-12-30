//! The first sign that a show has been started: until the film camera has gone round the model and
//! stands where the show begins, seconds go by in which nothing would happen. So the building
//! trembles once, soon after the click, dust comes out of its cracks and its lamps flicker; then it
//! is calm again, and the show begins when it would have begun without that.
//!
//! OURS, all of it, with every number: no game does this.
use std::f64::consts::TAU;

use crate::shape::{Block, Pose, Way};

/// Seconds after the click: the ground begins to tremble, does it the most, and is calm again.
const COMES: f64 = 0.1;
const MOST: f64 = 0.5;
const OVER: f64 = 2.6;
/// The dust comes out when it trembles so hard.
pub const DUSTY: f64 = 0.5;
/// Out of so many places around the building, each between these shares of its height over the
/// ground, and only of what takes at least that share of its width or depth: of walls, not of trees,
/// chimneys or cranes.
const PLACES: usize = 12;
const UP: [f64; 2] = [0.06, 0.4];
const WIDE: f64 = 0.3;
/// It is over so many seconds before the show begins, however soon that is.
const BEFORE: f64 = 0.1;
const FADES: f64 = 0.3;
/// So far the top of the building goes to each side, a share of the building's size.
const SWAYS: f64 = 0.004;
/// So often a second, for a house whose size is HOUSE; what is larger is slower.
const OFTEN: f64 = 6.0;
const HOUSE: f64 = 10.0;
const SLOWEST: f64 = 2.5;

fn smooth(share: f64) -> f64 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// Where the dust comes out of a building on that *ground*, each with the number of its body: the
/// outermost point of its walls in each direction. *bodies*: the box of each, and the points on it.
pub fn cracks<'a>(
    bodies: impl IntoIterator<Item = (&'a Block, &'a [Way])>,
    whole: &Block,
    ground: f64,
) -> Vec<(usize, Way)> {
    let tall = whole.high[1] - ground;
    let ([x, _, z], [low, high]) = (whole.middle(), UP.map(|own| ground + own * tall));
    let long = |own: &Block, axis: usize| own.high[axis] - own.low[axis];
    let is_wide =
        |own: &Block| [0, 2].iter().any(|&axis| long(own, axis) >= WIDE * long(whole, axis));
    let mut found: [Option<(f64, usize, Way)>; PLACES] = [None; PLACES];
    for (body, (block, points)) in bodies.into_iter().enumerate() {
        if !is_wide(block) {
            continue;
        }
        for &point in points.iter().filter(|own| (low..=high).contains(&own[1])) {
            let (aside, ahead) = (point[0] - x, point[2] - z);
            let around = (ahead.atan2(aside) / TAU).rem_euclid(1.0);
            let place = &mut found[((around * PLACES as f64) as usize).min(PLACES - 1)];
            let far = aside.hypot(ahead);
            if place.is_none_or(|own| far > own.0) {
                *place = Some((far, body, point));
            }
        }
    }
    found.into_iter().flatten().map(|(_, body, point)| (body, point)).collect()
}

/// How hard it trembles so many *seconds* after the click, 0 to 1. *left*: the seconds until the
/// show begins, as far as one knows that.
pub fn strength(seconds: f64, left: f64) -> f64 {
    let comes = smooth((seconds - COMES) / (MOST - COMES));
    let goes = smooth((OVER - seconds) / (OVER - MOST));
    comes.min(goes) * smooth((left - BEFORE) / FADES)
}

/// The lamps flicker until so many seconds after it trembles the most.
const FLICKERS: f64 = 0.6;

/// The lamps flicker as before a show whose first piece goes at that second after the click.
pub fn breaks() -> f64 {
    MOST + FLICKERS
}

/// Let the pieces at rest sway as *hard* as that: not at the *ground*, and the higher the further.
pub fn sways(poses: &mut [Pose], blocks: &[Block], whole: &Block, seconds: f64, hard: f64) {
    let (size, ground) = (whole.diagonal(), whole.low[1]);
    let tall = whole.high[1] - ground;
    if hard <= 0.0 || tall <= 0.0 {
        return;
    }
    let often = (OFTEN * (HOUSE / size.max(HOUSE)).sqrt()).max(SLOWEST);
    let far = hard * SWAYS * size;
    // Two that are not a whole number of times apart: it is no pendulum.
    let along = [(TAU * often * seconds).sin(), 0.6 * (TAU * 1.37 * often * seconds).sin()];
    for (pose, block) in poses.iter_mut().zip(blocks) {
        let high = ((block.middle()[1] - ground) / tall).clamp(0.0, 1.0);
        pose.way[0] += far * high * along[0];
        pose.way[2] += far * high * along[1];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::HOME;

    const LONG: f64 = 7.0;

    #[test]
    fn it_is_seen_within_a_second_and_a_half_and_then_it_is_calm() {
        assert_eq!(strength(0.0, LONG), 0.0);
        let seen = (0..150).map(|at| 0.01 * f64::from(at)).find(|&at| strength(at, LONG) > DUSTY);
        assert!(seen.is_some_and(|at| at < 0.6), "{seen:?}");
        // The show that waits the shortest, "Swallowed by the ground" on a house, does so 0.8 s.
        let most = (0..80).map(|at| 0.01 * f64::from(at)).map(|at| strength(at, 0.8 - at));
        assert!(most.fold(0.0, f64::max) > DUSTY);
        assert_eq!(strength(MOST, LONG), 1.0);
        assert_eq!(strength(OVER, LONG - OVER), 0.0);
    }

    #[test]
    fn dust_comes_out_of_the_walls_and_not_out_of_the_ground_or_a_tree() {
        let block = |[x, z]: [f64; 2], wide: f64, low: f64, high: f64| Block {
            low: [x - wide, low, z - wide],
            high: [x + wide, high, z + wide],
        };
        let whole = block([0.0; 2], 10.0, -3.0, 10.0);
        let (slab, walls) = (block([0.0; 2], 10.0, -3.0, 0.1), block([0.0; 2], 6.0, 0.0, 10.0));
        let tree = block([9.0, 0.0], 0.5, 0.0, 5.0);
        let corners = |own: &Block, high: f64| -> Vec<Way> {
            let ends = [own.low, own.high];
            (0..4).map(|at| [ends[at & 1][0], high, ends[at >> 1][2]]).collect()
        };
        let mut on_walls = corners(&walls, 2.0);
        on_walls.extend(corners(&walls, 9.0));
        let (on_slab, on_tree) = (corners(&slab, 0.1), corners(&tree, 2.0));
        let all = [(&slab, &on_slab[..]), (&tree, &on_tree[..]), (&walls, &on_walls[..])];
        let own = cracks(all, &whole, 0.0);
        assert_eq!(own.len(), 4, "{own:?}");
        assert!(own.iter().all(|&(body, point)| body == 2 && point[1] == 2.0), "{own:?}");
    }

    #[test]
    fn it_never_reaches_into_a_show_that_begins_soon() {
        for begins in [0.0, 0.5, 1.0, 2.0] {
            assert_eq!(strength(begins, 0.0), 0.0);
            assert_eq!(strength(begins - BEFORE, BEFORE), 0.0);
        }
    }

    #[test]
    fn the_top_sways_the_foot_stands_and_nothing_comes_apart() {
        let block = |low: f64, high: f64| Block { low: [0.0, low, 0.0], high: [6.0, high, 6.0] };
        let (blocks, whole) =
            ([block(0.0, 0.0), block(0.0, 4.0), block(4.0, 8.0)], block(0.0, 8.0));
        let mut furthest = [0.0_f64; 3];
        for at in 0..200 {
            let mut poses = [HOME; 3];
            sways(&mut poses, &blocks, &whole, 0.01 * f64::from(at), 1.0);
            for (most, own) in furthest.iter_mut().zip(poses) {
                *most = most.max(own.way[0].abs());
                assert_eq!((own.way[1], own.angle, own.faded), (0.0, 0.0, 0.0));
            }
        }
        assert_eq!(furthest[0], 0.0);
        assert!(furthest[1] > 0.0 && furthest[2] > 2.0 * furthest[1], "{furthest:?}");
        assert!(furthest[2] < SWAYS * whole.diagonal(), "{furthest:?}");
        let mut still = [HOME; 3];
        sways(&mut still, &blocks, &whole, 0.3, 0.0);
        assert_eq!(still, [HOME; 3]);
    }
}
