//! Tries the program without showing a window: what it draws, the camera, and all shows.
use std::path::Path;
use std::time::{Duration, Instant};

use anno_crowd::opening::spread::Direction;
use anno_effects::shots::ALONE;
use anno_files::scene::Stand;

use crate::card::*;
use crate::choice::Part;
use crate::driver_log::DriverLog;
use crate::model::Model;
use crate::naming;
use crate::opening::Opens;
use crate::opening_times;
use crate::picture::{GROUND, Scene};
use crate::planned::Hold;
use crate::recorder::{Look, records};
use crate::show;
use crate::slice_tool::{Slices, With};
use crate::trace::{Trace, mark, middle};
use crate::window::Place;
use crate::wishes::{Sees, Wishes};
use crate::{Button, Event};

const CHECKED: i32 = 512; // the width and height of the picture, without --dots
const MOST: i32 = 4096;
const SCREEN: [i32; 2] = [3840, 2160]; // for --times
const LONGEST: u32 = 60 * 600; // pictures: all shots together are over by then
const PICTURES: u32 = 200; // that it draws for the time
const LISTED: usize = 12; // the longest of them
const PACE: f64 = 60.0; // pictures in a second, up to the one that is saved
const MOVED: u32 = 12; // pictures that --moves goes on for
const STEPS: u32 = 12; // pictures of each show

/// The width and height of the picture: `--dots 3840` for a square one, `--dots 3840x2160` for one
/// like a window.
fn checked() -> [i32; 2] {
    let told = crate::told("--dots").next().unwrap_or_default();
    let mut sides = told.split('x').map_while(|own| own.parse::<i32>().ok());
    let wide = sides.next().unwrap_or(CHECKED);
    [wide, sides.next().unwrap_or(wide)].map(|own| own.clamp(1, MOST))
}

/// Draws beside the window and looks whether something is in the picture. *opens*: what is to be
/// seen. --steps <times>: it is opened so many times, one after the other, as in the window.
pub fn check(
    place: Place,
    mut opens: impl FnMut() -> Result<Model, String>,
) -> Result<String, String> {
    let times = crate::told("--steps").next().and_then(|own| own.parse().ok()).unwrap_or(1_u32);
    let mut said = String::new();
    for _next in 0..times.max(1) {
        // The window makes a new context for each object too.
        let model = opens()?;
        opening_times::took("rest of reading");
        let begins = Instant::now();
        let card = Card::new(place)?;
        opening_times::took("a new context of the card");
        said = one(&card, model, begins)?;
    }
    Ok(said)
}

