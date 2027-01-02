//! The Images page of an object: the pictures that its .cfg names, as cards beside each other
//! (app/picture_grid.py and the gallery of app/anno_asset_browser.py). A thread reads them.
use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};

use anno_export::any::{any, unread};
use anno_files::cfg::{Node, resolved};
use anno_files::game::{Game, Which};
use anno_render::unpacked::Pixels;

use super::Reporter;
use super::does::Does;
use super::icons::Icon;
use super::list::thousands;
use super::look::{Font, Letters, Theme};
use super::part::{AROUND_TILE, Brush, Kind, Part, Side, holds};
use super::zoom::{self, Zoom};
use super::{report, title};
use crate::shelf::Shelf;
use crate::system::*;

const ENDINGS: [&str; 9] =
    [".dds", ".png", ".tga", ".bmp", ".jpg", ".jpeg", ".psd", ".tif", ".tiff"];
/// What a picture is, by a piece of its name (`_texture_role`).
const ROLES: [(&str, &str); 13] = [
    ("_diff", "Color"),
    ("albedo", "Color"),
    ("_color", "Color"),
    ("_norm", "Normal"),
    ("_metal", "Metal"),
    ("_rgh", "Rough"),
    ("_rough", "Rough"),
    ("_height", "Height"),
    ("_disp", "Height"),
    ("_mask", "Mask"),
    ("_ao", "AO"),
    ("_emis", "Glow"),
    ("", OTHER),
];
const OTHER: &str = "Texture"; // whose name says no kind
const ORDER: [&str; 9] =
    ["Color", "Normal", "Metal", "Rough", "Height", "Mask", "AO", "Glow", OTHER];
const FEW: usize = 8; // so many are seen at a glance: no choice of kinds
const LARGEST: u32 = 512; // read for a card
const WHOLE: u32 = 4096; // read for one alone
const FIRST: usize = 24; // pictures of the list, as in the Python program
const GAP: i32 = 10;
const EDGE: i32 = AROUND_TILE; // in a card

/// A shipped picture: its file, how large it is there, and a copy; None: it cannot be read.
pub struct Picture {
    file: String,
    size: [u32; 2],
    pixels: Option<Pixels>,
    /// Why there are none; "": there are.
    why: String,
    /// Its archive, and how many bytes it has there.
    from: String,
}

/// What the thread has found of a .cfg.
pub enum Found {
    /// The pictures that it names, in their order.
    Names(Vec<String>),
    Thumbnail(Picture),
    Whole(Picture),
}

/// What is to be read.
pub enum What {
    /// All pictures that the .cfg names, small.
    OfObject,
    /// These, small.
    Files(Vec<String>),
    /// This one, whole.
    Alone(String),
}

/// The game, whose pictures they are (`Images::of`), and which.
pub type Asked<S = Shelf> = (Arc<S>, String, What);

fn role_of(file: &str) -> &'static str {
    let name = file.rsplit('/').next().unwrap_or(file).to_lowercase();
    ROLES.iter().find(|own| name.contains(own.0)).map_or(OTHER, |own| own.1)
}

/// Whether alpha holds a value of its own (gloss, AO) and not how see-through the picture is.
fn is_data(file: &str) -> bool {
    !["Color", OTHER].contains(&role_of(file))
}

pub fn is_picture(file: &str) -> bool {
    ENDINGS.iter().any(|ending| file.ends_with(ending))
}

/// Pictures that the engine takes when there is none: glb_materials.is_engine_placeholder.
fn is_stand_in(file: &str) -> bool {
    let name = file.rsplit('/').next().unwrap_or(file);
    let begins = ["model", "height", "mask", "normal", "diffuse"];
    let begins = begins.iter().any(|own| name.starts_with(&format!("default_{own}")));
    let plain = ["white", "black", "grey", "gray", "placeholder", "dummy"];
    let plain = name.strip_suffix(".dds").is_some_and(|own| plain.contains(&own));
    let folder = file.contains("/engine/default_") || file.contains("/engine/defaults/");
    begins || plain || folder
}

/// The name of a surface: its file without what kind of picture it is.
fn surface_of(file: &str) -> &str {
    let stem = file.rsplit_once('.').map_or(file, |own| own.0);
    let name = stem.rfind('/').map_or(0, |at| at + 1);
    let kinds = ROLES.iter().filter(|own| !own.0.is_empty());
    let cut = kinds.filter_map(|own| stem[name..].find(own.0)).min();
    cut.map_or(stem, |at| &stem[..name + at])
}

/// The pictures of one surface side by side, its colour first; the surfaces stay as they came.
fn sorted(mut files: Vec<String>) -> Vec<String> {
    let mut surfaces: Vec<String> = Vec::new();
    for own in files.iter().map(|own| surface_of(own)) {
        if !surfaces.iter().any(|known| known == own) {
            surfaces.push(own.into());
        }
    }
    let place = |all: &[&str], own: &str| all.iter().position(|known| *known == own);
    let known: Vec<&str> = surfaces.iter().map(String::as_str).collect();
    files.sort_by_key(|own| (place(&known, surface_of(own)), place(&ORDER, role_of(own))));
    files
}

/// Every shipped picture that *cfg* names, each once.
pub(super) fn names(game: &Game, cfg: &str) -> Result<Vec<String>, String> {
    let root = Node::read(&String::from_utf8_lossy(&game.bytes(cfg)?));
    let (mut found, mut left): (Vec<String>, _) = (Vec::new(), vec![&root]);
    while let Some(node) = left.pop() {
        left.extend(node.children.iter().rev());
        let low = node.text.trim().to_lowercase();
        if !ENDINGS.iter().any(|own| low.ends_with(own)) {
            continue;
        }
        let Some(file) = game.pick(&resolved(cfg, &low)) else { continue };
        if !is_stand_in(&file) && !found.contains(&file) {
            found.push(file);
        }
    }
    Ok(sorted(found))
}

