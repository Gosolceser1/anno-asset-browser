//! Which bits break off a building, where and how fast: the rest of app/debris.py. Where each is
//! then says debris.rs. Which pieces fly and how large they are drawn is the viewer's own; all
//! sizes are shares of the building's diagonal.
use std::f64::consts::TAU;

use crate::debris::Bit;
use crate::falling::Contact;
use crate::shape::Way;
use crate::shards;

const LOOKS: usize = 3000; // triangles of a piece that are looked at
const KEPT: usize = 80; // of those at the seam
const LOW: f64 = 0.25; // of a piece's height: what is that low is at its seam
pub const FLOOR: f64 = 22.0; // how many a whole floor throws,
pub const PIECE: f64 = 3.0; // and a large piece that flies in
const MOST: usize = 160 + shards::MOST; // at one time
const SIZE: [f64; 2] = [0.012, 0.038]; // from end to end
const ASIDE: [f64; 2] = [-0.10, 0.10]; // a second
const RESTS: [f64; 2] = [0.35, 0.8]; // seconds they lie there
/// What breaks off a building that is taken apart stays there as its rubble. Of some of it, so
/// much, it comes loose only when all is quiet again, so many seconds later.
const LATER: f64 = 0.12;
const LATE: [f64; 2] = [0.5, 3.0];
const TILES: usize = 2; // times as often as all else a roof loses its tiles,
const SLIDES: f64 = 0.9; // one by one, so many seconds long
/// Seconds before a piece that is put in its place hits it: from then on the bits that belong to
/// its joint tremble on the ground and fly there.
pub const COMES: f64 = 1.3;
/// How the bits of a game fly: how fast out and up, a second, how fast they fall, a second and
/// second, their spin in radians a second, and how much of its speed one has left after it has
/// hit the ground.
pub struct Feel {
    out: [f64; 2],
    up: [f64; 2],
    pull: f64,
    spin: [f64; 2],
    bounce: f64,
}

/// The stones of Anno 117's collapsing building are heavy: they turn slowly and none jumps again.
pub const STONES: Feel =
    Feel { out: [0.10, 0.30], up: [0.03, 0.20], pull: 2.0, spin: [0.8, 2.5], bounce: 0.06 };
/// The planks, girders and bricks of a house of Anno 1800 are light: they fly high, tumble and
/// jump.
pub const TIMBER: Feel =
    Feel { out: [0.10, 0.38], up: [0.10, 0.38], pull: 1.45, spin: [4.0, 12.0], bounce: 0.32 };

/// A kind of bits: how long its model is from end to end, its middle, and whether it is a tile.
#[derive(Clone, Copy, Debug)]
pub struct Kind {
    pub long: f64,
    pub middle: Way,
    pub is_tile: bool,
}

#[derive(Clone)]
pub struct Chip {
    pub kind: usize,
    pub bit: Bit,
}

/// A wall at the seam of a piece: its corners, and the level unit way out of it.
pub struct Wall {
    corners: [Way; 3],
    out: [f64; 2],
}

/// The level unit way along which one looks at a triangle, None: it is no wall. Which of the two
/// sides is its outside is not said.
pub fn out_of(&[a, b, c]: &[Way; 3]) -> Option<[f64; 2]> {
    let across = (b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]);
    let up = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
    let deep = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let flat = across.hypot(deep);
    (flat >= 1e-12 && up.abs() <= 0.5 * flat).then_some([across / flat, deep / flat])
}

/// Some walls of the *triangles* low in the box from *low* to *high*.
pub fn seam(triangles: &[[Way; 3]], low: Way, high: Way) -> Vec<Wall> {
    let line = low[1] + LOW * (high[1] - low[1]);
    let [x, z] = [0, 2].map(|axis| 0.5 * (low[axis] + high[axis]));
    let wall = |&[a, b, c]: &[Way; 3]| {
        if a[1].min(b[1]).min(c[1]) > line {
            return None;
        }
        let [across, deep] = out_of(&[a, b, c])?;
        let away = across * (a[0] + b[0] + c[0] - 3.0 * x) + deep * (a[2] + b[2] + c[2] - 3.0 * z);
        let side = 1.0_f64.copysign(away);
        (away != 0.0).then_some(Wall { corners: [a, b, c], out: [across * side, deep * side] })
    };
    let step = (triangles.len() / LOOKS).max(1);
    let found: Vec<Wall> = triangles.iter().step_by(step).filter_map(wall).collect();
    let step = (found.len() / KEPT).max(1);
    found.into_iter().step_by(step).collect()
}

