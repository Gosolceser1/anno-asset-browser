//! The list of all that is in a game: sections, in them the things, and under each its files.
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use super::icons::Icons;
use super::leads::{self, Lead, OTHERS};
use super::look::Font;
use super::part::{Brush, Side, inner};
use crate::shelf::Shelf;
use crate::system::*;

const ICON: i32 = 16;
const ICONS: i32 = ICON + 6; // the column that they stand in

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Row {
    /// The first of its leads.
    Section(usize),
    Lead(usize),
    File(usize, usize),
}

/// Rows; a search with more answers opens none by itself.
const MANY: usize = 1_000;
/// Before the name of a section among the files that are chosen: no path begins so.
const TITLE: char = '\t';

/// What the user chose.
#[derive(Clone, Debug, PartialEq)]
pub struct Chosen {
    pub lead: Lead,
    pub file: String,
}

#[derive(Default)]
pub struct List {
    leads: RefCell<Arc<Vec<Lead>>>,
    rows: RefCell<Vec<Row>>,
    /// The sections that are shut, and the first files of things that show all of theirs.
    shut: RefCell<HashSet<String>>,
    open: RefCell<HashSet<String>>,
    pub paths: Cell<bool>,
    pub flat: Cell<bool>,
    chosen: Cell<Option<usize>>,
    /// The files that are chosen together with that one, and of titles `TITLE` and the section;
    /// empty: it is alone.
    several: RefCell<BTreeSet<String>>,
    /// The row at the other end of those, while they are chosen with Shift and an arrow.
    end: Cell<Option<usize>>,
    first: Cell<usize>,
    /// How far the names are scrolled to the left, and how far that can go: the widest name that
    /// was seen.
    across: Cell<i32>,
    beyond: Cell<i32>,
}

impl List {
    /// These are listed from now on; *asked*: they answer to a search.
    pub fn takes(&self, leads: Arc<Vec<Lead>>, asked: bool) {
        let titles: HashSet<&str> = leads.iter().map(|own| own.section.as_str()).collect();
        // Without a search an overview of all sections; a search opens those that have an answer.
        *self.shut.borrow_mut() = match titles.len() {
            0 | 1 => HashSet::new(),
            _ if !asked => titles.into_iter().map(String::from).collect(),
            _ if leads[0].section == OTHERS => HashSet::new(),
            _ => HashSet::from([OTHERS.into()]),
        };
        *self.leads.borrow_mut() = leads;
        self.first.set(0);
        self.across.set(0);
        self.chosen.set(None);
        self.several.take();
        self.lay();
    }

    /// Make the rows anew; the chosen one stays the chosen one.
    pub fn lay(&self) {
        let (leads, shut, open) = (self.leads.borrow(), self.shut.borrow(), self.open.borrow());
        let before = self.chosen.get().and_then(|at| self.rows.borrow().get(at).copied());
        let (mut rows, mut now) = (Vec::with_capacity(leads.len()), None);
        for (at, lead) in leads.iter().enumerate() {
            if self.flat.get() {
                // Without sections every file stands for itself (`group_assets_var`).
                rows.extend((0..lead.files.len()).map(|own| Row::File(at, own)));
                continue;
            }
            if now != Some(lead.section.as_str()) {
                now = Some(&lead.section);
                rows.push(Row::Section(at));
            }
            if shut.contains(&lead.section) {
                continue;
            }
            rows.push(Row::Lead(at));
            if lead.files.len() > 1 && open.contains(&lead.files[0]) {
                // The thing's own row is that of its first file.
                rows.extend((1..lead.files.len()).map(|own| Row::File(at, own)));
            }
        }
        let row_of = |own: Row| rows.iter().position(|&row| row == own);
        // A row that went leaves it to the one that stands for it now.
        self.chosen.set(before.and_then(|own| {
            row_of(own).or_else(|| match own {
                Row::Section(_) => None,
                Row::Lead(lead) => row_of(Row::File(lead, 0)),
                Row::File(lead, _) => row_of(Row::Lead(lead)),
            })
        }));
        *self.rows.borrow_mut() = rows;
    }

    /// All that it holds, each once, also what is folded away.
    pub fn files(&self) -> Vec<String> {
        let (leads, mut seen) = (self.leads.borrow(), HashSet::new());
        let all = leads.iter().flat_map(|own| &own.files);
        all.filter(|own| seen.insert(own.as_str())).cloned().collect()
    }

    pub fn is_empty(&self) -> bool {
        self.leads.borrow().is_empty()
    }

    /// "6,444 assets · 9,120 files"
    pub fn counted(&self) -> String {
        let leads = self.leads.borrow();
        if leads.is_empty() {
            return "No matches".into();
        }
        let files: usize = leads.iter().map(|own| own.files.len()).sum();
        let own = |many: usize, name: &str| {
            format!("{} {name}{}", thousands(many), if many == 1 { "" } else { "s" })
        };
        format!("{} · {}", own(leads.len(), "asset"), own(files, "file"))
    }

