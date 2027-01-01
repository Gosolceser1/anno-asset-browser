//! The ground between a slanted street and a house of Anno 117 (`Street/PerSkinConfig/WedgeConfig`, four .cfg files, each a decal).
//! Read on 2026-12-31 in the exe.
//!
//! The game takes each tile as four triangles that meet in its middle: 0 towards +x, 1 +z, 2 -x, 3 -z. A triangle touches the
//! one across the border of the tile, and in its own tile the next (+1) and the one before (0x14226d5a0). What fills them:
//! - a straight link of streets fills all four of each tile on it (0x142ecec76);
//! - a slanted link fills the tiles on it, and of the two tiles beside each of its steps the two triangles that touch the
//!   corner it goes through (0x142ecebc8, 0x142ecebdd);
//! - a house fills its plot.
//!
//! An empty triangle that touches a house and a street gets one wedge (0x142ee18c0). Which one says what lies where
//! (0x14df40520, protected part: its number is 0 or 1 when the street is across the border and the house the next or the one
//! before, 2 or 3 when the house is across and the street the one before or the next), and that is what the names of the
//! settings say: `Tile_<across>_<next>_<before>`. It stands a third of a tile from the middle of its tile towards the border
//! (0x14226d760), turned by (triangle + 4 - t) & 3 quarters, t of its number: 3, 3, 1, 2 (0x142ee14cb).
//!
//! NOT here: houses that stand slanted themselves, so 0 and 1 do not come up yet; and what bit 11 of a triangle means, with
//! which the game takes one that has a street for an empty one (0x142ee1964).
use std::collections::{HashMap, HashSet};
use std::f64::consts::FRAC_PI_2;

use super::{Link, SAME};
use crate::cfg::{Node, Place, resolved};
use crate::program::Program;

/// Turns a wedge by its number.
const TURNS: (u64, &str) =
    (0x1_42EE_14D7, "83 f9 01 75 0d 41 b0 ?? eb 08 41 b0 ?? eb 03 41 b0 ?? 48 c1 ea 20");

/// Takes which part of a tile a triangle's place lies from the middle.
const PART: (u64, &str) =
    (0x1_4226_D7BB, "c5 fa 5e 05 ?? ?? ?? ?? c5 ea 58 c8 c5 f8 57 c0 49 c1 e8 20");

/// The files, by their numbers in the game.
const NAMES: [&str; 4] = [
    "tile_street_building_any",
    "tile_street_any_building",
    "tile_building_any_street",
    "tile_building_street_any",
];
/// The way from a tile to the one that its triangle touches.
const ACROSS: [[i64; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];

/// The four files of a street.
pub type Files = [String; 4];

/// A triangle: its tile, and its number there.
type Part = ([i64; 2], usize);

/// Of the *item* of a skin. None: it has none, or not all four.
pub fn files(item: &Node) -> Option<Files> {
    let own = item.child("wedgeconfig")?;
    let all = NAMES.map(|name| own.value(name));
    all.iter().all(|own| !own.is_empty()).then(|| all.map(|own| resolved("", own)))
}

/// What stands only in the program.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Numbers {
    /// By how many quarters less than its triangle each of the four is turned.
    turns: [usize; 4],
    /// One over how far from the middle of its tile a wedge stands.
    part: f64,
}

pub fn numbers(program: &Program) -> Option<Numbers> {
    let code = program.located(TURNS.0, TURNS.1)?.1;
    let [third, second, first] = [7, 12, 17].map(|at| code.get(at).map(|own| usize::from(*own)));
    let first = first?;
    let (at, code) = program.located(PART.0, PART.1)?;
    let part = super::float(program, at, &code, 4)?;
    Some(Numbers { turns: [first, first, second?, third?], part })
}

/// What the *links* fill, with the street.
fn filled(links: &[Link]) -> HashMap<Part, i64> {
    let mut found = HashMap::new();
    for own in links {
        let tile = |at: [f64; 2]| at.map(|own| own.floor() as i64);
        let (from, to) = (tile(own.from), tile(own.to));
        let far = [0, 1].map(|axis| to[axis] - from[axis]);
        let way = far.map(i64::signum);
        let steps = far[0].abs().max(far[1].abs());
        let is_slanted = way[0] != 0 && way[1] != 0;
        for step in 0..=steps {
            let at = [0, 1].map(|axis| from[axis] + step * way[axis]);
            let mut fills = |tile: [i64; 2], parts: &[usize]| {
                parts.iter().for_each(|part| {
                    found.entry((tile, *part)).or_insert(own.street);
                });
            };
            fills(at, &[0, 1, 2, 3]);
            if is_slanted && step < steps {
                let [x, z] = [usize::from(way[0] < 0) * 2, 1 + usize::from(way[1] < 0) * 2];
                // Beside the step: the tile that it would reach by z alone, and the one by x alone.
                fills([at[0], at[1] + way[1]], &[x, (z + 2) % 4]);
                fills([at[0] + way[0], at[1]], &[(x + 2) % 4, z]);
            }
        }
    }
    found
}

