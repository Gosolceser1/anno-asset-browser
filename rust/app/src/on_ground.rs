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

/// Scene work areas use the same grid as the trees in `areas::in_scene`.
/// The soil extends under every tile. Only HideGrassInRange clears small plants.
#[derive(Default)]
struct Work {
    chain_ground: bool,
    under: Vec<Tile>,
    hidden: Vec<[f64; 2]>,
}

impl Work {
    fn add(&mut self, place: Place, tiles: Vec<Tile>, cover: bool, hide: bool) {
        for mut tile in tiles {
            let [x, z] = tile.middle;
            let mut at = place;
            at.then(Place { position: [x, 0.0, z], ..Place::default() });
            tile.middle = [at.position[0], at.position[2]];
            if cover {
                self.under.push(tile);
            }
            if hide {
                self.hidden.push(tile.middle);
            }
        }
    }
}

fn work(shelf: &Shelf, all: &[(&str, Place)], enabled: bool, painted: bool) -> Work {
    let mut found = Work::default();
    let hides = shelf.game.which == Which::Anno1800;
    if !(enabled || hides && painted) {
        return found;
    }
    let areas = match shelf.areas() {
        Ok(own) => own,
        Err(why) => {
            tells(&format!("NOT FOUND, no ground beyond the plots for work areas: {why}"));
            return found;
        }
    };
    for (cfg, place) in all {
        let Some(area) = areas.of(cfg) else { continue };
        let cover = enabled && shelf.is_for_land(cfg);
        let hide = hides && area.hides_grass && (painted || cover);
        if !cover && !hide {
            continue;
        }
        let Some(whole) = is_whole(&Markers::read(cfg, &shelf.game)) else {
            tells(&format!("NOT FOUND: the work tiles of {cfg}; its plot alone is used"));
            continue;
        };
        found.add(*place, areas.tiles(area, whole), cover, hide);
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

/// Street origins can lie on quarter tiles. Match the grid of Streets::lay_beside
/// instead of rounding road centres onto the half-tile building grid.
fn on_street(streets: &[[f64; 2]]) -> impl Fn([f64; 2]) -> bool {
    let off = streets.first().map_or([0.0; 2], |at| at.map(|v| (v - 0.5).rem_euclid(1.0)));
    let tiles: HashSet<_> =
        streets.iter().map(|at| [0, 1].map(|i| (at[i] - 0.5 - off[i]).round() as i64)).collect();
    move |at| tiles.contains(&[0, 1].map(|i| (at[i] - off[i]).floor() as i64))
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
pub fn paints(shelf: &Shelf, stood: Stood, whose: Whose, gives: Sender<Laid>) {
    paint(shelf, stood, whose, Work::default(), gives);
}

fn paint(
    shelf: &Shelf,
    Stood { all, streets, trees }: Stood,
    whose: Whose,
    work: Work,
    gives: Sender<Laid>,
) {
    let mut tiles = plots(shelf, all);
    let footprints;
    let whose = if work.chain_ground && shelf.game.which == Which::Anno1800 {
        footprints = match footprints_1800(shelf, all, &tiles, streets) {
            Ok(own) => own,
            Err(why) => return tells(&format!("NOT DRAWN: chain ground: {why}")),
        };
        Whose::Chain(&footprints)
    } else {
        whose
    };
    let built = Built::of(tiles.iter().map(|own| own.1.middle));
    let road = on_street(streets);
    let any = !tiles.is_empty();
    tiles.retain(|own| shelf.is_for_land(all[own.0].0));
    let mut tiles: Vec<Tile> = tiles.into_iter().map(|own| own.1).collect();
    if whose != Whose::Own {
        if !tiles.is_empty() || (all.is_empty() && !trees.is_empty()) {
            let one = |own: &[f64; 2]| Tile { middle: *own, quarters: [true; 4] };
            tiles.extend(streets.iter().map(one));
            tiles.extend(work.under);
            let under = |own: &Mount| {
                let [x, _, z] = own.place.position;
                [x, z].map(|own| own.floor() + 0.5)
            };
            tiles.extend(trees.iter().map(under).map(|own| one(&own)));
        }
        tiles = with_all_between(&tiles);
    }
    let cfg = if let Some((cfg, _)) = all.first() {
        *cfg
    } else if !trees.is_empty() {
        let known = trees.iter().find(|tree| {
            shelf.placed(&tree.cfg).is_some_and(|(_, why)| why != anno_files::regions::Why::First)
        });
        let Some(tree) = known else {
            return tells("NOT FOUND: a region for the painted trees, no ground is laid");
        };
        &tree.cfg
    } else {
        return tells("no ground is laid: the scene has no building or tree");
    };
    if tiles.is_empty() {
        let why = if any { "it is not made for plain land" } else { "it has no plot" };
        return tells(&format!("no ground is laid: {why}"));
    }
    match shelf.land(cfg, (&tiles, OF_PLOT), whose) {
        Ok(mut own) => {
            let hidden = Built::of(work.hidden.into_iter());
            let bare = Bare {
                is_built: &|at| built.is_on(at) || road(at),
                is_hidden: &|at| hidden.is_on(at),
            };
            own.grows(&shelf.game, (&tiles, OF_PLOT), trees, bare);
            if !own.plants.is_empty() {
                own.streets = street_centres(shelf.game.which, streets);
            }
            drop(gives.send(own));
        }
        Err(why) => tells(&format!("NOT FOUND, no ground: {why}")),
    }
}

/// Same quarter-tile origin as Streets::lay_beside, even on a mixed grid.
fn street_centres(game: Which, streets: &[[f64; 2]]) -> Vec<[f64; 2]> {
    if game != Which::Anno1800 {
        return Vec::new();
    }
    let Some(first) = streets.first() else { return Vec::new() };
    let off = first.map(|v| (v - 0.5).rem_euclid(1.0));
    streets.iter().map(|p| [0, 1].map(|i| (p[i] - 0.5 - off[i]).round() + 0.5 + off[i])).collect()
}

/// Only occupied cells constrain the new preview, never its soft edge or empty space.
/// Keep each footprint separate, since the full construction area must match within it.
fn footprints_1800(
    shelf: &Shelf,
    all: &[(&str, Place)],
    plots: &[(usize, Tile)],
    streets: &[[f64; 2]],
) -> Result<Vec<Vec<[i32; 2]>>, String> {
    let cell = |at: [f64; 2]| at.map(|v| v.floor() as i32);
    let mut groups = vec![Vec::new(); all.len()];
    for (i, tile) in plots {
        groups[*i].push(cell(tile.middle));
    }
    let mut checks = Vec::new();
    let mut skipped = std::collections::BTreeMap::new();
    for ((cfg, _), cells) in all.iter().zip(groups) {
        let why = if !shelf.is_for_land(cfg) {
            "outside ordinary land"
        } else if shelf.needs_slot(cfg)? {
            "slot required"
        } else if cells.is_empty() {
            return Err(format!("missing footprint for {cfg}"));
        } else {
            checks.push(cells);
            continue;
        };
        *skipped.entry((cfg, why)).or_insert(0usize) += 1;
    }
    for ((cfg, why), count) in skipped {
        tells(&format!("NOT CHECKED: placement of {count} × {cfg}: {why}"));
    }
    checks.extend(streets.iter().map(|&at| vec![cell(at)]));
    Ok(checks)
}

/// The same for a scene.
pub fn paints_scene(
    shelf: &Shelf,
    stands: &[Stand],
    (streets, trees): (&Tiles, &[Mount]),
    picks: crate::plays::Picks,
    gives: Sender<Laid>,
) {
    let all: Vec<_> = stands.iter().map(|own| (own.cfg.as_str(), own.place())).collect();
    // The picture has x the other way round.
    let streets: Vec<_> =
        streets.keys().map(|[x, z]| [-*x as f64 / 4.0, *z as f64 / 4.0]).collect();
    let mut work = work(shelf, &all, picks.area, !trees.is_empty());
    work.chain_ground = picks.chain_ground;
    paint(shelf, Stood { all: &all, streets: &streets, trees }, Whose::Scene, work, gives);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Optional CPU-only check of the flat chain preview against its source island.
    #[test]
    fn installed_chain_ground_samples() {
        let added = anno_files::helps::Added { module: true, fertilizer: true, power: true };
        samples(&[124742, 137598, 137600].map(|id| (id, added)));
    }

    #[test]
    fn installed_rail_and_coastal_ground_samples() {
        samples(&[500506, 500017, 500029].map(|id| (id, Default::default())));
    }

    #[test]
    fn installed_toys_ground_samples() {
        let added = anno_files::helps::Added { module: true, fertilizer: true, power: true };
        // Use a separate test process for this session-wide viewer switch.
        if std::env::var_os("ANNO_TOYS_ALTERNATE").is_some() {
            crate::land::switch_island();
            samples(&[(137596, added)]);
            crate::land::switch_island();
            return;
        }
        samples(&[(137596, added), (137596, Default::default())]);
    }

    // Independent lookup in the installed pages. Do not expand sparse maps into
    // a dense grid here, so the test checks the reader's tile indexing as well.
    fn saved_ids(
        nodes: &[anno_files::filedb::Entry<'_>],
        side: usize,
    ) -> impl Fn(usize, usize) -> u16 {
        use anno_files::filedb::{Held, bytes};
        let mut pages = std::collections::BTreeMap::new();
        let mut width = 0;
        let mut initial = 0;
        for entry in nodes.iter().filter(|entry| entry.name == "block") {
            let Held::Nodes(block) = &entry.held else { panic!("missing page") };
            let word = |name| bytes(block, name).map(|b| u16::from_le_bytes(b.try_into().unwrap()));
            let at = ["x", "y"].map(|n| usize::from(word(n).unwrap_or_default()));
            match bytes(block, "mode") {
                Some([0]) => break,
                Some([1]) => {
                    width = at[0];
                    initial = word("default").unwrap();
                }
                _ => assert!(pages.insert(at, (word("default"), bytes(block, "values"))).is_none()),
            }
        }
        let dense = bytes(nodes, "val");
        move |x, z| {
            let read = |data: &[u8], i: usize| u16::from_le_bytes([data[2 * i], data[2 * i + 1]]);
            if let Some(data) = dense {
                return read(data, z * side + x);
            }
            let base = [x, z].map(|n| n - n % width);
            match pages.get(&base) {
                None => initial,
                Some((Some(value), None)) => *value,
                Some((None, Some(data))) => read(data, z % width * width + x % width),
                _ => panic!("bad page"),
            }
        }
    }

    fn samples(layouts: &[(i64, anno_files::helps::Added)]) {
        use anno_files::{archive, filedb, whole_chain::Chains};
        use std::collections::BTreeMap;

        let Some(path) = std::env::var_os("ANNO_1800_CHAIN_GROUND") else { return };
        let shelf = Shelf::read(path.as_ref()).unwrap();
        assert_eq!(shelf.game.which, Which::Anno1800);
        let chains = Chains::read(&shelf.game).unwrap();
        let Some(crate::streets::Streets::Anno1800(types)) = shelf.streets() else {
            panic!("missing installed street data")
        };
        for &(id, added) in layouts {
            println!("{id} {added:?}");
            let (chain, outside) =
                crate::chain_scene::with_streets(&shelf, &chains, id, added).unwrap();
            // Shelf::edited_scene passes the completed tracks to paints_scene.
            let tracks = crate::streets::tracks(types, &chain.stands, &outside, None, &shelf.game);
            let streets = tracks.as_ref().map_or(&outside, |own| &own.tiles);
            if id == 124742 {
                crate::areas::tests::cotton_growth(&shelf, &chain, streets, added);
            }
            println!("{id} {} outside, {} after rail links", outside.len(), streets.len());
            if id == 500506 {
                assert!(tracks.is_some() && !outside.is_empty());
                assert!(streets.len() > outside.len());
                assert!(outside.keys().all(|p| streets.contains_key(p)));
            }
            let all: Vec<_> = chain.stands.iter().map(|s| (s.cfg.as_str(), s.place())).collect();
            let mut groups = BTreeMap::<_, Vec<_>>::new();
            let mut tiles = Vec::new();
            for (index, tile) in plots(&shelf, &all) {
                let cfg = all[index].0;
                groups.entry(cfg).or_default().push(tile.middle);
                if shelf.is_for_land(cfg) {
                    tiles.push(tile);
                }
            }
            for &[x, z] in streets.keys() {
                let middle = [-x as f64 / 4.0, z as f64 / 4.0];
                tiles.push(Tile { middle, quarters: [true; 4] });
                groups.entry("streets").or_default().push(middle);
            }
            let roads = groups.entry("streets").or_default();
            let footprints = footprints_1800(&shelf, &all, &plots(&shelf, &all), roads).unwrap();
            let enrolled = &footprints[footprints.len() - roads.len()..];
            assert!(
                enrolled
                    .iter()
                    .zip(roads.iter())
                    .all(|(group, at)| group.as_slice() == [at.map(|v| v.floor() as i32)])
            );
            let roads = roads.clone();
            let enabled = crate::areas::chain_area(&shelf, &chain.stands).unwrap_or(false);
            tiles.extend(work(&shelf, &all, enabled, false).under);
            let hull = with_all_between(&tiles);
            groups.insert("hull", hull.iter().map(|t| t.middle).collect());
            let laid = if matches!(id, 500506 | 137596) {
                let (gives, takes) = std::sync::mpsc::channel();
                let picks =
                    crate::plays::Picks { chain_ground: true, area: enabled, ..Default::default() };
                paints_scene(&shelf, &chain.stands, (streets, &[]), picks, gives);
                let mut laid = takes.recv().unwrap();
                assert_eq!(laid.streets.len(), roads.len());
                let street = on_street(&roads);
                for plant in &laid.plants {
                    let [x, _, z] = plant.place.position;
                    assert!(!street([x, z]));
                }
                crate::model::grass::check(&shelf.game, &laid.plants, &mut laid.streets);
                laid
            } else {
                shelf.land(all[0].0, (&hull, OF_PLOT), Whose::Chain(&footprints)).unwrap()
            };
            let (land, middle) = laid.sample();
            let areas =
                anno_files::build_area_1800::Areas::read(&shelf.game, &land.island).unwrap();
            for group in &footprints {
                let mut first = None;
                for cell in group {
                    let at = [0, 1].map(|axis| (middle[axis] + f64::from(cell[axis])) as usize);
                    let area = areas.land(at).unwrap();
                    assert_eq!(*first.get_or_insert(area), area);
                }
            }
            println!(
                "{id} {} stands {} streets {} {:?} width {} centre {middle:?} cut {:?}",
                all.len(),
                streets.len(),
                land.island,
                land.start,
                land.wide,
                laid.place
            );
            let raw = shelf.game.bytes(&land.island).unwrap();
            let saved = archive::inside(&raw, |n| n == "gamedata.data").unwrap().unwrap();
            let data = filedb::read(&saved).unwrap();
            let session = filedb::child(&data, "GameSessionManager").unwrap();
            let side = areas.side();
            let ids = saved_ids(filedb::child(session, "AreaIDs").unwrap(), side);
            let heights = filedb::child(session, "TerrainManager").unwrap();
            let heights = filedb::child(heights, "HeightMap").unwrap();
            let map = filedb::bytes(heights, "HeightMap").unwrap();
            let width = 2 * side + 1;
            assert_eq!(map.len(), width * width * 2);
            for (cfg, cells) in groups {
                let mut kinds = BTreeMap::new();
                let mut codes = BTreeMap::new();
                let mut range = [i16::MAX, i16::MIN];
                for [x, z] in cells {
                    let at = [x + middle[0], z + middle[1]];
                    *kinds.entry(land.ground(at)).or_insert(0usize) += 1;
                    assert!(at.iter().all(|&v| v >= 0.0 && v < side as f64));
                    let [x, z] = at.map(|v| v.floor() as usize);
                    let code = ids(x, z);
                    if let Some(expected) = areas.area([x, z]) {
                        assert_eq!(code, expected);
                    }
                    *codes.entry(code).or_insert(0usize) += 1;
                    let k = 2 * ((2 * z + 1) * width + 2 * x + 1);
                    let y = i16::from_le_bytes([map[k], map[k + 1]]);
                    range = [range[0].min(y), range[1].max(y)];
                }
                println!("{id} {cfg} {codes:?} session {range:?} {kinds:?}");
            }
        }
    }

    #[test]
    fn streets_keep_their_own_grid_across_zero() {
        for centre in [[-1.25, 0.75], [-0.5, 0.5], [0.0, -1.0], [1.25, -0.75]] {
            let row = [centre];
            assert_eq!(street_centres(Which::Anno1800, &row), row);
            assert!(street_centres(Which::Anno117, &row).is_empty());
            let road = on_street(&row);
            assert!(road(centre));
            for axis in 0..2 {
                for (step, taken) in [(-0.501, false), (-0.5, true), (0.499, true), (0.5, false)] {
                    let mut at = centre;
                    at[axis] += step;
                    assert_eq!(road(at), taken, "{centre:?} at {at:?}");
                }
            }
        }
        assert!(!on_street(&[])([0.0; 2]));
    }

    #[test]
    fn a_turned_work_area_extends_the_scene_even_without_painted_trees() {
        let tile = |middle| Tile { middle, quarters: [true; 4] };
        let mut work = Work::default();
        let local = vec![tile([0.5, 0.5]), tile([2.5, 0.5])];
        work.add(Place::default(), local.clone(), true, true);
        let one = with_all_between(&work.under);
        assert_eq!(one.len(), 3);
        let turned = Stand { x: -1.0, turn: 90.0, ..Stand::default() };
        work.add(turned.place(), local, true, false);
        let both = with_all_between(&work.under);
        assert!(both.contains(&tile([0.5, 2.5])));
        assert!(one.iter().all(|at| both.contains(at)));
        assert_eq!(work.hidden, [[0.5, 0.5], [2.5, 0.5]]);
    }

    #[test]
    #[ignore = "reads the games: ANNO_GAMES"]
    fn the_scene_covers_one_and_two_work_areas() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let areas = shelf.areas().unwrap();
            let game = shelf.game.which;
            let area = areas
                .all
                .iter()
                .find(|area| match game {
                    Which::Anno1800 => area.guid == 1010266,
                    Which::Anno117 => {
                        area.cuts && area.files.iter().any(|cfg| shelf.is_for_land(cfg))
                    }
                })
                .unwrap();
            let cfg = area.files.iter().find(|cfg| shelf.is_for_land(cfg)).unwrap().as_str();
            let whole = is_whole(&Markers::read(cfg, &shelf.game)).unwrap();
            let count = areas.tiles(area, whole).len();
            let turned = Stand { x: 2.0, z: -2.0, turn: 90.0, ..Stand::default() };
            let both = [(cfg, Place::default()), (cfg, turned.place())];
            assert!(work(&shelf, &both, false, false).under.is_empty());
            for n in 1..=2 {
                let all = &both[..n];
                let work = work(&shelf, all, true, false);
                assert_eq!(work.under.len(), count * n);
                assert_eq!(work.hidden.len(), if game == Which::Anno1800 { count * n } else { 0 });
                let mut tiles: Vec<_> = plots(&shelf, all).into_iter().map(|(_, t)| t).collect();
                let plot = tiles.len();
                tiles.extend_from_slice(&work.under);
                let hull = with_all_between(&tiles);
                let covered = Built::of(hull.iter().map(|tile| tile.middle));
                assert!(work.under.iter().all(|tile| covered.is_on(tile.middle)));
                assert!(hull.len() > plot);
                if n == 2 {
                    assert!(hull.len() < count * n);
                }
                println!(
                    "{game:?} {} x {n}: plot {plot}, work {count}, hull {}",
                    area.guid,
                    hull.len()
                );
            }
        }
    }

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
