//! What stands in the window: every button, label, line and field is a `Part` with its place.
//! The pages say where the parts are, and here they are drawn, all in the same way.
use std::rc::Rc;

use super::does::Does;
use super::icons::Icon;
use super::look::{Font, Letters, Theme};
use crate::system::*;

/// What a part looks like: the styles of the Python window.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// Only a colour.
    Fill(u32),
    /// Text: its colour, and where it stands in its place.
    Label(Font, u32, Side),
    Button,
    /// The button of a panel that is open.
    Open,
    Accent,
    /// One of several beside each other, and the one that is chosen.
    Segment(bool),
    /// On the bars: only its text, until the mouse is over it.
    Flat(Font),
    /// A choice out of a list.
    Choice,
    /// A field to write in; the writing itself is a window of its own.
    Field,
    Check(bool),
    Radio(bool),
    /// Text that does something, in its colour; underlined always, or only under the mouse.
    Link(u32, bool),
    /// A picture alone, one of several, and whether it is the open one; its name where there is no
    /// picture.
    Pick(bool),
    /// A picture with a name under it.
    Tile,
    /// A picture with its name and one more line under it.
    Card,
    /// A position from 0 to 1 on a line. The other is one with a larger knob.
    Position(f32),
    Slider(f32),
}

/// Between the edge of a tile and its picture.
pub const AROUND_TILE: i32 = 7;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Left,
    Middle,
    Right,
}

#[derive(Clone)]
pub struct Part {
    pub place: Rect,
    pub kind: Kind,
    pub text: String,
    /// None: nothing happens when it is pressed.
    pub does: Option<Does>,
    pub icon: Option<Rc<Icon>>,
    /// What rests under the mouse says of it, when that is not the same for all that do so.
    pub hint: Option<Rc<str>>,
}

impl Part {
    pub fn new(place: Rect, kind: Kind, text: impl Into<String>, does: Option<Does>) -> Self {
        Self { place, kind, text: text.into(), does, icon: None, hint: None }
    }

    /// The same with a hint of its own.
    pub fn hinted(self, hint: impl Into<Rc<str>>) -> Self {
        Self { hint: Some(hint.into()), ..self }
    }

    /// A text that is longer than its place ends in "…", and all of it is the hint.
    pub fn fits(&mut self, letters: &Letters) {
        let Kind::Label(font, ..) = self.kind else { return };
        let room = self.place.right - self.place.left;
        if room <= 0 || letters.wide(&self.text, font) <= room {
            return;
        }
        let short = letters.cut_in(&self.text, room, font);
        let whole = std::mem::replace(&mut self.text, short);
        self.hint.get_or_insert_with(|| whole.into());
    }

    /// It can be seen but not used: grey.
    fn is_off(&self) -> bool {
        matches!(self.does, None | Some(Does::NotNow))
    }

    pub fn is_used(&self) -> bool {
        !self.is_off()
    }
}

pub fn holds(place: &Rect, x: i32, y: i32) -> bool {
    place.left <= x && x < place.right && place.top <= y && y < place.bottom
}

pub fn inner(place: Rect, by: i32) -> Rect {
    let Rect { left, top, right, bottom } = place;
    Rect { left: left + by, top: top + by, right: right - by, bottom: bottom - by }
}

/// Draws on a device of Windows.
pub struct Brush<'a> {
    pub device: Pointer,
    pub theme: &'a Theme,
    pub letters: &'a Letters,
}

const LINE_HIGH: i32 = 4;
pub const KNOB: i32 = 6;

