//! The directions of the exploded view that set things down beside each other on the ground: all
//! pieces in rows, or the floors of each building beside it (app/exploded_trays.py). Unlike in
//! the others, each thing has a place to go to, not a way to go along. The sizes are the
//! viewer's own, not game rules.
use std::ops::Range;

use super::STILL;
use super::spread::{GAP_SHARE, Layout, at, scaled, sorted_by, travel};
use crate::cutting::ground::rise;
use crate::cutting::room::{Ends, around, diagonal, middle, summed};
use crate::turning::Point;

/// Free space between two floors, of the whole's diagonal.
const FLOOR_GAP: f64 = 0.06;
/// The rows of pieces are together so much wider than deep.
const BROADER: f64 = 1.5;

fn size(own: &Ends, axis: usize) -> f64 {
    own[axis + 3] - own[axis]
}

/// *boxes* in rows, the deepest first, around where the whole stands. The *ground* stays, and
/// the rows are just above it.
pub fn in_rows(boxes: &[Ends], ground: &[bool]) -> Layout {
    let Some(whole) = around(boxes) else { return Layout::default() };
    let still = vec![STILL; boxes.len()];
    let mut offsets = still.clone();
    let has_moving = ground.contains(&false);
    let stays = |number: usize| has_moving && ground[number];
    let gap = GAP_SHARE * diagonal(&whole);
    let tops = (0..boxes.len()).filter(|&number| stays(number)).map(|number| boxes[number][4]);
    let level = tops.reduce(f64::max).map_or(whole[4] - rise(&whole), |top| top + gap);
    let mut order = sorted_by(boxes.len(), |number| -size(&boxes[number], 2));
    order.retain(|&number| !stays(number));
    let moving = || (0..boxes.len()).filter(|&number| !stays(number)).map(|number| &boxes[number]);
    let area = summed(moving().map(|own| (size(own, 0) + gap) * (size(own, 2) + gap)));
    let limit = moving().map(|own| size(own, 0)).fold((area * BROADER).sqrt(), f64::max);
    let mut rows: Vec<Vec<(usize, f64)>> = vec![Vec::new()];
    let mut right = 0.0;
    for &number in &order {
        let wide = size(&boxes[number], 0);
        if rows.last().is_some_and(|row| !row.is_empty()) && right + wide > limit {
            rows.push(Vec::new());
            right = 0.0;
        }
        if let Some(row) = rows.last_mut() {
            row.push((number, right));
        }
        right += wide + gap;
    }
    // The first of a row is the deepest.
    let depth = |row: &[(usize, f64)]| size(&boxes[row[0].0], 2);
    let deep = summed(rows.iter().map(|row| depth(row) + gap)) - gap;
    let centre = middle(&whole);
    let mut back = centre[2] - deep * 0.5;
    for row in &rows {
        let (last, start) = row[row.len() - 1];
        let left = centre[0] - (start + size(&boxes[last], 0)) * 0.5;
        for &(number, along) in row {
            let own = &boxes[number];
            let aside = (depth(row) - size(own, 2)) * 0.5;
            offsets[number] = [left + along - own[0], level - own[1], back + aside - own[2]];
        }
        back += depth(row) + gap;
    }
    let grounds = (0..boxes.len()).filter(|&number| stays(number));
    Layout { order: grounds.chain(order).collect(), offsets, ways: still }
}

/// The upper floors of each building taken down: a row for each building, beside all of the
/// model, the lowest floor stays where it is. *floors*: for each building the numbers of its
/// floors, lowest first; *right*: the level way that the rows go.
pub fn beside_the_house(boxes: &[Ends], floors: &[Range<usize>], right: Point) -> Layout {
    let Some(mut whole) = around(boxes) else { return Layout::default() };
    let mut offsets = vec![STILL; boxes.len()];
    let (gap, ground) = (FLOOR_GAP * diagonal(&whole), whole[4] - rise(&whole));
    // All that stays is one, or a floor would come to stand in the yard.
    whole[1] = whole[1].min(ground);
    let mut placed = vec![whole];
    let mut levels = vec![0.0; boxes.len()];
    for own in floors {
        for number in own.clone().skip(1) {
            let (home, up) = (middle(&boxes[own.start]), middle(&boxes[number]));
            let start = [home[0] - up[0], ground - boxes[number][1], home[2] - up[2]];
            let far = travel(&at(&boxes[number], start), right, &placed, gap);
            let along = scaled(right, far);
            offsets[number] = std::array::from_fn(|axis| start[axis] + along[axis]);
            placed.push(at(&boxes[number], offsets[number]));
            levels[number] = (number - own.start) as f64;
        }
    }
    // The highest are the last, so they leave first and nothing goes through them.
    let order = sorted_by(boxes.len(), |number| levels[number]);
    Layout { ways: vec![STILL; boxes.len()], offsets, order }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floors_stand_beside_their_house() {
        let boxes = [[0.0, 0.0, 0.0, 4.0, 3.0, 4.0], [0.0, 3.0, 0.0, 4.0, 6.0, 4.0]];
        let laid = beside_the_house(&boxes, std::slice::from_ref(&(0..2)), [1.0, 0.0, 0.0]);
        assert_eq!(laid.offsets[0], STILL);
        assert_eq!(laid.offsets[1][1], -3.0);
        assert!(laid.offsets[1][0] > 4.0);
    }

    #[test]
    fn pieces_in_rows_do_not_meet() {
        let boxes = [[0.0, 0.0, 0.0, 4.0, 3.0, 4.0], [1.0, 1.0, 1.0, 2.0, 2.0, 2.0]];
        let laid = in_rows(&boxes, &[false; 2]);
        let there: Vec<Ends> = (0..2).map(|own| at(&boxes[own], laid.offsets[own])).collect();
        assert!(there[0][3] < there[1][0] || there[0][5] < there[1][2]);
        assert_eq!((there[0][1], there[1][1]), (0.0, 0.0));
    }
}
