//! How each floor of the Layers view bursts into its pieces: the floors go up, and there the
//! pieces fly off them to all sides (app/floor_fronts.py, `of` of app/tumbling.py). The game's
//! files have many windows, doors, columns, plants and trims as pieces of their own. The tiny
//! ones stay on their wall or roof, and so do the people of a crowd. The others fly: those on the
//! outside out, those inside rather up, or they would go through the walls. How far they fly,
//! and what is outside, is the viewer's choice, not a game rule.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::f64::consts::TAU;

use super::STILL;
use super::layers::Grouping;
use super::spread::at;
use crate::cutting::room::{
    Ends, area, around, diagonal, first_least, first_most, gap, length, middle, summed,
};
use crate::cutting::split::Split;
use crate::turning::{Point, Spin};

/// Of the way from the middle of a floor to its walls.
const OUTSIDE: f64 = 0.8;
/// Of the side of a square as large as floor and building: how far they fly,
const OUT: f64 = 0.85;
/// and by how much of that they differ, or it would look like a grid.
const UNEVEN: f64 = 0.35;
/// Of `OUT`: how far up or down go those at the top or foot of a floor,
const UP: f64 = 0.3;
/// and how far up all of the roof do, the lower floors less: a ball.
const LOFT: f64 = 0.55;
/// Of `OUT`: how those inside fly,
const INSIDE_UP: f64 = 0.35;
const INSIDE_OUT: f64 = 0.4;
/// and how much of it more those of the roof: no wall is in their way.
const ROOF_OUT: f64 = 1.1;
/// Of `OUT`: how far a window flies on from its wall, which flies too.
const FURTHER: f64 = 0.6;
/// Of the building's diagonal: what is smaller stays on what it is on.
const CONFETTI: f64 = 0.06;
/// Of `OUT`: between houses side by side; more, and each blast looks small.
const ROOM: f64 = 0.45;
/// Spreads the numbers evenly.
const GOLDEN: f64 = 0.618034;

/// Radians the smallest turn,
const MOST: f64 = 1.15;
/// and how much less the larger ones do: per diagonal of the building,
const HEAVY: f64 = 7.0;
/// by how much of that they differ,
const TURNS_UNEVEN: f64 = 0.5;
/// and how far the line they turn about is off the level across their way.
const ASKEW: f64 = 0.6;

/// What stays of a floor, and what is or ends up furthest out to each side of all that flies off
/// it, with its whole way.
#[derive(Clone, Debug)]
pub struct Cloud {
    pub stays: usize,
    pub outermost: Vec<(Ends, Point)>,
}

#[derive(Clone, Debug, Default)]
pub struct Fronts {
    /// Of a piece its way off its floor.
    pub ways: BTreeMap<usize, Point>,
    /// Of a small thing its piece, and its way off that.
    pub things: BTreeMap<usize, (usize, Point)>,
    /// For each part, the boxes of its floors with room for all that.
    pub reach: Vec<Vec<Ends>>,
    pub clouds: Vec<Cloud>,
    /// Of a tiny piece the large one that it flies along with.
    pub rides: BTreeMap<usize, usize>,
}

