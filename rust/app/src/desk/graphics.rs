//! The panel "Graphics settings": the options menus of the game that have to do with the picture,
//! row by row as the game has them, with the levels of its engine.ini (graphics.rs). That file is
//! never written. Grey rows cannot be changed individually in this panel.
use std::cell::{Cell, RefCell};
use std::ptr::null_mut;
use std::sync::Arc;
use std::thread;

use anno_files::game::Which;
use anno_files::options_menu::{Kind as Shape, Menu, Row, menus};

use super::does::Does;
use super::look::{Font, Letters};
use super::part::{Brush, Kind, Part, Side, holds};
use super::popup::{self, Line, Under, class};
use super::{State, is};
use crate::graphics::Graphics;
use crate::pace::VSync;
use crate::shelf::Shelf;
use crate::system::*;
use crate::tour;

const PANEL: u32 = 0x00C8_0000 | 0x0200_0000; // WS_CAPTION, WS_SYSMENU, WS_CLIPCHILDREN
const ESCAPE: usize = 0x1B;
const PAD: i32 = 12;
const GAP: i32 = 4;
/// How wide the help is, and how wide and high its picture, at 100 %.
const HELP: i32 = 300;
const PICTURE: i32 = 300;
const V_SYNC: &str = "VSync";
const PRESET: &str = "GraphicsQuality";
/// Choices the panel lets the user adjust individually.
const DOES: [&str; 5] = ["ViewDistance", "Shadow", "Lighting", "AntiAlias", "Texture"];
const DOES_1800: [&str; 2] = ["Water", "Shader"];

const READS: &str = "Loading graphics settings…";
const NO_GAME: &str = "Choose a game first.";
const RESET: &str = "Restore game quality settings";
const START: &str = "Restore the game's quality preset and levels in the viewer. \
                     V-sync is a separate viewer preference. Hover over a setting for details.";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// The menu of that number.
    Menu(usize),
    /// Open the choices of that row, or turn it.
    Row(usize),
    /// Take that one of the row's choices.
    Take(usize, usize),
    Page(usize),
    Reset,
}

#[derive(Default)]
pub struct GraphicsPanel {
    window: Cell<Option<Pointer>>,
    letters: RefCell<Option<Letters>>,
    parts: RefCell<Vec<Part>>,
    near: Cell<Option<usize>>,
    /// Which of the menus is shown, and the row whose help is.
    menu: Cell<usize>,
    page: Cell<usize>,
    pages: Cell<usize>,
    row: Cell<Option<usize>>,
    /// Where the rows are, by their number in the menu, and the help.
    rows: RefCell<Vec<(usize, Rect)>>,
    help: Cell<Rect>,
    /// The game whose menus are being read.
    reads: Cell<Option<Which>>,
}

/// A preset or reset can also change the field workers and, in Anno 117, other people.
fn reload_levels(which: Which, number: impl Fn(&str) -> Option<f64>) -> Vec<Option<f64>> {
    let extra = (which == Which::Anno1800).then_some(DOES_1800).into_iter().flatten();
    DOES.into_iter().chain(extra).chain(["Feedback"]).map(number).collect()
}

/// Why the panel keeps a row read-only.
fn why_off(option: &str, which: Which) -> Option<&'static str> {
    let own = option.to_lowercase();
    let is_one = |names: &[&str]| names.iter().any(|name| own.contains(name));
    let does = which == Which::Anno1800 && DOES_1800.contains(&option) || DOES.contains(&option);
    if does || [V_SYNC, PRESET].contains(&option) {
        return None;
    }
    Some(if option == "Feedback" && which == Which::Anno117 {
        "Graphics presets can change how many workers appear in fields and which optional \
             people appear around buildings. Crowds cannot be adjusted separately here."
    } else if option == "Feedback" && which == Which::Anno1800 {
        "Graphics presets can change how many workers appear in fields. The app does not \
             use Feedback Quality to thin out people around buildings."
    } else if option == "Object" {
        "The app uses View Distance when choosing how much detail to draw. It does not \
             apply Object Quality as a separate setting."
    } else if option == "Water" && which == Which::Anno117 {
        "The app uses Lighting Quality for water reflections. It does not apply Water \
             Quality separately."
    } else if option == "Terrain" {
        "The app does not use Terrain Quality when drawing the ground."
    } else if is_one(&["reflex", "xell", "antilag"]) {
        "This low-latency mode is unavailable in the viewer."
    } else if is_one(&["framegen"]) {
        "The app draws each frame itself without frame generation."
    } else if is_one(&["dlss", "xess", "fsr", "upscaling"]) {
        "The app draws at full size without upscaling."
    } else if is_one(&["raytracing"]) {
        "The viewer does not support ray tracing."
    } else if own == "posteffects" && which == Which::Anno1800 {
        "The app does not use Post-Processing to switch light shafts on or off."
    } else if is_one(&["windowmode"]) {
        "Press F11 to switch between windowed and full screen."
    } else if is_one(&["resolution", "adapter", "gamma", "fps", "hdr", "colorblind", "sun"]) {
        "This display setting cannot be changed in this panel."
    } else {
        "This setting is read-only in the app."
    })
}