impl Brush<'_> {
    pub fn fill(&self, place: Rect, color: u32) {
        SetDCBrushColor(self.device, color);
        fills(self.device, &place, GetStockObject(DEVICE_BRUSH));
    }

    pub fn frame(&self, place: Rect, line: u32, inside: u32) {
        self.fill(place, line);
        self.fill(inner(place, 1), inside);
    }

    /// Only the lines round *place*.
    pub fn edge(&self, place: Rect, line: u32) {
        let Rect { left, top, right, bottom } = place;
        self.fill(Rect { bottom: top + 1, ..place }, line);
        self.fill(Rect { top: bottom - 1, ..place }, line);
        self.fill(Rect { right: left + 1, ..place }, line);
        self.fill(Rect { left: right - 1, ..place }, line);
    }

    pub fn text(&self, text: &str, mut place: Rect, font: Font, color: u32, side: Side) {
        let how = ONE_LINE
            | MIDDLE
            | match side {
                Side::Left => 0,
                Side::Middle => CENTERED,
                Side::Right => 2,
            };
        // SAFETY: the text ends with a 0, as -1 says, and lives through the call; without
        // DT_MODIFYSTRING nothing is written into it.
        unsafe {
            SelectObject(self.device, self.letters.font(font));
            SetTextColor(self.device, color);
            SetBkMode(self.device, 1); // TRANSPARENT
            DrawTextW(self.device, wide(text).as_ptr(), -1, &mut place, how);
        }
    }

    /// A filled circle.
    fn disc(&self, x: i32, y: i32, radius: i32, color: u32) {
        SetDCBrushColor(self.device, color);
        SelectObject(self.device, GetStockObject(DEVICE_BRUSH));
        SelectObject(self.device, GetStockObject(NO_PEN));
        Ellipse(self.device, x - radius, y - radius, x + radius + 1, y + radius + 1);
    }

    /// The small arrow of a choice.
    fn arrow(&self, x: i32, y: i32, color: u32) {
        let half = self.letters.line / 6;
        for at in 0..=half {
            for side in [-1, 1] {
                let (left, top) = (x + side * (half - at), y - half / 2 + at);
                self.fill(Rect { left, top, right: left + 2, bottom: top + 2 }, color);
            }
        }
    }

    /// The box of a switch, or the ring of one among several.
    fn mark(&self, part: &Part, is_on: bool, is_ring: bool) {
        let (theme, size) = (self.theme, self.letters.line * 4 / 5);
        let Rect { left, top, bottom, .. } = part.place;
        let (left, top) = (left + 1, (top + bottom - size) / 2);
        let place = Rect { left, top, right: left + size, bottom: top + size };
        let is_off = part.is_off();
        let line = if is_off { theme.off } else { theme.soft };
        let fill = if is_off { theme.off_back } else { theme.field };
        if is_ring {
            let (x, y) = (left + size / 2, top + size / 2);
            self.disc(x, y, size / 2, if is_on { theme.accent } else { line });
            self.disc(x, y, size / 2 - 1, if is_on { theme.accent } else { fill });
            if is_on {
                self.disc(x, y, size / 5, theme.on_accent);
            }
        } else if is_on {
            self.fill(place, if is_off { theme.off } else { theme.accent });
            self.text("✓", place, Font::Sign, theme.on_accent, Side::Middle);
        } else {
            self.frame(place, line, fill);
        }
        let left = place.right + self.letters.line / 3;
        let color = if is_off { theme.off } else { theme.text };
        self.text(&part.text, Rect { left, ..part.place }, Font::Usual, color, Side::Left);
    }

    /// Draws *part*; *is_near*: the mouse is over it.
    pub fn draw(&self, part: &Part, is_near: bool) {
        let (theme, place, is_off) = (self.theme, part.place, part.is_off());
        let is_near = is_near && !is_off;
        let color = |own: u32| if is_off { theme.off } else { own };
        let (font, color) = match part.kind {
            Kind::Fill(color) => return self.fill(place, color),
            Kind::Label(font, color, side) => {
                return self.text(&part.text, place, font, color, side);
            }
            Kind::Button | Kind::Open => {
                let (line, back) = match (part.kind, is_near) {
                    _ if is_off => (theme.off_back, theme.off_back),
                    (_, true) => (theme.line, theme.near),
                    (Kind::Open, _) => (theme.accent, theme.chosen),
                    _ => (theme.line, theme.button),
                };
                self.frame(place, line, back);
                (Font::Usual, color(theme.text))
            }
            Kind::Accent | Kind::Segment(true) => {
                let back = if is_near { theme.accent_near } else { theme.accent };
                self.fill(place, if is_off { theme.off_back } else { back });
                (Font::Usual, color(theme.on_accent))
            }
            Kind::Segment(false) => {
                self.fill(place, if is_near { theme.near } else { theme.field });
                (Font::Usual, color(if is_near { theme.text } else { theme.soft }))
            }
            Kind::Flat(font) => {
                if is_near {
                    self.fill(place, theme.near);
                }
                (font, color(if is_near { theme.text } else { theme.soft }))
            }
            Kind::Choice => {
                let back = if is_off { theme.off_back } else { theme.field };
                self.frame(place, if is_near { theme.near } else { theme.line }, back);
                let room = Rect { left: place.left + 7, right: place.right - 24, ..place };
                self.text(&part.text, room, Font::Usual, color(theme.text), Side::Left);
                let middle = (place.top + place.bottom) / 2;
                let arrow = if is_near { theme.text } else { theme.soft };
                return self.arrow(place.right - 15, middle, color(arrow));
            }
            Kind::Field => return self.frame(place, theme.line, theme.field),
            Kind::Check(is_on) => return self.mark(part, is_on, false),
            Kind::Radio(is_on) => return self.mark(part, is_on, true),
            Kind::Link(color, is_always) => {
                let font = if is_always || is_near { Font::Link } else { Font::Usual };
                return self.text(&part.text, place, font, color, Side::Left);
            }
            Kind::Pick(is_open) => {
                let line = if is_open || is_near { theme.accent } else { theme.line };
                self.frame(place, line, if is_open { theme.chosen } else { theme.panel });
                if is_open {
                    self.edge(inner(place, 1), line);
                }
                let Some(icon) = &part.icon else {
                    let text =
                        self.letters.cut_in(&part.text, place.right - place.left - 6, Font::Usual);
                    return self.text(&text, place, Font::Usual, theme.soft, Side::Middle);
                };
                return icon.draw(self.device, place);
            }
            Kind::Tile => return self.tile(part, is_near),
            Kind::Card => {
                self.frame(place, if is_near { theme.accent } else { theme.line }, theme.panel);
                let (around, line) = (AROUND_TILE, self.letters.line);
                let below = place.bottom - 2 * line - around;
                let picture = Rect { bottom: below, ..inner(place, around) };
                self.fill(picture, theme.field);
                if let Some(icon) = &part.icon {
                    icon.draw(self.device, picture);
                }
                let left = place.left + around;
                let words = Rect { left, top: below + 3, bottom: below + 3 + line, ..place };
                return self.text(&part.text, words, Font::Usual, theme.text, Side::Left);
            }
            Kind::Position(at) => return self.position(place, at, is_off, KNOB, theme.text),
            Kind::Slider(at) => {
                return self.position(place, at, is_off, KNOB * 3 / 2, theme.accent);
            }
        };
        self.text(&part.text, place, font, color, Side::Middle);
    }

    fn position(&self, place: Rect, at: f32, is_off: bool, knob: i32, color: u32) {
        let (theme, middle) = (self.theme, (place.top + place.bottom) / 2);
        let (left, right) = (place.left + knob, place.right - knob);
        let x = left + ((right - left) as f32 * at.clamp(0.0, 1.0)) as i32;
        let line = |left, right, color| {
            let top = middle - LINE_HIGH / 2;
            self.fill(Rect { left, top, right, bottom: top + LINE_HIGH }, color);
        };
        line(left, right, theme.line);
        line(left, x, if is_off { theme.off } else { theme.accent });
        self.disc(x, middle, knob, if is_off { theme.off } else { color });
    }

    fn tile(&self, part: &Part, is_near: bool) {
        let (theme, place) = (self.theme, part.place);
        self.fill(place, if is_near { theme.near } else { theme.back });
        let words = self.letters.line + AROUND_TILE + 4;
        let picture = Rect { bottom: place.bottom - words, ..inner(place, AROUND_TILE) };
        self.fill(picture, theme.panel);
        if let Some(icon) = &part.icon {
            icon.draw(self.device, picture);
        }
        let below = Rect { top: place.bottom - words, bottom: place.bottom - 4, ..place };
        self.text(&part.text, below, Font::Usual, theme.text, Side::Middle);
    }
}
