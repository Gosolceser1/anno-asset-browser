//! The panel "Arrange scene": where each object of the scene stands and how it is turned
//! (app/scene_panel.py). The picture follows when the changes pause.
use std::cell::{Cell, RefCell};
use std::ptr::{null, null_mut};

use anno_files::plot::Piece;
use anno_files::scene::{self, SNAP, Stand, TURNS};

use super::does::Does;
use super::fields::SetWindowTheme;
use super::hint::Resting;
use super::leads;
use super::look::{Font, Letters};
use super::part::{Brush, Kind, Part, Side, holds, inner};
use super::popup::{Line, Under, class};
use super::{SHIFT, State, journal, text_of};
use crate::system::*;

const PAUSE_MS: u32 = 700; // typing or clicking on: once for all of it
const PAUSE: usize = 1;
const LISTED: usize = 8; // more scroll
const NAME: usize = 28; // letters; a longer one is cut
const NUMBER: usize = 8;
const RESTING: &str = "Shift+drag in the view moves an object too";
const FOLLOWS: &str = "The view follows in a few seconds…";
const EIGHTH: f64 = 45.0;
const FURTHEST: f64 = 1000.0; // that the arrows go
const PANEL: u32 = 0x00C8_0000 | 0x0200_0000; // WS_CAPTION, WS_SYSMENU, WS_CLIPCHILDREN
const TAB: usize = 0x09;
const ENTER: usize = 0x0D;
const ESCAPE: usize = 0x1B;
const KEYS: [usize; 2] = [0x26, 0x28]; // up and down

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Remove(usize),
    /// The choice of a turn for that object, and one of them, in eighths.
    Turns(usize),
    Turn(usize, usize),
    /// One tile on in x (0) or z (1), or back.
    Step(usize, usize, bool),
    LineUp,
    Snap,
    Close,
}

#[derive(Clone)]
struct Row {
    stand: Stand,
    /// What stands in its fields for x and z.
    texts: [String; 2],
}

/// A place as text; never "-0".
fn metres(own: f64) -> String {
    let own = (own * 1000.0).round() / 1000.0 + 0.0;
    format!("{own}")
}

impl Row {
    fn new(stand: Stand) -> Self {
        let texts = [metres(stand.x), metres(stand.z)];
        Self { stand, texts }
    }

    /// As its fields say, with a point or a comma; one that is no number says what it said before.
    fn stand(&self) -> Stand {
        let read = |own: &str, before: f64| {
            own.trim()
                .replace(',', ".")
                .parse()
                .ok()
                .filter(|own: &f64| own.is_finite())
                .unwrap_or(before)
        };
        let [x, z] = [read(&self.texts[0], self.stand.x), read(&self.texts[1], self.stand.z)];
        Stand { x, z, ..self.stand.clone() }
    }
}

pub struct Arrange {
    window: Cell<Pointer>,
    letters: RefCell<Option<Letters>>,
    rows: RefCell<Vec<Row>>,
    /// What the picture shows.
    applied: RefCell<Vec<Stand>>,
    /// The fields for x and z of the rows that are seen.
    fields: Cell<[[Pointer; 2]; LISTED]>,
    /// The program itself writes into them.
    is_filling: Cell<bool>,
    first: Cell<usize>,
    is_free: Cell<bool>,
    waits: Cell<bool>,
    says: Cell<&'static str>,
    parts: RefCell<Vec<Part>>,
    near: Cell<Option<usize>>,
    rests: Resting,
    wheel: super::wheel::Wheel,
}

impl Default for Arrange {
    fn default() -> Self {
        Self {
            window: Cell::new(null_mut()),
            wheel: super::wheel::Wheel::default(),
            letters: RefCell::default(),
            rows: RefCell::default(),
            applied: RefCell::default(),
            fields: Cell::new([[null_mut(); 2]; LISTED]),
            is_filling: Cell::new(false),
            first: Cell::new(0),
            is_free: Cell::new(false),
            waits: Cell::new(false),
            says: Cell::new(RESTING),
            parts: RefCell::default(),
            near: Cell::new(None),
            rests: Resting::default(),
        }
    }
}

impl Arrange {
    pub fn is_open(&self) -> bool {
        !self.window.get().is_null()
    }

    pub fn is(&self, window: Pointer) -> bool {
        self.is_open() && self.window.get() == window
    }

