//! Where floors start between the pieces of a part (floor_lines in app/exploded_layers.py).
use super::ground::rise;
use super::room::{Ends, area, around, first_least, first_most, height, middle};

/// Of a part's height: floors that start this near are one.
const NEAR_SHARE: f64 = 0.08;
/// Of the widest one's ground area, of those beside and above it: such a piece is a wall ring or
/// a roof.
const WIDE_SHARE: f64 = 0.4;
/// Of the widest one's of all: a chimney or a mast is neither.
pub const LEAST_WIDE: f64 = 0.1;
/// Of the part's height: a flatter one starts no floor.
const TALL_SHARE: f64 = 0.08;
/// Of the part's height: walls of two floors may overlap this much.
pub const THROUGH_SHARE: f64 = 0.045;
/// Of the walls' height: a roof starts, or a base ends, beyond it.
const ON_TOP_SHARE: f64 = 0.4;

/// The heights where floors start between *boxes*, lowest first, and where the roof does.
pub fn floor_lines(boxes: &[Ends]) -> (Vec<f64>, Option<f64>) {
    let Some(whole) = around(boxes) else { return (Vec::new(), None) };
    let high = rise(&whole);
    let walls = walls(boxes, high);
    // How far a box reaches past a height on the side where it reaches less.
    let through = |own: &Ends, cut: f64| (cut - own[1]).min(own[4] - cut);
    let mut cuts: Vec<f64> = walls
        .iter()
        .map(|own| own[1])
        .filter(|&cut| !walls.iter().any(|own| through(own, cut) > THROUGH_SHARE * high))
        .collect();
    cuts.sort_by(f64::total_cmp);
    cuts.dedup();
    // Two that start at almost the same height are one.
    let edges = with_base(far_enough(&cuts, THROUGH_SHARE * high), &walls, &whole);
    let eaves = eaves(&edges, &walls, &whole);
    (edges, eaves)
}

/// *edges*, lowest first, without those that start as good as where the one below does, in a
/// part of this *height*.
pub fn apart(edges: &[f64], height: f64) -> Vec<f64> {
    far_enough(edges, NEAR_SHARE * height)
}

fn far_enough(edges: &[f64], least: f64) -> Vec<f64> {
    let first = edges.first().copied();
    let others = edges.windows(2).filter(|pair| pair[1] - pair[0] > least).map(|pair| pair[1]);
    first.into_iter().chain(others).collect()
}

/// The tall and wide ones, in a part of this *height*.
pub fn walls(boxes: &[Ends], high: f64) -> Vec<Ends> {
    let tall: Vec<Ends> =
        boxes.iter().filter(|own| height(own) >= TALL_SHARE * high).copied().collect();
    let widest = tall.iter().map(area).fold(0.0, f64::max);
    let is_wall = |own: &&Ends| {
        let beside = tall.iter().filter(|other| other[4] > own[1] + THROUGH_SHARE * high);
        let most = beside.map(area).fold(area(own), f64::max);
        area(own) >= (LEAST_WIDE * widest).max(WIDE_SHARE * most)
    };
    tall.iter().filter(is_wall).copied().collect()
}

/// *cuts* with one more on a base that reaches up into the walls.
fn with_base(mut cuts: Vec<f64>, walls: &[Ends], whole: &Ends) -> Vec<f64> {
    let Some((number, base)) = first_least(walls.iter().enumerate(), |(_, own)| own[1]) else {
        return cuts;
    };
    let ceiling = cuts.iter().copied().find(|&cut| cut > base[1]).unwrap_or(whole[4]);
    let is_over = |(other, own): (usize, &Ends)| other == number || middle(own)[1] > base[4];
    if base[4] < ceiling
        && walls.iter().enumerate().all(is_over)
        && base[4] < base[1] + ON_TOP_SHARE * (ceiling - base[1])
    {
        cuts.push(base[4]);
        cuts.sort_by(f64::total_cmp);
    }
    cuts
}

/// The height at which a roof starts that the walls below reach into.
fn eaves(cuts: &[f64], walls: &[Ends], whole: &Ends) -> Option<f64> {
    let floor = cuts.iter().copied().rfind(|&cut| cut < whole[4]).unwrap_or(whole[1]);
    let (number, roof) = first_most(walls.iter().enumerate(), |(_, own)| own[4])?;
    let fits = |(other, own): (usize, &Ends)| {
        other == number
            || middle(own)[1] < roof[1]
            || own[1] >= roof[1]
            || (own[1] <= floor && area(own) < area(roof))
    };
    let is_on_top = roof[1] > floor + ON_TOP_SHARE * (whole[4] - floor);
    (is_on_top && walls.iter().enumerate().all(fits)).then_some(roof[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_floor_starts_where_a_wide_piece_does() {
        let floors = [[0.0, 0.0, 0.0, 10.0, 3.0, 10.0], [0.0, 3.0, 0.0, 10.0, 6.0, 10.0]];
        assert_eq!(floor_lines(&floors).0, [0.0, 3.0]);
        let chimney = [4.0, 2.0, 4.0, 5.0, 9.0, 5.0];
        assert_eq!(floor_lines(&[floors[0], floors[1], chimney]).0, [0.0, 3.0]);
    }

    #[test]
    fn floors_that_start_near_each_other_are_one() {
        assert_eq!(apart(&[0.0, 0.5, 5.0], 10.0), [0.0, 5.0]);
        assert!(apart(&[], 10.0).is_empty());
    }
}
