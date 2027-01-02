//! The panel "Lighting settings": the light of a studio as Blender's viewport lets one set it, and
//! whether the lamps and the light of the game shine (app/studio_controls.py).
use std::cell::{Cell, RefCell};
use std::ptr::null_mut;

use super::does::Does;
use super::fields::themes;
use super::hint::Resting;
use super::look::{Font, Letters};
use super::part::{Brush, KNOB, Kind, Part, Side, holds};
use super::popup::class_twice;
use super::toured::told;
use super::{CONTROL, SHIFT, State, text_of};
use crate::clock;
use crate::system::*;
use crate::wishes::{Controls, Sees, Time, Wishes};

const PANEL: u32 = 0x00C8_0000 | 0x0200_0000; // WS_CAPTION, WS_SYSMENU, WS_CLIPCHILDREN
const OFF_COLORS: u32 = 0x138; // WM_CTLCOLORSTATIC: of a field that is off
const LEFT_BY: usize = 0x200; // EN_KILLFOCUS
const ENTERED: usize = 0x100; // EN_SETFOCUS
const TAB: usize = 0x09;
const ENTER: usize = 0x0D;
const ESCAPE: usize = 0x1B;
const SPACE: usize = 0x20;
const SLIDER: i32 = 180;
const DIGITS: i32 = 7;
const WHY_OFF: [&str; 2] = ["Clear Game lighting to", "adjust studio settings."];
const RESET: &str = "Reset studio settings";
/// Also in the Light menu.
pub(super) const RUNS: &str = "Advance time of day";
const BACK: &str = "Double-click to reset";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Lamps,
    World,
    /// The day of the game goes on by itself.
    Runs,
    Stays,
    /// The slider of that number (`SLIDERS`), or `CLOCK`.
    Slide(usize),
    Reset,
}

/// What has the keys: a field, or something that is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stop {
    Of(Act),
    Field(usize),
}

/// Where Tab stops, from the top; what is off is left out, as Tk does.
fn stops(is_studio: bool, is_usual: bool, has_clock: bool, can_advance: bool) -> Vec<Stop> {
    let mut all = vec![Stop::Of(Act::Lamps), Stop::Of(Act::World)];
    if has_clock {
        all.extend([Stop::Of(Act::Slide(CLOCK)), Stop::Field(CLOCK)]);
        all.extend(can_advance.then_some(Stop::Of(Act::Runs)));
    }
    if is_studio {
        all.push(Stop::Of(Act::Stays));
        let both = |own| [Stop::Of(Act::Slide(own)), Stop::Field(own)];
        all.extend((0..SLIDERS.len()).flat_map(both));
        all.extend((!is_usual).then_some(Stop::Of(Act::Reset)));
    }
    all
}

/// The one after *now*, or before it; from none of them the first, or the last.
fn next(all: &[Stop], now: Option<Stop>, is_back: bool) -> Option<Stop> {
    let at = now.and_then(|now| all.iter().position(|&own| own == now));
    let to = match (at, is_back) {
        (None, false) => 0,
        (None | Some(0), true) => all.len().checked_sub(1)?,
        (Some(at), true) => at - 1,
        (Some(at), false) => (at + 1) % all.len(),
    };
    all.get(to).copied()
}

struct Slider {
    name: &'static str,
    /// The ends of the slider, and the most that can be typed.
    ends: [i32; 2],
    most: i32,
    of: fn(&mut Controls) -> &mut i32,
}

const END: usize = 0x23;
const HOME: usize = 0x24;
const ARROWS: [usize; 4] = [0x25, 0x26, 0x27, 0x28]; // left, up, right, down
/// A degree or a per cent for an arrow, ten with Ctrl. Python's step is 1 of what its slider
/// counts, which is a degree for Direction but the whole of each other one: not taken over.
const STEP: i32 = 100;

/// Where that key puts a slider that stands at *now*. None: the key is not one of a slider.
fn keyed(slider: &Slider, now: i32, key: usize, is_far: bool) -> Option<i32> {
    let by = STEP * if is_far { 10 } else { 1 };
    let [least, most] = slider.ends;
    let to = match key {
        HOME => least,
        END => most,
        own if own == ARROWS[0] || own == ARROWS[1] => now.saturating_sub(by),
        own if own == ARROWS[2] || own == ARROWS[3] => now.saturating_add(by),
        _ => return None,
    };
    // What was typed beyond the slider's end stays there when a key adds to it.
    Some(to.clamp(least, most.max(now.min(slider.most))))
}

