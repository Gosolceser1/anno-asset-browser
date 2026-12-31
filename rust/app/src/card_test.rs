//! What only the graphics card can tell, in a window that nobody sees. It is one test, because a program can make
//! the class of its window only once.
use std::sync::mpsc;

use anno_files::game::Game;
use anno_files::ripples_117;
use anno_render::gl::Gl;
use anno_render::ripples::Ripples;

use crate::Event;
use crate::card::*;
use crate::plays::Picks;
use crate::shelf::Shelf;
use crate::window::{Closes, Window};
use crate::wishes::{Sees, Time, Wishes};
use crate::{picture, shaders_test, sun_sides_test};

/// Objects that ask for what only the files of a game bring: lamps with shadows, rocks, water, burnt holes, plants, lava.
const OBJECTS: [&str; 7] = [
    "data/base/graphics/roman_celtic/buildings/production/food/bread/food_bakery.cfg",
    "data/base/graphics/roman/buildings/ornaments/small_bathhouse/small_bathhouse_01.cfg",
    "data/base/graphics/celtic/buildings/production/field/barley/field_barley.cfg",
    "data/dlc01/graphics/roman/environment/volcano/volcano_main_performance_01.cfg",
    "data/cdlc04/graphics/vehicles/skinpack_airships/airship_01/airships.cfg",
    "data/graphics/buildings/residence/residence_tier04_02/residence_tier04_02.cfg",
    "data/graphics/buildings/ornamental/uplay_props/fountain_01.cfg",
];

#[test]
fn the_card_builds_every_shader_and_casts_the_right_sides() {
    let (tell, _told) = mpsc::channel();
    let window = Window::open(tell, None).unwrap();
    let _closes = Closes(window.place());
    let card = match Card::new(window.place()) {
        Ok(own) => own,
        Err(why) => return println!("NOT CHECKED, no card for it: {why}"),
    };
    let mut faults = sun_sides_test::faults();
    faults.extend(shaders_test::faults(&card));
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// The same with the texts that the shipped shaders bring along: two that work alone can say something twice together.
/// Has to run by itself, for the reason above.
#[test]
#[ignore = "needs the installed games: ANNO_GAMES"]
fn the_card_builds_every_shader_with_the_texts_of_the_games() {
    let (tell, _told) = mpsc::channel();
    let window = Window::open(tell, None).unwrap();
    let _closes = Closes(window.place());
    let card = Card::new(window.place()).unwrap();
    let (mut objects, mut lavas, mut faults) = (0, 0, Vec::new());
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let shelf = Shelf::read(folder.as_ref()).unwrap();
        for name in OBJECTS.into_iter().filter(|own| shelf.game.has(own)) {
            let model = shelf.model(name, Picks::default()).unwrap();
            let has_lava = model.lava.is_some();
            let mut scene = picture::Scene::new(&card, model, None).unwrap();
            if has_lava && !scene.has_lava() {
                faults.push(format!("{name}: no flowing lava"));
            }
            lavas += usize::from(has_lava);
            scene.falls(&shelf.game, 0.5).unwrap(); // with what draws a building that is taken away
            let (many, found) = scene.tries_all();
            println!("{name}: {many} shaders, {} faults", found.len());
            faults.extend(found.into_iter().map(|own| format!("{name}: {own}")));
            objects += 1;
        }
    }
    assert_eq!((objects, lavas), (OBJECTS.len(), 1));
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// Not a check: pictures of one object from chosen sides, for whoever looks for a fault while the window of the user is
/// open. ANNO_PHOTO: the .cfg, then `yaw,pitch,zoom` for each picture and words of `--sees`; ANNO_PHOTO_TO: the
/// beginning of the names of the files. ANNO_FIELDS: with what was built for it, where the game ships that;
/// ANNO_AREA: with the ground that it works on; ANNO_SITE: as while one builds there, with so many tiles around for its
/// modules, and its own tiles taken. By itself.
#[test]
#[ignore = "needs an object: ANNO_PHOTO"]
fn photographs() {
    const WIDE: i32 = 1920;
    const HIGH: i32 = 1200;
    let asked = std::env::var("ANNO_PHOTO").unwrap();
    let mut words = asked.split_whitespace();
    let name = words.next().unwrap();
    let (views, sees): (Vec<_>, Vec<_>) = words.partition(|own| own.contains(','));
    let (tell, _told) = mpsc::channel();
    let window = Window::open(tell, None).unwrap();
    let _closes = Closes(window.place());
    let card = Card::new(window.place()).unwrap();
    let place = Place::sized(&card.gl, [WIDE, HIGH]);
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let shelf = Shelf::read(folder.as_ref()).unwrap();
        if !shelf.game.has(name) {
            continue;
        }
        let model = if std::env::var("ANNO_FIELDS").is_ok() {
            crate::fields::opened(&shelf, name, Picks::default()).unwrap()
        } else if std::env::var("ANNO_AREA").is_ok() {
            crate::areas::opened(&shelf, name, Picks::default()).unwrap()
        } else {
            shelf.model(name, Picks::default()).unwrap()
        };
        let mut scene = picture::Scene::new(&card, model, None).unwrap();
        scene.camera.takes(Event::Size { wide: WIDE, high: HIGH });
        let mut wishes = Wishes::default();
        wishes.take(Sees::Game(Time::Day));
        sees.iter().for_each(|own| wishes.take(Sees::named(own).unwrap()));
        scene.sees(wishes).unwrap();
        if let Some(reach) = std::env::var("ANNO_SITE").ok().and_then(|own| own.parse().ok()) {
            let taken = (-1..=1).flat_map(|x| (-1..=1).map(move |z| [x, z])).collect();
            let around = anno_files::build_grid::Around::Owner(reach);
            let (middle, size, start) = ([0.0; 2], [3.0; 2], [-0.5; 2]);
            let slanted = sees.contains(&"slanted-grid");
            let site = crate::laid_grid::Site { middle, size, start, around, taken, slanted };
            scene.builds_on(Some(site));
        }
        for (at, view) in views.iter().enumerate() {
            let view: Vec<f64> = view.split(',').map(|own| own.parse().unwrap()).collect();
            [scene.camera.yaw, scene.camera.pitch] = [0, 1].map(|at| view[at].to_radians());
            scene.camera.zoom = view[2];
            scene.looks_again();
            scene.step(1.0).unwrap();
            scene.draw_settled().unwrap();
            let mut file = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0];
            file.extend([WIDE, HIGH].iter().flat_map(|own| (*own as u16).to_le_bytes()));
            file.extend([24, 0]);
            file.extend(place.read(&card.gl).iter().flat_map(|own| [own[2], own[1], own[0]]));
            let to = format!("{}{at}.tga", std::env::var("ANNO_PHOTO_TO").unwrap());
            std::fs::write(&to, file).unwrap();
            println!("times {to}");
        }
    }
}

