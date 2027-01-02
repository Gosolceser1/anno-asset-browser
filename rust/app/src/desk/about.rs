//! The panel at the right of the picture: what the game says about the object, and the buildings
//! that its goods come from and go to, each one a click away (app/about_panel.py).
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::Receiver;

use anno_files::facts::{Book, Facts, Hosts, Line};
use anno_files::game::{Game, Which};

use super::does::Does;
use super::look::{Font, Letters, Theme};
use super::part::{Kind, Part, Side};
use super::{News, Reporter, whole};
use crate::naming;
use crate::owned;
use crate::shelf::Shelf;
use crate::system::Rect;

const WIDTH: i32 = 270; // at 100 %, as all below
const LEAST_VIEW: i32 = 520; // that stay for the picture; else it is not opened
const SIDES: i32 = 30; // left and right of it all
const GAP: i32 = 10; // after the labels
const FEW: usize = 6; // buildings listed before "Show n more"
const READING: &str = "Reading the game's data…";
const NOTHING: &str = "The game's data says nothing about this object.";

/// Which facts are wanted: of which game, and of which file.
pub type Asked = (Arc<Shelf>, String);

/// What the game says, or why nothing is known.
pub type Told = Result<Option<Facts>, String>;

/// Answers one after the other. Of all that were asked for meanwhile only the last one counts.
/// The book of a game is read when it is needed first, and again when the game was read anew.
pub fn reads(asked: &Receiver<Asked>, reporter: &Reporter) {
    type Own = (Arc<Shelf>, Result<Book, String>, Option<Hosts>, whole::Read);
    let mut books: HashMap<bool, Own> = HashMap::new();
    while let Ok(first) = asked.recv() {
        let (shelf, file) = asked.try_iter().last().unwrap_or(first);
        let is_117 = shelf.which() == Which::Anno117;
        if books.get(&is_117).is_some_and(|own| !Arc::ptr_eq(&own.0, &shelf)) {
            books.remove(&is_117);
        }
        let (_, book, hosts, spots) = books.entry(is_117).or_insert_with(|| {
            let book = Book::read(&shelf.game);
            if let Ok(book) = &book {
                naming::tells_homes(shelf.which(), book.homes());
            }
            (shelf.clone(), book, None, None)
        });
        let told = book.as_ref().map_err(Clone::clone).map(|book| {
            let read = || Hosts::read(&shelf.catalogue, &shelf.game);
            let hosts = || hosts.get_or_insert_with(read).clone();
            let mut told = book.of(&file, &shelf.catalogue, hosts);
            told.iter_mut().for_each(|own| {
                owned::told_in(&shelf, &file, own);
                whole::told_in(&shelf, spots, own);
            });
            told
        });
        reporter.tell(News::Facts(shelf, file, Box::new(told)));
    }
}

#[derive(Default)]
pub struct About {
    /// The file whose facts it holds or waits for.
    file: RefCell<String>,
    told: RefCell<Option<Told>>,
    /// How far it is scrolled, and how much is above the lower edge of it all.
    top: Cell<i32>,
    most: Cell<i32>,
    /// The lists of buildings that are shown whole, by their number.
    whole: RefCell<Vec<usize>>,
}

/// Puts one text under the other, as far as they can be seen.
struct Column<'a> {
    parts: &'a mut Vec<Part>,
    letters: &'a Letters,
    seen: Rect,
    y: i32,
}

impl Column<'_> {
    fn text(&mut self, text: &str, left: i32, room: i32, kind: Kind, does: Option<Does>) {
        let font = if let Kind::Label(font, ..) = kind { font } else { Font::Usual };
        let line = self.letters.line_of(font);
        for own in self.letters.lines_in(text, room, font) {
            let (top, bottom) = (self.y, self.y + line);
            if top >= self.seen.top && bottom <= self.seen.bottom {
                let right = left + self.letters.wide(&own, font) + 2;
                self.parts.push(Part::new(Rect { left, top, right, bottom }, kind, own, does));
            }
            self.y = bottom;
        }
    }
}

impl About {
    /// How wide it is, when it and a picture have room in so many pixels.
    pub fn width(letters: &Letters, room: i32) -> Option<i32> {
        let wide = letters.scaled(WIDTH);
        (room >= wide + letters.scaled(LEAST_VIEW)).then_some(wide)
    }

    /// It is about that *file* now; whether its facts have to be asked for.
    pub fn follows(&self, file: &str) -> bool {
        if *self.file.borrow() == file {
            return false;
        }
        file.clone_into(&mut self.file.borrow_mut());
        self.told.replace(None);
        self.whole.borrow_mut().clear();
        self.top.set(0);
        true
    }

    /// Its game was read anew: what it says has to be asked for again.
    pub fn forgets(&self) {
        self.file.borrow_mut().clear();
    }

    /// The answer; one about an object of before does not count.
    pub fn hears(&self, file: &str, told: Told) {
        if *self.file.borrow() == file {
            self.told.replace(Some(told));
        }
    }

    /// The file it is about, and what is known of it when that was read.
    pub fn with<T>(&self, does: impl FnOnce(&str, Option<&Facts>) -> T) -> Option<T> {
        let told = self.told.borrow();
        let own = told.as_ref()?.as_ref().ok()?;
        Some(does(&self.file.borrow(), own.as_ref()))
    }

    pub fn scroll(&self, by: i32) {
        self.top.set((self.top.get() + by).clamp(0, self.most.get()));
    }

