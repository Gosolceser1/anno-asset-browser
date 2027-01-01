//! What is opened stands on the ground of its region (user, 2026-12-30: "terrain" under every building), not on the
//! grid alone: a building, a farm with its fields, and all that is built on one ground (`Picks::on_ground`). The ground
//! itself: `land`. It lies under the plots of what may stand on plain land, by the rules of each game
//! (`footprints::Rule::grounds`); quays, coast, beach, water, marsh and embankments get none, and what has no plot
//! (`BuildBlocker` of its .ifo) gets none either.
use std::collections::HashSet;
use std::sync::mpsc::Sender;

use anno_files::cfg::Place;
use anno_files::footprints::Ground;
use anno_files::game::Which;
use anno_files::markers::Markers;
use anno_files::mounts::Mount;
use anno_files::scene::Stand;
use anno_files::work_area::{Tile, is_whole};

use crate::journal::tells;
use crate::land::{Bare, Laid, OF_PLOT, Whose};
use crate::shelf::Shelf;
use crate::streets::Tiles;

/// The tiles of the plots of *all*, in the space of the game. The number of each is that of its building.
fn plots(shelf: &Shelf, all: &[(&str, Place)]) -> Vec<(usize, Tile)> {
    let mut found = Vec::new();
    for (number, (cfg, place)) in all.iter().enumerate() {
        if shelf.catalogue.is_on_water(cfg) {
            continue;
        }
        for [x, z] in Ground::read(cfg, &shelf.game).into_iter().flat_map(|own| own.tiles) {
            let mut at = *place;
            at.then(Place { position: [x, 0.0, z], ..Place::default() });
            found.push((
                number,
                Tile { middle: [at.position[0], at.position[2]], quarters: [true; 4] },
            ));
        }
    }
    found
}

/// The middles of the tiles under what *stands* in a scene, in the space of the game.
pub fn built(shelf: &Shelf, stands: &[Stand]) -> Vec<[f64; 2]> {
    let all: Vec<_> = stands.iter().map(|own| (own.cfg.as_str(), own.place())).collect();
    plots(shelf, &all).into_iter().map(|own| own.1.middle).collect()
}

/// The middles of the tiles that the buildings among *all* keep free of small plants (Anno 1800, `Area::hides_grass`), in the
/// space of the game.
fn hidden(shelf: &Shelf, all: &[(&str, Place)]) -> Vec<[f64; 2]> {
    if shelf.game.which != Which::Anno1800 {
        return Vec::new();
    }
    let areas = match shelf.areas() {
        Ok(own) => own,
        Err(why) => {
            tells(&format!("NOT FOUND, small plants stay in every work area: {why}"));
            return Vec::new();
        }
    };
    let mut found = Vec::new();
    for (cfg, place) in all {
        let Some(area) = areas.of(cfg).filter(|own| own.hides_grass) else { continue };
        let Some(whole) = is_whole(&Markers::read(cfg, &shelf.game)) else {
            tells(&format!("NOT FOUND: the tiles of {cfg}; small plants stay in its work area"));
            continue;
        };
        found.extend(areas.tiles(area, whole).iter().map(|own| {
            let [x, z] = own.middle;
            let mut at = *place;
            at.then(Place { position: [x, 0.0, z], ..Place::default() });
            [at.position[0], at.position[2]]
        }));
    }
    found
}

