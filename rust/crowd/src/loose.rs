//! Which small things of a building are not built in (`find` of app/loose_things.py): what hangs,
//! like a lamp or a sign on its chain, swings; what only stands on the ground, like a barrel or a
//! crate, falls over. The games' files do not say it, so it is found from what touches the thing:
//! something above it and nothing else, or something under it and nothing else. The sizes are the
//! viewer's own.
use std::collections::HashMap;

use crate::cutting::split::Split;
use crate::sway::Lamp;
use crate::turning::Point;

const SIZES: [f64; 2] = [0.006, 0.09]; // of the model's diagonal: smaller is not seen, larger is
// no small thing
const MOST: usize = 60; // of each kind, the largest
const LOOKED_AT: usize = 300_000; // triangles of the pieces that they are on
const WIDE: i64 = 9; // squares of the plan: what covers more is held against all things
const BAND: f64 = 0.12; // of its height: so much of its top and of its foot is looked at,
const AROUND: f64 = 0.1; // and so far beyond it
const FLAT: f64 = 0.25; // of its width: what is lower than that is no crate but a slab

type Room = [Point; 2];

/// One that hangs: its number, the piece it is on, and how.
pub struct Hanging {
    pub number: usize,
    pub host: usize,
    pub lamp: Lamp,
}

/// One that stands there: its number, the piece it is on, and its box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    pub number: usize,
    pub host: usize,
    pub low: Point,
    pub high: Point,
}

#[derive(Default)]
pub struct Loose {
    pub hanging: Vec<Hanging>,
    pub standing: Vec<Standing>,
}

/// Those of the *split*; *corners*: those of a triangle.
pub fn find(split: &Split, corners: impl Fn(usize) -> [Point; 3]) -> Loose {
    let mut found = Loose::default();
    let whole = split.boxes.iter().map(room).reduce(|one, two| {
        [
            std::array::from_fn(|axis| one[0][axis].min(two[0][axis])),
            std::array::from_fn(|axis| one[1][axis].max(two[1][axis])),
        ]
    });
    let Some(size) = whole.as_ref().map(diagonal) else { return found };
    let first = split.boxes.len();
    let mut small: Vec<(usize, Room)> = split
        .things
        .iter()
        .enumerate()
        .filter(|(at, own)| own.like.is_none() && !split.people.contains(&(first + at)))
        .map(|(at, own)| (at, room(&own.room)))
        .filter(|(_, own)| (SIZES[0] * size..SIZES[1] * size).contains(&diagonal(own)))
        .collect();
    small.sort_by(|one, two| diagonal(&two.1).total_cmp(&diagonal(&one.1)));
    small.truncate(4 * MOST);
    let touched = touched(&small, split, corners);
    for ((at, [low, high]), touched) in small.iter().zip(touched) {
        let (number, host) = (first + at, split.things[*at].piece);
        let [x, z] = [0, 2].map(|axis| 0.5 * (low[axis] + high[axis]));
        match touched {
            [true, false, false] if found.hanging.len() < MOST => {
                let lamp = Lamp::new([x, high[1], z], high[1] - low[1]);
                found.hanging.push(Hanging { number, host, lamp });
            }
            [false, false, true] if found.standing.len() < MOST && is_solid(low, high) => {
                found.standing.push(Standing { number, host, low: *low, high: *high });
            }
            _ => {}
        }
    }
    found
}

fn room(&[a, b, c, d, e, f]: &[f64; 6]) -> Room {
    [[a, b, c], [d, e, f]]
}

fn diagonal([low, high]: &Room) -> f64 {
    (0..3).map(|axis| (high[axis] - low[axis]).powi(2)).sum::<f64>().sqrt()
}

fn is_solid(low: &Point, high: &Point) -> bool {
    let [wide, high, deep] = std::array::from_fn(|axis| high[axis] - low[axis]);
    high > FLAT * wide.max(deep) && wide.min(deep) > FLAT * wide.max(deep)
}

/// A thing: its place among the small ones, the room around it, and that of its top, of its
/// middle and of its foot.
struct Near {
    at: usize,
    around: Room,
    bands: [Room; 3],
}

impl Near {
    fn new(at: usize, own: &Room) -> Self {
        let [[x, y, z], [to_x, to_y, to_z]] = *own;
        let high = to_y - y;
        let beside = AROUND * (to_x - x).min(high).min(to_z - z) + 0.02 * diagonal(own);
        let (x, z, to_x, to_z) = (x - beside, z - beside, to_x + beside, to_z + beside);
        let (top, foot) = (to_y - BAND * high, y + BAND * high);
        let band = |low: f64, high: f64| [[x, low, z], [to_x, high, to_z]];
        let bands = [band(top, to_y + beside), band(foot, top), band(y - beside, foot)];
        Self { at, around: band(y - beside, to_y + beside), bands }
    }
}

/// The small things of one piece, by the squares of the plan that they are in.
struct Plan {
    all: Vec<Near>,
    side: f64,
    within: HashMap<[i64; 2], Vec<usize>>,
}

