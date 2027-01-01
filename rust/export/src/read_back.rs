//! Objects of both games written as GLB files and read again (`opened`, and the words of the file itself), beside what
//! the game's own files have: `ANNO_GAMES`, the two folders of the games.
use std::collections::{BTreeSet, HashSet};

use anno_files::json::Json;
use anno_files::mounts::{Mount, Mounts};

use super::*;

const OF_1800: [&str; 5] = [
    "data/graphics/buildings/residence/residence_tier05_01/residence_tier05_01.cfg",
    "data/graphics/buildings/production/heavy_06/heavy_06.cfg",
    "data/graphics/vehicle/clipper/clipper.cfg",
    "data/dlc03/graphics/vehicles/husky_sled/husky_01.cfg",
    "data/graphics/props/flags/animated_flags/flag_anim_horizontal_var13.cfg",
];
/// Each cuts a hole into ground or water.
const HOLE_1800: &str = "data/graphics/buildings/production/heavy_02/heavy_02.cfg";
const HOLE_117: &str = "data/base/graphics/celtic/units/ships/voada_ship/voada_ship_03.cfg";
const OF_117: [&str; 6] = [
    "data/base/graphics/roman/buildings/residences/residence_tier01_01/residence_tier01_01.cfg",
    "data/base/graphics/roman/buildings/public/theatre/theatre_01.cfg",
    "data/base/graphics/celtic/units/ships/voada_ship/voada_ship_03.cfg",
    "data/base/graphics/library/wildlife/cow/cow_01.cfg",
    "data/base/graphics/library/props/flags/animated_flags/flag_anim_horizontal_var09.cfg",
    // Its corners say much of wind and ground.
    "data/base/graphics/celtic/buildings/ornaments/systems/wall_01/wall_gate.cfg",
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
    /// The different colours of corners.
    said: BTreeSet<[u8; 4]>,
}

fn many(own: &Counts) -> String {
    let with = |has: fn(&(String, bool, bool)) -> bool| {
        own.materials.iter().filter(|own| has(own)).count()
    };
    let said = own.said.len();
    let (all, pictures, normals) = (own.materials.len(), with(|own| own.1), with(|own| own.2));
    let Counts { parts, triangles, moved, .. } = own;
    format!(
        "{parts} parts, {triangles} triangles, {moved} moved, {all} materials, {pictures} with a picture, {normals} \
         with a normal map, {said} colours of corners"
    )
}

/// What the game's files have, counted here and not by the `Maker`.
fn wanted(game: &Game, order: &Order) -> Counts {
    let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: order.random };
    let all = whole(order.name, &order.around, &wish, game).all;
    let (day, animations) = (Hour::plain(false), Animations::open(game).unwrap());
    let mut own = Counts::default();
    let read = |part: &Part| rdm::read(&game.bytes(&part.mesh).unwrap(), true).unwrap();
    let cutting = all.iter().filter(|own| cuts::is_any(own) && cuts::stays(own));
    let holes: Vec<_> = cutting.flat_map(|own| cuts::of(own, &read(own))).collect();
    for part in all.iter().filter(|own| own.time_slices.iter().all(|&own| day.shows(own))) {
        let model = match part.kind {
            Kind::Decal => {
                cuts::square(part, &holes).map_or_else(shapes::flat_square, |own| (*own).clone())
            }
            _ => read(part),
        };
        own.said.extend(model.meshes.iter().flat_map(|own| &own.colors));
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
    // Without what is there only by night: the second root and all under it, and what has no size.
    let mut nodes = list(&own, "nodes");
    let is_night = |own: &Json| own.get("name").and_then(Json::text) == Some("By night");
    let root = nodes.iter().position(is_night);
    let hangs = |own: &Json| own.at(&["extras", "annoRda", "byNight"]).is_some();
    let mut waiting: Vec<usize> = (0..nodes.len()).filter(|&own| hangs(&nodes[own])).collect();
    waiting.extend(root);
    if !waiting.is_empty() {
        while let Some(at) = waiting.pop() {
            let under = list(&nodes[at], "children");
            waiting.extend(under.iter().filter_map(Json::number).map(|own| own as usize));
            nodes[at] = Json::Object(Vec::new());
        }
        root.into_iter().for_each(|_| _ = nodes.pop());
    }
    // Only the animation that the file opens with; the others have numbers.
    let moved: HashSet<usize> = list(&own, "animations")
        .iter()
        .filter(|own| own.get("name").and_then(Json::text) == Some("sequence"))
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
        said: opened::said(file, shapes::SAID)
            .iter()
            .map(|own| own.map(|own| (own * 255.0).round() as u8))
            .collect(),
    }
}

