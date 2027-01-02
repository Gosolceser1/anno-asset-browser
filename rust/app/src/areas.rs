//! A building with the ground that it works on (`anno_files::work_area`): its tiles are marked on
//! the ground grid, and the trees stand there that the game plants for its region. In a scene, as in
//! the build mode, those who fell trees have theirs, wherever nothing else stands.
use std::collections::BTreeSet;

use anno_files::cfg::Place;
use anno_files::game::{Game, Which};
use anno_files::markers::{BUILDS, Markers};
use anno_files::mounts::Mount;
use anno_files::people::Actor;
use anno_files::planted::Planted;
use anno_files::scene::Stand;
use anno_files::work_area::{Area, Areas, Near, Tile, Trees, Works, is_whole};
use anno_files::{felling_117, felling_1800, woodcutters as woodcutters_of};
use anno_render::ground;

use crate::cast::Opening;
use crate::dice::Dice;
use crate::field_workers::{covers, from_there, there};
use crate::fields::pieces;
use crate::grove::{Grove, Life, Stands};
use crate::journal::tells;
use crate::model::{Model, is_mirrored};
use crate::plays::Picks;
use crate::shelf::{Beside, Shelf};
use crate::streets::{Streets, Tiles};
use crate::woodcutters::{self, Felled, Hut};
use crate::{free_area, grove_117, grove_1800, hunt, land};

/// Which tile of a session the middle of the building lies on, and the seed of that session: by
/// these the game decides where trees stand. Both are the viewer's own choice: a player builds where they like, and a
/// new game of Anno 1800 draws its seed by the clock, 100 + (32 random bits * 9901 >> 32), so 100 to 10000. That is
/// done by 0x140342e80, which sets up a new game (`imul rcx, rcx, 26ADh; shr rcx, 20h; add ecx, 64h` at 0x140342f92;
/// confirmed 2026-12-29); nothing is read there, it only says which seeds there can be. Whether a new game of Anno 117
/// draws the same way: NOT CHECKED.
const STANDS_ON: i32 = 200;
const SEED: u32 = 1800;
/// Points nearer than that count as one.
const STEP: f64 = 0.05;

/// OURS: the middle of a tile is so far, along x or z, from where a cart drives: half a tile, and
/// the quarter that it drives beside the middle of its street.
const CLEAR: f64 = 0.75;
/// Where a cart is, so often: it drives about a tile a second.
const EACH: f64 = 0.25;

/// Where those who *goes* are on their ways, each point once, as in the files of the game.
fn driven(goes: &[(Actor, Place)]) -> Vec<[f64; 2]> {
    let mut found = BTreeSet::new();
    for (own, _) in goes {
        let steps = (own.timeline.length as f64 / 1000.0 / EACH).ceil() as usize;
        for step in 0..=steps {
            let [x, _, z] = own.timeline.place(step as f64 * EACH).position;
            found.insert([x, z].map(|own| (own / STEP).round() as i64));
        }
    }
    found.into_iter().map(|own| own.map(|own| own as f64 * STEP)).collect()
}

/// The viewer stores street centers in quarter tiles with X mirrored, in both games.
/// Recover the grid origin as in streets::lay_beside. Its whole-tile offset cancels
/// when looking up both roads and work-area points on the same grid (desk::streets::tiles).
fn laid_on(
    which: Which,
    streets: &Tiles,
    blocks: impl Fn(i64) -> Option<bool>,
) -> impl Fn([f64; 2]) -> bool {
    let center = |[x, z]: [i64; 2]| [-(x as f64) / 4.0, z as f64 / 4.0];
    let first = streets.keys().next().copied().map(center);
    let tile = move |point: [f64; 2]| {
        first.map(|origin| [0, 1].map(|i| (point[i] - origin[i] + 0.5).floor() as i64))
    };
    let mut occupied = BTreeSet::new();
    if which == Which::Anno1800 {
        let mut unknown = BTreeSet::new();
        for (&at, &guid) in streets {
            match blocks(guid) {
                Some(true) => occupied.extend(tile(center(at))),
                Some(false) => {}
                None => {
                    unknown.insert(guid);
                }
            }
        }
        for guid in unknown {
            tells(&format!("NOT FOUND: whether street {guid} blocks a work area"));
        }
    }
    move |point| tile(point).is_some_and(|at| occupied.contains(&at))
}

/// Whether the tile about *at* lies on one of these *ways*.
fn is_on(ways: &[[f64; 2]], [x, z]: [f64; 2]) -> bool {
    let near = |one: f64, other: f64| (one - other).abs() < CLEAR - STEP;
    ways.iter().any(|own| near(own[0], x) && near(own[1], z))
}

/// Whether *at* lies in one of the outlines: there stands the building.
pub(crate) fn is_built(outlines: &[&Vec<[f64; 2]>], [x, z]: [f64; 2]) -> bool {
    outlines.iter().any(|own| {
        let ends = own.iter().zip(own.iter().cycle().skip(1));
        let crossed = ends.filter(|([ax, az], [bx, bz])| {
            (*az > z) != (*bz > z) && x < ax + (z - az) / (bz - az) * (bx - ax)
        });
        crossed.count() % 2 == 1
    })
}