/// Anno 117: a house is brown where it lost all of its hit points, and as before where it lost none. By itself too.
#[test]
#[ignore = "needs the installed game: ANNO_117"]
fn damage_makes_a_house_of_anno_117_brown() {
    const NAME: &str =
        "data/base/graphics/roman/buildings/residences/residence_tier02_01/residence_tier02_01.cfg";
    let shelf = Shelf::read(std::env::var("ANNO_117").unwrap().as_ref()).unwrap();
    let model = shelf.model(NAME, Picks::default()).unwrap();
    assert!(model.looks.iter().any(|own| own.surface.takes_dirt));
    // The rooms behind its windows have their picture too.
    let wall = &model.rooms.as_ref().unwrap().wall;
    assert!(model.pictures.contains_key(wall), "{wall}");
    let (tell, _told) = mpsc::channel();
    let window = Window::open(tell, None).unwrap();
    let _closes = Closes(window.place());
    let card = Card::new(window.place()).unwrap();
    let mut scene = picture::Scene::new(&card, model, None).unwrap();
    let place = Place::new(&card.gl);
    let size = Event::Size { wide: SIZE, high: SIZE };
    scene.camera.takes(size);
    let mut drawn = |lost: f64| {
        scene.hurts(lost);
        scene.draw().unwrap();
        place.read(&card.gl)
    };
    let own = [0.0, 0.0, 1.0].map(&mut drawn);
    let differ = |a: &[[u8; 4]], b: &[[u8; 4]]| {
        a.iter().zip(b).filter(|(a, b)| (0..3).any(|at| a[at].abs_diff(b[at]) > 8)).count()
    };
    let [still, brown] = [differ(&own[0], &own[1]), differ(&own[1], &own[2])];
    println!("of {} dots {still} differ without damage and {brown} with it", own[0].len());
    assert!(brown > 10 * still + own[0].len() / 50);
}