/// The file with the most detail among those that differ from *file* in the number of their lod.
fn finest(file: &str, shipped: impl Fn(&str) -> Option<String>) -> String {
    let digit =
        |at: usize| file.as_bytes().get(at + 3).is_some_and(|own| (b'0'..=b'4').contains(own));
    let Some(at) = file.match_indices("lod").map(|own| own.0).find(|&at| digit(at)) else {
        return file.into();
    };
    let all = (0..4).map(|level| format!("{}lod{level}{}", &file[..at], &file[at + 4..]));
    let is_there = |own: &String| shipped(own).as_ref() == Some(own);
    all.into_iter().find(is_there).unwrap_or_else(|| file.into())
}

/// The archive of a file, and how large it is.
pub fn from(game: &Game, file: &str) -> String {
    let archive = game.archive_of(file).unwrap_or_default();
    format!("{archive}   {}", report::size(game.size(file).unwrap_or_default()))
}

fn picture(game: &Game, file: &str, most: u32) -> Picture {
    let read =
        game.bytes(file).and_then(|own| any(&own, most as usize).ok_or_else(|| unread(&own)));
    let (found, why) = match read {
        Ok(own) => (Some(own), String::new()),
        Err(why) => (None, why),
    };
    let (size, pixels) = found.unzip();
    let size = size.unwrap_or_default().map(|own| own as u32);
    Picture { file: file.into(), size, pixels, why, from: from(game, file) }
}

/// An enlargement takes priority over the next thumbnail but leaves the rest of the grid
/// available for Esc. Another grid or mounted source replaces the current one.
fn read_grid<S>(
    asked: &Receiver<Asked<S>>,
    shelf: &Arc<S>,
    cfg: &str,
    files: Vec<String>,
    mut load: impl FnMut(&str, u32) -> Picture,
    mut report: impl FnMut(Found),
) -> Option<Asked<S>> {
    for file in files {
        report(Found::Thumbnail(load(&file, LARGEST)));
        loop {
            let mut large = None;
            for next in asked.try_iter() {
                match next {
                    (other, of, What::Alone(path)) if of == cfg && Arc::ptr_eq(shelf, &other) => {
                        large = Some(path);
                    }
                    // Leave any requests following a new grid in the queue. Opening a
                    // standalone file sends Files and Alone together.
                    other => return Some(other),
                }
            }
            let Some(path) = large else { break };
            report(Found::Whole(load(&path, WHOLE)));
        }
    }
    None
}

/// Reads what is asked for until the window is gone. Only the last object that was asked for
/// counts, so it looks for another one after each picture.
pub fn reads(asked: &Receiver<Asked>, reporter: &Reporter) {
    let mut next = asked.recv().ok();
    while let Some((shelf, cfg, what)) = next.take() {
        if let What::Alone(file) = what {
            reporter.pictures(&shelf, &cfg, Found::Whole(picture(&shelf.game, &file, WHOLE)));
        } else {
            let files = match what {
                What::Files(files) => {
                    files.iter().map(|own| finest(own, |own| shelf.game.pick(own))).collect()
                }
                _ => names(&shelf.game, &cfg).unwrap_or_else(|why| {
                    crate::window::say(&format!("{cfg}: {why}"));
                    Vec::new()
                }),
            };
            reporter.pictures(&shelf, &cfg, Found::Names(files.clone()));
            next = read_grid(
                asked,
                &shelf,
                &cfg,
                files,
                |file, size| picture(&shelf.game, file, size),
                |found| reporter.pictures(&shelf, &cfg, found),
            );
        }
        next = next.or_else(|| asked.recv().ok());
    }
}

struct Card {
    file: String,
    picture: Option<Picture>,
    /// As large as it was shown last.
    icon: Option<(i32, Rc<Icon>)>,
}

#[derive(Default)]
pub struct Images {
    /// Whose pictures these are; "": nobody's.
    of: RefCell<String>,
    /// The game that they are from.
    which: Cell<Option<Which>>,
    /// What stands over those of the list; "": they are those of an object.
    title: RefCell<String>,
    /// None: it is not known yet which there are.
    cards: RefCell<Option<Vec<Card>>>,
    /// Only pictures of that kind; "": all.
    role: Cell<&'static str>,
    /// The one that is seen alone, a number among the cards, and its whole picture.
    alone: Cell<Option<usize>>,
    whole: RefCell<Option<Card>>,
    /// The one that is read now to come after it; "": none.
    next: RefCell<String>,
    /// How that is looked at, and where; empty: it is not there.
    zoom: Zoom,
    shown_at: Cell<Rect>,
    /// They are the textures of a part of that object; "": of none. One is always seen alone.
    of_part: RefCell<String>,
    /// Only the current full image can select the Blender render tab.
    still: Cell<bool>,
    /// How many cards stand side by side, and where: the top of the first row, the height of
    /// one, and the room.
    grid: Cell<(usize, i32, i32, Rect)>,
    /// How far it is scrolled, and how far that can go.
    down: Cell<i32>,
    most: Cell<i32>,
}

/// What stands over *shown* pictures of the *many* in the list.
fn title(shown: usize, many: usize) -> String {
    match many {
        1 => "1 image".into(),
        _ if many > shown => format!("First {shown} of {} images", thousands(many)),
        _ => format!("{many} images"),
    }
}

/// Columns, the width of a card, and that of its picture, for *many* pictures in a room.
fn columns(many: usize, (wide, high): (i32, i32), least: i32) -> (i32, i32, i32) {
    let own = if many <= 48 {
        (many.max(1) as f64 * f64::from(wide) / f64::from(high.max(1))).sqrt().ceil() as i32
    } else {
        wide / 210
    };
    let own = own.clamp(2, 8).min((wide - GAP) / (least + GAP)).max(1);
    let card = ((wide - GAP * (own + 1)) / own).min(least.max(260)).max(130);
    (own, card, (card - 2 * EDGE).max(96))
}