    /// What a click on that line copies: the facts, and after them those of the entry.
    pub fn copied(&self, number: usize) -> Option<String> {
        let told = self.told.borrow();
        let own = told.as_ref()?.as_ref().ok()?.as_ref()?;
        let line = own.lines.iter().chain(&own.entry).nth(number)?;
        Some(line.copies.as_ref().unwrap_or(&line.text).clone())
    }

    /// The file of that building in that list.
    pub fn leads_to(&self, list: usize, number: usize) -> Option<String> {
        let told = self.told.borrow();
        let own = told.as_ref()?.as_ref().ok()?.as_ref()?.links.get(list)?;
        own.1.get(number).map(|own| own.cfg.clone())
    }

    pub fn shows_whole(&self, list: usize) {
        self.whole.borrow_mut().push(list);
    }

    pub fn lay(
        &self,
        parts: &mut Vec<Part>,
        (letters, theme): (&Letters, &Theme),
        whole: Rect,
        game: &Game,
    ) {
        parts.push(Part::new(whole, Kind::Fill(theme.panel), "", None));
        let edge = Rect { right: whole.left + 1, ..whole };
        parts.push(Part::new(edge, Kind::Fill(theme.line), "", None));
        let left = whole.left + 1 + 12;
        let room = letters.scaled(WIDTH - SIDES);
        let y = whole.top + 10 - self.top.get();
        let mut column = Column { parts, letters, seen: whole, y };
        let told = self.told.borrow();
        let soft = Kind::Label(Font::Usual, theme.soft, Side::Left);
        match told.as_ref() {
            None => column.text(READING, left, room, soft, None),
            Some(Err(why)) => column.text(why, left, room, soft, None),
            Some(Ok(None)) => column.text(NOTHING, left, room, soft, None),
            Some(Ok(Some(facts))) => self.fill(&mut column, facts, theme, (left, room), game),
        }
        let high = column.y + self.top.get() - whole.top + 10;
        self.most.set((high - (whole.bottom - whole.top)).max(0));
        self.top.set(self.top.get().min(self.most.get()));
    }

    fn fill(
        &self,
        column: &mut Column,
        facts: &Facts,
        theme: &Theme,
        (left, room): (i32, i32),
        game: &Game,
    ) {
        let letters = column.letters;
        let soft = Kind::Label(Font::Usual, theme.soft, Side::Left);
        let plain = Kind::Label(Font::Usual, theme.text, Side::Left);
        if !facts.name.is_empty() {
            let kind = Kind::Label(Font::Title, theme.text, Side::Left);
            column.text(&facts.name, left, room, kind, None);
        }
        if !facts.description.is_empty() {
            column.y += 4;
            column.text(&facts.description, left, room, soft, None);
        }
        column.y += 8;
        let labels = facts.lines.iter().chain(&facts.entry).map(|own| own.label);
        let labels = labels.chain(facts.links.iter().map(|own| own.0));
        let aside = labels.map(|own| letters.wide(own, Font::Usual)).max().unwrap_or(0);
        let aside = aside + letters.scaled(GAP);
        let (beside, room) = (left + aside, room - aside);
        // The label stands beside the first line of what follows.
        let named = |column: &mut Column, label: &str, is_first: bool| {
            column.y += if is_first { 10 } else { 3 };
            let y = column.y;
            column.text(label, left, aside, soft, None);
            column.y = y;
        };
        for (number, Line { label, text, .. }) in facts.lines.iter().enumerate() {
            named(column, label, false);
            let (kind, does) = (Kind::Link(theme.text, false), Some(Does::Copies(number)));
            column.text(text, beside, room, kind, does);
        }
        for (list, (label, links)) in facts.links.iter().enumerate() {
            named(column, label, list == 0);
            // "Show 1 more" takes the room of that one.
            let is_whole = links.len() <= FEW + 1 || self.whole.borrow().contains(&list);
            let many = if is_whole { links.len() } else { FEW };
            for (number, link) in links[..many].iter().enumerate() {
                if game.has(&link.cfg) {
                    let does = Some(Does::Goes(list, number));
                    column.text(&link.name, beside, room, Kind::Link(theme.text, true), does);
                } else {
                    column.text(&link.name, beside, room, plain, None);
                }
            }
            if !is_whole {
                let (text, kind) =
                    (format!("Show {} more", links.len() - FEW), Kind::Link(theme.soft, true));
                column.text(&text, beside, room, kind, Some(Does::MoreLinks(list)));
            }
        }
        for (number, line) in facts.entry.iter().enumerate() {
            named(column, line.label, number == 0);
            let does = Some(Does::Copies(facts.lines.len() + number));
            let kind = Kind::Link(theme.text, false);
            column.text(&line.text, beside, room, kind, does);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_facts_of_another_object_do_not_count() {
        let about = About::default();
        assert!(about.follows("a.cfg") && !about.follows("a.cfg") && about.follows("b.cfg"));
        about.hears("a.cfg", Ok(None));
        assert!(about.told.borrow().is_none());
        let entry = vec![Line { label: "GUID", text: "7".into(), copies: Some("7, 8".into()) }];
        let lines = vec![Line { label: "Region", text: "Latium".into(), copies: None }];
        about.hears("b.cfg", Ok(Some(Facts { lines, entry, ..Facts::default() })));
        // As they stand one under the other.
        assert_eq!(about.copied(0).as_deref(), Some("Latium"));
        assert_eq!(about.copied(1).as_deref(), Some("7, 8"));
        assert_eq!(about.copied(2), None);
        assert_eq!(about.leads_to(0, 0), None);
    }
}
