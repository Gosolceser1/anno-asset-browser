//! The shaders of a game are built behind the start page, before the first object is opened. A driver that has none of
//! them in its store (a new version of this program or of the driver) needs 5 to 9 seconds for them, and the first
//! object waited so long. The driver keeps in its store what it built once, for every later object and the next start.
//! It ends when an object is opened, another game is chosen or the program is closed: every thread halts while the driver ends a program. A file tells for which driver
//! and which build of this program it came to its end, and then it is left out.
//! The texts go by the game, not by the object. OURS: the games bring their shaders built.
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant, UNIX_EPOCH};

use anno_files::game::Which;

use crate::Event;
use crate::card::*;
use crate::lamplight;
use crate::opening_times;
use crate::picture::Scene;
use crate::shelf::Shelf;
use crate::window::Place;

const SIDE: i32 = 256; // dots of the picture that nobody sees
const LOOKS: Duration = Duration::from_millis(5); // from one question to the driver to the next
const ROOM: usize = 8 << 20; // bytes of the stack: a scene is made in one piece

/// The window that pictures are drawn in with the driver that draws there, and the game that waits for there being one.
static WINDOW: Mutex<(Option<Drawn>, Option<Waits>)> = Mutex::new((None, None));
/// Where pictures are drawn, and the driver.
type Drawn = (Place, String);
/// The game, the folder of the file that tells what is done, and how many objects were opened when the game was read.
type Waits = (Arc<Shelf>, Option<PathBuf>, u32);
/// The game that is chosen; None: the program is closed.
static CHOSEN: Mutex<Option<Which>> = Mutex::new(None);
/// The games whose shaders are built.
static DONE: Mutex<Vec<Which>> = Mutex::new(Vec::new());

/// That window draws from now on, with that *card*.
pub fn draws_in(place: Place, card: &Card) {
    let waits = {
        let mut own = WINDOW.lock().unwrap_or_else(PoisonError::into_inner);
        own.0.get_or_insert_with(|| (place, card.names().1));
        own.1.take()
    };
    waits.into_iter().for_each(|(shelf, folder, opened)| begins(&shelf, folder, opened));
}

/// The program is closed: it must not end while the driver works for it.
pub fn ends() {
    *CHOSEN.lock().unwrap_or_else(PoisonError::into_inner) = None;
    drop(DONE.lock());
}

fn is_chosen(own: Which) -> bool {
    *CHOSEN.lock().unwrap_or_else(PoisonError::into_inner) == Some(own)
}

/// Begin with those of the game of that *shelf*, which is chosen now, once in a run of the program. Nobody waits for
/// them. *folder*: of what is kept between two starts. *opened*: how many objects were opened before one of this game
/// could be: with the first one after it nothing is built any more, also when it came before this.
pub fn begins(shelf: &Arc<Shelf>, folder: Option<PathBuf>, opened: u32) {
    *CHOSEN.lock().unwrap_or_else(PoisonError::into_inner) = Some(shelf.which());
    let shelf = shelf.clone();
    let (place, driver) = {
        let mut own = WINDOW.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(drawn) = own.0.clone() else {
            // The list of the first game can be there before the first picture.
            own.1 = Some((shelf, folder, opened));
            return;
        };
        drawn
    };
    let own = shelf.clone();
    let readies = move || {
        own.readies_grounds(|| opening_times::many() == opened && is_chosen(own.which()));
    };
    // Without it the first object of a region waits for its ground.
    let _ = thread::Builder::new().name("grounds ahead".into()).spawn(readies);
    let works = move || {
        // Held until the end: one game after the other.
        let mut done = DONE.lock().unwrap_or_else(PoisonError::into_inner);
        if done.contains(&shelf.which())
            || !is_chosen(shelf.which())
            || opening_times::many() != opened
        {
            return;
        }
        let file = folder.map(|own| own.join(format!("shaders-{:?}.list", shelf.which())));
        let (Some(file), Some(builds)) = (file, builds(&driver)) else { return };
        let is_kept = !crate::card::driver_store::was_empty();
        if is_kept && fs::read_to_string(&file).is_ok_and(|own| own == builds) {
            done.push(shelf.which());
            return;
        }
        let begins = Instant::now();
        let said = all(&shelf, place, opened);
        let took = begins.elapsed().as_secs_f64();
        crate::journal::notes(&match said {
            Ok((many, is_all)) => {
                if is_all {
                    done.push(shelf.which());
                    // Not kept: the next start asks the driver once more.
                    let _ = file.parent().map(fs::create_dir_all);
                    let _ = fs::write(&file, builds);
                }
                let end = if is_all { "" } else { ", then it had to end" };
                format!("AHEAD {:?}: {many} shader programs in {took:.1} s{end}", shelf.which())
            }
            Err(why) => format!("AHEAD {:?}: none, {why}", shelf.which()),
        });
    };
    let own = thread::Builder::new().name("shaders ahead".into()).stack_size(ROOM);
    // Without it the first object takes as long as it did.
    let _ = own.spawn(works);
}