    fn redraws(&self) {
        unsafe { InvalidateRect(self.window.get(), null(), 0) };
    }

    /// Which of the rows, and whether x or z, that window is the field of.
    fn field(&self, window: Pointer) -> Option<(usize, usize)> {
        let fields = self.fields.get();
        let find = |own: &[Pointer; 2]| own.iter().position(|&own| own == window);
        let (row, axis) =
            fields.iter().enumerate().find_map(|(row, own)| Some((row, find(own)?)))?;
        Some((row + self.first.get(), axis))
    }
}

impl State {
    /// Open the panel, or bring it to the front.
    pub(super) fn arranges(&self) {
        let stands = scene::heads(&self.stands());
        if stands.is_empty() {
            return;
        }
        let own = &self.arrange;
        if own.is_open() {
            self.arranges_anew();
            unsafe { SetFocus(own.window.get()) };
            return;
        }
        // Beside the window, so that it is there at the first change.
        if let Some(shelf) = self.shelf() {
            std::thread::spawn(move || {
                if let Err(why) = shelf.standing() {
                    journal::tells(&format!("NOT FOUND: how buildings may stand: {why}"));
                }
            });
        }
        own.letters.replace(Some(self.own_letters()));
        own.first.set(0);
        own.says.set(RESTING);
        own.rows.replace(stands.iter().cloned().map(Row::new).collect());
        own.applied.replace(stands);
        // In the corner of the picture: the scene must stay in sight.
        let picture = self.places.get().picture;
        let mut at = Point { x: picture.left + 12, y: picture.top + 12 };
        let class = class("AnnoArrange", answers);
        let owner = self.window.get();
        unsafe {
            ClientToScreen(owner, &mut at);
            let (none, module) = (null_mut(), GetModuleHandleW(null()));
            let title = wide("Arrange scene");
            let (class, title) = (class.as_ptr(), title.as_ptr());
            let window = CreateWindowExW(
                0, class, title, PANEL, at.x, at.y, 10, 10, owner, none, module, none,
            );
            if window.is_null() {
                return self.say(crate::window::failed("the panel of the scene"));
            }
            own.window.set(window);
            let is_dark = i32::from(self.theme().name != "light");
            DwmSetWindowAttribute(window, DARK_TITLE, (&raw const is_dark).cast(), 4);
            let look = wide(if is_dark == 1 { "DarkMode_Explorer" } else { "Explorer" });
            let kind = wide("EDIT");
            let letters = own.letters.borrow();
            let font = letters.as_ref().map_or(null_mut(), |own| own.font(Font::Usual));
            own.fields.set(std::array::from_fn(|_| {
                std::array::from_fn(|_| {
                    let field = CreateWindowExW(
                        0,
                        kind.as_ptr(),
                        null(),
                        CHILD | EDIT,
                        0,
                        0,
                        0,
                        0,
                        window,
                        none,
                        module,
                        none,
                    );
                    SetWindowTheme(field, look.as_ptr(), null());
                    SendMessageW(field, SET_FONT, font as usize, 1);
                    field
                })
            }));
            SetWindowLongPtrW(window, USER_DATA, (&raw const *self) as isize);
        }
        self.lays_arrange();
        unsafe { ShowWindow(own.window.get(), SHOWN) };
    }

    /// It has another scale now; *long*: where Windows wants it, or 0.
    pub(super) fn scales_arrange(&self, long: isize) {
        let own = &self.arrange;
        if own.is_open() {
            let fields = own.fields.get();
            self.letters_anew(own.window.get(), long, (&own.letters, fields.as_flattened()));
            self.lays_arrange();
        }
    }

    /// What the game says of the ground of that object. None: nothing, or it could not be read.
    fn piece_of(&self, stand: &Stand) -> Option<Piece> {
        let shelf = self.shelf()?;
        let (rules, _) = shelf.standing().ok()?;
        let markers = self.scenes.markers(&shelf, &stand.cfg);
        let guid = leads::of(&shelf, &stand.cfg).guid.unwrap_or(0);
        Some(Piece::of(&markers, guid, rules, shelf.which())).filter(Piece::has_ground)
    }

    /// As the rows say, each on the tiles if they are to be: those on which the scene stands now,
    /// which are also those of "Build on one ground".
    fn arranged_stands(&self) -> Vec<Stand> {
        let own = &self.arrange;
        let all: Vec<Stand> = own.rows.borrow().iter().map(Row::stand).collect();
        if own.is_free.get() {
            return all;
        }
        self.on_tiles(&own.applied.borrow(), &all)
    }

