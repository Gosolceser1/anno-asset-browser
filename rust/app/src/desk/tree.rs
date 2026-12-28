//! The parts tree beside an open model: parts, floors, pieces and small things
//! (app/parts_tree.py). A click on a row chooses that in the picture and a click in the picture
//! finds its row; a double click opens it alone, the eye hides it.
//! What is under the pointer here is framed in the picture (`Told::Under`).
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::sync::Arc;

use anno_crowd::motion::alone::Place;

use super::does::Does;
use super::list::thousands;
use super::look::{Font, Letters, Theme};
use super::outline::fit_middle;
use super::part::{Kind, Part, Side, inner};
use crate::naming::rows::Row;
use crate::system::Rect;

const WIDE: i32 = 270; // the column of the names, on a screen of 96 dots an inch
const EYE: i32 = 26;
const STEP: i32 = 20; // how far a row stands in under the one that holds it
const TITLE: &str = "Parts tree";
const WAITS: &str = "Finding the parts…";

/// What the user does with it; the numbers are those of the rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Shows,
    Row(usize),
    /// Open it alone, or go back when it is.
    Alone(usize),
    /// Show what is in it, or not.
    Opens(usize),
    Eye(usize),
}

/// What the picture tells of the parts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Listed {
    pub rows: Arc<Vec<Row>>,
    /// Another way to take the model apart has another number.
    pub plan: usize,
    pub chosen: Option<Place>,
    pub alone: Option<Place>,
    /// Which of the rows are hidden.
    pub hidden: Vec<bool>,
}

#[derive(Default)]
pub struct Tree {
    now: RefCell<Option<Box<Listed>>>,
    /// What shows what is in it.
    open: RefCell<HashSet<Place>>,
    /// The rows that are listed.
    seen: RefCell<Vec<usize>>,
    first: Cell<usize>,
    fits: Cell<usize>,
    /// Keys go to it: it was the last thing that was pressed.
    pub has_keys: Cell<bool>,
}

impl Tree {
    /// How wide it is: a name, the eye and the triangles.
    pub fn width(letters: &Letters) -> i32 {
        letters.scaled(WIDE) + letters.scaled(EYE) + Self::numbers(letters) + 8 + 12
    }

    fn numbers(letters: &Letters) -> i32 {
        letters.wide("Triangles", Font::Bold).max(letters.wide("888,888", Font::Bold)) + 20
    }

    /// The picture has told something new; None: there is no open model.
    pub fn hears(&self, own: Option<Box<Listed>>) {
        let before = self.now.replace(own);
        let now = self.now.borrow();
        let Some(own) = now.as_ref() else { return };
        if before.as_ref().is_none_or(|before| before.plan != own.plan) {
            // At first the floors of the building show.
            self.open.replace(own.rows.first().map(|own| own.key).into_iter().collect());
            self.first.set(0);
        }
        let had = before.and_then(|own| own.chosen);
        if own.chosen != had
            && let Some(mut at) = Self::row_of(own, own.chosen)
        {
            while let Some(within) = own.rows[at].within {
                self.open.borrow_mut().insert(own.rows[within].key);
                at = within;
            }
        }
        let chosen = (own.chosen != had).then_some(own.chosen).flatten();
        let row = Self::row_of(own, chosen);
        drop(now);
        self.lists();
        row.into_iter().for_each(|own| self.shows(own));
    }

    fn row_of(own: &Listed, key: Option<Place>) -> Option<usize> {
        own.rows.iter().position(|row| Some(row.key) == key)
    }

    /// Which rows are listed: those whose holders are all open.
    fn lists(&self) {
        let (now, open) = (self.now.borrow(), self.open.borrow());
        let mut seen: Vec<usize> = Vec::new();
        if let Some(own) = now.as_ref() {
            let mut is_seen = vec![false; own.rows.len()];
            for (at, row) in own.rows.iter().enumerate() {
                // Those in a row come after it.
                is_seen[at] = row
                    .within
                    .is_none_or(|within| is_seen[within] && open.contains(&own.rows[within].key));
                seen.extend(is_seen[at].then_some(at));
            }
        }
        self.seen.replace(seen);
        self.scroll(0);
    }

