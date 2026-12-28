//! The way of a camera through a building that hangs in the air in pieces: `find` of
//! app/flown_through.py.
use crate::shape::{Pose, Way, plus};
use crate::space::{Cell, Space, WIDE, apart};

const FEW: f64 = 0.02; // of the corners are thrown farther than the way has to care for
const SMOOTHED: usize = 60; // times each point goes to between its two,
pub const POINTS: usize = 120; // of so many
pub const MOST: usize = 12_000; // triangles are looked at, at the most
const SOME: usize = 500; // corners tell where there is something to see

/// Each of so many triangles is looked at when a model has that *many*.
pub fn each(many: usize) -> usize {
    (many / MOST).max(1)
}

/// The *triangles* where the *poses* have their pieces; *piece_of*: the piece of each. What is not
/// drawn then is left out: `moved` of app/flown_through.py, which also takes only some of them.
pub fn moved(triangles: &[[Way; 3]], piece_of: &[u32], poses: &[Pose]) -> Vec<[Way; 3]> {
    let hangs = |(corners, &piece): (&[Way; 3], &u32)| {
        let pose = poses.get(piece as usize).filter(|pose| pose.faded < 1.0)?;
        let turned = |corner: Way| match &pose.spin {
            Some(spin) => plus(corner, spin.shift(pose.angle, corner)),
            None => corner,
        };
        Some(corners.map(|corner| plus(turned(corner), pose.way)))
    };
    triangles.iter().zip(piece_of).filter_map(hangs).collect()
}

/// A corner of each of some of the *triangles*, over the *ground*, evenly out of all.
pub fn some(triangles: &[[Way; 3]], ground: f64) -> Vec<Way> {
    let over: Vec<Way> = triangles.iter().map(|own| own[0]).filter(|own| own[1] > ground).collect();
    let every = over.len().div_ceil(SOME).max(1);
    over.into_iter().step_by(every).collect()
}

/// The points of the way, the middle of the place that it goes through, how near to that it is
/// slower, and where the most of the pieces are.
pub struct Found {
    pub points: [Way; POINTS],
    pub middle: Way,
    pub near: f64,
    pub heart: Way,
}

/// The way from the point *first* to *last* through what hangs there, None without any; nothing
/// goes under *ground*.
pub fn find(triangles: &[[Way; 3]], ground: f64, first: Way, last: Way) -> Option<Found> {
    let over = || triangles.iter().flatten().filter(|point| point[1] > ground);
    let (mut heart, mut low, mut high, mut reach) = ([0.0; 3], [0.0; 3], [0.0; 3], 0.0_f64);
    for axis in 0..3 {
        // Where most of it is: the few that are thrown the farthest do not count.
        let mut values: Vec<f64> = over().map(|point| point[axis]).collect();
        values.sort_by(f64::total_cmp);
        let (quarter, few) = (values.len() / 4, (values.len() as f64 * FEW) as usize);
        let half = &values[quarter..values.len() - quarter];
        reach = reach.max(0.5 * (half.last()? - half.first()?));
        heart[axis] = half.iter().sum::<f64>() / half.len() as f64;
        (low[axis], high[axis]) = (values[few], values[values.len() - 1 - few]);
    }
    low[1] = low[1].min(ground);
    let space = Space::new(triangles, low, high, ground);
    let through = space.widest(heart, reach.max(2.0 * space.cell))?;
    let there = space.way(entrance(&space, first, heart), through)?;
    let back = space.way(entrance(&space, last, heart), through)?;
    let mut line = vec![first];
    let cells = there.iter().chain(back[..back.len() - 1].iter().rev());
    line.extend(cells.map(|&cell| space.middle(cell)));
    line.push(last);
    let points = smoothed(spread(&line), &space);
    Some(Found { points, middle: space.middle(through), near: 2.0 * reach, heart })
}

/// The outermost cell on the way from *end* to the *middle*: around the pieces all are open.
fn entrance(space: &Space, end: Way, middle: Way) -> Cell {
    let mut enters = 0.0_f64;
    for axis in 0..3 {
        let (a, b, least) = (end[axis], middle[axis], space.low[axis]);
        let most = least + f64::from(space.counts[axis]) * space.cell;
        if a != b {
            enters = enters.max(((least - a) / (b - a)).min((most - a) / (b - a)));
        }
    }
    let on = |axis: usize| end[axis] + (middle[axis] - end[axis]) * enters;
    let [x, y, z] = space.of(std::array::from_fn(on));
    [x, y.max(space.lowest), z]
}