/// Objects of which an asset puts more on them than their .cfg has, and what that is called there.
const MOUNTED_1800: [(&str, &str); 11] = [
    (
        "data/dlc03/graphics/buildings/production/production_colony03_01/production_colony03_01.cfg",
        "quay on",
    ),
    ("data/graphics/buildings/production/agriculture_01/agriculture_01_field_06.cfg", "quay on"),
    (
        "data/dlc07/graphics/buildings/special/harbor_module_01/harbor_module_01_export_cross.cfg",
        "quay on",
    ),
    (
        "data/dlc07/graphics/buildings/special/harbor_module_04/harbor_module_04_pier_tcross.cfg",
        "quay on",
    ),
    ("data/graphics/buildings/special/harbor_01/harbor_01_var02.cfg", "quay on"),
    ("data/cdlc04/graphics/vehicles/skinpack_ships_01/battle_cruiser/battle_cruiser.cfg", "turret"),
    ("data/dlc11/graphics/vehicle/ships/monitor_flak/monitor_flak_01.cfg", "turret"),
    ("data/cdlc15/graphics/buildings/special/kontor_01/kontor_01_01.cfg", "flag of war"),
    ("data/dlc06/graphics/vehicle/animal_handler/animal_handler_colony_02_03_back.cfg", "part"),
    (
        "data/dlc09/graphics/buildings/residence/residence_tier05_01/residence_tier05_01_01.cfg",
        "roof",
    ),
    ("data/graphics/buildings/special/harbor_06_colony01/harbor_06_colony01.cfg", "turret"),
];
const MOUNTED_117: [(&str, &str); 5] = [
    ("data/base/graphics/roman/buildings/harbor/kontor_01/kontor_01.cfg", "element"),
    ("data/base/graphics/roman/infrastructure/walls/tower_stone/roman_tower_02.cfg", "element"),
    (
        "data/base/graphics/roman/infrastructure/walls/gate_stone_empty/gate_stone_empty.cfg",
        "gate in the wall",
    ),
    ("data/dlc02/graphics/roman/units/vehicles/quadriga/quadriga_front_01.cfg", "part"),
    ("data/base/graphics/roman/units/army/slinger_lean_m_01/slinger_lean_m_01.cfg", "soldier"),
];

/// One object, written and read again; what differs.
fn differs(game: &Game, name: &str, mounts: &[Mount]) -> Option<String> {
    let order = Order {
        name,
        starts: None,
        preferred: vec![],
        around: Around { mounts, ..Around::default() },
        parts: None,
        random: &|| 0,
        side: Some(256),
        flats: &[],
        meshes: &[],
    };
    let (file, report) = made(game, &order, &AtomicBool::new(false), |_| {}).unwrap();
    if let Ok(folder) = std::env::var("ANNO_GLB") {
        let name = name.rsplit(['/', '.']).nth(1).unwrap();
        std::fs::write(format!("{folder}/{name}.glb"), &file).unwrap();
    }
    let (wanted, found) = (wanted(game, &order), found(&file));
    println!(
        "GLB {:?} {name}: {} bytes, {} materials, {} pictures and {} further movements in the file\n  game {}\n  file {}\n  told {:?}",
        game.which,
        file.len(),
        report.materials,
        report.pictures,
        report.movements,
        many(&wanted),
        many(&found),
        report.left_out
    );
    (wanted != found).then(|| format!("{name}: {wanted:?}, but {found:?}"))
}

