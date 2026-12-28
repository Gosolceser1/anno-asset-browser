//! The list of all parts and materials beside the picture, and what is known of the chosen one:
//! app/outliner_panel.py.
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use super::does::Does;
use super::fields::Field;
use super::list::thousands;
use super::look::{Font, Letters, Theme};
use super::part::{Kind, Part, Side, inner};
use anno_files::markers::Markers;
use anno_files::scene::Stand;

use crate::choice::{self, Picked};
use crate::system::Rect;
use crate::titles::{Group, Row as Material};

/// The least lines of the list and of the facts, and how what is left is shared (the weights).
const LINES: [i32; 2] = [10, 11];
const SHARES: [i32; 2] = [3, 2];
const STEP: i32 = 20; // how far a row stands in under the one that holds it
const EYE: i32 = 26;
const FACT_LETTERS: i32 = 36;
const MARKERS: &str = "Gameplay markers";
const SOUGHT: &str = "gameplay markers (ifo)"; // what is typed for all of them
const HINT: &str = "Click a part in the view or the list.";

/// A file, or one of the materials in it. A file with only one material is that material.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Row {
    /// One of a scene, that holds files.
    Object(usize),
    File(usize),
    Material(usize, usize),
    /// The boxes of the .ifo, and one of them.
    Markers,
    Marker(usize),
}

#[derive(Default)]
pub struct Outline {
    groups: RefCell<Arc<Vec<Group>>>,
    markers: RefCell<Arc<Markers>>,
    /// The objects of a scene, and those of them that are shut.
    stands: RefCell<Arc<Vec<Stand>>>,
    shut: RefCell<HashSet<usize>>,
    /// The picture shows them.
    has_markers: Cell<bool>,
    are_open: Cell<bool>,
    /// The row of them that is chosen.
    marked: Cell<Option<Row>>,
    rows: RefCell<Vec<Row>>,
    open: RefCell<HashSet<usize>>,
    /// The file that is chosen here; a material is chosen in the picture.
    file: Cell<Option<usize>>,
    chosen: Cell<Option<usize>>,
    /// Some(true): most triangles first, Some(false): by name.
    sorted: Cell<Option<bool>>,
    pub has_all: Cell<bool>,
    query: RefCell<String>,
    first: Cell<usize>,
    fits: Cell<usize>,
    /// Keys go to it: it was the last thing that was pressed.
    pub has_keys: Cell<bool>,
    facts_place: Cell<Rect>,
}

impl Outline {
    /// It is about these parts now; whether they are others than before.
    pub fn follows(
        &self,
        groups: &Arc<Vec<Group>>,
        markers: &Arc<Markers>,
        stands: &Arc<Vec<Stand>>,
    ) -> bool {
        if Arc::ptr_eq(&self.groups.borrow(), groups) {
            return false;
        }
        self.groups.replace(Arc::clone(groups));
        self.markers.replace(Arc::clone(markers));
        self.stands.replace(Arc::clone(stands));
        self.shut.take();
        self.marked.set(None);
        self.first.set(0);
        self.file.set(None);
        self.asks(String::new());
        true
    }

    /// Only what has that in its name, its file or its shader.
    pub fn asks(&self, query: String) {
        let query = query.trim().to_lowercase();
        let groups = self.groups.borrow();
        let open = if query.is_empty() { 0 } else { groups.len() };
        self.open.replace((0..open).collect());
        drop(groups);
        self.are_open.set(!query.is_empty());
        if !query.is_empty() {
            self.shut.take(); // what is found is to be seen
        }
        self.query.replace(query);
        self.lay_rows();
    }

    fn is_sought(&self, group: &Group, own: &Material) -> bool {
        let query = self.query.borrow();
        let shader = own.facts.iter().find(|own| own.0 == "Shader").map_or("", |own| &own.1);
        query.is_empty()
            || [&group.title, &group.path, &own.name, &own.label, shader]
                .iter()
                .any(|own| own.to_lowercase().contains(query.as_str()))
    }