    /// *all* on the tiles on which the scene stands *now*.
    pub(super) fn on_tiles(&self, now: &[Stand], all: &[Stand]) -> Vec<Stand> {
        let Some(shelf) = self.shelf() else { return all.to_vec() };
        let Ok((_, placement)) = shelf.standing() else {
            return all.iter().map(Stand::snapped).collect();
        };
        let its: Vec<Option<Piece>> = now.iter().map(|own| self.piece_of(own)).collect();
        let its: Vec<_> = now.iter().zip(its.iter().map(Option::as_ref)).collect();
        let off = scene::offset(&its, placement);
        let put = |own: &Stand| match self.piece_of(own) {
            Some(piece) => own.snapped_on(&piece, placement, off),
            None => own.snapped(),
        };
        all.iter().map(put).collect()
    }

    /// The scene was changed elsewhere, or not at all.
    pub(super) fn arranges_anew(&self) {
        let (own, stands) = (&self.arrange, scene::heads(&self.stands()));
        if !own.is_open() {
            return;
        }
        if stands.is_empty() {
            return self.shuts_arrange();
        }
        if *own.applied.borrow() != stands {
            own.rows.replace(stands.iter().cloned().map(Row::new).collect());
            own.applied.replace(stands);
            own.says.set(RESTING);
            self.lays_arrange();
        }
    }

    /// The picture has caught up.
    pub(super) fn arranged(&self) {
        if self.arrange.is_open() && !self.arrange.waits.get() {
            self.arrange.says.set(RESTING);
            self.arrange.redraws();
        }
    }

    fn shuts_arrange(&self) {
        let window = self.arrange.window.replace(null_mut());
        self.arrange.waits.set(false);
        self.arrange.parts.take();
        unsafe {
            SetWindowLongPtrW(window, USER_DATA, 0);
            DestroyWindow(window);
        }
    }

    /// A change still waiting is shown, not lost.
    fn closes_arrange(&self) {
        if self.arrange.waits.get() {
            self.applies_arrange();
        }
        if self.arrange.is_open() {
            self.shuts_arrange();
        }
    }

    /// Something was changed: the picture gets it when nothing more comes.
    fn changes_arrange(&self) {
        self.arrange.waits.set(true);
        self.arrange.says.set(RESTING);
        unsafe { SetTimer(self.arrange.window.get(), PAUSE, PAUSE_MS, null()) };
        self.arrange.redraws();
    }

    /// Show the rows in the picture; when none was changed that costs nothing.
    fn applies_arrange(&self) {
        let own = &self.arrange;
        own.waits.set(false);
        unsafe { KillTimer(own.window.get(), PAUSE) };
        let stands = self.arranged_stands();
        if stands == *own.applied.borrow() {
            return;
        }
        // Snapped numbers in the fields, but not where the user is writing.
        let writes = own.field(unsafe { GetFocus() });
        for (row, stand) in own.rows.borrow_mut().iter_mut().enumerate() {
            let new = Row::new(stand_of(&stands, row, &stand.stand));
            for axis in 0..2 {
                if writes != Some((row, axis)) {
                    stand.texts[axis].clone_from(&new.texts[axis]);
                }
            }
            stand.stand = new.stand;
        }
        own.says.set(FOLLOWS);
        own.applied.replace(stands.clone());
        let is_empty = stands.is_empty();
        self.sets_scene(scene::with_farms(&stands, &self.stands()));
        if is_empty {
            self.shuts_arrange();
        } else {
            self.lays_arrange();
        }
    }

    /// For a tour: "press <text>", or "<row> <x or z> <metres>" as typed there and Enter. All that
    /// is in the window then; None: there is no such thing.
    pub(super) fn tours_arrange(&self, what: &str) -> Option<Vec<String>> {
        let own = &self.arrange;
        if !own.is_open() {
            return None;
        }
        if let Some(text) = what.strip_prefix("press ") {
            let does = |part: &Part| match part.does {
                Some(Does::Arrange(act)) if part.text == text => Some(act),
                _ => None,
            };
            let act = own.parts.borrow().iter().find_map(does)?;
            self.does_arrange(act);
        } else if !what.is_empty() {
            let (row, rest) = what.split_once(' ')?;
            let (axis, text) = rest.split_once(' ')?;
            let row = row.parse::<usize>().ok()?.checked_sub(1)?;
            let axis = ["x", "z"].iter().position(|own| *own == axis)?;
            let field = own.fields.get().get(row)?[axis];
            unsafe { SetWindowTextW(field, wide(text).as_ptr()) };
            self.applies_arrange();
        }
        let line = |own: &Stand| format!("x {}, z {}, turn {}", own.x, own.z, own.turn);
        let mut all: Vec<_> = own.applied.borrow().iter().map(line).collect();
        all.push(own.says.get().into());
        Some(all)
    }

