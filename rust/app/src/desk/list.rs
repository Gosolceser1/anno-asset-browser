//! The list of all that is in a game: sections, in them the things, and under each its files.
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use super::build_menu::{self, Branch, What};
use super::icons::Icons;
use super::leads::{self, Lead, OTHERS};
use super::look::Font;
use super::part::{Brush, Side, inner};
use crate::shelf::Shelf;
use crate::system::*;

const ICON: i32 = 16;
const ICONS: i32 = ICON + 6; // the column that they stand in

/// Keep the original pointer position even if opening an asset moves the rows underneath it.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Pull {
    #[default]
    Idle,
    Pressed {
        y: i32,
        tolerance: u32,
    },
    Dragging,
}

impl Pull {
    pub fn moved(self, y: i32, held: bool) -> Self {
        if !held {
            return Self::Idle;
        }
        match self {
            Self::Pressed { y: start, tolerance } if y.abs_diff(start) > tolerance => {
                Self::Dragging
            }
            _ => self,
        }
    }

    pub fn scrolls(self, captured: bool, held: bool) -> bool {
        self == Self::Dragging && captured && held
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Row {
    /// The first of its leads.
    Section(usize),
    Lead(usize),
    File(usize, usize),
    /// Of the build menu.
    Branch(usize),
}

/// Rows; a search with more answers opens none by itself.
const MANY: usize = 1_000;
/// Before the name of a section among the files that are chosen, or the key of a row of the build
/// menu without a file: no path begins so.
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
    /// The build menu, in place of the leads.
    tree: RefCell<Option<Vec<Branch>>>,
    rows: RefCell<Vec<Row>>,
    /// The sections that are shut, and the first files of things that show all of theirs.
    shut: RefCell<HashSet<String>>,
    /// Those, and the rows of the build menu that show what is under them.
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
    /// The row of the build menu that was chosen last; its icons show what stands around it.
    stands: Cell<Option<usize>>,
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
        self.tree.take();
        self.begins();
    }

    /// The build menu is listed from now on; *asked*: these answer to a search.
    pub fn takes_menu(&self, tree: Vec<Branch>, asked: bool) {
        // One way to look at the region is open, and of a chain who delivers. A search opens all.
        let is_open = |own: &(usize, &Branch)| asked || own.0 == 0 || own.1.is_open_first();
        let open = tree.iter().enumerate().filter(is_open).map(|own| own.1.key.clone());
        *self.open.borrow_mut() = open.collect();
        *self.leads.borrow_mut() = Arc::default();
        *self.tree.borrow_mut() = Some(tree);
        self.begins();
    }