/// What is not as in the game of a row that works.
fn remark(option: &str, which: Which) -> Option<&'static str> {
    match (option, which) {
        (V_SYNC, _) => {
            Some("V-sync is saved separately. Restoring quality settings keeps this choice.")
        }
        ("AntiAlias", Which::Anno117) => Some(
            "Requires Lighting > Anti-aliasing. TAA needs game lighting. \
             Studio lighting, wireframe and face highlighting use multisampling when available.",
        ),
        ("AntiAlias", Which::Anno1800) => {
            Some("Requires Lighting > Anti-aliasing. Turning it off keeps the selected level.")
        }
        ("Shader", Which::Anno1800) => Some(
            "Controls highlight stability, blending between shadow cascades and dithering \
             to reduce color banding. The viewer does not render rain, drifting snow or \
             industrial smoke.",
        ),
        _ => None,
    }
}

/// Whether the row is seen, by its condition and what is chosen. The game asks the graphics card
/// for some of them; here such a row is seen when something is chosen in it.
fn is_seen(row: &Row, own: &Graphics) -> bool {
    let asked = row.condition.strip_prefix("Options:IsUpscalingTypeEnabled(");
    if let Some(kind) = asked.and_then(|own| own.strip_suffix(')')) {
        return own.number("UpscalingIndex") == kind.parse().ok();
    }
    row.condition.is_empty()
        || row.kind == Shape::Headline
        || own.number(&row.option).is_some_and(|own| own > 0.0)
}

/// Reserve the footer and its margins before fitting whole rows.
fn rows_per_page(height: i32, top: i32, high: i32) -> usize {
    ((height - top - high - 2 * PAD) / (high + GAP)).max(1) as usize
}

impl GraphicsPanel {
    fn redraws(&self) {
        if let Some(window) = self.window.get() {
            draws_anew(window, None, false);
        }
    }

    fn act(&self, x: i32, y: i32) -> Option<Act> {
        let parts = self.parts.borrow();
        let own = parts.iter().find(|own| own.is_used() && holds(&own.place, x, y))?;
        if let Some(Does::Graphics(act)) = own.does { Some(act) } else { None }
    }

    /// The mouse is there: which part lights up, and whose help is shown.
    fn nears(&self, x: i32, y: i32) {
        let near =
            self.parts.borrow().iter().position(|own| own.is_used() && holds(&own.place, x, y));
        let row = self.rows.borrow().iter().find(|own| holds(&own.1, x, y)).map(|own| own.0);
        let before = (self.near.get(), self.row.get());
        self.near.set(near);
        self.row.set(row.or(before.1)); // the last one stays
        if before != (self.near.get(), self.row.get()) {
            self.redraws();
        }
    }
}

impl State {
    /// Open the panel, or bring it to the front.
    pub(super) fn sets_graphics(&self) {
        let own = &self.graphics;
        if let Some(window) = own.window.get() {
            SetFocus(window);
            return;
        }
        own.letters.replace(Some(self.own_letters()));
        let picture = self.places.get().picture;
        let mut at = Point { x: picture.left + PAD, y: picture.top + PAD };
        let class = class("AnnoGraphics", answers);
        let owner = self.window.get();
        {
            ClientToScreen(owner, &mut at);
            let title = "Graphics settings";
            let window = makes_window(&class, title, [0, PANEL], [at.x, at.y, 10, 10], owner);
            if window.is_null() {
                return self.say(crate::window::failed("the graphics settings"));
            }
            own.window.set(Some(window));
            let is_dark = i32::from(self.theme().name != "light");
            sets_frame(window, DARK_TITLE, is_dark);
            keeps_state(window, &raw const *self);
        }
        self.lays_graphics();
        if let Some(window) = own.window.get() {
            ShowWindow(window, SHOWN);
        }
    }

