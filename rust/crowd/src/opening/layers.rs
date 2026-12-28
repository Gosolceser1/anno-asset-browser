//! What moves together in the Layers view: the floors of a building (app/exploded_layers.py).
//! The game's files do not mark floors. They are found from how the pieces of a part lie in
//! height: a floor starts where a wide piece starts and no other wide piece goes through. The
//! base and the roof may reach into the walls. A part with nothing wide, like a tree, stays
//! whole. Where walls in one piece were cut into stories, a floor starts too. The sizes are the
//! viewer's choice, not game rules.
use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::spread::{Direction, Layout, spread};
use super::{STILL, UP};
use crate::cutting::floors_of_part::{LEAST_WIDE, THROUGH_SHARE, apart, floor_lines, walls};
use crate::cutting::ground::{MAIN_SHARE, STANDS_SHARE, is_flat, rise};
use crate::cutting::room::{
    Ends, area, around, diagonal, distance, first_least, first_most, height, middle, sort_by_size,
};
use crate::cutting::split::Split;
use crate::turning::Point;

/// Of the largest building's ground area: a smaller part is no building.
const YARD_SHARE: f64 = 0.3;
/// Of its ground area: such a part of another's is one with it.
const INSIDE_SHARE: f64 = 0.6;
/// Of the area of its floor: what is smaller may hang down, like a banner.
const HANGS_SHARE: f64 = 0.08;
/// Of the widest one's ground area: the lowest floor has a piece like that,
const CARRIES_SHARE: f64 = 0.25;
/// or reaches higher than this, of the part's height above the ground.
const LOW_SHARE: f64 = 0.25;
/// Free space between two floors, of the part's diagonal.
const GAP_SHARE: f64 = 0.09;
/// Of the part's height: all these spaces together are at least this.
const LIFT_SHARE: f64 = 0.8;
/// Of the narrower side of the floor below: so much room lets one look in.
const LOOK_IN: f64 = 0.4;
/// Of the part's height: but together these are no more, or a tower with many floors would be
/// lost in the distance.
const MOST_LIFT: f64 = 2.2;

/// What moves together.
#[derive(Clone, Debug, Default)]
pub struct Grouping {
    /// For each part, the pieces of each thing in it that moves by itself, and its box.
    pub units: Vec<Vec<Vec<usize>>>,
    pub boxes: Vec<Vec<Ends>>,
    /// The box of each part, without the small ones that go with it.
    pub whole: Vec<Ends>,
    /// Which parts stay: the ground and what stands on it without being a building, like trees
    /// and flag poles.
    pub ground: Vec<bool>,
}

fn whole(split: &Split) -> Vec<Ends> {
    split.parts.iter().map(|own| box_of(split, own)).collect()
}

/// The box around some pieces; one that holds nothing is at the origin.
pub fn box_of(split: &Split, pieces: &[usize]) -> Ends {
    around(pieces.iter().map(|&piece| &split.boxes[piece])).unwrap_or_default()
}

/// Every piece moves by itself.
pub fn piece_by_piece(split: &Split) -> Grouping {
    let each = |own: &Vec<usize>| own.iter().map(|&piece| vec![piece]).collect();
    let room = |own: &Vec<usize>| own.iter().map(|&piece| split.boxes[piece]).collect();
    Grouping {
        units: split.parts.iter().map(each).collect(),
        boxes: split.parts.iter().map(room).collect(),
        whole: whole(split),
        ground: vec![false; split.parts.len()],
    }
}