/// `Controls` counts in hundredths of a degree and of a per cent.
const SLIDERS: [Slider; 4] = [
    Slider { name: "Direction", ends: [-18000, 18000], most: 18000, of: |own| &mut own.rotation },
    Slider { name: "Strength", ends: [0, 20000], most: i32::MAX, of: |own| &mut own.strength },
    Slider {
        name: "Background opacity",
        ends: [0, 10000],
        most: 10000,
        of: |own| &mut own.opacity,
    },
    Slider { name: "Background blur", ends: [0, 10000], most: 10000, of: |own| &mut own.blur },
];

/// The slider for the time of day, behind the others: the light of the game has it, no studio.
const CLOCK: usize = SLIDERS.len();
const FIELDS: usize = CLOCK + 1;
const CLOCK_NAME: &str = "Time of day";

/// The clock is drawn first, but remains field 5 for panel writes.
fn displayed_fields() -> impl Iterator<Item = usize> {
    std::iter::once(CLOCK).chain(0..SLIDERS.len())
}
const LAST_MINUTE: u16 = 1439;
/// So often the panel looks whether the day has gone on.
const LOOKS: usize = 0xDA7;
const LOOKS_MS: u32 = 200;

/// Where that key puts the clock: a minute on or back, an hour with Ctrl, around midnight.
fn clock_keyed(now: u16, key: usize, is_far: bool) -> Option<u16> {
    let by = if is_far { 60 } else { 1 };
    let whole = LAST_MINUTE + 1;
    Some(match key {
        HOME => 0,
        END => LAST_MINUTE,
        own if own == ARROWS[0] || own == ARROWS[1] => (now + whole - by) % whole,
        own if own == ARROWS[2] || own == ARROWS[3] => (now + by) % whole,
        _ => return None,
    })
}

impl Slider {
    fn value(&self, mut own: Controls) -> i32 {
        *(self.of)(&mut own)
    }

    fn with(&self, mut own: Controls, value: f64) -> Controls {
        *(self.of)(&mut own) =
            value.round().clamp(f64::from(self.ends[0]), f64::from(self.most)) as i32;
        own
    }

    fn text(&self, own: Controls) -> String {
        let value = f64::from(self.value(own)) / 100.0;
        let value = value.round() + 0.0; // never "-0"
        if self.ends[0] < 0 { format!("{value:.0}°") } else { format!("{value:.0} %") }
    }
}

/// The number that was typed, in hundredths; None: it is none.
fn typed(text: &str) -> Option<f64> {
    let own = text.trim().trim_end_matches(['°', '%']).trim().replace(',', ".");
    own.parse().ok().filter(|own: &f64| own.is_finite()).map(|own| own * 100.0)
}

/// The running clock can move while its edit still shows the minute at focus.
/// Tab and focus loss may commit the same edit in succession.
fn edited_minute(field: &Cell<Option<u16>>, text: &str, now: u16) -> Option<u16> {
    let value = clock::typed(text);
    let changed = value.filter(|&at| at != now && field.get() != Some(at));
    field.set(Some(changed.unwrap_or(now)));
    changed
}

pub struct Lighting {
    window: Cell<Pointer>,
    letters: RefCell<Option<Letters>>,
    fields: Cell<[Pointer; FIELDS]>,
    parts: RefCell<Vec<Part>>,
    near: Cell<Option<usize>>,
    /// What the clock showed when it was laid last.
    shown: Cell<Option<u16>>,
    /// Minute actually written to the field (not advanced underneath an edit).
    field_minute: Cell<Option<u16>>,
    /// The slider whose knob is held.
    held: Cell<Option<usize>>,
    /// What was pressed last or reached with Tab, while no field has the keys: the arrows move it
    /// when it is a slider, Space presses it when it is a box or the button. Only with Tab it has a
    /// frame.
    at: Cell<Option<Act>>,
    has_frame: Cell<bool>,
    /// The hint of a slider, at the mouse as in the Python window.
    rests: Resting,
}

impl Default for Lighting {
    fn default() -> Self {
        Self {
            window: Cell::new(null_mut()),
            letters: RefCell::default(),
            fields: Cell::new([null_mut(); FIELDS]),
            parts: RefCell::default(),
            near: Cell::new(None),
            shown: Cell::new(None),
            field_minute: Cell::new(None),
            held: Cell::new(None),
            at: Cell::new(None),
            has_frame: Cell::new(false),
            rests: Resting::default(),
        }
    }
}

impl Lighting {
    fn clear_edits(&self) {
        self.held.set(None);
        self.field_minute.set(None);
        self.shown.set(None);
        self.near.set(None);
        self.has_frame.set(false);
        self.at.set(None);
        self.fields.set([null_mut(); FIELDS]);
        self.parts.take();
    }

    pub fn is(&self, window: Pointer) -> bool {
        self.is_open() && self.window.get() == window
    }

    fn is_open(&self) -> bool {
        !self.window.get().is_null()
    }

