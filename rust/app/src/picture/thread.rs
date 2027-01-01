//! The thread that draws: its loop, the orders of the window, and one model after the other. When
//! nothing changes it sleeps; while something moves it draws one picture for each refresh of the
//! screen.

use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use anno_effects::film_camera::Eye;
use anno_files::scene::Stand;
use anno_render::gl::{COLOR_BUFFER_BIT, FRAMEBUFFER, Gl};

use crate::card::CARD;
use crate::choice::{Held, Picked};
use crate::clock;
use crate::desk::in_hand::Plot;
use crate::desk::tree::Listed;
use crate::driver_log::DriverLog;
use crate::ifo_lines::{self};
use crate::limit::{Next, Without};
use crate::living;
use crate::model::Model;
use crate::naming::clicked::Piece;
use crate::next_scene::{self, About, Coming, Ready, Wanted, instead};
use crate::opening::{Kept, Opened};
use crate::opening_times;
use crate::pace::{Late, Paced, VSync};
use crate::saved::{self, Firsts};
use crate::slice_tool::SliceTool;
use crate::speed::{self, Speed};
use crate::surprise::Surprises;
use crate::trace::{self, Trace, mark};
use crate::window::{EMPTY, Place, size_of_inside};
use crate::wishes::Wishes;
use crate::{Button, Event, Told};

use super::opened::Same;
use super::set_down::InTheAir;
use super::{SETTLES, Scene};

/// What is said then of the whole object. The games leave it out there too.
pub const TOO_FAR: &str = "is too small or too far away to be seen from here";

/// OURS: so long a scene is held back at most because the user has built more since; the one with
/// that comes a second later as a rule.
const AT_MOST: Duration = Duration::from_secs(10);

/// How the user saw an object when it was built anew.
struct Before {
    eye: Eye,
    radius: f64,
    field: f64,
    /// None: another animation, which begins anew.
    lived: Option<f64>,
    /// What moves for itself stood still.
    rests: bool,
    held: Held,
    marks: Same,
    dust: InTheAir,
}

/// The window with nothing in it, in that *color* of Windows.
fn draws_nothing(gl: &Gl, size: [i32; 2], color: u32) {
    let [red, green, blue, _] = color.to_le_bytes().map(|own| f32::from(own) / 255.0);
    // SAFETY: the card is that of this thread, and the calls take numbers only.
    unsafe {
        (gl.glBindFramebuffer)(FRAMEBUFFER, 0);
        (gl.glViewport)(0, 0, size[0], size[1]);
        (gl.glColorMaski)(0, 1, 1, 1, 1);
        (gl.glClearColor)(red, green, blue, 1.0);
        (gl.glClear)(COLOR_BUFFER_BIT);
    }
}

/// How the pictures come.
#[derive(Clone, Debug)]
pub enum Timed {
    /// The card is about that piece now; None: about the whole object.
    About(Option<Box<Piece>>),
    /// What the parts tree shows now; None: no model is open.
    Tree(Option<Box<Listed>>),
    /// The line over them, "": it goes.
    Line(String),
    /// How far it is with looking for what holds them up.
    Looks(String),
    /// What holds them up.
    Found(String),
    /// What made them slow: in one line, and the whole report.
    Watched(String, String),
    /// Whether the whole object is left out from here.
    Gone(bool),
    /// That object of the scene was pulled so far, in x and z.
    Pulled(usize, [f64; 2]),
    /// What is laid around the building, and what is said of the piece at the mouse.
    Plot(Box<crate::desk::in_hand::Shown>),
}

/// Draws until the window is to be closed, one model after the other.
pub fn run(
    place: Place,
    told: &Receiver<Told>,
    model: Model,
    (says, measured, picked, opened, timed): (
        impl Fn(String),
        impl Fn([String; 2]),
        impl Fn(Picked),
        impl Fn(Opened),
        impl Fn(Timed),
    ),
) -> Result<String, String> {
    let mut next = Wanted::Model(Box::new(model));
    let mut later = Vec::new();
    let mut wanted = crate::told("--show").next();
    let mut is_first = true;
    let mut lasting = Lasting {
        waits: VSync::default(),
        wishes: Wishes::default(),
        seen: None,
        kept: Kept::NOTHING,
        speed: None,
        slice: SliceTool::default(),
        surprises: Surprises::default(),
        plot: None,
    };
    loop {
        let is_own = next.is_own();
        match shows(
            place,
            (told, &mut later),
            next,
            wanted.take(),
            &mut lasting,
            std::mem::take(&mut is_first),
            (&says, &measured, &picked, &opened, &timed),
        ) {
            Ok(Some(own)) => next = own,
            Ok(None) => {
                crate::ahead::ends();
                return Ok(String::new());
            }
            // One that cannot be drawn is no reason to go; when not even the stand-in can, it is.
            Err(why) if !is_own => next = instead(why, &says),
            Err(why) => return Err(why),
        }
    }
}