    pub(super) fn does_arrange(&self, act: Act) {
        let own = &self.arrange;
        match act {
            Act::Remove(row) => {
                if row < own.rows.borrow().len() {
                    own.rows.borrow_mut().remove(row);
                    self.applies_arrange();
                }
            }
            Act::Turns(row) => {
                let is_part = |own: &&Part| own.does == Some(Does::Arrange(act));
                let place = own.parts.borrow().iter().find(is_part).map(|own| own.place);
                let Some(place) = place else { return };
                let Some(stand) = own.rows.borrow().get(row).map(Row::stand) else { return };
                let line = |one: f64| {
                    let eighths = (one / EIGHTH) as usize;
                    let does = Does::Arrange(Act::Turn(row, eighths));
                    Line::choice(format!("{one}"), one == stand.turn, does)
                };
                let turns = self.piece_of(&stand).map_or(TURNS.to_vec(), |own| scene::turns(&own));
                let lines: Vec<Line> = turns.into_iter().map(line).collect();
                let mut at = Point { x: place.left, y: place.bottom };
                unsafe { ClientToScreen(own.window.get(), &mut at) };
                let above = at.y - (place.bottom - place.top);
                let least = place.right - place.left;
                self.asks_at(&lines, Under { x: at.x, y: at.y, above, least });
            }
            Act::Turn(row, eighths) => {
                if let Some(row) = own.rows.borrow_mut().get_mut(row) {
                    row.stand.turn = eighths as f64 * EIGHTH;
                }
                self.changes_arrange();
                self.lays_arrange();
            }
            Act::Step(row, axis, is_on) => {
                if let Some(row) = own.rows.borrow_mut().get_mut(row) {
                    let now = row.stand();
                    let now = [now.x, now.z][axis] + if is_on { SNAP } else { -SNAP };
                    row.texts[axis] = metres(now.clamp(-FURTHEST, FURTHEST));
                }
                self.changes_arrange();
                self.lays_arrange();
            }
            Act::LineUp => {
                let mut stands = self.arranged_stands();
                stands.sort_by(|one, other| one.x.total_cmp(&other.x));
                let row = scene::lined_up(&stands, &self.extents(&stands));
                own.rows.replace(row.into_iter().map(Row::new).collect());
                self.applies_arrange();
                self.lays_arrange();
            }
            Act::Snap => {
                own.is_free.set(!own.is_free.get());
                self.changes_arrange();
                self.lays_arrange();
            }
            Act::Close => self.closes_arrange(),
        }
    }