    /// The materials of that file that are listed.
    fn sought(&self, file: usize) -> Vec<usize> {
        let groups = self.groups.borrow();
        let group = &groups[file];
        (0..group.rows.len()).filter(|&own| self.is_sought(group, &group.rows[own])).collect()
    }

    /// The boxes of the .ifo that are listed.
    fn sought_markers(&self) -> Vec<usize> {
        let (query, markers) = (self.query.borrow(), self.markers.borrow());
        let holds = |own: &str| own.to_lowercase().contains(query.as_str());
        let is_all = SOUGHT.contains(query.as_str());
        let own = markers.boxes.iter().enumerate();
        own.filter(|(_, own)| is_all || holds(&own.name) || holds(own.kind))
            .map(|own| own.0)
            .collect()
    }

    fn lay_rows(&self) {
        let groups = self.groups.borrow();
        let sorts = |rows: &mut Vec<usize>,
                     many: &dyn Fn(usize) -> usize,
                     name: &dyn Fn(usize) -> String| {
            match self.sorted.get() {
                Some(true) => rows.sort_by_key(|&own| std::cmp::Reverse(many(own))),
                Some(false) => rows.sort_by_key(|&own| name(own)),
                None => {}
            }
        };
        let mut files: Vec<usize> = (0..groups.len()).collect();
        let name = |own: usize| groups[own].title.to_lowercase();
        sorts(&mut files, &|own| groups[own].triangles(), &name);
        // Objects stand in the order of the scene, files and materials as they are sorted.
        files.sort_by_key(|&own| groups[own].object);
        let is_scene = !self.stands.borrow().is_empty();
        let (mut rows, mut last) = (Vec::new(), None);
        for file in files {
            let object = groups[file].object;
            let group = &groups[file].rows;
            let mut own = self.sought(file);
            if own.is_empty() {
                continue;
            }
            if is_scene && last != Some(object) {
                rows.push(Row::Object(object));
                last = Some(object);
            }
            if is_scene && self.shut.borrow().contains(&object) {
                continue;
            }
            rows.push(Row::File(file));
            if group.len() > 1 && self.open.borrow().contains(&file) {
                sorts(&mut own, &|own| group[own].triangles, &|own| {
                    group[own].label.to_lowercase()
                });
                rows.extend(own.into_iter().map(|own| Row::Material(file, own)));
            }
        }
        let markers = self.sought_markers();
        if !markers.is_empty() {
            rows.push(Row::Markers);
            if self.are_open.get() {
                rows.extend(markers.into_iter().map(Row::Marker));
            }
        }
        self.rows.replace(rows);
        self.scroll(0);
    }

    /// Sort by the triangles or by the names; a second time as the model has them.
    pub fn sorts(&self, by_triangles: bool) {
        let to = (self.sorted.get() != Some(by_triangles)).then_some(by_triangles);
        self.sorted.set(to);
        self.lay_rows();
    }

    /// Open or shut the file in that row; whether it could.
    pub fn turns(&self, row: usize, to: Option<bool>) -> bool {
        let row = self.rows.borrow().get(row).copied();
        if row == Some(Row::Markers) && to != Some(self.are_open.get()) {
            self.are_open.set(!self.are_open.get());
            self.lay_rows();
            return true;
        }
        if let Some(Row::Object(own)) = row {
            let is_shut = self.shut.borrow().contains(&own);
            if to == Some(!is_shut) {
                return false;
            }
            if is_shut {
                self.shut.borrow_mut().remove(&own);
            } else {
                self.shut.borrow_mut().insert(own);
            }
            self.lay_rows();
            return true;
        }
        let Some(Row::File(file)) = row else { return false };
        let is_open = self.open.borrow().contains(&file);
        if self.groups.borrow()[file].rows.len() < 2 || to == Some(is_open) {
            return false;
        }
        if is_open {
            self.open.borrow_mut().remove(&file);
        } else {
            self.open.borrow_mut().insert(file);
        }
        self.lay_rows();
        true
    }

