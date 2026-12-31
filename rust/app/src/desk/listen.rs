//! The page of one sound file: play it, from any place in it (app/sound_view.py).
use std::cell::{Cell, RefCell};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use anno_files::game::{Game, Which};
use anno_files::program::Program;
use anno_sound::books::Library;
use anno_sound::clip::Clip;
use anno_sound::media::Sound;
use anno_sound::player::{Listened, Player};

use super::Reporter;
use super::does::Does;
use super::look::{Font, Letters, Theme};
use super::part::{Kind, Part, Side};
use crate::clock::Loop;
use crate::shelf::Shelf;
use crate::system::*;
use crate::tour;

const LONG: i32 = 360; // of the line
const ENGLISH_NAME: u32 = 0x1001; // LOCALE_SENGLISHLANGUAGENAME
const LAST: f64 = 0.9999; // of the whole: at its very end a loop is at its start again

pub type Read = Result<(Clip, String), String>;

/// What Windows calls the language of a folder like "de_de"; "": the file is in none.
fn spoken_in(file: &str) -> String {
    let folder = file.rsplit('/').nth(1).unwrap_or_default();
    let is_language = folder.len() == 5
        && folder
            .bytes()
            .enumerate()
            .all(|(at, own)| if at == 2 { own == b'_' } else { own.is_ascii_lowercase() });
    if !is_language {
        return String::new();
    }
    let (name, mut found) = (wide(&folder.replace('_', "-")), [0_u16; 80]);
    // SAFETY: the name ends with a 0, and the call writes at most the 80 letters that there is room
    // for.
    let long = unsafe { GetLocaleInfoEx(name.as_ptr(), ENGLISH_NAME, found.as_mut_ptr(), 80) };
    let own = String::from_utf16_lossy(&found[..(long.max(1) - 1) as usize]);
    if own.is_empty() { folder.into() } else { own }
}

/// The codebooks of a game are found once.
fn books(game: &Game) -> Result<Arc<Library>, String> {
    static KNOWN: Mutex<Vec<(Which, Arc<Library>)>> = Mutex::new(Vec::new());
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(own) = known.iter().find(|own| own.0 == game.which) {
        return Ok(own.1.clone());
    }
    let own = Library::find(&Program::open(&game.exe())?);
    let own = Arc::new(own.ok_or("NOT FOUND: the codebooks in the exe")?);
    known.push((game.which, own.clone()));
    Ok(own)
}

fn read(shelf: &Shelf, file: &str) -> Read {
    let game = &shelf.game;
    let own = Sound::read(&game.bytes(file)?, &*books(game)?)?;
    let sides = match own.channels {
        1 => "Mono".into(),
        2 => "Stereo".into(),
        more => format!("{more} channels"),
    };
    let rate = format!("{} kHz", f64::from(own.rate) / 1000.0);
    let kind = if own.is_vorbis { "Vorbis" } else { "Pcm" };
    // Under its name the number is told here: that is what the archives call it.
    let number = shelf.sound_name(file).and_then(|_| file.rsplit('/').next()).unwrap_or_default();
    let facts = [spoken_in(file), sides, rate, kind.into(), number.into()];
    let facts: Vec<String> = facts.into_iter().filter(|own| !own.is_empty()).collect();
    Ok((Clip::of(&own), facts.join(" · ")))
}

pub fn is_sound(file: &str) -> bool {
    file.ends_with(".wem")
}

#[derive(Default)]
pub struct Listen {
    file: RefCell<Option<String>>,
    /// What its makers called it, or the name of the file.
    name: RefCell<String>,
    /// None: it is being read.
    found: RefCell<Option<Result<(Listened, String), String>>>,
    player: RefCell<Option<Player>>,
    plays: Cell<bool>,
}

impl Listen {
    pub fn opens(&self, shelf: Arc<Shelf>, file: &str, reporter: Reporter) {
        self.closes();
        self.file.replace(Some(file.into()));
        let number = || file.rsplit('/').next().unwrap_or(file);
        self.name.replace(shelf.sound_name(file).unwrap_or_else(number).into());
        let file = file.to_owned();
        thread::spawn(move || {
            let own = read(&shelf, &file);
            reporter.hears_file(file, own);
        });
    }

    pub fn closes(&self) {
        self.file.take();
        self.found.take();
        self.player.take();
        self.plays.set(false);
    }

    pub fn is_open(&self) -> bool {
        self.file.borrow().is_some()
    }

    pub fn hears(&self, file: &str, own: Read) {
        if self.file.borrow().as_deref() == Some(file) {
            let own = own.map(|(clip, facts)| (Listened::new(&clip), facts));
            self.found.replace(Some(own));
        }
    }