/// What goes on from one object to the next, though each is drawn with a context of its own.
struct Lasting {
    waits: VSync,
    wishes: Wishes,
    seen: Option<Before>,
    kept: Kept,
    speed: Option<Speed>,
    slice: SliceTool,
    surprises: Surprises,
    plot: Option<Plot>,
}

/// Draws that *model* until another one is to be seen, which it gives back; None: the window is
/// to be closed. Each has a context of the card for itself, so that nothing of the one before stays on it. *later*: the
/// orders that came for this one while it was made. *is_first*: nothing was shown before it.
fn shows(
    place: Place,
    (told, later): (&Receiver<Told>, &mut Vec<Told>),
    next: Wanted,
    show: Option<String>,
    lasting: &mut Lasting,
    is_first: bool,
    (says, measured, picked, opened, timed): (
        &impl Fn(String),
        &impl Fn([String; 2]),
        &impl Fn(Picked),
        &impl Fn(Opened),
        &impl Fn(Timed),
    ),
) -> Result<Option<Wanted>, String> {
    let Lasting { waits, wishes, seen, kept, speed, slice, surprises, plot } = lasting;
    let clicked = seen.as_ref().and_then(|own| own.marks.clicked.as_ref());
    let Ready { card, mut scene, about } = next.ready(place, clicked)?;
    let About { is_own, is_same, is_wider, playing, loops, seen: as_in_game, .. } = about;
    let is_heard = std::env::args().any(|word| word == "--driver");
    let mut driver = is_heard.then(DriverLog::new).flatten();
    CARD.get_or_init(|| {
        let (name, version) = card.names();
        crate::journal::notes(&format!("drawn by {name}, OpenGL {version}"));
        format!("{name}, OpenGL {version}")
    });
    // Not when it is only drawn anew, and not when the user builds a scene of several.
    let is_new = !(is_own || is_same || is_wider);
    measured(scene.pieces.measures());
    crate::ahead::draws_in(place, &card);
    let (mut turned, mut day) = (None::<f64>, clock::Running::default());
    let mut paced = Paced::new(place);
    paced.takes(*waits);
    scene.sees(*wishes)?;
    let (wide, high) = size_of_inside(place);
    scene.camera.takes(Event::Size { wide, high });
    // The user stays where they are when the same object plays something else.
    if as_in_game.is_some_and(|own| !scene.opens_as(own)) {
        crate::journal::notes("the camera of the game: NOT USED, it looks past the model");
    }
    let before = seen.take();
    if let Some(before) = &before {
        scene.goes_on(before, is_wider);
    }
    let (marks, dust) = before.map(|own| (own.marks, own.dust)).unzip();
    scene.holds_again(*kept, marks.unwrap_or_default());
    scene.slice = *slice;
    scene.laying = plot.take();
    scene.laying.iter_mut().for_each(Plot::stands_anew);
    dust.into_iter().for_each(|own| scene.takes_dust(own));
    scene.lays_tiles(); // else the first picture has no grid
    opened(scene.opening.now);
    let begins = Instant::now();
    if show.is_none() && is_new && wishes.surprises {
        let name = surprises.next(|name| scene.asks_for(name, 0.0));
        name.into_iter().for_each(|own| says(format!("Show: {own}")));
    }
    if let Some(name) = show.filter(|name| !scene.plays(name, 0.0)) {
        return Err(format!("there is no show \"{name}\""));
    }
    let mut open = scene.opening.now;
    let mut settling = SETTLES;
    let mut gone = None;
    opening_times::took("rest of the scene");
    let mut late = Late::new();
    let mut firsts = is_new.then(Firsts::begins).flatten();
    let mut coming: Option<Coming> = None;
    // Whether what comes is this same object: it goes on with what is laid here.
    let mut comes_same = true;
    // The games draw nothing of a model before it is whole. The house of the start says that one
    // cannot be drawn, and only until the next is asked for.
    let is_empty = |coming: &Option<Coming>| is_own && (is_first || coming.is_some());
    let (mut coming_stands, mut coming_since) = (Arc::<Vec<Stand>>::default(), begins);
    loop {
        let works = Instant::now();
        late.did(0);
        if scene.model.without == Some(Without::Slower) {
            Without::works();
        }
        mark(&mut scene.trace, "movement, dust and collisions");
        let now = begins.elapsed().as_secs_f64();
        // A pause holds the day; a show keeps the light in which it began.
        let stands = scene.rests || scene.holds_sun();
        if let Some(time) = day.goes((scene.which, wishes), now, stands) {
            wishes.time = time; // the next object goes on from there
            scene.sees(*wishes)?;
        }
        let mut changed = scene.step(now)? | scene.names(now) | scene.lives();
        changed |= wishes.runs && wishes.time().is_some() && !stands;
        if let Some(turns) = crate::pace::turns() {
            let last = turned.replace(now).unwrap_or(now);
            scene.camera.yaw += turns * (now - last);
            changed = true;
        }
        late.did(1);
        opening_times::took(opening_times::FIRST[0]);
        if is_empty(&coming) {
            let size = scene.camera.size.map(|own| own as i32);
            draws_nothing(scene.model.gl(), size, EMPTY.load(Relaxed));
        } else {
            scene.draw_in_window()?;
        }
        if let Some(own) = &mut firsts {
            own.drawn(&card, scene.camera.size.map(|own| own as i32), now);
        }
        if let Some(own) = &mut driver {
            own.tells();
        }
        changed |= scene.model.glides();
        let mut wanted = changed;
        changed |= settling > 0 && scene.joins();
        let worked = works.elapsed().as_secs_f64();
        speed::counts(worked);
        mark(&mut scene.trace, trace::SCREEN);
        late.did(2);
        opening_times::took(opening_times::FIRST[1]);
        paced.shows(&card);
        opening_times::took(opening_times::FIRST[2]);
        let lines = [late.ends(), opening_times::opened()];
        lines.iter().flatten().for_each(|own| crate::journal::notes(own));
        scene.trace.iter_mut().for_each(Trace::ends);
        if let (Some(finder), Some(trace)) = (&mut scene.finder, &mut scene.trace) {
            changed = true; // it needs one picture after the other
            let next = finder.picture(trace)?;
            match next {
                Next::Goes => {}
                Next::Leaves(own, says) => {
                    paced.takes(VSync::Off);
                    scene.model.goes_without(own);
                    timed(Timed::Looks(says));
                }
                Next::Ended(report) => {
                    paced.takes(*waits);
                    (scene.finder, scene.trace) = (None, None);
                    scene.model.goes_without(None);
                    timed(Timed::Found(report));
                }
            }
        }
        if let Some(line) = speed.as_mut().and_then(|own| own.picture(worked)) {
            timed(Timed::Line(line));
        }
        // Take all that has come meanwhile, so that one picture shows the last of it; when
        // nothing moves, sleep until something is another one.
        loop {
            // What was set down comes to rest first, in the scene in which it was.
            let is_early = scene.is_setting_down()
                || coming_since.elapsed() < AT_MOST && scene.is_ahead_of(&coming_stands);
            let there = coming.as_mut().filter(|_| !(comes_same && is_early));
            let there = there.and_then(|own| own.is_there(|| card.free()));
            if let Some(next) = there {
                let next = next.unwrap_or_else(|why| instead(why, says));
                let is_same = next.is_same();
                // Another animation begins anew; people go on in another state.
                let lived = (next.playing() == playing).then_some(scene.lived);
                // The user's own view, not where a film just has the camera.
                let mut eye = scene.camera.eye();
                scene.film.leave(&mut eye);
                *seen = is_same.then(|| Before {
                    eye,
                    radius: scene.camera.radius,
                    field: scene.camera.field,
                    lived,
                    rests: scene.rests,
                    held: scene.choice.held(),
                    marks: scene.marks_same(),
                    dust: scene.leaves_dust(),
                });
                *kept = scene.opening.keeps(is_same);
                *slice = if is_same { scene.slice } else { SliceTool::default() };
                *plot = scene.laying.take().filter(|_| is_same);
                if matches!(next, Wanted::Made(_)) {
                    Ready { card, scene, about }.goes();
                }
                return Ok(Some(next));
            }
            let kept_back = if coming.is_none() { std::mem::take(later) } else { Vec::new() };
            let first = if changed || !kept_back.is_empty() {
                told.try_recv().ok()
            } else {
                let sleeps = scene.hover.waits();
                let looks = coming.is_some().then_some(next_scene::LOOKS);
                let sleeps =
                    sleeps.map_or(looks, |own| Some(looks.map_or(own, |looks| looks.min(own))));
                let first = match sleeps {
                    None => told.recv().map_err(|_| RecvTimeoutError::Disconnected),
                    Some(own) => told.recv_timeout(own),
                };
                late.wakes();
                match first {
                    Ok(first) => Some(first),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return Ok(None),
                }
            };
            for order in kept_back.into_iter().chain(first).chain(told.try_iter()) {
                let now = begins.elapsed().as_secs_f64();
                let is_new = match order {
                    Told::Does(Event::Close) => return Ok(None),
                    Told::Shows(next) => {
                        // Orders for one that is not shown any more.
                        comes_same = next.plays.is_same && (comes_same || coming.is_none());
                        (coming_stands, coming_since) =
                            (Arc::clone(&next.plays.stands), Instant::now());
                        later.retain(|own| {
                            let is_plot = matches!(own, Told::Plots(_));
                            next_scene::is_for_any(own) || is_plot && next.plays.is_same
                        });
                        if let Some(own) = &mut coming {
                            own.asks(next);
                        } else {
                            let clicked = scene.marks_same().clicked.filter(|_| next.plays.is_same);
                            let free = card.free();
                            coming = Some(Coming::new(place, next, clicked, free));
                        }
                        if is_own && firsts.is_none() {
                            firsts = Firsts::begins(); // what is seen until it comes
                        }
                        is_own // the house goes
                    }
                    own if coming.is_some() && !next_scene::is_for_the_one_before(&own) => {
                        later.push(own);
                        false
                    }
                    // The tiles are those of the other object that comes: this one would take
                    // them along when it goes.
                    own @ Told::Plots(_) if coming.is_some() && !comes_same => {
                        later.push(own);
                        false
                    }
                    Told::Pulls([x, y]) => {
                        let press = Event::Press { button: Button::Left, x, y };
                        scene.pulls([x, y]) || scene.takes(press)
                    }
                    Told::Does(event) => {
                        let (is_pulled, ended) = scene.pulled(event);
                        if let Some((stand, way)) = ended {
                            timed(Timed::Pulled(stand, way));
                        }
                        let hovers = scene.hovers(event);
                        (is_pulled || scene.takes(event)) | hovers
                    }
                    Told::Plays(name) => scene.asks_for(name, now),
                    Told::Skips => scene.skips(),
                    Told::Slices(own) => {
                        scene.slices(own);
                        true
                    }
                    Told::Plots(own) => {
                        scene.plots(own);
                        true
                    }
                    Told::Part(own) => {
                        scene.does(own);
                        true
                    }
                    Told::Chooses(own) => {
                        scene.choice.chosen = Some(own);
                        scene.told = Some(scene.choice.told(None));
                        true
                    }
                    Told::Marks(own) => {
                        scene.markers = ifo_lines::lines(&scene.ifo, scene.side, own);
                        true
                    }
                    Told::Hides(own) => {
                        scene.choice.hides(own);
                        scene.model.hides(&scene.choice.hidden);
                        scene.told = Some(scene.choice.told(None));
                        true
                    }
                    Told::Films(number) => scene.films(number, now),
                    Told::Opens(own) => {
                        scene.opens(own).into_iter().for_each(&says);
                        true
                    }
                    Told::Under(own) => scene.under(own),
                    Told::Row(own) => {
                        scene.chooses(own).into_iter().for_each(&says);
                        true
                    }
                    Told::Rests(own) => {
                        scene.rests = own;
                        false
                    }
                    Told::Frames(many) => {
                        scene.rests = true;
                        let second = scene.lived + f64::from(many) / clock::FRAMES;
                        // Back from its start one comes to its end.
                        let is_before = many < 0 && second < living::FIRST;
                        let end = loops.filter(|own| is_before && own.length > 0.0);
                        let second = end.map_or(second, |own| own.length + second.min(0.0));
                        scene.lived = second.max(living::FIRST);
                        true
                    }
                    Told::Goes(second) => {
                        (scene.rests, scene.lived) = (true, second.max(living::FIRST));
                        true
                    }
                    Told::Judged(own) => {
                        scene.is_judged(own);
                        true
                    }
                    Told::Names => true,
                    Told::Sees(own) => {
                        let before = scene.model.at_home();
                        wishes.take(own);
                        scene.sees(*wishes)?;
                        let now = scene.model.at_home().filter(|own| Some(own) != before.as_ref());
                        now.into_iter().for_each(says);
                        true
                    }
                    Told::Saves(name) => {
                        // Drawn anew: what is shown already may be gone from the card.
                        scene.draw_in_window()?;
                        says(saved::save(&card, scene.camera.size.map(|own| own as i32), &name));
                        false
                    }
                    Told::Keeps(_) if is_own => false, // no house on the tile of an object
                    Told::Keeps(to) => {
                        scene.draw_in_window()?;
                        saved::keep(&card, scene.camera.size.map(|own| own as i32), to);
                        false
                    }
                    Told::Copies(owner) => {
                        scene.draw_in_window()?;
                        let size = scene.camera.size.map(|own| own as i32);
                        says(saved::copy(&card, size, owner));
                        false
                    }
                    Told::Counts(is_on) => {
                        *speed = is_on.then(Speed::new);
                        let line = if is_on { speed::NOTHING_YET } else { "" };
                        timed(Timed::Line(line.into()));
                        false
                    }
                    // Not both at one time: they would measure each other.
                    Told::Watches(_) | Told::FindsLimit if scene.finder.is_some() => false,
                    Told::FindsLimit if scene.trace.is_some() => false,
                    Told::FindsLimit => {
                        let goal = trace::refresh(place.pointer()).unwrap_or(1000.0 / 60.0);
                        scene.finds_limit(goal)?;
                        timed(Timed::Looks("Looking for the bottleneck: watching".into()));
                        true
                    }
                    Told::Watches(true) => {
                        let goal = trace::refresh(place.pointer()).unwrap_or(1000.0 / 60.0);
                        scene.trace = Some(Trace::new(goal)?);
                        false
                    }
                    Told::Watches(false) => {
                        if let Some(own) = scene.trace.take() {
                            let (line, report) = own.told();
                            timed(Timed::Watched(line, report));
                        }
                        false
                    }
                    Told::Waits(own) => {
                        *waits = own;
                        paced.takes(own);
                        false
                    }
                };
                wanted |= is_new;
            }
            wanted |= scene.looks_under();
            changed |= wanted;
            if scene.told.as_ref().is_some_and(|own| own.chosen.is_some()) {
                scene.markers = ifo_lines::lines(&scene.ifo, scene.side, None); // one at a time
            }
            scene.told.take().into_iter().for_each(picked);
            scene.lays_tiles();
            let laid = scene.laying.as_mut().and_then(Plot::news);
            laid.into_iter().for_each(|own| timed(Timed::Plot(own.into())));
            scene.piece.take().into_iter().for_each(|own| timed(Timed::About(own)));
            let is_gone = scene.model.is_gone();
            if gone.replace(is_gone) != Some(is_gone) {
                timed(Timed::Gone(is_gone));
            }
            scene.tree.take().into_iter().for_each(|own| timed(Timed::Tree(own)));
            scene.says.take().into_iter().for_each(|own| says(own.into()));
            scene.hint.take().into_iter().for_each(says);
            if scene.opening.now != open {
                open = scene.opening.now;
                opened(open);
            }
            if changed {
                settling =
                    if wanted || scene.prepares() { SETTLES } else { settling.saturating_sub(1) };
                break;
            }
        }
    }
}

impl Scene {
    /// Go on as the one before it was *seen*. *is_wider*: but with all of it in the picture.
    fn goes_on(&mut self, seen: &Before, is_wider: bool) {
        self.lived = seen.lived.unwrap_or(self.lived);
        self.rests = seen.rests;
        // One seen as in the game is never fitted to the picture.
        if is_wider && self.seen.is_none() {
            (self.camera.yaw, self.camera.pitch) = (seen.eye.yaw, seen.eye.pitch);
            self.whole = self.choice.whole(&self.camera);
            self.frames();
        } else {
            self.camera.follows(&seen.eye);
            self.camera.radius = seen.radius;
            self.camera.field = seen.field;
            if !seen.eye.framed {
                self.camera.moves();
            }
        }
        if self.choice.takes_back(&seen.held) {
            self.model.hides(&self.choice.hidden);
            self.told = Some(self.choice.told(None));
        }
    }
}