    fn numbers(&self, row: Row) -> Vec<usize> {
        let groups = self.groups.borrow();
        match row {
            Row::Markers | Row::Marker(_) => Vec::new(),
            Row::Object(own) => {
                let files = (0..groups.len()).filter(|&file| groups[file].object == own);
                files.flat_map(|own| self.numbers(Row::File(own))).collect()
            }
            Row::Material(file, own) => vec![groups[file].rows[own].number],
            Row::File(file) => {
                self.sought(file).into_iter().map(|own| groups[file].rows[own].number).collect()
            }
        }
    }

    /// The one material that this row is.
    fn material(&self, row: Row) -> Option<usize> {
        match row {
            Row::File(file) if self.groups.borrow()[file].rows.len() > 1 => None,
            Row::Object(_) => None,
            _ => self.numbers(row).first().copied(),
        }
    }

    /// That row is chosen: which material the picture has to choose then.
    pub fn chooses(&self, row: usize) -> Option<usize> {
        let row = *self.rows.borrow().get(row)?;
        let own = self.material(row);
        let is_other = matches!(row, Row::Object(_) | Row::Markers | Row::Marker(_));
        self.marked.set(is_other.then_some(row));
        self.file.set(match row {
            Row::File(file) if own.is_none() => Some(file),
            _ => None,
        });
        own
    }

    /// Whether that row is the one of all boxes of the .ifo, or which of them it is.
    pub fn marker(&self, row: usize) -> Option<Option<usize>> {
        match self.rows.borrow().get(row)? {
            Row::Markers => Some(None),
            Row::Marker(own) => Some(Some(*own)),
            _ => None,
        }
    }

    /// Whether the picture shows the boxes of the .ifo.
    pub fn sees_markers(&self, own: bool) {
        self.has_markers.set(own);
    }

    /// Another material was chosen in the picture: its row is to be seen.
    pub fn sees(&self, chosen: Option<usize>) {
        if self.chosen.replace(chosen) == chosen {
            return;
        }
        self.file.set(None);
        let Some(chosen) = chosen else { return };
        self.marked.set(None);
        let holds = |own: &Group| own.rows.iter().any(|own| own.number == chosen);
        let file = self.groups.borrow().iter().position(holds);
        if let Some(file) = file.filter(|&own| self.groups.borrow()[own].rows.len() > 1) {
            self.open.borrow_mut().insert(file);
            self.lay_rows();
        }
        if let Some(at) = self.at() {
            self.shows(at);
        }
    }

    fn shows(&self, row: usize) {
        let first = (row + 1).saturating_sub(self.fits.get());
        self.first.set(self.first.get().min(row).max(first));
    }

    /// The row that is chosen.
    pub fn at(&self) -> Option<usize> {
        let rows = self.rows.borrow();
        if let Some(own) = self.marked.get() {
            return rows.iter().position(|&row| row == own);
        }
        if let Some(file) = self.file.get() {
            return rows.iter().position(|&own| own == Row::File(file));
        }
        let chosen = self.chosen.get()?;
        rows.iter().position(|&own| self.material(own) == Some(chosen))
    }

    /// The row above or below the chosen one.
    pub fn next(&self, is_below: bool) -> Option<usize> {
        let last = self.rows.borrow().len().checked_sub(1)?;
        let to = match self.at() {
            None => 0,
            Some(own) if is_below => (own + 1).min(last),
            Some(own) => own.saturating_sub(1),
        };
        self.shows(to);
        Some(to)
    }

    /// What is hidden when that row is shown and was not, or the other way.
    pub fn eye(&self, row: usize, hidden: &BTreeSet<usize>) -> Option<BTreeSet<usize>> {
        let own: BTreeSet<usize> =
            self.numbers(*self.rows.borrow().get(row)?).into_iter().collect();
        if own.is_empty() {
            return None;
        }
        Some(if own.is_subset(hidden) { hidden - &own } else { hidden | &own })
    }