/// By floors, lowest first; small parts stay with the floor they stand next to, and the yard
/// around a building stays where it is.
pub fn layered(split: &Split) -> Grouping {
    let whole = whole(split);
    let Some(all) = around(&whole) else { return Grouping::default() };
    let least = MAIN_SHARE * diagonal(&all);
    let mut main: Vec<usize> =
        (0..whole.len()).filter(|&part| diagonal(&whole[part]) >= least).collect();
    if main.is_empty() {
        main.extend(first_most(0..whole.len(), |&part| diagonal(&whole[part])));
    }
    let is_upright = |part: usize| !is_flat(&whole[part], &all);
    let upright = || main.iter().copied().filter(|&part| is_upright(part));
    // A tree is no building, however large it is, unless there is nothing else.
    let has_built = upright().any(|part| !split.plants[part]);
    let built = upright().filter(|&part| !has_built || !split.plants[part]);
    let largest = first_most(built, |&part| area(&whole[part])).map(|part| whole[part]);
    let beside = |part: usize| {
        has_built && split.plants[part]
            || largest.is_some_and(|largest| is_small(&whole[part], &largest))
    };
    // What is much smaller and starts higher hangs on a building: it is no part.
    let counts = |&part: &usize| {
        !is_upright(part)
            || !beside(part)
            || largest.is_some_and(|largest| stands_beside(&whole[part], &largest))
    };
    let main: Vec<usize> = main.iter().copied().filter(counts).collect();
    let (mut buildings, mut grounds): (Vec<Vec<usize>>, Vec<Vec<usize>>) = Default::default();
    let mut by_size = main.clone();
    sort_by_size(&mut by_size, |&part| diagonal(&whole[part]));
    for part in by_size {
        if !is_upright(part) || beside(part) {
            grounds.push(vec![part]);
            continue;
        }
        match buildings.iter_mut().find(|own| stands_in(&whole[part], &whole[own[0]])) {
            Some(host) => host.push(part),
            None => buildings.push(vec![part]),
        }
    }
    let count = buildings.len();
    let together: Vec<Vec<usize>> = buildings.into_iter().chain(grounds).collect();
    let (mut units, mut boxes) = (Vec::new(), Vec::new());
    let mut place: HashMap<usize, (usize, usize)> = HashMap::new();
    let mut settled = Vec::new();
    for (number, own) in together.iter().enumerate() {
        let pieces: Vec<usize> =
            own.iter().flat_map(|&part| split.parts[part].iter().copied()).collect();
        // What stays does not open either, plants have no floors.
        let floors = if number < count && !own.iter().all(|&part| split.plants[part]) {
            floors(split, &pieces)
        } else {
            let room = box_of(split, &pieces);
            vec![(pieces, room)]
        };
        for (floor, (own, _)) in floors.iter().enumerate() {
            place.extend(own.iter().map(|&piece| (piece, (number, floor))));
            settled.extend_from_slice(own);
        }
        let (own, rooms): (Vec<_>, Vec<_>) = floors.into_iter().unzip();
        units.push(own);
        boxes.push(rooms);
    }
    let is_main: BTreeSet<usize> = main.into_iter().collect();
    for (part, own) in split.parts.iter().enumerate() {
        if is_main.contains(&part) {
            continue;
        }
        let at = middle(&whole[part]);
        let near =
            |&piece: &usize| (distance(&split.boxes[piece], at), diagonal(&split.boxes[piece]));
        if let Some(host) = first_least(settled.iter().copied(), near) {
            let (number, floor) = place[&host];
            units[number][floor].extend(own);
        }
    }
    for (own, rooms) in units.iter().zip(&mut boxes).take(count) {
        for (unit, room) in own.iter().zip(rooms).skip(1) {
            *room = with_hanging(split, unit, room);
        }
    }
    let rooms = |own: &Vec<usize>| around(own.iter().map(|&part| &whole[part])).unwrap_or_default();
    Grouping {
        ground: (0..together.len()).map(|number| count > 0 && number >= count).collect(),
        whole: together.iter().map(rooms).collect(),
        units,
        boxes,
    }
}

/// The box *ring* of a floor's walls, down to where the lowest of its *pieces* starts: a small
/// tower would hang into the floor below.
fn with_hanging(split: &Split, pieces: &[usize], ring: &Ends) -> Ends {
    let large = pieces.iter().map(|&piece| &split.boxes[piece]);
    let lows = large.filter(|own| area(own) >= HANGS_SHARE * area(ring)).map(|own| own[1]);
    let mut found = *ring;
    found[1] = lows.fold(ring[1], f64::min);
    found
}

/// The same *group*, but every piece of its buildings moves by itself; small parts stay with the
/// piece they stand next to, the ground stays.
pub fn without_floors(split: &Split, group: &Grouping) -> Grouping {
    let whole = whole(split);
    let least = MAIN_SHARE * around(&whole).map_or(0.0, |all| diagonal(&all));
    let (mut units, mut boxes) = (Vec::new(), Vec::new());
    for (number, own) in group.units.iter().enumerate() {
        let held: BTreeSet<usize> = own.iter().flatten().copied().collect();
        if group.ground[number] {
            units.push(vec![own.iter().flatten().copied().collect()]);
            boxes.push(group.boxes[number].clone());
            continue;
        }
        let parts: Vec<usize> = (0..split.parts.len())
            .filter(|&part| split.parts[part].iter().all(|piece| held.contains(piece)))
            .collect();
        let largest = parts.iter().map(|&part| diagonal(&whole[part])).fold(0.0, f64::max);
        let main: Vec<usize> = parts
            .iter()
            .filter(|&&part| diagonal(&whole[part]) >= least.min(largest))
            .flat_map(|&part| split.parts[part].iter().copied())
            .collect();
        let mut own_units: Vec<Vec<usize>> = main.iter().map(|&piece| vec![piece]).collect();
        let is_main: BTreeSet<usize> = main.iter().copied().collect();
        for &piece in held.difference(&is_main) {
            let at = middle(&split.boxes[piece]);
            let near = |&place: &usize| distance(&split.boxes[main[place]], at);
            if let Some(place) = first_least(0..main.len(), near) {
                own_units[place].push(piece);
            }
        }
        units.push(own_units);
        boxes.push(main.iter().map(|&piece| split.boxes[piece]).collect());
    }
    Grouping { units, boxes, whole: group.whole.clone(), ground: group.ground.clone() }
}