    fn fits(&self, place: &Rect, line: i32) -> usize {
        ((place.bottom - place.top) / (line + 1)).max(1) as usize
    }

    /// The first row that is to be seen.
    pub fn first(&self) -> usize {
        self.first.get()
    }

    pub fn scroll(&self, by: isize, place: &Rect, line: i32) {
        let many = self.rows.borrow().len();
        let most = many.saturating_sub(self.fits(place, line));
        self.first.set(self.first.get().saturating_add_signed(by).min(most));
    }

    /// Shift the names sideways; what is too long to be read whole then can be.
    pub fn scroll_across(&self, by: i32) {
        self.across.set((self.across.get() + by).clamp(0, self.beyond.get()));
    }

    /// Put the first row there where the thumb at *share* of the way belongs.
    pub fn scroll_to(&self, share: f32, place: &Rect, line: i32) {
        let most = self.rows.borrow().len().saturating_sub(self.fits(&inner(*place, 1), line));
        self.first.set((share.clamp(0.0, 1.0) * most as f32).round() as usize);
    }

    /// Where the thumb of the bar beside it is, None: all rows are seen.
    pub fn thumb(&self, bar: Rect, line: i32) -> Option<Rect> {
        let (many, fits) = (self.rows.borrow().len(), self.fits(&inner(bar, 1), line));
        if many <= fits {
            return None;
        }
        let long = bar.bottom - bar.top;
        let high = (long as f32 * fits as f32 / many as f32).max(30.0) as i32;
        let share = self.first.get() as f32 / (many - fits) as f32;
        let top = bar.top + ((long - high) as f32 * share) as i32;
        Some(Rect { top, bottom: top + high, ..bar })
    }

    fn chooses(&self, at: usize) -> Option<Chosen> {
        self.chosen.set(Some(at));
        let leads = self.leads.borrow();
        let (lead, file) = match *self.rows.borrow().get(at)? {
            Row::Section(_) => return None,
            Row::Lead(lead) => (&leads[lead], 0),
            Row::File(lead, file) => (&leads[lead], file),
        };
        Some(Chosen { lead: lead.clone(), file: lead.files[file].clone() })
    }

    /// Choose the row of that *file*, with its section and its thing opened, and bring it into
    /// view; whether it is here.
    pub fn stands_at(&self, file: &str, place: &Rect, line: i32) -> bool {
        let found = {
            let leads = self.leads.borrow();
            let mut all = leads.iter().enumerate();
            all.find_map(|(at, own)| {
                let which = own.files.iter().position(|own| own.eq_ignore_ascii_case(file))?;
                self.shut.borrow_mut().remove(&own.section);
                if which > 0 {
                    self.open.borrow_mut().insert(own.files[0].clone());
                }
                let is_file = which > 0 || self.flat.get();
                Some(if is_file { Row::File(at, which) } else { Row::Lead(at) })
            })
        };
        let Some(found) = found else { return false };
        self.lay();
        let at = self.rows.borrow().iter().position(|&own| own == found);
        self.chosen.set(at);
        self.several.take();
        // In the middle, so that what is beside it is seen as well.
        self.sees_chosen(place, line);
        self.scroll(0, place, line); // not past the end
        at.is_some()
    }

    /// Choose the row of that *file* when it is to be seen now, else none; whether it was another.
    pub fn marks(&self, file: &str) -> bool {
        if self.chosen.get().and_then(|at| self.file_of(at)).is_some_and(|own| own == file) {
            return false;
        }
        let is_it = |own: &usize| self.file_of(*own).is_some_and(|own| own == file);
        let at = (0..self.rows.borrow().len()).find(is_it);
        self.several.take();
        self.chosen.set(at);
        true
    }

    /// Bring the chosen row into view.
    pub fn sees_chosen(&self, place: &Rect, line: i32) {
        let (first, fits) = (self.first.get(), self.fits(place, line));
        if let Some(at) = self.chosen.get().filter(|at| !(first..first + fits).contains(at)) {
            self.first.set(at.saturating_sub(fits / 2));
        }
    }

    /// So many answer a search that none of them is opened by itself.
    pub fn is_many(&self) -> bool {
        self.rows.borrow().len() > MANY && self.chosen.get().is_none()
    }

    /// The first answer to a search, for as long as they are not too many to mean one of them.
    pub fn chooses_first(&self) -> Option<Chosen> {
        let first = {
            let rows = self.rows.borrow();
            let is_meant = rows.len() <= MANY && self.chosen.get().is_none();
            rows.iter().position(|own| !matches!(own, Row::Section(_))).filter(|_| is_meant)
        };
        self.chooses(first?)
    }