    /// Scroll so that *row* is to be seen.
    fn shows(&self, row: usize) {
        let Some(at) = self.seen.borrow().iter().position(|&own| own == row) else { return };
        let first = (at + 1).saturating_sub(self.fits.get());
        self.first.set(self.first.get().min(at).max(first));
    }

    pub fn scroll(&self, by: isize) {
        let most = self.seen.borrow().len().saturating_sub(self.fits.get());
        self.first.set(self.first.get().saturating_add_signed(by).min(most));
    }

    pub fn key(&self, row: usize) -> Option<Place> {
        self.now.borrow().as_ref()?.rows.get(row).map(|own| own.key)
    }

    pub fn is_hidden(&self, row: usize) -> Option<bool> {
        self.now.borrow().as_ref()?.hidden.get(row).copied()
    }

    /// That *row* shows what is in it, or not any more; None: the other way than now. Whether
    /// that is another one.
    pub fn turns(&self, row: usize, to: Option<bool>) -> bool {
        let own = self.now.borrow().as_ref().and_then(|own| own.rows.get(row).cloned());
        let Some(own) = own.filter(|own| own.opens) else { return false };
        let is_open = self.open.borrow().contains(&own.key);
        if to == Some(is_open) {
            return false;
        }
        if is_open {
            self.open.borrow_mut().remove(&own.key);
        } else {
            self.open.borrow_mut().insert(own.key);
        }
        self.lists();
        true
    }

    /// The row that is chosen.
    pub fn at(&self) -> Option<usize> {
        self.now.borrow().as_ref().and_then(|own| Self::row_of(own, own.chosen))
    }

    /// The row that holds *row*.
    pub fn holder(&self, row: usize) -> Option<usize> {
        self.now.borrow().as_ref()?.rows.get(row)?.within
    }

    /// The listed row above or below the chosen one.
    pub fn next(&self, is_below: bool) -> Option<usize> {
        let at = self.at();
        let seen = self.seen.borrow();
        let last = seen.len().checked_sub(1)?;
        let to = match seen.iter().position(|&own| Some(own) == at) {
            None => 0,
            Some(own) if is_below => (own + 1).min(last),
            Some(own) => own.saturating_sub(1),
        };
        seen.get(to).copied()
    }