/// For whom the driver has built them: itself, and this build of the program. None: Windows does not say it.
fn builds(driver: &str) -> Option<String> {
    let own = fs::metadata(std::env::current_exe().ok()?).ok()?;
    let since = own.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some(format!("{driver}\n{} bytes, {} s", own.len(), since.as_secs()))
}

/// How many programs it were, and whether it were all.
fn all(shelf: &Shelf, place: Place, opened: u32) -> Result<(u32, bool), String> {
    let before = anno_render::program::spent().programs;
    let card = Card::new(place)?;
    let mut scene = Box::new(Scene::new(&card, shelf.house(), None)?);
    scene.camera.takes(Event::Size { wide: SIDE, high: SIDE });
    let (gl, mut target, mut buffers) = (&card.gl, 0, [0; 2]);
    // SAFETY: the context of the Card is current on this thread; one name is written into each.
    unsafe {
        (gl.glGenFramebuffers)(1, &mut target);
        (gl.glBindFramebuffer)(FRAMEBUFFER, target);
        let kinds = [(RGBA8, COLOR_PLACE), (DEPTH_FORMAT, DEPTH_PLACE)];
        for (own, (format, at)) in buffers.iter_mut().zip(kinds) {
            (gl.glGenRenderbuffers)(1, own);
            (gl.glBindRenderbuffer)(RENDERBUFFER, *own);
            (gl.glRenderbufferStorage)(RENDERBUFFER, format, SIDE, SIDE);
            (gl.glFramebufferRenderbuffer)(FRAMEBUFFER, at, RENDERBUFFER, *own);
        }
        if (gl.glCheckFramebufferStatus)(FRAMEBUFFER) != COMPLETE {
            return Err("no place to draw to".into());
        }
    }
    // What comes after the scene (its glow, its colours, the edges) is built with the first picture.
    scene.draw_settled()?;
    let lamps = lamplight::shadow_texts(&shelf.game);
    let is_1800 = shelf.which() == Which::Anno1800; // only its damage burns holes
    let burnt = is_1800.then(|| anno_render::burnt::text(&shelf.game).ok()).flatten();
    let collapse = anno_render::collapse::Texts::read(&shelf.game).ok();
    let mut is_all = true;
    let mut begins = Some((shelf.which(), lamps.as_ref(), burnt.as_deref(), collapse.as_ref()));
    while scene.builds_ahead(begins.take()) {
        thread::sleep(LOOKS);
        if opening_times::many() != opened || !is_chosen(shelf.which()) {
            is_all = false; // the user's object goes first
            break;
        }
    }
    Ok((anno_render::program::spent().programs - before, is_all))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::window::Window;

    /// With ANNO_AHEAD="<folder of a game>": what it builds is in the driver's store for the next start.
    #[test]
    #[ignore = "needs a graphics card and an installed game: ANNO_AHEAD"]
    fn a_game_has_its_shaders_built_ahead() {
        let shelf = Shelf::read(std::env::var("ANNO_AHEAD").unwrap().as_ref()).unwrap();
        *CHOSEN.lock().unwrap() = Some(shelf.which());
        let (tell, _told) = std::sync::mpsc::channel();
        let window = Window::open(tell, None).unwrap();
        let begins = Instant::now();
        let (many, is_all) = all(&shelf, window.place(), opening_times::many()).unwrap();
        println!("{:?}: {many} programs in {:.2} s", shelf.which(), begins.elapsed().as_secs_f64());
        assert!(many > 30 && is_all);
    }
}
