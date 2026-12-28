//! One direction's way for every piece (`plan` of app/exploded_motion.py): where its part goes
//! while the parts are whole, where it goes to make room for the open ones, and the piece's own
//! way inside its part, with the share of a move that it waits.
use super::STILL;
use super::fronts::{self, Fronts};
use super::layers::{
    self, Grouping, box_of, layered, piece_by_piece, side_by_side, stack, without_floors,
};
use super::spread::{Direction, Layout, above_ground, at, row_way, spread};
use super::trays::{beside_the_house, in_rows};
use crate::cutting::ground::ground_of;
use crate::cutting::room::{Ends, around, diagonal, length};
use crate::cutting::split::Split;
use crate::turning::Point;

/// Of a part's diagonal: its pieces go at least so far, or a tall, thin model would hardly seem
/// to open.
const LEAST_WAY: f64 = 0.1;
/// The amount at which the parts are apart and still whole.
pub const PARTS_APART: f64 = 0.5;

#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub group: Grouping,
    pub apart: Vec<Point>,
    pub room: Vec<Point>,
    pub inside: Vec<Point>,
    pub part_waits: Vec<f64>,
    pub piece_waits: Vec<f64>,
    pub parts_move: bool,
    pub pieces_move: bool,
    /// Whether what moves together are floors, one over the other.
    pub floors: bool,
    pub fronts: Fronts,
    /// Whether all goes to its own place at once, not first the parts, and whether that are
    /// floors.
    pub beside: bool,
    pub plans: bool,
}

impl Plan {
    /// How to take *split* apart; *right*: the level way that is to the right in the picture. In
    /// Layers the pieces of a building without floors move outward.
    pub fn new(split: &Split, direction: Direction, right: Point) -> Self {
        match direction {
            Direction::LaidOut => laid_out(split),
            Direction::Plans => {
                let made = plans(split, right);
                // Without upper floors there is nothing to take down.
                if made.pieces_move { made } else { laid_out(split) }
            }
            Direction::Layers => {
                let group = layered(split);
                let inner = group.boxes.iter().map(|own| stack(own)).collect();
                let fronts = fronts::of(split, &group);
                let made = planned(split, direction, group, inner, None, fronts);
                if made.parts_move || made.pieces_move {
                    return made;
                }
                let group = without_floors(split, &made.group);
                let inner = far_apart(&group, Direction::Outward, None);
                let made = planned(split, direction, group, inner, None, Fronts::default());
                if made.pieces_move {
                    return Self { floors: false, ..made };
                }
                Self::new(split, Direction::Outward, right)
            }
            _ => {
                let group = piece_by_piece(split);
                // One row, not one for every part.
                let ways = direction.is_row().then(|| {
                    let mut way = row_way(&split.boxes, direction);
                    if direction == Direction::Diagonal {
                        way = [right[0] * way[1], way[1], right[2] * way[1]];
                    }
                    vec![way; split.boxes.len()]
                });
                let inner = far_apart(&group, direction, ways.as_deref());
                planned(split, direction, group, inner, ways.as_deref(), Fronts::default())
            }
        }
    }

    /// How many floors the highest building has, where they are over each other.
    pub fn stories(&self) -> Option<usize> {
        self.floors.then(|| self.group.units.iter().map(Vec::len).max().unwrap_or(0))
    }

    /// The amount at which the parts are apart, before they open.
    pub fn parts_apart(&self) -> f64 {
        match (self.beside, self.parts_move && self.pieces_move) {
            (true, _) => 0.0,
            (false, true) => PARTS_APART,
            (false, false) => 1.0,
        }
    }
}

impl Plan {
    /// Each piece with its way and its wait when only that *unit* of the *part*, or all of the
    /// part (None), opens.
    pub fn alone(
        &self,
        split: &Split,
        part: usize,
        unit: Option<usize>,
    ) -> Vec<(usize, Point, f64)> {
        let units = &self.group.units[part];
        if unit.is_none() && units.len() > 1 {
            let all = units.iter().flatten();
            return all.map(|&own| (own, self.inside[own], self.piece_waits[own])).collect();
        }
        let pieces = &units[unit.unwrap_or(0)];
        let boxes: Vec<Ends> = pieces.iter().map(|&own| split.boxes[own]).collect();
        let laid = far_enough(&boxes, Direction::Outward, None);
        let waits = waits(&laid.order);
        pieces
            .iter()
            .zip(laid.offsets)
            .zip(waits)
            .map(|((&own, way), wait)| (own, way, wait))
            .collect()
    }
}

fn far_apart(group: &Grouping, direction: Direction, ways: Option<&[Point]>) -> Vec<Layout> {
    group.boxes.iter().map(|own| far_enough(own, direction, ways)).collect()
}

/// `spread`, but all further when nobody would see it.
fn far_enough(boxes: &[Ends], direction: Direction, ways: Option<&[Point]>) -> Layout {
    let mut laid = spread(boxes, direction, ways);
    let longest = laid.offsets.iter().map(|&own| length(own)).fold(0.0, f64::max);
    let least = LEAST_WAY * around(boxes).map_or(0.0, |all| diagonal(&all));
    if longest > 0.0 && longest < least {
        for own in laid.offsets.iter_mut().flatten() {
            *own = *own * least / longest;
        }
    }
    laid
}

