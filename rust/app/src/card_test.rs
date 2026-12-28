//! What only the graphics card can tell, in a window that nobody sees. It is one test, because a program can make
//! the class of its window only once.
use std::sync::mpsc;

use crate::Event;
use crate::card::*;
use crate::plays::Picks;
use crate::shelf::Shelf;
use crate::window::{Closes, Window};
use crate::{picture, shaders_test, sun_sides_test};

/// Objects that ask for what only the files of a game bring: lamps with shadows, rocks, water, burnt holes, plants.
const OBJECTS: [&str; 6] = [
    "data/base/graphics/roman_celtic/buildings/production/food/bread/food_bakery.cfg",
    "data/base/graphics/roman/buildings/ornaments/small_bathhouse/small_bathhouse_01.cfg",
    "data/base/graphics/celtic/buildings/production/field/barley/field_barley.cfg",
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
    let (mut objects, mut faults) = (0, Vec::new());
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let shelf = Shelf::read(folder.as_ref()).unwrap();
        for name in OBJECTS.into_iter().filter(|own| shelf.game.has(own)) {
            let model = shelf.model(name, Picks::default()).unwrap();
            let (many, found) = picture::Scene::new(&card, model, None).unwrap().tries_all();
            println!("{name}: {many} shaders, {} faults", found.len());
            faults.extend(found.into_iter().map(|own| format!("{name}: {own}")));
            objects += 1;
        }
    }
    assert_eq!(objects, OBJECTS.len());
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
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

const SIZE: i32 = 512;

/// Where a test draws to.
struct Place;

impl Place {
    fn new(gl: &Functions) -> Self {
        let (mut target, mut buffers) = (0, [0; 2]);
        unsafe {
            (gl.glGenFramebuffers)(1, &mut target);
            (gl.glBindFramebuffer)(FRAMEBUFFER, target);
            (gl.glGenRenderbuffers)(2, buffers.as_mut_ptr());
            for (buffer, (format, place)) in
                buffers.into_iter().zip([(RGBA8, COLOR_PLACE), (DEPTH_FORMAT, DEPTH_PLACE)])
            {
                (gl.glBindRenderbuffer)(RENDERBUFFER, buffer);
                (gl.glRenderbufferStorage)(RENDERBUFFER, format, SIZE, SIZE);
                (gl.glFramebufferRenderbuffer)(FRAMEBUFFER, place, RENDERBUFFER, buffer);
            }
        }
        Self
    }

    fn read(&self, gl: &Functions) -> Vec<[u8; 4]> {
        let mut pixels = vec![[0_u8; 4]; (SIZE * SIZE) as usize];
        unsafe { (gl.glReadPixels)(0, 0, SIZE, SIZE, RGBA, BYTES, pixels.as_mut_ptr().cast()) };
        pixels
    }
}