/// Those of the floors of *group*.
pub fn of(split: &Split, group: &Grouping) -> Fronts {
    let mut found = Fronts::default();
    let first = split.boxes.len();
    let mut on: HashMap<usize, Vec<usize>> = HashMap::new();
    for (number, thing) in split.things.iter().enumerate() {
        on.entry(thing.piece).or_default().push(first + number);
    }
    for (part, units) in group.units.iter().enumerate() {
        found.reach.push(Vec::new());
        let (Some(building), false) = (around(&group.boxes[part]), group.ground[part]) else {
            continue;
        };
        let (house, tiny) = (side(&building), CONFETTI * diagonal(&building));
        for (floor, unit) in units.iter().enumerate() {
            let loft = LOFT * floor as f64 / units.len().saturating_sub(1).max(1) as f64;
            let ring = &group.boxes[part][floor];
            let far = OUT * 0.5 * (side(ring) + house);
            let before = found.ways.len() + found.things.len();
            // The largest piece stays, or nothing would show where the floor was.
            let Some(stays) = first_most(unit.iter().copied(), |&own| area(&split.boxes[own]))
            else {
                continue;
            };
            let is_large = |own: usize| own == stays || diagonal(&split.boxes[own]) >= tiny;
            for &piece in unit.iter().filter(|&&piece| piece != stays && is_large(piece)) {
                found.ways.insert(piece, way(&split.boxes[piece], ring, far, piece, loft));
            }
            for &piece in unit {
                if piece != stays && !found.ways.contains_key(&piece) {
                    let own = &split.boxes[piece];
                    let beside = |&other: &usize| {
                        let other = &split.boxes[other];
                        (gap(own, other), diagonal(other))
                    };
                    let large = unit.iter().copied().filter(|&other| is_large(other));
                    let beside = first_least(large, beside);
                    let rides = beside.and_then(|own| Some((own, *found.ways.get(&own)?)));
                    if let Some((beside, own_way)) = rides {
                        found.ways.insert(piece, own_way);
                        found.rides.insert(piece, beside);
                    }
                }
                // It goes on from there.
                let far = if found.ways.contains_key(&piece) { far * FURTHER } else { far };
                for &thing in on.get(&piece).into_iter().flatten() {
                    let own = &split.things[thing - first].room;
                    if diagonal(own) >= tiny && !split.people.contains(&thing) {
                        found.things.insert(thing, (piece, way(own, ring, far, thing, loft)));
                    }
                }
            }
            let flies = found.ways.len() + found.things.len() > before;
            if flies {
                let outermost = outermost(&flown(split, unit, &on, &found));
                found.clouds.push(Cloud { stays, outermost });
            }
            let wide = if flies { ROOM * far } else { 0.0 };
            found.reach[part].push([
                ring[0] - wide,
                ring[1],
                ring[2] - wide,
                ring[3] + wide,
                ring[4],
                ring[5] + wide,
            ]);
        }
    }
    found
}

/// The pieces of *unit* and what is on them, each with its whole way.
fn flown(
    split: &Split,
    unit: &[usize],
    on: &HashMap<usize, Vec<usize>>,
    found: &Fronts,
) -> Vec<(Ends, Point)> {
    let mut all = Vec::new();
    for piece in unit {
        let first = found.ways.get(piece).copied().unwrap_or(STILL);
        all.push((split.boxes[*piece], first));
        for thing in on.get(piece).into_iter().flatten() {
            let own = found.things.get(thing).map_or(STILL, |own| own.1);
            let way = std::array::from_fn(|axis| first[axis] + own[axis]);
            all.push((split.things[thing - split.boxes.len()].room, way));
        }
    }
    all
}

/// Those that are furthest out to one side or corner, at home or in the end: the camera only
/// looks at these.
fn outermost(flown: &[(Ends, Point)]) -> Vec<(Ends, Point)> {
    let mut found = BTreeSet::new();
    let homes: Vec<Ends> = flown.iter().map(|own| own.0).collect();
    let ends: Vec<Ends> = flown.iter().map(|own| at(&own.0, own.1)).collect();
    for boxes in [homes, ends] {
        for sides in (0..27).filter(|&number| number != 13) {
            let sides = [sides / 9 - 1, sides / 3 % 3 - 1, sides % 3 - 1];
            let far = |&number: &usize| {
                summed((0..3).map(|axis| {
                    let end = if sides[axis] > 0 { axis + 3 } else { axis };
                    f64::from(sides[axis]) * boxes[number][end]
                }))
            };
            found.extend(first_most(0..boxes.len(), far));
        }
    }
    found.into_iter().map(|number| flown[number]).collect()
}

/// The side of a square on the ground that is as large.
fn side(own: &Ends) -> f64 {
    area(own).sqrt()
}