/// What stands on the tiles, as mounts of the building, which of it are trees that fall and grow, and who fells them.
#[derive(Default)]
struct Wood {
    mounts: Vec<Mount>,
    lives: Vec<(usize, Life)>,
    felled: Vec<Felled>,
    lasts: f64,
}

/// The trees on these *tiles*. *works*: what happens on so many tiles; None: nothing does.
fn wood(
    planted: &Planted,
    trees: &Trees,
    tiles: &[Tile],
    dice: &Dice,
    works: impl Fn(usize) -> Option<Grove>,
) -> Wood {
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
        return Wood { mounts: all.collect(), ..Wood::default() };
    };
    tells(&grove.told());
    let (felled, lasts) = (woodcutters::felled(&grove.rounds, &places), grove.lasts);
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
    Wood { mounts: all, lives, felled, lasts }
}

/// What somebody does at the trees of that *area*; None: nobody goes there.
fn task(area: &Area) -> Option<woodcutters_of::Does> {
    use woodcutters_of::Does;
    if area.cuts { Some(Does::Fells) } else { area.gathers.then_some(Does::Gathers) }
}

/// What fells the trees there and lets new ones grow, by the rules of each game.
enum Does {
    Of1800(Works, felling_1800::Felling),
    /// How long a production takes, and how the trees grow.
    Of117(f64, [f64; 2], felling_117::Felling),
}

/// None: nobody fells there or plants anew, or it was not found, and then the trees stand still.
fn working(game: &Game, area: &Area, trees: Option<&Trees>) -> Option<Does> {
    if task(area).is_none() || area.plants == Some(false) || trees.is_none() {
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
    fn grove(&self, tiles: usize, radius: f64, task: woodcutters_of::Does, dice: &Dice) -> Grove {
        match self {
            Self::Of1800(works, rule) => grove_1800::of(tiles, radius, works, *rule, task, dice),
            Self::Of117(cycle, grows, rule) => {
                grove_117::of(tiles, radius, *cycle, *grows, *rule, task, dice)
            }
        }
    }
}

/// Those of the *tiles* on which the building itself does not stand.
fn beside(markers: &Markers, tiles: &[Tile]) -> Vec<Tile> {
    let outlines: Vec<_> = markers.of_kind(BUILDS).collect();
    tiles.iter().filter(|own| !is_built(&outlines, own.middle)).copied().collect()
}

/// What stands on these *free* tiles around a building. *dice*: by which it is chosen.
fn stands(game: &Game, area: &Area, dice: &Dice, free: &[Tile]) -> Wood {
    let trees = area.trees.iter().find(|own| !own.objects.is_empty());
    let does = working(game, area, trees);
    match (trees, Planted::read(game)) {
        (None, _) => {
            tells("NOT FOUND: trees that the game names for this ground");
            Default::default()
        }
        (Some(own), Some(planted)) if !planted.plants(&area.kind) => {
            tells(&format!("{}: the game plants none on such ground", own.name));
            Default::default()
        }
        (Some(own), Some(planted)) => {
            let does = does.as_ref().zip(task(area));
            let grove = |tiles| does.map(|(own, task)| own.grove(tiles, area.radius, task, dice));
            wood(&planted, own, free, dice, grove)
        }
        (Some(own), None) => {
            let why = "how the game plants them was NOT FOUND in the exe";
            tells(&format!("NOT DRAWN: {}: {why}", own.name));
            Default::default()
        }
    }
}

/// The first planting on empty land in an Anno 1800 show. No items or map setup overrides.
fn first_wood(
    game: &Game,
    areas: &Areas,
    own: &Fells,
    free: &[Tile],
    dice: &Dice,
    placed: f64,
) -> Option<Wood> {
    use anno_files::work_area::Needed;
    let area = own.area;
    let trees = area.trees.iter().find(|own| !own.objects.is_empty())?;
    let Some(Does::Of1800(works, rule)) = working(game, area, Some(trees)) else {
        return None;
    };
    let Needed::Percent(percent) = area.needed? else { return None };
    let [extra, cover] = works.forestation?;
    let planted = Planted::read(game)?;
    if !planted.plants(&area.kind) || works.pause < rule.rest {
        return None;
    }
    let taken = |point| !free.iter().any(|tile| tile.middle == point);
    let count = areas.counted(area, is_whole(&own.markers)?, taken, &[])?;
    let target = (percent as usize).checked_mul(cover)?.checked_mul(own.tiles.len())? / 10_000;
    let base = (works.workers as f32 * count.productivity as f32).ceil() as usize;
    let workers = if target > 0 { base.checked_add(extra)? } else { base };
    let stagger = felling_1800::Felling::stagger(game)?;
    let trip = rule.way(area.radius);
    let start = grove_1800::Planting { workers, base, target, stagger, trip, placed };
    let task = task(area)?;
    let grove = |tiles| {
        let own = start.first(tiles, works, rule, task, dice);
        let first = own.lives.iter().filter_map(|own| own.life.planted).min_by(f64::total_cmp);
        tells(&format!(
            "Build {}: {tiles} sites, threshold {target}, {workers} then {base} workers, step {stagger} ms, \
             trip {trip} ms, first {first:?} ms on scene clock, placed at {placed} s. \
             NOT DRAWN: planting clips. No simulation tick rounding.",
            area.guid,
        ));
        Some(own)
    };
    Some(wood(&planted, trees, free, dice, grove))
}

/// Who goes out to these trees and fells them, or gathers what they have.
fn fellers(shelf: &Shelf, area: &Area, markers: &Markers, wood: &Wood) -> Vec<(Actor, Place)> {
    if wood.felled.is_empty() {
        return Vec::new();
    }
    let Some(task) = task(area) else { return Vec::new() };
    let (found, said) = match shelf.woodcutters() {
        Ok(own) => {
            let felled = (&wood.felled[..], wood.lasts);
            woodcutters::of(&shelf.game, own, (area.guid, task), &Hut::of(markers), felled)
        }
        Err(why) => (Vec::new(), vec![format!("NOT DRAWN: who fells the trees: {why}")]),
    };
    said.iter().for_each(|own| tells(own));
    found
}

/// Who hunts around a building, and the animals. *is_free*: whether one can stand there.
fn hunters(
    shelf: &Shelf,
    area: &Area,
    markers: &Markers,
    is_free: &dyn Fn([f64; 2]) -> bool,
) -> Vec<(Actor, Place)> {
    let (found, said) = match shelf.hunters() {
        Ok(own) => hunt::of(&shelf.game, own, (area.guid, area.radius), &Hut::of(markers), is_free),
        Err(why) => (Vec::new(), vec![format!("NOT DRAWN: who hunts: {why}")]),
    };
    said.iter().for_each(|own| tells(own));
    found
}

/// What stands in the free ground around a building, and who goes there. *at*: where that stands,
/// x and z; *free*: the tiles on which nothing else does, *near*: the areas of its neighbours.
fn free_things(
    shelf: &Shelf,
    (areas, area): (&Areas, &Area),
    markers: &Markers,
    at: [f64; 2],
    free: &[Tile],
    near: &[Near],
) -> Vec<(Actor, Place)> {
    let own = match shelf.free_areas() {
        Ok(own) if own.of(area.guid).is_some() => own,
        Ok(_) => return Vec::new(),
        Err(why) => {
            tells(&format!("NOT DRAWN: what stands in a free area: {why}"));
            return Vec::new();
        }
    };
    let Some(whole) = is_whole(markers) else { return Vec::new() };
    let is_taken = |[x, z]: [f64; 2]| {
        let is_it =
            |own: &&Tile| (own.middle[0] - x).abs() <= 0.5 && (own.middle[1] - z).abs() <= 0.5;
        !free.iter().any(|own| is_it(&own))
    };
    let Some(counted) = areas.counted(area, whole, is_taken, near) else {
        tells(&format!("NOT DRAWN: {}: it does not say how much ground it needs", area.name));
        return Vec::new();
    };
    let ground = free_area::Ground {
        hut: &Hut::of(markers),
        all: &areas.tiles(area, whole),
        free,
        feeds: [counted.free, counted.needed],
        at,
    };
    let (found, said) = free_area::of(&shelf.game, own, area.guid, &ground);
    said.iter().for_each(|own| tells(own));
    found
}

/// A building of a scene that sends somebody to trees, with the tiles around it.
struct Fells<'a> {
    /// Its number in the scene.
    at: usize,
    area: &'a Area,
    markers: Markers,
    tiles: Vec<Tile>,
}

