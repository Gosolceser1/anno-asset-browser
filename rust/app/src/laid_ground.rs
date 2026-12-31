//! Anno 117: a quay or a pattern of the ground opens as an area, laid from its pieces as the game lays them
//! (`fields::ground`). The shape of the area is the viewer's own: one that has a place for each kind of piece.
use anno_files::catalogue::Ground;
use anno_files::game::Game;
use anno_files::scene::Stand;

use crate::fields;

/// Tiles across and rows.
const TILES: [usize; 2] = [15, 14];

/// Whether the area is there, *x* and *z* in tiles.
fn is_there([x, z]: [f32; 2]) -> bool {
    let from = |corner: [f32; 2]| [(x - corner[0]).abs(), (z - corner[1]).abs()];
    let near = |corner: [f32; 2]| from(corner)[0] + from(corner)[1];
    // A slanted corner, and a point that ends in the middle of a tile.
    let within = x + z > 4.0 && (x < 12.0 || x + from([14.5, 7.5])[1] < 14.5);
    // A notch from the side, one from above and a hole that meets it in the middle of a tile.
    let is_side = x + from([3.5, 8.5])[1] < 3.5;
    let is_top = z + from([8.5, 2.5])[0] < 2.5;
    within && !is_side && !is_top && near([8.5, 4.5]) > 2.0
}

/// The parts of its tiles, as `fields` counts them: right, down, left and up of the middle.
fn covers() -> Vec<bool> {
    let [across, rows] = TILES;
    let tiles = (0..rows).flat_map(|z| (0..across).map(move |x| [x as f32 + 0.5, z as f32 + 0.5]));
    let sides = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]];
    tiles
        .flat_map(|own| sides.map(|to| is_there([0, 1].map(|at| own[at] + to[at] / 3.0))))
        .collect()
}

/// The pieces of that *ground*, and what of it is not drawn.
pub fn of(game: &Game, ground: &Ground) -> Result<(Vec<Stand>, Option<String>), String> {
    let (all, bare) =
        fields::ground(game, &ground.files, ground.is_directed, &covers(), 4 * TILES[0])?;
    if all.is_empty() {
        return Err("no piece of it has a name that says where it lies".into());
    }
    let lacks = (bare > 0).then(|| format!("{bare} tiles of the ground that no piece fits on"));
    Ok((all, lacks))
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_files::catalogue::Catalogue;

    #[test]
    fn the_area_has_a_tile_for_each_kind_of_piece() {
        let covers = covers();
        let mut kinds = std::collections::HashSet::new();
        for own in covers.chunks(4) {
            let many = own.iter().filter(|own| **own).count();
            kinds.insert((many, many == 2 && own[0] == own[2]));
        }
        let all = [(0, false), (1, false), (2, false), (2, true), (3, false), (4, false)];
        assert_eq!(kinds, all.into());
    }

    /// Every ground of Anno 117: how many of its pieces the area shows and what stays bare.
    #[test]
    #[ignore = "needs Anno 117 (ANNO_GAMES)"]
    fn every_ground_is_laid() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let all = Catalogue::read(&game).unwrap();
            for thing in &all.things {
                let Some(ground) = thing.files.first().and_then(|own| all.ground(own)) else {
                    continue;
                };
                let kinds = ground.files.len();
                match of(&game, ground) {
                    Ok((stands, lacks)) => {
                        let used: std::collections::HashSet<_> =
                            stands.iter().map(|own| &own.cfg).collect();
                        let is = if ground.is_directed { ", directed" } else { "" };
                        println!(
                            "{} / {}: {} pieces, {} of {kinds} files{is} {}",
                            thing.group,
                            thing.name,
                            stands.len(),
                            used.len(),
                            lacks.unwrap_or_default()
                        );
                    }
                    Err(why) => println!("{} / {}: NOT LAID: {why}", thing.group, thing.name),
                }
            }
        }
    }
}