    fn redraws(&self) {
        draws_anew(self.window.get(), None, false);
    }

    fn part(&self, x: i32, y: i32) -> Option<usize> {
        let is_there = |own: &Part| own.does.is_some() && holds(&own.place, x, y);
        self.parts.borrow().iter().position(is_there)
    }

    fn act(&self, x: i32, y: i32) -> Option<Act> {
        match self.parts.borrow()[self.part(x, y)?].does {
            Some(Does::Lighting(act)) => Some(act),
            _ => None,
        }
    }
}

impl State {
    fn wishes(&self) -> Wishes {
        self.now.get().wishes
    }

    /// Open the panel, or bring it to the front.
    pub(super) fn sets_light(&self) {
        let own = &self.lighting;
        if own.is_open() {
            SetFocus(own.window.get());
            return;
        }
        own.letters.replace(Some(self.own_letters()));
        let picture = self.places.get().picture;
        let mut at = Point { x: picture.left + 12, y: picture.top + 12 };
        let class = class_twice("AnnoLighting", answers);
        let owner = self.window.get();
        {
            ClientToScreen(owner, &mut at);
            let title = "Lighting settings";
            let window = makes_window(&class, title, [0, PANEL], [at.x, at.y, 10, 10], owner);
            if window.is_null() {
                return self.say(crate::window::failed("the lighting settings"));
            }
            own.window.set(window);
            let is_dark = i32::from(self.theme().name != "light");
            sets_frame(window, DARK_TITLE, is_dark);
            let look = if is_dark == 1 { "DarkMode_Explorer" } else { "Explorer" };
            let kind = wide("EDIT");
            let letters = own.letters.borrow();
            let font = letters.as_ref().map_or(null_mut(), |own| own.font(Font::Usual));
            own.fields.set(std::array::from_fn(|_| {
                let how = CHILD | EDIT | 2; // ES_RIGHT
                let field = makes_window(&kind, "", [0, how], [0, 0, 0, 0], window);
                themes(field, look);
                gives_font(field, font);
                field
            }));
            keeps_state(window, &raw const *self);
        }
        self.lays_light();
        rings(own.window.get(), LOOKS, LOOKS_MS);
        ShowWindow(own.window.get(), SHOWN);
    }

    /// The minute of the day, where the clock can be set.
    fn minute(&self) -> Option<u16> {
        clock::minute(self.game_shown(), &self.wishes())
    }

    fn sets_clock(&self, minute: u16) {
        let time = clock::at_minute(self.game_shown(), minute.min(LAST_MINUTE));
        time.into_iter().for_each(|own| self.does(Does::Sees(Sees::Game(own))));
    }

    fn stops(&self) -> Vec<Stop> {
        let now = self.wishes();
        let is_usual = now.controls == Controls::default();
        stops(
            now.world().is_some(),
            is_usual,
            self.minute().is_some(),
            clock::can_advance(self.game_shown()),
        )
    }

    /// The day has gone on, or a clock was found meanwhile.
    fn looks_at_clock(&self) {
        let shown = self.minute();
        let own = &self.lighting;
        if own.shown.get() != shown {
            self.lays_light();
        }
    }

    /// The light was chosen elsewhere, in a menu for example.
    pub(super) fn light_changed(&self) {
        if self.lighting.is_open() {
            self.lays_light();
        }
    }

    /// It has another scale now; *long*: where Windows wants it, or 0.
    pub(super) fn scales_light(&self, long: isize) {
        let own = &self.lighting;
        if own.is_open() {
            self.letters_anew(own.window.get(), long, (&own.letters, &own.fields.get()));
            self.lays_light();
        }
    }

    fn shuts_light(&self) {
        let window = self.lighting.window.replace(null_mut());
        self.lighting.rests.ends(window);
        self.lighting.clear_edits();
        forgets_state(window);
        DestroyWindow(window);
    }

    pub(super) fn does_light(&self, act: Act) {
        if let Some(change) = Self::lighting_action(self.wishes(), act) {
            self.does(Does::Sees(change));
        }
    }

    fn lighting_action(own: Wishes, act: Act) -> Option<Sees> {
        let controls = own.controls;
        Some(match act {
            Act::Lamps => Sees::Lamps(!own.lamps()),
            Act::World => Sees::GameLight(own.world().is_some()),
            Act::Runs => Sees::Runs(!own.runs),
            Act::Stays => Sees::Controls(Controls { stays: !controls.stays, ..controls }),
            Act::Reset => Sees::Controls(Controls::default()),
            Act::Slide(_) => return None,
        })
    }

    fn sets_control(&self, number: usize, value: f64) {
        let own = SLIDERS[number].with(self.wishes().controls, value);
        self.does(Does::Sees(Sees::Controls(own)));
    }