    /// Open or shut the section or the thing in that row; whether it could.
    fn turns(&self, at: usize, to: Option<bool>) -> bool {
        let row = self.rows.borrow().get(at).copied();
        {
            let leads = self.leads.borrow();
            let (name, mut own, is_open) = match row {
                Some(Row::Section(lead)) => {
                    let own = self.shut.borrow_mut();
                    let is_open = !own.contains(&leads[lead].section);
                    (&leads[lead].section, own, is_open)
                }
                Some(Row::Lead(lead)) if leads[lead].files.len() > 1 => {
                    let own = self.open.borrow_mut();
                    let is_open = own.contains(&leads[lead].files[0]);
                    (&leads[lead].files[0], own, is_open)
                }
                _ => return false,
            };
            if to == Some(is_open) {
                return false;
            }
            if !own.remove(name) {
                own.insert(name.clone());
            }
        }
        self.lay();
        true
    }

    /// The file of that row, None: it is a section.
    fn file_of(&self, at: usize) -> Option<String> {
        let leads = self.leads.borrow();
        match *self.rows.borrow().get(at)? {
            Row::Section(_) => None,
            Row::Lead(lead) => Some(leads[lead].files[0].clone()),
            Row::File(lead, file) => Some(leads[lead].files[file].clone()),
        }
    }

    /// What stands for that row among several: its file, or its section when it is a title.
    fn key_of(&self, at: usize) -> Option<String> {
        match self.rows.borrow().get(at)? {
            Row::Section(lead) => Some(format!("{TITLE}{}", self.leads.borrow()[*lead].section)),
            _ => self.file_of(at),
        }
    }

    fn row_at(&self, y: i32, place: &Rect, line: i32) -> usize {
        self.first.get() + ((y - place.top) / (line + 1)).max(0) as usize
    }

    /// A press there with Shift: all from the chosen row to that one; with Ctrl: that one too, or
    /// no longer. What is chosen when only one is left.
    pub fn adds(&self, y: i32, place: &Rect, line: i32, up_to: bool) -> Option<Chosen> {
        let at = self.row_at(y, place, line);
        let own = self.key_of(at)?;
        let before = self.chosen.get();
        let from = before.unwrap_or(at);
        let mut several = self.several.take();
        if up_to {
            several = (from.min(at)..=from.max(at)).filter_map(|own| self.key_of(own)).collect();
        } else {
            if several.is_empty() {
                several.extend(before.and_then(|own| self.key_of(own)));
            }
            if !several.remove(&own) {
                several.insert(own);
            }
        }
        self.end.set(Some(at));
        // The next one with Shift goes from the one that was pressed last with Ctrl.
        self.chosen.set(Some(if up_to { from } else { at }));
        if several.len() < 2 {
            let is_it = |&own: &usize| self.key_of(own).is_some_and(|own| several.contains(&own));
            let own = (0..self.rows.borrow().len()).find(is_it);
            self.chosen.set(own);
            return self.chooses(own?);
        }
        self.several.replace(several);
        None
    }

    /// The row there, while the others stay chosen too; of a title the first thing under it. None: the
    /// section of that title is shut.
    pub fn goes_to(&self, y: i32, place: &Rect, line: i32) -> Option<Chosen> {
        let is_title = |at| matches!(self.rows.borrow().get(at), Some(Row::Section(_)));
        let at = self.row_at(y, place, line);
        let at = if is_title(at) { at + 1 } else { at };
        if is_title(at) || at >= self.rows.borrow().len() { None } else { self.chooses(at) }
    }

    /// A press on the sign before a thing of several files, as wide as *sign*: opens or shuts it,
    /// and nothing else is chosen for that. Whether there was one.
    pub fn turns_at(&self, at: Point, place: &Rect, line: i32, sign: i32, is_twice: bool) -> bool {
        let left = place.left + ICONS - self.across.get();
        let row = self.row_at(at.y, place, line);
        let is_sign = !self.flat.get()
            && (left.max(place.left + ICONS)..left + sign).contains(&at.x)
            && matches!(self.rows.borrow().get(row), Some(&Row::Lead(own))
                if self.leads.borrow()[own].files.len() > 1);
        is_sign && (is_twice || self.turns(row, None))
    }

    /// Whether the row there, a title too, is one of several that are chosen.
    pub fn has_several_at(&self, y: i32, place: &Rect, line: i32) -> bool {
        let own = self.key_of(self.row_at(y, place, line));
        let several = self.several.borrow(); // Shift there and back leaves a single one in it
        several.len() > 1 && own.is_some_and(|own| several.contains(&own))
    }

    /// Shift and an arrow, *by* one row: all from the chosen row to there; whether it could.
    pub fn extends(&self, by: isize, place: &Rect, line: i32) -> bool {
        let Some(from) = self.chosen.get() else { return false };
        let end = self.end.get().filter(|_| !self.several.borrow().is_empty()).unwrap_or(from);
        let most = self.rows.borrow().len().saturating_sub(1);
        self.reaches(from, end.saturating_add_signed(by).min(most), place, line);
        true
    }