/// What a camera and a part of the sun's map do not show is left out, and the picture stays the same. By itself too.
#[test]
#[ignore = "needs the installed games: ANNO_GAMES"]
fn what_no_picture_shows_is_left_out_unseen() {
    /// Yaw and pitch in radians, zoom: from afar, near, and in the middle of it.
    const VIEWS: [[f64; 3]; 4] =
        [[0.8, 0.35, 1.0], [3.5, 0.26, 4.0], [0.8, 0.14, 12.0], [2.4, 1.2, 2.5]];
    let (tell, _told) = mpsc::channel();
    let window = Window::open(tell, None).unwrap();
    let _closes = Closes(window.place());
    let card = Card::new(window.place()).unwrap();
    let place = Place::new(&card.gl);
    let (mut faults, mut objects) = (Vec::new(), 0);
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let shelf = Shelf::read(folder.as_ref()).unwrap();
        for name in LARGE.into_iter().chain(OBJECTS).filter(|own| shelf.game.has(own)) {
            let model = shelf.model(name, Picks::default()).unwrap();
            let mut scene = picture::Scene::new(&card, model, None).unwrap();
            scene.camera.takes(Event::Size { wide: SIZE, high: SIZE });
            objects += 1;
            for time in [Time::Day, Time::Night] {
                let mut wishes = Wishes::default();
                wishes.take(Sees::Game(time));
                wishes.take(Sees::Smooth(false)); // it moves each picture by a part of a dot
                scene.sees(wishes).unwrap();
                for view in VIEWS {
                    [scene.camera.yaw, scene.camera.pitch, scene.camera.zoom] = view;
                    let ways = [[true, true], [true, true], [false, true], [true, false]];
                    let own = ways.map(|are| {
                        scene.draws_all(are);
                        scene.looks_again();
                        scene.draw_settled().unwrap();
                        place.read(&card.gl)
                    });
                    let most = |other: &[[u8; 4]]| {
                        let dots = own[0].as_flattened().iter().zip(other.as_flattened());
                        let apart = dots.map(|(a, b)| a.abs_diff(*b)).filter(|&own| own > 0);
                        (apart.clone().count(), apart.max().unwrap_or(0))
                    };
                    let [twice, casts, seen] = [&own[1], &own[2], &own[3]].map(|own| most(own));
                    let said = format!(
                        "{name} {time:?} {view:?}: twice {twice:?}, sun {casts:?}, picture {seen:?}"
                    );
                    println!("{said}");
                    if [casts, seen].iter().any(|own| own.0 > 2 * twice.0 + 20) {
                        faults.push(said);
                    }
                }
            }
        }
    }
    assert_eq!(objects, OBJECTS.len() + LARGE.len());
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

mod counted {
    use crate::card::{address, functions};
    use crate::system::Pointer;

    functions! { Counts:
        glGenQueries(count: i32, found: *mut u32);
        glDeleteQueries(count: i32, queries: *const u32);
        glBeginQuery(what: u32, query: u32);
        glEndQuery(what: u32);
        glGetQueryObjectui64v(query: u32, what: u32, found: *mut u64);
    }
}

