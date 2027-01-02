//! The card in the corner of an open exploded view: what the game's files say about the object
//! (app/exploded_card.py, app/goods_line.py). It is a window of its own over the picture.
use std::cell::{Cell, RefCell};
use std::ptr::null_mut;
use std::rc::Rc;

use anno_files::facts::{Facts, Good};

use super::hint::Resting;
use super::icons::Icon;
use super::look::{Font, Letters, Theme};
use super::part::{Brush, Side, holds};
use super::piece::{Line, Shown};
use super::popup::class;
use super::strip::{IN_A_ROW, MOST, NOT_SHIPPED, Smalls, Strip, in_lines};
use crate::card_facts::CardFacts;
use crate::naming::clicked::Fact;
use crate::system::*;
use crate::window::failed;

/// To the desk: the user has pressed the spot with that number.
pub const PRESSED: u32 = 0x8003;
// In points, as the letters are: so all of it grows with the screen's scale.
const EDGE: f32 = 6.0; // to the picture's edges, and left and right in it
const ABOVE: f32 = 4.5;
const WRAP: f32 = 260.0; // the longest line
const ASIDE: f32 = 7.5; // after the labels
const APART: f32 = 9.0; // between two goods
const AROUND: i32 = 2; // a line of text
const ICON_GAP: i32 = 4;
const NAMED: usize = 2; // so many goods have room for their names too
const MOST_WIDE: f32 = 0.7; // of the picture; a larger card is not shown
const MOST_HIGH: f32 = 0.92;
const PICTURES_APART: f32 = 6.0;
const BELOW_CAPTION: f32 = 1.5;
/// All that can be opened, for the settings.
const SECTIONS: [&str; 5] = ["Asset", "Model", "Files", "Material", "Placement"];
/// The line under the files of a mod.
const STYLE: &str = "Compare style with base game";
const NO_ENTRY: &str = "No entry in assets.xml for this file";

/// What a click does.
#[derive(Clone, PartialEq, Debug)]
pub enum Press {
    Copies(String),
    Folds(&'static str),
    /// The texture with that number is seen large.
    Enlarges(usize),
    /// The files that it names and that are nowhere.
    Nowhere,
    /// How it compares with the game's own buildings.
    Style,
}

struct Spot {
    place: Rect,
    text: String,
    font: Font,
    /// Brighter than a label.
    is_bright: bool,
    icon: Option<Rc<Icon>>,
    /// The icon is all there is, as large as the place.
    is_picture: bool,
    press: Option<Press>,
    /// "": it says all there is.
    hint: String,
}

/// A line: its label, its text, what a click copies, and the goods with which the text begins.
type Row<'a> = (&'a str, &'a str, &'a str, &'a [Good]);

pub struct Card {
    window: Cell<Pointer>,
    spots: RefCell<Vec<Spot>>,
    look: RefCell<Option<(&'static Theme, Letters)>>,
    /// The sections that are open, for every object, the one opened last at the end.
    open: RefCell<Vec<&'static str>>,
    /// How many of them are shut because the picture is too low.
    shut: Cell<usize>,
    taken: Cell<[i32; 2]>,
    rests: Resting,
}

impl Card {
    pub fn new() -> Self {
        let (window, spots) = (Cell::new(null_mut()), RefCell::default());
        let (look, open, taken) = (RefCell::default(), RefCell::default(), Cell::default());
        let (shut, rests) = (Cell::new(0), Resting::default());
        Self { window, spots, look, open, shut, taken, rests }
    }

    /// Open what was open at the end of the last run, as `opened` has it.
    pub fn opens(&self, kept: &str) {
        let own = kept.split('|').filter_map(|own| SECTIONS.into_iter().find(|one| *one == own));
        self.open.replace(own.collect());
    }

    /// The open sections, for the settings.
    pub fn opened(&self) -> String {
        self.open.borrow().join("|")
    }

    /// Whether that section was opened and has no room.
    pub fn is_too_low_for(&self, section: &str) -> bool {
        self.open.borrow().iter().take(self.shut.get()).any(|own| *own == section)
    }

