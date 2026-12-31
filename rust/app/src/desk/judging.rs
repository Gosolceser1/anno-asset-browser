//! View > "Sharpness of its pictures" and "Brightness beside the game's": what the style check found
//! of each picture, as colours on the object (`style_view`, shader `u_verdict`). It takes seconds,
//! and minutes where the game was not measured before: so a thread does it, one at a time, and
//! what it found of the object on show is kept until another one is judged.
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::sync::{Arc, Weak};
use std::thread;

use anno_files::scene::SCENE;
use anno_files::style_marks::{JudgedBy, Mark, Marks};

use super::popup::Line;
use super::{Does, News, State};
use crate::Told;
use crate::shelf::Shelf;
use crate::style_view;
use crate::wishes::Sees;

const WAITS: &str =
    "Comparing its pictures with the game's… The first time in a game this takes minutes";
pub const SHARPNESS: &str = "Sharpness of its pictures";
pub const BRIGHTNESS: &str = "Brightness beside the game's";

/// Which objects of which files: a mod laid over the game reads it anew.
#[derive(Clone)]
pub struct Which {
    shelf: Weak<Shelf>,
    files: Vec<String>,
}

impl PartialEq for Which {
    fn eq(&self, other: &Self) -> bool {
        self.shelf.ptr_eq(&other.shelf) && self.files == other.files
    }
}

pub type Judged = Result<(Arc<Marks>, Vec<String>), String>;

#[derive(Default)]
pub struct Judging {
    known: RefCell<Option<(Which, Judged)>>,
    /// A thread is at it.
    is_asked: Cell<bool>,
}

impl Judging {
    pub fn is_asked(&self) -> bool {
        self.is_asked.get()
    }
}

/// The two entries of the View menu; grey where no building is open.
pub fn lines(has: bool, own: Option<JudgedBy>) -> [Line; 2] {
    let of = |text, by| {
        let is_on = own == Some(by);
        let to = if is_on { None } else { Some(by) };
        let does = if has || is_on { Does::Sees(Sees::Judges(to)) } else { Does::NotNow };
        Line::switch(text, "", is_on, does)
    };
    [of(SHARPNESS, JudgedBy::Sharpness), of(BRIGHTNESS, JudgedBy::Brightness)]
}

/// What the colours mean, with how many pictures have each.
fn legend(all: &Marks, by: JudgedBy) -> String {
    let [fits, little, much] =
        [Mark::Fits, Mark::TooLittle, Mark::TooMuch].map(|own| all.count(by, own));
    if fits + little + much == 0 {
        return "None of its pictures could be compared with the game's".into();
    }
    let (few, many) = match by {
        JudgedBy::Sharpness => ("blurred", "sharper than the game's"),
        JudgedBy::Brightness => ("darker than the game's", "brighter than the game's"),
    };
    let judged = format!("Green: like the game's ({fits}). Blue: {few} ({little}). Orange: {many}");
    format!("{judged} ({much}). Grey: not compared, as pictures that many objects share")
}

impl State {
    /// What can be compared of what is on show; None: nothing.
    fn judged_now(&self) -> Option<(Arc<Shelf>, Which)> {
        let object = self.object.borrow();
        let own = object.as_ref().filter(|own| own.is_shown)?;
        let shelf = self.shelf_of(own.which)?;
        let files: Vec<String> = if own.file == SCENE {
            let all: BTreeSet<_> = self.stands().into_iter().map(|own| own.cfg).collect();
            all.into_iter().collect()
        } else {
            vec![own.file.clone()]
        };
        let files: Vec<_> = files.into_iter().filter(|own| own.ends_with(".cfg")).collect();
        let which = Which { shelf: Arc::downgrade(&shelf), files };
        (!which.files.is_empty()).then_some((shelf, which))
    }

    pub(super) fn can_judge(&self) -> bool {
        self.judged_now().is_some()
    }

    /// The colours are asked for, or another object is there while they are on.
    pub(super) fn judges(&self) {
        let Some(by) = self.now.get().wishes.judges else { return };
        let Some((shelf, which)) = self.judged_now() else { return };
        if let Some((_, own)) = self.judging.known.borrow().as_ref().filter(|own| own.0 == which) {
            match own {
                Ok((marks, not)) => {
                    let _ = self.tell.send(Told::Judged(Arc::clone(marks)));
                    self.flashes(&legend(marks, by));
                    not.iter().for_each(|own| crate::journal::tells(own));
                }
                Err(why) => self.flashes(&format!("Its pictures cannot be compared: {why}")),
            }
            return;
        }
        self.flashes(WAITS);
        if self.judging.is_asked.replace(true) {
            return; // `hears_judged` asks for this one then
        }
        let reporter = self.reporter.clone();
        thread::spawn(move || {
            let own = style_view::marks(&shelf, &which.files);
            reporter.tell(News::Judged(which, Box::new(own)));
        });
    }

    pub(super) fn hears_judged(&self, which: Which, own: Judged) {
        self.judging.is_asked.set(false);
        self.judging.known.replace(Some((which, own)));
        self.judges();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_of_the_two_is_on_and_a_second_click_ends_it() {
        let does = |has, own| {
            lines(has, own).map(|own| match own {
                Line::Does { does, .. } => Some(does),
                _ => None,
            })
        };
        let [sharp, bright] = [JudgedBy::Sharpness, JudgedBy::Brightness].map(Some);
        let sees = |own| Some(Does::Sees(Sees::Judges(own)));
        assert_eq!(does(true, None), [sees(sharp), sees(bright)]);
        assert_eq!(does(true, sharp), [sees(None), sees(bright)]);
        assert_eq!(does(false, bright), [Some(Does::NotNow), sees(None)]);
    }

    #[test]
    fn nothing_compared_is_said() {
        assert!(legend(&Marks::default(), JudgedBy::Sharpness).starts_with("None of"));
    }
}
