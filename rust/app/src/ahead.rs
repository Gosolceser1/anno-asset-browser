//! The shaders of a game are built behind the start page, before the first object is opened. A driver that has none of
//! them in its store (a new version of this program or of the driver) needs 5 to 9 seconds for them, and the first
//! object waited so long. The driver keeps in its store what it built once, for every later object and the next start.
//! It ends when an object is opened: every thread halts while the driver ends a program.
//! The texts go by the game, not by the object. OURS: the games bring their shaders built.
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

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

/// The window that pictures are drawn in, and the game that waits for there being one.
static WINDOW: Mutex<(Option<Place>, Option<Arc<Shelf>>)> = Mutex::new((None, None));
/// The games that had their turn.
static DONE: Mutex<Vec<Which>> = Mutex::new(Vec::new());

/// That window draws from now on.
pub fn draws_in(place: Place) {
    let waits = {
        let mut own = WINDOW.lock().unwrap_or_else(PoisonError::into_inner);
        own.0.get_or_insert(place);
        own.1.take()
    };
    waits.iter().for_each(begins);
}

/// Begin with those of the game of that *shelf*, once in a run of the program. Nobody waits for them.
pub fn begins(shelf: &Arc<Shelf>) {
    let shelf = shelf.clone();
    let place = {
        let mut own = WINDOW.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(place) = own.0 else {
            own.1 = Some(shelf); // the list of the first game can be there before the first picture
            return;
        };
        place
    };
    let works = move || {
        // Held until the end: one game after the other.
        let mut done = DONE.lock().unwrap_or_else(PoisonError::into_inner);
        if done.contains(&shelf.which()) {
            return;
        }
        done.push(shelf.which());
        let begins = Instant::now();
        let said = all(&shelf, place);
        let took = begins.elapsed().as_secs_f64();
        crate::journal::notes(&match said {
            Ok(many) => {
                format!("AHEAD {:?}: {many} shader programs in {took:.1} s", shelf.which())
            }
            Err(why) => format!("AHEAD {:?}: none, {why}", shelf.which()),
        });
    };
    let own = thread::Builder::new().name("shaders ahead".into()).stack_size(ROOM);
    // Without it the first object takes as long as it did.
    let _ = own.spawn(works);
}

/// How many programs it were.
fn all(shelf: &Shelf, place: Place) -> Result<u32, String> {
    let before = anno_render::program::spent().programs;
    let opened = opening_times::many();
    let card = Card::new(place)?;
    let mut scene = Box::new(Scene::new(&card, shelf.house(), None)?);
    scene.camera.takes(Event::Size { wide: SIDE, high: SIDE });
    let (gl, mut target, mut buffers) = (&card.gl, 0, [0; 2]);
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
    let mut begins = Some((shelf.which(), lamps.as_ref(), burnt.as_deref()));
    while scene.builds_ahead(begins.take()) {
        thread::sleep(LOOKS);
        if opening_times::many() != opened {
            break; // the user's object goes first
        }
    }
    Ok(anno_render::program::spent().programs - before)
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
        let (tell, _told) = std::sync::mpsc::channel();
        let window = Window::open(tell, None).unwrap();
        let begins = Instant::now();
        let many = all(&shelf, window.place()).unwrap();
        println!("{:?}: {many} programs in {:.2} s", shelf.which(), begins.elapsed().as_secs_f64());
        assert!(many > 30);
    }
}
