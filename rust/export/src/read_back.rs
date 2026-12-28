//! Objects of both games written as GLB files and read again (`opened`, and the words of the file itself), beside what
//! the game's own files have: `ANNO_GAMES`, the two folders of the games.
use std::collections::{BTreeSet, HashSet};

use anno_files::json::Json;

use super::*;

const OF_1800: [&str; 5] = [
    "data/graphics/buildings/residence/residence_tier05_01/residence_tier05_01.cfg",
    "data/graphics/buildings/production/heavy_06/heavy_06.cfg",
    "data/graphics/vehicle/clipper/clipper.cfg",
    "data/dlc03/graphics/vehicles/husky_sled/husky_01.cfg",
    "data/graphics/props/flags/animated_flags/flag_anim_horizontal_var13.cfg",
];
const OF_117: [&str; 5] = [
    "data/base/graphics/roman/buildings/residences/residence_tier01_01/residence_tier01_01.cfg",
    "data/base/graphics/roman/buildings/public/theatre/theatre_01.cfg",
    "data/base/graphics/celtic/units/ships/voada_ship/voada_ship_03.cfg",
    "data/base/graphics/library/wildlife/cow/cow_01.cfg",
    "data/base/graphics/library/props/flags/animated_flags/flag_anim_horizontal_var09.cfg",
];

/// How many there are of each thing.
#[derive(Debug, Default, PartialEq)]
struct Counts {
    /// Without crowds, which have no word of their own in the file, and without what only cuts a hole.
    parts: usize,
    triangles: usize,
    /// Those with a skeleton that a clip moves.
    moved: usize,
    /// The name of each, and whether it has a picture and a normal map. The file can have one of them in several
    /// colours, or with the logo of an owner at several places, each as a material of its own: they count once.
    materials: BTreeSet<(String, bool, bool)>,
}

fn many(own: &Counts) -> String {
    let with = |has: fn(&(String, bool, bool)) -> bool| {
        own.materials.iter().filter(|own| has(own)).count()
    };
    let (all, pictures, normals) = (own.materials.len(), with(|own| own.1), with(|own| own.2));
    let Counts { parts, triangles, moved, .. } = own;
    format!(
        "{parts} parts, {triangles} triangles, {moved} moved, {all} materials, {pictures} with a picture, {normals} \
         with a normal map"
    )
}

/// What the game's files have, counted here and not by the `Maker`.
fn wanted(game: &Game, order: &Order) -> Counts {
    let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: order.random };
    let all = whole(order.name, &order.around, &wish, game).all;
    let (day, animations) = (Hour::plain(false), Animations::open(game).unwrap());
    let mut own = Counts::default();
    for part in all.iter().filter(|own| own.time_slices.iter().all(|&own| day.shows(own))) {
        let model = match part.kind {
            Kind::Decal => shapes::flat_square(),
            _ => rdm::read(&game.bytes(&part.mesh).unwrap(), true).unwrap(),
        };
        let is_seen =
            |slot: u32| part.materials.get(slot as usize).is_none_or(|own| own.alpha != Alpha::Cut);
        let groups =
            model.meshes.iter().flat_map(|own| &own.groups).filter(|own| is_seen(own.material));
        let many = part.places.len().max(1);
        let before = own.triangles;
        for group in groups {
            own.triangles += many * (group.count / 3) as usize;
            let Some(one) = part.materials.get(group.material as usize) else { continue };
            // Props have no names for their materials: the file calls them like their picture.
            let picture =
                one.diffuse.as_deref().and_then(|own| own.rsplit('/').next()).unwrap_or("");
            let picture = picture.rsplit_once('.').map_or(picture, |own| own.0);
            let name = if one.name.is_empty() { picture } else { &one.name };
            own.materials.insert((name.to_owned(), one.diffuse.is_some(), one.normal.is_some()));
        }
        own.parts += usize::from(part.places.is_empty() && own.triangles > before);
        let root = Entries::read(&String::from_utf8_lossy(&game.bytes(&part.cfg).unwrap()));
        let sequences = Sequences::read(&root);
        let plays = sequences.all.iter().find(|own| Some(own.id) == part.sequence);
        let known = animations.of(game, &part.cfg, &root, part.entry);
        let has_clip = plays.is_some_and(|own| {
            own.clips.iter().filter(|own| own.model == part.entry).any(|own| {
                known
                    .get(own.animation)
                    .and_then(|own| own.as_ref())
                    .is_some_and(|own| own.scale != 0.0 && game.has(&own.file))
            })
        });
        own.moved += usize::from(model.is_skinned && has_clip && part.places.is_empty());
    }
    own
}