    /// What is hidden when the chosen row is, or None: nothing is chosen here.
    pub fn hides(&self, hidden: &BTreeSet<usize>) -> Option<BTreeSet<usize>> {
        let own = self.numbers(*self.rows.borrow().get(self.at()?)?);
        Some(hidden | &own.into_iter().collect())
    }

    /// What is hidden when only the chosen row is shown; the second time nothing.
    pub fn alone(&self, hidden: &BTreeSet<usize>) -> Option<BTreeSet<usize>> {
        let own = match self.at() {
            Some(at) => self.numbers(self.rows.borrow()[at]),
            None => vec![self.chosen.get()?],
        };
        if own.is_empty() {
            return None;
        }
        let groups = self.groups.borrow();
        let all = groups.iter().flat_map(|own| &own.rows).map(|own| own.number);
        let others: BTreeSet<usize> = all.filter(|at| !own.contains(at)).collect();
        Some(if others == *hidden { BTreeSet::new() } else { others })
    }

    /// The wheel at that place, by so many rows; true: it is over the Details, which move
    /// themselves.
    pub fn turns_wheel(&self, x: i32, y: i32, by: isize) -> bool {
        let is_on_facts = super::part::holds(&self.facts_place.get(), x, y);
        if !is_on_facts {
            self.scroll(by);
        }
        is_on_facts
    }

    /// The Details as one text: "Triangles: 1,234", a line each.
    pub fn told(&self) -> String {
        let line = |(label, value): (&str, String)| {
            if label.is_empty() { value } else { format!("{label}: {value}") }
        };
        self.facts().into_iter().map(line).collect::<Vec<_>>().join("\n")
    }

    fn scroll(&self, by: isize) {
        let most = self.rows.borrow().len().saturating_sub(self.fits.get());
        self.first.set(self.first.get().saturating_add_signed(by).min(most));
    }

    /// The facts of what is chosen, each with its label.
    pub fn facts(&self) -> Vec<(&'static str, String)> {
        let groups = self.groups.borrow();
        let base = |own: &str| own.rsplit('/').next().unwrap_or(own).to_string();
        if let Some(own) = self.marked.get() {
            return self.facts_of(own);
        }
        if let Some(file) = self.file.get() {
            let own = &groups[file];
            let path = if self.has_all.get() { own.path.clone() } else { base(&own.path) };
            let many = self.numbers(Row::File(file));
            let seen = own.rows.iter().filter(|own| many.contains(&own.number));
            return vec![
                ("Part", own.title.clone()),
                ("File", if path.is_empty() { "(none)".into() } else { path }),
                ("Materials", many.len().to_string()),
                ("Triangles", thousands(seen.map(|own| own.triangles).sum())),
            ];
        }
        let chosen = |own: &&Material| Some(own.number) == self.chosen.get();
        let found = groups.iter().find_map(|own| Some((own, own.rows.iter().find(chosen)?)));
        let Some((group, own)) = found else { return vec![("", HINT.into())] };
        let name = if group.rows.len() == 1 { &group.title } else { &own.label };
        let facts = if self.has_all.get() { own.all() } else { own.usual() };
        // Only a row that is listed has a name.
        let part = self.at().map(|_| ("Part", name.clone()));
        part.into_iter().chain(facts).collect()
    }

    /// What the .ifo says of the box in that *row*, or how many boxes and outlines it has.
    fn facts_of(&self, row: Row) -> Vec<(&'static str, String)> {
        if let Row::Object(own) = row {
            return self.facts_of_object(own);
        }
        let markers = self.markers.borrow();
        let file = ("File", markers.path.clone());
        let Row::Marker(own) = row else {
            let mut counts = markers.counts();
            counts.sort();
            let own = counts.into_iter().map(|(kind, own)| (kind, own.to_string()));
            return [file].into_iter().chain(own).collect();
        };
        let own = &markers.boxes[own];
        let three =
            |own: &[f64]| own.iter().map(|own| format!("{own:.3}")).collect::<Vec<_>>().join(", ");
        vec![
            ("Name", own.name.clone()),
            ("Kind", own.kind.into()),
            ("Position", three(&own.place)),
            ("Rotation xyzw", three(&own.turn)),
            ("Extents", three(&own.half)),
            file,
        ]
    }