    /// The mouse was pulled there with its button down; whether that changed anything.
    pub fn drags(&self, y: i32, place: &Rect, line: i32) -> bool {
        let Some(from) = self.chosen.get() else { return false };
        let to = match y {
            _ if y < place.top => self.first.get().saturating_sub(1),
            _ if y >= place.bottom => self.first.get() + self.fits(place, line),
            _ => self.row_at(y, place, line),
        };
        let to = to.min(self.rows.borrow().len().saturating_sub(1));
        let end = self.end.get().filter(|_| !self.several.borrow().is_empty()).unwrap_or(from);
        to != end && {
            self.reaches(from, to, place, line);
            true
        }
    }

    fn reaches(&self, from: usize, to: usize, place: &Rect, line: i32) {
        let all = from.min(to)..=from.max(to);
        self.several.replace(all.filter_map(|own| self.key_of(own)).collect());
        self.end.set(Some(to));
        let (first, fits) = (self.first.get(), self.fits(place, line));
        self.first.set(first.min(to).max((to + 1).saturating_sub(fits)));
    }

    /// Choose the section whose title is there; whether it is shut. None: something else is there.
    pub fn section_at(&self, y: i32, place: &Rect, line: i32) -> Option<bool> {
        let at = self.row_at(y, place, line);
        let Row::Section(lead) = self.rows.borrow().get(at).copied()? else { return None };
        self.several.take();
        self.chosen.set(Some(at));
        Some(self.shut.borrow().contains(&self.leads.borrow()[lead].section))
    }

    /// Open or shut the chosen section.
    pub fn turns_section(&self) {
        if let Some(at) = self.chosen.get() {
            self.turns(at, None);
        }
    }

    /// The first files of the rows that are chosen, when they are several; of a title those of
    /// all things of its section.
    pub fn several(&self) -> Vec<String> {
        let (leads, several) = (self.leads.borrow(), self.several.borrow());
        let of = |own: &String| match own.strip_prefix(TITLE) {
            None => vec![own.clone()],
            Some(title) => {
                let all = leads.iter().filter(|own| own.section == title);
                all.map(|own| own.files[0].clone()).collect()
            }
        };
        several.iter().flat_map(of).collect::<BTreeSet<_>>().into_iter().collect()
    }

    /// All files that are chosen. A thing that is not opened stands for all of its files, a title for those
    /// of its section (`_selection` in app/anno_asset_browser.py).
    pub fn picked(&self) -> Vec<String> {
        let (leads, open) = (self.leads.borrow(), self.open.borrow());
        let of_lead = |own: &Lead| match open.contains(&own.files[0]) {
            true => vec![own.files[0].clone()],
            false => own.files.clone(),
        };
        let several = self.several.borrow();
        if !several.is_empty() {
            let of = |own: &String| {
                if let Some(title) = own.strip_prefix(TITLE) {
                    let all = leads.iter().filter(|own| own.section == title);
                    return all.flat_map(|own| own.files.iter().cloned()).collect();
                }
                if self.flat.get() {
                    return vec![own.clone()]; // each row is one file there
                }
                let lead = leads.iter().find(|lead| lead.files[0] == *own);
                lead.map_or_else(|| vec![own.clone()], of_lead)
            };
            // A title and what is under it can both be chosen: each file once.
            let mut seen = HashSet::new();
            let all = several.iter().flat_map(of);
            return all.filter(|own| seen.insert(own.clone())).collect();
        }
        let rows = self.rows.borrow();
        match self.chosen.get().and_then(|own| rows.get(own)) {
            None => Vec::new(),
            Some(&Row::Section(own)) => {
                let section = &leads[own].section;
                let all = leads.iter().filter(|own| own.section == *section);
                all.flat_map(|own| own.files.iter().cloned()).collect()
            }
            Some(&Row::Lead(own)) => of_lead(&leads[own]),
            Some(&Row::File(own, file)) => vec![leads[own].files[file].clone()],
        }
    }

    /// A press at that height of the *place*.
    pub fn press(&self, y: i32, place: &Rect, line: i32, is_twice: bool) -> Option<Chosen> {
        let at = self.row_at(y, place, line);
        self.several.take();
        let row = self.rows.borrow().get(at).copied()?;
        // The first press turned a title already, and with it another row can be there now.
        if is_twice && (matches!(row, Row::Section(_)) || self.chosen.get() != Some(at)) {
            return None;
        }
        if matches!(row, Row::Section(_)) || is_twice {
            self.chosen.set(Some(at));
            self.turns(at, None);
            return None;
        }
        self.chooses(at)
    }