    /// Makes its window; this card must stay where it is as long as that is there.
    pub fn make(&self, owner: Pointer) -> Result<(), String> {
        let class = class("AnnoCard", answers);
        {
            let style = CHILD & !0x1000_0000; // not to be seen yet
            let own = makes_window(&class, "", [0, style], [0, 0, 0, 0], owner);
            if own.is_null() {
                return Err(failed("the card"));
            }
            keeps_state(own, &raw const *self);
            self.window.set(own);
        }
        Ok(())
    }

    pub fn hides(&self) {
        self.taken.set([0; 2]);
        self.rests.ends(self.window.get());
        ShowWindow(self.window.get(), 0);
    }

    pub fn takes(&self, number: usize) -> Option<Press> {
        let press = self.spots.borrow().get(number)?.press.clone();
        if let Some(Press::Folds(section)) = press {
            let mut open = self.open.borrow_mut();
            let is_seen = open.iter().skip(self.shut.get()).any(|own| *own == section);
            open.retain(|own| *own != section);
            // One without room is opened again, as the last.
            if !is_seen {
                open.push(section);
            }
        }
        press
    }

    /// For a tour: press the first line that *fits*. Whether there is one that can be pressed.
    pub fn presses(&self, fits: impl Fn(&str) -> bool) -> bool {
        let is_it = |own: &Spot| own.press.is_some() && fits(&own.text);
        let Some(number) = self.spots.borrow().iter().position(is_it) else { return false };
        // As a click on it does, after the step.
        posts(GetParent(self.window.get()), PRESSED, number, 0);
        true
    }

    /// How much of the picture's lower left corner it takes.
    pub fn taken(&self) -> [i32; 2] {
        self.taken.get()
    }