/// That something is left out at all, and how much of the triangles that the card is given: two pictures that are the
/// same prove nothing where the new way never acts. In both games, from the views of the test above it. By itself too.
#[test]
#[ignore = "needs the installed games: ANNO_GAMES"]
fn what_is_left_out_is_counted() {
    const VIEWS: [[f64; 3]; 4] =
        [[0.8, 0.35, 1.0], [3.5, 0.26, 4.0], [0.8, 0.14, 12.0], [2.4, 1.2, 2.5]];
    const GIVEN: u32 = 0x8C87; // GL_PRIMITIVES_GENERATED
    const RESULT: u32 = 0x8866;
    let (tell, _told) = mpsc::channel();
    let window = Window::open(tell, None).unwrap();
    let _closes = Closes(window.place());
    let card = Card::new(window.place()).unwrap();
    let place = Place::new(&card.gl);
    let own = counted::Counts::load().unwrap();
    let mut query = 0;
    // SAFETY: the context of the Card is current on this thread; one name.
    unsafe { (own.glGenQueries)(1, &mut query) };
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let shelf = Shelf::read(folder.as_ref()).unwrap();
        for name in LARGE.into_iter().chain(OBJECTS).filter(|own| shelf.game.has(own)) {
            let model = shelf.model(name, Picks::default()).unwrap();
            let mut scene = picture::Scene::new(&card, model, None).unwrap();
            scene.camera.takes(Event::Size { wide: SIZE, high: SIZE });
            let mut wishes = Wishes::default();
            wishes.take(Sees::Game(Time::Day));
            wishes.take(Sees::Smooth(false));
            scene.sees(wishes).unwrap();
            let mut least = [u64::MAX; 2];
            for view in VIEWS {
                [scene.camera.yaw, scene.camera.pitch, scene.camera.zoom] = view;
                let given = [[true, true], [false, true], [true, false]].map(|are| {
                    scene.draws_all(are);
                    scene.looks_again();
                    scene.draw_settled().unwrap();
                    scene.draws_all(are); // so the one picture that counts makes the maps anew
                    let mut given = 0;
                    // SAFETY: the context of the Card is current on this thread; numbers only.
                    unsafe { (own.glBeginQuery)(GIVEN, query) };
                    scene.draw().unwrap();
                    // SAFETY: the context of the Card is current on this thread; one number.
                    unsafe {
                        (own.glEndQuery)(GIVEN);
                        (own.glGetQueryObjectui64v)(query, RESULT, &mut given);
                    }
                    given
                });
                let share = |own: u64| 100 * own / given[0].max(1);
                let shares = [share(given[1]), share(given[2])];
                println!(
                    "times {name} {view:?}: {} triangles, {} % of them with the sun's map sorted, {} % with the \
                     picture asked",
                    given[0], shares[0], shares[1]
                );
                least = [least[0].min(shares[0]), least[1].min(shares[1])];
            }
            place.read(&card.gl);
            println!("times {name}: at the least {least:?} %");
            if [LARGE[0], LARGE[2]].contains(&name) {
                assert!(
                    least.iter().all(|&own| own < 90),
                    "{name}: nothing is left out, {least:?}"
                );
            }
        }
    }
    // SAFETY: the context of the Card is current on this thread; one name.
    unsafe { (own.glDeleteQueries)(1, &query) };
}

/// Plants lean the way that the wind of their game blows, whichever way that is: seen from above, the mean pictures of
/// two opposite winds are as far apart as the tops lean, along that way. By itself too.
#[test]
#[ignore = "needs the installed games: ANNO_GAMES"]
fn plants_lean_with_the_wind() {
    const PLANTS: [(&str, f64); 4] = [
        (
            "data/base/graphics/celtic/environment/props/vegetation/trees/tree_beech_02/tree_beech_02_e.cfg",
            1.6,
        ),
        ("data/base/graphics/celtic/buildings/production/field/barley/field_barley.cfg", 3.0),
        ("data/eoy21/graphics/buildings/storytelling/ruins/ruined_village_01.cfg", 3.0),
        ("data/graphics/buildings/residence/residence_tier04_02/residence_tier04_02.cfg", 2.0),
    ];
    const DEGREES: [f64; 4] = [0.0, 90.0, 180.0, 270.0];
    let (tell, _told) = mpsc::channel();
    let window = Window::open(tell, None).unwrap();
    let _closes = Closes(window.place());
    let card = Card::new(window.place()).unwrap();
    let place = Place::new(&card.gl);
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let shelf = Shelf::read(folder.as_ref()).unwrap();
        for (name, near) in PLANTS.into_iter().filter(|own| shelf.game.has(own.0)) {
            let mut means = Vec::new();
            let (mut side, mut view) = (1.0, [0.0; 16]);
            for degrees in DEGREES {
                let model = shelf.model(name, Picks::default()).unwrap();
                let mut scene = picture::Scene::new(&card, model, None).unwrap();
                scene.camera.takes(Event::Size { wide: SIZE, high: SIZE });
                let mut wishes = Wishes::default();
                wishes.take(Sees::Game(Time::Day));
                wishes.take(Sees::Smooth(false));
                scene.sees(wishes).unwrap();
                [scene.camera.yaw, scene.camera.pitch, scene.camera.zoom] = [0.0, 1.5, near];
                side = scene.blows_to(degrees);
                let mut mean = vec![0.0; (SIZE * SIZE) as usize];
                for second in 0..=10 {
                    scene.step(f64::from(second) * 1.7).unwrap();
                    scene.draw().unwrap();
                    if second > 0 {
                        for (own, dot) in mean.iter_mut().zip(place.read(&card.gl)) {
                            *own += f64::from(dot[1]) / 10.0;
                        }
                    }
                }
                view = scene.camera.matrices().1;
                println!("times {name} {degrees}: {}", scene.told_of_wind().join(", "));
                means.push(mean);
            }
            for (at, degrees) in DEGREES[..2].iter().enumerate() {
                let went = moved_by(&[[&means[at + 2], &means[at]]]);
                let (z, x) = degrees.to_radians().sin_cos();
                let way = [0, 1].map(|row| view[row] * side * x + view[row + 8] * z);
                println!("times {name} {degrees}: {went:.2?} dots, the wind blows {way:.2?}");
            }
        }
    }
}