/// The place that a key leads to from place *at* of *many*; the same one at an edge.
fn moved(at: usize, key: usize, across: usize, many: usize) -> Option<usize> {
    let first = at - at % across;
    let to = match key {
        0x25 => at.checked_sub(1),      // left
        0x27 => Some(at + 1),           // right
        0x26 => at.checked_sub(across), // up
        // The last row can be shorter.
        0x28 if at + across >= many && at / across < (many - 1) / across => Some(many - 1),
        0x28 => Some(at + across),
        0x24 => Some(first),                          // home
        0x23 => Some((first + across).min(many) - 1), // end
        _ => return None,
    };
    Some(to.filter(|&own| own < many).unwrap_or(at))
}

/// Under the one alone: its channels, how to move it, and how large it is.
fn lay_foot(
    parts: &mut Vec<Part>,
    (letters, theme): (&Letters, &Theme),
    room: Rect,
    // None: it cannot be read.
    shown: Option<(&str, &Pixels, Option<usize>)>,
    // The one before, the one after, and which of how many; and whether Esc leads back.
    (beside, has_back): (Option<([usize; 2], String)>, bool),
) {
    let (top, bottom) = (room.top + GAP, room.bottom - GAP);
    let does = |act| Some(Does::Zoom(act));
    let mut left = room.left + GAP;
    if let Some((numbers, place)) = beside {
        for (text, number) in ["‹", "›"].into_iter().zip(numbers) {
            let right = left + letters.wide("000", Font::Usual) + 16;
            let place = Rect { left, top, right, bottom };
            parts.push(Part::new(place, Kind::Button, text, Some(Does::Image(number))));
            left = right + 2;
        }
        left += 4;
        let right = left + letters.wide(&place, Font::Usual) + 2;
        let kind = Kind::Label(Font::Usual, theme.soft, Side::Left);
        parts.push(Part::new(Rect { left, top, right, bottom }, kind, place, None));
        left = right + 14;
    }
    let Some((facts, own, channel)) = shown else { return };
    for &(name, which) in zoom::channels(own) {
        let right = left + letters.wide(name, Font::Usual) + 26;
        let place = Rect { left, top, right, bottom };
        let act = does(zoom::Act::Channel(which));
        parts.push(Part::new(place, Kind::Segment(which == channel), name, act));
        left = right + 1;
    }
    let mut right = room.right - GAP;
    let soft = Kind::Label(Font::Usual, theme.soft, Side::Left);
    let ends =
        [("Fit", Kind::Button, does(zoom::Act::Fit)), ("1:1", Kind::Button, does(zoom::Act::One))];
    for (text, kind, does) in ends.into_iter().chain([(facts, soft, None)]) {
        let place = Rect { left: right - letters.wide(text, Font::Usual) - 22, top, right, bottom };
        parts.push(Part::new(place, kind, text, does));
        right = place.left - 4;
    }
    let place = Rect { left: left + 14, top, right: right - 8, bottom };
    if place.right > place.left {
        let back = if has_back { " · Esc: back" } else { "" };
        parts.push(Part::new(place, soft, format!("{}{back}", zoom::HELP), None));
    }
}

impl Card {
    fn new(file: String) -> Self {
        Self { file, picture: None, icon: None }
    }

    fn icon(&mut self, size: i32) -> Option<Rc<Icon>> {
        if let Some((known, icon)) = &self.icon
            && *known == size
        {
            return Some(icon.clone());
        }
        let own = self.picture.as_ref()?.pixels.as_ref()?;
        let icon = Rc::new(Icon::fitted(&own.own, [own.across, own.down], size as usize)?);
        self.icon = Some((size, icon.clone()));
        Some(icon)
    }

    fn about(&self) -> String {
        match &self.picture {
            None => role_of(&self.file).into(),
            Some(Picture { pixels: None, .. }) => "Not available".into(),
            Some(Picture { size: [wide, high], .. }) => {
                format!("{} · {wide}×{high}", role_of(&self.file))
            }
        }
    }
}

impl Images {
    /// Leaving a shelf invalidates the cache even for identical asset paths.
    pub fn forgets(&self) {
        self.leaves();
        self.of.take();
        self.which.take();
        self.title.take();
        self.cards.take();
        self.down.set(0);
    }

    /// Ask for the pictures of *cfg*, unless they are these.
    pub fn follows(&self, shelf: Arc<Shelf>, cfg: &str, asks: &Sender<Asked>) {
        if *self.of.borrow() == cfg || *self.of_part.borrow() == cfg {
            return;
        }
        self.begins(shelf.which(), cfg, String::new());
        let _ = asks.send((shelf, cfg.into(), What::OfObject)); // its thread lives as long as this
    }

    fn begins(&self, which: Which, of: &str, title: String) {
        self.leaves();
        self.which.set(Some(which));
        of.clone_into(&mut self.of.borrow_mut());
        self.title.replace(title);
        self.cards.take();
        self.down.set(0);
    }

    /// Show the first pictures among the *files* of the list.
    pub fn lists(&self, shelf: Arc<Shelf>, files: &[String], asks: &Sender<Asked>) {
        let all: Vec<&String> = files.iter().filter(|own| is_picture(own)).collect();
        let first: Vec<String> = all.iter().take(FIRST).map(|own| (*own).clone()).collect();
        let of = format!("the list: {}", first.join("|")); // no file is called so
        self.begins(shelf.which(), &of, title(first.len(), all.len()));
        let _ = asks.send((shelf, of, What::Files(first)));
    }

    /// The only one of the list: large at once.
    pub fn opens_only<S>(&self, shelf: Arc<S>, file: String, asks: &Sender<Asked<S>>) {
        self.cards.replace(Some(vec![Card::new(file)]));
        self.opens(0, shelf, asks);
    }

    /// Show texture *number* of these of a part of *cfg* alone.
    pub fn enlarges(
        &self,
        (shelf, asks): (Arc<Shelf>, &Sender<Asked>),
        cfg: &str,
        (files, number): (Vec<String>, usize),
    ) {
        let of = format!("a part: {}", files.join("|")); // no file is so called
        self.begins(shelf.which(), &of, String::new());
        self.role.set("");
        self.cards.replace(Some(files.into_iter().map(Card::new).collect()));
        cfg.clone_into(&mut self.of_part.borrow_mut());
        self.opens(number, shelf, asks);
    }

