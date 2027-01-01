//! Pictures on the ground that lie over each other. The games draw them one after the other at the same height; glTF knows
//! no such order, so other programs show now one and now the other. Here each lies a little below what the game draws
//! over it. The uppermost keeps its height, so that all stay below the models.
use std::cmp::Reverse;

use anno_files::material::Turn;
use anno_files::parts::{Kind, Part};
use anno_files::skeleton::Matrix;

/// Between two that lie on each other. Ours, no value of a game: too little to see, enough to tell them apart.
const STEP: f64 = 0.004;

/// How far down that lies which comes under all others, where the lowest of them is that far down.
pub fn below(lowest: f64) -> f64 {
    lowest + STEP
}

/// The least and the most x and z that the square of a decal (`shapes::flat_square`) covers at *place*.
fn covers(place: &Matrix) -> [f64; 4] {
    let wide = place[0].abs() + place[8].abs();
    let deep = place[2].abs() + place[10].abs();
    [place[12] - wide, place[12] + wide, place[14] - deep, place[14] + deep]
}

/// The same *place* where its height is not 0. Many grounds of the games have `Extents.y` 0. For a flat square that is the same, but
/// such a matrix cannot be turned round, which glTF asks for (3.5.3), and Blender shows nothing of it.
pub fn with_a_height(mut place: Matrix) -> Matrix {
    if place[4..7] == [0.0; 3] {
        // Straight up from its plane, 1 long.
        let [a, b] = [&place[8..11], &place[..3]];
        let up = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let long = up.iter().map(|own| own * own).sum::<f64>().sqrt();
        if long > 0.0 {
            (0..3).for_each(|axis| place[4 + axis] = up[axis] / long);
        }
    }
    place
}

/// How far each of them goes down, from the uppermost to the lowest: a step below all that it touches.
fn down(all: &[[f64; 4]]) -> Vec<f64> {
    let mut layers: Vec<u32> = Vec::new();
    for (at, own) in all.iter().enumerate() {
        let touches = |other: &[f64; 4]| {
            let one = |a: usize, b: usize| own[a].max(other[a]) + STEP < own[b].min(other[b]);
            one(0, 1) && one(2, 3)
        };
        let above = (0..at).filter(|&other| touches(&all[other])).map(|other| layers[other] + 1);
        layers.push(above.max().unwrap_or(0));
    }
    layers.into_iter().map(|own| f64::from(own) * STEP).collect()
}

/// How far each of the *parts* goes down; 0 for all that is no picture on the ground.
pub fn lowered(parts: &[Part]) -> Vec<f64> {
    let turn = |at: usize| parts[at].materials.first().map_or(Turn::Last, |own| own.turn);
    let mut flat: Vec<usize> =
        (0..parts.len()).filter(|&at| matches!(parts[at].kind, Kind::Decal)).collect();
    flat.sort_by_key(|&at| {
        let place = if turn(at).first_on_top() { at } else { parts.len() - at };
        (Reverse(turn(at)), place)
    });
    let all: Vec<_> = flat.iter().map(|&at| covers(&parts[at].place.matrix())).collect();
    let mut found = vec![0.0; parts.len()];
    for (at, own) in flat.into_iter().zip(down(&all)) {
        found[at] = own;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_lies_on_each_other_goes_down() {
        let small = [-1.0, 1.0, -1.0, 1.0];
        let large = [-4.0, 4.0, -4.0, 4.0];
        let beside = [4.0, 6.0, -4.0, 4.0]; // it only touches the edge
        assert_eq!(down(&[small, large, beside, large]), [0.0, STEP, 0.0, 2.0 * STEP]);
    }

    #[test]
    fn a_ground_without_a_height_gets_one() {
        let flat: Matrix =
            std::array::from_fn(|at| if at % 5 == 0 { [2.7, 0.0, 3.0, 1.0][at / 5] } else { 0.0 });
        let own = with_a_height(flat);
        assert_eq!((own[0], &own[4..7], own[10]), (2.7, &[0.0, 1.0, 0.0][..], 3.0));
        assert_eq!(with_a_height(own), own);
    }

    #[test]
    fn a_turned_square_covers_more() {
        let turned: Matrix = std::array::from_fn(|at| match at {
            0 | 10 => 0.6,
            2 => -0.8,
            8 => 0.8,
            12 => 3.0,
            5 | 15 => 1.0,
            _ => 0.0,
        });
        let own = covers(&turned);
        let wanted = [1.6, 4.4, -1.4, 1.4];
        assert!(own.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1e-9));
    }

    #[test]
    fn the_first_of_a_pass_lies_on_top_but_not_of_what_is_baked() {
        assert!(Turn::Decal.first_on_top() && Turn::OverStreets.first_on_top());
        assert!(!Turn::Baked.first_on_top());
    }
}