/// POINTS on the line through *points*, all as far apart.
fn spread(points: &[Way]) -> [Way; POINTS] {
    let mut ways = vec![0.0];
    for pair in points.windows(2) {
        ways.push(ways[ways.len() - 1] + apart(pair[0], pair[1]));
    }
    let (whole, mut at) = (ways[ways.len() - 1], 0);
    std::array::from_fn(|number| {
        let way = whole * number as f64 / (POINTS - 1) as f64;
        while at + 2 < points.len() && ways[at + 1] < way {
            at += 1;
        }
        let share = ((way - ways[at]) / (ways[at + 1] - ways[at]).max(1e-9)).min(1.0);
        let (a, b) = (points[at], points[at + 1]);
        std::array::from_fn(|axis| a[axis] + (b[axis] - a[axis]) * share)
    })
}

/// The same without corners; no point goes nearer to something than a cell.
fn smoothed(mut points: [Way; POINTS], space: &Space) -> [Way; POINTS] {
    let room = |point: Way| {
        let within = (0..3).all(|axis| {
            let end = space.low[axis] + f64::from(space.counts[axis]) * space.cell;
            (space.low[axis]..end).contains(&point[axis])
        });
        if within { space.room(space.of(point)) } else { WIDE }
    };
    for _time in 0..SMOOTHED {
        for at in 1..POINTS - 1 {
            let (a, b, c) = (points[at - 1], points[at], points[at + 1]);
            let goes = std::array::from_fn(|axis| 0.25 * a[axis] + 0.5 * b[axis] + 0.25 * c[axis]);
            if room(goes) >= room(b).min(2) {
                points[at] = goes;
            }
        }
    }
    points
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::{HOME, Spin};

    #[test]
    fn a_triangle_goes_with_its_piece_and_one_that_is_not_drawn_is_left_out() {
        let corners = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let poses = [
            Pose { way: [0.0, 5.0, 0.0], ..HOME },
            Pose { faded: 1.0, ..HOME },
            Pose { way: [1.0, 0.0, 0.0], angle: std::f64::consts::PI, ..HOME },
        ];
        // The third has no piece at all: it is left out too.
        let found = moved(&[corners; 4], &[0, 1, 2, 9], &poses);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0], [[0.0, 5.0, 0.0], [1.0, 5.0, 0.0], [0.0, 6.0, 0.0]]);
        // Without something to turn about a piece only goes its way.
        assert_eq!(found[1], [[1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [1.0, 1.0, 0.0]]);
    }

    #[test]
    fn a_piece_that_turns_takes_its_triangle_round_and_then_goes_its_way() {
        let spin = Spin { axis: [0.0, 1.0, 0.0], pivot: [0.0; 3] };
        let pose =
            Pose { way: [0.0, 0.0, 2.0], angle: std::f64::consts::PI, spin: Some(spin), ..HOME };
        let found = moved(&[[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.0]]], &[0], &[pose]);
        let near = |point: Way, other: Way| (0..3).all(|k| (point[k] - other[k]).abs() < 1e-9);
        // Half round the upright through the middle: x changes its side, what is on it stays.
        assert!(near(found[0][0], [-1.0, 0.0, 2.0]), "{:?}", found[0][0]);
        assert!(near(found[0][1], [0.0, 1.0, 2.0]), "{:?}", found[0][1]);
        assert!(near(found[0][2], [0.0, 0.0, 2.0]), "{:?}", found[0][2]);
    }

    #[test]
    fn of_a_large_model_only_some_triangles_are_looked_at() {
        assert_eq!(each(100), 1);
        assert_eq!(each(MOST), 1);
        assert_eq!(each(10 * MOST), 10);
    }

    /// A wall across, from the ground up, with a gap in the middle.
    fn wall() -> Vec<[Way; 3]> {
        let mut found = Vec::new();
        for (low, high) in [(-10.0, -2.0), (2.0, 10.0)] {
            let corners = [[low, 0.0, 0.0], [high, 0.0, 0.0], [high, 9.0, 0.0], [low, 9.0, 0.0]];
            found.push([corners[0], corners[1], corners[2]]);
            found.push([corners[0], corners[2], corners[3]]);
        }
        found
    }

    #[test]
    fn it_goes_through_the_gap_and_not_through_the_wall() {
        let ends = ([3.0, 3.0, -30.0], [3.0, 3.0, 30.0]);
        let way = find(&wall(), 0.0, ends.0, ends.1).unwrap();
        assert_eq!((way.points[0], way.points[POINTS - 1]), ends);
        for pair in way.points.windows(2) {
            if pair[0][2] <= 0.0 && pair[1][2] > 0.0 {
                assert!(pair[0][0].abs() < 2.0 || pair[0][1] > 9.0);
            }
        }
    }

    #[test]
    fn there_is_no_way_through_nothing() {
        assert!(find(&[], 0.0, [0.0; 3], [1.0; 3]).is_none());
    }
}
