//! The files that an object uses, as a table: what is missing first, then by kind
//! (app/used_files.py).
use std::cell::{Cell, RefCell};
use std::collections::HashSet;

use super::list::thousands;
use super::look::{Font, Letters, Theme, rgb};
use super::part::{Brush, Side};
use super::report::size;
use crate::system::*;

const NOT_FOUND: &str = "Not found in the game files";
const OTHER: &str = "Other files";
/// In the order of the table.
const KINDS: [(&str, &[&str]); 4] = [
    ("Models", &["rdm", "fbx", "bfg"]),
    ("Textures", &["dds", "png", "tga", "jpg", "bmp", "psd"]),
    ("Effects", &["rdp"]),
    ("Objects and settings", &["cfg", "prp", "fc", "ifo", "xml"]),
];
const MANY: usize = 60; // a group longer than this starts closed
const COLUMNS: [(&str, i32, Side); 4] = [
    ("File", 300, Side::Left),
    ("Size", 80, Side::Right),
    ("Folder", 300, Side::Left),
    ("", 150, Side::Left), // `Used::last`
];
/// The last column: which archive a file is in, how many buildings share it, or the name of the
/// building.
pub const LAST: [&str; 3] = ["Archive", "Used by", "Building"];
const BAR: i32 = 12; // the scroll bar, in pixels at 100 %

#[derive(Clone, Debug, PartialEq)]
pub struct File {
    pub path: String,
    /// None: it is not in the game.
    pub size: Option<u64>,
    /// What stands in the last column.
    pub last: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub title: &'static str,
    pub files: Vec<File>,
}

impl Group {
    fn is_lost(&self) -> bool {
        self.title == NOT_FOUND
    }
}

fn parted(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}

fn kind_of(path: &str) -> &'static str {
    let ending = path.rsplit_once('.').map_or(String::new(), |own| own.1.to_lowercase());
    let own = KINDS.iter().find(|own| own.1.contains(&ending.as_str()));
    own.map_or(OTHER, |own| own.0)
}

/// Those files in their groups, by name; a group without files is left out.
pub fn groups(files: Vec<File>) -> Vec<Group> {
    let mut all = in_order(files);
    for own in &mut all {
        own.files.sort_by_key(|own| parted(&own.path).1.to_lowercase());
    }
    all
}

/// All of them in one group.
pub fn together(title: &'static str, files: Vec<File>) -> Vec<Group> {
    if files.is_empty() { Vec::new() } else { vec![Group { title, files }] }
}

/// Those files in their groups; in each they keep their order.
pub fn in_order(files: Vec<File>) -> Vec<Group> {
    let titles = [NOT_FOUND].into_iter().chain(KINDS.map(|own| own.0)).chain([OTHER]);
    let mut all: Vec<_> = titles.map(|title| Group { title, files: Vec::new() }).collect();
    let mut seen = HashSet::new();
    for file in files {
        let title = if file.size.is_none() { NOT_FOUND } else { kind_of(&file.path) };
        if seen.insert((title, file.path.to_lowercase()))
            && let Some(own) = all.iter_mut().find(|own| own.title == title)
        {
            own.files.push(file);
        }
    }
    all.retain(|own| !own.files.is_empty());
    all
}

/// Only the files whose path or last column has every word of *wanted*.
fn narrowed(all: &[Group], wanted: &str) -> Vec<Group> {
    let wanted = wanted.to_lowercase();
    let fits = |own: &&File| {
        // A building is known by its name, which stands at the end.
        let own = format!("{} {}", own.path, own.last).to_lowercase();
        wanted.split_whitespace().all(|word| own.contains(word))
    };
    let narrow = |own: &Group| Group {
        title: own.title,
        files: own.files.iter().filter(fits).cloned().collect(),
    };
    all.iter().map(narrow).filter(|own| !own.files.is_empty()).collect()
}