/// How many bits fly: *piece* for what is light, *floor* for all of the building.
pub fn many(piece: f64, floor: f64, share: f64) -> usize {
    (piece + (floor - piece) * share).round_ties_even().max(0.0) as usize
}

/// The numbers of those *kinds* that may fly, *fits* of a number, the tiles of a roof more often.
pub fn fitting(kinds: &[Kind], fits: impl Fn(usize) -> bool) -> Vec<usize> {
    let mut found: Vec<usize> = (0..kinds.len()).filter(|&own| fits(own)).collect();
    let tiles: Vec<usize> = found.iter().copied().filter(|&own| kinds[own].is_tile).collect();
    if !tiles.is_empty() {
        for _ in 0..TILES * found.len() / tiles.len() {
            found.extend(&tiles);
        }
    }
    found
}

/// With a solver contact its point and floor are already in scene units. Otherwise the pieces
/// stand at *height* and move by *under*, with the original ground at or below zero.
#[derive(Clone, Copy)]
pub struct Site {
    pub height: f64,
    pub under: Way,
    pub contact: Option<Contact>,
    pub diagonal: f64,
    pub starts: f64,
}

/// *count* bits off *walls*, each one of *numbers*, that of a kind. *stays*: they are the rubble
/// of a building that is taken apart. *chance*: 0 to 1.
pub fn thrown(
    walls: &[Wall],
    (kinds, numbers): (&[Kind], &[usize]),
    count: usize,
    site: Site,
    (feel, stays): (&Feel, bool),
    chance: &mut impl FnMut() -> f64,
) -> Vec<Chip> {
    if walls.is_empty() || numbers.is_empty() {
        return Vec::new();
    }
    let Site { height, under, diagonal, starts, contact } = site;
    let contact = contact.filter(|hit| {
        hit.point.into_iter().all(f64::is_finite)
            && hit.floor.is_finite()
            && hit.normal.into_iter().all(f64::is_finite)
            && hit.normal != [0.0; 3]
    });
    let one = |_| {
        let wall = &walls[one_of(walls.len(), chance)];
        let (a, b) = (chance(), chance());
        let shares = [a.min(b), (a - b).abs(), 1.0 - a.max(b)];
        let at = |axis: usize| {
            shares.iter().zip(&wall.corners).map(|(share, own)| share * own[axis]).sum::<f64>()
        };
        let (x, z) = (at(0), at(2));
        let [out, side, up] =
            [feel.out, ASIDE, feel.up].map(|span| diagonal * within(span, chance));
        let axis = [0; 3].map(|_| spread(chance) + 1e-6);
        let long = axis.iter().map(|own| own * own).sum::<f64>().sqrt();
        // Sample the wall even for a solver hit. Every later chip keeps its random draws.
        let (place, floor, [across, deep], up) = if let Some(hit) = contact {
            let [x, y, z] = hit.point;
            let [nx, ny, nz] = hit.normal;
            let flat = nx.hypot(nz);
            let outwards = if flat > 0.0 { [nx / flat, nz / flat] } else { wall.out };
            // At an overhang limit the rise so the push cannot point back into the surface.
            let rise = if ny < 0.0 { up.min(out * flat / -ny) } else { up };
            ([x, y.max(hit.floor), z], hit.floor, outwards, rise)
        } else {
            ([x + under[0], height + under[1], z + under[2]], height.min(0.0), wall.out, up)
        };
        let size = diagonal * (SIZE[0] + (SIZE[1] - SIZE[0]) * chance().powi(2));
        let way = (place[1] - floor - 0.2 * size).max(0.0);
        let pull = feel.pull * diagonal;
        let falls = (up + (up * up + 2.0 * pull * way).sqrt()) / pull;
        let kind = numbers[one_of(numbers.len(), chance)];
        let mut starts = starts;
        if stays && chance() < LATER {
            starts += within(LATE, chance);
        }
        let bit = Bit {
            place,
            push: [out * across - side * deep, up, out * deep + side * across],
            axis: axis.map(|own| own / long),
            spin: within(feel.spin, chance),
            size,
            starts,
            falls,
            rests: within(RESTS, chance),
            pull: feel.pull,
            bounce: feel.bounce,
            late: chance(),
            stays: f64::from(stays),
            back: 0.0,
            long: kinds[kind].long,
            middle: kinds[kind].middle,
        };
        Chip { kind, bit }
    };
    (0..count).map(one).collect()
}