/// What is there only by night and hangs on something that is there by day is in the file without a size.
#[test]
#[ignore = "needs both games"]
fn what_hangs_there_by_night_is_in_a_file() {
    let (day, night) = (Hour::plain(false), Hour::plain(true));
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let game = Game::open(folder.as_ref()).unwrap();
        let mut names: Vec<&str> = game.names().filter(|own| own.ends_with(".cfg")).collect();
        names.sort_unstable();
        let mut found = Vec::new();
        for name in names {
            let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: &|| 0 };
            let all = whole(name, &Around::default(), &wish, &game).all;
            let count = all.iter().filter(|own| {
                let is = |hour: &Hour| own.time_slices.iter().all(|&own| hour.shows(own));
                !own.hung.is_empty() && is(&night) && !is(&day)
            });
            let count = count.count();
            if count > 0 {
                found.push((name, count));
            }
        }
        println!("BY NIGHT {:?}: {} have some", game.which, found.len());
        for (name, count) in found.iter().take(3) {
            println!("  {count} {name}");
            assert_eq!(differs(&game, name, &[]), None);
        }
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
        let all = if game.which == Which::Anno1800 { &OF_1800[..] } else { &OF_117[..] };
        lost.extend(all.iter().filter_map(|name| differs(&game, name, &[])));
    }
    assert!(lost.is_empty(), "{}", lost.join("\n"));
}

/// What only cuts a hole is left out on purpose and does not count; a hole whose mesh cannot be read has failed.
#[test]
#[ignore = "needs both games"]
fn a_hole_counts_only_when_its_mesh_cannot_be_read() {
    let folders = std::env::var("ANNO_GAMES").unwrap();
    for folder in folders.split(';') {
        let game = Game::open(folder.as_ref()).unwrap();
        let name = if game.which == Which::Anno1800 { HOLE_1800 } else { HOLE_117 };
        let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: &|| 0 };
        let all = whole(name, &Around::default(), &wish, &game).all;
        let holes: Vec<_> = all.iter().filter(|own| is_hole(own)).collect();
        assert!(!holes.is_empty(), "{name} cuts no hole");
        let order = Order {
            name,
            starts: None,
            preferred: vec![],
            around: Around::default(),
            parts: None,
            random: &|| 0,
            side: Some(256),
            flats: &[],
            meshes: &[],
        };
        let counts = |is_broken: bool| {
            let mut own = Maker::new(&game, &order);
            if is_broken {
                let mesh = holes[0].mesh.to_lowercase();
                own.models.insert(mesh, Err("not readable".into()));
            }
            own.parts(&order, &AtomicBool::new(false), &mut |_| ()).unwrap();
            (own.report.placed, own.report.all)
        };
        let (placed, many) = counts(false);
        assert_eq!((placed, many), (all.len() - holes.len(), placed), "{name}");
        let is_same = |own: &&&Part| own.mesh.eq_ignore_ascii_case(&holes[0].mesh);
        let broken = holes.iter().filter(is_same).count();
        assert_eq!(counts(true), (placed, placed + broken), "{name}");
    }
}

