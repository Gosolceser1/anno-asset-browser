//! Anno Asset Browser as one program, without Python.
//!
//!     anno_asset_browser            opens the window
//!     anno_asset_browser --model <folder of the game> <name of an .rdm>
//!                                   with that mesh in it
//!     anno_asset_browser --check [picture.tga]
//!                                   draws without showing a window, and says how it went
//!     anno_asset_browser --extract <folder of the game> <into> [words]
//!                                   writes files of the game, see desk/command.rs
//!     --times                       with --check: only how long the pictures take
//!     --show <name> [second]        plays that show, or draws it at that second for --check
//!     --tour <file>                 uses the window by the steps in that file, see tour.rs
//!
//! Two threads: the first one has the window and hands on what the user does (window.rs), the
//! second one has the graphics card and draws (picture.rs). So no picture waits for Windows, and
//! the window answers while a picture takes long.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ahead;
mod airship;
mod areas;
mod artillery;
mod as_ruin;
mod before;
mod blender;
mod blender_sounds;
mod bringing;
mod burn;
mod burns;
mod camera;
mod camera_shake;
mod card;
mod card_facts;
#[cfg(test)]
mod card_test;
mod carried;
mod cast;
mod chain_carts;
mod chain_land;
mod chain_scene;
mod chain_tour;
mod chain_traffic;
mod chain_ways;
mod check;
mod choice;
mod clock;
mod cloth;
mod cloud;
mod cloudy;
mod collapsing;
mod collider;
mod colors;
mod cuts;
mod daylight;
mod debris;
mod desk;
mod dialog;
mod dice;
mod driver_log;
mod dusty;
mod dyes;
mod early_pictures;
mod explosions;
mod fades;
mod fading;
mod farm_drivers;
mod farm_rows;
mod field_workers;
mod fields;
mod figure;
mod film_sounds;
mod film_ways;
mod flung;
mod flying;
mod follows;
mod framing;
mod free_area;
mod front;
mod glide_film;
mod graphics;
mod grove;
mod grove_117;
mod grove_1800;
mod guns;
mod hand;
mod hanging;
mod hanging_sheets;
mod heard;
mod hover;
mod hunt;
mod ifo_lines;
mod in_turn;
mod installs;
mod joined;
mod journal;
mod kept;
mod laid_grid;
mod laid_ground;
mod lamplight;
mod land;
mod language;
mod limit;
mod living;
mod modded;
mod model;
mod models_117;
mod moves;
mod named;
mod naming;
mod next_scene;
mod noises;
mod nothing;
mod on_ground;
mod opened_frame;
mod opening;
mod opening_shot;
mod opening_times;
mod others;
mod own_bits;
mod owned;
mod pace;
mod painted_trees;
mod panes;
mod picture;
mod pieces;
mod places;
mod planned;
mod plays;
mod project;
mod pulling;
mod putting;
mod recorder;
mod rubble;
mod same_piece;
mod saved;
mod settles;
#[cfg(test)]
mod shaders_test;
mod sheet;
mod shelf;
mod shipped;
mod show;
mod shown;
mod signs;
mod simpler;
mod site_dust;
mod sky_ahead;
mod slice_tool;
mod slicing;
mod slow_sounds;
mod small;
mod smoke;
mod smolders;
#[cfg(test)]
mod smooth;
mod sounding;
mod speed;
mod splashes;
mod stand_in;
mod steps;
mod stills;
mod streets;
mod strips;
mod style_view;
mod sun_goes;
#[cfg(test)]
mod sun_sides_test;
mod surprise;
mod surround;
mod swaying;
mod swept;
mod swings;
mod system;
mod taskbar;
mod test_place;
mod thrown;
mod tiny;
mod titles;
mod together;
mod tour;
mod trace;
mod turns;
mod unit_scale;
mod usage;
mod views;
mod volcano;
mod ways_in;
mod window;
mod wishes;
mod woodcutters;

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::mpsc;
use std::thread;

use anno_files::scene;

use window::Window;

/// What the user did, in pixels of the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Size {
        wide: i32,
        high: i32,
    },
    Press {
        button: Button,
        x: i32,
        y: i32,
    },
    /// Record delivery before the picture thread can stall on drawing or picking.
    Release(Button, std::time::Instant),
    Move {
        x: i32,
        y: i32,
    },
    /// The mouse is not over the picture any more.
    Leaves,
    /// So many notches, away from the user are more than 0.
    Wheel {
        notches: f64,
        x: i32,
        y: i32,
    },
    Key(u32),
    Close,
}

