//! A building with the ground that it works on (`anno_files::work_area`): its tiles are marked on
//! the ground grid, and the trees stand there that the game plants for its region.
use anno_files::cfg::Place;
use anno_files::game::{Game, Which};
use anno_files::markers::{BUILDS, Markers};
use anno_files::mounts::Mount;
use anno_files::planted::Planted;
use anno_files::work_area::{Area, Tile, Trees, Works, is_whole};
use anno_files::{felling_117, felling_1800};
use anno_render::ground;

use crate::dice::Dice;
use crate::grove::{Grove, Life, Stands};
use crate::journal::tells;
use crate::model::{Model, is_mirrored};
use crate::plays::Picks;
use crate::shelf::Shelf;
use crate::{grove_117, grove_1800, land};

/// Which tile of a session the middle of the building lies on, and the seed of that session: by
/// these the game decides where trees stand. Both are the viewer's own choice: a player builds where they like, and a
/// new game of Anno 1800 draws its seed by the clock, 100 + (32 random bits * 9901 >> 32), so 100 to 10000. That is
/// done by 0x140342e80, which sets up a new game (`imul rcx, rcx, 26ADh; shr rcx, 20h; add ecx, 64h` at 0x140342f92;
/// confirmed 2026-12-29); nothing is read there, it only says which seeds there can be. Whether a new game of Anno 117
/// draws the same way: NOT CHECKED.
const STANDS_ON: i32 = 200;
const SEED: u32 = 1800;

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

/// The trees on these *tiles*, as mounts of the building, and which of them fall and grow. *works*: what happens on so
/// many tiles; None: nothing does.
fn wood(
    planted: &Planted,
    trees: &Trees,
    tiles: &[Tile],
    dice: &Dice,
    works: impl Fn(usize) -> Option<Grove>,
) -> (Vec<Mount>, Vec<(usize, Life)>) {
    let chance = || f64::from(dice.roll()) / (f64::from(u32::MAX) + 1.0);
    let one = |own: &Tile| {
        // The corner of the tile in the session, and how far the building is from the start of it.
        let tile = own.middle.map(|own| (own - 0.5).ceil() as i32 + STANDS_ON);
        let past = [0, 1].map(|axis| f64::from(tile[axis]) + 0.5 - own.middle[axis]);
        if !planted.is_planted(own, tile, trees.percent, SEED) {
            return None;
        }
        let at = planted.stands(tile);
        Some([at[0] - past[0], 0.0, at[1] - past[1]])
    };
    let places: Vec<[f64; 3]> = tiles.iter().filter_map(one).collect();
    tells(&format!("{} trees on {} free tiles: {}", places.len(), tiles.len(), trees.name));
    let one_of = |objects: &[String], position: [f64; 3]| {
        let object = objects.get((chance() * objects.len() as f64) as usize)?;
        let place = Place { position, ..planted.grown([chance(), chance()]) };
        Some(Mount { cfg: object.clone(), place, joint: None, label: trees.name.clone() })
    };
    let Some(grove) = works(places.len()) else {
        let all = places.into_iter().filter_map(|own| one_of(&trees.objects, own));
        return (all.collect(), Vec::new());
    };
    tells(&grove.told());
    let (mut all, mut lives) = (Vec::new(), Vec::new());
    for Stands { tile, is_stump, life } in grove.lives {
        let objects = if is_stump { &trees.stumps } else { &trees.objects };
        let Some(mut own) = one_of(objects, places[tile]) else { continue };
        if life.is_moving() {
            own.place.scale = [1.0; 3];
            lives.push((all.len(), life));
        } else {
            own.place.scale = [life.size; 3];
        }
        all.push(own);
    }
    (all, lives)
}

/// What fells the trees there and lets new ones grow, by the rules of each game.
enum Does {
    Of1800(Works, felling_1800::Felling),
    /// How long a production takes, and how the trees grow.
    Of117(f64, [f64; 2], felling_117::Felling),
}