    /// Something that the panel shows was read or chosen elsewhere.
    pub(super) fn graphics_changed(&self) {
        if self.graphics.window.get().is_some() {
            self.lays_graphics();
        }
    }

    /// It has another scale now; *long*: where Windows wants it, or 0.
    pub(super) fn scales_graphics(&self, long: isize) {
        let own = &self.graphics;
        if let Some(window) = own.window.get() {
            self.letters_anew(window, long, (&own.letters, &[]));
            self.lays_graphics();
        }
    }

    fn shuts_graphics(&self) {
        let own = &self.graphics;
        own.parts.take();
        own.rows.take();
        own.near.set(None);
        own.row.set(None);
        own.page.set(0);
        if let Some(window) = own.window.take() {
            forgets_state(window);
            DestroyWindow(window);
        }
    }

    /// A key while the panel has them; whether it was one of its own.
    pub(super) fn keys_of_graphics(&self, root: Pointer, key: usize) -> bool {
        if self.graphics.window.get() != Some(root) {
            return false;
        }
        match key {
            ESCAPE => self.shuts_graphics(),
            super::PAGE_UP | super::PAGE_DOWN => self.turns_settings(key == super::PAGE_DOWN),
            _ => return false,
        }
        true
    }

    fn turns_settings(&self, next: bool) {
        let page = self.graphics.page.get();
        let to = if next { page + 1 } else { page.saturating_sub(1) };
        if page != to && to < self.graphics.pages.get() {
            self.does_graphics(Act::Page(to));
        }
    }

    pub(super) fn does_graphics(&self, act: Act) {
        let own = &self.graphics;
        match act {
            Act::Menu(number) => {
                own.menu.set(number);
                own.page.set(0);
                own.row.set(None);
                self.lays_graphics();
            }
            Act::Page(page) => {
                own.page.set(page);
                own.near.set(None);
                own.row.set(None);
                self.lays_graphics();
            }
            Act::Row(number) => self.asks_level(number),
            Act::Take(number, level) => {
                let Some(option) = self.row_of(number).map(|own| own.option) else { return };
                self.changes(|own| own.sets(&option, level));
            }
            Act::Reset => self.changes(Graphics::resets),
        }
    }

    /// For a tour: the rows with choices that do something, each with its number, its levels and
    /// the one that is taken.
    pub(super) fn levels_of_graphics(&self) -> Vec<(usize, Row, Vec<String>, Option<usize>)> {
        let Some(shelf) = self.shelf() else { return Vec::new() };
        let of = |own: &(usize, Rect)| {
            let row = self.row_of(own.0)?;
            let Shape::Choice(names) = &row.kind else { return None };
            why_off(&row.option, shelf.which()).is_none().then_some(())?;
            let taken = with(&shelf, |all| all.number(&row.option)).map(|own| own as usize);
            Some((own.0, row.clone(), names.iter().map(ToString::to_string).collect(), taken))
        };
        self.graphics.rows.borrow().iter().filter_map(of).collect()
    }

    /// Row *number* of the menu that is shown.
    fn row_of(&self, number: usize) -> Option<Row> {
        let shelf = self.shelf()?;
        let menus = shelf.menus.get()?.as_ref().ok()?;
        menus.get(self.graphics.menu.get())?.rows.get(number).cloned()
    }

