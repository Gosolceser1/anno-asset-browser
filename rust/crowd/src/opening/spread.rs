//! Where the parts of an exploded view go: apart, but no further than needed
//! (app/exploded_layout.py, app/exploded_ways.py). Every part is a box. They are set down one
//! after the other from the middle outwards, and each moves along its way until it is clear of
//! those already there. The sizes are the viewer's own, not game rules.
use std::cmp::Ordering;
use std::f64::consts::PI;

use super::{NEAR, STILL, UP};
use crate::cutting::room::{Ends, around, diagonal, first_least, length, middle, summed};
use crate::turning::Point;

/// Free space between two parts, of the whole's diagonal.
pub const GAP_SHARE: f64 = 0.03;
/// Of the largest part's diagonal: it can be the one that stays.
const LARGE_SHARE: f64 = 0.8;
/// Straight away from the middle, unless this much further.
const STRAIGHT_OUT: f64 = 1.5;
/// Of its distance from the middle: how much further out a box goes.
const GROWS: f64 = 0.6;
/// From one step of the spiral to the next: eight make a round.
const TURN: f64 = PI / 4.0;
/// Of the whole's width: how far from its axis the spiral is.
const WIDE: f64 = 0.75;

/// The ways to take a model apart, in the order of their list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Direction {
    #[default]
    Layers,
    Plans,
    Outward,
    Around,
    EveryWay,
    Upward,
    Spiral,
    Sideways,
    Lengthways,
    Diagonal,
    LaidOut,
}

impl Direction {
    pub const ALL: [(Self, &'static str); 11] = [
        (Self::Layers, "Layers"),
        (Self::Plans, "Floor plans"),
        (Self::Outward, "Outward"),
        (Self::Around, "Around"),
        (Self::EveryWay, "Every way"),
        (Self::Upward, "Upward"),
        (Self::Spiral, "Spiral"),
        (Self::Sideways, "Sideways"),
        (Self::Lengthways, "Lengthways"),
        (Self::Diagonal, "Diagonal"),
        (Self::LaidOut, "Laid out"),
    ];

    pub fn name(self) -> &'static str {
        Self::ALL.iter().find(|own| own.0 == self).map_or("", |own| own.1)
    }

    /// Whether all parts go along one line.
    pub fn is_row(self) -> bool {
        matches!(self, Self::Sideways | Self::Lengthways | Self::Diagonal)
    }
}

/// The unit way of each box, how far each goes, and their numbers: the one that stays first and
/// the outermost last.
#[derive(Clone, Debug, Default)]
pub struct Layout {
    pub ways: Vec<Point>,
    pub offsets: Vec<Point>,
    pub order: Vec<usize>,
}

pub fn at(own: &Ends, way: Point) -> Ends {
    std::array::from_fn(|end| own[end] + way[end % 3])
}

pub fn scaled(way: Point, share: f64) -> Point {
    way.map(|value| share * value)
}

/// Lowest first; those that are alike stay in their order.
pub fn sorted_by(count: usize, key: impl Fn(usize) -> f64) -> Vec<usize> {
    let mut found: Vec<(f64, usize)> = (0..count).map(|number| (key(number), number)).collect();
    found.sort_by(|one, two| one.0.partial_cmp(&two.0).unwrap_or(Ordering::Equal));
    found.into_iter().map(|own| own.1).collect()
}

