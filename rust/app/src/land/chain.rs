//! Place only the ordinary footprints of an automatic Anno 1800 chain.
//! The nearest translation is a viewer choice. The area reader supplies the
//! eligibility checks. Neither the material name nor its colour enters the search.
use anno_files::build_area_1800::Areas;
use anno_files::game::{Game, Which};
use anno_files::land::Land;

use super::{Pieces, Square};
use crate::journal::tells;

type Cell = [i32; 2];

/// Return the new crop origin, or keep the current piece when it already fits.
pub(super) fn translated(
    game: &Game,
    pieces: &Pieces,
    land: &Land,
    square: Square,
    plots: &[Vec<Cell>],
) -> Result<Option<[f64; 2]>, String> {
    if game.which != Which::Anno1800 || plots.is_empty() {
        return Err("no ordinary Anno 1800 chain footprints".into());
    }
    let grid = pieces.areas.get(land.island.clone(), || Areas::read(game, &land.island))?;
    let middle = land.start.map(|v| (v + land.wide / 2.0) as i32);
    let side = i32::try_from(grid.side()).map_err(|_| "oversized construction area grid")?;
    let (at, blocked) = nearest(middle, side, square, plots, |cell| grid.land(cell));
    let count = plots.iter().map(Vec::len).sum::<usize>();
    let Some(at) = at else {
        return Err(format!(
            "{}: no translation for {} footprints ({count} cells), {blocked} blocked at {middle:?}",
            land.island,
            plots.len()
        ));
    };
    tells(&format!(
        "chain ground on {}: {count} ordinary cells, {blocked} blocked footprints at {middle:?}, \
         using {at:?}. Coast, road-tool rules and runtime blockers are not checked",
        land.island
    ));
    Ok((at != middle).then(|| [0, 1].map(|i| square.start[i] + f64::from(at[i]))))
}

/// Test the containing cell of each sample. Within one footprint every cell
/// needs the same full ID. Different buildings are checked independently.
fn nearest(
    middle: Cell,
    side: i32,
    square: Square,
    plots: &[Vec<Cell>],
    land: impl Fn([usize; 2]) -> Option<u16>,
) -> (Option<Cell>, usize) {
    let fits = |at: Cell, plot: &[Cell]| {
        let mut first = None;
        !plot.is_empty()
            && plot.iter().all(|cell| {
                let [Some(x), Some(z)] = [0, 1].map(|i| at[i].checked_add(cell[i])) else {
                    return false;
                };
                if x < 0 || z < 0 || x >= side || z >= side {
                    return false;
                }
                let Some(id) = land([x as usize, z as usize]) else { return false };
                *first.get_or_insert(id) == id
            })
    };
    let blocked = plots.iter().filter(|p| !fits(middle, p)).count();
    if blocked == 0 {
        return (Some(middle), 0);
    }
    // Only the actual crop has to fit on the island. The unused remainder
    // of the original cache square must not rule out legal translations.
    let span = |v: f64| (-v).ceil() as i32..=(f64::from(side) - square.wide - v).floor() as i32;
    let [xs, zs] = square.start.map(span);
    let mut best = None;
    let mut distance = i64::MAX;
    for z in zs {
        for x in xs.clone() {
            let d = (i64::from(x) - i64::from(middle[0])).pow(2)
                + (i64::from(z) - i64::from(middle[1])).pow(2);
            if d < distance && plots.iter().all(|p| fits([x, z], p)) {
                best = Some([x, z]);
                distance = d;
            }
        }
    }
    (best, blocked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_valid_cells_and_resolves_ties_in_island_order() {
        let square = Square { start: [-1.0; 2], wide: 3.0 };
        let places = [vec![[0, 0]], vec![[1, 0]]];
        let area = |[x, _]: [usize; 2]| Some(x as u16 + 1);
        assert_eq!(nearest([2, 2], 5, square, &places, area), (Some([2, 2]), 0));
        let apart = [vec![[0, 0], [1, 0]]];
        assert_eq!(nearest([2, 2], 5, square, &apart, area), (None, 1));
        let except = |at| (at != [2, 2]).then_some(1);
        assert_eq!(nearest([2, 2], 5, square, &places, except), (Some([2, 1]), 1));
        assert_eq!(nearest([2, 2], 5, square, &places, |_| None), (None, 2));
    }

    #[test]
    fn checks_the_crop_boundary_and_allows_space_between_footprints() {
        let square = Square { start: [-1.5; 2], wide: 3.0 };
        let cells = [vec![[-1, 0]], vec![[1, 0]]];
        let row = |[x, z]: [usize; 2]| (x % 2 == 0 && z == 2).then_some(1);
        // [1,2] would fit both cells but its crop would start outside the island.
        // [3,2] leaves an unchecked cell at [3,2] between the two footprints.
        assert_eq!(nearest([2, 2], 5, square, &cells, row), (Some([3, 2]), 2));
    }
}
