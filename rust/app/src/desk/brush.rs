//! The brush of the build mode for trees: which tiles of a pulled frame get one.
//!
//! Both games have the same rule, each in its own exe (read 2026-12-31). Anno 1800: 0x140b40d50, its tool
//! "Tree Painter", which looks at the frame at each move of the mouse and sends it off when the
//! button goes up. Anno 117: 0x143513790, the same tool; there it plants nothing in the end, as
//! nothing hands its tiles on, so planting by hand is OURS in that game. To find them again: the
//! number 45247 (B0BFh), by which both multiply the seed.
//!
//! With from and to the lowest tile and one past the highest, on each axis:
//! - middle = (from + to) / 2, a whole number, cut off towards 0. A map of the game has
//!   no tile below 0; a scene here has, and it is cut off downwards there, so that a wood is the
//!   same everywhere;
//! - a tile is in it when (x - middle x)^2 / (0.25 (to x - from x)^2) + the same of z <= 1;
//! - the middle tile gets a tree always, each other one by `chance` (`anno_files::brush`).
use super::street_way::Tile;

/// OURS: a frame to the horizon takes no more tiles than this along each axis.
const FAR: i32 = 150;

/// The tiles between the one where the frame began and the one under the mouse that get a tree.
/// *chance*: whether a tile gets one that is not in the middle.
pub fn takes(from: Tile, to: Tile, chance: impl Fn(Tile) -> bool) -> Vec<Tile> {
    let to = [0, 1].map(|axis| to[axis].clamp(from[axis] - FAR, from[axis] + FAR));
    let least = [0, 1].map(|axis| from[axis].min(to[axis]));
    let past = [0, 1].map(|axis| from[axis].max(to[axis]) + 1);
    let middle = [0, 1].map(|axis| (least[axis] + past[axis]).div_euclid(2));
    let far = |own: Tile, axis: usize| {
        let (off, wide) = (own[axis] - middle[axis], past[axis] - least[axis]);
        (off * off) as f32 / ((wide * wide) as f32 * 0.25)
    };
    let all = (least[0]..past[0]).flat_map(|x| (least[1]..past[1]).map(move |z| [x, z]));
    let is_in = |own: &Tile| far(*own, 0) + far(*own, 1) <= 1.0;
    all.filter(is_in).filter(|own| *own == middle || chance(*own)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_tile_gets_a_tree_whatever_chance_says() {
        assert_eq!(takes([7, 9], [7, 9], |_| false), [[7, 9]]);
        assert_eq!(takes([200, 200], [203, 203], |_| false), [[202, 202]]);
        assert_eq!(takes([-7, -10], [-7, -10], |_| false), [[-7, -10]]);
        assert_eq!(takes([-7, 9], [-7, 9], |_| false), [[-7, 9]]);
        let moved = takes([-50, -50], [-41, -46], |_| true).into_iter();
        let moved: Vec<_> = moved.map(|own| own.map(|own| own + 150)).collect();
        assert_eq!(moved, takes([100, 100], [109, 104], |_| true));
    }

    #[test]
    fn the_frame_is_an_oval() {
        let own = takes([100, 100], [109, 104], |_| true);
        assert!(!own.contains(&[100, 100]) && !own.contains(&[109, 104]), "no corners");
        assert!(own.contains(&[105, 102]) && own.contains(&[100, 102]));
        assert_eq!(own, {
            let mut back = takes([109, 104], [100, 100], |_| true);
            back.sort_unstable();
            back
        });
    }

    #[test]
    fn chance_thins_it_out_but_not_the_middle() {
        let own = takes([0, 0], [9, 9], |[x, z]| (x + z) % 2 == 1);
        assert!(own.contains(&[5, 5]));
        assert!(own.iter().all(|own| *own == [5, 5] || (own[0] + own[1]) % 2 == 1));
    }

    #[test]
    fn a_pull_to_the_horizon_ends_somewhere() {
        assert!(takes([0, 0], [i32::MAX, 0], |_| true).len() <= 151);
    }
}