/// How *boxes* go apart in that *direction*; *ways*: those of an earlier layout to keep, so that
/// a second stage goes on from the first.
pub fn spread(boxes: &[Ends], direction: Direction, ways: Option<&[Point]>) -> Layout {
    let Some(whole) = around(boxes) else { return Layout::default() };
    let gap = GAP_SHARE * diagonal(&whole);
    let round = matches!(direction, Direction::Around | Direction::EveryWay);
    let mut centre = middle(&whole);
    let mut line = STILL;
    let order = match direction {
        Direction::Layers | Direction::Outward | Direction::Around | Direction::EveryWay => {
            let stays = base(boxes, round.then_some(centre));
            if !round {
                centre = middle(&boxes[stays]);
            }
            // The one that stays is first, whatever else is as near.
            sorted_by(boxes.len(), |number| {
                if number == stays { -1.0 } else { away(&boxes[number], centre) }
            })
        }
        Direction::Spiral => sorted_by(boxes.len(), |number| middle(&boxes[number])[1]),
        _ => {
            line = match ways.and_then(<[Point]>::first) {
                Some(&own) => own,
                None if direction == Direction::Upward => UP,
                None => row_way(boxes, direction),
            };
            sorted_by(boxes.len(), |number| {
                let own = middle(&boxes[number]);
                summed((0..3).map(|axis| own[axis] * line[axis]))
            })
        }
    };
    let mut found = vec![STILL; boxes.len()];
    let mut offsets = found.clone();
    let mut placed: Vec<Ends> = Vec::with_capacity(boxes.len());
    for (step, &number) in order.iter().enumerate() {
        let own = &boxes[number];
        let (own_way, start) = match direction {
            Direction::Around => outward(own, middle(&whole), true),
            Direction::EveryWay => outward(own, middle(&whole), false),
            Direction::Spiral => up_the_spiral(own, &whole, step, order.len()),
            _ => (line, 0.0),
        };
        let way = match (ways, direction) {
            (Some(ways), _) => ways[number],
            (None, Direction::Layers | Direction::Outward) => {
                way_out(own, centre, &placed, gap, direction == Direction::Layers)
            }
            _ => own_way,
        };
        let mut far = 0.0;
        if !placed.is_empty() {
            let begins = if start == 0.0 { *own } else { at(own, scaled(way, start)) };
            far = start + travel(&begins, way, &placed, gap);
        }
        (found[number], offsets[number]) = (way, scaled(way, far));
        placed.push(at(own, offsets[number]));
    }
    if let (true, Some(now)) = (direction.is_row(), around(&placed)) {
        // To both sides alike, so that the model stays where one looks.
        let back: Point = std::array::from_fn(|axis| {
            if axis == 1 || line[axis].abs() <= NEAR {
                return 0.0;
            }
            (now[axis + 3] - whole[axis + 3] + now[axis] - whole[axis]) * 0.5
        });
        for own in &mut offsets {
            *own = std::array::from_fn(|axis| own[axis] - back[axis]);
        }
    }
    Layout { ways: found, offsets, order }
}

fn away(own: &Ends, point: Point) -> f64 {
    let own = middle(own);
    length(std::array::from_fn(|axis| own[axis] - point[axis]))
}

/// `spread` for whole parts, but those of the *ground* keep to the bottom: the topmost of them
/// stays, and what stands on them is lifted clear. The trees, *rooted* in it, stay on it and only
/// make way.
pub fn above_ground(
    boxes: &[Ends],
    ground: &[bool],
    rooted: &[bool],
    direction: Direction,
    ways: Option<&[Point]>,
) -> Layout {
    let standing: Vec<usize> =
        (0..boxes.len()).filter(|&number| !ground[number] && !rooted[number]).collect();
    let (Some(whole), true) = (around(boxes), !standing.is_empty() && ground.contains(&true))
    else {
        return spread(boxes, direction, ways);
    };
    let gap = GAP_SHARE * diagonal(&whole);
    let pick = |all: &[Point]| standing.iter().map(|&number| all[number]).collect::<Vec<_>>();
    let own: Vec<Ends> = standing.iter().map(|&number| boxes[number]).collect();
    let laid = spread(&own, direction, ways.map(pick).as_deref());
    let mut found = vec![STILL; boxes.len()];
    let mut offsets = found.clone();
    for (place, &number) in standing.iter().enumerate() {
        (found[number], offsets[number]) = (laid.ways[place], laid.offsets[place]);
    }
    let there = |offsets: &[Point]| -> Vec<Ends> {
        standing.iter().map(|&number| at(&boxes[number], offsets[number])).collect()
    };
    let mut placed = there(&offsets);
    let mut order = sorted_by(boxes.len(), |number| -middle(&boxes[number])[1]);
    order.retain(|&number| ground[number]);
    for &number in &order {
        let down = travel(&boxes[number], [0.0, -1.0, 0.0], &placed, gap);
        offsets[number] = [0.0, -down, 0.0];
        placed.push(at(&boxes[number], offsets[number]));
    }
    let lift = -offsets[order[0]][1];
    offsets.iter_mut().for_each(|own| own[1] += lift);
    let centre = middle(&whole);
    let mut trees = sorted_by(boxes.len(), |number| away(&boxes[number], centre));
    trees.retain(|&number| rooted[number] && !ground[number]);
    placed = there(&offsets);
    // A stair goes over them.
    let is_line = matches!(direction, Direction::Sideways | Direction::Lengthways);
    let axis = (is_line && ways.is_none())
        .then(|| if row_way(boxes, direction)[0] == 0.0 { 2 } else { 0 });
    for &number in &trees {
        let way = match ways {
            Some(ways) => ways[number],
            None => way_aside(&boxes[number], centre, &placed, gap, axis),
        };
        let far = travel(&boxes[number], way, &placed, gap);
        (found[number], offsets[number]) = (way, scaled(way, far));
        placed.push(at(&boxes[number], offsets[number]));
    }
    order.extend(trees);
    order.extend(laid.order.iter().map(|&place| standing[place]));
    Layout { ways: found, offsets, order }
}

