//! The grass and flowers that an island of Anno 1800 has in its own files, beside what the game strews by itself
//! (`small_plants`). Anno 117 has the same kind of file; whether its islands hold any was not read.
//!
//! The ground of an island is cut into pages, `_gamedata/<island>/meshes/<level>/<x>x<z>.tmc`. A page of level 0 is as many
//! metres wide as it has pieces of ground (its `width`) times NodeSizeWS of the island: 32; each level doubles that. The
//! levels hold the same plants, but for the three coarsest, which have none (measured on two islands), so the small pages
//! of level 0 are read here, though the game draws the ground itself from level MinMeshLevel on. A page is a list of
//! pieces (`Meshes/map`), and each piece may hold
//! `GroundObjects`: for each kind of plant its .prp and three lists. Read again in the exe on 2026-12-31: `0x141ddf610`
//! makes the plants of one piece of ground from them, called by the drawing of small things (`0x141da6d90`) when the piece
//! comes near. It takes as many as the shortest of the three lists has (`0x141ddf83d`), and for each
//! - its place: x and z of PositionsXZ (`0x141ddf883` on), metres from the corner of the island, which is then put where the
//!   island lies in the world;
//! - its turn: RotationsY / 255 * 2 pi, the other way round about the axis that points up (`0x141ddfa18`);
//! - its height: Coverages / 255, by which only the height of the model is multiplied (`0x141ddfae2`, `0x141ddfb5f`). The
//!   shader takes the same number for the wind and for how dense the plant is (`prop_terrain_object.fxh`).
//!
//! What finds them again after an update: the texts "GroundObjects", "PositionsXZ", "RotationsY" and "Coverages".
use std::f64::consts::TAU;

use crate::filedb::{self, Entry, Held};
use crate::game::{Game, Which};
use crate::land::number;

const LISTS: [&str; 3] = ["PositionsXZ", "RotationsY", "Coverages"];

/// The plants of one kind.
#[derive(Clone, Debug, PartialEq)]
pub struct Kind {
    /// A .prp of the game.
    pub file: String,
    pub plants: Vec<Plant>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plant {
    /// On the island, x and z, in metres.
    pub at: [f64; 2],
    /// About the axis that points up, in radians.
    pub turn: f64,
    /// By how much its height is multiplied, 0 to 1.
    pub height: f64,
}

/// What grows on a piece of an *island*, a .a7m of Anno 1800: it begins at *start*, x and z in metres, and is *wide* metres
/// wide. Err: what was NOT FOUND.
pub fn of(game: &Game, island: &str, start: [f64; 2], wide: f64) -> Result<Vec<Kind>, String> {
    if game.which != Which::Anno1800 {
        return Err("the grass in the files of an island of Anno 117: not read yet".to_owned());
    }
    let lacks = |name: &str| format!("{name} of {island}");
    let ground = crate::archive::inside(&game.bytes(island)?, |own| own == "rd3d.data")?;
    let ground = ground.ok_or_else(|| lacks("rd3d.data"))?;
    let ground = filedb::read(&ground).ok_or_else(|| lacks("the ground"))?;
    let own = filedb::child(&ground, "Terrain").ok_or_else(|| lacks("Terrain"))?;
    let step = number(own, "NodeSizeWS").ok_or_else(|| lacks("NodeSizeWS"))?;
    let pages = pages(island, 0).ok_or_else(|| lacks("the folder"))?;
    let page_at = |x: usize, z: usize| game.bytes(&format!("{pages}{x}x{z}.tmc")).ok();
    let first = page_at(0, 0).ok_or_else(|| lacks("the first page of the ground"))?;
    let page_wide = (side(&first).ok_or_else(|| lacks("the width of a page"))? * step) as f64;
    let ends = start.map(|own| [own, own + wide].map(|own| (own.max(0.0) / page_wide) as usize));
    let mut found: Vec<Kind> = Vec::new();
    for z in ends[1][0]..=ends[1][1] {
        for x in ends[0][0]..=ends[0][1] {
            // No page: the island ends there.
            let Some(held) = page_at(x, z) else { continue };
            for mut own in page(&held).map_err(|why| format!("{why}: {x}x{z} of {island}"))? {
                own.plants.retain(|own| {
                    [0, 1].iter().all(|&to| (start[to]..start[to] + wide).contains(&own.at[to]))
                });
                match found.iter_mut().find(|one| one.file == own.file) {
                    Some(one) => one.plants.extend(own.plants),
                    None if own.plants.is_empty() => {}
                    None => found.push(own),
                }
            }
        }
    }
    Ok(found)
}

/// Where the pages of a *level* lie.
fn pages(island: &str, level: u32) -> Option<String> {
    let (folder, file) = island.rsplit_once('/')?;
    Some(format!("{folder}/_gamedata/{}/meshes/{level}/", file.trim_end_matches(".a7m")))
}

/// How many pieces of ground a page is wide.
fn side(bytes: &[u8]) -> Option<usize> {
    number(filedb::child(&filedb::read(bytes)?, "Meshes")?, "width")
}

/// All that a page holds.
fn page(bytes: &[u8]) -> Result<Vec<Kind>, String> {
    let all = filedb::read(bytes).ok_or("a page of the ground is no FileDB")?;
    let pieces = filedb::child(&all, "Meshes").ok_or("Meshes of a page")?;
    let pieces = filedb::child(pieces, "map").ok_or("map of a page")?;
    let mut found = Vec::new();
    for piece in nodes(pieces) {
        let Some(kinds) = filedb::child(piece, "GroundObjects") else { continue };
        for own in nodes(kinds) {
            found.extend(kind(own)?);
        }
    }
    Ok(found)
}

fn nodes<'t, 'a>(own: &'t [Entry<'a>]) -> impl Iterator<Item = &'t [Entry<'a>]> {
    own.iter().filter_map(|one| match &one.held {
        Held::Nodes(own) => Some(&own[..]),
        Held::Bytes(_) => None,
    })
}