    /// The row that Left (*into* false) or Right go to from one that does not turn.
    fn beside(&self, at: usize, into: bool) -> Option<usize> {
        let rows = self.rows.borrow();
        let holds = |own: &Row| match (rows[at], own) {
            (Row::File(of, _), Row::Lead(own)) => *own == of,
            (Row::Lead(_), Row::Section(_)) => true,
            _ => false,
        };
        if !into {
            return rows[..at.min(rows.len())].iter().rposition(holds);
        }
        let within = match (rows.get(at)?, rows.get(at + 1)?) {
            (Row::Section(_), Row::Lead(_)) => true,
            (Row::Lead(of), Row::File(own, _)) => of == own,
            _ => false,
        };
        within.then_some(at + 1)
    }

    /// A key; whether it was one for the list, and what is chosen then.
    pub fn key(&self, key: usize, place: &Rect, line: i32) -> (bool, Option<Chosen>) {
        let (many, fits) = (self.rows.borrow().len(), self.fits(place, line));
        // From the end of those that Shift has chosen.
        let is_one = self.several.borrow().is_empty();
        let at = if is_one { self.chosen.get() } else { self.end.get().or(self.chosen.get()) };
        let to = match key {
            0x28 => at.map_or(0, |own| own + 1),
            0x26 => at.map_or(0, |own| own.saturating_sub(1)),
            0x22 => at.unwrap_or(0) + fits,
            0x21 => at.unwrap_or(0).saturating_sub(fits),
            0x24 => 0,
            0x23 => many.saturating_sub(1),
            0x25 | 0x27 | 0x0D => {
                let to = [(0x25, Some(false)), (0x27, Some(true)), (0x0D, None)];
                let to = to.into_iter().find(|own| own.0 == key).and_then(|own| own.1);
                if at.is_some_and(|at| self.turns(at, to)) {
                    return (true, None);
                }
                // What is shut already leads to what holds it, what is open to what is in it.
                match at.and_then(|at| self.beside(at, to?)) {
                    Some(at) => at,
                    None => return (false, None),
                }
            }
            _ => return (false, None),
        };
        if many == 0 {
            return (true, None);
        }
        self.several.take();
        let to = to.min(many - 1);
        let is_same = is_one && at == Some(to); // the first or the last one already
        let first = self.first.get();
        self.first.set(first.min(to).max((to + 1).saturating_sub(fits)));
        (true, if is_same { None } else { self.chooses(to) })
    }

    /// The file that is chosen.
    pub fn file(&self) -> Option<String> {
        self.chooses(self.chosen.get()?).map(|own| own.file)
    }

    pub fn draw(&self, on: &Brush, whole: Rect, icons: &Icons, shelf: Option<&Arc<Shelf>>) {
        let (theme, letters) = (on.theme, on.letters);
        on.frame(whole, theme.line, theme.field);
        let place = inner(whole, 1);
        let (leads, rows) = (self.leads.borrow(), self.rows.borrow());
        let high = letters.line + 1;
        unsafe {
            SaveDC(on.device);
            IntersectClipRect(on.device, place.left, place.top, place.right, place.bottom);
        }
        let seen = rows.iter().enumerate().skip(self.first.get());
        let mut beyond = 0;
        for (line, (at, row)) in seen.take(self.fits(&place, letters.line) + 1).enumerate() {
            let top = place.top + line as i32 * high;
            let row_place = Rect { left: place.left + ICONS, top, bottom: top + high, ..place };
            let is_one = |own: &String| self.several.borrow().contains(own);
            let is_chosen = match *row {
                _ if self.several.borrow().is_empty() => self.chosen.get() == Some(at),
                Row::Section(_) => self.key_of(at).is_some_and(|own| is_one(&own)),
                Row::Lead(lead) => is_one(&leads[lead].files[0]),
                Row::File(lead, file) => is_one(&leads[lead].files[file]),
            };
            let (text, color) = match *row {
                Row::Section(lead) => {
                    let title = &leads[lead].section;
                    let many = leads[lead..].iter().take_while(|own| own.section == *title);
                    let sign = if self.shut.borrow().contains(title) { "▸" } else { "▾" };
                    let text = format!("{sign} {}  · {}", title.replace('_', " "), many.count());
                    on.fill(row_place, theme.section[1]);
                    (text, theme.section[0])
                }
                Row::Lead(lead) => {
                    let lead = &leads[lead];
                    let file = &lead.files[0];
                    if let Some(shelf) = shelf
                        && let Some(icon) = icons.give(shelf, &lead.icon, ICON)
                    {
                        let own = Rect { left: place.left, right: place.left + ICONS, ..row_place };
                        icon.draw(on.device, own);
                    }
                    let name = match shelf {
                        _ if self.paths.get() => file.clone(),
                        Some(shelf) if lead.section == OTHERS => {
                            leads::row(shelf, file, &lead.label)
                        }
                        _ => lead.name.clone(),
                    };
                    let text = match lead.files.len() {
                        1 => format!("· {name}"),
                        many => {
                            let sign =
                                if self.open.borrow().contains(file) { "▾" } else { "▸" };
                            let many = if lead.section == OTHERS {
                                format!("  ({many})")
                            } else {
                                counted(lead.files.len(), lead.looks)
                            };
                            format!("{sign} {name}{many}")
                        }
                    };
                    (text, if lead.section == OTHERS { theme.plain } else { theme.named })
                }
                Row::File(lead, file) => {
                    let (guid, file) = (leads[lead].guid, &leads[lead].files[file]);
                    let name = match shelf {
                        Some(shelf) if !self.paths.get() => {
                            let told = |guid| shelf.catalogue.looks.told(file, guid);
                            leads::row(shelf, file, &guid.map_or_else(String::new, told))
                        }
                        _ => file.clone(),
                    };
                    (format!("   ↳ {name}"), theme.member)
                }
            };
            if is_chosen {
                on.fill(row_place, theme.chosen);
            }
            let color = if is_chosen { theme.text } else { color };
            let wide = letters.wide(&text, Font::Usual);
            let room = row_place.right - row_place.left;
            beyond = beyond.max(wide - room + 6);
            // Of a long path the end is worth more; whoever moves the list sees all of it.
            let is_cut = self.paths.get() && self.across.get() == 0 && wide > room;
            let measures = |own: &str| letters.wide(own, Font::Usual);
            let text = if is_cut { ending(&text, room, measures) } else { text };
            // Not over the pictures of the things.
            let slid = Rect { left: row_place.left - self.across.get(), ..row_place };
            unsafe {
                SaveDC(on.device);
                IntersectClipRect(on.device, row_place.left, top, place.right, row_place.bottom);
            }
            on.text(&text, slid, Font::Usual, color, Side::Left);
            unsafe { RestoreDC(on.device, -1) };
        }
        self.beyond.set(beyond.max(self.across.get()));
        unsafe { RestoreDC(on.device, -1) };
    }
}

