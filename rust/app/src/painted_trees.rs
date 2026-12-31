//! The trees that somebody painted into a scene: full grown and still, nobody fells them.
//!
//! Where a tree stands on its tile and how large it can be are the rules of each game for a woodcutter's trees
//! (`anno_files::planted`), which Anno 1800's own brush shares (0x1408d44a0, called by 0x140298f60; job 176). Anno 117
//! has the tool but its brush plants nothing (job 229): to have them there at all is OURS.
//!
//! OURS in both: the games throw dice for the look, the turn and the size of each tree, also when a saved game is
//! loaded again. Here the tile throws them, so that no tree changes when the next one is planted.
use std::collections::BTreeMap;
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};

use anno_files::cfg::Place;
use anno_files::game::Game;
use anno_files::mounts::Mount;
use anno_files::planted::Planted;

/// The middle of each tile in the picture, x and z in quarters of a metre, as `streets::Tiles`, and the asset of its
/// tree.
pub type Trees = BTreeMap<[i64; 2], i64>;

/// Two numbers from 0 to 1 for turn and size, and one for the look; always the same ones for a tile.
fn dice(tile: [i64; 2]) -> [f64; 3] {
    let own = BuildHasherDefault::<DefaultHasher>::default();
    [0, 1, 2].map(|at| f64::from(own.hash_one((tile, at)) as u32) / (f64::from(u32::MAX) + 1.0))
}

/// Where the tree of that *tile* stands in the scene. *stands*: x and z on the ground for a whole tile of the game.
fn place(tile: [i64; 2], grown: Place, stands: impl Fn([i32; 2]) -> [f64; 2]) -> Place {
    // From the picture, which has x the other way round, to the game.
    let low = [-tile[0] as f64 / 4.0 - 0.5, tile[1] as f64 / 4.0 - 0.5];
    let whole = low.map(|own| own.floor());
    let at = stands(whole.map(|own| own as i32));
    let [x, z] = [0, 1].map(|axis| at[axis] + low[axis] - whole[axis]);
    Place { position: [x, 0.0, z], ..grown }
}

/// All of them, and what was not drawn. *looks*: the objects of an asset.
pub fn stand(
    trees: &Trees,
    looks: impl Fn(i64) -> Option<Vec<String>>,
    game: &Game,
) -> (Vec<Mount>, Vec<String>) {
    let (mut found, mut notes) = (Vec::new(), Vec::new());
    if trees.is_empty() {
        return (found, notes);
    }
    let Some(planted) = Planted::read(game) else {
        let why = "how the game plants trees was NOT FOUND in the exe".to_string();
        return (found, vec![why]);
    };
    let mut known = BTreeMap::new();
    for (tile, asset) in trees {
        let files = known.entry(*asset).or_insert_with(|| looks(*asset).unwrap_or_default());
        let [turn, size, look] = dice(*tile);
        let Some(cfg) = files.get((look * files.len() as f64) as usize) else { continue };
        let place = place(*tile, planted.grown([turn, size]), |own| planted.stands(own));
        found.push(Mount { cfg: cfg.clone(), place, joint: None, label: "a painted tree".into() });
    }
    for (asset, _) in known.iter().filter(|own| own.1.is_empty()) {
        let many = trees.values().filter(|own| *own == asset).count();
        notes.push(format!("{many} painted trees: the objects of the asset {asset} are NOT FOUND"));
    }
    (found, notes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tree_stands_on_its_own_tile() {
        for tile in [[2, 2], [-6, 10], [4, -8], [-38, 22]] {
            let at = place(tile, Place::default(), |own| own.map(|own| f64::from(own) + 0.9));
            let middle = [-tile[0] as f64 / 4.0, tile[1] as f64 / 4.0];
            assert!((at.position[0] - middle[0] - 0.4).abs() < 1e-9, "{tile:?}: {at:?}");
            assert!((at.position[2] - middle[1] - 0.4).abs() < 1e-9, "{tile:?}: {at:?}");
        }
    }

    #[test]
    fn a_tile_has_always_the_same_tree() {
        let all: Vec<_> = (0..2000).map(|own| dice([4 * own + 2, 2])).collect();
        assert_eq!(all[7], dice([30, 2]));
        assert!(all.iter().flatten().all(|own| (0.0..1.0).contains(own)));
        for at in 0..3 {
            let mean = all.iter().map(|own| own[at]).sum::<f64>() / all.len() as f64;
            assert!((mean - 0.5).abs() < 0.03, "{mean}");
        }
    }
}