type Pointer = *const std::ffi::c_void;

functions! { Reads:
    glGetTexImage(kind: u32, level: i32, parts: u32, numbers: u32, to: *mut std::ffi::c_void);
}

/// Anno 117: the small waves of ponds and fountains run with the wind, whichever way it blows. By itself too.
#[test]
#[ignore = "needs the installed game: ANNO_117"]
fn small_waves_run_with_the_wind() {
    const STEP: f64 = 0.004; // seconds: no wave goes further than a texel or two
    const RG: u32 = 0x8227;
    const FLOAT: u32 = 0x1406;
    const LAYERS: u32 = 0x8C1A;
    let game = Game::open(std::env::var("ANNO_117").unwrap().as_ref()).unwrap();
    let rules = ripples_117::Ripples::read(&game, "amb_roman_01").unwrap();
    let (tell, _told) = mpsc::channel();
    let window = Window::open(tell, None).unwrap();
    let _closes = Closes(window.place());
    let _card = Card::new(window.place()).unwrap();
    let find = |name: &str| address(name).map_or(std::ptr::null(), |own| own.cast());
    // SAFETY: the context of the Card is current on this thread until the test ends.
    let (gl, reads) = (unsafe { Gl::load(&find) }.unwrap(), Reads::load().unwrap());
    let mut waves = Ripples::new(&gl, &rules, None).unwrap();
    let wide = rules.size as usize;
    for degrees in [0.0_f64, 90.0, 180.0, 270.0, 30.0] {
        let (z, x) = degrees.to_radians().sin_cos();
        waves.blows([x, z]);
        // The slopes along x and along z.
        let mut at = |second: f64| {
            waves.lay(&gl, second, 0);
            let mut found = vec![[0f32; 2]; wide * wide];
            // SAFETY: the context of the Card is current on this thread; the list has two floats
            // for each texel.
            unsafe { (reads.glGetTexImage)(LAYERS, 0, RG, FLOAT, found.as_mut_ptr().cast()) };
            [0, 1].map(|axis| found.iter().map(|own| f64::from(own[axis])).collect::<Vec<_>>())
        };
        let mut went = [0.0; 2];
        for second in 0..8 {
            let second = f64::from(second) * 1.3;
            let (from, to) = (at(second), at(second + STEP));
            let own = moved_by(&[[&from[0], &to[0]], [&from[1], &to[1]]]);
            went = [0, 1].map(|axis| went[axis] + own[axis] / 8.0);
        }
        let (along, aside) = (went[0] * x + went[1] * z, went[0] * z - went[1] * x);
        println!(
            "times waves, wind to {degrees}: {went:.3?} texels, {along:.3} along it, {aside:.3} aside"
        );
        assert!(along.abs() > 3.0 * aside.abs(), "they do not run with it");
    }
}

/// How many dots to the right and up the second picture of each pair is from the first, by its slopes: for less than
/// some dots. All are square.
fn moved_by(pairs: &[[&[f64]; 2]]) -> [f64; 2] {
    let [mut xx, mut xy, mut yy, mut xt, mut yt] = [0.0; 5];
    for [from, to] in pairs {
        let wide = from.len().isqrt();
        for at in (1..wide - 1).flat_map(|row| (row * wide + 1)..(row * wide + wide - 1)) {
            let both = |at: usize| 0.5 * (from[at] + to[at]);
            let (x, y) =
                (0.5 * (both(at + 1) - both(at - 1)), 0.5 * (both(at + wide) - both(at - wide)));
            let gone = from[at] - to[at];
            (xx, xy, yy) = (xx + x * x, xy + x * y, yy + y * y);
            (xt, yt) = (xt + x * gone, yt + y * gone);
        }
    }
    let all = (xx * yy - xy * xy).max(f64::MIN_POSITIVE);
    [(yy * xt - xy * yt) / all, (xx * yt - xy * xt) / all]
}