/// *chips*, whose tiles do not all come loose at once.
pub fn one_by_one(
    mut chips: Vec<Chip>,
    kinds: &[Kind],
    chance: &mut impl FnMut() -> f64,
) -> Vec<Chip> {
    let tiles = chips.iter_mut().filter(|own| kinds[own.kind].is_tile);
    tiles.for_each(|own| own.bit.starts += SLIDES * chance());
    chips
}

/// *chips* that were thrown off a joint: now they come from there and go into it.
pub fn coming(mut chips: Vec<Chip>) -> Vec<Chip> {
    chips.iter_mut().for_each(|own| own.bit.back = 1.0);
    chips
}

/// Only those of *chips* that still are there at *clock*: with too many no more come.
pub fn left(chips: &mut Vec<Chip>, clock: f64) {
    chips.retain(|own| {
        let Bit { stays, back, starts, falls, rests, .. } = own.bit;
        stays != 0.0 || clock < starts + if back != 0.0 { 0.0 } else { falls + rests }
    });
    chips.truncate(MOST);
}

/// None of *chips* stays any more: they vanish as others do.
pub fn released(chips: &mut [Chip], clock: f64) {
    for own in chips.iter_mut().map(|own| &mut own.bit).filter(|own| own.stays != 0.0) {
        own.stays = 0.0;
        own.rests = (clock - own.starts - own.falls).max(0.0) + RESTS[1];
    }
}

fn one_of(count: usize, chance: &mut impl FnMut() -> f64) -> usize {
    ((chance() * count as f64) as usize).min(count - 1)
}

fn within([low, high]: [f64; 2], chance: &mut impl FnMut() -> f64) -> f64 {
    low + (high - low) * chance()
}