    /// The knob that is held is pulled to *x*.
    fn slides_light(&self, number: usize, x: i32) {
        let does = Some(Does::Lighting(Act::Slide(number)));
        let place =
            self.lighting.parts.borrow().iter().find(|own| own.does == does).map(|own| own.place);
        let Some(place) = place else { return };
        let knob = KNOB * 3 / 2;
        let (left, right) = (place.left + knob, place.right - knob);
        let share = (f64::from(x - left) / f64::from((right - left).max(1))).clamp(0.0, 1.0);
        if number == CLOCK {
            return self.sets_clock((share * f64::from(LAST_MINUTE)).round() as u16);
        }
        let [least, most] = SLIDERS[number].ends.map(f64::from);
        self.sets_control(number, least + share * (most - least));
    }

    /// A tour's click on that slider with the mouse, at a *share* of it, once or *twice*: what its
    /// field said before and says after. None: the slider is not there or off.
    pub(super) fn clicks_light(&self, number: usize, share: f32, twice: bool) -> Option<String> {
        let (own, does) = (&self.lighting, Some(Does::Lighting(Act::Slide(number))));
        let place = own.parts.borrow().iter().find(|own| own.does == does)?.place;
        let (field, window) = (own.fields.get()[number], own.window.get());
        let x = place.left + ((place.right - place.left) as f32 * share) as i32;
        let long = ((place.top + place.bottom) / 2) as isize * 0x1_0000 + x as isize;
        let before = text_of(field);
        // As Windows sends them: the second press of a double click has a name of its own.
        let all = [(LEFT_DOWN, 1), (LEFT_UP, 0), (DOUBLE_CLICK, 1), (LEFT_UP, 0)];
        for &(kind, word) in &all[..if twice { 4 } else { 2 }] {
            mouse_says(window, kind, word, long);
        }
        let name = SLIDERS.get(number).map_or(CLOCK_NAME, |own| own.name);
        Some(format!("{name}: {before} -> {}", text_of(field)))
    }

    /// A tour: every part of the panel in a line, the fields with what stands in them.
    pub(super) fn tells_light(&self) -> Vec<String> {
        let own = &self.lighting;
        let handles = own.fields.get();
        let mut fields = displayed_fields().map(|at| handles[at]);
        let parts = own.parts.borrow();
        let line = |own: &Part| match own.kind {
            Kind::Field => format!("[field] {}", fields.next().map(text_of).unwrap_or_default()),
            _ => told(own),
        };
        let mut all: Vec<String> = parts.iter().map(line).collect();
        if own.is_open() && self.wishes().world().is_none() {
            all.push(format!("[text] {}", WHY_OFF.join(" ")));
        }
        all
    }

    /// A tour's click with the mouse on the box or button of that name; false: there is none, or it
    /// is off.
    pub(super) fn presses_light(&self, name: &str) -> bool {
        let own = &self.lighting;
        let name = if name == "Reset" { RESET } else { name };
        let is_it = |own: &&Part| {
            super::toured::same_name(&own.text, name) && matches!(own.does, Some(Does::Lighting(_)))
        };
        let Some(place) = own.parts.borrow().iter().find(is_it).map(|own| own.place) else {
            return false;
        };
        let (x, y) = ((place.left + place.right) / 2, (place.top + place.bottom) / 2);
        for (kind, word) in [(LEFT_DOWN, 1), (LEFT_UP, 0)] {
            mouse_says(own.window.get(), kind, word, y as isize * 0x1_0000 + x as isize);
        }
        true
    }

    /// A tour writes that into the field of a slider and leaves it with Enter.
    pub(super) fn writes_light(&self, number: usize, text: &str) {
        if let Some(&field) = self.lighting.fields.get().get(number).filter(|own| !own.is_null()) {
            SetFocus(field);
            labels(field, text);
            posts(field, KEY_DOWN, ENTER, 0);
        }
    }

    /// What was typed is taken; what is no number goes back to what it was.
    fn takes_typed(&self, number: usize) {
        let (own, field) = (&self.lighting, self.lighting.fields.get()[number]);
        if own.is_open() && number == CLOCK {
            let (Some(now), text) = (self.minute(), text_of(field)) else { return };
            let change = edited_minute(&own.field_minute, &text, now);
            labels(field, &clock::of_day(change.unwrap_or(now)));
            if let Some(at) = change {
                self.sets_clock(at);
            }
            return;
        }
        if !own.is_open() || self.wishes().world().is_none() {
            return;
        }
        let text = text_of(field);
        if text.trim() == SLIDERS[number].text(self.wishes().controls) {
            return;
        }
        match typed(&text) {
            Some(value) => self.sets_control(number, value),
            None => self.lays_light(),
        }
    }