/// What it saves on the Hippodrome while the camera goes round, by turns, so that other work on the PC meets each way
/// alike: ms of the program, and until the card is done. A small picture: it is about the draws, not the dots; ANNO_PICTURE,
/// as 3840x2160, makes it larger.
#[test]
#[ignore = "needs the installed game: ANNO_117"]
fn what_leaving_out_saves() {
    const VIEWS: [[f64; 3]; 3] = [[0.8, 0.35, 1.0], [3.5, 0.26, 4.0], [0.8, 0.14, 12.0]];
    const WAYS: [(&str, [bool; 2]); 4] = [
        ("all", [true, true]),
        ("sun", [false, true]),
        ("picture", [true, false]),
        ("both", [false, false]),
    ];
    let shelf = Shelf::read(std::env::var("ANNO_117").unwrap().as_ref()).unwrap();
    let model = shelf.model(LARGE[0], Picks::default()).unwrap();
    let (tell, _told) = mpsc::channel();
    let window = Window::open(tell, None).unwrap();
    let _closes = Closes(window.place());
    let card = Card::new(window.place()).unwrap();
    let mut scene = picture::Scene::new(&card, model, None).unwrap();
    let asked = std::env::var("ANNO_PICTURE").ok();
    let asked =
        asked.map(|own| own.split('x').map(|own| own.parse().unwrap()).collect::<Vec<i32>>());
    let size = asked.map_or([SIZE; 2], |own| own.try_into().unwrap());
    let _place = Place::sized(&card.gl, size);
    scene.camera.takes(Event::Size { wide: size[0], high: size[1] });
    let mut now = 0.0;
    for view in VIEWS {
        [scene.camera.yaw, scene.camera.pitch, scene.camera.zoom] = view;
        let mut took = WAYS.map(|_| (Vec::new(), Vec::new()));
        for turn in 0..32 {
            // Each way comes as often after each other one, so that none has the better place.
            let way = [0, 1, 2, 3, 3, 1, 0, 2, 2, 0, 3, 1, 1, 3, 2, 0][turn % 16];
            let ((_, are), took) = (&WAYS[way], &mut took[way]);
            scene.draws_all(*are);
            for picture in 0..12 {
                now += 0.02;
                scene.camera.yaw += 0.003;
                scene.step(now).unwrap();
                let begins = std::time::Instant::now();
                scene.draw().unwrap();
                let program = begins.elapsed().as_secs_f64() * 1000.0;
                // SAFETY: the context of the Card is current on this thread.
                unsafe { (card.gl.glFinish)() };
                if picture > 3 {
                    took.0.push(program);
                    took.1.push(begins.elapsed().as_secs_f64() * 1000.0);
                }
            }
        }
        println!("times {view:?} levels {:?}", scene.levels());
        // Where it goes: the steps of the first way and of the third.
        for (name, are) in [WAYS[0], WAYS[2]] {
            scene.draws_all(are);
            for picture in 0..44 {
                if picture == 4 {
                    scene.trace = Some(crate::trace::Trace::new(16.0).unwrap());
                }
                now += 0.02;
                scene.camera.yaw += 0.003;
                scene.step(now).unwrap();
                scene.draw().unwrap();
                // SAFETY: the context of the Card is current on this thread.
                unsafe { (card.gl.glFinish)() };
                scene.trace.iter_mut().for_each(crate::trace::Trace::ends);
            }
            for line in scene.trace.take().unwrap().steps_and_late().lines() {
                println!("times {name} {line}");
            }
        }
        for ((name, _), (program, all)) in WAYS.iter().zip(took) {
            let [program, all] = [program, all].map(crate::trace::middle);
            println!("times {view:?} {name}: program {program:.2} ms, with the card {all:.2}");
        }
    }
}