/// Which *plants* stand on the *ground*, not on a balcony.
pub fn rooted(boxes: &[Ends], plants: &[bool], ground: &[bool]) -> Vec<bool> {
    let tops = boxes.iter().zip(ground).filter(|(_, is)| **is).map(|(own, _)| own[4]);
    let (Some(top), Some(all)) = (tops.reduce(f64::max), around(boxes)) else {
        return vec![false; boxes.len()];
    };
    let top = top + STANDS_SHARE * rise(&all);
    boxes.iter().zip(plants).map(|(own, &is)| is && own[1] < top).collect()
}

/// Whether it is much smaller across than the *largest* building, and neither what that stands
/// on, like stilts, nor a tower that is higher.
fn is_small(own: &Ends, largest: &Ends) -> bool {
    let is_under = own[1] < largest[1] && stands_in(own, largest);
    let is_tower = own[4] > largest[4] && area(own) >= LEAST_WIDE * area(largest);
    area(own) < YARD_SHARE * area(largest) && !is_under && !is_tower
}

/// Whether it stands on the ground that the *largest* building is on.
fn stands_beside(own: &Ends, largest: &Ends) -> bool {
    own[1] < largest[1] + STANDS_SHARE * height(largest)
}

/// Whether it stands mostly on the ground area of *other*.
fn stands_in(own: &Ends, other: &Ends) -> bool {
    let shared = |axis: usize| own[axis + 3].min(other[axis + 3]) - own[axis].max(other[axis]);
    let (across, deep) = (shared(0), shared(2));
    across.min(deep) > 0.0 && across * deep >= INSIDE_SHARE * area(own)
}

/// `spread` for whole buildings; what is only *ground* stays.
pub fn side_by_side(boxes: &[Ends], ground: &[bool], ways: Option<&[Point]>) -> Layout {
    let moving: Vec<usize> = (0..boxes.len()).filter(|&number| !ground[number]).collect();
    let own: Vec<Ends> = moving.iter().map(|&number| boxes[number]).collect();
    let ways: Option<Vec<Point>> =
        ways.map(|ways| moving.iter().map(|&number| ways[number]).collect());
    let laid = spread(&own, Direction::Layers, ways.as_deref());
    let mut found = Layout {
        ways: vec![STILL; boxes.len()],
        offsets: vec![STILL; boxes.len()],
        order: (0..boxes.len()).filter(|&number| ground[number]).collect(),
    };
    found.order.extend(laid.order.iter().map(|&place| moving[place]));
    for (place, &number) in moving.iter().enumerate() {
        (found.ways[number], found.offsets[number]) = (laid.ways[place], laid.offsets[place]);
    }
    found
}

/// Lift floors, lowest first, off each other.
pub fn stack(boxes: &[Ends]) -> Layout {
    let Some(whole) = around(boxes) else { return Layout::default() };
    let spaces = boxes.len().saturating_sub(1).max(1) as f64;
    // A low building with two floors would hardly open by its diagonal alone.
    let gap = (GAP_SHARE * diagonal(&whole)).max(LIFT_SHARE * rise(&whole) / spaces);
    let most = gap.max(MOST_LIFT * rise(&whole) / spaces);
    let (mut lift, mut offsets) = (0.0, vec![STILL]);
    for pair in boxes.windows(2) {
        let (below, above) = (&pair[0], &pair[1]);
        let narrow = (below[3] - below[0]).min(below[5] - below[2]);
        lift += (below[4] - above[1]).max(0.0) + most.min(gap.max(LOOK_IN * narrow));
        offsets.push([0.0, lift, 0.0]);
    }
    Layout { ways: vec![UP; boxes.len()], offsets, order: (0..boxes.len()).collect() }
}