fn one(card: &Card, model: Model, begins: Instant) -> Result<String, String> {
    let is_timed = std::env::args().any(|word| word == "--steps");
    let mut driver = DriverLog::new();
    // --ways looks at every triangle of the model as it rests: taken before the scene has it.
    let asks_ways = std::env::args().any(|word| word == "--ways");
    let walls = if asks_ways { crate::pieces::at_rest(&model) } else { Vec::new() };
    let mut scene = Scene::new(card, model, None)?;
    let [wide, high] = checked();
    scene.camera.takes(Event::Size { wide, high });
    scene.sees(wanted()?)?;
    let (gl, mut target, mut buffer, mut depth) = (&card.gl, 0, 0, 0);
    let mut pixels = vec![[0_u8; 4]; (wide * high) as usize];
    opening_times::took("rest of the scene");
    let ready = begins.elapsed().as_secs_f64() * 1000.0;
    // SAFETY: the card's context is current on this thread (`card` was made on it and is
    // borrowed here); `buffer`, `depth` and `target` are live locals the calls write one name
    // each into, and `pixels` holds `wide * high` pixels of four bytes, which is what
    // glReadPixels writes.
    let error = unsafe {
        (gl.glGenRenderbuffers)(1, &mut buffer);
        (gl.glBindRenderbuffer)(RENDERBUFFER, buffer);
        (gl.glRenderbufferStorage)(RENDERBUFFER, RGBA8, wide, high);
        (gl.glGenFramebuffers)(1, &mut target);
        (gl.glBindFramebuffer)(FRAMEBUFFER, target);
        (gl.glFramebufferRenderbuffer)(FRAMEBUFFER, COLOR_PLACE, RENDERBUFFER, buffer);
        (gl.glGenRenderbuffers)(1, &mut depth);
        (gl.glBindRenderbuffer)(RENDERBUFFER, depth);
        (gl.glRenderbufferStorage)(RENDERBUFFER, DEPTH_FORMAT, wide, high);
        (gl.glFramebufferRenderbuffer)(FRAMEBUFFER, DEPTH_PLACE, RENDERBUFFER, depth);
        if (gl.glCheckFramebufferStatus)(FRAMEBUFFER) != COMPLETE {
            return Err("no place to draw to".into());
        }
        in_hand(&mut scene)?;
        takes_away(&mut scene)?;
        let from = opened(&mut scene)?;
        if let Some(folder) = crate::told("--record").next() {
            let read = |into: &mut Vec<[u8; 4]>| {
                into.resize(pixels.len(), [0; 4]);
                let to = into.as_mut_ptr().cast();
                (gl.glReadPixels)(0, 0, wide, high, RGBA, BYTES, to);
                (gl.glGetError)()
            };
            let wait = || {
                (gl.glFinish)();
                (gl.glGetError)()
            };
            let save = |file: &str, own: &Vec<[u8; 4]>| save(file, own);
            let wide = wide as usize;
            let look = Look { read: &read, wait: &wait, save: &save, wide };
            if let Some(wanted) = crate::told("--strip").next() {
                let said = crate::strips::makes(&mut scene, &look, Path::new(&folder), &wanted)?;
                driver.as_mut().map(DriverLog::tells);
                return Ok(said);
            }
            let name = crate::told("--show").next().unwrap_or_else(|| "all".into());
            let said = records(&mut scene, &look, Path::new(&folder), &name)?;
            driver.as_mut().map(DriverLog::tells);
            return Ok(said);
        }
        opening_times::took("places to draw to");
        at_second(&mut scene, from)?;
        lives(&mut scene)?;
        parts(&mut scene)?;
        sliced(&mut scene)?;
        falling(&mut scene)?;
        // One more, only when it is timed: else a picture would no longer be that of older programs.
        if is_timed {
            scene.draw()?;
            (gl.glFinish)();
            opening_times::took("the very first picture");
        }
        scene.draw_settled()?;
        opening_times::took("pictures until it rests");
        // --moves: and some more while a show goes on, to see what moving things leave behind.
        if std::env::args().any(|word| word == "--moves") {
            scene.draws_on(MOVED, PACE)?;
        }
        (gl.glReadPixels)(0, 0, wide, high, RGBA, BYTES, pixels.as_mut_ptr().cast());
        (gl.glGetError)()
    };
    if let Some(file) = crate::told("--check").next().filter(|word| !word.starts_with("--")) {
        save(&file, &pixels)?;
        // The same moment from the --views, into a folder of the picture's name.
        let views = crate::views::wanted()?;
        if !views.1.is_empty() || crate::told("--glide").next().is_some() {
            let folder = Path::new(&file).with_extension("");
            std::fs::create_dir_all(&folder).map_err(|why| format!("{file}: {why}"))?;
            // SAFETY: the card's context is current on this thread; `into` is resized to
            // `wide * high` pixels of four bytes before its pointer is handed over, which is
            // what glReadPixels writes.
            let read = |into: &mut Vec<[u8; 4]>| unsafe {
                into.resize(pixels.len(), [0; 4]);
                let to = into.as_mut_ptr().cast();
                (gl.glReadPixels)(0, 0, wide, high, RGBA, BYTES, to);
                (gl.glGetError)()
            };
            // SAFETY: the card's context is current on this thread; the two calls take no pointer.
            let wait = || unsafe {
                (gl.glFinish)();
                (gl.glGetError)()
            };
            let save = |file: &str, own: &Vec<[u8; 4]>| save(file, own);
            let wide = wide as usize;
            let look = Look { read: &read, wait: &wait, save: &save, wide };
            let times = crate::glide_film::wanted()?;
            if !times.is_empty() {
                return crate::glide_film::films(&mut scene, &look, &folder, &times);
            }
            crate::views::draws(&mut scene, &look, &folder, &(false, views.1))?;
        }
    }
    // --steps: how long each step of the opening took.
    if is_timed {
        crate::window::say(&opening_times::told());
    }
    if std::env::args().any(|word| word == "--short") {
        let said = driver.as_mut().map_or(0, DriverLog::tells);
        return Ok(format!("one picture, error {error:#x}, {said} messages of the driver"));
    }
    // --ways: what the film camera does in every show, in numbers.
    if asks_ways {
        return crate::film_ways::told(&mut scene, walls);
    }
    // --poses: the joints that the card moves against those of the processor, at three moments.
    if std::env::args().any(|word| word == "--poses") {
        let told = [0.35, 4.2, 17.9].map(|now| {
            scene.poses_differ(now).unwrap_or_else(|| "the processor poses the joints".into())
        });
        // SAFETY: the card's context is current on this thread; glGetError takes no pointer.
        return Ok(format!("{}\nerror {:#x}", told.join("\n"), unsafe { (gl.glGetError)() }));
    }
    // --sounds: what every show lets one hear, in numbers and as pictures beside the file.
    if std::env::args().any(|word| word == "--sounds") {
        return crate::film_sounds::told(&mut scene);
    }
    let draws = Instant::now();
    for _picture in 0..PICTURES {
        scene.draw()?;
        // SAFETY: the card's context is current on this thread; glFinish takes no pointer.
        unsafe { (gl.glFinish)() }; // until the card has drawn it
    }
    let each = draws.elapsed().as_secs_f64() * 1e6 / f64::from(PICTURES);
    if std::env::args().any(|word| word == "--times") {
        return times(card, &mut scene, (ready, each));
    }
    // A show at its second was the picture that was asked for: the shots and the shows that follow
    // without one would begin in the middle of it, with its camera taken for the one at home.
    if crate::told("--show").next().is_some() {
        let said = driver.as_mut().map_or(0, DriverLog::tells);
        return Ok(format!(
            "one picture of the show and {PICTURES} for the time ({each:.0} us each), error \
             {error:#x}, {said} messages of the driver"
        ));
    }
    // All shots once, at 60 pictures a second.
    let (mut now, mut filmed, home) = (0.0, 0, scene.camera.eye());
    for shot in 0..ALONE.len() {
        scene.films(shot, now);
        while scene.step(now)? && filmed < LONGEST {
            (now, filmed) = (now + 1.0 / 60.0, filmed + 1);
        }
    }
    let strays = (scene.camera.yaw - home.yaw).abs() + (scene.camera.zoom - home.zoom).abs();
    if filmed == LONGEST || strays > 1e-9 {
        return Err(format!("the film camera did not come home: {strays}, {filmed} pictures"));
    }
    let shows = plays_all(&mut scene)?;
    driver.as_mut().map(DriverLog::tells);
    // SAFETY: the card's context is current on this thread; glGetError takes no pointer.
    let error = error | unsafe { (gl.glGetError)() };
    let behind = GROUND.map(|part| (part * 255.0).round() as u8);
    let drawn = pixels.iter().filter(|own| own[..3] != behind).count();
    let (name, version) = card.names();
    let told = format!(
        "{name}, OpenGL {version}\nthe camera played {} shots in {filmed} pictures and came home\n\
         {shows}\n\
         ready in {ready:.0} ms, {each:.0} us for a picture of {wide} x {high}\n\
         {drawn} of {} pixels drawn, error {error:#x}",
        ALONE.len(),
        pixels.len()
    );
    if error == 0 && drawn > 0 { Ok(told) } else { Err(told) }
}