    /// The picture that Blender made of *cfg*, from the disk; false: it does not read.
    pub fn shows_still(&self, which: Which, cfg: &str, file: &Path) -> bool {
        let bytes = std::fs::read(file).unwrap_or_default();
        self.decode_still(which, cfg, file, &bytes)
    }

    fn decode_still(&self, which: Which, cfg: &str, file: &Path, bytes: &[u8]) -> bool {
        let Some((size, pixels)) = any(bytes, WHOLE as usize) else { return false };
        let name = file.display().to_string().replace('\\', "/");
        // No file is so called.
        self.begins(which, &format!("a still picture: {name}"), String::new());
        self.role.set("");
        self.cards.replace(Some(vec![Card::new(name.clone())]));
        cfg.clone_into(&mut self.of_part.borrow_mut());
        self.alone.set(Some(0));
        let from = report::size(bytes.len() as u64);
        let size = size.map(|own| own as u32);
        let (pixels, why) = (Some(pixels), String::new());
        let picture = Picture { file: name.clone(), size, pixels, why, from };
        self.zoom.loaded(picture.pixels.as_ref());
        self.whole.replace(Some(Card { picture: Some(picture), ..Card::new(name) }));
        self.still.set(true);
        true
    }

    pub fn is_still(&self) -> bool {
        self.still.get()
    }

    /// One texture of a part is on show.
    pub fn is_of_part(&self) -> bool {
        !self.of_part.borrow().is_empty()
    }

    pub fn hears(&self, cfg: &str, found: Found) {
        if *self.of.borrow() != cfg {
            return;
        }
        match found {
            Found::Names(files) => {
                self.cards.replace(Some(files.into_iter().map(Card::new).collect()));
            }
            Found::Whole(own) => {
                let mut whole = self.whole.borrow_mut();
                let mut next = self.next.borrow_mut();
                if whole.is_some() && *next == own.file {
                    whole.replace(Card::new(std::mem::take(&mut *next)));
                }
                if let Some(whole) = whole.as_mut()
                    && whole.file == own.file
                {
                    self.zoom.loaded(own.pixels.as_ref());
                    whole.picture = Some(own);
                }
            }
            Found::Thumbnail(own) => {
                let mut cards = self.cards.borrow_mut();
                let card = cards.iter_mut().flatten().find(|card| card.file == own.file);
                if let Some(card) = card {
                    card.picture = Some(own);
                }
            }
        }
    }

    /// The number of each kind that is there, in their order.
    pub fn kinds(&self) -> Vec<(&'static str, usize)> {
        let cards = self.cards.borrow();
        let many = |role| cards.iter().flatten().filter(|own| role_of(&own.file) == role).count();
        ORDER.iter().map(|&role| (role, many(role))).filter(|own| own.1 > 0).collect()
    }