/// The shortest level way out from *centre*, along *axis* alone where one is given.
fn way_aside(own: &Ends, centre: Point, placed: &[Ends], gap: f64, axis: Option<usize>) -> Point {
    let at = middle(own);
    let (x, z) = (at[0] - centre[0], at[2] - centre[2]);
    let mut ways = vec![[1.0_f64.copysign(x), 0.0, 0.0], [0.0, 0.0, 1.0_f64.copysign(z)]];
    if let Some(axis) = axis {
        return ways[axis / 2];
    }
    let long = length([x, z, 0.0]);
    if long > NEAR {
        ways.insert(0, [x / long, 0.0, z / long]);
    }
    first_least(ways, |&way| travel(own, way, placed, gap)).unwrap_or(STILL)
}

/// The box that stays: a large one, and the lowest of those, or the one nearest to the *centre*.
fn base(boxes: &[Ends], centre: Option<Point>) -> usize {
    let largest = boxes.iter().map(diagonal).fold(0.0, f64::max);
    let large = (0..boxes.len()).filter(|&own| diagonal(&boxes[own]) >= LARGE_SHARE * largest);
    let key = |&own: &usize| match centre {
        None => middle(&boxes[own])[1],
        Some(centre) => away(&boxes[own], centre),
    };
    first_least(large, key).unwrap_or(0)
}

/// The axis along which *boxes* go to stand in a row: the short side of the whole, as they get
/// past each other sooner, unless they stand side by side there already.
fn row_side(boxes: &[Ends]) -> usize {
    let Some(whole) = around(boxes) else { return 0 };
    let (wide, deep) = (whole[3] - whole[0], whole[5] - whole[2]);
    let (short, long) = if wide <= deep { (0, 2) } else { (2, 0) };
    let way = std::array::from_fn(|axis| f64::from(u8::from(axis == short)));
    let gap = GAP_SHARE * diagonal(&whole);
    let moves =
        (0..boxes.len()).any(|number| travel(&boxes[number], way, &boxes[..number], gap) != 0.0);
    if moves { short } else { long }
}

/// The one way that all *boxes* go in a row: Lengthways is across Sideways, and Diagonal is as
/// much up as it is along the x axis.
pub fn row_way(boxes: &[Ends], direction: Direction) -> Point {
    let side = match direction {
        Direction::Diagonal => 0,
        Direction::Lengthways => 2 - row_side(boxes),
        _ => row_side(boxes),
    };
    let up = if direction == Direction::Diagonal { 1.0 } else { 0.0 };
    let long = length([1.0, up, 0.0]);
    std::array::from_fn(|axis| {
        if axis == 1 { up / long } else { f64::from(u8::from(axis == side)) / long }
    })
}

/// Straight away from *centre*, or along the axis that is much shorter. Nothing goes down;
/// *level*: nor up but what is right above.
fn way_out(own: &Ends, centre: Point, placed: &[Ends], gap: f64, level: bool) -> Point {
    let at = middle(own);
    let mut away: Point = std::array::from_fn(|axis| at[axis] - centre[axis]);
    if length([away[0], away[2], 0.0]) > gap {
        away[1] = if level { 0.0 } else { away[1].max(0.0) };
    } else if level {
        away = UP;
    }
    let long = length(away);
    if long < NEAR {
        return UP;
    }
    let straight = away.map(|value| value / long);
    let ways = (0..3).filter(|&axis| away[axis].abs() > NEAR).map(|axis| {
        std::array::from_fn(|own| if own == axis { 1.0_f64.copysign(away[axis]) } else { 0.0 })
    });
    let far = |&way: &Point| travel(own, way, placed, gap);
    let shortest = first_least(ways, far).unwrap_or(straight);
    if far(&straight) <= STRAIGHT_OUT * far(&shortest) { straight } else { shortest }
}

/// How far *own* goes along *way* until it is *gap* clear of every box in *placed*.
pub fn travel(own: &Ends, way: Point, placed: &[Ends], gap: f64) -> f64 {
    let slack = NEAR * (1.0 + gap);
    let meets = |here: &Ends, other: &Ends, axis: usize| {
        here[axis] < other[axis + 3] + gap - slack && here[axis + 3] > other[axis] - gap + slack
    };
    // Where it does not move, what it is clear of never blocks it.
    let still = |other: &&Ends| (0..3).all(|axis| way[axis] != 0.0 || meets(own, other, axis));
    let placed: Vec<&Ends> = placed.iter().filter(still).collect();
    let mut moving = (0..3).filter(|&axis| way[axis] != 0.0);
    if let (Some(axis), None) = (moving.next(), moving.next()) {
        return past(own, way, axis, &placed, gap, slack);
    }
    let mut far = 0.0;
    loop {
        let here = at(own, scaled(way, far));
        let blocking = placed.iter().filter(|other| (0..3).all(|axis| meets(&here, other, axis)));
        let Some(next) = blocking.map(|other| clear_of(own, way, other, gap)).reduce(f64::max)
        else {
            return far;
        };
        far = next;
    }
}