/// The share of the head start that each waits: 0 for the outermost.
fn waits(order: &[usize]) -> Vec<f64> {
    let last = order.len().saturating_sub(1).max(1) as f64;
    let mut found = vec![0.0; order.len()];
    for (rank, &number) in order.iter().enumerate() {
        found[number] = 1.0 - rank as f64 / last;
    }
    found
}

/// All pieces in rows on the ground. A piece takes the room of its small things too, but stands
/// on its own foot: a flag may hang lower.
fn laid_out(split: &Split) -> Plan {
    let foot =
        |(own, reach): (&Ends, Ends)| [reach[0], own[1], reach[2], reach[3], own[4], reach[5]];
    let boxes: Vec<Ends> = split.boxes.iter().zip(split.reaches()).map(foot).collect();
    let parts: Vec<Ends> = split.parts.iter().map(|own| box_of(split, own)).collect();
    let mut ground = vec![false; boxes.len()];
    for (own, is_ground) in split.parts.iter().zip(ground_of(&parts)) {
        own.iter().for_each(|&piece| ground[piece] = is_ground);
    }
    let laid = in_rows(&boxes, &ground);
    let piece_waits = waits(&laid.order);
    beside(split, piece_by_piece(split), laid.offsets, piece_waits)
}

fn plans(split: &Split, right: Point) -> Plan {
    let group = layered(split);
    let units: Vec<&Vec<usize>> = group.units.iter().flatten().collect();
    let boxes: Vec<Ends> = units.iter().map(|own| box_of(split, own)).collect();
    let mut count = 0;
    let numbers: Vec<_> = group
        .units
        .iter()
        .map(|own| {
            count += own.len();
            count - own.len()..count
        })
        .collect();
    let laid = beside_the_house(&boxes, &numbers, right);
    let own_waits = waits(&laid.order);
    let mut inside = vec![STILL; split.boxes.len()];
    let mut piece_waits = vec![0.0; split.boxes.len()];
    for (number, own) in units.into_iter().enumerate() {
        for &piece in own {
            (inside[piece], piece_waits[piece]) = (laid.offsets[number], own_waits[number]);
        }
    }
    Plan { plans: true, ..beside(split, group, inside, piece_waits) }
}

/// Each piece goes to its own place on the ground.
fn beside(split: &Split, group: Grouping, inside: Vec<Point>, piece_waits: Vec<f64>) -> Plan {
    let count = split.boxes.len();
    Plan {
        group,
        apart: vec![STILL; count],
        room: vec![STILL; count],
        part_waits: vec![0.0; count],
        pieces_move: inside.iter().any(|&own| own != STILL),
        inside,
        piece_waits,
        beside: true,
        ..Plan::default()
    }
}

/// The parts of *group* open inside as in *inner*, and go along *ways* where those are given;
/// *fronts*: what comes off the walls of its floors.
fn planned(
    split: &Split,
    direction: Direction,
    group: Grouping,
    inner: Vec<Layout>,
    ways: Option<&[Point]>,
    fronts: Fronts,
) -> Plan {
    let is_layers = direction == Direction::Layers;
    let opened: Vec<Ends> = (0..group.whole.len())
        .map(|part| {
            let more = fronts.reach.get(part).filter(|own| !own.is_empty());
            let boxes = more.unwrap_or(&group.boxes[part]);
            let there = boxes.iter().zip(&inner[part].offsets).map(|(own, &way)| at(own, way));
            let there: Vec<Ends> = there.chain(is_layers.then_some(group.whole[part])).collect();
            around(&there).unwrap_or_default()
        })
        .collect();
    let (first, second) = if is_layers {
        let first = side_by_side(&group.whole, &group.ground, None);
        let second = side_by_side(&opened, &group.ground, Some(&first.ways));
        (first, second)
    } else {
        // What stands on the ground would go around it, or lift it.
        let ground = ground_of(&group.whole);
        let rooted = layers::rooted(&group.whole, &split.plants, &ground);
        let ways = ways.map(|own| &own[..group.whole.len()]);
        let first = above_ground(&group.whole, &ground, &rooted, direction, ways);
        let second = above_ground(&opened, &ground, &rooted, direction, Some(&first.ways));
        (first, second)
    };
    let count = split.boxes.len();
    let mut found = Plan {
        apart: vec![STILL; count],
        room: vec![STILL; count],
        inside: vec![STILL; count],
        part_waits: vec![0.0; count],
        piece_waits: vec![0.0; count],
        floors: is_layers,
        ..Plan::default()
    };
    let part_waits = waits(&first.order);
    for (part, units) in group.units.iter().enumerate() {
        let own_waits = waits(&inner[part].order);
        for (number, unit) in units.iter().enumerate() {
            for &piece in unit {
                found.apart[piece] = first.offsets[part];
                found.room[piece] = second.offsets[part];
                found.inside[piece] = inner[part].offsets[number];
                found.part_waits[piece] = part_waits[part];
                found.piece_waits[piece] = own_waits[number];
            }
        }
    }
    found.parts_move = found.apart.iter().any(|&own| own != STILL);
    found.pieces_move = found.inside.iter().any(|&own| own != STILL);
    Plan { group, fronts, ..found }
}