impl<'a> Fells<'a> {
    /// None: that *stand*, number *at* of its scene, has no area with trees that a scene shows.
    fn of(game: &Game, areas: &'a Areas, at: usize, stand: &Stand) -> Option<Self> {
        let area = areas.of(&stand.cfg).filter(|own| task(own).is_some())?;
        let markers = Markers::read(&stand.cfg, game);
        let tiles = areas.tiles(area, is_whole(&markers)?);
        Some(Self { at, area, markers, tiles })
    }
}

/// Whether `in_scene` has trees for any of these *stands*, a hunter or things in its free ground,
/// also while the switch is off.
pub fn has_any(shelf: &Shelf, stands: &[Stand]) -> bool {
    let is_one = |areas: &Areas| {
        stands.iter().any(|own| {
            let guid = areas.of(&own.cfg).map(|own| own.guid);
            Fells::of(&shelf.game, areas, 0, own).is_some()
                || guid.is_some_and(|own| {
                    shelf.hunters().is_ok_and(|all| all.of(own).is_some())
                        || shelf.free_areas().is_ok_and(|all| all.of(own).is_some())
                })
        })
    };
    shelf.areas().is_ok_and(is_one)
}

/// A completed Anno 1800 production chain shows its working woods alongside the
/// supplied fields. Opening a single building or placing one in Build is separate.
pub fn chain_area(shelf: &Shelf, stands: &[Stand]) -> Option<bool> {
    if shelf.game.which != Which::Anno1800 {
        return None;
    }
    let areas = shelf.areas().ok()?;
    let works = |stand: &Stand| areas.of(&stand.cfg).and_then(task).is_some();
    stands.iter().any(works).then_some(true)
}

