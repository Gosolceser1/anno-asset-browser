//! The two columns of names beside an open model: who stands on which side, in which order and
//! how high (app/exploded_labels.py, exploded_names.py and floor_order.py).
use crate::outline::Outline;
use crate::seen_box::Spot;

const MOST: usize = 24;
/// Pixels: between the model and the names, the names and the picture's edge, two names.
const AWAY: f64 = 28.0;
const EDGE: f64 = 8.0;
const BETWEEN: f64 = 4.0;
/// Of the model's width: what is this far left is named there; so far past the middle a name
/// changes sides; a line may pass this much of another part.
const TO_THE_LEFT: f64 = 0.15;
const STAYS: f64 = 0.08;
const BESIDE: f64 = 0.1;
/// Pixels a part has to be under the next one to change places.
const SWAPS: f64 = 12.0;
/// Name heights that a name may stand above or below its line's start; for one that is there.
const LEVEL: f64 = 1.6;
const KEPT: f64 = 2.4;
/// What a building stands on, what stays around it and, over those, its floors.
const UNDER: i32 = 2;

/// Where the name of a part stands in its column, counted from the top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub left: bool,
    pub rank: usize,
}

/// Of each part its place, None for one without a name.
pub type Layout = Vec<Option<Place>>;

/// A part that may get a name, the most important first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    /// Where its line would start on the left and on the right.
    pub starts: [Spot; 2],
    pub size: [f64; 2],
    /// It has a name in any case.
    pub always: bool,
    /// Its name goes right though the part is not there.
    pub right: bool,
}

/// What tells which name belongs over which other one.
#[derive(Clone, Copy)]
pub struct Floor {
    pub part: u32,
    /// Below 0 for a whole part.
    pub unit: i32,
    /// 0 for the ground, 1 for the yard, below 0 for all else.
    pub land: i32,
    /// Its low end and its middle.
    pub low: f64,
    pub middle: f64,
    /// It keeps its name even when its line crosses the model.
    pub numbered: bool,
}

/// The picture: how wide the model is there, the picture itself, what is taken of its lower
/// left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub span: [f64; 2],
    pub wide: f64,
    pub high: f64,
    pub taken: [f64; 2],
}

/// Where a name begins that stands on the left of what is *span* wide.
fn left_of(span: [f64; 2], wide: f64) -> f64 {
    EDGE.max(span[0].round_ties_even() - AWAY - wide)
}

pub fn sides_of(ends: &[[f64; 2]], span: [f64; 2], before: &Layout) -> Vec<bool> {
    let wide = span[1] - span[0];
    let centre = (span[0] + span[1]) / 2.0 - TO_THE_LEFT * wide;
    let side = |(ends, before): (&[f64; 2], &Option<Place>)| {
        let stays = match before {
            None => 0.0,
            Some(place) if place.left => STAYS,
            Some(_) => -STAYS,
        };
        (ends[0] + ends[1]) / 2.0 < centre + stays * wide
    };
    ends.iter().zip(before).map(side).collect()
}

/// Of each part whether its name goes right, as something is where it would stand on the left:
/// nobody when the right column has no place for all.
pub fn beside_the_card(parts: &[Part], room: &Room, before: &Layout) -> Vec<bool> {
    let widest = parts.iter().map(|part| part.size[0]).fold(f64::NEG_INFINITY, f64::max);
    let all: f64 = parts.iter().map(|part| part.size[1] + BETWEEN).sum();
    if left_of(room.span, widest) >= room.taken[0] || all > room.high - 2.0 * EDGE {
        return vec![false; parts.len()];
    }
    let top = room.high - EDGE - room.taken[1];
    let below = |(part, before): (&Part, &Option<Place>)| {
        let stays = before.is_some_and(|place| !place.left);
        part.starts[0][1] > top - if stays { SWAPS } else { 0.0 }
    };
    parts.iter().zip(before).map(below).collect()
}