    fn facts_of_object(&self, own: usize) -> Vec<(&'static str, String)> {
        let (groups, stands) = (self.groups.borrow(), self.stands.borrow());
        let rows = groups.iter().filter(|group| group.object == own).flat_map(|own| &own.rows);
        let many = self.numbers(Row::Object(own));
        let seen = rows.filter(|own| many.contains(&own.number));
        let counts = [
            ("Materials", many.len().to_string()),
            ("Triangles", thousands(seen.map(|own| own.triangles).sum())),
        ];
        let stand = stands.get(own).map_or_else(
            || vec![("Scene asset", "(not part of an asset)".to_owned())],
            |own| {
                vec![
                    ("Scene asset", own.cfg.clone()),
                    ("Position", format!("{:.3}, {:.3}", own.x, own.z)),
                    ("Turn", format!("{}°", own.turn)),
                ]
            },
        );
        stand.into_iter().chain(counts).collect()
    }

    /// "12 of 40 parts"
    fn counted(&self) -> String {
        let groups = self.groups.borrow();
        let every: usize = groups.iter().map(|own| own.rows.len()).sum();
        let listed: usize = (0..groups.len()).map(|own| self.sought(own).len()).sum();
        match listed {
            0 if !self.query.borrow().is_empty() => "No part matches".into(),
            _ if listed < every => format!("{listed} of {every} parts"),
            _ => format!("{every} part{}", if every == 1 { "" } else { "s" }),
        }
    }

    pub fn width(letters: &Letters) -> i32 {
        FACT_LETTERS * letters.wide("0", Font::Usual) + 2 * 7 + 17 + 13
    }

    /// Its parts in *whole*, and the place of its field to write in.
    pub fn lay(
        &self,
        parts: &mut Vec<Part>,
        look: (&Letters, &Theme),
        whole: Rect,
        picked: &Picked,
    ) -> Vec<(Field, Rect)> {
        let (letters, theme) = look;
        let bold = |side| Kind::Label(Font::Bold, theme.soft, side);
        parts.push(Part::new(whole, Kind::Fill(theme.panel), "", None));
        let edge = Rect { right: whole.left + 1, ..whole };
        parts.push(Part::new(edge, Kind::Fill(theme.line), "", None));
        let (left, right) = (whole.left + 1 + 6, whole.right - 6);
        let mut top = whole.top + 5;
        // A button that ends at *right*, and where the next one does.
        let button = |parts: &mut Vec<Part>, right: i32, top: i32, text: &str, does| {
            let left = right - letters.wide(text, Font::Usual) - 20;
            let place = Rect { left, top, right, bottom: top + letters.high };
            parts.push(Part::new(place, Kind::Button, text, Some(does)));
            left - 3
        };
        let or = |is_on: bool, does: Does| if is_on { does } else { Does::NotNow };
        let head = Rect { left, top, right, bottom: top + letters.high };
        parts.push(Part::new(head, bold(Side::Left), self.counted(), None));
        let all = or(!picked.hidden.is_empty(), Does::Part(choice::Part::All));
        let beside = button(parts, right, top, "Show all", all);
        let is_object = matches!(self.marked.get(), Some(Row::Object(_)));
        let has_chosen = picked.chosen.is_some() || self.file.get().is_some() || is_object;
        button(parts, beside, top, "Show only", or(has_chosen, Does::OnlyRow));
        top += letters.high + 4;
        let has_query = !self.query.borrow().is_empty();
        let shut = letters.high;
        if has_query {
            let place = Rect { left: right - shut, top, right, bottom: top + letters.high };
            parts.push(Part::new(place, Kind::Button, "×", Some(Does::ClearParts)));
        }
        let end = if has_query { right - shut - 3 } else { right };
        let field = Rect { left, top, right: end, bottom: top + letters.high };
        parts.push(Part::new(field, Kind::Field, "", None));
        top += letters.high + 4;

        let (row, line) = (letters.line + 7, letters.line);
        let title = letters.line_of(Font::Bold) + 6;
        let below = 5 + 1 + 5 + letters.high + 3 + 5;
        let least = [title + LINES[0] * row, LINES[1] * line + 12];
        let free = whole.bottom - top - below - least[0] - least[1];
        let high = (least[0] + free * SHARES[0] / (SHARES[0] + SHARES[1])).max(title + row);
        let list = Rect { left, top, right, bottom: top + high };
        self.lay_list(parts, look, list, (title, row), &picked.hidden);
        top = list.bottom + 5;
        let rule = Rect { left, top, right, bottom: top + 1 };
        parts.push(Part::new(rule, Kind::Fill(theme.line), "", None));
        top += 1 + 5;
        let head = Rect { left, top, right, bottom: top + letters.high };
        parts.push(Part::new(head, bold(Side::Left), "Details", None));
        let more = if self.has_all.get() { "Less" } else { "More" };
        button(parts, right, top, more, Does::MoreFacts);
        top += letters.high + 3;

        let place = Rect { left, top, right, bottom: (whole.bottom - 5).max(top + line + 12) };
        self.facts_place.set(place);
        parts.push(Part::new(place, Kind::Field, "", None));
        vec![(Field::Parts, field), (Field::Facts, place)]
    }