/// As much of the end of a row as has *room*, with "…" for the rest of its path; its sign stays.
fn ending(text: &str, room: i32, wide: impl Fn(&str) -> i32) -> String {
    let begins = text.find(|own: char| own.is_ascii_alphanumeric()).unwrap_or(0);
    let (sign, path) = text.split_at(begins);
    let places: Vec<usize> = path.char_indices().map(|own| own.0).skip(1).collect();
    let cut = |at: usize| format!("{sign}…{}", &path[at..]);
    let at = places.partition_point(|&at| wide(&cut(at)) > room);
    places.get(at).map_or_else(|| text.into(), |&at| cut(at))
}

/// How many looks the data of the game gives a thing, and how many files it has in all, where
/// that is more. Files that were put to it by their folder are no looks of it.
fn counted(files: usize, looks: usize) -> String {
    let looks = if looks > 1 { looks } else { 0 };
    let mut text = if looks > 0 { format!("  ×{looks}") } else { String::new() };
    if files > looks {
        text += &format!("  ({files})");
    }
    text
}

/// 6444 as "6,444".
pub fn thousands(many: usize) -> String {
    let digits = many.to_string();
    let mut found = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            found.push(',');
        }
        found.push(digit);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLACE: Rect = Rect { left: 0, top: 0, right: 300, bottom: 260 };

    fn lead(name: &str, section: &str, files: usize) -> Lead {
        let files = (0..files).map(|at| format!("{name}_{at}.cfg")).collect();
        let (name, section) = (name.into(), section.into());
        Lead { name, section, files, ..Lead::default() }
    }

    #[test]
    fn a_long_path_keeps_its_end() {
        let letters = |own: &str| own.chars().count() as i32;
        let own = "   ↳ data/graphics/buildings/farm_01.cfg";
        assert_eq!(ending(own, 18, letters), "   ↳ …/farm_01.cfg");
        assert_eq!(ending("▸ data/ä/b.cfg  ×3", 12, letters), "▸ …b.cfg  ×3");
        assert_eq!(ending("data/a.cfg", 0, letters), "data/a.cfg"); // no room for anything
    }

    #[test]
    fn a_thing_tells_its_looks_and_its_files() {
        assert_eq!(counted(3, 2), "  ×2  (3)");
        assert_eq!([counted(2, 2), counted(2, 1)], ["  ×2", "  (2)"]);
        // One look of its own and two objects that only lie in its folder: no mark.
        assert_eq!([counted(3, 1), counted(70, 1)], ["  (3)", "  (70)"]);
    }

    fn list(asked: bool) -> List {
        let own = List::default();
        let all = [("mill", "Food", 1), ("farm", "Food", 3), ("x", OTHERS, 1)];
        own.takes(Arc::new(all.map(|own| lead(own.0, own.1, own.2)).into()), asked);
        own
    }

    #[test]
    fn without_a_search_all_sections_are_shut() {
        let own = list(false);
        assert_eq!(*own.rows.borrow(), [Row::Section(0), Row::Section(2)]);
        assert_eq!(own.press(3, &PLACE, 25, false), None); // opens the first
        assert_eq!(own.rows.borrow().len(), 4);
        assert_eq!(own.counted(), "3 assets · 5 files");
    }

    #[test]
    fn files_of_a_thing_open_under_it() {
        let own = list(true);
        let chosen = own.press(2 * 26 + 3, &PLACE, 25, false).unwrap();
        assert_eq!((chosen.lead.name.as_str(), chosen.file.as_str()), ("farm", "farm_0.cfg"));
        assert!(own.key(0x27, &PLACE, 25).0);
        assert_eq!(own.rows.borrow().len(), 6); // its own row is that of the first one
        assert_eq!(own.key(0x28, &PLACE, 25).1.unwrap().file, "farm_1.cfg");
        // Shut again with that file chosen, the farm is.
        own.turns(2, None);
        assert_eq!(own.chosen.get(), Some(2));
    }

    #[test]
    fn the_sign_opens_a_thing_and_chooses_nothing() {
        let own = list(true);
        own.press(26 + 3, &PLACE, 25, false).unwrap(); // the mill
        let on_sign = Point { x: ICONS + 4, y: 2 * 26 + 3 };
        assert!(own.turns_at(on_sign, &PLACE, 25, 14, false));
        assert_eq!((own.rows.borrow().len(), own.picked()), (6, vec!["mill_0.cfg".into()]));
        assert!(own.turns_at(on_sign, &PLACE, 25, 14, true)); // the second press of two
        assert_eq!(own.rows.borrow().len(), 6);
        assert!(!own.turns_at(Point { x: 60, ..on_sign }, &PLACE, 25, 14, false));
        assert!(!own.turns_at(Point { y: 26 + 3, ..on_sign }, &PLACE, 25, 14, false));
    }

    #[test]
    fn at_an_end_the_same_is_not_opened_again() {
        let own = list(true);
        let last = own.key(0x23, &PLACE, 25).1; // End: the title of the others, which are shut
        assert_eq!((last, own.chosen.get()), (None, Some(3)));
        own.press(26 + 3, &PLACE, 25, false).unwrap();
        own.shut.borrow_mut().insert("Food".into());
        own.flat.set(true);
        own.lay();
        assert_eq!(own.key(0x24, &PLACE, 25), (true, None)); // the mill is the first one
        assert!(own.key(0x23, &PLACE, 25).1.is_some());
        assert_eq!(own.key(0x28, &PLACE, 25), (true, None));
    }

    #[test]
    fn a_pull_past_the_edge_goes_on_row_by_row() {
        let own = List::default();
        own.takes(Arc::new((0..40).map(|at| lead(&format!("a{at}"), "Food", 1)).collect()), true);
        own.press(26 + 3, &PLACE, 25, false).unwrap();
        assert!(own.drags(400, &PLACE, 25) && own.drags(400, &PLACE, 25));
        assert_eq!((own.first(), own.several().len()), (2, 11));
        assert!(own.drags(-5, &PLACE, 25));
        assert_eq!(own.several().len(), 1); // the first thing alone again
    }

    #[test]
    fn a_file_is_found_in_a_shut_section() {
        let own = list(false);
        assert!(own.stands_at("FARM_1.cfg", &PLACE, 25));
        assert_eq!(own.picked(), ["farm_1.cfg"]);
        assert!(!own.stands_at("barn_0.cfg", &PLACE, 25));
    }

    #[test]
    fn several_files_are_chosen_with_shift_and_with_ctrl() {
        let own = list(true);
        own.press(26 + 3, &PLACE, 25, false).unwrap();
        assert_eq!(own.picked(), ["mill_0.cfg"]);
        own.adds(2 * 26 + 3, &PLACE, 25, false);
        // The farm is not opened: its row stands for all of it.
        let farm = ["farm_0.cfg", "farm_1.cfg", "farm_2.cfg"];
        assert_eq!(own.picked(), [&farm[..], &["mill_0.cfg"]].concat());
        assert_eq!(own.several(), ["farm_0.cfg", "mill_0.cfg"]);
        // One is left: it is the chosen one, as after a click on it.
        let left = own.adds(26 + 3, &PLACE, 25, false).unwrap();
        assert_eq!((left.file.as_str(), own.several().len()), ("farm_0.cfg", 0));
        assert_eq!(own.picked(), farm);
        assert_eq!(own.adds(26 + 3, &PLACE, 25, true), None);
        assert_eq!(own.picked().len(), 4);
        own.press(26 + 3, &PLACE, 25, false).unwrap();
        assert_eq!(own.adds(26 + 3, &PLACE, 25, false), None); // the only one, taken away
        assert!(own.picked().is_empty());
        own.press(26 + 3, &PLACE, 25, false).unwrap();
        assert_eq!(own.picked(), ["mill_0.cfg"]);
    }

    #[test]
    fn a_title_stands_for_its_section_and_turns_once() {
        let own = list(false);
        own.press(3, &PLACE, 25, false);
        own.press(3, &PLACE, 25, true); // the second press of two
        assert_eq!(own.rows.borrow().len(), 4);
        assert_eq!(own.picked().len(), 4);
    }

    #[test]
    fn left_and_right_go_out_and_in() {
        let own = list(true);
        let key = |key| own.key(key, &PLACE, 25);
        assert_eq!(key(0x27), (false, None)); // nothing is chosen
        own.press(2 * 26 + 3, &PLACE, 25, false).unwrap();
        assert_eq!(key(0x27), (true, None)); // opens the farm
        assert_eq!(key(0x27).1.unwrap().file, "farm_1.cfg");
        assert_eq!(own.chosen.get(), Some(3));
        key(0x25);
        assert_eq!(own.chosen.get(), Some(2));
        assert_eq!(key(0x25), (true, None)); // shuts it
        key(0x25);
        assert_eq!(own.chosen.get(), Some(0));
    }

    #[test]
    fn without_sections_each_file_is_a_row() {
        let own = list(false);
        own.flat.set(true);
        own.lay();
        assert_eq!(own.rows.borrow().len(), 5);
        assert!(own.stands_at("farm_0.cfg", &PLACE, 25));
        assert_eq!(own.picked(), ["farm_0.cfg"]);
        own.press(3, &PLACE, 25, false).unwrap(); // the mill, and with it the first of the farm
        own.adds(26 + 3, &PLACE, 25, false);
        assert_eq!(own.picked(), ["farm_0.cfg", "mill_0.cfg"]);
    }

    #[test]
    fn shift_and_an_arrow_or_the_mouse_choose_more() {
        let own = list(true);
        own.press(26 + 3, &PLACE, 25, false).unwrap(); // the mill, and under it the farm
        assert!(own.extends(1, &PLACE, 25));
        assert_eq!(own.several(), ["farm_0.cfg", "mill_0.cfg"]);
        assert!(own.extends(-1, &PLACE, 25));
        assert_eq!(own.several(), ["mill_0.cfg"]);
        assert!(!own.drags(26 + 5, &PLACE, 25));
        assert!(own.drags(2 * 26 + 5, &PLACE, 25));
        assert_eq!(own.picked().len(), 4);
    }

    #[test]
    fn a_title_among_several_stands_for_its_section() {
        let own = list(true); // the title of Food, the mill, the farm, the title of the others
        let all = own.leads.borrow().iter().map(|own| own.files.len()).sum::<usize>();
        own.press(26 + 3, &PLACE, 25, false).unwrap();
        assert!(own.extends(1, &PLACE, 25) && own.extends(1, &PLACE, 25));
        assert_eq!(own.picked().len(), all); // the others are shut, and none is left out
        assert_eq!(own.several().len(), own.leads.borrow().len());
        // With the title of what is chosen already each file is there once.
        assert!(own.drags(3, &PLACE, 25));
        assert_eq!(own.picked().len(), 4);
        // The right button on one of them, a title too, leaves all of them chosen.
        assert!([3, 26 + 3].iter().all(|y| own.has_several_at(*y, &PLACE, 25)));
        assert!(!own.has_several_at(2 * 26 + 3, &PLACE, 25));
        assert_eq!(own.goes_to(3, &PLACE, 25).unwrap().file, "mill_0.cfg");
        assert_eq!(own.picked().len(), 4);
        assert!(own.goes_to(3 * 26 + 3, &PLACE, 25).is_none()); // it is shut
        // Shift and the arrows there and back: the title alone, which has a menu of its own.
        own.section_at(3, &PLACE, 25).unwrap();
        assert!(own.extends(1, &PLACE, 25) && own.has_several_at(3, &PLACE, 25));
        assert!(own.extends(-1, &PLACE, 25) && !own.has_several_at(3, &PLACE, 25));
        // Ctrl takes a title in and out too.
        own.press(26 + 3, &PLACE, 25, false).unwrap();
        own.adds(3 * 26 + 3, &PLACE, 25, false);
        assert_eq!(own.picked().len(), all - 3);
        assert_eq!(own.adds(3 * 26 + 3, &PLACE, 25, false).unwrap().file, "mill_0.cfg");
    }

    #[test]
    fn what_was_opened_from_elsewhere_is_the_chosen_one() {
        let own = list(true);
        own.press(26 + 3, &PLACE, 25, false).unwrap();
        assert!(!own.marks("mill_0.cfg"));
        assert!(own.marks("farm_0.cfg"));
        assert_eq!(own.chosen.get(), Some(2));
        assert!(own.marks("barn_0.cfg")); // not in the list: then nothing is chosen
        assert!(own.picked().is_empty());
    }

    #[test]
    fn numbers_have_commas() {
        assert_eq!(
            [thousands(7), thousands(6444), thousands(1_234_567)],
            ["7", "6,444", "1,234,567"]
        );
    }
}