/// The ground that a *stand* takes, as one sees it who stands in *middle*; a piece of a drawn field
/// says it by its name.
fn taken(game: &Game, stand: &Stand, middle: &Stand) -> impl Fn([f64; 2]) -> bool + use<> {
    let own = from_there(stand, middle);
    let markers = Markers::read(&stand.cfg, game);
    let outlines: Vec<Vec<[f64; 2]>> = markers
        .of_kind(BUILDS)
        .map(|own_line| own_line.iter().map(|&point| there(&own, point)).collect())
        .collect();
    let parts = if outlines.is_empty() { pieces::covered(&stand.cfg) } else { None };
    let parts: Vec<_> =
        parts.into_iter().flatten().map(|part| part.map(|point| there(&own, point))).collect();
    move |at| {
        is_built(&outlines.iter().collect::<Vec<_>>(), at)
            || parts.iter().any(|own| covers(own, at))
    }
}

/// The trees around those in a scene who work at them, put to what each building has; and who goes
/// out to them. OURS: a tile that two of them reach has a tree of the nearer one.
pub fn in_scene(
    shelf: &Shelf,
    all: &mut [(Stand, Opening)],
    streets: &Tiles,
    fresh: &[Option<f64>],
    goes: &[(Actor, Place)],
) -> Vec<(Actor, Place)> {
    let game = &shelf.game;
    let areas = match shelf.areas() {
        Ok(own) => own,
        Err(why) => {
            tells(&format!("NOT DRAWN: the trees around a building: {why}"));
            return Vec::new();
        }
    };
    let there_are: Vec<Stand> = all.iter().map(|own| own.0.clone()).collect();
    if !has_any(shelf, &there_are) {
        return Vec::new();
    }
    let one = |(at, stand)| Fells::of(game, areas, at, stand);
    let is_new = |own: &Fells| {
        game.which == Which::Anno1800
            && fresh.get(own.at).is_some_and(Option::is_some)
            && own.area.plants == Some(true)
    };
    let fells: Vec<Fells> = there_are.iter().enumerate().filter_map(one).collect();
    let on_street = laid_on(game.which, streets, |guid| match shelf.streets()? {
        Streets::Anno1800(own) => own.blocks_work_area(guid),
        Streets::Anno117(_) => None,
    });
    let ways = driven(goes);
    let blocked = |at| on_street(at) || is_on(&ways, at);
    let mut goes = Vec::new();
    for own in &fells {
        let middle = &there_are[own.at];
        let mut free = beside(&own.markers, &own.tiles);
        free.retain(|tile| !blocked(there(middle, tile.middle)));
        for (_, other) in there_are.iter().enumerate().filter(|one| one.0 != own.at) {
            let is_taken = taken(game, other, middle);
            free.retain(|tile| !is_taken(tile.middle));
        }
        for other in fells.iter().filter(|one| one.at != own.at) {
            let from = from_there(middle, &there_are[other.at]);
            let is_theirs = |tile: &Tile| {
                let [x, z] = there(&from, tile.middle);
                let [a, b] = tile.middle;
                let is_near = |own: &Tile| {
                    (own.middle[0] - x).abs() <= 0.5 && (own.middle[1] - z).abs() <= 0.5
                };
                let (far, mine) = (x.hypot(z), a.hypot(b));
                let is_nearer =
                    far < mine - 1e-6 || (far - mine).abs() <= 1e-6 && other.at < own.at;
                let theirs = if is_new(own) == is_new(other) { is_nearer } else { is_new(own) };
                theirs && other.tiles.iter().any(is_near)
            };
            free.retain(|tile| !is_theirs(tile));
        }
        // Two of a kind do not fell in step.
        let seed = format!("{} {}", middle.cfg, own.at);
        let wood = if is_new(own) {
            let Some(placed) = fresh[own.at] else { continue };
            let Some(wood) = first_wood(game, areas, own, &free, &Dice::fixed(&seed), placed)
            else {
                tells(&format!("NOT FOUND: initial planting data for {}", own.area.guid));
                continue;
            };
            wood
        } else {
            stands(game, own.area, &Dice::of(&seed), &free)
        };
        let who = fellers(shelf, own.area, &own.markers, &wood);
        goes.extend(who.into_iter().map(|(one, _)| (one, middle.place())));
        let opening = &mut all[own.at].1;
        let before = opening.mounts.len();
        opening.lives.extend(wood.lives.into_iter().map(|(at, life)| (before + at, life)));
        opening.mounts.extend(wood.mounts);
    }
    let is_there = |own: &i64| shelf.hunters().is_ok_and(|all| all.of(*own).is_some());
    for (at, middle) in there_are.iter().enumerate() {
        let area = areas.of(&middle.cfg).filter(|own| is_there(&own.guid));
        let Some(area) = area else { continue };
        let others = there_are.iter().enumerate().filter(|one| one.0 != at);
        let others: Vec<_> = others.map(|(_, own)| taken(game, own, middle)).collect();
        let is_free = |at: [f64; 2]| others.iter().all(|own| !own(at));
        let who = hunters(shelf, area, &Markers::read(&middle.cfg, game), &is_free);
        goes.extend(who.into_iter().map(|(one, _)| (one, middle.place())));
    }
    let has_things = |own: &i64| shelf.free_areas().is_ok_and(|all| all.of(*own).is_some());
    for (at, middle) in there_are.iter().enumerate() {
        let area = areas.of(&middle.cfg).filter(|own| has_things(&own.guid));
        let Some(area) = area else { continue };
        let markers = Markers::read(&middle.cfg, game);
        let Some(whole) = is_whole(&markers) else { continue };
        let others = || there_are.iter().enumerate().filter(|one| one.0 != at).map(|own| own.1);
        let taken: Vec<_> = others().map(|own| taken(game, own, middle)).collect();
        let mut free = beside(&markers, &areas.tiles(area, whole));
        free.retain(|tile| {
            !blocked(there(middle, tile.middle)) && !taken.iter().any(|own| own(tile.middle))
        });
        let near = |own: &Stand| {
            Some(Near {
                middle: there(&from_there(own, middle), [0.0; 2]),
                area: areas.number(&own.cfg)?,
            })
        };
        let near: Vec<_> = others().filter_map(near).collect();
        let stands = [middle.x, middle.z].map(|own| own + f64::from(STANDS_ON));
        let who = free_things(shelf, (areas, area), &markers, stands, &free, &near);
        goes.extend(who.into_iter().map(|(one, _)| (one, middle.place())));
    }
    goes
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

    let wood = stands(game, area, &Dice::of(cfg), &beside(&markers, &tiles));
    let goes = if picks.is_ruin {
        Vec::new()
    } else {
        let mut goes = fellers(shelf, area, &markers, &wood);
        goes.extend(hunters(shelf, area, &markers, &|_| true));
        let (at, free) = ([f64::from(STANDS_ON); 2], beside(&markers, &tiles));
        goes.extend(free_things(shelf, (areas, area), &markers, at, &free, &[]));
        goes
    };
    let (gives, land) = std::sync::mpsc::channel();
    let (under, trees, builds) = (&tiles, wood.mounts.clone(), markers.clone());
    let paints = move || match shelf.land(cfg, (under, land::OF_AREA), land::Whose::Own) {
        Ok(mut own) => {
            let outlines: Vec<_> = builds.of_kind(BUILDS).collect();
            let is_built = |at: [f64; 2]| is_built(&outlines, at);
            // The ground that is laid here is the area and a rim.
            let is_hidden = |at: [f64; 2]| {
                let is_on =
                    |own: &Tile| [0, 1].iter().all(|&of| (own.middle[of] - at[of]).abs() <= 0.5);
                area.hides_grass && under.iter().any(is_on)
            };
            let bare = land::Bare { is_built: &is_built, is_hidden: &is_hidden };
            own.grows(game, (under, land::OF_AREA), &trees, bare);
            drop(gives.send(own));
        }
        Err(why) => tells(&format!("NOT FOUND, no ground: {why}")),
    };
    let beside = Beside { mounts: wood.mounts, lives: wood.lives, goes, land: Some(land) };
    let mut model = std::thread::scope(|scope| {
        // It ends its sender with it, so that nobody waits for what was not found.
        scope.spawn(paints);
        shelf.model_with(cfg, picks, beside)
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
pub(crate) mod tests {

    use anno_files::helps::Added;
    use anno_files::whole_chain::Chains;

    use super::*;
    use crate::chain_scene::with_streets;
    use crate::field_workers::around;

    // woodcutters::of emits one timeline per worker in order when all are available.
    // Somebody walking past the tree can be closer than the person cutting it.
    fn working_distance(
        workers: &[(f64, Option<i64>)],
        assigned: usize,
        work: &[i64],
    ) -> Option<f64> {
        let &(distance, clip) = workers.get(assigned)?;
        (distance < 0.2 && work.contains(&clip?)).then_some(distance)
    }

    #[test]
    fn a_passerby_neither_masks_nor_replaces_the_assigned_worker() {
        let workers = [(0.05, Some(1)), (0.15, Some(2)), (0.2, Some(2)), (0.0, None)];
        assert_eq!(working_distance(&workers, 1, &[2]), Some(0.15));
        for assigned in [0, 2, 3, 4] {
            assert_eq!(working_distance(&workers, assigned, &[2]), None);
        }
    }

    /// Every building of the games that sends somebody to trees: he is at each when it falls, or
    /// when he is done.
    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn somebody_is_at_each_tree_that_falls() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let areas = shelf.areas().unwrap();
            let plays = shelf.woodcutters().unwrap().plays.as_ref().unwrap();
            for area in areas.all.iter().filter(|own| task(own).is_some()) {
                let does = task(area).unwrap();
                let Some(cfg) = area.files.first() else { continue };
                let markers = Markers::read(cfg, &shelf.game);
                let Some(whole) = is_whole(&markers) else { continue };
                let free = beside(&markers, &areas.tiles(area, whole));
                // Keep the random run for every area. Repeat the entire Camphora diagnostic
                // sweep too, including all layouts where a passerby was closer to the tree.
                let trials = match (shelf.game.which, area.guid) {
                    (Which::Anno1800, 133030) => 64,
                    _ => 0,
                };
                for trial in 0..=trials {
                    let dice = if trial == 0 {
                        Dice::of(cfg)
                    } else {
                        Dice::fixed(&format!("{cfg} {trial}"))
                    };
                    let wood = stands(&shelf.game, area, &dice, &free);
                    let goes = fellers(&shelf, area, &markers, &wood);
                    if trial > 0 {
                        assert!(!goes.is_empty(), "no workers for {cfg}, trial {trial}");
                    }
                    if !goes.is_empty() {
                        let expected = wood.felled.iter().map(|one| one.worker + 1).max();
                        assert_eq!(Some(goes.len()), expected, "incomplete worker list for {cfg}");
                    }
                    let (mut seen, mut missed, mut farthest) = (0, 0, 0.0_f64);
                    let all = wood.felled.iter();
                    for own in all.filter(|own| own.falls > 100.0 && own.falls < wood.lasts) {
                        let now = (own.falls - 50.0) / 1000.0;
                        let sample = |(one, _): &(Actor, Place)| {
                            let [x, _, z] = one.timeline.place(now).position;
                            ((x - own.tree[0]).hypot(z - own.tree[1]), one.timeline.clip(now).0)
                        };
                        let workers: Vec<_> = goes.iter().map(sample).collect();
                        let work = &plays.of(does).works;
                        if let Some(distance) = working_distance(&workers, own.worker, work) {
                            seen += 1;
                            farthest = farthest.max(distance);
                        } else {
                            missed += 1;
                            if !workers.is_empty() {
                                println!(
                                    "MISS {own:?} at {now} s, work {work:?}, workers {workers:?}"
                                );
                            }
                        }
                    }
                    let (which, name, all) = (shelf.game.which, &area.name, goes.len());
                    let first = wood.felled.iter().find(|own| own.falls > 0.0);
                    println!(
                        "{which:?} {} {name}: {all} go out; at {seen} trees that fall, \
                         not at {missed}; {farthest:.2} tiles off; first {first:?}; {cfg}; \
                         trial {trial}",
                        area.guid
                    );
                    assert!(all == 0 || missed == 0 && seen > 0, "{name}, trial {trial}");
                }
            }
        }
    }

    /// Two of each that fells trees, close to each other and turned: no tree stands in a building
    /// or on the tile of another, each has some, and those who fell them are at theirs.
    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn two_that_fell_trees_share_the_ground() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let areas = shelf.areas().unwrap();
            for area in areas.all.iter().filter(|own| task(own).is_some()) {
                let Some(cfg) = area.files.first() else { continue };
                // Some planters have their trees only with the ground that the player chooses.
                if area.trees.iter().all(|own| own.objects.is_empty())
                    || is_whole(&Markers::read(cfg, &shelf.game)).is_none()
                {
                    continue;
                }
                // On whole tiles, as the game puts them: one with an odd side is half a tile off
                // when it is turned.
                let corner = around(&shelf.game, cfg).unwrap()[0];
                let stand = |x, z, turn| {
                    let own = Stand { cfg: cfg.clone(), x, z, turn, ..Stand::default() };
                    let off = there(&own, corner).map(|own| own - own.round());
                    Stand { x: x + off[0], z: z - off[1], ..own }
                };
                let there_are = [stand(40.0, -30.0, 90.0), stand(48.0, -30.0, 0.0)];
                let none = |own: &Stand| (own.clone(), Opening::default());
                let mut all: Vec<_> = there_are.iter().map(none).collect();
                let goes = in_scene(&shelf, &mut all, &Tiles::new(), &[], &[]);
                let mut trees: Vec<[f64; 2]> = Vec::new();
                for (stand, opening) in &all {
                    // One tile has many in turn: a tree, its stump and the next one.
                    let mut own: Vec<[f64; 2]> = Vec::new();
                    for mount in &opening.mounts {
                        let [x, _, z] = mount.place.position;
                        let at = there(stand, [x, z]);
                        if own.iter().all(|own| (own[0] - at[0]).hypot(own[1] - at[1]) > 1e-6) {
                            own.push(at);
                        }
                    }
                    assert!(!own.is_empty(), "{cfg}");
                    print!("{} trees, {} of them change; ", own.len(), opening.lives.len());
                    trees.extend(own);
                }
                let whole = Stand::default();
                for stand in &there_are {
                    let is_taken = taken(&shelf.game, stand, &whole);
                    // In the space of `whole`, whose picture is mirrored.
                    let is_in = |own: &&[f64; 2]| is_taken(**own);
                    assert_eq!(trees.iter().filter(is_in).count(), 0, "{cfg}");
                }
                let mut least = f64::INFINITY;
                for (at, one) in trees.iter().enumerate() {
                    let all =
                        trees[..at].iter().map(|own| (own[0] - one[0]).hypot(own[1] - one[1]));
                    least = all.fold(least, f64::min);
                }
                println!("{:.2} apart at least, {} go out: {cfg}", least, goes.len());
                assert!(least > 0.2, "{cfg}");
            }
        }
    }

    /// All chains of both games: the trees keep off the ways of the carts.
    #[test]
    #[ignore = "needs installed Anno 1800"]
    fn cotton_fabric_shows_the_huts_growing_wood_and_keeps_roads_free() {
        let shelf = Shelf::read(std::env::var("ANNO_1800").unwrap().as_ref()).unwrap();
        let chains = Chains::read(&shelf.game).unwrap();
        for added in [Added::default(), Added { module: true, fertilizer: true, power: true }] {
            let (scene, streets) = with_streets(&shelf, &chains, 124742, added).unwrap();
            cotton_growth(&shelf, &scene, &streets, added);
        }
    }

    pub(crate) fn cotton_growth(
        shelf: &Shelf,
        scene: &crate::chain_scene::Whole,
        streets: &Tiles,
        added: Added,
    ) {
        let areas = shelf.areas().unwrap();
        let hut = areas.all.iter().find(|own| own.guid == 1010266).unwrap();
        assert_eq!(hut.radius, 9.0);
        assert_eq!(chain_area(shelf, &scene.stands), Some(true));
        let mut all: Vec<_> =
            scene.stands.iter().cloned().map(|s| (s, Opening::default())).collect();
        let at = all.iter().position(|(s, _)| hut.files.contains(&s.cfg)).unwrap();
        let actors = in_scene(shelf, &mut all, streets, &[], &scene.goes);
        let (stand, opening) = &all[at];
        let work = Fells::of(&shelf.game, areas, at, stand).unwrap();
        let road = laid_on(shelf.game.which, streets, |guid| match shelf.streets()? {
            Streets::Anno1800(own) => own.blocks_work_area(guid),
            Streets::Anno117(_) => None,
        });
        let places = opening
            .mounts
            .iter()
            .map(|own| {
                let [x, _, z] = own.place.position;
                let point = there(stand, [x, z]);
                assert!(!road(point), "{point:?} on street");
                point.map(f64::to_bits)
            })
            .collect::<BTreeSet<_>>();
        let mut grows = 0;
        for seconds in [0., 60., 171., 359.] {
            let mut up = 0;
            let mut growing = 0;
            let mut inside = 0;
            let mut growing_inside = 0;
            for (&index, life) in &opening.lives {
                let pose = life.stands(seconds);
                if pose != crate::figure::GONE {
                    let [x, _, z] = opening.mounts[index].place.position;
                    let near = x.hypot(z) <= hut.radius;
                    inside += usize::from(near);
                    up += 1;
                    if life.stands(seconds + 1.)[5] > pose[5] {
                        growing += 1;
                        growing_inside += usize::from(near && life.grows.is_some());
                    }
                }
            }
            if seconds == 171.0 {
                println!(
                    "hut at ({}, {}), {} work tiles, radius {} at {seconds}s: \
                        {inside} active, {growing_inside} growing inside, no sites on roads",
                    stand.x,
                    stand.z,
                    work.tiles.len(),
                    hut.radius
                );
            }
            grows += growing;
            println!(
                "{added:?} {} stands, {} streets, {} tree sites, {} actors, \
                     {seconds}s {up} active transforms, {growing} growing",
                all.len(),
                streets.len(),
                places.len(),
                actors.len()
            );
        }
        assert!(!places.is_empty() && grows > 0);
    }

    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn no_tree_stands_where_a_cart_drives() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let chains = Chains::read(&shelf.game).unwrap();
            let (mut with_trees, mut nearest, mut longest) = (0, f64::INFINITY, 0.0_f64);
            for own in chains.all() {
                let Ok((whole, streets)) =
                    with_streets(&shelf, &chains, own.guid, Added::default())
                else {
                    continue;
                };
                let from = std::time::Instant::now();
                let has = has_any(&shelf, &whole.stands);
                longest = longest.max(from.elapsed().as_secs_f64() * 1000.0);
                let none = |own: &Stand| (own.clone(), Opening::default());
                let mut all: Vec<_> = whole.stands.iter().map(none).collect();
                in_scene(&shelf, &mut all, &streets, &[], &whole.goes);
                let trees = all.iter().flat_map(|(stand, own)| {
                    let at = |mount: &Mount| {
                        let [x, _, z] = mount.place.position;
                        there(stand, [x, z])
                    };
                    own.mounts.iter().map(at).collect::<Vec<_>>()
                });
                let trees: Vec<_> = trees.collect();
                assert!(has || trees.is_empty(), "{}", own.guid);
                with_trees += usize::from(!trees.is_empty() && !whole.goes.is_empty());
                let ways = driven(&whole.goes);
                for tree in &trees {
                    let far = ways.iter().map(|own| (own[0] - tree[0]).hypot(own[1] - tree[1]));
                    nearest = far.fold(nearest, f64::min);
                }
            }
            println!(
                "{with_trees} chains have trees and carts, the nearest are {nearest:.2} apart"
            );
            println!("whether a scene has any took up to {longest:.1} ms");
            assert!(with_trees > 0 && nearest > 0.2, "{nearest}");
        }
    }

    /// With no carts, the hut must still leave a laid road free. Count each location once,
    /// even if it has several trees in succession.
    #[test]
    #[ignore = "needs the installed Anno 1800: ANNO_GAMES"]
    fn a_lumberjacks_hut_leaves_a_road_free_without_carts() {
        let folders = std::env::var("ANNO_GAMES").unwrap();
        let shelf = folders
            .split(';')
            .map(|folder| Shelf::read(folder.as_ref()).unwrap())
            .find(|own| own.game.which == Which::Anno1800)
            .unwrap();
        let areas = shelf.areas().unwrap();
        let hut = areas.all.iter().find(|own| own.guid == 1010266).unwrap();
        let stand = Stand { cfg: hut.files[0].clone(), ..Stand::default() };
        let positions = |streets: &Tiles| {
            let mut all = [(stand.clone(), Opening::default())];
            in_scene(&shelf, &mut all, streets, &[], &[]);
            let position = |own: &Mount| {
                let [x, _, z] = own.place.position;
                there(&stand, [x, z]).map(f64::to_bits)
            };
            all[0].1.mounts.iter().map(position).collect::<BTreeSet<_>>()
        };
        let road: Tiles = (-34..=34).step_by(4).map(|x| ([x, 10], 101308)).collect();
        let bare = positions(&Tiles::new());
        let beside = positions(&road);
        println!("{} trees before the road, {} after", bare.len(), beside.len());
        assert_eq!((bare.len(), beside.len()), (196, 180));
        assert!(beside.is_subset(&bare));
        assert_eq!(positions(&Tiles::new()), bare);
        let mut new = [(stand.clone(), Opening::default())];
        let actors = in_scene(&shelf, &mut new, &Tiles::new(), &[Some(0.)], &[]);
        let lives = &new[0].1.lives;
        println!("{} actors for the later felling trips", actors.len());
        assert_eq!(lives.len(), new[0].1.mounts.len());
        let seen =
            |at| lives.iter().filter(|(_, life)| life.stands(at) != crate::figure::GONE).count();
        assert_eq!(seen(0.), 0);
        assert_eq!(seen(36.998), 0);
        assert!(seen(60.) > 0 && seen(60.) < lives.len());
        assert!(seen(1800.) > 40 && seen(1800.) <= bare.len());
        assert_eq!(seen(3600.), seen(1800.));
        println!("Initial trees at 0, 60, 1800 s: {}, {}, {}", seen(0.), seen(60.), seen(1800.));
        for placed in [500., -60.] {
            let mut shifted = [(stand.clone(), Opening::default())];
            in_scene(&shelf, &mut shifted, &Tiles::new(), &[Some(placed)], &[]);
            let now = &shifted[0].1.lives;
            assert_eq!(now.len(), lives.len());
            for (index, tree) in now {
                for age in [0., 36.998, 60., 450., 1800.] {
                    if placed + age >= 0. {
                        assert_eq!(tree.stands(placed + age), lives[index].stands(age));
                    }
                }
            }
        }
    }

    #[test]
    fn laid_roads_block_1800_work_tiles_without_carts_but_decals_do_not() {
        let streets = Tiles::from([([6, -10], 1), ([2, -10], 2), ([-2, -10], 1)]);
        let blocks = laid_on(Which::Anno1800, &streets, |guid| Some(guid == 1));
        assert!(blocks([-1.5, -2.5]));
        assert!(blocks([-2.0, -3.0]));
        assert!(!blocks([-1.0, -2.5]));
        assert!(!blocks([-0.5, -2.5]));
        assert!(blocks([0.5, -2.5]));
        assert!(!blocks([0.5, -1.5]));
        let hut = Stand { x: 1.5, z: -3.5, turn: 90.0, ..Stand::default() };
        assert!(blocks(there(&hut, [1.0, 0.0])));
        assert!(!blocks(there(&hut, [1.0, 1.0])));
    }

    #[test]
    fn street_grid_follows_the_scene_offset_and_removal() {
        let mut streets = Tiles::from([([-1, 3], 1), ([3, 3], 1)]);
        let at = [0.25, 0.75];
        assert!(laid_on(Which::Anno1800, &streets, |_| Some(true))(at));
        streets.remove(&[-1, 3]);
        assert!(!laid_on(Which::Anno1800, &streets, |_| Some(true))(at));
        assert!(!laid_on(Which::Anno1800, &Tiles::new(), |_| unreachable!())(at));
    }

    #[test]
    fn streets_in_117_do_not_use_the_1800_work_area_rule() {
        let streets = Tiles::from([([6, -10], 1)]);
        let blocks = laid_on(Which::Anno117, &streets, |_| unreachable!());
        assert!(!blocks([-1.5, -2.5]));
    }

    #[test]
    fn a_tile_beside_the_street_is_free() {
        // A cart a quarter of a tile beside the middle of its street, which lies at z = 0.
        let way = [[3.0, 0.25]];
        assert!(is_on(&way, [3.0, 0.0]) && is_on(&way, [3.5, -0.4]));
        assert!(!is_on(&way, [3.0, 1.0]) && !is_on(&way, [4.0, 0.25]) && !is_on(&[], [3.0, 0.0]));
    }

    #[test]
    fn no_tree_stands_where_the_building_does() {
        let own = vec![[-1.0, -2.0], [1.0, -2.0], [1.0, 2.0], [-1.0, 2.0]];
        let is = |at| is_built(&[&own], at);
        assert!(is([0.5, 1.5]) && is([-0.5, -1.5]));
        assert!(!is([1.5, 0.5]) && !is([0.5, 2.5]) && !is_built(&[], [0.0, 0.0]));
    }
}