    pub fn lay(&self, parts: &mut Vec<Part>, look: (&Letters, &Theme), whole: Rect) {
        let (letters, theme) = look;
        parts.push(Part::new(whole, Kind::Fill(theme.panel), "", None));
        let edge = Rect { right: whole.left + 1, ..whole };
        parts.push(Part::new(edge, Kind::Fill(theme.line), "", None));
        let field = Rect {
            left: whole.left + 7,
            top: whole.top + 5,
            right: whole.right - 6,
            bottom: whole.bottom - 5,
        };
        parts.push(Part::new(field, Kind::Field, "", None));
        let place = inner(field, 1);
        let (title, high) = (letters.line_of(Font::Bold) + 6, letters.line + 7);
        self.fits.set(((place.bottom - place.top - title) / high).max(1) as usize);
        self.scroll(0);
        let (now, seen) = (self.now.borrow(), self.seen.borrow());
        let bar = if seen.len() > self.fits.get() { 8 } else { 0 };
        let end = place.right - bar;
        let many = end - Self::numbers(letters);
        let eye = many - letters.scaled(EYE);
        let head = Rect { bottom: place.top + title, ..place };
        parts.push(Part::new(head, Kind::Fill(theme.panel), "", None));
        let bold = |side| Kind::Label(Font::Bold, theme.soft, side);
        let own = Rect { left: place.left + 4, right: eye, ..head };
        parts.push(Part::new(own, bold(Side::Left), TITLE, None));
        let own = Rect { left: many, right: end - 4, ..head };
        parts.push(Part::new(own, bold(Side::Right), "Triangles", None));
        let Some(now) = now.as_ref() else {
            let place = Rect {
                left: place.left + STEP,
                top: head.bottom,
                bottom: head.bottom + high,
                ..place
            };
            let kind = Kind::Label(Font::Usual, theme.text, Side::Left);
            parts.push(Part::new(place, kind, WAITS, None));
            return;
        };
        let (first, open) = (self.first.get(), self.open.borrow());
        for (line, &number) in seen.iter().skip(first).take(self.fits.get()).enumerate() {
            let row = &now.rows[number];
            let top = head.bottom + line as i32 * high;
            let own = Rect { top, bottom: top + high, right: end, ..place };
            let is_chosen = now.chosen == Some(row.key);
            let is_hidden = now.hidden.get(number) == Some(&true);
            let back = if is_chosen { theme.accent } else { theme.field };
            let does = |own| Some(Does::Tree(own));
            parts.push(Part::new(own, Kind::Fill(back), "", does(Act::Row(number))));
            let color = match (is_chosen, is_hidden) {
                (true, _) => theme.on_accent,
                (_, true) => theme.off,
                _ => theme.text,
            };
            let label = |side| Kind::Label(Font::Usual, color, side);
            let left = place.left + (row.deep as i32 + 1) * STEP;
            if row.opens {
                let sign = if open.contains(&row.key) { "▾" } else { "▸" };
                let own = Rect { left: left - STEP, right: left, ..own };
                let does = does(Act::Opens(number));
                parts.push(Part::new(own, label(Side::Middle), sign, does));
            }
            let is_alone = now.alone == Some(row.key);
            let font = if is_alone { Font::Bold } else { Font::Usual };
            let text = fit_middle(letters, &row.text, eye - left - 8);
            let name = Rect { left: left + 2, right: eye, ..own };
            let kind = Kind::Label(font, color, Side::Left);
            parts.push(Part::new(name, kind, text, does(Act::Row(number))));
            let sign = if is_hidden { "○" } else { "●" };
            let own_eye = Rect { left: eye, right: many, ..own };
            parts.push(Part::new(own_eye, label(Side::Middle), sign, does(Act::Eye(number))));
            let count = Rect { left: many, right: end - 4, ..own };
            let text = thousands(row.triangles);
            parts.push(Part::new(count, label(Side::Right), text, does(Act::Row(number))));
        }
        if bar > 0 {
            let long = place.bottom - head.bottom;
            let share = |own: usize| (long as i64 * own as i64 / seen.len() as i64) as i32;
            let (top, own) = (head.bottom + share(first), share(self.fits.get()).max(20));
            let bottom = (top + own).min(place.bottom);
            let thumb = Rect { left: end + 1, top: bottom - own, right: place.right, bottom };
            parts.push(Part::new(thumb, Kind::Fill(theme.line), "", None));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUSE: Place = Place { part: 0, unit: None, piece: None, thing: None };
    const FLOOR: Place = Place { unit: Some(1), ..HOUSE };
    const WALL: Place = Place { piece: Some(4), ..FLOOR };

    fn tree() -> (Tree, Listed) {
        let row = |key, deep: usize| Row {
            key,
            text: "own".into(),
            triangles: 1,
            deep,
            within: deep.checked_sub(1),
            opens: deep < 2,
        };
        let rows = Arc::new(vec![row(HOUSE, 0), row(FLOOR, 1), row(WALL, 2)]);
        let own = Listed { rows, hidden: vec![false; 3], ..Listed::default() };
        let tree = Tree::default();
        tree.hears(Some(Box::new(own.clone())));
        (tree, own)
    }

    #[test]
    fn at_first_the_floors_show_and_what_is_clicked_opens_its_floor() {
        let (tree, own) = tree();
        assert_eq!(*tree.seen.borrow(), [0, 1]);
        tree.hears(Some(Box::new(Listed { chosen: Some(WALL), ..own })));
        assert_eq!((tree.seen.borrow().as_slice(), tree.at()), (&[0, 1, 2][..], Some(2)));
        assert_eq!(tree.next(false), Some(1));
    }

    #[test]
    fn a_shut_part_hides_what_is_in_its_open_floors() {
        let (tree, _) = tree();
        assert!(tree.turns(1, None) && tree.turns(0, Some(false)));
        assert_eq!(*tree.seen.borrow(), [0]);
        assert!(!tree.turns(2, None));
    }
}