    fn lay_list(
        &self,
        parts: &mut Vec<Part>,
        (letters, theme): (&Letters, &Theme),
        whole: Rect,
        (title, high): (i32, i32),
        hidden: &BTreeSet<usize>,
    ) {
        let numbers =
            letters.wide("Triangles ▾", Font::Bold).max(letters.wide("888,888", Font::Usual)) + 14;
        parts.push(Part::new(whole, Kind::Field, "", None));
        let place = inner(whole, 1);
        let rows = self.rows.borrow();
        self.fits.set(((place.bottom - place.top - title) / high).max(1) as usize);
        self.scroll(0);
        let bar = if rows.len() > self.fits.get() { 8 } else { 0 };
        let end = place.right - bar;
        let (eye, many) = (end - numbers - EYE, end - numbers);
        let head = Rect { bottom: place.top + title, ..place };
        parts.push(Part::new(head, Kind::Fill(theme.panel), "", None));
        let named = |text: &str, own| {
            format!("{text}{}", if self.sorted.get() == Some(own) { " ▾" } else { "" })
        };
        let bold = |side| Kind::Label(Font::Bold, theme.soft, side);
        let own = Rect { left: place.left + 4, right: eye, ..head };
        parts.push(Part::new(
            own,
            bold(Side::Left),
            named("Part", false),
            Some(Does::SortParts(false)),
        ));
        let own = Rect { left: many, right: end - 4, ..head };
        let does = Some(Does::SortParts(true));
        parts.push(Part::new(own, bold(Side::Right), named("Triangles", true), does));

        let (groups, markers, at) = (self.groups.borrow(), self.markers.borrow(), self.at());
        let first = self.first.get();
        for (line, (number, &row)) in
            rows.iter().enumerate().skip(first).take(self.fits.get()).enumerate()
        {
            let top = head.bottom + line as i32 * high;
            let own = Rect { top, bottom: top + high, right: end, ..place };
            let numbers = self.numbers(row);
            let is_marker = matches!(row, Row::Markers | Row::Marker(_));
            let is_shown = if is_marker {
                self.has_markers.get()
            } else {
                numbers.iter().any(|own| !hidden.contains(own))
            };
            let stands = self.stands.borrow();
            let below = i32::from(!stands.is_empty()); // the objects of a scene
            let (deep, name, triangles) = match row {
                Row::Object(own) => {
                    let all = groups.iter().filter(|group| group.object == own);
                    let seen =
                        all.flat_map(|own| &own.rows).filter(|own| numbers.contains(&own.number));
                    let cfg = stands.get(own).map_or("(other)", |own| &own.cfg);
                    let name = cfg.rsplit('/').next().unwrap_or_default().to_owned();
                    (1, name, thousands(seen.map(|own| own.triangles).sum()))
                }
                Row::Material(file, own) => {
                    let own = &groups[file].rows[own];
                    (2 + below, own.label.clone(), thousands(own.triangles))
                }
                Row::Markers => (1, MARKERS.into(), self.sought_markers().len().to_string()),
                Row::Marker(own) => {
                    let own = &markers.boxes[own];
                    (2, format!("{}  ·  {}", own.name, own.kind), String::new())
                }
                Row::File(file) => {
                    let all = groups[file].rows.iter();
                    let seen = all.filter(|own| numbers.contains(&own.number));
                    let many = seen.map(|own| own.triangles).sum();
                    (1 + below, groups[file].title.clone(), thousands(many))
                }
            };
            let is_chosen = at == Some(number);
            let back = if is_chosen { theme.accent } else { theme.field };
            let does = Some(Does::Row(number));
            parts.push(Part::new(own, Kind::Fill(back), "", does));
            let color = match (is_chosen, is_shown) {
                (true, _) => theme.on_accent,
                (_, true) => theme.text,
                _ => theme.off,
            };
            let label = |side| Kind::Label(Font::Usual, color, side);
            let left = place.left + deep * STEP;
            let is_open = match row {
                Row::File(file) if self.material(row).is_none() => {
                    Some(self.open.borrow().contains(&file))
                }
                Row::Markers => Some(self.are_open.get()),
                Row::Object(own) => Some(!self.shut.borrow().contains(&own)),
                _ => None,
            };
            if let Some(is_open) = is_open {
                let sign = if is_open { "▾" } else { "▸" };
                let own = Rect { right: left, ..own };
                parts.push(Part::new(own, label(Side::Middle), sign, Some(Does::OpensRow(number))));
            }
            let text = fit_middle(letters, &name, eye - left - 8);
            let name = Rect { left: left + 2, right: eye, ..own };
            parts.push(Part::new(name, label(Side::Left), text, does));
            let sign = match row {
                Row::Marker(_) => "",
                _ if is_shown => "●",
                _ => "○",
            };
            let own_eye = Rect { left: eye, right: many, ..own };
            parts.push(Part::new(own_eye, label(Side::Middle), sign, Some(Does::Eye(number))));
            let count = Rect { left: many, right: end - 4, ..own };
            parts.push(Part::new(count, label(Side::Right), triangles, does));
        }
        if bar > 0 {
            let long = place.bottom - head.bottom;
            let share = |own: usize| (long as i64 * own as i64 / rows.len() as i64) as i32;
            let (top, own) = (head.bottom + share(first), share(self.fits.get()).max(20));
            let bottom = (top + own).min(place.bottom);
            let thumb = Rect { left: end + 1, top: bottom - own, right: place.right, bottom };
            parts.push(Part::new(thumb, Kind::Fill(theme.line), "", None));
        }
    }
}