    /// The build menu as it is listed.
    pub fn menu(&self) -> std::cell::Ref<'_, Option<Vec<Branch>>> {
        self.tree.borrow()
    }

    pub fn stands(&self) -> Option<usize> {
        self.stands.get()
    }

    /// Choose that row of the build menu, with all that it stands in opened.
    pub fn goes_in(&self, to: usize) -> Option<Chosen> {
        {
            let tree = self.tree.borrow();
            let mut open = self.open.borrow_mut();
            let all = tree.as_deref()?.iter().enumerate().take(to);
            let above = all.filter(|own| own.1.ends > to);
            open.extend(above.map(|own| own.1.key.clone()));
        }
        self.several.take();
        self.lay();
        let is_it = |own: &Row| *own == Row::Branch(to);
        let at = self.rows.borrow().iter().position(is_it)?;
        self.chooses(at)
    }

    fn begins(&self) {
        self.stands.set(None);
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
        let tree = self.tree.borrow();
        if let Some(tree) = tree.as_deref() {
            let (mut rows, mut at) = (Vec::new(), 0);
            while let Some(own) = tree.get(at) {
                rows.push(Row::Branch(at));
                at = if open.contains(&own.key) { at + 1 } else { own.ends };
            }
            // Of what is folded away the last row before it is what it stands in.
            let last = match before {
                Some(Row::Branch(at)) => {
                    let is_before = |own: &Row| matches!(*own, Row::Branch(own) if own <= at);
                    rows.iter().rposition(is_before)
                }
                _ => None,
            };
            self.chosen.set(last);
            *self.rows.borrow_mut() = rows;
            return;
        }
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
                Row::Branch(_) => None,
            })
        }));
        *self.rows.borrow_mut() = rows;
    }

    /// All that it holds, each once, also what is folded away.
    pub fn files(&self) -> Vec<String> {
        let (leads, mut seen) = (self.leads.borrow(), HashSet::new());
        let tree = self.tree.borrow();
        let built = tree.iter().flatten().filter_map(|own| own.file.as_ref());
        let all = leads.iter().flat_map(|own| &own.files).chain(built);
        all.filter(|own| seen.insert(own.as_str())).cloned().collect()
    }

    pub fn is_empty(&self) -> bool {
        self.leads.borrow().is_empty() && self.tree.borrow().as_ref().is_none_or(Vec::is_empty)
    }

    /// Whether the build menu is listed.
    pub fn is_menu(&self) -> bool {
        self.tree.borrow().is_some()
    }

    /// The chosen row of the build menu when it names no file: its number and its name.
    pub fn pulled(&self) -> Option<(i64, String)> {
        let (tree, rows) = (self.tree.borrow(), self.rows.borrow());
        let Some(&Row::Branch(at)) = rows.get(self.chosen.get()?) else { return None };
        let own = tree.as_ref()?.get(at)?;
        own.has_no_model().then(|| (own.guid, own.name.clone()))
    }

    /// Why nothing opens for the chosen row of the build menu; None: something does, or it is
    /// a title.
    pub fn why_not(&self) -> Option<String> {
        let (tree, rows) = (self.tree.borrow(), self.rows.borrow());
        let Some(&Row::Branch(at)) = rows.get(self.chosen.get()?) else { return None };
        let own = tree.as_ref()?.get(at)?;
        own.has_no_model().then(|| format!("{}: Use Scene > Build mode to place streets", own.name))
    }

    /// The rows that are seen, as they are written.
    pub fn told(&self, place: &Rect, line: i32) -> Vec<String> {
        let (tree, leads) = (self.tree.borrow(), self.leads.borrow());
        let (rows, open) = (self.rows.borrow(), self.open.borrow());
        let of = |row: &Row| match (*row, tree.as_ref()) {
            (Row::Branch(at), Some(tree)) => {
                let own = &tree[at];
                let text = written(own, tree, at, open.contains(&own.key));
                format!("{}{text}", "  ".repeat(own.depth))
            }
            (Row::Section(at), _) => leads[at].section.clone(),
            (Row::Lead(at), _) => format!("  {}", leads[at].name),
            (Row::File(at, file), _) => format!("    {}", leads[at].files[file]),
            (Row::Branch(_), None) => String::new(),
        };
        rows.iter().skip(self.first.get()).take(self.fits(place, line)).map(of).collect()
    }

    /// "6,444 assets · 9,120 files"
    pub fn counted(&self) -> String {
        if let Some(tree) = self.tree.borrow().as_deref().filter(|own| !own.is_empty()) {
            return build_menu::counted(tree);
        }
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
            Row::Branch(at) => {
                self.stands.set(Some(at));
                let tree = self.tree.borrow();
                let own = tree.as_ref()?.get(at)?;
                let file = own.file.clone()?;
                let lead = Lead {
                    name: own.name.clone(),
                    files: vec![file.clone()],
                    icon: own.icon.clone(),
                    guid: Some(own.guid),
                    ..Lead::default()
                };
                return Some(Chosen { lead, file });
            }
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

    /// The answer to a search for *asked* that is meant, for as long as they are not too many to
    /// mean one of them: a thing of just that name before one that has it in its name, of those
    /// what a player builds first (*places*), else the first of the list.
    pub fn chooses_first(&self, asked: &str, places: &HashMap<i64, usize>) -> Option<Chosen> {
        let first = {
            let rows = self.rows.borrow();
            let is_meant = rows.len() <= MANY && self.chosen.get().is_none();
            let is_thing = |at: &usize| match rows[*at] {
                Row::Section(_) => false,
                Row::Branch(_) => self.file_of(*at).is_some(),
                _ => true,
            };
            let (leads, asked) = (self.leads.borrow(), asked.trim().to_lowercase());
            let nearness = |at: &usize| {
                let Row::Lead(own) = rows[*at] else { return (0, 0) };
                let name = leads[own].name.to_lowercase();
                let far = if name == asked { 0 } else { 2 - usize::from(name.contains(&asked)) };
                let place = leads[own].guid.and_then(|own| places.get(&own));
                (far, place.copied().unwrap_or(usize::MAX))
            };
            // Of several that are equally near the first one.
            (0..rows.len()).filter(is_thing).min_by_key(nearness).filter(|_| is_meant)
        };
        self.chooses(first?)
    }

    /// Open or shut the section or the thing in that row; whether it could.
    fn turns(&self, at: usize, to: Option<bool>) -> bool {
        let row = self.rows.borrow().get(at).copied();
        {
            let (leads, tree) = (self.leads.borrow(), self.tree.borrow());
            let (name, mut own, is_open) = match row {
                Some(Row::Branch(at)) => {
                    let of = tree.as_ref().map(|own| &own[at]).filter(|own| own.has_rows(at));
                    let Some(of) = of else { return false };
                    let own = self.open.borrow_mut();
                    let is_open = own.contains(&of.key);
                    (&of.key, own, is_open)
                }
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
            Row::Branch(at) => self.tree.borrow().as_ref()?.get(at)?.file.clone(),
        }
    }

    /// What stands for that row among several: its file, or its section when it is a title.
    fn key_of(&self, at: usize) -> Option<String> {
        match self.rows.borrow().get(at)? {
            Row::Section(lead) => Some(format!("{TITLE}{}", self.leads.borrow()[*lead].section)),
            Row::Branch(at) => {
                let tree = self.tree.borrow();
                let own = tree.as_ref()?.get(*at)?;
                Some(own.file.clone().unwrap_or_else(|| format!("{TITLE}{}", own.key)))
            }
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
        let is_title = |at| self.is_title(at);
        let at = self.row_at(y, place, line);
        let at = if is_title(at) { at + 1 } else { at };
        if is_title(at) || at >= self.rows.borrow().len() { None } else { self.chooses(at) }
    }

    /// A press on the sign before a thing of several files, as wide as *sign*: opens or shuts it,
    /// and nothing else is chosen for that. Whether there was one.
    pub fn turns_at(&self, at: Point, place: &Rect, line: i32, sign: i32, is_twice: bool) -> bool {
        let row = self.row_at(at.y, place, line);
        let depth = match self.rows.borrow().get(row) {
            Some(&Row::Branch(own)) => self.tree.borrow().as_ref().map_or(0, |all| all[own].depth),
            _ => 0,
        };
        let left = place.left + ICONS + depth as i32 * sign - self.across.get();
        let is_sign = (self.is_menu() || !self.flat.get())
            && (left.max(place.left + ICONS)..left + sign).contains(&at.x)
            && match self.rows.borrow().get(row) {
                Some(&Row::Lead(own)) => self.leads.borrow()[own].files.len() > 1,
                // Of one without a file the whole row does that.
                Some(&Row::Branch(own)) => self.tree.borrow().as_ref().is_some_and(|all| {
                    let of = &all[own];
                    (of.file.is_some() || of.has_no_model()) && of.has_rows(own)
                }),
                _ => false,
            };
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
        let is_shut = match self.rows.borrow().get(at).copied()? {
            Row::Section(lead) => self.shut.borrow().contains(&self.leads.borrow()[lead].section),
            Row::Branch(own) if self.is_title(at) => {
                let tree = self.tree.borrow();
                let of = tree.as_ref()?.get(own).filter(|of| of.has_rows(own))?;
                !self.open.borrow().contains(&of.key)
            }
            _ => return None,
        };
        self.several.take();
        self.chosen.set(Some(at));
        Some(is_shut)
    }

    /// Whether nothing opens for the row *at*: it holds others, or it is a building without a file.
    fn is_title(&self, at: usize) -> bool {
        match self.rows.borrow().get(at) {
            Some(Row::Section(_)) => true,
            Some(Row::Branch(_)) => self.file_of(at).is_none(),
            _ => false,
        }
    }

    fn is_street(&self, at: usize) -> bool {
        let (tree, rows) = (self.tree.borrow(), self.rows.borrow());
        let own = match (rows.get(at), tree.as_ref()) {
            (Some(&Row::Branch(own)), Some(all)) => all.get(own),
            _ => None,
        };
        own.is_some_and(Branch::has_no_model)
    }

    /// The files of that row of the build menu and of all that is under it.
    fn under(&self, key: &str) -> Vec<String> {
        let tree = self.tree.borrow();
        let all = tree.as_deref().unwrap_or_default();
        let at = all.iter().position(|own| own.key == key);
        let own = at.map_or(&[][..], |at| &all[at..all[at].ends]);
        own.iter().filter_map(|own| own.file.clone()).collect()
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
            Some(key) if self.is_menu() => self.under(key),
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
                if self.is_menu() {
                    return own
                        .strip_prefix(TITLE)
                        .map_or(vec![own.clone()], |own| self.under(own));
                }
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
            Some(&Row::Branch(own)) => {
                let tree = self.tree.borrow();
                let Some(own) = tree.as_ref().and_then(|all| all.get(own)) else {
                    return Vec::new();
                };
                let mut seen = HashSet::new();
                let all = own.file.clone().map_or_else(|| self.under(&own.key), |own| vec![own]);
                all.into_iter().filter(|own| seen.insert(own.clone())).collect()
            }
        }
    }

    /// A press at that height of the *place*.
    pub fn press(&self, y: i32, place: &Rect, line: i32, is_twice: bool) -> Option<Chosen> {
        let at = self.row_at(y, place, line);
        self.several.take();
        self.rows.borrow().get(at)?;
        // The first press turned a title already, and with it another row can be there now.
        // A street with rows under it is chosen as a building is: its sign turns it.
        let is_title = self.is_title(at) && !self.is_street(at);
        if is_twice && (is_title || self.chosen.get() != Some(at)) {
            return None;
        }
        if is_title || is_twice {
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
            (Row::Branch(of), &Row::Branch(own)) => {
                let tree = self.tree.borrow();
                tree.as_ref().is_some_and(|all| (own + 1..all[own].ends).contains(&of))
            }
            _ => false,
        };
        if !into {
            return rows[..at.min(rows.len())].iter().rposition(holds);
        }
        let within = match (rows.get(at)?, rows.get(at + 1)?) {
            (Row::Section(_), Row::Lead(_)) => true,
            (Row::Lead(of), Row::File(own, _)) => of == own,
            (&Row::Branch(of), &Row::Branch(own)) => {
                let tree = self.tree.borrow();
                tree.as_ref().is_some_and(|all| (of + 1..all[of].ends).contains(&own))
            }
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
        let (tree, step) = (self.tree.borrow(), letters.wide("▸ ", Font::Usual));
        let high = letters.line + 1;
        SaveDC(on.device);
        IntersectClipRect(on.device, place.left, place.top, place.right, place.bottom);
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
                Row::Branch(_) => self.key_of(at).is_some_and(|own| is_one(&own)),
            };
            // The sign of a row of the build menu has a column of its own, so that the names stand
            // alike: an arrow is drawn wider than Windows measures it.
            let (mut aside, mut sign) = (0, None);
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
                Row::Branch(number) => {
                    let Some(tree) = tree.as_deref() else { continue };
                    let own = &tree[number];
                    aside = own.depth as i32 * step;
                    let text = written(own, tree, number, self.open.borrow().contains(&own.key));
                    let (mark, text) = text.split_once(' ').unwrap_or(("", &text));
                    sign = Some((aside, mark.to_owned()));
                    let text = text.to_owned();
                    aside += step * 3 / 2;
                    if let Some(shelf) = shelf
                        && let Some(icon) = icons.give(shelf, &own.icon, ICON)
                    {
                        let own = Rect { left: place.left, right: place.left + ICONS, ..row_place };
                        icon.draw(on.device, own);
                    }
                    let color = match own.is {
                        What::Title => {
                            on.fill(row_place, theme.section[1]);
                            theme.section[0]
                        }
                        What::Category | What::Chain => theme.text,
                        _ if own.file.is_none() => theme.soft,
                        _ => theme.named,
                    };
                    (text, color)
                }
            };
            if is_chosen {
                on.fill(row_place, theme.chosen);
            }
            let color = if is_chosen { theme.text } else { color };
            let wide = letters.wide(&text, Font::Usual) + aside;
            let room = row_place.right - row_place.left;
            beyond = beyond.max(wide - room + 6);
            // Of a long path the end is worth more; whoever moves the list sees all of it.
            let is_cut =
                self.paths.get() && !self.is_menu() && self.across.get() == 0 && wide > room;
            let measures = |own: &str| letters.wide(own, Font::Usual);
            let text = if is_cut { ending(&text, room, measures) } else { text };
            // Not over the pictures of the things.
            let slid = Rect { left: row_place.left + aside - self.across.get(), ..row_place };
            SaveDC(on.device);
            IntersectClipRect(on.device, row_place.left, top, place.right, row_place.bottom);
            on.text(&text, slid, Font::Usual, color, Side::Left);
            if let Some((aside, sign)) = sign {
                let own = Rect { left: row_place.left + aside - self.across.get(), ..row_place };
                on.text(&sign, own, Font::Usual, color, Side::Left);
            }
            RestoreDC(on.device, -1);
        }
        self.beyond.set(beyond.max(self.across.get()));
        RestoreDC(on.device, -1);
    }
}