impl Plan {
    fn new(all: Vec<Near>) -> Self {
        let wide = |own: &Near| {
            let [low, high] = own.around;
            (high[0] - low[0]).max(high[2] - low[2])
        };
        let side = all.iter().map(wide).fold(0.0, f64::max);
        let mut own =
            Self { side: if side > 0.0 { side } else { 1.0 }, all, within: HashMap::new() };
        for at in 0..own.all.len() {
            for square in own.squares(&own.all[at].around).unwrap_or_default() {
                own.within.entry(square).or_default().push(at);
            }
        }
        own
    }

    /// None: too many.
    fn squares(&self, [low, high]: &Room) -> Option<Vec<[i64; 2]>> {
        let [x, z, to_x, to_z] = [low[0], low[2], high[0], high[2]]
            .map(|own| (own / self.side).floor().clamp(-1e9, 1e9) as i64);
        let many = (to_x - x + 1) * (to_z - z + 1);
        (many <= WIDE).then(|| (x..=to_x).flat_map(|a| (z..=to_z).map(move |b| [a, b])).collect())
    }

    /// Those that may be where something in that *room* is.
    fn near(&self, room: &Room, found: &mut Vec<usize>) {
        found.clear();
        match self.squares(room) {
            None => found.extend(0..self.all.len()),
            Some(squares) => {
                let own = squares.iter().filter_map(|own| self.within.get(own));
                own.for_each(|own| found.extend(own));
                found.sort_unstable();
                found.dedup();
            }
        }
    }
}

/// Of each of the *small* things whether its top, its middle and its foot touch another.
fn touched(
    small: &[(usize, Room)],
    split: &Split,
    corners: impl Fn(usize) -> [Point; 3],
) -> Vec<[bool; 3]> {
    let mut found = vec![[false; 3]; small.len()];
    let mut on: HashMap<usize, Vec<Near>> = HashMap::new();
    for (at, (thing, own)) in small.iter().enumerate() {
        on.entry(split.things[*thing].piece).or_default().push(Near::new(at, own));
    }
    let on: HashMap<usize, Plan> = on.into_iter().map(|own| (own.0, Plan::new(own.1))).collect();
    let (mut looked, mut near) = (0, Vec::new());
    for (triangle, &piece) in split.piece_of.iter().enumerate() {
        let Some(plan) = on.get(&(piece as usize)) else { continue };
        looked += 1;
        if looked > LOOKED_AT {
            break;
        }
        let own = split.numbers[triangle] as usize;
        let corners = corners(triangle);
        let ends = |pick: fn(f64, f64) -> f64| {
            std::array::from_fn(|axis| {
                pick(pick(corners[0][axis], corners[1][axis]), corners[2][axis])
            })
        };
        let room = [ends(f64::min), ends(f64::max)];
        plan.near(&room, &mut near);
        for thing in near.iter().map(|&at| &plan.all[at]) {
            if split.boxes.len() + small[thing.at].0 == own || !meet(&room, &thing.around) {
                continue;
            }
            for (part, band) in thing.bands.iter().enumerate() {
                let known = &mut found[thing.at][part];
                *known = *known || (meet(&room, band) && cuts(&corners, band));
            }
        }
    }
    found
}

fn meet([low, high]: &Room, [its_low, its_high]: &Room) -> bool {
    (0..3).all(|axis| low[axis] <= its_high[axis] && high[axis] >= its_low[axis])
}

/// Whether something of the triangle is within the box: it is cut at each side of that.
fn cuts(corners: &[Point; 3], [low, high]: &Room) -> bool {
    let mut found = corners.to_vec();
    for axis in 0..3 {
        for (side, end) in [(1.0, low[axis]), (-1.0, high[axis])] {
            let mut kept = Vec::with_capacity(found.len() + 1);
            for (at, one) in found.iter().enumerate() {
                let two = &found[(at + 1) % found.len()];
                let (a, b) = (side * (one[axis] - end), side * (two[axis] - end));
                if a >= 0.0 {
                    kept.push(*one);
                }
                if (a >= 0.0) != (b >= 0.0) {
                    let share = a / (a - b);
                    kept.push(std::array::from_fn(|at| one[at] + (two[at] - one[at]) * share));
                }
            }
            if kept.is_empty() {
                return false;
            }
            found = kept;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plate_touches_only_the_top_of_what_hangs_under_it() {
        let lamp = Near::new(0, &[[4.0, 5.0, 4.0], [5.0, 8.0, 5.0]]);
        // One large triangle, whose corners are all far away from the lamp.
        let plate = [[-20.0, 8.05, -20.0], [40.0, 8.05, -20.0], [0.0, 8.05, 40.0]];
        let found = lamp.bands.map(|band| cuts(&plate, &band));
        assert_eq!(found, [true, false, false]);
        assert!(is_solid(&[0.0; 3], &[1.0, 1.0, 1.0]) && !is_solid(&[0.0; 3], &[1.0, 0.1, 1.0]));
    }
}