/// Around 0, as often far from it as in a normal distribution.
fn spread(chance: &mut impl FnMut() -> f64) -> f64 {
    (-2.0 * (1.0 - chance()).ln()).sqrt() * (TAU * chance()).cos()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dice() -> impl FnMut() -> f64 {
        let mut own = 7_u64;
        move || {
            own = own.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963);
            (own >> 11) as f64 / (1_u64 << 53) as f64
        }
    }

    const WALL: [Way; 3] = [[2.0, 0.0, -1.0], [2.0, 0.0, 1.0], [2.0, 4.0, 0.0]];

    #[test]
    fn contacts_keep_the_seed_and_launch_above_the_floor_away_from_the_obstacle() {
        let walls = seam(&[WALL], [-2.0, 0.0, -1.0], [2.0, 4.0, 1.0]);
        let kinds = [Kind { long: 1.0, middle: [0.0; 3], is_tile: false }];
        let hit =
            Contact { point: [-5.0, 7.0, 4.0], normal: [0.0, 0.0, -1.0], floor: 3.0, body: 2 };
        for feel in [&TIMBER, &STONES] {
            let launch = |contact| {
                let site = Site {
                    height: -1.0,
                    under: [3.0, 4.0, 5.0],
                    diagonal: 10.0,
                    starts: 1.0,
                    contact,
                };
                thrown(&walls, (&kinds, &[0]), 16, site, (feel, true), &mut dice())
            };
            let old = launch(None);
            assert_eq!(old.len(), 16);
            for bad in [
                Contact { normal: [0.0; 3], ..hit },
                Contact { point: [f64::NAN; 3], ..hit },
                Contact { floor: f64::INFINITY, ..hit },
            ] {
                for (a, b) in launch(Some(bad)).iter().zip(&old) {
                    assert_eq!(b.bit.place[..2], [5.0, 3.0]);
                    assert_eq!(a.bit.stands(1.1, 10.0, 0.0), b.bit.stands(1.1, 10.0, 0.0));
                }
            }
            for own in [
                hit,
                Contact { normal: [0.6, -0.8, 0.0], ..hit },
                Contact { normal: [0.0, -1.0, 0.0], ..hit },
                Contact { normal: [0.0, 1.0, 0.0], point: [1.0, 2.9, 3.0], ..hit },
            ] {
                let chips = launch(Some(own));
                assert_eq!(chips.len(), old.len());
                for (chip, other) in chips.iter().zip(&old) {
                    let bit = chip.bit;
                    let [x, y, z] = own.point;
                    assert_eq!(bit.place, [x, y.max(own.floor), z]);
                    assert_eq!(bit.starts, other.bit.starts);
                    assert_eq!(bit.axis, other.bit.axis);
                    assert_eq!(bit.size, other.bit.size);
                    let dot: f64 = bit.push.iter().zip(own.normal).map(|(v, n)| v * n).sum();
                    assert!(dot >= -1e-12 && bit.push[1] >= 0.0);
                    for step in 0..=10 {
                        let now = bit.starts + bit.falls * f64::from(step) / 10.0;
                        assert!(bit.stands(now, 10.0, 0.0)[13] >= own.floor - 1e-12);
                    }
                }
            }
        }
    }

    #[test]
    fn bits_fly_out_of_the_wall_and_vanish() {
        let floor = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
        let walls = seam(&[WALL, floor], [-2.0, 0.0, -1.0], [2.0, 4.0, 1.0]);
        assert_eq!(walls.len(), 1);
        assert_eq!(walls[0].out, [1.0, 0.0]);
        let kinds = [Kind { long: 1.0, middle: [0.0; 3], is_tile: false }];
        let site =
            Site { height: 0.0, under: [0.0; 3], contact: None, diagonal: 10.0, starts: 1.0 };
        let feel = (&STONES, false);
        let mut found = thrown(&walls, (&kinds, &[0]), 5, site, feel, &mut dice());
        assert!(found.iter().all(|own| own.bit.push[0] >= 1.0 && own.bit.place[0] == 2.0));
        left(&mut found, 1.0);
        assert_eq!(found.len(), 5);
        left(&mut found, 100.0);
        assert!(found.is_empty());
    }

    #[test]
    fn rubble_stays_until_it_is_released() {
        let walls = seam(&[WALL], [-2.0, 0.0, -1.0], [2.0, 4.0, 1.0]);
        let kinds = [Kind { long: 1.0, middle: [0.0; 3], is_tile: true }];
        let site =
            Site { height: 0.0, under: [0.0; 3], contact: None, diagonal: 10.0, starts: 0.0 };
        let feel = (&TIMBER, true);
        let mut found = thrown(&walls, (&kinds, &[0]), 2 * MOST, site, feel, &mut dice());
        left(&mut found, 50.0);
        assert_eq!(found.len(), MOST);
        released(&mut found, 50.0);
        left(&mut found, 50.5);
        assert_eq!(found.len(), MOST);
        left(&mut found, 51.0);
        assert!(found.is_empty());
        let tiles = [Kind { is_tile: false, ..kinds[0] }, kinds[0]];
        assert_eq!(fitting(&tiles, |_| true), [0, 1, 1, 1, 1, 1]);
        assert_eq!([many(PIECE, FLOOR, 0.0), many(PIECE, FLOOR, 1.0)], [3, 22]);
    }
}