/// Take it apart as the words after --open say: how far, 0 to 1, and the direction, and at which
/// second of that it is drawn.
fn opened(scene: &mut Scene) -> Result<f64, String> {
    let mut words = crate::told("--open");
    let Some(amount) = words.next().and_then(|word| word.parse().ok()) else { return Ok(0.0) };
    // OPEN: the name that the game gives the object is only read for the window.
    let called = crate::told("--called").next().unwrap_or_default();
    naming::tells(scene.names.plain(called));
    scene.opens(Opens::View(true));
    if let Some(name) = words.next().filter(|own| !own.starts_with("--")) {
        let own = Direction::ALL.iter().find(|own| own.1 == name);
        let (own, _) = own.ok_or_else(|| format!("there is no direction \"{name}\""))?;
        scene.opens(Opens::Toward(*own));
    }
    scene.opens(Opens::To(amount));
    let seconds = words.next().and_then(|word| word.parse().ok()).unwrap_or(8.0);
    for step in 1..=(seconds * PACE) as u32 {
        scene.step(f64::from(step) / PACE)?;
        scene.names(f64::from(step) / PACE);
    }
    for (key, text, [left, top]) in scene.names.said() {
        crate::window::say(&format!("name {key:?} at {left} {top}: {text}"));
    }
    Ok(seconds)
}