    /// Put all of it in its place, and make the window as large as that.
    fn lays_light(&self) {
        let own = &self.lighting;
        let letters = own.letters.borrow();
        let (Some(letters), theme, now) = (letters.as_ref(), self.theme(), self.wishes()) else {
            return;
        };
        let is_studio = now.world().is_some();
        let (high, gap, pad) = (letters.high, 6, 12);
        let wide_of = |text: &str| letters.wide(text, Font::Usual);
        let names = SLIDERS.iter().map(|own| own.name).chain([CLOCK_NAME]);
        let label = names.map(wide_of).max().unwrap_or(0);
        let number = DIGITS * wide_of("0") + 12;
        let width = wide_of(RESET) + 24;
        let hint = WHY_OFF.into_iter().map(wide_of).max().unwrap_or_default();
        let end = (pad + label + 8 + SLIDER + 8 + number).max(pad + hint + gap + width);
        let line = |row: i32, left, right| {
            let top = pad + row * (high + gap);
            Rect { left, top, right, bottom: top + high }
        };
        let does = |act, is: bool| Some(if is { Does::Lighting(act) } else { Does::NotNow });
        let stays = "Lock studio lighting to the scene";
        let minute = self.minute();
        let can_advance = minute.is_some() && clock::can_advance(self.game_shown());
        own.shown.set(minute);
        let checks = [
            (0, "Asset lights", now.lamps(), Act::Lamps, true),
            (1, "Game lighting", !is_studio, Act::World, true),
            (3, RUNS, now.runs && can_advance, Act::Runs, can_advance),
            (4, stays, now.controls.stays, Act::Stays, is_studio),
        ];
        let mut parts = Vec::new();
        for (row, text, is_on, act, is) in checks {
            parts.push(Part::new(line(row, pad, end), Kind::Check(is_on), text, does(act, is)));
        }
        let mut slides = |row, at, name, share: f64, text: String, is_on| {
            let color = if is_on { theme.text } else { theme.off };
            let kind = Kind::Label(Font::Usual, color, Side::Left);
            parts.push(Part::new(line(row, pad, pad + label), kind, name, None));
            let place = line(row, pad + label + 8, pad + label + 8 + SLIDER);
            let kind = Kind::Slider(share as f32);
            parts.push(Part::new(place, kind, "", does(Act::Slide(at), is_on)));
            let place = line(row, end - number, end);
            parts.push(Part::new(place, Kind::Field, "", None));
            self.fills_light(at, place, text, is_on, letters);
        };
        for at in displayed_fields() {
            if at == CLOCK {
                let share = f64::from(minute.unwrap_or(0)) / f64::from(LAST_MINUTE);
                let text = minute.map_or(String::new(), clock::of_day);
                slides(2, CLOCK, CLOCK_NAME, share, text, minute.is_some());
                continue;
            }
            let slider = &SLIDERS[at];
            let [least, most] = slider.ends.map(f64::from);
            let share = (f64::from(slider.value(now.controls)) - least) / (most - least);
            slides(at as i32 + 5, at, slider.name, share, slider.text(now.controls), is_studio);
        }
        // Keep the studio hint clear of the disabled reset button at large text sizes.
        let last = line(9, end - width, end);
        let is_usual = now.controls == Controls::default();
        let resets = does(Act::Reset, is_studio && !is_usual);
        parts.push(Part::new(last, Kind::Button, RESET, resets));
        own.parts.replace(parts);
        let window = own.window.get();
        {
            let (mut whole, mut inside) = (Rect::default(), Rect::default());
            GetWindowRect(window, &mut whole);
            GetClientRect(window, &mut inside);
            let across = end + pad + (whole.right - whole.left) - inside.right;
            let bottom = last.top + (2 * letters.line).max(high) + pad;
            let down = bottom + (whole.bottom - whole.top) - inside.bottom;
            let how = 0x2 | NO_ACTIVATE_NO_ORDER; // SWP_NOMOVE
            SetWindowPos(window, null_mut(), 0, 0, across, down, how);
        }
        own.redraws();
    }

    fn fills_light(&self, at: usize, place: Rect, text: String, is_on: bool, letters: &Letters) {
        let field = self.lighting.fields.get()[at];
        let top = (place.top + place.bottom - letters.line) / 2;
        let (left, across) = (place.left + 5, place.right - place.left - 10);
        {
            let how = NO_ACTIVATE_NO_ORDER;
            SetWindowPos(field, null_mut(), left, top, across, letters.line, how);
            // A day that runs does not take away what is being typed.
            let is_typed = at == CLOCK && GetFocus() == field;
            if at == CLOCK && !is_typed {
                self.lighting.field_minute.set(self.lighting.shown.get());
            }
            if text_of(field) != text && !is_typed {
                labels(field, &text);
            }
            EnableWindow(field, i32::from(is_on));
            ShowWindow(field, 8); // SW_SHOWNA
        }
    }