/// The pieces and the box of the walls of each floor of a part, lowest first.
fn floors(split: &Split, pieces: &[usize]) -> Vec<(Vec<usize>, Ends)> {
    let (boxes, stories) = (&split.boxes, &split.stories);
    let later: BTreeSet<usize> =
        stories.values().flat_map(|own| own.pieces.iter().skip(1).copied()).collect();
    let uncut: Vec<Ends> = pieces
        .iter()
        .filter(|piece| !later.contains(piece))
        .map(|piece| stories.get(piece).map_or(boxes[*piece], |own| box_of(split, &own.pieces)))
        .collect();
    let Some(all) = around(&uncut) else { return Vec::new() };
    let (lines, eaves) = floor_lines(&uncut);
    let high = rise(&all);
    let cuts = pieces.iter().filter_map(|piece| stories.get(piece)).flat_map(|own| &own.cuts);
    let mut edges: Vec<f64> = lines.iter().chain(cuts).copied().collect();
    edges.sort_by(f64::total_cmp);
    edges.dedup();
    let edges = apart(&edges, high);
    let walls = walls(&uncut, high);
    let mut found: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for &piece in pieces {
        // Gables reach far up into a roof and still are walls.
        let is_on_top = eaves.is_some_and(|eaves| boxes[piece][1] >= eaves - THROUGH_SHARE * high);
        let floor = if is_on_top { edges.len() + 1 } else { floor_of(&boxes[piece], &edges) };
        found.entry(floor).or_default().push(piece);
    }
    let mut found: Vec<Vec<usize>> = found.into_values().collect();
    let tops = pieces.iter().map(|&piece| boxes[piece][4]);
    let ground = tops.fold(f64::NEG_INFINITY, f64::max) - high;
    let widest = uncut.iter().map(area).fold(0.0, f64::max);
    while found.len() > 1 && lie_about(split, &found[0], widest, ground + LOW_SHARE * high) {
        let lowest = found.remove(0);
        found[0].splice(0..0, lowest);
    }
    let ring = |own: &Vec<usize>| {
        let is_wall = |piece: &&usize| {
            walls.contains(&boxes[**piece])
                || stories.contains_key(*piece)
                || later.contains(*piece)
        };
        let rings = own.iter().filter(is_wall).map(|&piece| &boxes[piece]);
        around(rings)
            .or_else(|| first_most(own.iter().map(|&piece| boxes[piece]), area))
            .unwrap_or_default()
    };
    found.into_iter().map(|own| (ring(&own), own)).map(|(ring, own)| (own, ring)).collect()
}

/// Whether these are bushes, benches and barrels on the ground and no floor that carries the
/// others: none is wide, and none reaches higher than *top*.
fn lie_about(split: &Split, pieces: &[usize], widest: f64, top: f64) -> bool {
    let most = |size: fn(&Ends) -> f64| {
        pieces.iter().map(|&piece| size(&split.boxes[piece])).fold(f64::NEG_INFINITY, f64::max)
    };
    most(area) < CARRIES_SHARE * widest && most(|own| own[4]) < top
}

/// The number of the floor that most of it is in.
fn floor_of(own: &Ends, edges: &[f64]) -> usize {
    let (low, high) = (own[1], own[4]);
    if high - low < 1e-6 {
        return edges.iter().filter(|&&edge| edge <= low + 1e-6).count();
    }
    let limit = |number: usize| edges.get(number).copied().unwrap_or(f64::INFINITY);
    let inside = |&floor: &usize| {
        let below = if floor == 0 { f64::NEG_INFINITY } else { limit(floor - 1) };
        high.min(limit(floor)) - low.max(below)
    };
    first_most(0..=edges.len(), inside).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floors_are_lifted_off_each_other() {
        let laid = stack(&[[0.0, 0.0, 0.0, 9.0, 3.0, 9.0], [0.0, 2.5, 0.0, 9.0, 6.0, 9.0]]);
        assert_eq!(laid.offsets[0], STILL);
        assert!(laid.offsets[1][1] > 0.5 + LOOK_IN * 8.9);
    }

    #[test]
    fn a_piece_is_on_the_floor_that_most_of_it_is_in() {
        assert_eq!(floor_of(&[0.0, 1.0, 0.0, 1.0, 9.0, 1.0], &[0.0, 4.0]), 2);
        assert_eq!(floor_of(&[0.0, 1.0, 0.0, 1.0, 5.0, 1.0], &[0.0, 4.0]), 1);
        assert_eq!(floor_of(&[0.0, 4.0, 0.0, 1.0, 4.0, 1.0], &[0.0, 4.0]), 2);
    }
}