/// All tiles between those of a scene and its streets too, so that all stands on one piece of ground: OURS, as in the
/// game the island is everywhere. The line around them is the shortest one. All lie on the grid of the first: plots with
/// an odd and an even number of tiles lie half a tile apart, and who asks for a tile (`Laid::grows`) knows one grid.
fn with_all_between(tiles: &[Tile]) -> Vec<Tile> {
    let Some(first) = tiles.first().map(|own| own.middle) else { return Vec::new() };
    let on_grid = |own: [f64; 2]| [0, 1].map(|at| first[at] + (own[at] - first[at]).round());
    let mut all: Vec<[f64; 2]> = tiles.iter().map(|own| on_grid(own.middle)).collect();
    all.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    all.dedup();
    let turns = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let half = |all: &mut dyn Iterator<Item = [f64; 2]>| {
        let mut line: Vec<[f64; 2]> = Vec::new();
        for own in all {
            while line.len() > 1 && turns(line[line.len() - 2], line[line.len() - 1], own) <= 0.0 {
                line.pop();
            }
            line.push(own);
        }
        line.pop(); // the other half begins with it
        line
    };
    let mut line = half(&mut all.iter().copied());
    line.extend(half(&mut all.iter().rev().copied()));
    let (Some(low), Some(high)) = (all.first(), all.last()) else { return Vec::new() };
    let up = all.iter().map(|own| own[1]);
    let [bottom, top] = [up.clone().fold(f64::MAX, f64::min), up.fold(f64::MIN, f64::max)];
    let is_in = |at: [f64; 2]| {
        line.iter().zip(line.iter().cycle().skip(1)).all(|(a, b)| turns(*a, *b, at) >= 0.0)
    };
    let columns = 0..=(high[0] - low[0]) as usize;
    let places = columns.flat_map(|x| (0..=(top - bottom) as usize).map(move |z| [x, z]));
    let between =
        places.map(|[x, z]| [low[0] + x as f64, bottom + z as f64]).filter(|at| is_in(*at));
    between.map(|middle| Tile { middle, quarters: [true; 4] }).collect()
}

/// The tiles that are taken, by twice their middle: some lie half a tile beside the others.
struct Built(HashSet<[i64; 2]>);

impl Built {
    fn of(middles: impl Iterator<Item = [f64; 2]>) -> Self {
        Self(middles.map(|own| own.map(|own| (own * 2.0).round() as i64)).collect())
    }

    fn is_on(&self, at: [f64; 2]) -> bool {
        // On each axis it is on one tile of either grid.
        let of = |own: f64| [2 * own.floor() as i64 + 1, 2 * own.round() as i64];
        let [x, z] = at.map(of);
        x.iter().any(|x| z.iter().any(|z| self.0.contains(&[*x, *z])))
    }
}

/// What stands on the ground.
pub struct Stood<'a> {
    /// The objects, and where.
    pub all: &'a [(&'a str, Place)],
    /// The middle of each tile of a street.
    pub streets: &'a [[f64; 2]],
    /// The painted trees.
    pub trees: &'a [Mount],
}

/// Paint the ground under *all*, where each stands, and send it; for a thread of its own, as the first time in a region
/// takes a second or two. The region is that of the first.
/// On what is left free grow the small plants of the region, not where a plot or a street is, whose tiles have their
/// middle at *streets*, and thicker beside the *trees*.
pub fn paints(
    shelf: &Shelf,
    Stood { all, streets, trees }: Stood,
    whose: Whose,
    gives: Sender<Laid>,
) {
    let mut tiles = plots(shelf, all);
    let built = Built::of(tiles.iter().map(|own| own.1.middle).chain(streets.iter().copied()));
    let any = !tiles.is_empty();
    tiles.retain(|own| shelf.is_for_land(all[own.0].0));
    let mut tiles: Vec<Tile> = tiles.into_iter().map(|own| own.1).collect();
    if whose == Whose::Scene {
        if !tiles.is_empty() {
            let one = |own: &[f64; 2]| Tile { middle: *own, quarters: [true; 4] };
            tiles.extend(streets.iter().map(one));
            let under = |own: &Mount| {
                let [x, _, z] = own.place.position;
                [x, z].map(|own| own.floor() + 0.5)
            };
            tiles.extend(trees.iter().map(under).map(|own| one(&own)));
        }
        tiles = with_all_between(&tiles);
    }
    let Some((cfg, _)) = all.first().filter(|_| !tiles.is_empty()) else {
        let why = if any { "it is not made for plain land" } else { "it has no plot" };
        return tells(&format!("no ground is laid: {why}"));
    };
    match shelf.land(cfg, (&tiles, OF_PLOT), whose) {
        Ok(mut own) => {
            // OURS: without the trees that take its place in the game the grass stays, or the field would be empty.
            let hidden = if trees.is_empty() { Vec::new() } else { hidden(shelf, all) };
            let hidden = Built::of(hidden.into_iter());
            let bare = Bare { is_built: &|at| built.is_on(at), is_hidden: &|at| hidden.is_on(at) };
            own.grows(&shelf.game, (&tiles, OF_PLOT), trees, bare);
            drop(gives.send(own));
        }
        Err(why) => tells(&format!("NOT FOUND, no ground: {why}")),
    }
}