    /// The button's words: "All 28", or "Color · 9 of 28".
    pub fn label(role: &str, kinds: &[(&'static str, usize)]) -> String {
        let total: usize = kinds.iter().map(|own| own.1).sum();
        let name = if role == OTHER { "Other" } else { role };
        kinds
            .iter()
            .find(|own| own.0 == role)
            .map_or_else(|| format!("All {total}"), |own| format!("{name} · {} of {total}", own.1))
    }

    pub fn role(&self) -> &'static str {
        self.role.get()
    }

    pub fn chooses(&self, role: &'static str) {
        self.role.set(role);
        self.leaves();
        self.down.set(0);
    }

    /// The numbers of the cards that are to be seen.
    fn shown(&self) -> Vec<usize> {
        let (cards, role) = (self.cards.borrow(), self.role.get());
        let own: Vec<_> = cards.iter().flatten().map(|own| role_of(&own.file)).collect();
        let is_there = own.contains(&role);
        (0..own.len()).filter(|&at| !is_there || own[at] == role).collect()
    }

    /// Show that one alone.
    pub fn opens<S>(&self, number: usize, shelf: Arc<S>, asks: &Sender<Asked<S>>) {
        let Some(file) =
            self.cards.borrow().iter().flatten().nth(number).map(|own| own.file.clone())
        else {
            return;
        };
        if self.alone.replace(Some(number)).is_none() {
            self.zoom.begins();
        }
        let has_one = self.whole.borrow().as_ref().is_some_and(|own| own.picture.is_some());
        if has_one {
            // That stays until the next one is read.
            self.next.replace(file.clone());
        } else {
            self.zoom.another();
            self.whole.replace(Some(Card::new(file.clone())));
        }
        let _ = asks.send((shelf, self.of.borrow().clone(), What::Alone(file)));
    }

    /// The card that a key leads to from that one; None: another key.
    pub fn moved(&self, number: usize, key: usize) -> Option<usize> {
        let shown = self.shown();
        let at = shown.iter().position(|&own| own == number)?;
        Some(shown[moved(at, key, self.grid.get().0.max(1), shown.len())?])
    }

    /// Scroll no further than needed to show that card.
    pub fn sees(&self, number: usize) {
        let Some(at) = self.shown().iter().position(|&own| own == number) else { return };
        let (across, begins, high, room) = self.grid.get();
        let top = begins + (at / across.max(1)) as i32 * (high + GAP);
        let (least, most) = (top + high + GAP - room.bottom, top - (begins - room.top));
        self.down.set(self.down.get().max(least).min(most).max(0));
    }

    /// The one that is seen alone.
    pub fn alone(&self) -> Option<usize> {
        self.alone.get()
    }

    /// Back to all of them; false: they were there already.
    pub fn leaves(&self) -> bool {
        self.still.set(false);
        self.whole.take();
        self.next.take();
        if !self.of_part.take().is_empty() {
            self.of.take(); // those of the object are asked for again
            self.cards.take();
            self.alone.take();
            return false;
        }
        self.alone.take().is_some()
    }

    pub fn scroll(&self, by: i32) {
        self.down.set((self.down.get() + by).clamp(0, self.most.get()));
    }

    /// *back*: where the one that is seen alone was opened, and what leads there.
    pub fn lay(
        &self,
        parts: &mut Vec<Part>,
        look: (&Letters, &Theme),
        room: Rect,
        back: Option<(String, Does)>,
    ) {
        let (letters, theme) = look;
        parts.push(Part::new(room, Kind::Fill(theme.field), "", None));
        self.shown_at.take();
        if self.alone.get().is_some() {
            return self.lay_alone(parts, look, room, back);
        }
        let mut cards = self.cards.borrow_mut();
        let middle = |parts: &mut Vec<Part>, words: [&str; 2]| {
            let mut top = (room.top + room.bottom) / 2 - letters.line;
            for (text, font, color) in
                [(words[0], Font::Bold, theme.text), (words[1], Font::Usual, theme.soft)]
            {
                let place = Rect { top, bottom: top + letters.line, ..room };
                parts.push(Part::new(place, Kind::Label(font, color, Side::Middle), text, None));
                top += letters.line * 3 / 2;
            }
        };
        let Some(cards) = cards.as_mut() else {
            return middle(parts, ["Loading images…", ""]);
        };
        if cards.is_empty() {
            let words = if self.title.borrow().is_empty() {
                [
                    "No images for this asset",
                    "No images referenced by this CFG were found in the game files.",
                ]
            } else {
                ["No images", "The current list contains no images."]
            };
            return middle(parts, words);
        }
        // `shown` borrows them as well, so it is worked out here once more.
        let role = self.role.get();
        let is_there = cards.iter().any(|own| role_of(&own.file) == role);
        let mut top = room.top + GAP - self.down.get();
        let mut kinds: Vec<(&'static str, usize)> = Vec::new();
        for role in ORDER {
            let many = cards.iter().filter(|own| role_of(&own.file) == role).count();
            kinds.extend((many > 0).then_some((role, many)));
        }
        let title = self.title.borrow();
        if title.is_empty()
            && let [card] = cards.as_mut_slice()
        {
            return self.lay_only(parts, look, room, card);
        }
        // For those of an object it stands in its bar.
        let has_choice = kinds.len() > 1 && cards.len() > FEW && !title.is_empty();
        if has_choice || !title.is_empty() {
            top += letters.high + GAP; // the choice stands there
        }
        let shown: Vec<_> = cards
            .iter_mut()
            .enumerate()
            .filter(|own| !is_there || role_of(&own.1.file) == role)
            .collect();
        let least = (letters.wide("Normal · 2048×2048", Font::Usual) + 32).max(130);
        let space = (room.right - room.left, room.bottom - room.top);
        let (across, wide, size) = columns(shown.len(), space, least);
        let high = size + 2 * (letters.line + EDGE);
        let begins = top;
        self.grid.set((across as usize, begins + self.down.get(), high, room));
        for (at, (number, card)) in shown.into_iter().enumerate() {
            let at = at as i32;
            let left = room.left + GAP + at % across * (wide + GAP);
            top = begins + at / across * (high + GAP);
            let place = Rect { left, top, right: left + wide, bottom: top + high };
            if place.bottom <= room.top || place.top >= room.bottom {
                continue;
            }
            let name =
                self.which.get().map_or_else(String::new, |own| title::picture(&card.file, own));
            let does = Some(Does::Image(number));
            let mut own = Part::new(place, Kind::Card, letters.cut_middle(&name, size), does);
            own.icon = card.icon(size);
            parts.push(own.hinted(card.file.as_str()));
            let below = Rect {
                left: left + EDGE,
                right: place.right - EDGE,
                top: place.bottom - EDGE / 2 - letters.line,
                bottom: place.bottom - EDGE / 2,
            };
            let kind = Kind::Label(Font::Usual, theme.soft, Side::Left);
            parts.push(Part::new(below, kind, card.about(), None));
        }
        let ends = top + high + GAP + self.down.get();
        self.most.set((ends - room.bottom).max(0));
        self.down.set(self.down.get().min(self.most.get()));
        let bottom = room.top + letters.high + GAP;
        let (mut left, top) = (room.left + GAP, room.top + GAP / 2);
        if has_choice || !title.is_empty() {
            parts.push(Part::new(Rect { bottom, ..room }, Kind::Fill(theme.field), "", None));
        }
        if has_choice {
            let right = left + letters.wide(&Self::label(OTHER, &kinds), Font::Usual) + 60;
            let place = Rect { left, top, right, bottom: top + letters.high };
            let shown = if is_there { role } else { "" };
            let text = Self::label(shown, &kinds);
            parts.push(Part::new(place, Kind::Choice, text, Some(Does::ImageKinds)));
            left = right + GAP;
        }
        if !title.is_empty() {
            let place = Rect { left, top, bottom: top + letters.high, ..room };
            let kind = Kind::Label(Font::Usual, theme.soft, Side::Left);
            let text = format!("{title}   ·   Click an image to enlarge it.");
            parts.push(Part::new(place, kind, text, None));
        }
    }

    /// The only one of an object, in the middle.
    fn lay_only(
        &self,
        parts: &mut Vec<Part>,
        (letters, theme): (&Letters, &Theme),
        room: Rect,
        card: &mut Card,
    ) {
        let (wide, high) = (room.right - room.left, room.bottom - room.top);
        let side = (wide - 60).min(high - 80).clamp(280, 840);
        let left = room.left + (wide - side) / 2;
        let top = room.top + (high - side - letters.line - 6) / 2;
        let place = Rect { left, top, right: left + side, bottom: top + side };
        let mut own = Part::new(place, Kind::Fill(theme.field), "", Some(Does::Image(0)));
        own.icon = card.icon(side);
        parts.push(own);
        let name = card.file.rsplit('/').next().unwrap_or_default();
        let text = match &card.picture {
            Some(Picture { pixels: Some(_), size: [wide, high], .. }) => {
                format!("{name}   ({wide}×{high})")
            }
            Some(_) => format!("{name}   (no preview)"),
            None => name.into(),
        };
        let below = Rect { top: place.bottom + 6, bottom: place.bottom + 6 + letters.line, ..room };
        let kind = Kind::Label(Font::Usual, theme.soft, Side::Middle);
        parts.push(Part::new(below, kind, text, None).hinted(card.file.as_str()));
        self.grid.set((1, place.top, side, room));
        self.down.take();
        self.most.take();
    }

    /// One picture, as large as the room: over it the way back, under it the ones beside it.
    fn lay_alone(
        &self,
        parts: &mut Vec<Part>,
        (letters, theme): (&Letters, &Theme),
        room: Rect,
        back: Option<(String, Does)>,
    ) {
        let shown = self.shown();
        let mut whole = self.whole.borrow_mut();
        let Some(card) = whole.as_mut() else { return };
        let at = shown.iter().position(|own| Some(*own) == self.alone.get()).unwrap_or(0);
        let foot = Rect { top: room.bottom - letters.high - 2 * GAP, ..room };
        let count = shown.len();
        // One that was picked in the list has nothing over it.
        let head = if back.is_some() { letters.high + GAP } else { 0 };
        let place = Rect { top: room.top + head, bottom: foot.top, ..room };
        if let Some(own) = &card.picture {
            let facts = own.pixels.as_ref().map(|pixels| {
                self.shown_at.set(place);
                self.zoom.stands(pixels, own.size, place)
            });
            if facts.is_none() {
                let name = card.file.rsplit('/').next().unwrap_or_default();
                let text = format!("Unable to load {name}: {}", own.why);
                let kind = Kind::Label(Font::Usual, theme.soft, Side::Middle);
                parts.push(Part::new(place, kind, text, None));
            }
            let beside = [(at + count - 1) % count.max(1), (at + 1) % count.max(1)];
            let beside = (count > 1)
                .then(|| (beside.map(|own| shown[own]), format!("{} of {count}", at + 1)));
            let facts = facts.as_deref().zip(own.pixels.as_ref());
            let shown = facts.map(|(facts, own)| (facts, own, self.zoom.channel()));
            lay_foot(parts, (letters, theme), foot, shown, (beside, back.is_some()));
        }
        let Some((text, does)) = back else { return };
        let (top, bottom) = (room.top + GAP / 2, room.top + GAP / 2 + letters.high);
        let mut left = room.left + GAP;
        let right = left + letters.wide(&text, Font::Usual) + 20;
        let place = Rect { left, top, right, bottom };
        parts.push(Part::new(place, Kind::Accent, text, Some(does)));
        left = right + 6;
        if !self.is_of_part() {
            let text = "Find in asset list";
            let right = left + letters.wide(text, Font::Usual) + 22;
            let place = Rect { left, top, right, bottom };
            parts.push(Part::new(place, Kind::Button, text, Some(Does::InList)));
            return;
        }
        let (folder, name) = card.file.rsplit_once('/').unwrap_or(("", &card.file));
        let label = |color| Kind::Label(Font::Usual, color, Side::Left);
        let right = left + 4 + letters.wide(name, Font::Usual) + 2;
        let place = Rect { left: left + 4, top, right, bottom };
        parts.push(Part::new(place, label(theme.text), name, None));
        let place = Rect { left: right + 6, right: room.right - GAP, ..place };
        parts.push(Part::new(place, label(theme.soft), format!("in {folder}"), None));
    }

    /// "All 28 ▾": the choice of kinds for the bar of the object; None: there are too few.
    pub fn choice(&self) -> Option<String> {
        let kinds = self.kinds();
        let many: usize = kinds.iter().map(|own| own.1).sum();
        let is_there = kinds.iter().any(|own| own.0 == self.role.get());
        let role = if is_there { self.role.get() } else { "" };
        let has_choice = kinds.len() > 1 && many > FEW && self.title.borrow().is_empty();
        has_choice.then(|| format!("{} ▾", Self::label(role, &kinds)))
    }

    /// Where the one that is seen alone comes from, for the bar at the bottom.
    pub fn facts(&self) -> Option<String> {
        let whole = self.whole.borrow();
        Some(match &whole.as_ref()?.picture {
            None => "loading…".into(),
            Some(Picture { from, pixels: None, .. }) => format!("{from}   |   Image unavailable"),
            Some(Picture { from, size: [wide, high], .. }) => {
                format!("{from}   |   Source {wide}×{high}")
            }
        })
    }

    /// The number of the one beside the one that is seen alone.
    pub fn beside(&self, is_next: bool) -> Option<usize> {
        let (shown, alone) = (self.shown(), self.alone.get()?);
        let at = shown.iter().position(|&own| own == alone)?;
        let many = shown.len();
        (many > 1).then(|| shown[(at + if is_next { 1 } else { many - 1 }) % many])
    }

    /// How the one that is seen alone is looked at, when the mouse is over it.
    pub fn zoom_at(&self, x: i32, y: i32) -> Option<&Zoom> {
        holds(&self.shown_at.get(), x, y).then_some(&self.zoom)
    }

    pub fn zoom(&self) -> &Zoom {
        &self.zoom
    }

    pub fn draw(&self, on: &Brush) {
        let place = self.shown_at.get();
        let whole = self.whole.borrow();
        if place.right > place.left
            && let Some(own) = whole.as_ref().and_then(|own| own.picture.as_ref())
            && let Some(pixels) = &own.pixels
        {
            self.zoom.draw(on, pixels, is_data(&own.file));
        }
    }

    /// The one alone for the clipboard, and its size.
    pub fn copied(&self) -> Option<(Vec<[u8; 4]>, [i32; 2])> {
        let whole = self.whole.borrow();
        let own = whole.as_ref()?.picture.as_ref()?;
        let pixels = own.pixels.as_ref()?;
        let size = [pixels.across as i32, pixels.down as i32];
        Some((self.zoom.copied(pixels, is_data(&own.file)), size))
    }

    /// Those that are on show, or known for the object.
    pub fn files(&self) -> Vec<String> {
        let cards = self.cards.borrow();
        cards.iter().flatten().map(|own| own.file.clone()).collect()
    }

    /// The path of the one that is seen alone.
    pub fn path(&self) -> Option<String> {
        self.whole.borrow().as_ref().map(|own| own.file.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(file: &str, size: u32) -> Picture {
        Picture {
            file: file.into(),
            size: [size; 2],
            pixels: None,
            why: String::new(),
            from: String::new(),
        }
    }

    #[test]
    fn enlargements_preempt_then_resume_the_same_grid_but_never_a_replacement() {
        for game in [Which::Anno1800, Which::Anno117] {
            let shelf = Arc::new(game);
            let files = || vec!["a.dds".into(), "b.dds".into(), "c.dds".into()];
            let (asks, asked) = std::sync::mpsc::channel();
            let mut results = Vec::new();
            let enqueue = |mount: &Arc<Which>, cfg: &str, what| {
                assert!(asks.send((mount.clone(), cfg.into(), what)).is_ok())
            };
            enqueue(&shelf, "a.cfg", What::Alone("a.dds".into()));
            enqueue(&shelf, "a.cfg", What::Alone("b.dds".into()));
            let next = read_grid(&asked, &shelf, "a.cfg", files(), sample, |found| {
                let (file, size) = match found {
                    Found::Thumbnail(p) => (p.file, p.size[0]),
                    Found::Whole(p) => (p.file, p.size[0]),
                    Found::Names(_) => unreachable!(),
                };
                results.push((file, size));
            });
            assert!(next.is_none());
            assert_eq!(
                results,
                [
                    ("a.dds".into(), LARGEST),
                    ("b.dds".into(), WHOLE),
                    ("b.dds".into(), LARGEST),
                    ("c.dds".into(), LARGEST)
                ]
            );
            for (mount, cfg, what) in [
                (shelf.clone(), "b.cfg", What::Alone("b.dds".into())),
                (Arc::new(game), "a.cfg", What::Alone("b.dds".into())),
                (shelf.clone(), "a.cfg", What::OfObject),
            ] {
                enqueue(&mount, cfg, what);
                let mut completed = 0;
                let next = read_grid(&asked, &shelf, "a.cfg", files(), sample, |_| completed += 1)
                    .unwrap();
                assert_eq!(completed, 1);
                assert!(Arc::ptr_eq(&next.0, &mount));
                assert_eq!(next.1, cfg);
            }
            let list = "the list: one.dds";
            enqueue(&shelf, list, What::Files(vec!["one.dds".into()]));
            enqueue(&shelf, list, What::Alone("one.dds".into()));
            let next = read_grid(&asked, &shelf, "a.cfg", files(), sample, |_| {}).unwrap();
            let What::Files(one) = next.2 else { panic!("lost standalone grid") };
            let mut replies = Vec::new();
            assert!(
                read_grid(&asked, &shelf, list, one, sample, |reply| replies.push(reply)).is_none()
            );
            assert!(matches!(&replies[..], [Found::Thumbnail(_), Found::Whole(_)]));
        }
    }

    #[test]
    fn a_fresh_grid_or_standalone_picture_starts_on_all_channels() {
        for game in [Which::Anno1800, Which::Anno117] {
            let images = Images::default();
            let shelf = Arc::new(game);
            let (asks, asked) = std::sync::mpsc::channel();
            images.begins(game, "object.cfg", String::new());
            images.hears("object.cfg", Found::Names(vec!["color.dds".into()]));
            images.opens(0, shelf.clone(), &asks);
            images.zoom.does(zoom::Act::Channel(Some(3)));
            // Reopening Images from 3D leaves the previous large picture first.
            assert!(images.leaves());
            images.opens(0, shelf.clone(), &asks);
            assert_eq!(images.zoom.channel(), None);
            images.zoom.does(zoom::Act::Channel(Some(3)));
            images.begins(game, "the list: map.dds", title(1, 1));
            images.opens_only(shelf, "map.dds".into(), &asks);
            assert_eq!(images.zoom.channel(), None);
            assert!(
                matches!(asked.try_iter().last().unwrap().2,What::Alone(path) if path=="map.dds")
            );
        }
    }

    #[test]
    fn alpha_cannot_turn_an_opaque_neighbor_or_render_white() {
        for game in [Which::Anno1800, Which::Anno117] {
            let images = Images::default();
            images.begins(game, "a.cfg", String::new());
            images.whole.replace(Some(Card::new("a.dds".into())));
            images.alone.set(Some(0));
            let receive = |file: &str, alpha: u8| {
                let color = [19, 32, 86, alpha];
                let pixels = Pixels { across: 1, down: 1, own: vec![color] };
                images.hears(
                    "a.cfg",
                    Found::Whole(Picture { pixels: Some(pixels), ..sample(file, 1) }),
                );
            };
            receive("a.dds", 128);
            images.zoom.does(zoom::Act::Channel(Some(3)));
            images.next.replace("b.dds".into());
            receive("b.dds", 90);
            assert_eq!(images.copied().unwrap().0, [[90, 90, 90, 255]]);
            images.next.replace("c.dds".into());
            receive("late.dds", 255);
            assert_eq!(images.zoom.channel(), Some(3));
            receive("c.dds", 255);
            assert_eq!(images.copied().unwrap().0, [[19, 32, 86, 255]]);
            assert_eq!(images.zoom.channel(), None);
            images.zoom.does(zoom::Act::Channel(Some(1)));
            images.next.replace("d.dds".into());
            receive("d.dds", 255);
            assert_eq!(images.copied().unwrap().0, [[32, 32, 32, 255]]);
            images.next.replace("e.dds".into());
            receive("e.dds", 25);
            images.zoom.does(zoom::Act::Channel(Some(3)));
            let bytes = anno_files::png::packed(&[16, 8, 4, 255], 1, 4).unwrap();
            assert!(images.decode_still(game, "a.cfg", Path::new("render.png"), &bytes));
            assert_eq!(images.zoom.channel(), None);
            assert_eq!(images.copied().unwrap().0, [[16, 8, 4, 255]]);
        }
    }

    #[test]
    fn a_thumbnail_arriving_after_enlargement_stays_in_the_grid_for_escape() {
        for game in [Which::Anno1800, Which::Anno117] {
            let images = Images::default();
            images.begins(game, "a.cfg", String::new());
            images.hears("a.cfg", Found::Names(vec!["a.dds".into(), "b.dds".into()]));
            images.alone.set(Some(0));
            images.whole.replace(Some(Card::new("a.dds".into())));
            images.hears("a.cfg", Found::Thumbnail(sample("a.dds", LARGEST)));
            assert!(images.whole.borrow().as_ref().unwrap().picture.is_none());
            assert!(images.leaves());
            images.hears("a.cfg", Found::Whole(sample("a.dds", WHOLE)));
            let cards = images.cards.borrow();
            let first = &cards.as_ref().unwrap()[0];
            assert!(first.picture.is_some(), "Esc returned to a blank card in {game:?}");
            assert_eq!(first.picture.as_ref().unwrap().size, [LARGEST; 2]);
        }
    }

    #[test]
    fn switching_from_a_still_to_thumbnails_drops_its_tab_and_back_target() {
        let bytes = anno_files::png::packed(&[0, 1, 2, 255], 1, 4).unwrap();
        let file = Path::new("render.png");
        for game in [Which::Anno117, Which::Anno1800] {
            let images = Images::default();
            assert!(images.decode_still(game, "a.cfg", file, &bytes));
            assert!(images.is_still() && images.is_of_part());
            let old = images.of.borrow().clone();
            // Thumbnails begins a list before its async names arrive.
            let list = "the list: b.dds";
            images.begins(game, list, title(1, 1));
            assert!(!images.is_still() && !images.is_of_part());
            assert!(images.path().is_none());
            images.hears(list, Found::Names(vec!["b.dds".into()]));
            images.hears(&old, Found::Names(vec!["old.dds".into()]));
            assert_eq!(images.files(), ["b.dds"]);
            assert!(!images.decode_still(game, "a.cfg", file, &[]));
            assert_eq!(images.files(), ["b.dds"]);
            assert!(images.decode_still(game, "a.cfg", file, &bytes));
            images.hears(list, Found::Names(vec!["late.dds".into()]));
            assert_eq!(images.files(), ["render.png"]);
            assert!(!images.leaves());
            assert!(!images.is_still() && !images.is_of_part());
            assert!(images.alone().is_none());
        }
    }

    #[test]
    fn returning_to_the_same_image_path_starts_fresh_after_a_shelf_change() {
        let images = Images::default();
        for game in [Which::Anno117, Which::Anno1800] {
            images.begins(game, "a.cfg", String::new());
            images.hears("a.cfg", Found::Names(vec!["a.dds".into()]));
            images.alone.set(Some(0));
            images.forgets();
            images.hears("a.cfg", Found::Names(vec!["stale.dds".into()]));
            assert!(images.of.borrow().is_empty());
            assert!(images.cards.borrow().is_none());
            assert_eq!(images.alone(), None);
            images.begins(game, "a.cfg", String::new());
            images.hears("a.cfg", Found::Names(vec!["new.dds".into()]));
            assert_eq!(images.files(), ["new.dds"]);
        }
    }

    #[test]
    fn keys_go_from_card_to_card() {
        let go = |at, key| moved(at, key, 4, 10).unwrap();
        assert_eq!([go(0, 0x25), go(3, 0x27), go(9, 0x27)], [0, 4, 9]);
        assert_eq!([go(1, 0x26), go(5, 0x26), go(5, 0x28), go(7, 0x28)], [1, 1, 9, 9]);
        assert_eq!([go(9, 0x28), go(6, 0x24), go(5, 0x23), go(8, 0x23)], [9, 4, 7, 9]);
        assert_eq!(moved(1, 0x0D, 4, 10), None);
    }

    #[test]
    fn a_surface_has_its_colour_first() {
        let own = ["a/roof_norm_0.dds", "a/wall_mask_0.dds", "a/roof_diff_0.dds", "a/x_0.dds"];
        let own = sorted(own.map(String::from).to_vec());
        let wanted = ["a/roof_diff_0.dds", "a/roof_norm_0.dds", "a/wall_mask_0.dds", "a/x_0.dds"];
        assert_eq!(own, wanted);
        assert_eq!(role_of("a_diff/plain_0.dds"), "Texture");
    }

    #[test]
    fn the_engines_own_pictures_are_no_images_of_an_object() {
        assert!(is_stand_in("data/x/default_normal_0.dds") && is_stand_in("a/white.dds"));
        assert!(!is_stand_in("data/x/white_wall_diff_0.dds"));
    }

    #[test]
    fn the_button_says_how_many() {
        let kinds = [("Color", 9), ("Texture", 19)];
        assert_eq!(Images::label("", &kinds), "All 28");
        assert_eq!(Images::label("Color", &kinds), "Color · 9 of 28");
        assert_eq!(Images::label("Texture", &kinds), "Other · 19 of 28");
    }

    #[test]
    fn the_list_says_how_many_images_it_has() {
        let all = [title(1, 1), title(3, 3), title(24, 1234)];
        assert_eq!(all, ["1 image", "3 images", "First 24 of 1,234 images"]);
    }

    #[test]
    fn the_finest_that_is_shipped_is_taken() {
        let shipped = |own: &str| (own == "a/x_lod1_0.dds").then(|| own.to_owned());
        assert_eq!(finest("a/x_lod3_0.dds", shipped), "a/x_lod1_0.dds");
        assert_eq!(finest("a/y_lod3_0.dds", shipped), "a/y_lod3_0.dds");
        assert_eq!(finest("a/plain.dds", shipped), "a/plain.dds");
    }

    #[test]
    fn cards_fill_the_room() {
        assert_eq!(columns(4, (1100, 600), 170), (3, 260, 246));
        assert_eq!(columns(100, (400, 600), 170), (2, 185, 171));
    }
}