/// The same with guns, a flag of war, storeys, wagons, a quay, a crew and a troop; and that each of them brings parts.
#[test]
#[ignore = "needs both games"]
fn what_an_asset_puts_on_an_object_is_in_its_file() {
    let folders = std::env::var("ANNO_GAMES").unwrap();
    let mut lost = Vec::new();
    for folder in folders.split(';') {
        let game = Game::open(folder.as_ref()).unwrap();
        let is_1800 = game.which == Which::Anno1800;
        let mounts = Mounts::read(&game).unwrap();
        for (name, label) in if is_1800 { &MOUNTED_1800[..] } else { &MOUNTED_117[..] } {
            // A soldier alone is the first of his choices, his troop the last.
            let choices = mounts.choices(name);
            let choice = if *label == "soldier" { choices.last() } else { choices.first() };
            let all = mounts.on(name, choice.copied(), &game).all;
            let mut labels: Vec<&str> = all.iter().map(|own| own.label.as_str()).collect();
            labels.dedup();
            println!("ON {name}: {} {:?}", all.len(), &labels[..labels.len().min(4)]);
            if !all.iter().any(|own| own.label.starts_with(label)) {
                lost.push(format!("{name}: nothing called {label:?} is on it"));
            }
            let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: &|| 0 };
            let many = |mounts: &[Mount]| {
                whole(name, &Around { mounts, ..Around::default() }, &wish, &game).all.len()
            };
            let bare = many(&[]);
            for own in &all {
                if many(std::slice::from_ref(own)) == bare {
                    lost.push(format!("{name}: {} ({}) brings no part", own.label, own.cfg));
                }
            }
            lost.extend(differs(&game, name, &all));
        }
    }
    assert!(lost.is_empty(), "{}", lost.join("\n"));
}

/// The smallest of the first objects that are moved in each way the shaders have is written, and says all that Blender
/// needs for it.
#[test]
#[ignore = "needs both games"]
fn each_way_of_the_wind_is_in_a_file() {
    use anno_files::nodes::{waves, wind};
    /// So many .cfg files are looked into, spread over the whole list.
    const LOOKED: usize = 1500;
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let game = Game::open(folder.as_ref()).unwrap();
        let mut ways = wind::read(&game).unwrap_or_else(|why| panic!("{why}"));
        ways.extend(waves::read(&game).unwrap_or_else(|why| panic!("{why}")));
        let mut names: Vec<&str> = game.names().filter(|own| own.ends_with(".cfg")).collect();
        names.sort_unstable();
        let step = (names.len() / LOOKED).max(1);
        let mut found: HashMap<&str, (usize, &str)> = HashMap::new();
        for name in names.into_iter().step_by(step) {
            let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: &|| 0 };
            let parts = whole(name, &Around::default(), &wish, &game).all;
            let materials = parts.iter().flat_map(|own| own.materials.iter());
            for way in materials.flat_map(|own| [wind::moves(own), waves::draws(own)]).flatten() {
                let best = found.entry(way).or_insert((usize::MAX, name));
                if parts.len() < best.0 && parts.len() > 1 {
                    *best = (parts.len(), name);
                }
            }
        }
        for way in &ways {
            let Some(&(many, name)) = found.get(way.name) else {
                println!("WIND {:?} {}: in none of those looked at", game.which, way.name);
                continue;
            };
            let order = Order {
                name,
                starts: None,
                preferred: vec![],
                around: Around::default(),
                parts: None,
                random: &|| 0,
                side: Some(256),
                flats: &[],
                meshes: &[],
            };
            let started = std::time::Instant::now();
            let (file, report) = made(&game, &order, &AtomicBool::new(false), |_| {}).unwrap();
            let long = started.elapsed().as_secs_f64();
            if let Ok(folder) = std::env::var("ANNO_GLB") {
                std::fs::write(format!("{folder}/{:?}_{}.glb", game.which, way.name), &file)
                    .unwrap();
            }
            let size = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
            let text = std::str::from_utf8(&file[20..20 + size]).unwrap();
            let own = Json::read(text).unwrap();
            let told = own.at(&["asset", "extras", "annoRda", "wind"]).unwrap_or_else(|| {
                panic!("{name}: no wind: {:?}", report.left_out);
            });
            assert!(told.at(&["programs", way.name, "steps"]).is_some(), "{name}");
            let Some(Json::List(strength)) = told.get("strength") else { panic!("{name}") };
            let light = told.get("light").and_then(Json::text).unwrap();
            let all = strength.iter().filter_map(Json::number);
            let [least, most] =
                all.fold([f64::MAX, f64::MIN], |[a, b], own| [a.min(own), b.max(own)]);
            println!(
                "WIND {:?} {}: {name}, {many} parts, {long:.1} s, light {light}, {} numbers of {least:.3} to \
                 {most:.3}, told {:?}",
                game.which,
                way.name,
                strength.len(),
                report.left_out
            );
        }
    }
}

