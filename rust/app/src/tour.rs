//! A tour through the window without a hand on it: `--tour <file>`.
//!
//! The file has one step in each line; desk/toured.rs knows what they mean. Each step and what it
//! changed is told to where the program was started from. What the program would ask of the user is
//! told and answered by the file. What it would do outside of itself (open folders and web pages,
//! fill the clipboard, make sounds) is told and not done. `tools/dev/quietly.exe unseen` keeps the
//! window off the screen.
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

use crate::{told, window};

const NAME: &str = "--tour";
const NOTE: char = '#';

#[derive(Default)]
struct Tour {
    steps: VecDeque<String>,
    answers: VecDeque<String>,
    wrong: usize,
}

thread_local! {
    static TOUR: RefCell<Tour> = RefCell::default();
}

/// Whether the program was started for one; every thread may ask.
pub fn is_on() -> bool {
    static IS_ON: OnceLock<bool> = OnceLock::new();
    *IS_ON.get_or_init(|| told(NAME).next().is_some())
}

/// Read its steps.
pub fn begins() {
    let Some(file) = told(NAME).next() else { return };
    match std::fs::read_to_string(&file) {
        Ok(text) => comes_first(steps(&text)),
        Err(why) => fails(&format!("{file}: {why}")),
    }
}

fn steps(text: &str) -> Vec<String> {
    let all = text.lines().map(str::trim);
    all.filter(|own| !own.is_empty() && !own.starts_with(NOTE)).map(Into::into).collect()
}

/// These steps are the next ones.
pub fn comes_first(own: Vec<String>) {
    TOUR.with_borrow_mut(|tour| own.into_iter().rev().for_each(|own| tour.steps.push_front(own)));
}

/// None: it is over.
pub fn next() -> Option<String> {
    TOUR.with_borrow_mut(|own| own.steps.pop_front())
}

pub fn tells(line: &str) {
    window::say(line);
}

/// Something is not as the step wants it.
pub fn fails(why: &str) {
    tells(&format!("  WRONG: {why}"));
    TOUR.with_borrow_mut(|own| own.wrong += 1);
}

/// How many steps went wrong.
pub fn wrong() -> usize {
    TOUR.with_borrow(|own| own.wrong)
}

/// What the next question gets.
pub fn answers(own: &str) {
    TOUR.with_borrow_mut(|tour| tour.answers.push_back(own.into()));
}

fn answered() -> Option<String> {
    TOUR.with_borrow_mut(|own| own.answers.pop_front())
}

/// The button that the tour takes; the outer None: there is a user.
pub fn chooses(title: &str, text: &str, buttons: &[&str]) -> Option<Option<usize>> {
    if !is_on() {
        return None;
    }
    let (own, text) = (answered(), text.replace('\n', " "));
    let said = own.as_deref().unwrap_or("Esc");
    tells(&format!("  asks: {title} | {text} | [{}] -> {said}", buttons.join("] [")));
    let at = buttons.iter().position(|button| Some(*button) == own.as_deref());
    if own.is_some() && at.is_none() {
        fails("there is no such button");
    }
    Some(at)
}

/// The file or folder that the tour names, or "Cancel"; the outer None: there is a user.
pub fn chooses_file(title: &str, from: &Path) -> Option<Option<PathBuf>> {
    is_on().then(|| {
        let own = answered();
        let said = own.as_deref().unwrap_or("Cancel");
        tells(&format!("  asks for a file: {title} | {} -> {said}", from.display()));
        own.filter(|own| own != "Cancel").map(PathBuf::from)
    })
}

/// Where the first pictures of each object go, and how many objects had theirs.
static FIRSTS: Mutex<Option<(PathBuf, usize)>> = Mutex::new(None);

/// From now on the first pictures of each object that is opened are kept in *folder*; None: no more.
pub fn keeps_firsts(folder: Option<PathBuf>) {
    *FIRSTS.lock().unwrap_or_else(PoisonError::into_inner) = folder.map(|own| (own, 0));
}

/// The folder, and the number of the object that is opened now.
pub fn next_firsts() -> Option<(PathBuf, usize)> {
    let mut own = FIRSTS.lock().unwrap_or_else(PoisonError::into_inner);
    let (folder, many) = own.as_mut()?;
    *many += 1;
    Some((folder.clone(), *many))
}

/// *what* happens outside of the program with *own*: on a tour it is told and not done.
pub fn instead(what: &str, own: &str) -> bool {
    if is_on() {
        tells(&format!("  {what}: {}", own.replace('\n', " / ")));
    }
    is_on()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_come_in_their_order_and_new_ones_first() {
        comes_first(steps("do Grid\n# a note\n\n  key f5  \n"));
        comes_first(vec!["one".into(), "two".into()]);
        let all: Vec<String> = std::iter::from_fn(next).collect();
        assert_eq!(all, ["one", "two", "do Grid", "key f5"]);
    }

    #[test]
    fn without_a_tour_the_user_is_asked() {
        assert_eq!(chooses("a", "b", &["c"]), None);
        assert_eq!(chooses_file("a", Path::new("")), None);
        assert!(!instead("opens", "a folder"));
    }
}