/// The side and rank of each part; *heights*: where its line starts.
fn layout_of(parts: &[Part], heights: &[f64], span: [f64; 2], before: &Layout) -> Layout {
    let ends: Vec<_> = parts.iter().map(|part| part.starts.map(|spot| spot[0])).collect();
    let left = sides_of(&ends, span, before);
    let mut order: Vec<usize> = (0..parts.len()).filter(|&key| before[key].is_some()).collect();
    order.sort_by_key(|&key| before[key].map(|place| place.rank));
    let mut swapped = true;
    while swapped {
        swapped = false;
        for at in 1..order.len() {
            if heights[order[at - 1]] > heights[order[at]] + SWAPS {
                order.swap(at - 1, at);
                swapped = true;
            }
        }
    }
    let mut new: Vec<usize> = (0..parts.len()).filter(|&key| before[key].is_none()).collect();
    new.sort_by(|&one, &two| heights[one].total_cmp(&heights[two]));
    for key in new {
        let at = order.iter().position(|&other| heights[other] > heights[key]);
        order.insert(at.unwrap_or(order.len()), key);
    }
    let mut found = vec![None; parts.len()];
    for (rank, key) in order.into_iter().enumerate() {
        found[key] = Some(Place { left: left[key] && !parts[key].right, rank });
    }
    found
}

/// Whether the name of *key* belongs over the *other* one.
fn above(key: &Floor, other: &Floor) -> bool {
    let is_deep = |floor: &Floor, land: &Floor| floor.unit == 0 && floor.middle < land.low;
    let level = |own: &Floor| match own.land {
        0.. => Some(own.land),
        _ => (own.unit >= 0).then_some(UNDER),
    };
    let (Some(here), Some(there)) = (level(key), level(other)) else { return false };
    if here < UNDER && there == UNDER && is_deep(other, key) {
        return true;
    }
    if there < UNDER && here == UNDER && is_deep(key, other) {
        return false;
    }
    here > there
        || here == there && here == UNDER && key.part == other.part && key.unit > other.unit
}

fn by_rank(layout: &Layout) -> Vec<(usize, Place)> {
    let mut found: Vec<_> =
        layout.iter().enumerate().filter_map(|(key, place)| Some((key, (*place)?))).collect();
    found.sort_by_key(|(_, place)| place.rank);
    found
}

/// *layout* with the names of each column in the order that `above` asks for, the others as
/// near to their place as can be.
fn in_order(layout: &Layout, floors: &[Floor]) -> Layout {
    let (mut rest, mut found) = (by_rank(layout), vec![None; layout.len()]);
    for rank in 0..rest.len() {
        let free = |&(key, place): &(usize, Place)| {
            !rest.iter().any(|&(other, there)| {
                other != key && there.left == place.left && above(&floors[other], &floors[key])
            })
        };
        let at = rest.iter().position(free).unwrap_or(0);
        let (key, place) = rest.remove(at);
        found[key] = Some(Place { rank, ..place });
    }
    found
}

/// Where the names of a column start, `(the height each belongs at, how high it is)` from the
/// top: next to that height, and where they would cover each other as far above it as below it.
fn tops(names: &[(f64, f64)], lowest: f64) -> Vec<f64> {
    let (mut groups, mut above): (Vec<(f64, f64)>, f64) = (Vec::new(), 0.0);
    for &(level, high) in names {
        let (mut like, mut many) = (level - high / 2.0 - above, 1.0);
        while let Some(&(one, before)) = groups.last().filter(|last| last.0 >= like) {
            like = (one * before + like * many) / (before + many);
            many += before;
            groups.pop();
        }
        groups.push((like, many));
        above += high + BETWEEN;
    }
    let (lowest, mut above) = (lowest - (above - BETWEEN), 0.0);
    let likes = groups.iter().flat_map(|&(like, many)| std::iter::repeat_n(like, many as usize));
    let start = |(like, &(_, high)): (f64, &(f64, f64))| {
        let found = EDGE.max(like.min(lowest)).round_ties_even() + above;
        above += high + BETWEEN;
        found
    };
    likes.zip(names).map(start).collect()
}

