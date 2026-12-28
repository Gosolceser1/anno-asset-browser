//! The edges where the open view itself cut a wall into floors (app/cut_edges.py). The games have
//! no floors in their files; these lines have a colour of their own, so that nobody takes a cut
//! for a part of the game's model. They are where the wall's triangles meet the height of the cut.
use anno_crowd::cutting::split::Split;
use anno_effects::shape::Pose;

use crate::model::Model;
use crate::pieces::Pieces;

/// Of the wall's height: the edge lies this far off the wall's end.
const BESIDE: f64 = 0.001;
pub const COLOR: [f32; 3] = [1.0, 0.66, 0.2];

type Line = [[f64; 2]; 2];

/// One cut: its height, the piece below and the one above, how far off the wall its lines are,
/// and the lines, x and z of both ends.
struct Cut {
    height: f64,
    pieces: [usize; 2],
    beside: f64,
    lines: Vec<Line>,
}

#[derive(Default)]
pub struct Cuts(Vec<Cut>);

/// The line along which a triangle meets that *height*.
fn crossing([a, b, c]: [[f64; 3]; 3], height: f64) -> Option<Line> {
    let mut ends = Vec::with_capacity(2);
    for (from, to) in [(a, b), (b, c), (c, a)] {
        if (from[1] < height) != (to[1] < height) {
            let share = (height - from[1]) / (to[1] - from[1]);
            ends.push([0, 2].map(|axis| from[axis] + (to[axis] - from[axis]) * share));
        }
    }
    let own: Line = ends.try_into().ok()?;
    (own[0] != own[1]).then_some(own)
}

impl Cuts {
    /// Those of the *model*. The leaves of a bush have none: with a line around each it would be
    /// a ball of lines.
    pub fn of(model: &Model, pieces: &Pieces) -> Self {
        let split: &Split = &pieces.split;
        let mut found = Vec::new();
        for (&piece, own) in &split.stories {
            let Some(&last) = own.pieces.last() else { continue };
            let beside = BESIDE * (split.boxes[last][4] - split.boxes[piece][1]);
            let pairs = own.cuts.iter().zip(own.pieces.windows(2));
            found.push((piece, found_from(pairs, beside)));
        }
        let (numbers, each) =
            if model.rest.is_empty() { (&model.numbers, model.each) } else { (&model.rest, 3) };
        let place = |corner: u32| {
            let at = corner as usize * each;
            [0, 1, 2].map(|axis| f64::from(numbers[at + axis]))
        };
        for block in &model.blocks {
            if model.looks.get(block.material).is_some_and(|own| own.sway.is_some()) {
                continue;
            }
            for first in (block.corners.start as usize..block.corners.end as usize).step_by(3) {
                let Some(&number) = split.numbers.get(first / 3) else { continue };
                let Ok(at) = found.binary_search_by_key(&(number as usize), |own| own.0) else {
                    continue;
                };
                let corners = [0, 1, 2].map(|at| place(model.first_like[first + at]));
                for cut in &mut found[at].1 {
                    cut.lines.extend(crossing(corners, cut.height));
                }
            }
        }
        Self(found.into_iter().flat_map(|own| own.1).collect())
    }

    /// The ends of the lines where the pieces are now: on both sides of each cut that is open and
    /// not faded.
    pub fn lines(&self, poses: &[Pose]) -> Vec<[f32; 3]> {
        let mut found = Vec::new();
        for own in &self.0 {
            let [Some(below), Some(above)] = own.pieces.map(|at| poses.get(at)) else { continue };
            if below.way == above.way {
                continue;
            }
            for (pose, side) in [(below, own.beside), (above, -own.beside)] {
                if pose.faded != 0.0 {
                    continue;
                }
                let there = |[x, z]: [f64; 2]| {
                    let point = [x, own.height + side, z];
                    let turned = pose.spin.map_or([0.0; 3], |own| own.shift(pose.angle, point));
                    [0, 1, 2].map(|at| (point[at] + turned[at] + pose.way[at]) as f32)
                };
                found.extend(own.lines.iter().flatten().map(|&end| there(end)));
            }
        }
        found
    }
}

fn found_from<'a>(pairs: impl Iterator<Item = (&'a f64, &'a [usize])>, beside: f64) -> Vec<Cut> {
    let cut = |(&height, own): (&f64, &[usize])| Cut {
        height,
        pieces: [own[0], own[1]],
        beside,
        lines: Vec::new(),
    };
    pairs.map(cut).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_open_cut_has_a_line_on_both_sides() {
        let wall = [[0.0, 0.0, 0.0], [0.0, 4.0, 0.0], [4.0, 0.0, 0.0]];
        let lines: Vec<Line> = crossing(wall, 2.0).into_iter().collect();
        assert_eq!(lines, [[[0.0, 0.0], [2.0, 0.0]]]);
        assert!(crossing(wall, 9.0).is_none());
        let own = Cuts(vec![Cut { height: 2.0, pieces: [0, 1], beside: 0.0, lines }]);
        let still = Pose { way: [0.0; 3], angle: 0.0, faded: 0.0, spin: None };
        let up = Pose { way: [0.0, 3.0, 0.0], ..still };
        assert!(own.lines(&[still, still]).is_empty());
        assert_eq!(own.lines(&[still, up]).len(), 4);
        assert_eq!(own.lines(&[still, up])[3], [2.0, 5.0, 0.0]);
        assert_eq!(own.lines(&[still, Pose { faded: 1.0, ..up }]).len(), 2);
    }
}