    /// Tab: the keys go to the next control, or to the one before.
    fn tabs_light(&self, field: Option<usize>) {
        let own = &self.lighting;
        field.into_iter().for_each(|own| self.takes_typed(own)); // it can turn "Reset" on
        let all = self.stops();
        let from = field.map(Stop::Field).or(own.at.get().map(Stop::Of));
        let is_back = GetKeyState(SHIFT) < 0;
        match next(&all, from, is_back) {
            Some(Stop::Field(number)) => {
                let to = own.fields.get()[number];
                SetFocus(to);
                marks_letters(to, 0, -1);
            }
            Some(Stop::Of(act)) => {
                SetFocus(own.window.get());
                own.at.set(Some(act));
                own.has_frame.set(true);
            }
            None => {}
        }
        own.redraws();
    }

    /// A key while the panel has them; whether it was one of its own.
    pub(super) fn keys_of_light(&self, message: &Message) -> bool {
        let fields = self.lighting.fields.get();
        let field = fields.iter().position(|&own| own == message.window);
        match message.word {
            ESCAPE => self.shuts_light(),
            ENTER => field.into_iter().for_each(|own| self.takes_typed(own)),
            TAB => self.tabs_light(field),
            SPACE if field.is_none() => {
                let all = self.stops();
                let is_on = |own: &Act| all.contains(&Stop::Of(*own));
                match self.lighting.at.get().filter(is_on) {
                    Some(act) if !matches!(act, Act::Slide(_)) => {
                        self.does_light(act);
                        if act == Act::Reset {
                            // It is gone now: Tab goes on from what stood before it.
                            self.lighting.at.set(Some(Act::Slide(SLIDERS.len() - 1)));
                            self.lighting.redraws();
                        }
                    }
                    _ => return false,
                }
            }
            // The slider that has the keys, as a slider of the Python window takes them. While one
            // types in a field the keys are the field's.
            _ => {
                let is_studio = self.wishes().world().is_some();
                let is_on = |own: &Act| field.is_none() && is_studio != (*own == Act::Slide(CLOCK));
                let Some(Act::Slide(number)) = self.lighting.at.get().filter(is_on) else {
                    return false;
                };
                if number == CLOCK {
                    let is_far = GetKeyState(CONTROL) < 0;
                    let to = self.minute().and_then(|own| clock_keyed(own, message.word, is_far));
                    to.into_iter().for_each(|own| self.sets_clock(own));
                    return to.is_some();
                }
                let now = SLIDERS[number].value(self.wishes().controls);
                let is_far = GetKeyState(CONTROL) < 0;
                let Some(value) = keyed(&SLIDERS[number], now, message.word, is_far) else {
                    return false;
                };
                self.sets_control(number, f64::from(value));
            }
        }
        true
    }

    /// The mouse has rested on a slider.
    fn tells_slider(&self) {
        let own = &self.lighting;
        let window = own.window.get();
        let Some(over) = own.rests.rested(window) else { return };
        let place = own.parts.borrow().get(over).map(|own| own.place);
        let letters = own.letters.borrow().as_ref().map(Letters::again);
        if let (Some(place), Some(letters)) = (place, letters) {
            own.rests.shows(window, BACK, (self.theme(), letters), place);
        }
    }