/// *text* cut in its middle to so many pixels, only when it is wider: elide_middle of the Python
/// window, that keeps what a name begins and ends with.
pub(super) fn fit_middle(letters: &Letters, text: &str, room: i32) -> String {
    let own: Vec<char> = text.chars().collect();
    let cut = |most: usize| {
        if own.len() <= most || most < 8 {
            return text.to_string();
        }
        let tail = ((most - 1) / 2).max(5);
        let head = (most - 1).saturating_sub(tail).max(2);
        let (head, tail): (String, String) =
            (own[..head].iter().collect(), own[own.len() - tail..].iter().collect());
        format!("{}…{}", head.trim_end(), tail.trim_start())
    };
    let fits = |&own: &usize| letters.wide(&cut(own), Font::Usual) <= room;
    cut((9..=own.len()).rev().find(fits).unwrap_or(8))
}

#[cfg(test)]
mod tests {
    use anno_files::markers::Marker;

    use super::*;

    fn outline() -> Outline {
        let row = |number, name: &str, triangles| {
            let facts = vec![("Index", format!("{number}")), ("Material", name.into())];
            Material {
                number,
                name: name.into(),
                label: name.into(),
                triangles,
                facts,
                written: Default::default(),
            }
        };
        let group = |title: &str, rows| Group {
            path: format!("a/{title}.rdm"),
            title: title.into(),
            rows,
            ..Group::default()
        };
        let own = Outline::default();
        own.fits.set(10);
        let groups = Arc::new(vec![
            group("wall", vec![row(0, "stone", 5), row(2, "glass", 9)]),
            group("door", vec![row(1, "wood", 20)]),
        ]);
        own.follows(&groups, &Arc::default(), &Arc::default());
        own
    }