/// Of the parts with these *keys*, the most important first, `(key, [left, top])` of the names.
/// *heights*: of each part, where its line starts. They follow the *outline*, or the span.
pub fn beside(
    keys: &[usize],
    parts: &[Part],
    heights: &[f64],
    room: &Room,
    layout: &Layout,
    outline: Option<&Outline>,
) -> Vec<(usize, Spot)> {
    let mut found = Vec::new();
    for side in [false, true] {
        let on_side = |&&key: &&usize| layout[key].is_some_and(|place| place.left == side);
        let mut items: Vec<usize> = keys.iter().take(MOST).filter(on_side).copied().collect();
        let covers = |&key: &usize| left_of(room.span, parts[key].size[0]) < room.taken[0];
        let mut lowest = room.high - EDGE;
        if side && items.iter().any(covers) {
            lowest -= room.taken[1];
        }
        let mut all: f64 = items.iter().map(|&key| parts[key].size[1] + BETWEEN).sum();
        while all - BETWEEN > lowest - EDGE {
            let Some(key) = items.pop() else { break };
            all -= parts[key].size[1] + BETWEEN;
        }
        items.sort_by_key(|&key| layout[key].map(|place| place.rank));
        let names: Vec<_> = items.iter().map(|&key| (heights[key], parts[key].size[1])).collect();
        for (key, top) in items.into_iter().zip(tops(&names, lowest)) {
            let [wide, high] = parts[key].size;
            let ends = outline.map_or(room.span, |own| own.reach(top - high, top + 2.0 * high));
            let left = if side {
                left_of(ends, wide)
            } else {
                let mut left = ends[1].round_ties_even() + AWAY;
                if top + high > room.high - room.taken[1] {
                    left = left.max(room.taken[0] + EDGE);
                }
                left.min(room.wide - EDGE - wide)
            };
            found.push((key, [left, top]));
        }
    }
    found
}

/// Whether the line of *part*, whose name had to go right, would start on the left half of the
/// model and cross what stands there. *others*: the left, right, top and bottom of every part.
fn crosses_the_model(part: &Part, kept: bool, span: [f64; 2], others: &[[f64; 4]]) -> bool {
    let ([x, y], kept) = (part.starts[1], if kept { SWAPS } else { 0.0 });
    let far = x + BESIDE * (span[1] - span[0]);
    x < (span[0] + span[1]) / 2.0 - kept
        && others
            .iter()
            .any(|&[_, right, top, bottom]| right > far && top + kept < y && y < bottom - kept)
}

type Line = [Spot; 2];

fn cross(one: Line, two: Line) -> bool {
    let turn =
        |a: Spot, b: Spot, c: Spot| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    turn(one[0], one[1], two[0]) * turn(one[0], one[1], two[1]) < 0.0
        && turn(two[0], two[1], one[0]) * turn(two[0], two[1], one[1]) < 0.0
}

/// The names of all parts as they come to rest.
pub struct Columns<'a> {
    pub parts: &'a [Part],
    pub floors: &'a [Floor],
    /// Whether what `floors` tells counts: something is a floor.
    pub ordered: bool,
    pub room: Room,
    pub others: &'a [[f64; 4]],
    pub around: &'a [Spot],
}