    fn draws_light(&self, device: Pointer, inside: Rect) {
        let (own, theme) = (&self.lighting, self.theme());
        let letters = own.letters.borrow();
        let Some(letters) = letters.as_ref() else { return };
        let brush = Brush { device, theme, letters };
        brush.fill(inside, theme.panel);
        let parts = own.parts.borrow();
        for (number, part) in parts.iter().enumerate() {
            brush.draw(part, own.near.get() == Some(number));
        }
        let at = own.at.get().filter(|_| own.has_frame.get()).map(Does::Lighting);
        if let Some(part) = parts.iter().find(|own| at.is_some() && own.does == at) {
            let Rect { left, top, right, bottom } = part.place;
            let around =
                Rect { left: left - 3, top: top - 2, right: right + 3, bottom: bottom + 2 };
            brush.edge(around, theme.accent);
        }
        let words = if self.wishes().world().is_none() { WHY_OFF } else { [""; 2] };
        let top = parts.last().map_or(0, |own| own.place.top);
        for (row, text) in (0..).zip(words) {
            let top = top + row * letters.line;
            let place = Rect { left: 12, top, bottom: top + letters.line, ..inside };
            brush.text(text, place, Font::Usual, theme.soft, Side::Left);
        }
    }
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
    let own = &state.lighting;
    let (x, y) = (i32::from(long as u16 as i16), i32::from((long >> 16) as u16 as i16));
    match kind {
        PAINT => paints(window, |device, inside| state.draws_light(device, inside)),
        PAINT_BACKGROUND => return 1,
        EDIT_COLORS | OFF_COLORS => {
            let theme = state.theme();
            let is_on = kind == EDIT_COLORS;
            SetTextColor(word as Pointer, if is_on { theme.text } else { theme.off });
            SetBkColor(word as Pointer, theme.field);
            return state.field.get() as isize;
        }
        COMMAND if word >> 16 & 0xFFFF == ENTERED => {
            own.at.set(None);
            own.redraws();
        }
        COMMAND if word >> 16 & 0xFFFF == LEFT_BY => {
            let field = own.fields.get().iter().position(|&own| own == long as Pointer);
            field.into_iter().for_each(|own| state.takes_typed(own));
        }
        MOUSE_MOVE => {
            if word & 1 == 0 && own.held.take().is_some() {
                ReleaseCapture(); // it was let go elsewhere
            }
            if let Some(number) = own.held.get() {
                state.slides_light(number, x);
            }
            let near = own.part(x, y);
            if own.near.replace(near) != near {
                own.redraws();
            }
            // A slider says how to get its usual value back, once the mouse rests on it.
            let is_slider = |at: &usize| {
                let does = own.parts.borrow().get(*at).and_then(|own| own.does);
                matches!(does, Some(Does::Lighting(Act::Slide(_))))
            };
            let over = near.filter(|at| own.held.get().is_none() && is_slider(at));
            own.rests.moves(window, over);
            let size = size_of::<Track>() as u32;
            let mut track = Track { size, flags: 2, window, time: 0 }; // TME_LEAVE
            TrackMouseEvent(&mut track);
        }
        MOUSE_LEFT => own.rests.moves(window, None),
        TIMER if word == LOOKS => state.looks_at_clock(),
        TIMER if word == Resting::TIMER => state.tells_slider(),
        LEFT_DOWN => {
            own.rests.ends(window);
            SetFocus(window);
            let act = own.act(x, y);
            if act.is_some() {
                own.at.set(act);
                own.has_frame.set(false);
                own.redraws();
            }
            if let Some(Act::Slide(number)) = act {
                own.held.set(Some(number));
                SetCapture(window);
                state.slides_light(number, x);
            }
        }
        // The others are pressed again when the button goes up.
        DOUBLE_CLICK => {
            if let Some(Act::Slide(CLOCK)) = own.act(x, y) {
                state.does(Does::Sees(Sees::Game(Time::Day)));
            } else if let Some(Act::Slide(number)) = own.act(x, y) {
                let usual = SLIDERS[number].value(Controls::default());
                state.sets_control(number, f64::from(usual));
            }
        }
        LEFT_UP => {
            if own.held.take().is_some() {
                ReleaseCapture();
            } else if let Some(act) = own.act(x, y) {
                state.does_light(act);
            }
        }
        SCALE_CHANGED => state.scales_light(long),
        CLOSE => state.shuts_light(),
        // SAFETY: the message goes on to Windows as it came.
        _ => return unsafe { DefWindowProcW(window, kind, word, long) },
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_reads_clock_first_and_keeps_disabled_fields_in_write_order() {
        for clock in ["13:00", ""] {
            let writes = ["0°", "100%", "80%", "30%", clock];
            let rows = displayed_fields()
                .map(|at| {
                    let label = SLIDERS.get(at).map_or(CLOCK_NAME, |slider| slider.name);
                    (label, writes[at])
                })
                .collect::<Vec<_>>();
            assert_eq!(
                rows,
                [
                    ("Time of day", clock),
                    ("Direction", "0°"),
                    ("Strength", "100%"),
                    ("Background opacity", "80%"),
                    ("Background blur", "30%"),
                ]
            );
        }
    }

    #[test]
    fn the_panel_forgets_edits_but_reset_only_changes_studio_controls() {
        let lighting = Lighting::default();
        lighting.field_minute.set(Some(450));
        lighting.held.set(Some(CLOCK));
        lighting.at.set(Some(Act::Lamps));
        lighting.clear_edits();
        assert_eq!(lighting.field_minute.get(), None);
        assert_eq!(lighting.held.get(), None);
        assert_eq!(lighting.at.get(), None);
        let mut own = Wishes::default();
        own.take(Sees::Game(Time::Night));
        own.take(State::lighting_action(own, Act::World).unwrap());
        own.take(State::lighting_action(own, Act::Lamps).unwrap());
        let lamps = own.lamps();
        let world = own.world().unwrap();
        own.take(State::lighting_action(own, Act::Stays).unwrap());
        assert_ne!(own.controls, Controls::default());
        own.take(State::lighting_action(own, Act::Reset).unwrap());
        assert_eq!(own.controls, Controls::default());
        assert_eq!((own.lamps(), own.world()), (lamps, Some(world)));
        own.take(State::lighting_action(own, Act::World).unwrap());
        assert_eq!(own.time(), Some(Time::Night));
    }

    #[test]
    fn the_keys_move_a_slider_by_a_degree_or_a_per_cent() {
        let (turn, strong) = (&SLIDERS[0], &SLIDERS[1]);
        assert_eq!(keyed(turn, 0, ARROWS[2], false), Some(100));
        assert_eq!(keyed(turn, 0, ARROWS[0], true), Some(-1000));
        assert_eq!(keyed(turn, 17950, ARROWS[3], false), Some(18000), "it stops at its end");
        assert_eq!(keyed(turn, 5, HOME, false), Some(-18000));
        assert_eq!(keyed(turn, 5, END, false), Some(18000));
        assert_eq!(keyed(strong, 0, ARROWS[1], false), Some(0));
        assert_eq!(keyed(strong, 10000, ARROWS[2], true), Some(11000));
        assert_eq!(keyed(strong, 30000, ARROWS[2], false), Some(30000));
        assert_eq!(keyed(strong, 30000, 0x41, false), None);
        let largest = strong.value(strong.with(Controls::default(), typed("3e7").unwrap()));
        assert_eq!(largest, i32::MAX);
        assert_eq!(keyed(strong, largest, ARROWS[2], true), Some(largest));
        assert_eq!(keyed(strong, largest, ARROWS[0], false), Some(largest - 100));
    }

    #[test]
    fn tab_and_focus_loss_do_not_seek_a_running_clock_unless_edited() {
        let field = Cell::new(Some(1439));
        // It is past midnight now but the focused field still shows the old minute.
        assert_eq!(edited_minute(&field, "23:59", 1), None);
        assert_eq!(field.get(), Some(1));
        assert_eq!(edited_minute(&field, "00:01", 2), None);
        assert_eq!(edited_minute(&field, "01:30", 3), Some(90));
        assert_eq!(edited_minute(&field, "01:30", 90), None);
        assert_eq!(edited_minute(&field, "wrong", 91), None);
        assert_eq!(field.get(), Some(91));
    }

    #[test]
    fn the_keys_turn_the_clock_around_midnight() {
        assert_eq!(clock_keyed(0, ARROWS[0], false), Some(1439));
        assert_eq!(clock_keyed(1439, ARROWS[2], false), Some(0));
        assert_eq!(clock_keyed(780, ARROWS[3], true), Some(840));
        assert_eq!(clock_keyed(30, ARROWS[1], true), Some(1410));
        assert_eq!((clock_keyed(780, HOME, false), clock_keyed(780, 0x41, false)), (Some(0), None));
    }

    #[test]
    fn tab_goes_through_all_that_is_on() {
        let own = stops(true, false, false, false);
        assert_eq!(own.len(), 3 + 2 * SLIDERS.len() + 1);
        assert_eq!(own[3..5], [Stop::Of(Act::Slide(0)), Stop::Field(0)]);
        let (first, reset) = (Stop::Of(Act::Lamps), Stop::Of(Act::Reset));
        assert_eq!((next(&own, None, false), next(&own, None, true)), (Some(first), Some(reset)));
        assert_eq!(next(&own, Some(reset), false), Some(first));
        assert_eq!(next(&own, Some(first), true), Some(reset));
        assert_eq!(next(&own, Some(Stop::Field(0)), false), Some(Stop::Of(Act::Slide(1))));
        // In the light of the game only two boxes are on, and "Reset" not when all is as usual.
        assert_eq!(stops(false, false, false, false), [first, Stop::Of(Act::World)]);
        assert_eq!(stops(false, false, true, true).len(), 5);
        let manual = stops(false, false, true, false);
        assert!(manual.contains(&Stop::Field(CLOCK)));
        assert!(!manual.contains(&Stop::Of(Act::Runs)));
        assert!(!stops(true, true, false, false).contains(&reset));
        assert_eq!(next(&stops(true, true, false, false), Some(reset), false), Some(first));
    }

    #[test]
    fn a_value_reads_as_it_is_written() {
        let mut own = Controls::default();
        assert_eq!(SLIDERS.each_ref().map(|one| one.text(own)), ["0°", "100 %", "0 %", "50 %"]);
        own = SLIDERS[0].with(own, typed(" -200,5° ").unwrap());
        own = SLIDERS[1].with(own, typed("350").unwrap());
        own = SLIDERS[3].with(own, typed("120 %").unwrap());
        assert_eq!((own.rotation, own.strength, own.blur), (-18000, 35000, 10000));
        assert_eq!((typed("x"), typed("inf")), (None, None));
    }
}