    #[test]
    fn a_file_opens_to_its_materials_and_is_found_by_them() {
        let own = outline();
        assert_eq!(*own.rows.borrow(), [Row::File(0), Row::File(1)]);
        own.asks("Glass".into());
        assert_eq!(*own.rows.borrow(), [Row::File(0), Row::Material(0, 1)]);
        assert_eq!(own.counted(), "1 of 3 parts");
        own.asks(String::new());
        own.sorts(true);
        assert_eq!(*own.rows.borrow(), [Row::File(1), Row::File(0)]);
        assert_eq!((own.chooses(0), own.chooses(1)), (Some(1), None)); // a file is no material
        assert_eq!(own.facts()[3], ("Triangles", "14".into()));
    }

    #[test]
    fn rows_hide_and_show_what_they_hold() {
        let own = outline();
        let all = own.eye(0, &BTreeSet::new()).unwrap();
        assert_eq!(all, BTreeSet::from([0, 2]));
        assert_eq!(own.eye(0, &all), Some(BTreeSet::new()));
        own.sees(Some(2)); // chosen in the picture: its file opens
        assert_eq!(own.at(), Some(2));
        let alone = own.alone(&BTreeSet::new()).unwrap();
        assert_eq!(alone, BTreeSet::from([0, 1]));
        assert_eq!(own.alone(&alone), Some(BTreeSet::new()));
    }

    #[test]
    fn the_boxes_of_the_ifo_stand_below() {
        let own = outline();
        let fire = Marker {
            kind: "Dummy",
            name: "Fire_1".into(),
            place: [1.0, 0.0, 2.5],
            turn: [0.0, 0.0, 0.0, 1.0],
            half: [0.1; 3],
        };
        let markers = Markers { boxes: vec![fire], ..Markers::default() };
        let groups = Arc::new(own.groups.borrow().to_vec());
        own.follows(&groups, &Arc::new(markers), &Arc::default());
        assert_eq!(own.rows.borrow().last(), Some(&Row::Markers));
        own.asks("fire".into());
        assert_eq!(*own.rows.borrow(), [Row::Markers, Row::Marker(0)]);
        assert_eq!((own.marker(0), own.marker(1)), (Some(None), Some(Some(0))));
        assert_eq!((own.chooses(1), own.at()), (None, Some(1)));
        assert_eq!(own.facts()[2], ("Position", "1.000, 0.000, 2.500".into()));
        assert_eq!(own.eye(1, &BTreeSet::new()), None); // no material hides with it
    }

    #[test]
    fn long_names_lose_their_middle() {
        let letters = Letters::new(96, false);
        let text = "a very long name of a part 7";
        let short = fit_middle(&letters, text, letters.wide(text, Font::Usual) / 2);
        assert!(short.starts_with("a v") && short.ends_with("part 7") && short.contains('…'));
    }
}