/// The row number *at* of the build menu, without its distance from the edge.
fn written(own: &Branch, all: &[Branch], at: usize, is_open: bool) -> String {
    let sign = match own.has_rows(at) {
        true if is_open => "▾",
        true => "▸",
        false => "·",
    };
    let within = all[at + 1..own.ends].iter().filter(|under| under.depth == own.depth + 1).count();
    match own.is {
        What::Title | What::Category => format!("{sign} {}  · {within}", own.name),
        What::Chain => format!("{sign} {}  · chain", own.name),
        What::Helper => format!("{sign} {}  · helps", own.name),
        What::Building if own.file.is_none() => format!("{sign} {}  · no model", own.name),
        What::Building => format!("{sign} {}", own.name),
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
    fn a_click_at_a_group_boundary_is_not_a_range_after_the_list_moves() {
        let own = List::default();
        let group = |name, n| lead(name, "Common files", n);
        own.takes(
            Arc::new(vec![
                group("Topaz Mosaic", 28),
                group("Verdant Winds Mosaic", 22),
                group("Wet Mud", 21),
            ]),
            true,
        );
        let y = 3 * 26;
        let click = || own.press(y, &PLACE, 25, false).unwrap();
        let moved = Rect { top: 52, ..PLACE };
        // Before the guard a stationary pointer after a layout shift selected all three.
        click();
        assert!(own.drags(y, &moved, 25));
        assert_eq!(own.picked().len(), 71);
        click();
        let press = Pull::Pressed { y, tolerance: 4 };
        for (at, place) in [(y - 1, &PLACE), (y, &moved)] {
            if press.moved(at, true) == Pull::Dragging {
                own.drags(at, place, 25);
            }
            assert_eq!(own.picked().len(), 21);
        }
        assert_eq!(press.moved(26, true), Pull::Dragging);
        assert!(own.drags(26, &PLACE, 25));
        assert_eq!(own.picked().len(), 71);
        click();
        own.adds(52, &PLACE, 25, false);
        assert_eq!(own.picked().len(), 43);
        click();
        own.adds(26, &PLACE, 25, true);
        assert_eq!(own.picked().len(), 71);
    }

    #[test]
    fn pressing_below_a_heading_does_not_select_the_whole_section_on_jitter() {
        let own = List::default();
        own.takes(
            Arc::new(vec![
                lead("Wet Mud", "Ground", 21),
                lead("Noria", "Infrastructure Building", 2),
                lead("Bridge", "Infrastructure Building", 3),
            ]),
            true,
        );
        let y = 3 * 26;
        own.press(y, &PLACE, 25, false).unwrap();
        let pull = Pull::Pressed { y, tolerance: 4 };
        assert_eq!(pull.moved(y - 1, true), pull);
        assert_eq!(own.picked().len(), 2);
        assert_eq!(pull.moved(26, true), Pull::Dragging);
        assert!(own.drags(26, &PLACE, 25));
        assert_eq!(own.picked().len(), 26);
    }

    #[test]
    fn queued_scroll_ticks_require_a_captured_drag_with_the_button_still_down() {
        let press = Pull::Pressed { y: 80, tolerance: 4 };
        assert!(!press.scrolls(true, true));
        let drag = press.moved(10, true);
        assert!(drag.scrolls(true, true));
        assert!(!drag.scrolls(false, true));
        assert!(!drag.scrolls(true, false));
        assert_eq!(drag.moved(80, true), Pull::Dragging);
        let released = drag.moved(10, false);
        assert_eq!(released, Pull::Idle);
        assert!(!released.scrolls(true, true));
        assert_eq!(released.moved(80, true), Pull::Idle);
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
    fn a_search_opens_what_the_player_builds() {
        let all = [("Farm", "Creative", 7), ("Farm", "Production", 5), ("Farm Field", "Area", 6)];
        let all = all.map(|own| Lead { guid: Some(own.2), ..lead(own.0, own.1, 1) });
        let first = |asked: &str, places: &[(i64, usize)]| {
            let own = List::default();
            own.takes(Arc::new(all.clone().into()), true);
            own.chooses_first(asked, &places.iter().copied().collect()).unwrap().lead.guid
        };
        assert_eq!(first("farm", &[]), Some(7)); // the menu is not known: the first
        assert_eq!(first("farm ", &[(7, 9), (5, 3), (6, 1)]), Some(5));
        assert_eq!(first("farm f", &[(5, 3)]), Some(6)); // only that has it in its name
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

    /// "By tier" is open: Farmers in it is not.
    fn menu(asked: bool) -> List {
        let own = List::default();
        own.takes_menu(build_menu::tests::small(), asked);
        own
    }

    #[test]
    fn the_build_menu_opens_row_by_row() {
        let own = menu(false);
        let at = |row: i32| row * 26 + 3;
        assert_eq!(own.told(&PLACE, 25), ["▾ By tier  · 1", "  ▸ Farmers  · 3"]);
        assert_eq!(own.press(at(1), &PLACE, 25, false), None);
        assert_eq!(own.press(at(3), &PLACE, 25, false), None); // the chain
        let all = [
            "▾ By tier  · 1",
            "  ▾ Farmers  · 3",
            "    · Road  · no model",
            "    ▾ Bread  · chain",
            "      ▾ Bakery",
            "        ▾ Mill",
            "          · Farm",
            "      · Silo  · helps",
            "    ▸ Harbour  · 1",
        ];
        assert_eq!(own.told(&PLACE, 25), all);
        assert_eq!(own.picked().len(), 4); // the chain stands for all of it
        let mill = own.press(at(5), &PLACE, 25, false).unwrap();
        assert_eq!((mill.lead.name.as_str(), mill.file.as_str()), ("Mill", "data/Mill.cfg"));
        assert_eq!((own.picked(), own.why_not()), (vec!["data/Mill.cfg".into()], None));
        // One without a file says so and opens nothing.
        assert_eq!(own.press(at(2), &PLACE, 25, false), None);
        assert!(
            own.why_not().unwrap().starts_with("Road: Use Scene > Build mode to place streets")
        );
        assert!(own.picked().is_empty() && own.section_at(at(2), &PLACE, 25).is_none());
        assert_eq!(own.counted(), "6 buildings · 1 chain");
    }

    #[test]
    fn a_street_with_rows_under_it_is_chosen_and_its_sign_turns_it() {
        let own = List::default();
        let mut all = build_menu::tests::small();
        let mill = all.iter().position(|own| own.name == "Mill").unwrap();
        all[mill].file = None; // as the railway in the chain of the oil
        own.takes_menu(all, true);
        let at = |row: usize| row as i32 * 26 + 3;
        let count = own.rows.borrow().len();
        assert_eq!(own.press(at(mill), &PLACE, 25, false), None);
        assert_eq!(own.pulled(), Some((4, "Mill".into())));
        assert_eq!(own.rows.borrow().len(), count, "it stays open");
        assert_eq!(own.press(at(mill), &PLACE, 25, true), None);
        assert_eq!(own.rows.borrow().len(), count - 1, "a double click shuts it");
    }

    #[test]
    fn an_icon_opens_all_that_its_row_stands_in() {
        let own = menu(false);
        let all = own.menu().clone().unwrap();
        let mill = all.iter().position(|own| own.name == "Mill").unwrap();
        assert_eq!(own.stands(), None);
        assert_eq!(own.goes_in(mill).unwrap().file, "data/Mill.cfg");
        assert_eq!((own.stands(), own.file().as_deref()), (Some(mill), Some("data/Mill.cfg")));
        // One without a file is chosen as well, and says why nothing opens.
        let road = all.iter().position(|own| own.name == "Road").unwrap();
        assert_eq!(own.goes_in(road), None);
        assert!(own.stands() == Some(road) && own.why_not().is_some());
        assert_eq!(own.goes_in(99), None);
    }

    #[test]
    fn the_build_menu_goes_by_its_signs_and_keys() {
        let own = menu(true);
        assert_eq!(own.rows.borrow().len(), 10); // a search opens all
        assert_eq!(own.chooses_first("", &HashMap::new()).unwrap().file, "data/Bakery.cfg");
        let key = |key| own.key(key, &PLACE, 25);
        assert_eq!(key(0x27).1.unwrap().lead.name, "Mill"); // Right: it is open, so into it
        assert_eq!(key(0x25), (true, None)); // Left shuts it
        assert_eq!(own.rows.borrow().len(), 9);
        assert_eq!(key(0x25).1.unwrap().lead.name, "Bakery"); // and again: what it stands in
        // The sign of the bakery, three steps from the edge; the mill was chosen and goes away.
        let on_sign = Point { x: ICONS + 3 * 14 + 4, y: 4 * 26 + 3 };
        assert!(!own.turns_at(Point { x: ICONS + 4, ..on_sign }, &PLACE, 25, 14, false));
        own.press(5 * 26 + 3, &PLACE, 25, false).unwrap();
        assert!(own.turns_at(on_sign, &PLACE, 25, 14, false));
        assert_eq!(own.picked(), ["data/Bakery.cfg"]);
        assert_eq!(own.section_at(3 * 26 + 3, &PLACE, 25), Some(false));
        own.turns_section();
        assert_eq!(own.rows.borrow().len(), 6);
    }

    #[test]
    fn several_of_the_build_menu_are_chosen_each_once() {
        let own = menu(true);
        own.press(5 * 26 + 3, &PLACE, 25, false).unwrap(); // the mill
        own.adds(3 * 26 + 3, &PLACE, 25, false); // and the chain that it is in
        assert_eq!(own.picked().len(), 4);
        assert_eq!(own.several().len(), 4);
        // The list of all assets again: nothing of the menu is left.
        own.takes(Arc::new(vec![lead("mill", "Food", 1)]), true);
        assert!(!own.is_menu() && own.picked().is_empty());
        assert_eq!(own.counted(), "1 asset · 1 file");
    }

    #[test]
    fn numbers_have_commas() {
        assert_eq!(
            [thousands(7), thousands(6444), thousands(1_234_567)],
            ["7", "6,444", "1,234,567"]
        );
    }
}