/// What stands in the *file*.
fn found(file: &[u8]) -> Counts {
    let saved = opened::read(file).unwrap();
    assert!(saved.problems.is_empty(), "{:?}", saved.problems);
    let long = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
    let own = Json::read(std::str::from_utf8(&file[20..20 + long]).unwrap().trim_end()).unwrap();
    let list = |own: &Json, name: &str| match own.get(name) {
        Some(Json::List(own)) => own.clone(),
        _ => Vec::new(),
    };
    let whole = |own: &Json, path: &[&str]| own.at(path)?.number().map(|own| own as usize);
    let nodes = list(&own, "nodes");
    let moved: HashSet<usize> = list(&own, "animations")
        .iter()
        .flat_map(|own| list(own, "channels"))
        .filter_map(|own| whole(&own, &["target", "node"]))
        .collect();
    let skins = list(&own, "skins");
    let is_moved = |own: &Json| {
        let joints = whole(own, &["skin"]).map_or(vec![], |own| list(&skins[own], "joints"));
        joints.iter().filter_map(Json::number).any(|own| moved.contains(&(own as usize)))
    };
    let used: HashSet<u32> = saved.pieces.iter().map(|own| own.1.groups[0].material).collect();
    let looks = || used.iter().filter_map(|&own| saved.looks.get(own as usize));
    for look in looks() {
        for own in [look.diffuse, look.normal, look.rough].into_iter().flatten() {
            assert!(
                any::any(&saved.pictures[own], usize::MAX).is_some(),
                "a picture of {}",
                look.name
            );
        }
    }
    Counts {
        parts: nodes.iter().filter(|own| own.at(&["extras", "anno"]).is_some()).count(),
        triangles: saved.pieces.iter().map(|own| own.1.indices.len() / 3).sum(),
        materials: looks()
            .map(|own| (own.name.clone(), own.diffuse.is_some(), own.normal.is_some()))
            .collect(),
        moved: nodes.iter().filter(|own| is_moved(own)).count(),
    }
}

/// `cargo test -p anno_export --lib -- --ignored --nocapture what_is_written_is_what_the_game_has`
#[test]
#[ignore = "needs both games"]
fn what_is_written_is_what_the_game_has() {
    let folders = std::env::var("ANNO_GAMES").unwrap();
    let mut lost = Vec::new();
    for folder in folders.split(';') {
        let game = Game::open(folder.as_ref()).unwrap();
        let all = if game.which == Which::Anno1800 { OF_1800 } else { OF_117 };
        for name in all {
            let (random, side) = (|| 0, Some(256));
            let order = Order {
                name,
                starts: None,
                preferred: vec![],
                around: Around::default(),
                parts: None,
                random: &random,
                side,
            };
            let (file, report) = made(&game, &order, &AtomicBool::new(false), |_| {}).unwrap();
            let (wanted, found) = (wanted(&game, &order), found(&file));
            println!(
                "GLB {:?} {name}: {} bytes, {} materials and {} pictures in the file\n  game {}\n  file {}\n  told {:?}",
                game.which,
                file.len(),
                report.materials,
                report.pictures,
                many(&wanted),
                many(&found),
                report.left_out
            );
            if wanted != found {
                lost.push(format!("{name}: {wanted:?}, but {found:?}"));
            }
        }
    }
    assert!(lost.is_empty(), "{}", lost.join("\n"));
}