    /// Play it, or stop there.
    pub fn turns(&self) {
        let found = self.found.borrow();
        let Some(Ok((own, _))) = found.as_ref() else { return };
        self.plays.set(!self.plays.get());
        if self.plays.get() && own.seconds() >= own.length() {
            own.goes_to(0.0);
        }
        let mut player = self.player.borrow_mut();
        let volume = if tour::is_on() { 0.0 } else { 1.0 };
        player.get_or_insert_with(|| Player::new(own.clone(), volume)).runs(self.plays.get());
    }

    pub fn goes_to(&self, share: f64) {
        if let Some(Ok((own, _))) = self.found.borrow().as_ref() {
            own.goes_to(share * own.length());
        }
    }

    /// Whether it still plays; at its end it stops. What waits in the output is heard to its end.
    pub fn goes_on(&self) -> bool {
        let found = self.found.borrow();
        let Some(Ok((own, _))) = found.as_ref() else { return false };
        let has_failed = self.player.borrow().as_ref().is_some_and(|own| !own.error().is_empty());
        if self.plays.get() && (has_failed || own.seconds() >= own.length()) {
            self.plays.set(false);
        }
        self.plays.get()
    }

    /// "Mono · 48 kHz · Vorbis"; "": it is not read, or cannot be.
    pub fn facts(&self) -> String {
        let found = self.found.borrow();
        found.as_ref().and_then(|own| own.as_ref().ok()).map_or(String::new(), |own| own.1.clone())
    }

    /// The share of it that was played, and that in words.
    pub fn stands(&self) -> (f32, String) {
        let found = self.found.borrow();
        let Some(Ok((own, _))) = found.as_ref() else { return (0.0, String::new()) };
        let length = own.length().max(0.001);
        let at = own.seconds().min(length);
        if self.player.borrow().as_ref().is_some_and(|own| !own.error().is_empty()) {
            return (0.0, "No sound output".into());
        }
        let whole = Loop { length, lead: 0.0 };
        ((at / length) as f32, whole.text(at.min(length * LAST)))
    }

    pub fn lay(&self, parts: &mut Vec<Part>, (letters, theme): (&Letters, &Theme), free: Rect) {
        let name = self.name.borrow();
        let label = |font, color, side| Kind::Label(font, color, side);
        let heading = letters.line_of(Font::Title);
        let mut top = (free.top + free.bottom - heading - 2 * letters.high) / 2;
        let place = Rect { top, bottom: top + heading, ..free };
        parts.push(Part::new(
            place,
            label(Font::Title, theme.text, Side::Middle),
            name.as_str(),
            None,
        ));
        top += heading + 14;
        let below = |top: i32| Rect { top, bottom: top + letters.high, ..free };
        let soft = |side| label(Font::Usual, theme.soft, side);
        let found = self.found.borrow();
        let facts = match found.as_ref() {
            Some(Ok(own)) => &own.1,
            Some(Err(why)) => {
                let why = format!("It cannot be played: {why}");
                return parts.push(Part::new(below(top), soft(Side::Middle), why, None));
            }
            None => {
                return parts.push(Part::new(below(top), soft(Side::Middle), "Loading…", None));
            }
        };
        let (share, time) = self.stands();
        let button = letters.wide("❚❚  Pause", Font::Usual) + 24;
        let timed = letters.wide("00:00:00 / 00:00:00", Font::Usual);
        let long = letters.scaled(LONG).min(free.right - free.left - button - timed - 40).max(40);
        let mut left = (free.left + free.right - button - long - timed - 24) / 2;
        let begins = left;
        let mut put = |wide: i32, kind, text: &str, does| {
            let place = Rect { left, right: left + wide, ..below(top) };
            parts.push(Part::new(place, kind, text, does));
            left += wide + 12;
        };
        let sign = if self.plays.get() { "❚❚  Pause" } else { "▶  Play" };
        put(button, Kind::Accent, sign, Some(Does::Listen));
        put(long, Kind::Position(share), "", Some(Does::Heard));
        put(timed, soft(Side::Left), &time, Some(Does::HeardTime));
        let place = Rect { left: begins, ..below(top + letters.high + 10) };
        parts.push(Part::new(place, soft(Side::Left), facts.as_str(), None));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_tells_the_language() {
        assert_eq!(spoken_in("data/sound/windows/media/de_de/1.wem"), "German");
        assert_eq!(spoken_in("data/sound/windows/1.wem"), "");
    }
}