    /// Open the choices of a row under it, or turn a switch.
    fn asks_level(&self, number: usize) {
        let (Some(row), Some(shelf)) = (self.row_of(number), self.shelf()) else { return };
        if row.option == V_SYNC {
            let way = if self.now().waits == VSync::Off { VSync::On } else { VSync::Off };
            return self.does(Does::Wait(way));
        }
        let Shape::Choice(names) = &row.kind else { return };
        let taken = with(&shelf, |own| own.number(&row.option));
        let lines: Vec<Line> = names
            .iter()
            .enumerate()
            .map(|(level, name)| {
                let is_on = taken == Some(level as f64);
                Line::choice(name.as_str(), is_on, Does::Graphics(Act::Take(number, level)))
            })
            .collect();
        let does = Some(Does::Graphics(Act::Row(number)));
        let place = {
            let parts = self.graphics.parts.borrow();
            parts.iter().find(|own| own.does == does).map(|own| own.place)
        };
        let (Some(place), Some(window)) = (place, self.graphics.window.get()) else { return };
        let mut at = Point { x: place.left, y: place.bottom };
        ClientToScreen(window, &mut at);
        let (above, least) = (at.y - (place.bottom - place.top), place.right - place.left);
        let under = Under { x: at.x, y: at.y, above, least };
        let letters = self.own_letters();
        if tour::is_on() {
            return self.tells_menu(&lines);
        }
        if let Some(does) = popup::ask(window, &lines, self.theme(), &letters, under) {
            self.does(does);
        }
    }

    /// Change the settings of the game that is shown, keep them, and read the object again when
    /// that makes it another one.
    fn changes(&self, change: impl FnOnce(&mut Graphics)) {
        let Some(shelf) = self.shelf() else { return };
        let (is_other, name, written) = with(&shelf, |own| {
            let levels = |own: &Graphics| reload_levels(own.which, |name| own.number(name));
            let before = levels(own);
            change(own);
            let is_other = levels(own) != before;
            (is_other, own.name(), own.written())
        });
        self.keeps(name, &written);
        if is_other {
            let picks = self.plays.borrow().picks;
            self.picks(picks);
        }
        self.lays_graphics();
    }

    /// A game was read anew: its menus are too.
    pub(super) fn forgets_menus(&self) {
        self.graphics.reads.set(None);
    }

    /// The menus of the game; None: they are not there yet, or it says why.
    fn menus_of(&self, shelf: &Arc<Shelf>) -> Result<Vec<Menu>, String> {
        if let Some(own) = shelf.menus.get() {
            return own.clone();
        }
        let which = shelf.which();
        if self.graphics.reads.replace(Some(which)) != Some(which) {
            let (shelf, reporter) = (shelf.clone(), self.reporter.clone());
            thread::spawn(move || {
                shelf.menus.get_or_init(|| menus(&shelf.game));
                reporter.redraws();
            });
        }
        Err(READS.into())
    }

    /// Put all of it in its place, and make the window as large as that.
    fn lays_graphics(&self) {
        let own = &self.graphics;
        let borrowed = own.letters.borrow();
        let (Some(letters), Some(window)) = (borrowed.as_ref(), own.window.get()) else { return };
        let shelf = self.shelf();
        let none = if self.which.get().is_some() { READS } else { NO_GAME };
        let menus = shelf.as_ref().map_or(Err(none.into()), |own| self.menus_of(own));
        let title = shelf.as_ref().map_or(String::new(), |own| format!(" of {}", is(own.which())));
        let title = format!("Graphics settings{title}");
        let mut inside = Rect::default();
        let (mut whole, mut before) = (Rect::default(), Rect::default());
        GetWindowRect(window, &mut whole);
        GetClientRect(window, &mut before);
        let free = screen_of(window).free;
        let frame_x = whole.right - whole.left - before.right;
        let frame_y = whole.bottom - whole.top - before.bottom;
        let width = free.right - free.left - frame_x;
        let height = free.bottom - free.top - frame_y;
        match (shelf, menus) {
            (Some(shelf), Ok(menus)) => {
                own.menu.set(own.menu.get().min(menus.len() - 1));
                inside = self.lays_rows(&shelf, &menus, letters, width, height);
            }
            (_, why) => {
                let why = why.err().unwrap_or_default();
                inside.right = 2 * PAD + letters.wide(&why, Font::Usual).max(letters.scaled(HELP));
                inside.bottom = 2 * PAD + letters.high;
                let place =
                    Rect { left: PAD, top: PAD, right: inside.right, bottom: PAD + letters.high };
                let kind = Kind::Label(Font::Usual, self.theme().text, Side::Left);
                own.parts.replace(vec![Part::new(place, kind, why, None)]);
                own.rows.take();
                own.pages.set(0);
                own.help.set(Rect::default());
            }
        }
        {
            let across = inside.right + frame_x;
            let down = inside.bottom + frame_y;
            let x = whole.left.min(free.right - across).max(free.left);
            let y = whole.top.min(free.bottom - down).max(free.top);
            drop(borrowed);
            SetWindowPos(window, null_mut(), x, y, across, down, NO_ACTIVATE_NO_ORDER);
            labels(window, &title);
        }
        own.redraws();
    }