/// For ANNO_GLB: the smallest object with windows that shine by night, and one with many of them.
#[test]
#[ignore = "needs the games"]
fn windows_that_shine_by_night_are_in_a_file() {
    const LOOKED: usize = 1500;
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let game = Game::open(folder.as_ref()).unwrap();
        let mut names: Vec<&str> = game.names().filter(|own| own.ends_with(".cfg")).collect();
        names.sort_unstable();
        let step = (names.len() / LOOKED).max(1);
        let mut found = Vec::new();
        for name in names.into_iter().step_by(step) {
            let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: &|| 0 };
            let parts = whole(name, &Around::default(), &wish, &game).all;
            let lit = parts.iter().flat_map(|own| own.materials.iter());
            let lit = lit.filter(|own| anno_files::nodes::night::of(own).is_some()).count();
            if lit > 0 {
                found.push((parts.len(), lit, name));
            }
        }
        found.sort_unstable();
        let most = found.iter().filter(|own| own.0 < 60).max_by_key(|own| own.1);
        println!("NIGHT {:?}: {} with such windows", game.which, found.len());
        for (which, &(parts, lit, name)) in [found.first(), most].into_iter().flatten().enumerate()
        {
            let order = Order {
                name,
                starts: None,
                preferred: vec![],
                around: Around::default(),
                parts: None,
                random: &|| 0,
                side: Some(256),
                flats: &[],
                meshes: &[],
            };
            let (file, report) = made(&game, &order, &AtomicBool::new(false), |_| {}).unwrap();
            if let Ok(folder) = std::env::var("ANNO_GLB") {
                std::fs::write(format!("{folder}/{:?}_night{which}.glb", game.which), &file)
                    .unwrap();
            }
            let size = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
            let own = Json::read(std::str::from_utf8(&file[20..20 + size]).unwrap()).unwrap();
            let told = own.at(&["asset", "extras", "annoRda", "night"]).unwrap_or_else(|| {
                panic!("{name}: no night: {:?}", report.left_out);
            });
            let number = |own: &str| told.at(&["numbers", own]).and_then(Json::number);
            println!(
                "NIGHT {name}: {parts} parts, {lit} materials, {:?} {:?} {:?} {:?}, told {:?}",
                told.get("light"),
                number("cGlowBrightness"),
                number("cNightGlowBrightness"),
                told.get("many"),
                report.left_out
            );
        }
    }
}

/// For ANNO_GLB: the smallest object with depth by a map of heights, and one with many such materials.
#[test]
#[ignore = "needs the games"]
fn depth_by_heights_is_in_a_file() {
    use anno_files::nodes::relief;
    const LOOKED: usize = 1500;
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let game = Game::open(folder.as_ref()).unwrap();
        let mut names: Vec<&str> = game.names().filter(|own| own.ends_with(".cfg")).collect();
        names.sort_unstable();
        let step = (names.len() / LOOKED).max(1);
        let (mut found, mut scales) = (Vec::new(), std::collections::BTreeMap::new());
        for name in names.into_iter().step_by(step) {
            let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: &|| 0 };
            let parts = whole(name, &Around::default(), &wish, &game).all;
            let own = parts.iter().flat_map(|own| own.materials.iter());
            let deep: Vec<f64> = own.filter_map(relief::of).map(|own| own.0).collect();
            deep.iter().for_each(|own| *scales.entry(format!("{own}")).or_insert(0) += 1);
            if !deep.is_empty() {
                found.push((parts.len(), deep.len(), name));
            }
        }
        found.sort_unstable();
        println!("DEPTH {:?}: {} objects, scales {scales:?}", game.which, found.len());
        let most = found.iter().filter(|own| own.0 < 60).max_by_key(|own| own.1);
        for (which, &(parts, deep, name)) in [found.first(), most].into_iter().flatten().enumerate()
        {
            let order = Order {
                name,
                starts: None,
                preferred: vec![],
                around: Around::default(),
                parts: None,
                random: &|| 0,
                side: Some(256),
                flats: &[],
                meshes: &[],
            };
            let (file, report) = made(&game, &order, &AtomicBool::new(false), |_| {}).unwrap();
            if let Ok(folder) = std::env::var("ANNO_GLB") {
                std::fs::write(format!("{folder}/{:?}_depth{which}.glb", game.which), &file)
                    .unwrap();
            }
            let size = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
            let own = Json::read(std::str::from_utf8(&file[20..20 + size]).unwrap()).unwrap();
            let told = own.at(&["asset", "extras", "annoRda", "relief", "each", "steps"]);
            assert!(told.is_some(), "{name}: no depth: {:?}", report.left_out);
            println!("DEPTH {name}: {parts} parts, {deep} materials, told {:?}", report.left_out);
        }
    }
}