/// What the drawing thread is to do.
pub enum Told {
    Does(Event),
    /// Show that one now, and not the one before.
    Shows(Box<model::Model>),
    /// The left button was pressed there with Shift: an object of a scene is pulled.
    Pulls([i32; 2]),
    /// Play the show with that name.
    Plays(&'static str),
    /// The show that plays is over at once.
    Skips,
    /// Fly the shot of the camera with that number.
    Films(usize),
    /// What moves for itself stands still, or goes on.
    Rests(bool),
    /// The slicing plane or the round hole.
    Slices(slice_tool::Slices),
    /// The exploded view: on or off, so far, in that direction.
    Opens(opening::Opens),
    /// That row of the parts tree is chosen.
    Row(anno_crowd::motion::alone::Place),
    /// The mouse is over that row of it; None: over none.
    Under(Option<anno_crowd::motion::alone::Place>),
    /// It goes to that second, and stands still there.
    Goes(f64),
    /// It stands still, so many pictures of 1/30 second further on, or back.
    Frames(i32),
    /// The tiles on which the user lays the modules of a building.
    Plots(desk::plot::Plots),
    /// What the user does with parts of the model.
    Part(choice::Part),
    /// That one is chosen, in the list of parts.
    Chooses(usize),
    /// That box of the .ifo is white; None: none is.
    Marks(Option<usize>),
    /// Exactly those are hidden.
    Hides(std::collections::BTreeSet<usize>),
    /// What the user wants to see: light, edges, grid, camera, wireframe.
    Sees(wishes::Sees),
    /// What the style check found of its pictures, for `wishes::Sees::Judges`.
    Judged(std::sync::Arc<anno_files::style_marks::Marks>),
    /// How the object and its names are called has changed: `naming::told`.
    Names,
    /// Save the picture as a PNG file called after that name; the desk is told where.
    Saves(String),
    /// Keep the picture, small, in that file for the start page.
    Keeps(PathBuf),
    /// The picture into the clipboard, for that window.
    Copies(isize),
    /// Count how the pictures come, for the line over them.
    Counts(bool),
    /// Watch each picture, or stop and tell what makes them slow.
    Watches(bool),
    /// Try for half a minute what holds the pictures up.
    FindsLimit,
    /// Who waits for the screen with each picture.
    Waits(pace::VSync),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Button {
    Left,
    Middle,
    Right,
}

/// The words after *name* in what the program was started with.
pub fn told(name: &str) -> impl Iterator<Item = String> {
    std::env::args().skip(1).skip_while(move |word| word != name).skip(1)
}

/// Whether that word stands behind a --still; there can be several, each with several words.
pub fn stays(what: &str) -> bool {
    let mut is_among = false;
    std::env::args().skip(1).any(|word| {
        let is_it = is_among && word == what;
        is_among = word == "--still" || is_among && !word.starts_with("--");
        is_it
    })
}

/// What is to be seen.
fn chosen(
    known: &mut Option<shelf::Shelf>,
    request: Option<&(PathBuf, String)>,
    steps: &mut opening_times::ModSteps,
) -> Result<model::Model, String> {
    match request {
        Some((folder, name)) => {
            let shelf = match known {
                Some(own) => own,
                None => {
                    *steps = steps.worker("cli");
                    let own =
                        known.insert(shelf::Shelf::read_told(folder, &|_, _| (), false, steps)?);
                    modded::tells(&own.game, steps);
                    steps.mark("handoff", || "model=true".into());
                    own
                }
            };
            // Two pictures can be compared only when the same people and props are in both.
            if std::env::args().any(|own| own == "--check") {
                cast::draws_the_same(&shelf.game);
                dice::same_in_every_run();
            }
            // --ground <tenths of a metre>
            let ground = told("--ground").next().and_then(|own| own.parse().ok()).unwrap_or(0);
            let sequence = told("--sequence").next().and_then(|own| own.parse().ok());
            // On the ground of its region.
            let on_ground = std::env::args().any(|own| own == "--land");
            let area = std::env::args().any(|own| own == "--area");
            let picks = plays::Picks { ground, sequence, on_ground, area, ..Default::default() };
            // The whole production chain with that number, instead of the object.
            if std::env::args().any(|own| own == "--chain") {
                let word = told("--chain").next().unwrap_or_default();
                let chain = word.parse().map_err(|_| format!("--chain {word:?}: no number"))?;
                return chain_scene::opened(shelf, chain, picks);
            }
            // With what was built for it.
            if std::env::args().any(|own| own == "--fields") {
                return fields::opened(shelf, name, picks);
            }
            // With the ground that it works on; a scene brings its trees by itself.
            if area && !name.ends_with(scene::SUFFIX) {
                return areas::opened(shelf, name, picks);
            }
            if !name.ends_with(scene::SUFFIX) {
                return shelf.model(name, picks);
            }
            let text = std::fs::read_to_string(name).map_err(|why| format!("{name}: {why}"))?;
            let own = scene::Kept::read(&text)?;
            let mut starts = vec![None; own.stands.len()];
            for (at, age) in own.ages {
                starts[at] = Some(-age);
            }
            let floor = (&own.streets, &own.trees, own.joins.as_ref());
            shelf.edited_scene(&own.stands, floor, &starts, &[], picks)
        }
        None => Ok(stand_in::model()),
    }
}

fn run(checks: bool) -> Result<String, String> {
    card::driver_store::begins(); // before any other thread
    let (tell, told) = mpsc::channel();
    // The desk is the window with the list beside the picture; a check has none.
    let test = if checks { None } else { test_place::Place::wanted() };
    let mut steps = opening_times::ModSteps::default();
    let request = modded::asks_early(&mut steps);
    let desk = if checks { None } else { Some(desk::Desk::open(tell.clone())?) };
    let window = Window::open(tell, desk.as_ref().map(desk::Desk::window))?;
    let place = window.place();
    let reporter = desk.as_ref().map(desk::Desk::reporter);
    if let Some(desk) = &desk {
        desk.holds(place);
        if let Some(own) = test {
            own.fits(desk.window());
        }
    }
    let picture = thread::Builder::new()
        .name("picture".into())
        .spawn(move || {
            // The window goes when this thread ends, however it ends.
            let _closes = window::Closes(place);
            let request = request?;
            let mut shelf = None;
            if checks {
                return check::check(place, || {
                    let mut own = chosen(&mut shelf, request.as_ref(), &mut steps)?;
                    style_view::told(shelf.as_ref(), &mut own)?;
                    Ok(own)
                });
            }
            let model = chosen(&mut shelf, request.as_ref(), &mut steps)?;
            drop(shelf); // the window reads its own
            let says = |what| reporter.iter().for_each(|own| own.says(String::clone(&what)));
            let measured = |own: [String; 2]| {
                reporter.iter().for_each(|desk| desk.measures(own.clone()));
            };
            let picked = |own| reporter.iter().for_each(|desk| desk.picks(Clone::clone(&own)));
            let opened = |own| reporter.iter().for_each(|desk| desk.opens(own));
            let timed = |own| reporter.iter().for_each(|desk| desk.times(Clone::clone(&own)));
            picture::run(place, &told, model, (says, measured, picked, opened, timed))
        })
        .map_err(|error| error.to_string())?;
    window.serve(|message| desk.as_ref().is_some_and(|desk| desk.takes(message)));
    picture.join().map_err(|_| "the picture thread stopped with an error".to_string())?
}

fn main() -> ExitCode {
    anno_files::style_report::begins();
    let words = || std::env::args().skip(1);
    if let Some((text, was_asked)) = usage::said(words()) {
        window::say(&text);
        return if was_asked { ExitCode::SUCCESS } else { ExitCode::from(2) };
    }
    if let Some(ran) = desk::extracts(words()).or_else(|| desk::asks(words())) {
        ran.as_ref().err().into_iter().for_each(|why| window::say(&format!("error: {why}")));
        return if ran == Ok(true) { ExitCode::SUCCESS } else { ExitCode::FAILURE };
    }
    let checks = std::env::args().any(|word| word == "--check");
    if !checks {
        journal::starts();
    }
    let ran = run(checks);
    journal::ends();
    match ran {
        Ok(told) if checks => {
            window::say(&told);
            ExitCode::SUCCESS
        }
        Ok(_) if tour::wrong() > 0 => ExitCode::FAILURE,
        Ok(_) => ExitCode::SUCCESS,
        Err(why) if checks => {
            window::say(&why);
            ExitCode::FAILURE
        }
        Err(why) => {
            journal::notes(&format!("error: {why}"));
            window::warn(&why);
            ExitCode::FAILURE
        }
    }
}