    /// The menu that is chosen, row by row, and the help beside it; how large that is.
    fn lays_rows(
        &self,
        shelf: &Arc<Shelf>,
        menus: &[Menu],
        letters: &Letters,
        width: i32,
        height: i32,
    ) -> Rect {
        let (own, theme) = (&self.graphics, self.theme());
        let wide_of = |text: &str| letters.wide(text, Font::Usual);
        // As wide as the widest of all menus: the window does not jump from one to the other.
        let all = || menus.iter().flat_map(|own| &own.rows);
        let label = all().map(|own| wide_of(&own.title)).max().unwrap_or(0);
        let names = all().filter_map(|own| match &own.kind {
            Shape::Choice(names) => Some(names),
            _ => None,
        });
        let choice = names.flatten().map(|own| wide_of(own)).max().unwrap_or(0) + 40;
        let (left, right) = (PAD + label + 2 * PAD, PAD + label + 2 * PAD + choice);
        let (high, mut top) = (letters.high, PAD);
        let (mut parts, mut rows) = (Vec::new(), Vec::new());
        if menus.len() > 1 {
            let mut from = PAD;
            for (number, menu) in menus.iter().enumerate() {
                let to = from + wide_of(&menu.title) + 2 * PAD;
                let place = Rect { left: from, top, right: to, bottom: top + high };
                let kind = Kind::Segment(number == own.menu.get());
                let does = Some(Does::Graphics(Act::Menu(number)));
                parts.push(Part::new(place, kind, &*menu.title, does));
                from = to;
            }
            top += high + PAD;
        }
        let waits = self.now().waits == VSync::On;
        let row = |(number, row): (usize, &Row), own: &Graphics| {
            let off = why_off(&row.option, own.which);
            let does = if off.is_none() { Does::Graphics(Act::Row(number)) } else { Does::NotNow };
            let number = own.number(&row.option);
            let (kind, text) = match &row.kind {
                Shape::Headline => return None,
                Shape::Choice(names) => {
                    let name = number.and_then(|own| names.get(own as usize)).cloned();
                    (Kind::Choice, name.unwrap_or("–".into()))
                }
                Shape::Switch if row.option == V_SYNC => {
                    (Kind::Check(waits), if waits { "On" } else { "Off" }.into())
                }
                Shape::Switch => match number {
                    Some(own) => {
                        (Kind::Check(own > 0.0), if own > 0.0 { "On" } else { "Off" }.into())
                    }
                    None => (Kind::Label(Font::Usual, theme.off, Side::Left), "–".into()),
                },
                Shape::Slider => {
                    let text = number.map_or("–".into(), |own| format!("{own}"));
                    (Kind::Label(Font::Usual, theme.off, Side::Left), text)
                }
            };
            Some((kind, text, does))
        };
        let per_page = rows_per_page(height, top, high);
        let start = top;
        let is_changed = with(shelf, |settings| {
            let visible: Vec<_> = menus[own.menu.get()]
                .rows
                .iter()
                .enumerate()
                .filter(|(_, row)| is_seen(row, settings))
                .collect();
            let pages = visible.len().div_ceil(per_page).max(1);
            own.pages.set(pages);
            let page = own.page.get().min(pages - 1);
            own.page.set(page);
            for (number, one) in visible.into_iter().skip(page * per_page).take(per_page) {
                let place = Rect { left: PAD, top, right, bottom: top + high };
                match row((number, one), settings) {
                    Some((kind, text, does)) => {
                        let color = if does == Does::NotNow { theme.off } else { theme.text };
                        let name = Kind::Label(Font::Usual, color, Side::Left);
                        parts.push(Part::new(place, name, &*one.title, None));
                        parts.push(Part::new(Rect { left, ..place }, kind, text, Some(does)));
                        rows.push((number, place));
                    }
                    None => {
                        let name = Kind::Label(Font::Bold, theme.text, Side::Left);
                        parts.push(Part::new(place, name, &*one.title, None));
                    }
                }
                top += high + GAP;
            }
            !settings.is_as_in_game()
        });
        if own.pages.get() > 1 {
            top = start + per_page as i32 * (high + GAP);
        }
        let does = if is_changed { Does::Graphics(Act::Reset) } else { Does::NotNow };
        let wide = wide_of(RESET) + 2 * PAD;
        let place = Rect { left: PAD, top: top + PAD, right: PAD + wide, bottom: top + PAD + high };
        parts.push(Part::new(place, Kind::Button, RESET, Some(does)));
        let pages = own.pages.get();
        let mut end = right.max(place.right);
        if pages > 1 {
            let page = own.page.get();
            let mut x = place.right + PAD;
            for (text, target, kind) in [
                ("‹".to_string(), page.checked_sub(1), Kind::Button),
                (
                    format!("{} / {pages}", page + 1),
                    None,
                    Kind::Label(Font::Usual, theme.text, Side::Middle),
                ),
                ("›".to_string(), (page + 1 < pages).then_some(page + 1), Kind::Button),
            ] {
                let right = x + (wide_of(&text) + PAD).max(high);
                let rect = Rect { left: x, right, ..place };
                let does = target.map_or(Does::NotNow, |p| Does::Graphics(Act::Page(p)));
                parts.push(Part::new(rect, kind, text, Some(does)));
                end = end.max(right);
                x = right + GAP;
            }
        }
        let from = end + 2 * PAD;
        let to = (from + letters.scaled(HELP)).min(width - PAD);
        let help =
            (to > from).then_some(Rect { left: from, top: PAD, right: to, bottom: place.bottom });
        own.help.set(help.unwrap_or_default());
        own.parts.replace(parts);
        own.rows.replace(rows);
        Rect { left: 0, top: 0, right: to.max(end) + PAD, bottom: place.bottom + PAD }
    }