/// Second pictures, rooms behind windows and pictures that slide. With ANNO_GLB the files are kept there.
#[test]
#[ignore = "needs the games, and goes through many objects"]
fn pictures_over_pictures_are_in_a_file() {
    use anno_files::nodes::rooms;
    const LOOKED: usize = 2500;
    type Has = fn(&anno_files::material::Material) -> bool;
    let kinds: [(&str, Has); 4] = [
        ("second", |own| own.layers.second.is_some()),
        ("room", |own| rooms::of(own).is_some()),
        ("slides", |own| own.layers.scroll.is_some()),
        ("changes", |own| own.layers.cycle.is_some()),
    ];
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let game = Game::open(folder.as_ref()).unwrap();
        let mut names: Vec<&str> = game.names().filter(|own| own.ends_with(".cfg")).collect();
        names.sort_unstable();
        let step = (names.len() / LOOKED).max(1);
        let mut found: [Vec<(usize, &str)>; 4] = Default::default();
        for name in names.into_iter().step_by(step) {
            let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: &|| 0 };
            let parts = whole(name, &Around::default(), &wish, &game).all;
            for (found, (_, has)) in found.iter_mut().zip(&kinds) {
                if parts.iter().flat_map(|own| own.materials.iter()).any(has) {
                    found.push((parts.len(), name));
                }
            }
        }
        for (found, (kind, _)) in found.iter_mut().zip(&kinds) {
            found.sort_unstable();
            println!("OVER {:?} {kind}: {} objects", game.which, found.len());
            let middle = found.get(found.len() / 3).filter(|own| own.0 < 60);
            for (which, &(parts, name)) in [found.first(), middle].into_iter().flatten().enumerate()
            {
                let order = Order {
                    name,
                    starts: None,
                    preferred: vec![],
                    around: Around::default(),
                    parts: None,
                    random: &|| 0,
                    side: Some(512),
                    flats: &[],
                    meshes: &[],
                };
                let (file, report) = made(&game, &order, &AtomicBool::new(false), |_| {}).unwrap();
                if let Ok(folder) = std::env::var("ANNO_GLB") {
                    std::fs::write(format!("{folder}/{:?}_{kind}{which}.glb", game.which), &file)
                        .unwrap();
                }
                let size = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
                let own = Json::read(std::str::from_utf8(&file[20..20 + size]).unwrap()).unwrap();
                let rules = match *kind {
                    "second" => Some("second"),
                    "room" => Some("rooms"),
                    "changes" => Some("changes"),
                    _ => None,
                };
                if let Some(rules) = rules {
                    let told = own.at(&["asset", "extras", "annoRda", rules]);
                    assert!(told.is_some(), "{name}: {:?}", report.left_out);
                }
                println!("OVER {name}: {parts} parts, told {:?}", report.left_out);
            }
        }
    }
}