/// The way off the floor in *ring*, up by *loft* of it too (0: the lowest floor). *number*
/// settles how much further or nearer than the others it flies.
fn way(own: &Ends, ring: &Ends, far: f64, number: usize, loft: f64) -> Point {
    let (at, centre) = (middle(own), middle(ring));
    let [across, high, deep] = std::array::from_fn(|axis| {
        (at[axis] - centre[axis]) / (0.5 * (ring[axis + 3] - ring[axis])).max(1e-6)
    });
    let out = length([across, deep, 0.0]);
    let far = far * (1.0 + UNEVEN * (2.0 * (number as f64 * GOLDEN % 1.0) - 1.0));
    let (mut wide, mut up) = (far, far * UP * high.clamp(-1.0, 1.0));
    if across.abs().max(deep.abs()) < OUTSIDE {
        wide = far * out * (INSIDE_OUT + ROOF_OUT * loft / LOFT);
        up = far * INSIDE_UP;
    }
    // Nothing flies into the ground.
    up = if loft == 0.0 { up.max(0.0) } else { up + far * loft };
    let share = if out == 0.0 { 0.0 } else { wide / out };
    [across * share, up, deep * share]
}

/// How all that has a way off its floor turns on it; *waits*: that of each piece's floor.
pub fn spins(split: &Split, fronts: &Fronts, waits: &[f64]) -> Vec<Spin> {
    let whole = around(&split.boxes).map_or(0.0, |all| diagonal(&all)).max(1e-6);
    let mut found = Vec::new();
    for (&piece, way) in &fronts.ways {
        // What is tiny turns with what it is on.
        let own = fronts.rides.get(&piece).copied().unwrap_or(piece);
        let spin = spin(&split.boxes[own], way, own, whole);
        found.push(Spin { wait: waits[piece], number: piece as u32, ..spin });
    }
    for (&thing, (piece, way)) in &fronts.things {
        let own = &split.things[thing - split.boxes.len()].room;
        let spin = spin(own, way, thing, whole);
        found.push(Spin { wait: waits[*piece], number: thing as u32, ..spin });
    }
    found
}

fn spin(own: &Ends, way: &Point, number: usize, whole: f64) -> Spin {
    let chance = number as f64 * GOLDEN % 1.0;
    let across = length([way[0], way[2], 0.0]);
    let axis = if across == 0.0 {
        [(TAU * chance).cos(), 0.0, (TAU * chance).sin()]
    } else {
        // Its top goes first, as if it was hit from inside.
        [way[2] / across, ASKEW * (2.0 * chance - 1.0), -way[0] / across]
    };
    let long = length(axis);
    let light = 1.0 / (1.0 + HEAVY * diagonal(own) / whole);
    let uneven = 2.0 * (number as f64 * GOLDEN * GOLDEN % 1.0) - 1.0;
    Spin {
        axis: axis.map(|value| value / long),
        pivot: middle(own),
        most: MOST * light * (1.0 + TURNS_UNEVEN * uneven),
        light,
        whole,
        wait: 0.0,
        number: number as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RING: Ends = [0.0, 0.0, 0.0, 10.0, 3.0, 10.0];

    #[test]
    fn a_window_flies_out_and_nothing_into_the_ground() {
        let window = [9.8, 0.5, 4.0, 10.0, 1.0, 6.0];
        let own = way(&window, &RING, 5.0, 3, 0.0);
        assert!(own[0] > 3.0 && own[1] == 0.0);
        assert!(way(&window, &RING, 5.0, 3, LOFT)[1] > 0.0);
    }

    #[test]
    fn what_is_furthest_out_is_found_once() {
        let small = [[4.0; 3], [5.0; 3]].concat();
        let small: Ends = std::array::from_fn(|at| small[at]);
        let found = outermost(&[(RING, STILL), (small, STILL), (small, [40.0, 0.0, 0.0])]);
        assert!(found.len() == 2 || found.len() == 3);
        assert!(found.iter().any(|own| own.1[0] == 40.0));
    }
}