/// None: nobody fells there or plants anew, or it was not found, and then the trees stand still.
fn working(game: &Game, area: &Area, trees: Option<&Trees>) -> Option<Does> {
    if !area.cuts || area.plants == Some(false) || trees.is_none() {
        return None;
    }
    let found = match game.which {
        Which::Anno1800 => area
            .works
            .zip(felling_1800::Felling::read(game))
            .map(|(own, rule)| Does::Of1800(own, rule)),
        Which::Anno117 => area.cycle.zip(trees?.grows).and_then(|(cycle, grows)| {
            Some(Does::Of117(cycle, grows, felling_117::Felling::read(game)?))
        }),
    };
    if found.is_none() {
        tells("NOT FOUND: how trees are felled there and grow; they stand still");
    }
    found
}

impl Does {
    fn grove(&self, tiles: usize, radius: f64, dice: &Dice) -> Grove {
        match self {
            Self::Of1800(works, rule) => grove_1800::of(tiles, radius, works, *rule, dice),
            Self::Of117(cycle, grows, rule) => {
                grove_117::of(tiles, radius, *cycle, *grows, *rule, dice)
            }
        }
    }
}

/// That building with its area, for --area and for a test.
pub fn opened(shelf: &Shelf, cfg: &str, picks: Picks) -> Result<Model, String> {
    let game = &shelf.game;
    let areas = shelf.areas()?;
    let area = areas.of(cfg).ok_or_else(|| format!("NOT FOUND: a work area of {cfg}"))?;
    let markers = Markers::read(cfg, game);
    let whole = is_whole(&markers).ok_or_else(|| format!("NOT FOUND: the tiles of {cfg}"))?;
    let tiles = areas.tiles(area, whole);
    tells(&format!("work area of {}: {} tiles, {}", area.name, tiles.len(), area.kind));

    let outlines: Vec<_> = markers.of_kind(BUILDS).collect();
    let free: Vec<Tile> =
        tiles.iter().filter(|own| !is_built(&outlines, own.middle)).copied().collect();
    let trees = area.trees.iter().find(|own| !own.objects.is_empty());
    let does = working(game, area, trees);
    let (mounts, lives) = match (trees, Planted::read(game)) {
        (None, _) => {
            tells("NOT FOUND: trees that the game names for this ground");
            Default::default()
        }
        (Some(own), Some(planted)) if !planted.plants(&area.kind) => {
            tells(&format!("{}: the game plants none on such ground", own.name));
            Default::default()
        }
        (Some(own), Some(planted)) => {
            let dice = Dice::of(cfg);
            let grove = |tiles| does.as_ref().map(|own| own.grove(tiles, area.radius, &dice));
            wood(&planted, own, &free, &dice, grove)
        }
        (Some(own), None) => {
            let why = "how the game plants them was NOT FOUND in the exe";
            tells(&format!("NOT DRAWN: {}: {why}", own.name));
            Default::default()
        }
    };
    let (gives, comes) = std::sync::mpsc::channel();
    let under = &tiles;
    let paints = move || match shelf.land(cfg, (under, land::OF_AREA), land::Whose::Own) {
        Ok(own) => drop(gives.send(own)),
        Err(why) => tells(&format!("NOT FOUND, no ground: {why}")),
    };
    let mut model = std::thread::scope(|scope| {
        // It ends its sender with it, so that nobody waits for what was not found.
        scope.spawn(paints);
        shelf.model_with(cfg, picks, mounts, &lives, Some(comes))
    })?;
    let mirrored = is_mirrored(game.which);
    let seen = |own: &Tile| {
        let ([x, z], [right, up, left, down]) = (own.middle, own.quarters);
        if mirrored { ([-x, z], [left, up, right, down]) } else { ([x, z], own.quarters) }
    };
    model.reach = Some(area.radius);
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