    fn draws_graphics(&self, device: Pointer, inside: Rect) {
        let (own, theme) = (&self.graphics, self.theme());
        let letters = own.letters.borrow();
        let Some(letters) = letters.as_ref() else { return };
        let brush = Brush { device, theme, letters };
        brush.fill(inside, theme.panel);
        for (number, part) in own.parts.borrow().iter().enumerate() {
            brush.draw(part, own.near.get() == Some(number));
        }
        let help = own.help.get();
        if help.right == 0 {
            return;
        }
        let edge = help.left - PAD;
        brush.fill(Rect { left: edge, right: edge + 1, ..help }, theme.line);
        let mut top = help.top;
        let mut writes = |text: &str, font: Font, color: u32| {
            for line in letters.lines_in(text, help.right - help.left, font) {
                let bottom = top + letters.line_of(font);
                brush.text(&line, Rect { top, bottom, ..help }, font, color, Side::Left);
                top = bottom;
            }
            top += PAD / 2;
        };
        let Some(row) = own.row.get().and_then(|own| self.row_of(own)) else {
            return writes(START, Font::Usual, theme.soft);
        };
        writes(&row.title, Font::Bold, theme.text);
        writes(&row.help, Font::Usual, theme.text);
        let which = self.shelf().map(|own| own.game.which);
        let says = |own| why_off(&row.option, own).or_else(|| remark(&row.option, own));
        if let Some(own) = which.and_then(says) {
            writes(own, Font::Usual, theme.soft);
        }
        let size = letters.scaled(PICTURE).min(help.right - help.left).min(help.bottom - top);
        if size <= 0 {
            return;
        }
        if let Some(shelf) = self.shelf()
            && let Some(icon) = self.icons.give(&shelf, &row.picture, size)
        {
            icon.draw(device, Rect { top, bottom: top + size, ..help });
        }
    }
}

fn with<T>(shelf: &Shelf, does: impl FnOnce(&mut Graphics) -> T) -> T {
    does(&mut shelf.graphics.lock().unwrap_or_else(|own| own.into_inner()))
}