impl Columns<'_> {
    /// The sides and order of those that get a name; *before*: those of the last picture.
    pub fn arranged(&self, before: &Layout) -> Layout {
        let (parts, room) = (self.parts, &self.room);
        let mut layout = vec![None; parts.len()];
        // As high as its line starts on the side that it is on.
        let left = self.sides(before);
        let heights: Vec<f64> = parts
            .iter()
            .zip(&left)
            .map(|(part, &left)| part.starts[usize::from(!left)][1])
            .collect();
        layout.clone_from(&layout_of(parts, &heights, room.span, before));
        if self.ordered {
            layout = in_order(&layout, self.floors);
        }
        let named = self.chosen(&layout, &heights, before);
        for (key, place) in layout.iter_mut().enumerate() {
            if !named.contains(&key) {
                *place = None;
            }
        }
        self.uncrossed(layout, &heights)
    }

    /// Whether the name of each goes left.
    pub fn sides(&self, before: &Layout) -> Vec<bool> {
        let ends: Vec<_> = self.parts.iter().map(|part| part.starts.map(|spot| spot[0])).collect();
        let sides = sides_of(&ends, self.room.span, before);
        sides.iter().zip(self.parts).map(|(&left, part)| left && !part.right).collect()
    }

    /// Those that get a name: as many as can stand next to what they name.
    fn chosen(&self, layout: &Layout, heights: &[f64], before: &Layout) -> Vec<usize> {
        let (parts, span) = (self.parts, self.room.span);
        let near = |&key: &usize| {
            let part = &parts[key];
            let may_be_far = part.always || !part.right || self.floors[key].numbered;
            may_be_far || !crosses_the_model(part, before[key].is_some(), span, self.others)
        };
        let mut order: Vec<usize> = (0..parts.len()).filter(near).collect();
        if order.is_empty() {
            order.push(0);
        }
        let mut found: Vec<usize> =
            order.iter().copied().filter(|&key| parts[key].always).collect();
        if found.is_empty() {
            found.push(order[0]);
        }
        let sure = found.clone();
        for key in order.into_iter().filter(|key| !sure.contains(key)) {
            found.push(key);
            let places = beside(&found, parts, heights, &self.room, layout, None);
            let level = |&(own, [_, top]): &(usize, Spot)| {
                let high = parts[own].size[1];
                let away = (top + high / 2.0 - heights[own]).abs() / high;
                sure.contains(&own) || away <= if before[own].is_some() { KEPT } else { LEVEL }
            };
            if !places.iter().any(|place| place.0 == key) || !places.iter().all(level) {
                found.pop();
            }
        }
        found
    }

    /// *layout* with names swapped until no two lines of a column cross where that can be had.
    fn uncrossed(&self, mut layout: Layout, heights: &[f64]) -> Layout {
        let outline = (!self.around.is_empty()).then(|| Outline::around(self.around));
        let keys: Vec<usize> = (0..layout.len()).filter(|&key| layout[key].is_some()).collect();
        for _again in 0..keys.len() * keys.len() {
            let mut places =
                beside(&keys, self.parts, heights, &self.room, &layout, outline.as_ref());
            // The right column comes first, each from the top.
            places.sort_by_key(|&(key, _)| layout[key].map(|place| (place.left, place.rank)));
            let line = |(key, [left, top]): (usize, Spot), on_left: bool| {
                let [wide, high] = self.parts[key].size;
                let end = [if on_left { left + wide } else { left }, top + high / 2.0];
                [self.parts[key].starts[usize::from(!on_left)], end]
            };
            let crossing = places.windows(2).find_map(|pair| {
                let (a, b) = (pair[0].0, pair[1].0);
                let (one, two) = (layout[a]?, layout[b]?);
                let kept = self.ordered && above(&self.floors[a], &self.floors[b]);
                let crosses =
                    one.left == two.left && cross(line(pair[0], one.left), line(pair[1], two.left));
                (crosses && !kept).then_some((a, b))
            });
            let Some((a, b)) = crossing else { break };
            layout.swap(a, b);
        }
        layout
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: Room = Room { span: [400.0, 600.0], wide: 1000.0, high: 500.0, taken: [0.0, 0.0] };

    fn part(x: f64, y: f64) -> Part {
        let starts = [[x - 10.0, y], [x + 10.0, y]];
        Part { starts, size: [80.0, 20.0], always: false, right: false }
    }

    fn floor(unit: i32) -> Floor {
        Floor { part: 0, unit, land: -1, low: 0.0, middle: 1.0, numbered: true }
    }

    #[test]
    fn names_that_would_cover_each_other_move_apart_alike() {
        assert_eq!(tops(&[(100.0, 20.0), (100.0, 20.0)], 400.0), [78.0, 102.0]);
        assert_eq!(tops(&[(-50.0, 20.0)], 400.0), [EDGE]);
        assert_eq!(tops(&[(900.0, 20.0)], 400.0), [380.0]);
    }

    #[test]
    fn a_floor_stands_over_the_one_under_it_however_it_looks() {
        let parts = [part(550.0, 100.0), part(550.0, 115.0)];
        let columns = Columns {
            parts: &parts,
            floors: &[floor(0), floor(1)],
            ordered: true,
            room: ROOM,
            others: &[],
            around: &[],
        };
        let found = columns.arranged(&vec![None; 2]);
        assert_eq!(found[1], Some(Place { left: false, rank: 0 }));
        assert_eq!(found[0], Some(Place { left: false, rank: 1 }));
    }

    #[test]
    fn what_has_no_room_beside_its_part_goes_without() {
        let parts = vec![part(550.0, 250.0); 9];
        let columns = Columns {
            parts: &parts,
            floors: &[Floor { unit: -1, ..floor(0) }; 9],
            ordered: false,
            room: ROOM,
            others: &[],
            around: &[],
        };
        let named = columns.arranged(&vec![None; 9]).iter().flatten().count();
        assert!((2..9).contains(&named), "{named}");
    }
}