    /// Put all of it in its place, and make the window as large as that.
    fn lays_arrange(&self) {
        let own = &self.arrange;
        let letters = own.letters.borrow();
        let (Some(letters), theme, shelf) = (letters.as_ref(), self.theme(), self.shelf()) else {
            return;
        };
        let rows = own.rows.borrow().clone();
        let seen = rows.len().min(LISTED);
        own.first.set(own.first.get().min(rows.len() - seen));
        let (high, gap, pad) = (letters.high, 6, 10);
        let digit = letters.wide("0", Font::Usual);
        // As they stand there, and whole.
        let names: Vec<[String; 2]> = rows
            .iter()
            .map(|row| {
                shelf
                    .as_ref()
                    .map_or(row.stand.cfg.clone(), |own| leads::of(own, &row.stand.cfg).name)
            })
            .map(|own| [short(&own), own])
            .collect();
        let widest = |own: i32, name: &[String; 2]| own.max(letters.wide(&name[0], Font::Usual));
        let name = names.iter().fold(letters.wide("Object", Font::Bold), widest) + 14;
        let arrows = letters.line * 3 / 4;
        let number = NUMBER as i32 * digit + 10 + arrows;
        let turn = letters.wide("Turn (°)", Font::Bold).max(5 * digit + 34);
        let left = pad + 8;
        let columns = [left, left + name, left + name + number + gap];
        let turns = columns[2] + number + gap;
        let away = turns + turn + gap;
        let bar = if rows.len() > seen { 10 } else { 0 };
        let buttons =
            ["Add object…", "Line up", "Close"].map(|own| letters.wide(own, Font::Usual) + 20);
        let snap = format!("Snap to {SNAP} m tiles");
        let switch = letters.wide(&snap, Font::Usual) + letters.line * 3 / 2;
        let below = buttons.iter().sum::<i32>() + switch + 4 * gap + 12;
        let end = (away + high + bar + 8 + pad).max(below + 2 * pad);
        let mut parts = Vec::new();
        let head = pad + 6;
        let first_row = head + letters.line_of(Font::Bold) + gap;
        let list = Rect {
            left: pad,
            top: pad,
            right: end - pad,
            bottom: first_row + seen as i32 * (high + gap) + 4,
        };
        parts.push(Part::new(list, Kind::Fill(theme.panel), "", None));
        let titles = [
            (columns[0], "Object"),
            (columns[1], "X (m)"),
            (columns[2], "Z (m)"),
            (turns, "Turn (°)"),
        ];
        for (left, title) in titles {
            let place =
                Rect { left, top: head, right: left + turn.max(number), bottom: first_row - gap };
            parts.push(Part::new(
                place,
                Kind::Label(Font::Bold, theme.soft, Side::Left),
                title,
                None,
            ));
        }
        let mut places = [[Rect::default(); 2]; LISTED];
        for (at, row) in (own.first.get()..).take(seen).enumerate() {
            let does = |own| Some(Does::Arrange(own));
            let top = first_row + at as i32 * (high + gap);
            let line = Rect { left, top, right: end, bottom: top + high };
            let place = Rect { right: columns[1], ..line };
            let usual = |side| Kind::Label(Font::Usual, theme.text, side);
            let mut name = Part::new(place, usual(Side::Left), names[row][0].as_str(), None);
            name.hint = (names[row][0] != names[row][1]).then(|| names[row][1].as_str().into());
            parts.push(name);
            for axis in 0..2 {
                let place =
                    Rect { left: columns[axis + 1], right: columns[axis + 1] + number, ..line };
                parts.push(Part::new(place, Kind::Field, "", None));
                let middle = (place.top + place.bottom) / 2;
                let arrow =
                    Rect { left: place.right - arrows - 2, right: place.right - 2, ..place };
                let sign = |place, text, is_on| {
                    Part::new(place, usual(Side::Middle), text, does(Act::Step(row, axis, is_on)))
                };
                parts.push(sign(Rect { bottom: middle, ..arrow }, "▴", true));
                parts.push(sign(Rect { top: middle, ..arrow }, "▾", false));
                places[at][axis] = Rect { right: arrow.left, ..place };
            }
            let place = Rect { left: turns, right: turns + turn, ..line };
            let text = format!("{}", rows[row].stand.turn);
            parts.push(Part::new(place, Kind::Choice, text, does(Act::Turns(row))));
            let place = Rect { left: away, right: away + high, ..line };
            let hint = format!("Remove {} (Ctrl+Z brings it back)", names[row][1]);
            parts.push(Part::new(place, Kind::Button, "×", does(Act::Remove(row))).hinted(hint));
        }
        if bar > 0 {
            let (long, all) = (list.bottom - first_row, rows.len() as i32);
            let top = first_row + long * own.first.get() as i32 / all;
            let place = Rect {
                left: list.right - 8,
                top,
                right: list.right - 2,
                bottom: top + long * seen as i32 / all,
            };
            parts.push(Part::new(place, Kind::Fill(theme.line), "", None));
        }
        let top = list.bottom + 8;
        let line =
            |left: i32, wide: i32| Rect { left, top, right: left + wide, bottom: top + high };
        let mut at = pad;
        let adds = Some(Does::Scene(super::scenes::Act::Join));
        parts.push(Part::new(line(at, buttons[0]), Kind::Button, "Add object…", adds));
        at += buttons[0] + gap;
        let lines_up = Some(Does::Arrange(Act::LineUp));
        let place = line(at, buttons[1]);
        let hint = "Put all objects in one row, from left to right";
        parts.push(Part::new(place, Kind::Button, "Line up", lines_up).hinted(hint));
        at += buttons[1] + 12;
        let snaps = Some(Does::Arrange(Act::Snap));
        parts.push(Part::new(line(at, switch), Kind::Check(!own.is_free.get()), snap, snaps));
        let place = line(end - pad - buttons[2], buttons[2]);
        parts.push(Part::new(place, Kind::Button, "Close", Some(Does::Arrange(Act::Close))));
        let bottom = top + high + 8 + letters.line + pad;
        own.parts.replace(parts);
        own.near.set(None);
        own.rests.moves(own.window.get(), None);
        self.fills_arrange(&rows, &places, letters);
        let window = own.window.get();
        unsafe {
            let (mut whole, mut inside) = (Rect::default(), Rect::default());
            GetWindowRect(window, &mut whole);
            GetClientRect(window, &mut inside);
            let wide = end + (whole.right - whole.left) - inside.right;
            let high = bottom + (whole.bottom - whole.top) - inside.bottom;
            let how = 0x2 | NO_ACTIVATE_NO_ORDER; // SWP_NOMOVE
            SetWindowPos(window, null_mut(), 0, 0, wide, high, how);
        }
        own.redraws();
    }