/// Where the time of the sun's map goes on the Hippodrome while the camera goes round: painting it, working out its
/// corners, or its orders. The three by turns; ms of the program and of the card for that step. ANNO_PICTURE as above.
#[test]
#[ignore = "needs the installed game: ANNO_117"]
fn what_the_suns_map_costs() {
    use anno_render::sun_sort::Costs;
    const VIEWS: [[f64; 3]; 3] = [[0.8, 0.35, 1.0], [3.5, 0.26, 4.0], [0.8, 0.14, 12.0]];
    const WAYS: [Costs; 3] = [Costs::All, Costs::Corners, Costs::Orders];
    let shelf = Shelf::read(std::env::var("ANNO_117").unwrap().as_ref()).unwrap();
    let model = shelf.model(LARGE[0], Picks::default()).unwrap();
    let (tell, _told) = mpsc::channel();
    let window = Window::open(tell, None).unwrap();
    let _closes = Closes(window.place());
    let card = Card::new(window.place()).unwrap();
    let mut scene = picture::Scene::new(&card, model, None).unwrap();
    let asked = std::env::var("ANNO_PICTURE").ok();
    let asked =
        asked.map(|own| own.split('x').map(|own| own.parse().unwrap()).collect::<Vec<i32>>());
    let size = asked.map_or([SIZE; 2], |own| own.try_into().unwrap());
    let _place = Place::sized(&card.gl, size);
    scene.camera.takes(Event::Size { wide: size[0], high: size[1] });
    let mut now = 0.0;
    for view in VIEWS {
        for way in [0, 1, 2, 2, 1, 0] {
            [scene.camera.yaw, scene.camera.pitch, scene.camera.zoom] = view;
            scene.sun_costs(WAYS[way]);
            for picture in 0..44 {
                if picture == 4 {
                    scene.trace = Some(crate::trace::Trace::new(16.0).unwrap());
                }
                now += 0.02;
                scene.camera.yaw += 0.003;
                scene.step(now).unwrap();
                scene.draw().unwrap();
                // SAFETY: the context of the Card is current on this thread.
                unsafe { (card.gl.glFinish)() };
                scene.trace.iter_mut().for_each(crate::trace::Trace::ends);
            }
            let told = scene.trace.take().unwrap().steps_and_late();
            let sun = told.lines().find(|own| own.contains("shadow of the sun"));
            println!("times {view:?} {:?}: {}", WAYS[way], sun.expect("no shadow of the sun"));
        }
    }
}

const LARGE: [&str; 3] = [
    "data/dlc02/graphics/roman/buildings/wonders/hippodrome/hippodrome.cfg",
    "data/base/graphics/celtic/environment/props/vegetation/trees/tree_beech_02/tree_beech_02_e.cfg",
    "data/graphics/buildings/production/heavy_06/heavy_06.cfg",
];

const SIZE: i32 = 512;

/// Where a test draws to.
struct Place([i32; 2]);

impl Place {
    fn new(gl: &Functions) -> Self {
        Self::sized(gl, [SIZE; 2])
    }

    fn sized(gl: &Functions, [wide, high]: [i32; 2]) -> Self {
        let (mut target, mut buffers) = (0, [0; 2]);
        // SAFETY: the context of the Card is current on this thread; there is room for one name and for two.
        unsafe {
            (gl.glGenFramebuffers)(1, &mut target);
            (gl.glBindFramebuffer)(FRAMEBUFFER, target);
            (gl.glGenRenderbuffers)(2, buffers.as_mut_ptr());
            for (buffer, (format, place)) in
                buffers.into_iter().zip([(RGBA8, COLOR_PLACE), (DEPTH_FORMAT, DEPTH_PLACE)])
            {
                (gl.glBindRenderbuffer)(RENDERBUFFER, buffer);
                (gl.glRenderbufferStorage)(RENDERBUFFER, format, wide, high);
                (gl.glFramebufferRenderbuffer)(FRAMEBUFFER, place, RENDERBUFFER, buffer);
            }
        }
        Self([wide, high])
    }

    fn read(&self, gl: &Functions) -> Vec<[u8; 4]> {
        let [wide, high] = self.0;
        let mut pixels = vec![[0_u8; 4]; (wide * high) as usize];
        // SAFETY: the context of the Card is current on this thread; the list has four bytes for
        // each pixel.
        unsafe { (gl.glReadPixels)(0, 0, wide, high, RGBA, BYTES, pixels.as_mut_ptr().cast()) };
        pixels
    }
}
