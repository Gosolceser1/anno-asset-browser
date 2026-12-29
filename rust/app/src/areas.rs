//! A building with the ground that it works on (`anno_files::work_area`): its tiles are marked on
//! the ground grid, and in Anno 1800 the trees stand there that the game plants for its region.
use anno_files::game::Which;
use anno_files::markers::{BUILDS, Markers};
use anno_files::mounts::Mount;
use anno_files::planted_1800::Planted;
use anno_files::work_area::{Areas, Tile, Trees, is_whole};
use anno_render::ground;

use crate::dice::Dice;
use crate::journal::tells;
use crate::model::{Model, is_mirrored};
use crate::plays::Picks;
use crate::shelf::Shelf;

/// Which tile of a session the middle of the building lies on, and the seed of that session: by
/// these the game decides where trees stand. The viewer's own choice, as no file says it.
const STANDS_ON: i32 = 200;
const SEED: u32 = 0;

/// Whether *at* lies in one of the outlines: there stands the building.
fn is_built(outlines: &[&Vec<[f64; 2]>], [x, z]: [f64; 2]) -> bool {
    outlines.iter().any(|own| {
        let ends = own.iter().zip(own.iter().cycle().skip(1));
        let crossed = ends.filter(|([ax, az], [bx, bz])| {
            (*az > z) != (*bz > z) && x < ax + (z - az) / (bz - az) * (bx - ax)
        });
        crossed.count() % 2 == 1
    })
}

/// The trees on these *tiles*, as mounts of the building.
fn wood(planted: &Planted, trees: &Trees, tiles: &[Tile], dice: &Dice) -> Vec<Mount> {
    let percent = trees.percent.unwrap_or(0.0);
    let chance = || f64::from(dice.roll()) / (f64::from(u32::MAX) + 1.0);
    let one = |own: &Tile| {
        // The corner of the tile in the session, and how far the building is from the start of it.
        let tile = own.middle.map(|own| (own - 0.5).ceil() as i32 + STANDS_ON);
        let past = [0, 1].map(|axis| f64::from(tile[axis]) + 0.5 - own.middle[axis]);
        if !planted.is_planted(tile, percent, SEED) {
            return None;
        }
        let object = trees.objects.get((chance() * trees.objects.len() as f64) as usize)?;
        let at = planted.stands(tile);
        let mut place = planted.grown([chance(), chance()]);
        place.position = [at[0] - past[0], 0.0, at[1] - past[1]];
        Some(Mount { cfg: object.clone(), place, joint: None, label: trees.name.clone() })
    };
    tiles.iter().filter_map(one).collect()
}

/// That building with its area, for --area and for a test.
pub fn opened(shelf: &Shelf, cfg: &str, picks: Picks) -> Result<Model, String> {
    let game = &shelf.game;
    let areas = Areas::read(game)?;
    let area = areas.of(cfg).ok_or_else(|| format!("NOT FOUND: a work area of {cfg}"))?;
    let markers = Markers::read(cfg, game);
    let whole = is_whole(&markers).ok_or_else(|| format!("NOT FOUND: the tiles of {cfg}"))?;
    let tiles = areas.tiles(area, whole);
    tells(&format!("work area of {}: {} tiles, {}", area.name, tiles.len(), area.kind));

    let outlines: Vec<_> = markers.of_kind(BUILDS).collect();
    let free: Vec<Tile> =
        tiles.iter().filter(|own| !is_built(&outlines, own.middle)).copied().collect();
    let trees = area.trees.iter().find(|own| !own.objects.is_empty());
    let mounts = match (trees, Planted::read(game)) {
        (None, _) => {
            tells("NOT FOUND: trees that the game names for this ground");
            Vec::new()
        }
        (Some(own), Some(planted)) => {
            let found = wood(&planted, own, &free, &Dice::of(cfg));
            tells(&format!("{} trees on {} free tiles: {}", found.len(), free.len(), own.name));
            found
        }
        (Some(own), None) => {
            let why = match game.which {
                Which::Anno1800 => "how the game plants them was NOT FOUND in the exe",
                Which::Anno117 => "how this game plants them is not decoded",
            };
            tells(&format!("NOT DRAWN: {}: {why}", own.name));
            Vec::new()
        }
    };
    let mut model = shelf.model_with(cfg, picks, mounts)?;
    let mirrored = is_mirrored(game.which);
    let seen = |own: &Tile| {
        let ([x, z], [right, up, left, down]) = (own.middle, own.quarters);
        if mirrored { ([-x, z], [left, up, right, down]) } else { ([x, z], own.quarters) }
    };
    model.area = ground::Area::of(&tiles.iter().map(seen).collect::<Vec<_>>());
    Ok(model)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_tree_stands_where_the_building_does() {
        let own = vec![[-1.0, -2.0], [1.0, -2.0], [1.0, 2.0], [-1.0, 2.0]];
        let is = |at| is_built(&[&own], at);
        assert!(is([0.5, 1.5]) && is([-0.5, -1.5]));
        assert!(!is([1.5, 0.5]) && !is([0.5, 2.5]) && !is_built(&[], [0.0, 0.0]));
    }
}