/// # Safety
/// Only Windows calls it, with its messages for a window that keeps a `State` or nothing.
unsafe extern "system" fn answers(window: Pointer, kind: u32, word: usize, long: isize) -> isize {
    // SAFETY: `Desk` has the state in a box, and the address is taken back before that goes; it is
    // changed through its own cells only. What Windows sent goes back to it as it came.
    let Some(state) = (unsafe { state_of::<State>(window) }) else {
        // SAFETY: the message goes on to Windows as it came.
        return unsafe { DefWindowProcW(window, kind, word, long) };
    };
    let own = &state.graphics;
    let (x, y) = (i32::from(long as u16 as i16), i32::from((long >> 16) as u16 as i16));
    match kind {
        PAINT => paints(window, |device, inside| state.draws_graphics(device, inside)),
        PAINT_BACKGROUND => return 1,
        MOUSE_MOVE => own.nears(x, y),
        WHEEL => state.turns_settings(((word >> 16) as i16) < 0),
        LEFT_DOWN | DOUBLE_CLICK => {
            SetFocus(window);
            if let Some(act) = own.act(x, y) {
                state.does_graphics(act);
            }
        }
        SCALE_CHANGED => state.scales_graphics(long),
        CLOSE => state.shuts_graphics(),
        // SAFETY: the message goes on to Windows as it came.
        _ => return unsafe { DefWindowProcW(window, kind, word, long) },
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_work_areas_keep_the_reset_and_every_row_accessible() {
        for (height, high, count, menus) in [(700, 37, 17, 1), (480, 25, 27, 2), (1080, 25, 17, 1)]
        {
            let top = PAD + if menus > 1 { high + PAD } else { 0 };
            let page = rows_per_page(height, top, high);
            let rows: Vec<_> = (0..count).collect();
            let pages: Vec<_> = rows.chunks(page).collect();
            assert_eq!(pages.len() > 1, height < 1080);
            for visible in pages {
                assert!(top + visible.len() as i32 * (high + GAP) + 2 * PAD + high <= height);
            }
        }
    }

    #[test]
    fn quality_reset_excludes_the_viewer_sync_preference() {
        for game in [Which::Anno1800, Which::Anno117] {
            assert!(remark(V_SYNC, game).unwrap().contains("saved separately"));
            assert_eq!(
                reload_levels(game, |_| None),
                reload_levels(game, |name| (name == V_SYNC).then_some(1.0))
            );
        }
    }

    #[test]
    fn what_works_and_what_says_why_not() {
        let [old, new] = [Which::Anno1800, Which::Anno117];
        let does = [V_SYNC, PRESET, DOES[0], DOES[1], DOES[2], DOES[3]];
        assert!(does.iter().all(|own| why_off(own, old).is_none() && why_off(own, new).is_none()));
        assert!(why_off("Water", old).is_none());
        assert!(why_off("UpscalingIndex", new).unwrap().contains("upscaling"));
        assert!(why_off("Raytracing", new).unwrap().contains("ray tracing"));
        assert!(why_off("Water", new).unwrap().contains("Lighting Quality"));
        assert!(why_off("Texture", old).is_none() && why_off("Texture", new).is_none());
        assert!(why_off("Posteffects", old).unwrap().contains("light shafts"));
        for game in [old, new] {
            let help = remark("AntiAlias", game).unwrap();
            assert!(help.contains("Requires Lighting > Anti-aliasing"));
            assert_eq!(help.contains("TAA needs game lighting"), game == Which::Anno117);
            assert!(why_off("AntiAlias", game).is_none());
        }
    }

    #[test]
    fn changing_only_feedback_in_a_preset_or_reset_reloads_both_games() {
        for game in [Which::Anno117, Which::Anno1800] {
            let baseline = reload_levels(game, |_| Some(0.0));
            let changed = |key| reload_levels(game, |name| Some(f64::from(name == key)));
            assert_ne!(baseline, changed("Feedback"));
            assert_eq!(baseline, changed("Object"));
            for key in ["Water", "Shader"] {
                assert_eq!(baseline != changed(key), game == Which::Anno1800);
            }
            assert!(why_off("Object", game).unwrap().contains("View Distance"));
            let help = why_off("Feedback", game).unwrap();
            assert!(help.contains("fields"));
            assert_eq!(help.contains("optional"), game == Which::Anno117);
        }
    }
}