/// `travel` along one axis alone: past all in the order it meets them.
fn past(own: &Ends, way: Point, axis: usize, placed: &[&Ends], gap: f64, slack: f64) -> f64 {
    let ahead = way[axis] > 0.0;
    let mut met: Vec<(f64, usize)> = placed
        .iter()
        .enumerate()
        .map(|(number, other)| {
            let meets = if ahead {
                other[axis] - gap + slack - own[axis + 3]
            } else {
                own[axis] - other[axis + 3] - gap + slack
            };
            (meets, number)
        })
        .collect();
    met.sort_by(|one, two| one.0.total_cmp(&two.0).then(one.1.cmp(&two.1)));
    let mut far = 0.0;
    for (meets, number) in met {
        if meets >= far {
            break; // it comes to stand before this one and all after it
        }
        let clear = clear_of(own, way, placed[number], gap);
        if far < clear - slack {
            far = clear;
        }
    }
    far
}

/// The way until *own* has passed *other* on one of the axes.
fn clear_of(own: &Ends, way: Point, other: &Ends, gap: f64) -> f64 {
    let lengths = (0..3).filter_map(|axis| {
        if way[axis] > NEAR {
            Some((other[axis + 3] + gap - own[axis]) / way[axis])
        } else if way[axis] < -NEAR {
            Some((other[axis] - gap - own[axis + 3]) / way[axis])
        } else {
            None
        }
    });
    lengths.fold(f64::INFINITY, f64::min)
}

/// The way straight from *centre*, or, *level*, from the upright axis through it, and how far.
/// What is right there goes up.
fn outward(own: &Ends, centre: Point, level: bool) -> (Point, f64) {
    let at = middle(own);
    let mut away: Point = std::array::from_fn(|axis| at[axis] - centre[axis]);
    if level {
        away[1] = 0.0;
    }
    let distance = length(away);
    if distance <= 0.01 * diagonal(own) + NEAR {
        return (UP, 0.0);
    }
    (away.map(|value| value / distance), GROWS * distance)
}

/// The way to the *step* of *steps* on a spiral around the box *whole*, which is once more as
/// high as that, and how far; the first stays.
fn up_the_spiral(own: &Ends, whole: &Ends, step: usize, steps: usize) -> (Point, f64) {
    if step == 0 {
        return (UP, 0.0);
    }
    let wide = (whole[3] - whole[0]).max(whole[5] - whole[2]);
    let (centre, at) = (middle(whole), middle(own));
    let rise = (whole[4] - whole[1]) * step as f64 / steps.saturating_sub(1).max(1) as f64;
    let (sin, cos) = (step as f64 * TURN).sin_cos();
    let there = [centre[0] + WIDE * wide * cos, at[1] + rise, centre[2] + WIDE * wide * sin];
    let way: Point = std::array::from_fn(|axis| there[axis] - at[axis]);
    let long = length(way);
    if long > NEAR { (way.map(|value| value / long), long) } else { (UP, 0.0) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUSE: Ends = [0.0, 0.0, 0.0, 10.0, 6.0, 10.0];
    const TOWER: Ends = [2.0, 0.0, 2.0, 4.0, 9.0, 4.0];
    const SHED: Ends = [9.0, 0.0, 3.0, 13.0, 3.0, 6.0];

    fn are_clear(boxes: &[Ends], laid: &Layout, gap: f64) {
        let there: Vec<Ends> =
            (0..boxes.len()).map(|own| at(&boxes[own], laid.offsets[own])).collect();
        for one in 0..there.len() {
            for two in 0..one {
                let clear = (0..3).any(|axis| {
                    there[one][axis] - there[two][axis + 3] > gap * 0.99
                        || there[two][axis] - there[one][axis + 3] > gap * 0.99
                });
                assert!(clear, "{one} meets {two}");
            }
        }
    }

    #[test]
    fn all_are_clear_of_each_other_in_every_direction() {
        for (direction, name) in Direction::ALL {
            assert_eq!(direction.name(), name);
            let laid = spread(&[HOUSE, TOWER, SHED], direction, None);
            assert_eq!(laid.order.len(), 3);
            are_clear(&[HOUSE, TOWER, SHED], &laid, 0.5);
        }
    }

    #[test]
    fn what_stands_on_the_ground_is_lifted_off_it() {
        let ground = [-20.0, -0.2, -20.0, 30.0, 0.1, 30.0];
        let boxes = [ground, HOUSE, SHED];
        let laid =
            above_ground(&boxes, &[true, false, false], &[false; 3], Direction::Outward, None);
        assert_eq!(laid.offsets[0], STILL);
        assert!(laid.offsets[1][1] > 0.0);
        are_clear(&boxes, &laid, 0.4);
    }
}