/// Do with parts what the words after --parts say: a place "x,y" is clicked, and the others are
/// zoom, hide, alone and all. What is chosen then is said.
fn parts(scene: &mut Scene) -> Result<(), String> {
    for word in crate::told("--parts").take_while(|word| !word.starts_with("--")) {
        if let Some((x, y)) = word.split_once(',') {
            let at = |own: &str| own.parse().map_err(|_| format!("--parts {word}: no place"));
            let (x, y, button) = (at(x)?, at(y)?, Button::Left);
            scene.takes(Event::Press { button, x, y });
            scene.takes(Event::Release(button, Instant::now()));
        } else {
            scene.does(match word.as_str() {
                "zoom" => Part::Zoom,
                "hide" => Part::Hide,
                "alone" => Part::Alone,
                "all" => Part::All,
                _ => return Err(format!("--parts {word}: there is no such thing")),
            });
        }
        if let Some(own) = scene.told.take() {
            crate::window::say(&format!(
                "{word}: {:?} {:?}, hides {}",
                own.says,
                own.row,
                own.hidden.len()
            ));
        }
    }
    Ok(())
}

/// Cut open as the words after --slice ask: where the cut comes from, as the list of the player
/// bar calls it, how much is left out, "flip" for the other side, and "archers" who light it.
fn sliced(scene: &mut Scene) -> Result<(), String> {
    let mut words = crate::told("--slice");
    let Some(name) = words.next() else { return Ok(()) };
    let with = With::all().find(|own| own.name() == name);
    let with = with.ok_or_else(|| format!("--slice {name}: there is no such thing"))?;
    scene.slices(Slices::Shown(true));
    scene.slices(Slices::With(with));
    for word in words.take_while(|word| !word.starts_with("--")) {
        if word == "archers" {
            scene.calls_archers(); // the seconds after it begin when they are there
            continue;
        }
        if let Some(seconds) = word.strip_suffix('s').and_then(|own| own.parse::<f64>().ok()) {
            // A burning hole, that long after it was lit; what burns has to be read first.
            loop {
                scene.step(0.0)?;
                if !scene.waits_for_fire() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            for step in 1..=(seconds * PACE) as u32 {
                scene.step(f64::from(step) / PACE)?;
            }
            continue;
        }
        scene.slices(match word.parse() {
            Ok(amount) => Slices::To(amount),
            Err(_) if word == "flip" => Slices::Flip,
            Err(why) => return Err(format!("--slice {word}: {why}")),
        });
    }
    Ok(())
}

/// --falls <time>: the building is being taken away, at that time of its game's shader, 0 to 1.5.
fn falling(scene: &mut Scene) -> Result<(), String> {
    let Some(word) = crate::told("--falls").next() else { return Ok(()) };
    let time = word.parse().map_err(|_| format!("--falls {word}: no time"))?;
    let folder = crate::told("--model").next().ok_or("--falls needs the --model of a game")?;
    scene.falls(&anno_files::game::Game::open(Path::new(&folder))?, time)
}

/// What the words after --sees ask for.
fn wanted() -> Result<Wishes, String> {
    let mut wishes = Wishes::default();
    for word in crate::told("--sees").take_while(|word| !word.starts_with("--")) {
        wishes.take(Sees::named(&word).ok_or(format!("--sees {word}: there is no such thing"))?);
    }
    Ok(wishes)
}

/// How long it takes in the size of a whole screen, standing still and with all that lives in it.
fn times(card: &Card, scene: &mut Scene, (ready, small): (f64, f64)) -> Result<String, String> {
    let (gl, [wide, high]) = (&card.gl, SCREEN);
    scene.camera.takes(Event::Size { wide, high });
    let (mut target, mut buffers) = (0, [0; 2]);
    // SAFETY: the card's context is current on this thread (`card` was made on it and is
    // borrowed here); `target` and each of `buffers` are live locals the calls write one name
    // into.
    unsafe {
        (gl.glGenFramebuffers)(1, &mut target);
        (gl.glBindFramebuffer)(FRAMEBUFFER, target);
        let kinds = [(RGBA8, COLOR_PLACE), (DEPTH_FORMAT, DEPTH_PLACE)];
        for (own, (format, place)) in buffers.iter_mut().zip(kinds) {
            (gl.glGenRenderbuffers)(1, own);
            (gl.glBindRenderbuffer)(RENDERBUFFER, *own);
            (gl.glRenderbufferStorage)(RENDERBUFFER, format, wide, high);
            (gl.glFramebufferRenderbuffer)(FRAMEBUFFER, place, RENDERBUFFER, *own);
        }
        if (gl.glCheckFramebufferStatus)(FRAMEBUFFER) != COMPLETE {
            return Err("no place to draw to".into());
        }
    }
    // --times <seconds>: so long; else PICTURES.
    let long = crate::told("--times").next().and_then(|own| own.parse::<f64>().ok());
    let (started, mut all) = (Instant::now(), Vec::new());
    scene.trace = Some(Trace::new(1000.0 / PACE)?);
    let goes_on = |picture: u32| match long {
        Some(seconds) => started.elapsed().as_secs_f64() < seconds,
        None => picture < PICTURES,
    };
    let mut many = 0;
    while goes_on(many) {
        let begins = Instant::now();
        let took = || begins.elapsed().as_secs_f64() * 1000.0;
        mark(&mut scene.trace, "movement, dust and collisions");
        scene.step(f64::from(many) / PACE)?;
        let moved = took();
        scene.draw()?;
        let drawn = took();
        mark(&mut scene.trace, "waits for the card");
        // SAFETY: the card's context is current on this thread; glFinish takes no pointer.
        unsafe { (gl.glFinish)() }; // until the card has drawn it
        scene.trace.iter_mut().for_each(Trace::ends);
        all.push((took(), many, moved, drawn - moved));
        many += 1;
    }
    let trace = scene.trace.take();
    let levels = scene.levels().unwrap_or_else(|| "no simpler meshes".into());
    let first = trace.as_ref().map(Trace::first_steps).unwrap_or_default();
    let steps = trace.map(|own| own.steps_and_late()).unwrap_or_default();
    // The window does not wait for the card: it works on the next picture meanwhile.
    let begins = Instant::now();
    for picture in many..many + PICTURES {
        scene.step(f64::from(picture) / PACE)?;
        scene.draw()?;
    }
    // SAFETY: the card's context is current on this thread; glFinish takes no pointer.
    unsafe { (gl.glFinish)() };
    let in_a_row = begins.elapsed().as_secs_f64() * 1000.0 / f64::from(PICTURES);
    let fifths = all.chunks(all.len().div_ceil(5).max(1));
    let fifths = fifths.map(|own| middle(own.iter().map(|own| own.0).collect()));
    let fifths: Vec<String> = fifths.map(|own| format!("{own:.1}")).collect();
    let fifths = fifths.join(", ");
    all.sort_by(|one, two| one.0.total_cmp(&two.0));
    let at = |share: f64| all[(share * (all.len() - 1) as f64) as usize].0;
    let longest = all.iter().rev().take(LISTED).map(|&(took, number, moved, drawn)| {
        let rest = took - moved - drawn;
        format!(
            "\n  number {number}: {took:.1} ms: {moved:.1} to move, {drawn:.1} to give to the card, \
             {rest:.1} waiting for it"
        )
    });
    let longest: String = longest.collect();
    let [checked_wide, checked_high] = checked();
    Ok(format!(
        "ready in {ready:.0} ms, {small:.0} us for a picture of {checked_wide} x {checked_high}\n\
         {wide} x {high} while it lives: {:.2} ms in the middle, {:.2} for the slowest of 100, \
         {:.2} at most, {in_a_row:.2} each in a row\n\
         {levels}\n\
         the middle of each fifth of the time: {fifths}\n\
         the longest of {many}:{longest}\n\
         picture 0, ms of program and card:{first}\n{steps}",
        at(0.5),
        at(0.99),
        at(1.0)
    ))
}

/// Let it live as many seconds as --live says, for what moves in the wind.
fn lives(scene: &mut Scene) -> Result<(), String> {
    let seconds = crate::told("--live").next().and_then(|word| word.parse::<f64>().ok());
    // What goes by the distance needs one step to act.
    let seconds = seconds.or_else(|| crate::told("--as-from").next().map(|_| 0.0));
    for step in 0..=(seconds.unwrap_or(-1.0) * PACE).ceil() as i64 {
        scene.step(step as f64 / PACE)?;
    }
    Ok(())
}

/// --take-away <number> [and more of them] <seconds>: these buildings of a scene are taken away, and
/// the picture is that many seconds later. With --steps: how long the longest pictures took.
fn takes_away(scene: &mut Scene) -> Result<(), String> {
    let words: Vec<_> =
        crate::told("--take-away").map_while(|own| own.parse::<f64>().ok()).collect();
    let Some((seconds, numbers)) = words.split_last() else { return Ok(()) };
    let there = scene.all_stands();
    let stands: Vec<_> =
        numbers.iter().filter_map(|&own| there.get(own as usize).cloned()).collect();
    if stands.len() < numbers.len() {
        return Err(format!("--take-away: this scene has {} buildings", there.len()));
    }
    // In the window it is there long before anybody clicks.
    scene.debris.comes(true);
    let is_timed = std::env::args().any(|word| word == "--steps");
    if is_timed {
        crate::window::say(&format!("taken away: before it {}", pictures(scene, 6)?));
    }
    let from = scene.second();
    let begins = Instant::now();
    scene.takes_away(&stands);
    let held = begins.elapsed().as_secs_f64() * 1000.0;
    let mut took = Vec::new();
    if is_timed {
        scene.trace = Some(Trace::new(1000.0 / PACE)?);
    }
    for step in 1..=(seconds * PACE).round() as i64 {
        let turn = Instant::now();
        mark(&mut scene.trace, "movement, dust and collisions");
        scene.step(from + step as f64 / PACE)?;
        let stepped = turn.elapsed().as_secs_f64() * 1000.0;
        if is_timed {
            scene.draw()?;
        }
        scene.trace.iter_mut().for_each(Trace::ends);
        took.push((turn.elapsed().as_secs_f64() * 1000.0, stepped, step));
        // Its dust is read meanwhile, as long as it would take in the window.
        std::thread::sleep(Duration::from_secs_f64(1.0 / PACE).saturating_sub(turn.elapsed()));
    }
    let end = if scene.is_setting_down() { "still going" } else { "gone" };
    crate::window::say(&format!("taken away: the click held {held:.1} ms; it is {end}"));
    if is_timed {
        took.sort_by(|a, b| b.0.total_cmp(&a.0));
        let one = |(all, stepped, number): &(f64, f64, i64)| {
            format!("{all:.1} (picture {number}, {stepped:.1} of it to move it)")
        };
        let longest: Vec<_> = took.iter().take(8).map(one).collect();
        crate::window::say(&format!("taken away: the longest, ms: {}", longest.join(", ")));
        let steps = scene.trace.take().map(|own| own.steps_and_late()).unwrap_or_default();
        crate::window::say(&steps);
    }
    Ok(())
}

/// --hand <game> <cfg> <x> <z> <degrees> [state]: one holds that building over the scene. *state*:
/// nothing or free, a number of Anno 1800 (`planned::Hold`), or plan.
/// With --steps: how long each step of it took.
fn in_hand(scene: &mut Scene) -> Result<(), String> {
    let words: Vec<_> = crate::told("--hand").take_while(|own| !own.starts_with("--")).collect();
    let [game, name, x, z, turn, state @ ..] = &words[..] else {
        return if words.is_empty() { Ok(()) } else { Err("--hand: five words at least".into()) };
    };
    let number =
        |own: &String| own.parse::<f64>().map_err(|_| format!("--hand {own:?}: no number"));
    let hold = match state.first().map(String::as_str) {
        None | Some("free") => Hold::Free,
        Some("plan") => Hold::Plan,
        Some(own) => Hold::State(own.parse().map_err(|_| format!("--hand {own:?}: no state"))?),
    };
    let shelf = crate::shelf::Shelf::read(Path::new(game))?;
    let model = shelf.model(name, crate::plays::Picks::default())?;
    let is_timed = std::env::args().any(|word| word == "--steps");
    if is_timed {
        opening_times::goes_on(&model.times);
        opening_times::took("rest of reading");
    }
    if is_timed {
        crate::window::say(&format!("in the hand: before it {}", pictures(scene, 6)?));
    }
    let begins = Instant::now();
    scene.takes_in_hand(Some(model))?;
    let took = begins.elapsed().as_secs_f64() * 1000.0;
    if is_timed {
        // As while pictures are drawn: a turn for each, and how long the picture waits for it.
        let mut turns = Vec::new();
        loop {
            let turn = Instant::now();
            let is_more = scene.hand_comes(false);
            turns.push(turn.elapsed().as_secs_f64() * 1000.0);
            if !is_more {
                break;
            }
            std::thread::sleep(Duration::from_millis(4)); // the rest of the picture
        }
        turns.sort_by(|a, b| b.total_cmp(a));
        let longest: Vec<_> = turns.iter().take(8).map(|own| format!("{own:.1}")).collect();
        let (longest, all) = (longest.join(", "), turns.len());
        crate::window::say(&format!("in the hand: {}", opening_times::told()));
        crate::window::say(&format!("in {all} turns, the longest {longest} ms"));
        let held = crate::turns::longest(8).join("; ");
        crate::window::say(&format!("in the hand: held by {held}"));
    }
    crate::window::say(&format!("the building in hand held the picture for {took:.1} ms"));
    let own = Stand { cfg: name.clone(), x: number(x)?, z: number(z)?, turn: number(turn)?, farm: 0 };
    scene.moves_hand(&own, hold);
    if is_timed {
        crate::window::say(&format!("in the hand: its pictures {}", pictures(scene, 6)?));
    }
    scene.waits_for_hand()?;
    sets_down(scene, name)
}

/// How long each of the next *many* pictures holds the thread that draws, in milliseconds.
fn pictures(scene: &mut Scene, many: u32) -> Result<String, String> {
    let from = scene.second();
    let mut one = |number| {
        let begins = Instant::now();
        scene.step(from + f64::from(number) / PACE)?;
        scene.draw()?;
        Ok(format!("{:.1}", begins.elapsed().as_secs_f64() * 1000.0))
    };
    let all: Result<Vec<_>, String> = (1..=many).map(&mut one).collect();
    Ok(format!("{} ms", all?.join(", ")))
}

/// --set-down <x> <z> <degrees> [and more of them] <seconds>: what one holds is set down there,
/// and the picture is that many seconds later.
fn sets_down(scene: &mut Scene, name: &str) -> Result<(), String> {
    let words: Vec<_> =
        crate::told("--set-down").map_while(|own| own.parse::<f64>().ok()).collect();
    let Some((seconds, places)) = words.split_last() else { return Ok(()) };
    for own in places.as_chunks::<3>().0 {
        let own = Stand { cfg: name.into(), x: own[0], z: own[1], turn: own[2], farm: 0 };
        scene.sets_down(&own);
    }
    let from = scene.second();
    for step in 0..=(seconds * PACE).round() as i64 {
        scene.step(from + step as f64 / PACE)?;
    }
    Ok(())
}

/// The show and the second that were asked for.
fn at_second(scene: &mut Scene, from: f64) -> Result<(), String> {
    let mut words = crate::told("--show");
    let Some(name) = words.next() else {
        // --second <seconds>: so long what moves for itself has moved.
        let Some(second) = crate::told("--second").next().and_then(|own| own.parse::<f64>().ok())
        else {
            return Ok(());
        };
        return scene.step(from).and_then(|_| scene.step(from + second)).map(|_| ());
    };
    let second = words.next().and_then(|word| word.parse().ok()).unwrap_or(0.0);
    // A shot of the camera itself: it has to fly there.
    if let Some(number) = ALONE.iter().position(|own| own.0 == name) {
        let flies = scene.films(number, from);
        for step in 0..=(second * PACE).ceil() as i64 {
            scene.step(from + step as f64 / PACE)?;
        }
        return if flies { Ok(()) } else { Err(format!("\"{name}\" cannot be flown here")) };
    }
    if !scene.plays(&name, from) {
        return Err(format!("there is no show \"{name}\""));
    }
    scene.collides();
    scene.waits_for_plan();
    scene.debris.comes(true);
    // --as-window: the show waits for the film camera, as in the window; else it begins at once.
    let as_window = std::env::args().any(|own| own == "--as-window");
    // An open model closes first.
    if let Some(show) = scene.show.as_mut().filter(|_| from == 0.0 && !as_window) {
        show.begin(0.0);
    }
    let steps = (second * PACE).ceil().max(1.0);
    for step in 1..=steps as u32 {
        scene.step(from + second * f64::from(step) / steps)?;
        if as_window {
            scene.waits_for_way();
        }
    }
    Ok(())
}

/// Play every show, a few pictures of each, to its end.
fn plays_all(scene: &mut Scene) -> Result<String, String> {
    let (mut films, mut deep) = (0.0, String::new());
    let (mut plans, mut steps, mut pictures, mut clouds, mut stones) = (0.0, 0.0, 0, 0, 0);
    for name in show::names_of(scene.which()) {
        let begins = Instant::now();
        if !scene.plays(name, 0.0) {
            return Err(format!("the show {name} cannot be played"));
        }
        plans += begins.elapsed().as_secs_f64() * 1000.0;
        let begins = Instant::now();
        let overlaps = scene.collides();
        films += begins.elapsed().as_secs_f64() * 1000.0;
        if let Some(own) = overlaps {
            let [ever, last, mean, under] =
                [own.ever, own.last, own.mean, own.under].map(|share| share * 100.0);
            deep += &format!(
                "\n  {name}: {ever:.2} at the deepest, {last:.2} in the end, there {mean:.2} \
                 in the mean, {under:.2} in the ground"
            );
        }
        let seconds = scene.show.as_mut().map_or(0.0, |show| {
            show.begin(0.0);
            show.seconds()
        });
        for step in 0..=STEPS {
            let begins = Instant::now();
            scene.step((seconds + 1e-6) * f64::from(step) / f64::from(STEPS))?;
            steps += begins.elapsed().as_secs_f64() * 1e6;
            scene.draw()?;
            clouds = clouds.max(scene.clouds.len());
            stones = stones.max(scene.stones.len());
            pictures += 1;
        }
        if scene.show.is_some() {
            return Err(format!("the show {name} does not end"));
        }
    }
    let many = show::names_of(scene.which()).count();
    Ok(format!(
        "{many} shows of {} pieces: {:.1} ms to plan one, {:.1} ms for its collisions, {:.0} us to move it for a picture, \
         at most {clouds} clouds of dust and {stones} times stones\n\
         how deep pieces are in each other, in hundredths of the size of the building:{deep}",
        scene.pieces.blocks.len(),
        plans / many as f64,
        films / many as f64,
        steps / f64::from(pictures)
    ))
}

/// Writes the picture as a TGA file, whose rows go up as those of OpenGL do.
fn save(file: &str, pixels: &[[u8; 4]]) -> Result<(), String> {
    let mut bytes = vec![0_u8; 18];
    let sides = checked().map(|own| (own as u16).to_le_bytes());
    bytes[2] = 2; // colours one after the other
    bytes[12..16].copy_from_slice(&sides.concat());
    bytes[16..18].copy_from_slice(&[32, 8]);
    bytes.extend(pixels.iter().flat_map(|&[red, green, blue, _]| [blue, green, red, 255]));
    std::fs::write(file, bytes).map_err(|error| format!("{file}: {error}"))
}