    /// The fields of the rows that are seen, with what the rows say.
    fn fills_arrange(&self, rows: &[Row], places: &[[Rect; 2]; LISTED], letters: &Letters) {
        let own = &self.arrange;
        own.is_filling.set(true);
        for (at, fields) in own.fields.get().into_iter().enumerate() {
            let row = rows.get(own.first.get() + at);
            for (axis, field) in fields.into_iter().enumerate() {
                let Some(row) = row else {
                    unsafe { ShowWindow(field, 0) };
                    continue;
                };
                let place = places[at][axis];
                let top = (place.top + place.bottom - letters.line) / 2;
                let (left, wide_) = (place.left + 5, place.right - place.left - 6);
                unsafe {
                    let how = NO_ACTIVATE_NO_ORDER;
                    SetWindowPos(field, null_mut(), left, top, wide_, letters.line, how);
                    if text_of(field) != row.texts[axis] {
                        SetWindowTextW(field, wide(&row.texts[axis]).as_ptr());
                    }
                    ShowWindow(field, 8); // SW_SHOWNA
                }
            }
        }
        own.is_filling.set(false);
    }

    /// A key while the panel has them; whether it was one of its own.
    pub(super) fn keys_of_arrange(&self, message: &Message) -> bool {
        let own = &self.arrange;
        let field = own.field(message.window);
        match message.word {
            ESCAPE => self.closes_arrange(),
            ENTER => self.applies_arrange(),
            TAB => {
                let many = 2 * own.rows.borrow().len().min(LISTED);
                let at = field.map_or(0, |(row, axis)| 2 * (row - own.first.get()) + axis);
                let is_back = unsafe { GetKeyState(SHIFT) } < 0;
                let to = (at + if is_back { many - 1 } else { 1 }) % many;
                let to = own.fields.get()[to / 2][to % 2];
                unsafe {
                    SetFocus(to);
                    SendMessageW(to, 0xB1, 0, -1); // EM_SETSEL: all of it
                }
            }
            key if KEYS.contains(&key) => {
                let Some((row, axis)) = field else { return false };
                self.does_arrange(Act::Step(row, axis, key == KEYS[0]));
            }
            _ => return false,
        }
        true
    }

    fn arrange_part(&self, x: i32, y: i32) -> Option<usize> {
        let is_there = |own: &Part| own.does.is_some() && holds(&own.place, x, y);
        self.arrange.parts.borrow().iter().position(is_there)
    }

    /// The mouse has rested there.
    fn tells_arrange(&self) {
        let (own, window) = (&self.arrange, self.arrange.window.get());
        let Some(over) = own.rests.rested(window) else { return };
        let parts = own.parts.borrow();
        if let Some(Part { place, hint: Some(hint), .. }) = parts.get(over) {
            own.rests.shows(window, hint, (self.theme(), self.own_letters()), *place);
        }
    }