/// "42 files · 3 not found · 12.0 MiB"
fn summary(all: &[Group]) -> String {
    let count = |is_lost: bool| -> usize {
        all.iter().filter(|own| own.is_lost() == is_lost).map(|own| own.files.len()).sum()
    };
    if all.is_empty() {
        return "Nothing found".into();
    }
    let (files, lost) = (count(false), count(true));
    let mut text = format!("{} file{}", thousands(files), if files == 1 { "" } else { "s" });
    if lost > 0 {
        text += &format!(" · {} not found", thousands(lost));
    }
    let total: u64 = all.iter().flat_map(|own| &own.files).filter_map(|own| own.size).sum();
    format!("{text} · {}", size(total))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Row {
    Group(usize),
    File(usize, usize),
}

#[derive(Default)]
pub struct Used {
    /// Of `LAST`.
    last: Cell<usize>,
    all: RefCell<Vec<Group>>,
    /// What the search left of them.
    found: RefCell<Vec<Group>>,
    open: RefCell<HashSet<&'static str>>,
    rows: RefCell<Vec<Row>>,
    first: Cell<usize>,
    /// The row that the keys go on from, and all paths that are chosen.
    at: Cell<Option<usize>>,
    chosen: RefCell<HashSet<String>>,
    /// The thumb of the scroll bar is held, so far under its top.
    held: Cell<Option<i32>>,
    /// It has the keys of the window.
    pub has_keys: Cell<bool>,
}

/// One row, and the title above all.
fn high(letters: &Letters) -> i32 {
    letters.line + 8
}

impl Used {
    /// *last*: what its last column tells, of `LAST`.
    pub fn takes(&self, all: Vec<Group>, last: usize) {
        self.last.set(last);
        self.all.replace(all);
        self.narrows("");
    }

    pub fn narrows(&self, wanted: &str) {
        let found = narrowed(&self.all.borrow(), wanted);
        let is_open =
            |own: &&Group| own.is_lost() || !wanted.trim().is_empty() || own.files.len() <= MANY;
        self.open.replace(found.iter().filter(is_open).map(|own| own.title).collect());
        self.found.replace(found);
        self.first.set(0);
        self.at.set(None);
        self.chosen.take();
        self.lays();
    }

    fn lays(&self) {
        let (found, open) = (self.found.borrow(), self.open.borrow());
        let mut rows = Vec::new();
        for (group, own) in found.iter().enumerate() {
            rows.push(Row::Group(group));
            if open.contains(own.title) {
                rows.extend((0..own.files.len()).map(|file| Row::File(group, file)));
            }
        }
        self.rows.replace(rows);
    }

    pub fn summary(&self) -> String {
        summary(&self.found.borrow())
    }

    fn file(&self, row: usize) -> Option<File> {
        match *self.rows.borrow().get(row)? {
            Row::Group(_) => None,
            Row::File(group, file) => Some(self.found.borrow()[group].files[file].clone()),
        }
    }

    /// The paths of the chosen rows, from the top.
    pub fn paths(&self) -> Vec<String> {
        let (found, chosen) = (self.found.borrow(), self.chosen.borrow());
        let all = found.iter().flat_map(|own| &own.files).map(|own| &own.path);
        all.filter(|&own| chosen.contains(own)).cloned().collect()
    }

    fn fits(place: &Rect, letters: &Letters) -> usize {
        ((place.bottom - place.top) / high(letters) - 1).max(1) as usize
    }

    fn most(&self, place: &Rect, letters: &Letters) -> usize {
        self.rows.borrow().len().saturating_sub(Self::fits(place, letters))
    }

    pub fn scrolls(&self, by: isize, place: &Rect, letters: &Letters) {
        let most = self.most(place, letters);
        self.first.set(self.first.get().saturating_add_signed(by).min(most));
    }

    /// The bar beside the rows, and its thumb; None: all rows are seen.
    fn bar(&self, place: &Rect, letters: &Letters) -> Option<(Rect, Rect)> {
        let (most, fits) = (self.most(place, letters), Self::fits(place, letters));
        if most == 0 {
            return None;
        }
        let left = place.right - letters.scaled(BAR);
        let bar = Rect { left, top: place.top + high(letters), ..*place };
        let long = bar.bottom - bar.top;
        let thumb = (long as f32 * fits as f32 / (most + fits) as f32).max(30.0) as i32;
        let share = self.first.get().min(most) as f32 / most as f32;
        let top = bar.top + ((long - thumb) as f32 * share) as i32;
        Some((bar, Rect { left: left + 2, top, right: bar.right - 1, bottom: top + thumb }))
    }

    /// The mouse went there while the thumb is held; whether it is.
    pub fn drags(&self, y: i32, place: &Rect, letters: &Letters) -> bool {
        let Some(below) = self.held.get() else { return false };
        if let Some((bar, thumb)) = self.bar(place, letters) {
            let free = (bar.bottom - bar.top - (thumb.bottom - thumb.top)).max(1);
            let share = ((y - below - bar.top) as f32 / free as f32).clamp(0.0, 1.0);
            self.first.set((share * self.most(place, letters) as f32).round() as usize);
        }
        true
    }

    pub fn is_held(&self) -> bool {
        self.held.get().is_some()
    }

    pub fn is_let_go(&self) -> bool {
        self.held.take().is_some()
    }

    fn turns(&self, row: usize, to: Option<bool>) {
        let Some(&Row::Group(group)) = self.rows.borrow().get(row) else { return };
        let title = self.found.borrow()[group].title;
        let is_open = self.open.borrow().contains(title);
        if to != Some(is_open) {
            if is_open {
                self.open.borrow_mut().remove(title);
            } else {
                self.open.borrow_mut().insert(title);
            }
            self.lays();
        }
    }

    /// Choose the row alone, with all from the last one on, or beside the others.
    fn chooses(&self, row: usize, up_to: bool, beside: bool) {
        let from = self.at.get().filter(|_| up_to).unwrap_or(row);
        let own = (from.min(row)..=from.max(row)).filter_map(|own| self.file(own));
        let own: Vec<_> = own.map(|own| own.path).collect();
        let mut chosen = self.chosen.borrow_mut();
        if !beside {
            chosen.clear();
        }
        for path in own {
            if !(beside && !up_to && chosen.remove(&path)) {
                chosen.insert(path);
            }
        }
        if !up_to {
            self.at.set(Some(row));
        }
    }

    /// A press in its *place*; the file that is to be opened, when it was a double one.
    pub fn presses(
        &self,
        (x, y): (i32, i32),
        place: &Rect,
        letters: &Letters,
        is_twice: bool,
        [shift, control]: [bool; 2],
    ) -> Option<String> {
        self.has_keys.set(true);
        if let Some((bar, thumb)) = self.bar(place, letters)
            && x >= bar.left
        {
            if (thumb.top..thumb.bottom).contains(&y) {
                self.held.set(Some(y - thumb.top));
            } else {
                let by = Self::fits(place, letters) as isize;
                self.scrolls(if y < thumb.top { -by } else { by }, place, letters);
            }
            return None;
        }
        let line = (y - place.top) / high(letters) - 1;
        let row = self.first.get() + usize::try_from(line).ok()?;
        let own = self.rows.borrow().get(row).copied()?;
        // The sign of a group opens it at once, and the second press of two there does nothing more;
        // the rest of its row with two presses.
        let is_sign = x < place.left + letters.scaled(24);
        if matches!(own, Row::Group(_)) && is_twice != is_sign {
            self.turns(row, None);
            self.scrolls(0, place, letters); // no gap below the last row
        }
        self.chooses(row, shift, control);
        self.file(row).filter(|own| is_twice && own.size.is_some()).map(|own| own.path)
    }

    /// A key; whether it was one for the table, and the file that it opens.
    pub fn key(&self, key: usize, place: &Rect, letters: &Letters) -> (bool, Option<String>) {
        let (many, fits) = (self.rows.borrow().len(), Self::fits(place, letters));
        let at = self.at.get();
        let to = match key {
            0x28 => at.map_or(0, |own| own + 1),
            0x26 => at.map_or(0, |own| own.saturating_sub(1)),
            0x22 => at.unwrap_or(0) + fits,
            0x21 => at.unwrap_or(0).saturating_sub(fits),
            0x24 => 0,
            0x23 => many.saturating_sub(1),
            0x25 | 0x27 | 0x0D => {
                let Some(at) = at else { return (true, None) };
                self.turns(at, if key == 0x0D { None } else { Some(key == 0x27) });
                self.scrolls(0, place, letters);
                let own = self.file(at).filter(|own| key == 0x0D && own.size.is_some());
                return (true, own.map(|own| own.path));
            }
            _ => return (false, None),
        };
        if many > 0 {
            self.goes_to(to.min(many - 1), fits);
        }
        (true, None)
    }

    fn goes_to(&self, row: usize, fits: usize) {
        self.chooses(row, false, false);
        self.first.set(self.first.get().min(row).max((row + 1).saturating_sub(fits)));
    }

    /// From the search into the table: on its first file.
    pub fn enters(&self, place: &Rect, letters: &Letters) {
        let is_file = |own: &Row| matches!(own, Row::File(..));
        let row = self.rows.borrow().iter().position(is_file);
        self.has_keys.set(true);
        if let Some(row) = row {
            self.goes_to(row, Self::fits(place, letters));
        }
    }

    pub fn draw(&self, on: &Brush, place: Rect) {
        let (theme, letters, row_high) = (on.theme, on.letters, high(on.letters));
        let title = Rect { bottom: place.top + row_high, ..place };
        on.fill(title, theme.panel);
        let bar = self.bar(&place, letters);
        let right = bar.map_or(place.right, |own| own.0.left);
        let columns = columns(place.left, right, letters);
        let line = |[left, right]: [i32; 2], text: &str, own: Rect, look: (Font, u32, Side)| {
            let place = Rect { left: left + 6, right: right - 6, ..own };
            let text = letters.cut(text, place.right - place.left);
            on.text(&text, place, look.0, look.1, look.2);
        };
        for (own, (name, _, side)) in columns.into_iter().zip(COLUMNS) {
            let name = if name.is_empty() { LAST[self.last.get()] } else { name };
            line(own, name, title, (Font::Bold, theme.soft, side));
        }
        unsafe {
            SaveDC(on.device);
            IntersectClipRect(on.device, place.left, title.bottom, place.right, place.bottom);
        }
        let (rows, found) = (self.rows.borrow(), self.found.borrow());
        let (open, chosen) = (self.open.borrow(), self.chosen.borrow());
        let most = Self::fits(&place, letters) + 2;
        for (number, (at, row)) in
            rows.iter().enumerate().skip(self.first.get()).take(most).enumerate()
        {
            let top = title.bottom + number as i32 * row_high;
            let own = Rect { left: place.left, top, right, bottom: top + row_high };
            match *row {
                Row::Group(group) => {
                    let group = &found[group];
                    if self.at.get() == Some(at) {
                        on.edge(own, theme.line);
                    }
                    let color = if group.is_lost() { warning(theme) } else { theme.soft };
                    let sign = if open.contains(group.title) { "▾" } else { "▸" };
                    let many = thousands(group.files.len());
                    let text = format!("{sign}  {} · {many}", group.title);
                    line(columns[0], &text, own, (Font::Usual, color, Side::Left));
                    if !group.is_lost() {
                        let all = group.files.iter().filter_map(|own| own.size).sum();
                        line(columns[1], &size(all), own, (Font::Usual, color, Side::Right));
                    }
                }
                Row::File(group, file) => {
                    let file = &found[group].files[file];
                    let is_chosen = chosen.contains(&file.path);
                    if is_chosen {
                        on.fill(own, theme.accent);
                    }
                    let color = if is_chosen { theme.on_accent } else { theme.text };
                    let (folder, name) = parted(&file.path);
                    let many = file.size.map(size).unwrap_or_default();
                    let texts = [name, &many, folder, &file.last];
                    for (at, text) in texts.into_iter().enumerate() {
                        let inside = if at == 0 { letters.scaled(20) } else { 0 };
                        let [left, right] = columns[at];
                        let look = (Font::Usual, color, COLUMNS[at].2);
                        line([left + inside, right], text, own, look);
                    }
                }
            }
        }
        unsafe { RestoreDC(on.device, -1) };
        if let Some((_, thumb)) = bar {
            on.fill(thumb, if self.is_held() { theme.accent } else { theme.line });
        }
    }
}

/// Where each column begins and ends; those of the names and the folders take what is left.
fn columns(from: i32, to: i32, letters: &Letters) -> [[i32; 2]; 4] {
    let mut wide = COLUMNS.map(|own| letters.scaled(own.1));
    let left = (to - from - wide.iter().sum::<i32>()) / 2;
    for own in [0, 2] {
        wide[own] = (wide[own] + left).max(letters.scaled(60));
    }
    let mut at = from;
    wide.map(|own| {
        at += own;
        [at - own, at]
    })
}

fn warning(theme: &Theme) -> u32 {
    match theme.name {
        "light" => rgb(0x8c580d),
        "contrast" => rgb(0xffbf00),
        _ => rgb(0xd8a45c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, size: Option<u64>) -> File {
        File { path: path.into(), size, last: String::new() }
    }

    #[test]
    fn what_is_missing_comes_first_then_by_kind_and_name() {
        let all = groups(vec![
            file("a/z.dds", Some(1024)),
            file("b/a.DDS", Some(1024)),
            file("a/x.rdm", Some(1)),
            file("a/lost.rdm", None),
            file("a/x.what", Some(1)),
            file("A/X.rdm", Some(1)),
        ]);
        let titles: Vec<_> = all.iter().map(|own| (own.title, own.files.len())).collect();
        assert_eq!(titles, [(NOT_FOUND, 1), ("Models", 1), ("Textures", 2), (OTHER, 1)]);
        assert_eq!(all[2].files[0].path, "b/a.DDS");
        assert!(summary(&all).starts_with("4 files · 1 not found · "));
        assert_eq!(summary(&narrowed(&all, "nothing")), "Nothing found");
        assert_eq!(narrowed(&all, "dds B/").len(), 1);
    }

    #[test]
    fn a_kit_keeps_its_order_and_a_building_is_found_by_its_name() {
        let of = |path: &str, last: &str| File { last: last.into(), ..file(path, Some(1)) };
        let all = in_order(vec![of("a/z.dds", "9 buildings"), of("a/b.dds", "2 buildings")]);
        assert_eq!(
            all[0].files.iter().map(|own| &*own.path).collect::<Vec<_>>(),
            ["a/z.dds", "a/b.dds"]
        );
        let all = together("Buildings", vec![of("a/x.cfg", "Bakery"), of("a/y.cfg", "Mill")]);
        assert_eq!(narrowed(&all, "bakery")[0].files[0].path, "a/x.cfg");
        assert!(together("Buildings", Vec::new()).is_empty());
    }

    #[test]
    fn a_long_group_starts_shut_and_a_search_opens_it() {
        let used = Used::default();
        let many = (0..=MANY).map(|own| file(&format!("a/{own:03}.dds"), Some(1))).collect();
        used.takes(groups(many), 0);
        assert_eq!(used.rows.borrow().len(), 1);
        used.narrows("00");
        assert_eq!(used.rows.borrow().len(), 11);
        used.chooses(1, false, false);
        used.chooses(3, true, false);
        assert_eq!(used.paths(), ["a/000.dds", "a/001.dds", "a/002.dds"]);
        used.chooses(2, false, true);
        assert_eq!(used.paths(), ["a/000.dds", "a/002.dds"]);
    }
}