/// The same for a scene.
pub fn paints_scene(
    shelf: &Shelf,
    stands: &[Stand],
    (streets, trees): (&Tiles, &[Mount]),
    gives: Sender<Laid>,
) {
    let all: Vec<_> = stands.iter().map(|own| (own.cfg.as_str(), own.place())).collect();
    // The picture has x the other way round.
    let streets: Vec<_> =
        streets.keys().map(|[x, z]| [-*x as f64 / 4.0, *z as f64 / 4.0]).collect();
    paints(shelf, Stood { all: &all, streets: &streets, trees }, Whose::Scene, gives);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_on_either_grid_is_taken_as_far_as_it_goes() {
        let own = Built::of([[0.5, 0.5], [4.0, 2.5]].into_iter());
        assert!(own.is_on([0.1, 0.9]) && !own.is_on([-0.1, 0.5]) && !own.is_on([1.1, 0.5]));
        assert!(own.is_on([3.6, 2.1]) && own.is_on([4.4, 2.9]) && !own.is_on([4.6, 2.5]));
    }

    #[test]
    fn a_scene_stands_on_one_piece() {
        let one = |x: f64, z: f64| Tile { middle: [x, z], quarters: [true; 4] };
        let is_there = |all: &[Tile], x: f64, z: f64| all.contains(&one(x, z));
        let all = with_all_between(&[one(0.0, 0.0), one(4.0, 0.0), one(0.0, 4.0)]);
        assert!(is_there(&all, 1.0, 1.0) && is_there(&all, 2.0, 2.0) && !is_there(&all, 3.0, 3.0));
        // Two that lie half a tile apart come onto one grid.
        let all = with_all_between(&[one(0.5, 0.5), one(4.0, 0.0), one(0.0, 4.0)]);
        assert!(all.iter().all(|own| own.middle.iter().all(|own| own.rem_euclid(1.0) == 0.5)));
        // In one row, and one alone.
        let all = with_all_between(&[one(0.5, 0.5), one(3.5, 0.5)]);
        assert!(is_there(&all, 1.5, 0.5) && is_there(&all, 2.5, 0.5) && !is_there(&all, 1.5, 1.5));
        assert!(
            is_there(&with_all_between(&[one(0.5, 0.5)]), 0.5, 0.5)
                && with_all_between(&[]).is_empty()
        );
    }

    #[test]
    #[ignore = "reads the games: ANNO_GAMES"]
    fn most_buildings_stand_on_ground() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let mut many = std::collections::BTreeMap::<_, Vec<&str>>::new();
            for own in &shelf.catalogue.things {
                let Some(file) = own.files.first().filter(|own| own.contains("/buildings/")) else {
                    continue;
                };
                let has_plot = !plots(&shelf, &[(file, Place::default())]).is_empty();
                many.entry((has_plot, shelf.is_for_land(file))).or_default().push(file);
            }
            println!("{:?}: has a plot, is for land", shelf.game.which);
            for (kind, files) in &many {
                let some: Vec<_> = files.iter().step_by(files.len().div_ceil(12)).collect();
                println!("{kind:?}: {} {some:#?}", files.len());
            }
            assert!(many[&(true, true)].len() > 300);
        }
    }
}