    fn draws_arrange(&self, device: Pointer, inside: Rect) {
        let (own, theme) = (&self.arrange, self.theme());
        let letters = own.letters.borrow();
        let Some(letters) = letters.as_ref() else { return };
        let brush = Brush { device, theme, letters };
        brush.fill(inside, theme.back);
        for (number, part) in own.parts.borrow().iter().enumerate() {
            brush.draw(part, own.near.get() == Some(number));
        }
        let place = Rect { top: inside.bottom - 10 - letters.line, ..inner(inside, 10) };
        brush.text(own.says.get(), place, Font::Usual, theme.soft, Side::Left);
    }
}

fn stand_of(all: &[Stand], row: usize, usual: &Stand) -> Stand {
    all.get(row).unwrap_or(usual).clone()
}

/// The program's own cut of a long name.
fn short(name: &str) -> String {
    if name.chars().count() <= NAME {
        return name.into();
    }
    let own: String = name.chars().take(NAME - 1).collect();
    format!("{}…", own.trim_end())
}

unsafe extern "system" fn answers(window: Pointer, kind: u32, word: usize, long: isize) -> isize {
    let state = unsafe { GetWindowLongPtrW(window, USER_DATA) } as *const State;
    let Some(state) = (unsafe { state.as_ref() }) else {
        return unsafe { DefWindowProcW(window, kind, word, long) };
    };
    let own = &state.arrange;
    let (x, y) = (i32::from(long as u16 as i16), i32::from((long >> 16) as u16 as i16));
    match kind {
        PAINT => paints(window, |device, inside| state.draws_arrange(device, inside)),
        PAINT_BACKGROUND => return 1,
        EDIT_COLORS => unsafe {
            let theme = state.theme();
            SetTextColor(word as Pointer, theme.text);
            SetBkColor(word as Pointer, theme.field);
            return state.field.get() as isize;
        },
        COMMAND if word >> 16 & 0xFFFF == TEXT_CHANGED && !own.is_filling.get() => {
            if let Some((row, axis)) = own.field(long as Pointer) {
                if let Some(row) = own.rows.borrow_mut().get_mut(row) {
                    row.texts[axis] = text_of(long as Pointer);
                }
                state.changes_arrange();
            }
        }
        TIMER if word == PAUSE => state.applies_arrange(),
        TIMER if word == Resting::TIMER => state.tells_arrange(),
        MOUSE_LEFT => own.rests.moves(window, None),
        MOUSE_MOVE => {
            let is_there = |own: &Part| own.hint.is_some() && holds(&own.place, x, y);
            let over = own.parts.borrow().iter().position(is_there);
            own.rests.moves(window, over);
            let size = size_of::<Track>() as u32;
            let mut track = Track { size, flags: 2, window, time: 0 }; // TME_LEAVE
            unsafe { TrackMouseEvent(&mut track) };
            let near = state.arrange_part(x, y);
            if own.near.replace(near) != near {
                own.redraws();
            }
        }
        LEFT_DOWN | DOUBLE_CLICK => {
            own.rests.ends(window);
            unsafe { SetFocus(window) };
            let part = state.arrange_part(x, y);
            let does = part.and_then(|part| own.parts.borrow()[part].does);
            if let Some(does @ Does::Arrange(Act::Turns(_) | Act::Step(..))) = does {
                state.does(does);
            }
        }
        LEFT_UP => {
            let part = state.arrange_part(x, y);
            let does = part.and_then(|part| own.parts.borrow()[part].does);
            match does {
                None | Some(Does::Arrange(Act::Turns(_) | Act::Step(..))) => {}
                Some(does) => state.does(does),
            }
        }
        WHEEL => {
            let most = own.rows.borrow().len().saturating_sub(LISTED);
            let by = -own.wheel.turns(word).signum(); // one row a notch
            own.first.set(own.first.get().saturating_add_signed(by).min(most));
            state.lays_arrange();
        }
        SCALE_CHANGED => state.scales_arrange(long),
        CLOSE => state.closes_arrange(),
        _ => return unsafe { DefWindowProcW(window, kind, word, long) },
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_that_is_no_number_keeps_what_was() {
        let mut row = Row::new(Stand { cfg: "a".into(), x: 2.25, z: -0.0001, turn: 90.0, farm: 0 });
        assert_eq!(row.texts, ["2.25", "0"]);
        row.texts = ["x".into(), "3.6".into()];
        assert_eq!((row.stand().x, row.stand().z), (2.25, 3.6));
        row.texts = ["-7,5".into(), "1,2,3".into()];
        assert_eq!((row.stand().x, row.stand().z), (-7.5, -0.0001));
    }
}