/// None: one that names no plant or has none.
fn kind(own: &[Entry]) -> Result<Option<Kind>, String> {
    let Some(name) = filedb::bytes(own, "FileName") else { return Ok(None) };
    let name: Vec<u16> =
        name.as_chunks::<2>().0.iter().map(|own| u16::from_le_bytes(*own)).collect();
    let file = String::from_utf16_lossy(&name);
    let file = file.trim_end_matches('\0').replace('\\', "/").to_lowercase();
    let [places, turns, heights] = LISTS.map(|name| filedb::bytes(own, name).unwrap_or_default());
    let (places, rest) = places.as_chunks::<8>();
    if !rest.is_empty() {
        return Err(format!("the places of {file} are cut off"));
    }
    let float =
        |own: &[u8]| own.try_into().map_or(f64::NAN, |own| f64::from(f32::from_le_bytes(own)));
    let plants = places.iter().zip(turns).zip(heights).map(|((at, turn), height)| Plant {
        at: [float(&at[..4]), float(&at[4..])],
        turn: -f64::from(*turn) / 255.0 * TAU,
        height: f64::from(*height) / 255.0,
    });
    let plants: Vec<Plant> = plants.collect();
    Ok((!file.is_empty() && !plants.is_empty()).then_some(Kind { file, plants }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::Land;

    fn game() -> Game {
        Game::open(std::env::var("ANNO_1800").unwrap().as_ref()).unwrap()
    }

    fn sorted(all: Vec<Kind>) -> Vec<(String, [i64; 4])> {
        let whole = |own: f64| (own * 1e6).round() as i64;
        let plants = all.into_iter().flat_map(|own| {
            own.plants.into_iter().map(move |one| {
                let all = [one.at[0], one.at[1], one.turn, one.height].map(whole);
                (own.file.clone(), all)
            })
        });
        let mut found: Vec<_> = plants.collect();
        found.sort();
        found
    }

    /// Each level holds the same plants or, if it is a coarse one, none; and `of` finds every one of them.
    #[test]
    #[ignore = "reads the game: ANNO_1800"]
    fn the_levels_hold_the_same() {
        let game = game();
        let folder = "data/sessions/islands/pool";
        for own in ["moderate/moderate_s_01/moderate_s_01", "colony01/colony01_d_01/colony01_d_01"]
        {
            let island = format!("{folder}/{own}.a7m");
            let whole = sorted(of(&game, &island, [0.0; 2], 4096.0).unwrap());
            assert!(!whole.is_empty());
            let mut levels = 0;
            for level in 0..8 {
                let begin = pages(&island, level).unwrap();
                let names: Vec<&str> = game.names().filter(|own| own.starts_with(&begin)).collect();
                let all =
                    names.iter().flat_map(|own| page(&game.bytes(own).unwrap()).unwrap()).collect();
                let all = sorted(all);
                if !names.is_empty() {
                    assert!(level > 2 || !all.is_empty());
                    println!("{island} level {level}: {} pages, {} plants", names.len(), all.len());
                    if !all.is_empty() {
                        assert!(all == whole);
                        levels += 1;
                    }
                }
            }
            assert!(levels > 1);
        }
    }

    /// What grows on the piece that each region shows, and on which ground it stands. Of the piece with the
    /// most of it: with x and z exchanged the plants would stand on the grounds as chance has it.
    #[test]
    #[ignore = "reads the game: ANNO_1800"]
    fn it_keeps_to_its_grounds() {
        let game = game();
        for (region, wide) in
            [("Moderate", 100.0), ("Colony01", 40.0), ("Africa", 40.0), ("Arctic", 40.0)]
        {
            let land = Land::of(&game, region, wide, |_| false).unwrap();
            let all = of(&game, &land.island, land.start, land.wide).unwrap();
            println!("{region}: {} at {:?}", land.island, land.start);
            for own in &all {
                assert!(game.has(&own.file), "{}", own.file);
                println!("  {} x{}", own.file, own.plants.len());
            }
            let plants: Vec<[f64; 2]> =
                all.iter().flat_map(|own| own.plants.iter().map(|own| own.at)).collect();
            let [x, z] = land.start;
            let other = |at: &[f64; 2]| [at[1] - z + x, at[0] - x + z];
            let steps = 0..wide as i64;
            let every: Vec<[f64; 2]> = steps
                .clone()
                .flat_map(|own| steps.clone().map(move |to| [x + own as f64, z + to as f64]))
                .collect();
            let shares = |at: &[[f64; 2]]| {
                let mut found = std::collections::BTreeMap::<String, f64>::new();
                for &at in at {
                    *found.entry(land.ground(at).to_owned()).or_default() += 1.0;
                }
                found.values_mut().for_each(|own| *own /= at.len().max(1) as f64);
                found
            };
            let exchanged: Vec<[f64; 2]> = plants.iter().map(other).collect();
            let [usual, own, other] = [&every, &plants, &exchanged].map(|own| shares(own));
            let far = |own: &std::collections::BTreeMap<String, f64>| {
                usual
                    .iter()
                    .map(|(name, all)| (own.get(name).unwrap_or(&0.0) - all).abs())
                    .sum::<f64>()
            };
            println!("  ground {usual:.2?}\n  plants {own:.2?}\n  exchanged {other:.2?}");
            println!("  from the usual: {:.2}, exchanged {:.2}", far(&own), far(&other));
        }
    }
}