    /// Shows what is known of a piece of the object.
    /// The textures stand there as pictures, or in words where there is no room for those.
    pub fn tells(
        &self,
        look: (&'static Theme, Letters),
        picture: Rect,
        own: &Shown,
        smalls: &Smalls,
    ) {
        let there: Vec<_> = own.sections.iter().map(|own| own.0).collect();
        let groups = usize::from(!own.top.is_empty()) + there.len();
        let (spots, size) =
            self.fitted(picture, (&there, groups), |less| told(&look.1, own, smalls, less));
        if !self.stands(look, picture, spots, size) {
            self.hides();
        }
    }

    /// What *lays* makes with as much of it as the *picture* has room for: lists and textures take
    /// one line each, then sections are shut, the one opened last at last, and then the last
    /// *groups* go. *there*: the sections of this object.
    fn fitted(
        &self,
        picture: Rect,
        (there, groups): (&[&'static str], usize),
        lays: impl Fn(Less) -> (Vec<Spot>, [i32; 2]),
    ) -> (Vec<Spot>, [i32; 2]) {
        // Those of other objects come first: `shut` counts from the beginning.
        let others = |own: &&&str| !there.contains(*own);
        let mut open: Vec<_> = self.open.borrow().iter().filter(others).copied().collect();
        let away = open.len();
        open.extend(self.open.borrow().iter().filter(|own| there.contains(*own)));
        self.open.replace(open.clone());
        self.shut.set(0);
        let found = lays(Less { is_brief: false, open: open.clone(), groups });
        if fits(picture, found.1) {
            return found;
        }
        for shut in away..=open.len() {
            self.shut.set(if shut == away { 0 } else { shut });
            let found = lays(Less { is_brief: true, open: open[shut..].to_vec(), groups });
            if fits(picture, found.1) {
                return found;
            }
        }
        for left_out in 1..groups.saturating_sub(1) {
            let left = groups - left_out;
            let found = lays(Less { is_brief: true, open: Vec::new(), groups: left });
            if fits(picture, found.1) {
                return found;
            }
        }
        lays(Less { is_brief: true, open: Vec::new(), groups: 1 })
    }

    /// Shows what is known of the object *called* so, in the lower left corner of the *picture*.
    pub fn shows(
        &self,
        (theme, letters): (&'static Theme, Letters),
        picture: Rect,
        (called, file): (&str, &str),
        (facts, measures, about): (Option<&Facts>, Option<&[String; 2]>, &CardFacts),
        (plain, outside): (Option<&str>, Option<&str>),
        icon: &dyn Fn(&str, i32) -> Option<Rc<Icon>>,
    ) {
        let name = facts.map(|own| own.name.as_str()).filter(|own| !own.is_empty());
        let description = facts.map_or(NO_ENTRY, |own| own.description.as_str());
        let goods = |label: &str| -> &[Good] {
            let own = facts.and_then(|own| own.goods.iter().find(|own| own.0 == label));
            own.map_or(&[], |own| own.1.as_slice())
        };
        let lines = |own: &'static str| -> Vec<Row> {
            let Some(facts) = facts else { return Vec::new() };
            let from = if own.is_empty() { &facts.lines } else { &facts.entry };
            from.iter()
                .map(|own| {
                    let copied = own.copies.as_ref().unwrap_or(&own.text);
                    (own.label, own.text.as_str(), copied.as_str(), goods(own.label))
                })
                .collect()
        };
        let (mut told, entry) = (lines(""), lines("Asset"));
        let mut shape: Vec<Row> = measures.map_or(Vec::new(), |[size, triangles]| {
            vec![("Size", size, size, &[]), ("Triangles", triangles, triangles, &[])]
        });
        shape.extend(about.shape.iter().map(row_of));
        if told.is_empty() {
            // Not only shut sections.
            let at_once = |own: &Row| matches!(own.0, "Size" | "Build area");
            (told, shape) = shape.into_iter().partition(at_once);
        }
        told.extend(plain.map(|own| -> Row { ("Materials", own, own, &[]) }));
        let base = file.rsplit('/').next().unwrap_or(file);
        let mut files: Vec<Row> = vec![("CFG", base, file, &[])];
        files.extend(about.files.iter().map(row_of));
        let labels = told.iter().chain(&entry).chain(&shape).chain(&files).map(|own| own.0);
        let headings = ["Asset", "Model", "Files"].map(|own| format!("▸ {own}"));
        let labels: Vec<_> = labels.map(str::to_owned).chain(headings).collect();
        let groups = [("Asset", &entry), ("Model", &shape), ("Files", &files)];
        let groups = groups.map(|own| (!own.1.is_empty()).then_some(own));
        let groups: Vec<_> = groups.into_iter().flatten().collect();
        let there: Vec<_> = groups.iter().map(|own| own.0).collect();
        let between = letters.points(EDGE);
        let lays = |less: Less| {
            let left = less.groups;
            let mut rows = Rows::new(&letters, icon, less);
            rows.text(name.unwrap_or(called), Font::Bold, true);
            if !description.is_empty() {
                rows.text(description, Font::Card, false);
            }
            if let Some(own) = outside {
                rows.put(own, rows.left, Font::CardLink, true, Some(&Press::Nowhere));
                rows.put(STYLE, rows.left, Font::CardLink, true, Some(&Press::Style));
            }
            rows.makes_room(labels.iter().cloned());
            if !told.is_empty() {
                rows.y += between;
                told.iter().for_each(|own| rows.line(own));
            }
            rows.y += between;
            let left = left - left.min(usize::from(!told.is_empty()));
            groups.iter().take(left).for_each(|own| rows.section(own.0, own.1));
            rows.ends()
        };
        let many = usize::from(!told.is_empty()) + groups.len();
        let (spots, size) = self.fitted(picture, (&there, many), lays);
        if !self.stands((theme, letters), picture, spots, size) {
            self.hides();
        }
    }

    /// These *spots*, *across* and *down* in all, are in the lower left corner of the *picture*;
    /// false: there is no room for them.
    fn stands(
        &self,
        (theme, letters): (&'static Theme, Letters),
        picture: Rect,
        spots: Vec<Spot>,
        [across, down]: [i32; 2],
    ) -> bool {
        let edge = letters.points(EDGE);
        if !fits(picture, [across, down]) {
            return false;
        }
        self.spots.replace(spots);
        self.rests.moves(self.window.get(), None);
        self.look.replace(Some((theme, letters)));
        self.taken.set([edge + across, edge + down]);
        let (window, x, y) = (self.window.get(), picture.left + edge, picture.bottom - edge - down);
        // Over the picture (HWND_TOP is 0), without taking the keyboard.
        SetWindowPos(window, null_mut(), x, y, across, down, 0x10 | 0x40);
        draws_anew(window, None, false);
        true
    }

    fn draw(&self, device: Pointer, whole: Rect) {
        let look = self.look.borrow();
        let Some((theme, letters)) = look.as_ref() else { return };
        let brush = Brush { device, theme, letters };
        brush.fill(whole, theme.bar);
        for own in self.spots.borrow().iter() {
            let color = if own.is_bright { theme.text } else { theme.soft };
            let mut place = own.place;
            if own.is_picture {
                own.icon.iter().for_each(|own| own.draw(device, place));
                continue;
            }
            if let Some(icon) = &own.icon {
                let right = place.left + letters.line_of(Font::Card);
                icon.draw(device, Rect { right, ..place });
                place.left = right + ICON_GAP;
            }
            brush.text(&own.text, place, own.font, color, Side::Left);
        }
    }

    fn at(&self, x: i32, y: i32) -> Option<usize> {
        let spots = self.spots.borrow();
        spots.iter().position(|own| own.press.is_some() && holds(&own.place, x, y))
    }

    /// The mouse has rested there.
    fn tells_more(&self) {
        let window = self.window.get();
        let Some(over) = self.rests.rested(window) else { return };
        let (spots, look) = (self.spots.borrow(), self.look.borrow());
        if let (Some(own), Some((theme, letters))) = (spots.get(over), look.as_ref()) {
            self.rests.shows(window, &own.hint, (theme, letters.again()), own.place);
        }
    }
}

/// What the *summary* of an object says of materials that the game itself draws in one colour
/// (`Model::sums_up`): nobody is to take white walls for a fault.
pub fn plain(summary: &str) -> Option<&str> {
    let own = summary.split("  |  ").next()?;
    own.split(" · ").find(|own| own.contains("shipped without a texture"))
}

/// What stands there, and how far it goes across and down.
fn told(letters: &Letters, own: &Shown, smalls: &Smalls, less: Less) -> (Vec<Spot>, [i32; 2]) {
    let none = |_: &str, _: i32| None;
    let smalls = (!less.is_brief).then_some(smalls);
    let mut left = less.groups;
    let mut rows = Rows::new(letters, &none, less);
    rows.text(&own.title, Font::Bold, true);
    if !own.within.is_empty() {
        rows.text(&own.within, Font::Card, false);
    }
    let labels = own.sections.iter().flat_map(|own| &own.1).chain(&own.top);
    let labels = labels.filter_map(|own| match own {
        Line::Fact(own) => Some(own.label.to_owned()),
        Line::Pictures(own, _) if smalls.is_none() => Some(own.label.to_owned()),
        _ => None,
    });
    let headings = own.sections.iter().map(|own| format!("▸ {}", own.0));
    rows.makes_room(labels.chain(headings));
    let between = rows.letters.points(EDGE);
    rows.y += between;
    for line in &own.top {
        match line {
            Line::Fact(own) => rows.line(&row_of(own)),
            Line::Pictures(own, strip) => match smalls {
                Some(smalls) => rows.pictures(strip, smalls),
                None => rows.line(&row_of(own)),
            },
            Line::Action { text, copies } => {
                let press = Press::Copies(copies.clone());
                rows.put(text, rows.left, Font::CardLink, true, Some(&press));
            }
        }
    }
    rows.y += between;
    left -= left.min(usize::from(!own.top.is_empty()));
    for (title, lines) in own.sections.iter().take(left) {
        let facts = lines.iter().filter_map(|own| match own {
            Line::Fact(own) | Line::Pictures(own, _) => Some(row_of(own)),
            Line::Action { .. } => None,
        });
        rows.section(title, &facts.collect::<Vec<_>>());
    }
    rows.ends()
}

/// There is room in the *picture* for that.
fn fits(picture: Rect, [across, down]: [i32; 2]) -> bool {
    let (wide, high) = (picture.right - picture.left, picture.bottom - picture.top);
    let fits = |own: i32, of: i32, most: f32| own as f32 <= most * of as f32;
    fits(across, wide, MOST_WIDE) && fits(down, high, MOST_HIGH)
}

/// Puts one line under the other.
struct Rows<'a> {
    letters: &'a Letters,
    icon: &'a dyn Fn(&str, i32) -> Option<Rc<Icon>>,
    spots: Vec<Spot>,
    left: i32,
    /// How far the texts stand from the labels' left edge.
    aside: i32,
    y: i32,
    wrap: i32,
    less: Less,
}

/// How much of a card there is room for.
struct Less {
    /// A list is its first name and how many more there are; textures are without pictures.
    is_brief: bool,
    /// The sections that are open.
    open: Vec<&'static str>,
    /// How many groups of lines there are.
    groups: usize,
}

/// The first of several lines, and how many more there are; None: it is one line.
fn in_brief(text: &str, copied: &str) -> Option<String> {
    let (first, _) = text.split_once('\n')?;
    let all = if copied.is_empty() { text } else { copied };
    Some(format!("{first} and {} more", all.lines().count().saturating_sub(1)))
}

fn row_of(own: &Fact) -> Row<'_> {
    (own.label, &own.text, &own.copies, &[])
}

impl<'a> Rows<'a> {
    fn new(
        letters: &'a Letters,
        icon: &'a dyn Fn(&str, i32) -> Option<Rc<Icon>>,
        less: Less,
    ) -> Self {
        let points = |own: f32| letters.points(own);
        let (left, y, wrap) = (points(EDGE) + AROUND, points(ABOVE), points(WRAP));
        Self { letters, icon, spots: Vec::new(), left, aside: 0, y, wrap, less }
    }

    /// The texts stand behind the longest of these labels.
    fn makes_room(&mut self, labels: impl Iterator<Item = String>) {
        let widest = labels.map(|own| self.letters.wide(&own, Font::Card)).max().unwrap_or(0);
        self.aside = widest + self.letters.points(ASIDE) + 2 * AROUND;
    }

    /// What was put there, and how far that goes across and down.
    fn ends(self) -> (Vec<Spot>, [i32; 2]) {
        let right = self.spots.iter().map(|own| own.place.right).max().unwrap_or(0);
        let across = right + self.letters.points(EDGE) + AROUND;
        let down = self.y + self.letters.points(ABOVE);
        (self.spots, [across, down])
    }

    /// Text at *left*, under what is there.
    fn put(&mut self, text: &str, left: i32, font: Font, is_bright: bool, press: Option<&Press>) {
        let line = self.letters.line_of(font);
        self.y += AROUND;
        for own in self.letters.lines_in(text, self.wrap, font) {
            // The sign of a section is of another font than the one that is measured.
            let more = if own.is_ascii() { 2 } else { line / 2 };
            let right = left + self.letters.wide(&own, font) + more;
            let place = Rect { left, top: self.y, right, bottom: self.y + line };
            let press = press.cloned();
            self.spots.push(Spot {
                place,
                text: own,
                font,
                is_bright,
                icon: None,
                is_picture: false,
                press,
                hint: String::new(),
            });
            self.y += line;
        }
        self.y += AROUND;
    }

    fn text(&mut self, text: &str, font: Font, is_bright: bool) {
        self.put(text, self.left, font, is_bright, None);
    }

    fn line(&mut self, row: &Row) {
        let y = self.y;
        self.put(row.0, self.left, Font::Card, false, None);
        let below = self.y;
        self.y = y;
        self.value(row);
        self.y = self.y.max(below);
    }

    fn value(&mut self, (_, text, copied, goods): &Row) {
        let press = Press::Copies((*copied).into());
        let left = self.left + self.aside;
        let short = if self.less.is_brief { in_brief(text, copied) } else { None };
        if goods.is_empty() || short.is_some() {
            let text = short.as_deref().unwrap_or(text);
            return self.put(text, left, Font::Card, true, Some(&press));
        }
        let (line, apart) = (self.letters.line_of(Font::Card), self.letters.points(APART));
        self.y += AROUND;
        let mut x = left;
        let words: Vec<String> =
            goods.iter().map(|own| format!("{} {}", own.amount, own.name)).collect();
        // What follows the goods in the text stands behind them.
        let behind = text.strip_prefix(words.join(", ").as_str()).unwrap_or("").trim();
        let is_named = goods.len() <= NAMED;
        let own = goods.iter().zip(&words).map(|(own, words)| {
            let icon = (self.icon)(&own.icon, line);
            let text = if is_named || icon.is_none() { words } else { &own.amount };
            let hint = if text == words { "" } else { words.as_str() };
            (text.as_str(), icon, hint)
        });
        let all: Vec<_> = own.chain((!behind.is_empty()).then_some((behind, None, ""))).collect();
        for (text, icon, hint) in all {
            let text = if icon.is_some() { format!(" {text}") } else { text.into() };
            let sign = if icon.is_some() { line } else { 0 };
            let sign = if icon.is_some() { sign + ICON_GAP } else { sign };
            let across = sign + self.letters.wide(&text, Font::Card) + 2;
            if x > left && x + across > left + self.wrap {
                x = left;
                self.y += line + 2 * AROUND;
            }
            let place = Rect { left: x, top: self.y, right: x + across, bottom: self.y + line };
            let (font, press) = (Font::Card, Some(press.clone()));
            let (is_bright, is_picture) = (true, false);
            let hint = hint.into();
            self.spots.push(Spot { place, text, font, is_bright, icon, is_picture, press, hint });
            x += across + apart;
        }
        self.y += line + AROUND;
    }

    /// Pictures beside each other, each with its name below, and how many more there are.
    fn pictures(&mut self, strip: &Strip, smalls: &Smalls) {
        let apart = self.letters.points(PICTURES_APART);
        let size = (self.wrap - (IN_A_ROW as i32 - 1) * apart) / IN_A_ROW as i32;
        let (font, line) = (Font::Card, self.letters.line_of(Font::Card));
        let is_one = strip.files.len() == 1;
        let measure = |own: &str| self.letters.wide(own, font);
        let files = strip.files.iter().zip(&strip.shipped).zip(&strip.captions);
        let files: Vec<_> = files.take(MOST).enumerate().collect();
        for row in files.chunks(IN_A_ROW) {
            let mut lines = 1;
            for (column, (number, ((file, shipped), caption))) in row.iter().enumerate() {
                let left = self.left + column as i32 * (size + apart);
                let place = Rect { left, top: self.y, right: left + size, bottom: self.y + size };
                // Until it is read its place stays empty.
                let found = shipped.as_ref().map_or(Some(None), |own| smalls.give(own, size));
                let press = shipped.as_ref().map(|_| Press::Enlarges(*number));
                let is_picture = found.as_ref().is_none_or(Option::is_some);
                let icon = found.flatten();
                let (text, is_bright) = (String::new(), false);
                if is_picture {
                    let hint = if press.is_some() {
                        format!("{file}\nClick to enlarge the image")
                    } else {
                        file.to_string()
                    };
                    let own = Spot { place, text, font, is_bright, icon, is_picture, press, hint };
                    self.spots.push(own);
                } else {
                    for (at, text) in
                        self.letters.lines_in(NOT_SHIPPED, size, font).into_iter().enumerate()
                    {
                        let top = self.y + at as i32 * line;
                        let place = Rect { top, bottom: top + line, ..place };
                        let press = None;
                        self.spots.push(Spot {
                            place,
                            text,
                            font,
                            is_bright,
                            icon: None,
                            is_picture,
                            press,
                            hint: file.to_string(),
                        });
                    }
                }
                let room = if is_one { self.wrap } else { size };
                let own = in_lines(caption, room, measure);
                lines = lines.max(own.len() as i32);
                for (at, text) in own.into_iter().enumerate() {
                    let wide = measure(&text) + 2;
                    let left = if is_one { left } else { left + (size - wide).max(0) / 2 };
                    let top = self.y + size + AROUND + at as i32 * line;
                    let place = Rect { left, top, right: left + wide, bottom: top + line };
                    let press = Some(Press::Copies(file.to_string()));
                    self.spots.push(Spot {
                        place,
                        text,
                        font,
                        is_bright,
                        icon: None,
                        is_picture: false,
                        press,
                        hint: format!("{file}\nClick to copy"),
                    });
                }
            }
            self.y += size + lines * line + 2 * AROUND + self.letters.points(BELOW_CAPTION);
        }
        if let Some(more) = strip.files.get(MOST..).filter(|own| !own.is_empty()) {
            let press = Press::Copies(more.join("\n"));
            let from = self.spots.len();
            self.put(&format!("and {} more", more.len()), self.left, font, false, Some(&press));
            let hint = format!("{}\nClick to copy", more.join("\n"));
            self.spots[from..].iter_mut().for_each(|own| own.hint.clone_from(&hint));
        }
    }

    /// A group that folds. Shut, it shows its first line.
    fn section(&mut self, title: &'static str, rows: &[Row]) {
        let Some(first) = rows.first() else { return };
        let is_open = self.less.open.contains(&title);
        let heading = format!("{} {title}", if is_open { "▾" } else { "▸" });
        let y = self.y;
        self.put(&heading, self.left, Font::Card, true, Some(&Press::Folds(title)));
        if is_open {
            rows.iter().for_each(|own| self.line(own));
            self.y += self.letters.points(EDGE);
        } else {
            self.y = y;
            let text = format!("{} {}", first.0, first.1);
            let below = y + self.letters.line_of(Font::Card) + 2 * AROUND;
            self.value(&("", &text, first.2, &[]));
            self.y = self.y.max(below);
        }
    }
}

impl Drop for Card {
    fn drop(&mut self) {
        forgets_state(self.window.get());
    }
}

/// # Safety
/// Only Windows calls it, with its messages for a window that keeps a `Card` or nothing.
unsafe extern "system" fn answers(window: Pointer, kind: u32, word: usize, long: isize) -> isize {
    // SAFETY: `make` gives the address of a card that stays where it is, and `drop` takes it back.
    // What this does not answer goes on to Windows as it came.
    unsafe {
        let own = state_of::<Card>(window);
        let Some(own) = own else { return DefWindowProcW(window, kind, word, long) };
        match kind {
            PAINT => paints(window, |device, whole| own.draw(device, whole)),
            PAINT_BACKGROUND => return 1,
            MOUSE_MOVE => {
                let (x, y) = (i32::from(long as u16 as i16), i32::from((long >> 16) as u16 as i16));
                let spots = own.spots.borrow();
                let over =
                    spots.iter().position(|own| !own.hint.is_empty() && holds(&own.place, x, y));
                own.rests.moves(window, over);
                let is_pressed = own.at(x, y).is_some();
                SetCursor(LoadCursorW(null_mut(), if is_pressed { HAND } else { ARROW }));
                let size = size_of::<Track>() as u32;
                let mut track = Track { size, flags: 2, window, time: 0 }; // TME_LEAVE
                TrackMouseEvent(&mut track);
            }
            SET_CURSOR if long & 0xFFFF == 1 => return 1, // it is set with each move
            MOUSE_LEFT => own.rests.moves(window, None),
            TIMER if word == Resting::TIMER => own.tells_more(),
            LEFT_UP => {
                own.rests.ends(window);
                let (x, y) = (i32::from(long as u16 as i16), i32::from((long >> 16) as u16 as i16));
                if let Some(number) = own.at(x, y) {
                    posts(GetParent(window), PRESSED, number, 0);
                }
            }
            _ => return DefWindowProcW(window, kind, word, long),
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_its_first_name_and_how_many_more() {
        assert_eq!(in_brief("a\nb", "a\nb\nc").unwrap(), "a and 2 more");
        assert_eq!(in_brief("a\nb", "").unwrap(), "a and 1 more");
        assert_eq!(in_brief("a", "a"), None);
    }

    #[test]
    fn what_the_game_ships_plain_is_taken_from_the_summary() {
        let own = "2 shipped without a texture, in one plain colour";
        let all = format!("9 triangles · 4 textured materials · {own}  |  3 placed");
        assert_eq!(plain(&all), Some(own));
        assert_eq!(plain("9 triangles · 4 textured materials  |  3 placed"), None);
    }

    #[test]
    fn what_has_no_room_is_shut_first() {
        let card = Card::new();
        card.opens("Asset|Nothing|Model|Placement");
        assert_eq!(card.opened(), "Asset|Model|Placement");
        let picture = Rect { left: 0, top: 0, right: 1000, bottom: 1000 };
        // Each open section takes 400, each group 100.
        let lays = |less: Less| {
            let open = less.open.iter().filter(|own| **own != "Placement").count() as i32;
            (Vec::new(), [100, 400 * open + 100 * less.groups as i32])
        };
        let there = ["Asset", "Model", "Files"];
        assert_eq!(card.fitted(picture, (&there, 4), lays).1, [100, 800]);
        assert_eq!(card.opened(), "Placement|Asset|Model");
        assert!(card.is_too_low_for("Asset") && !card.is_too_low_for("Model"));
        let low = Rect { bottom: 350, ..picture };
        assert_eq!(card.fitted(low, (&there, 4), lays).1, [100, 300]);
        assert_eq!(card.fitted(picture, (&there[..1], 2), lays).1, [100, 600]);
        assert!(!card.is_too_low_for("Asset"));
    }
}