/// The wedges between *links* and the tiles that are *built* on, with the street of each and its number.
fn lie(links: &[Link], built: &HashSet<[i64; 2]>) -> Vec<(Part, i64, usize)> {
    let filled = filled(links);
    let mut found = Vec::new();
    let tiles: HashSet<[i64; 2]> = filled.keys().map(|own| own.0).collect();
    for tile in tiles.into_iter().filter(|own| !built.contains(own)) {
        for part in (0..4).filter(|own| !filled.contains_key(&(tile, *own))) {
            let across = [0, 1].map(|axis| tile[axis] + ACROSS[part][axis]);
            if !built.contains(&across) {
                continue;
            }
            let beside = [(1, 3), (3, 2)];
            let street = |(on, number)| Some((*filled.get(&(tile, (part + on) % 4))?, number));
            if let Some((street, number)) = beside.into_iter().find_map(street) {
                found.push(((tile, part), street, number));
            }
        }
    }
    found.sort_unstable();
    found
}

/// The files of the wedges, and where each stands. *files*: those of a street.
pub fn laid<'a>(
    links: &[Link],
    built: &HashSet<[i64; 2]>,
    numbers: &Numbers,
    files: impl Fn(i64) -> Option<&'a Files>,
) -> Vec<(i64, String, Place)> {
    let one = |((tile, part), street, number): (Part, i64, usize)| {
        let cfg = files(street)?[number].clone();
        let half = ((part + 4 - numbers.turns[number]) % 4) as f64 * FRAC_PI_2 / 2.0;
        let [x, z] =
            [0, 1].map(|axis| tile[axis] as f64 + 0.5 + ACROSS[part][axis] as f64 / numbers.part);
        let rotation = [0.0, -half.sin(), 0.0, half.cos()];
        Some((street, cfg, Place { position: [x, 0.0, z], rotation, ..Place::default() }))
    };
    let is_way =
        |own: &&Link| (own.from[0] - own.to[0]).abs() + (own.from[1] - own.to[1]).abs() > SAME;
    let links: Vec<Link> = links.iter().filter(is_way).copied().collect();
    lie(&links, built).into_iter().filter_map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(from: [i64; 2], to: [i64; 2]) -> Link {
        let [from, to] = [from, to].map(|own| own.map(|own| own as f64 + 0.5));
        Link { from, to, street: 7 }
    }

    #[test]
    fn a_slanted_street_fills_half_of_the_tiles_beside_it() {
        let own = filled(&[link([0, 0], [1, 1])]);
        let has = |tile: [i64; 2]| -> Vec<usize> {
            (0..4).filter(|part| own.contains_key(&(tile, *part))).collect()
        };
        assert_eq!((has([0, 0]), has([1, 1])), (vec![0, 1, 2, 3], vec![0, 1, 2, 3]));
        // The corner at (1, 1): of the tile at (0, 1) it is that of +x and -z, of the one at (1, 0) that of -x and +z.
        assert_eq!((has([0, 1]), has([1, 0])), (vec![0, 3], vec![1, 2]));
        assert_eq!(filled(&[link([1, 1], [0, 0])]), own);
        let own = filled(&[link([0, 1], [1, 0])]);
        assert!(own.contains_key(&([0, 0], 0)) && own.contains_key(&([0, 0], 1)));
        assert!(own.contains_key(&([1, 1], 2)) && own.contains_key(&([1, 1], 3)));
        assert_eq!(filled(&[link([0, 0], [3, 0])]).len(), 16);
    }

    #[test]
    fn a_wedge_lies_between_a_house_and_a_slanted_street_alone() {
        let built = |own: &[[i64; 2]]| own.iter().copied().collect::<HashSet<_>>();
        assert_eq!(lie(&[link([0, 0], [3, 0])], &built(&[[0, 1], [1, 1]])), vec![]);
        // Above (0, 1) a house: triangle 1 has it across, its next one (2) is bare and the one before (0) is street.
        let way = [link([0, 0], [1, 1])];
        assert_eq!(lie(&way, &built(&[[0, 2]])), vec![(([0, 1], 1), 7, 2)]);
        // To the left of it: triangle 2, its next one (3) is street.
        assert_eq!(lie(&way, &built(&[[-1, 1]])), vec![(([0, 1], 2), 7, 3)]);
        // On the tile itself: no room.
        assert_eq!(lie(&way, &built(&[[0, 1]])), vec![]);
    }
}
