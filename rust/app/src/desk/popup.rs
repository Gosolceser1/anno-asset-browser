//! The menus, drawn by the program itself like those of the Python window (app/popup_menu.py):
//! those of Windows have other colours, distances and signs.
use std::cell::Cell;
use std::ptr::{null, null_mut};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use super::does::Does;
use super::emblem;
use super::look::{Font, Letters, Theme, blend};
use super::part::{Brush, Side, holds};
use crate::system::*;

const PAD: i32 = 5; // above and below the rows,
const MARK: i32 = 26; // left of a text,
const GAP: i32 = 28; // and before a key
const RULE: i32 = 9;
const RESTS: Duration = Duration::from_millis(180); // before the menu of a row opens
const TICK: u32 = 40;
const NOT_ACTIVE: u32 = 0x0800_0000 | 0x80 | 0x8; // WS_EX_NOACTIVATE, TOOLWINDOW, TOPMOST

pub enum Line {
    Does { text: String, key: &'static str, mark: &'static str, does: Does, is_switch: bool },
    Inside(String, Vec<Line>),
    Rule,
}

impl Line {
    pub fn new(text: impl Into<String>, key: &'static str, does: Does) -> Self {
        Self::Does { text: text.into(), key, mark: "", does, is_switch: false }
    }

    /// One that is on or off.
    pub fn switch(text: impl Into<String>, key: &'static str, is_on: bool, does: Does) -> Self {
        let mark = if is_on { "✓" } else { "" };
        Self::Does { text: text.into(), key, mark, does, is_switch: true }
    }

    /// One of several.
    pub fn choice(text: impl Into<String>, is_on: bool, does: Does) -> Self {
        let mark = if is_on { "●" } else { "" };
        Self::Does { text: text.into(), key: "", mark, does, is_switch: false }
    }

    /// One of several, with what it means.
    pub fn explained(text: &str, about: &'static str, is_on: bool, does: Does) -> Self {
        let mark = if is_on { "●" } else { "" };
        Self::Does { text: text.into(), key: about, mark, does, is_switch: false }
    }

    fn is_usable(&self) -> bool {
        !matches!(self, Self::Rule | Self::Does { does: Does::NotNow, .. })
    }

    fn is_chosen(&self) -> bool {
        matches!(self, Self::Does { mark: "●", .. })
    }

    fn text(&self) -> &str {
        match self {
            Self::Does { text, .. } | Self::Inside(text, _) => text,
            Self::Rule => "",
        }
    }
}

/// Where a menu opens: under a button, or over it when there is no room.
#[derive(Clone, Copy)]
pub struct Under {
    pub x: i32,
    pub y: i32,
    pub above: i32,
    /// At least so wide.
    pub least: i32,
}

/// One menu or a menu inside it.
struct Pane<'a> {
    window: Pointer,
    lines: &'a [Line],
    brush: (&'a Theme, &'a Letters),
    place: Rect,
    at: Cell<Option<usize>>,
    scrolled: Cell<i32>,
    whole: i32,
}

impl<'a> Pane<'a> {
    /// *flips*: where its right edge goes when there is no room at the right; *edge*: what its
    /// right edge should not pass.
    fn open(
        owner: Pointer,
        lines: &'a [Line],
        look: (&'a Theme, &'a Letters),
        under: Under,
        [flips, edge]: [Option<i32>; 2],
    ) -> Box<Self> {
        let letters = look.1;
        let measure = |text: &str| letters.wide(text, Font::Usual);
        let key = |own: &Line| if let Line::Does { key, .. } = own { measure(key) } else { 0 };
        let keys = lines.iter().map(key).max().unwrap_or(0);
        let texts = lines.iter().map(|own| measure(own.text())).max().unwrap_or(60);
        let wide = MARK + texts + if keys > 0 { GAP + keys } else { GAP } + 14;
        let wide = wide.max(under.least - 2) + 2;
        let row = letters.line + 8;
        let whole: i32 =
            lines.iter().map(|own| if matches!(own, Line::Rule) { RULE } else { row }).sum();
        let whole = whole + 2 * PAD;
        let room = free_at(under.x, under.y);
        let high = (whole + 2).min(room.bottom - room.top);
        let (mut x, mut y) = (under.x, under.y);
        if let Some(right) = flips.filter(|_| x + wide > room.right) {
            x = right - wide;
        }
        if let Some(edge) = edge {
            x = x.min(edge - wide);
        }
        if y + high > room.bottom {
            let above = under.above - high;
            y = if above >= room.top { above } else { room.bottom - high };
        }
        let (x, y) = (x.min(room.right - wide).max(room.left), y.max(room.top));
        let class = class("AnnoMenu", answers);
        let mut own = Box::new(Self {
            window: null_mut(),
            lines,
            brush: look,
            place: Rect { left: x, top: y, right: x + wide, bottom: y + high },
            at: Cell::new(None),
            scrolled: Cell::new(0),
            whole,
        });
        unsafe {
            let module = GetModuleHandleW(null());
            let (style, none) = (0x8000_0000, null_mut()); // WS_POPUP
            let (class, name) = (class.as_ptr(), null());
            own.window = CreateWindowExW(
                NOT_ACTIVE, class, name, style, x, y, wide, high, owner, none, module, none,
            );
            // It only reads it, as long as the pane is there.
            SetWindowLongPtrW(own.window, USER_DATA, (&raw const *own).cast::<Pane>() as isize);
            let small = 3_i32; // round corners, Windows 11
            DwmSetWindowAttribute(own.window, ROUND_CORNERS, (&raw const small).cast(), 4);
            ShowWindow(own.window, 4); // SW_SHOWNOACTIVATE
        }
        own
    }

    /// Where the line with that number is, in the pane.
    fn row(&self, number: usize) -> Rect {
        let row = self.brush.1.line + 8;
        let high = |own: &Line| if matches!(own, Line::Rule) { RULE } else { row };
        let before: i32 = self.lines[..number].iter().map(high).sum();
        let top = 1 + PAD + before - self.scrolled.get();
        let right = self.place.right - self.place.left - 1;
        Rect { left: 1, top, right, bottom: top + high(&self.lines[number]) }
    }

    /// The line at a place of the screen, if it can be used.
    fn line_at(&self, x: i32, y: i32) -> Option<usize> {
        let (x, y) = (x - self.place.left, y - self.place.top);
        let is_there = |&at: &usize| self.lines[at].is_usable() && holds(&self.row(at), x, y);
        (0..self.lines.len()).find(is_there)
    }

    fn choose(&self, at: Option<usize>) {
        if self.at.replace(at) == at {
            return;
        }
        if let Some(at) = at {
            let (row, high) = (self.row(at), self.place.bottom - self.place.top);
            self.scroll((row.top - PAD).min(0) + (row.bottom + PAD - high).max(0));
        }
        self.redraw();
    }

    fn scroll(&self, by: i32) {
        let most = (self.whole + 2 - (self.place.bottom - self.place.top)).max(0);
        self.scrolled.set((self.scrolled.get() + by).clamp(0, most));
        self.redraw();
    }

    fn redraw(&self) {
        unsafe { InvalidateRect(self.window, null(), 0) };
    }

    /// The next line that can be used, round the end.
    fn step(&self, from: Option<usize>, by: isize) -> Option<usize> {
        let many = self.lines.len() as isize;
        let from = from.map_or(if by > 0 { -1 } else { many }, |own| own as isize);
        let mut all = (1..=many).map(|own| (from + by * own).rem_euclid(many) as usize);
        all.find(|&at| self.lines[at].is_usable())
    }

    /// The next line that begins with that letter; the same one when there is no other.
    fn begins_with(&self, letter: char) -> Option<usize> {
        let many = self.lines.len();
        let first = self.at.get().map_or(0, |own| own + 1);
        (0..many).map(|own| (first + own) % many).find(|&at| {
            let text = match &self.lines[at] {
                Line::Does { text, .. } | Line::Inside(text, _) => text,
                Line::Rule => return false,
            };
            self.lines[at].is_usable() && text.to_lowercase().starts_with(letter)
        })
    }

    fn draw(&self, device: Pointer) {
        let (theme, letters) = self.brush;
        let brush = Brush { device, theme, letters };
        let whole = Rect {
            left: 0,
            top: 0,
            right: self.place.right - self.place.left,
            bottom: self.place.bottom - self.place.top,
        };
        let line = blend(theme.panel, theme.text, 0.22);
        brush.frame(whole, line, theme.panel);
        for (number, own) in self.lines.iter().enumerate() {
            let row = self.row(number);
            if matches!(own, Line::Rule) {
                let top = row.top + RULE / 2;
                brush.fill(Rect { top, bottom: top + 1, ..row }, line);
                continue;
            }
            let is_chosen = self.at.get() == Some(number);
            if is_chosen {
                brush.fill(Rect { left: 5, right: row.right - 4, ..row }, theme.accent);
            }
            let color = match () {
                _ if is_chosen => theme.on_accent,
                _ if own.is_usable() => theme.text,
                _ => blend(theme.text, theme.panel, 0.6),
            };
            let (mark, end, is_soft) = match own {
                Line::Does { mark, key, .. } => (*mark, *key, own.is_usable() && !is_chosen),
                _ => ("", "›", false),
            };
            let left = Rect { right: MARK, ..row };
            brush.text(mark, left, Font::Sign, color, Side::Middle);
            brush.text(own.text(), Rect { left: MARK, ..row }, Font::Usual, color, Side::Left);
            let soft = blend(theme.text, theme.panel, 0.4);
            let right = Rect { right: row.right - 12, ..row };
            let color = if is_soft { soft } else { color };
            brush.text(end, right, Font::Usual, color, Side::Right);
        }
        brush.edge(whole, line);
    }
}

impl Drop for Pane<'_> {
    fn drop(&mut self) {
        unsafe {
            SetWindowLongPtrW(self.window, USER_DATA, 0);
            DestroyWindow(self.window);
        }
    }
}

/// What is free for windows on the screen at that place.
pub fn free_at(x: i32, y: i32) -> Rect {
    let mut info = Monitor { size: size_of::<Monitor>() as u32, ..Monitor::default() };
    unsafe { GetMonitorInfoW(MonitorFromPoint(Point { x, y }, 2), &mut info) };
    info.free
}

type Answers = unsafe extern "system" fn(Pointer, u32, usize, isize) -> isize;

/// The class of a small window of the program, by its name. Windows knows it after the first
/// time; without it no window opens, and the user goes on as if nothing had been asked.
pub fn class(name: &str, answers: Answers) -> Vec<u16> {
    class_of(name, answers, 0)
}

/// The same for a window that Windows also tells of double clicks.
pub fn class_twice(name: &str, answers: Answers) -> Vec<u16> {
    class_of(name, answers, 0x8) // CS_DBLCLKS
}

fn class_of(name: &str, answers: Answers, more: u32) -> Vec<u16> {
    // Made once, as handles: the pointers of Windows may not be shared between threads.
    static ICONS: OnceLock<[usize; 2]> = OnceLock::new();
    let small = || 16 * unsafe { GetDpiForSystem() } as usize / 96;
    let icons = ICONS.get_or_init(|| [64, small()].map(|size| emblem::icon(size) as usize));
    let name = wide(name);
    let class = Class {
        size: size_of::<Class>() as u32,
        style: 0x0002_0000 | more, // CS_DROPSHADOW
        answers,
        class_extra: 0,
        window_extra: 0,
        module: unsafe { GetModuleHandleW(null()) },
        icon: icons[0] as Pointer,
        cursor: unsafe { LoadCursorW(null_mut(), ARROW) },
        background: null_mut(),
        menu: null(),
        name: name.as_ptr(),
        small_icon: icons[1] as Pointer,
    };
    unsafe { RegisterClassExW(&class) };
    name
}

unsafe extern "system" fn answers(window: Pointer, kind: u32, word: usize, long: isize) -> isize {
    unsafe {
        match kind {
            PAINT => {
                let pane = GetWindowLongPtrW(window, USER_DATA) as *const Pane;
                paints(window, |device, _| {
                    if let Some(pane) = pane.as_ref() {
                        pane.draw(device);
                    }
                });
                0
            }
            PAINT_BACKGROUND => 1,
            0x21 => 3, // WM_MOUSEACTIVATE: MA_NOACTIVATE
            _ => DefWindowProcW(window, kind, word, long),
        }
    }
}

/// Open *lines* as a menu and wait for what the user takes; None: nothing.
pub fn ask(
    owner: Pointer,
    lines: &[Line],
    theme: &Theme,
    letters: &Letters,
    under: Under,
) -> Option<Does> {
    let look = (theme, letters);
    let first = Pane::open(owner, lines, look, under, [None, edge_of(owner, &under)]);
    if first.window.is_null() {
        return None;
    }
    if under.least > 0 {
        first.choose(lines.iter().position(Line::is_chosen)); // a list opens on its choice
    }
    unsafe {
        SetCapture(first.window);
        SetTimer(first.window, 1, TICK, null());
    }
    let mut panes = vec![first];
    let mut rests: Option<Instant> = None;
    let mut before = cursor();
    let mut message: Message = unsafe { std::mem::zeroed() };
    let taken = loop {
        if unsafe { GetMessageW(&mut message, null_mut(), 0, 0) } <= 0 {
            // The program ends: its own loop has to hear of it.
            unsafe { PostQuitMessage(0) };
            break None;
        }
        let at = cursor();
        let under = panes.iter().rposition(|own| holds(&own.place, at.x, at.y));
        match message.kind {
            MOUSE_MOVE | LEFT_DOWN | LEFT_UP | RIGHT_DOWN | RIGHT_UP | MIDDLE_DOWN | MIDDLE_UP
            | WHEEL => {
                let is_press = [LEFT_DOWN, RIGHT_DOWN, MIDDLE_DOWN].contains(&message.kind);
                if is_press && under.is_none() {
                    break None;
                }
                let has_moved = (at.x, at.y) != (before.x, before.y);
                before = at;
                let Some(number) = under else { continue };
                if message.kind == WHEEL {
                    let notches = (message.word >> 16) as u16 as i16;
                    panes[number].scroll(-i32::from(notches) / 3);
                }
                let line = panes[number].line_at(at.x, at.y);
                if (has_moved || is_press) && line != panes[number].at.get() {
                    panes[number].choose(line);
                    rests = Some(Instant::now());
                }
                if message.kind == LEFT_UP
                    && let Some(line) = line
                {
                    match &panes[number].lines[line] {
                        Line::Does { does, .. } => break Some(*does),
                        _ => opens(&mut panes, number, owner),
                    }
                }
            }
            TIMER => {
                // Somebody else has the mouse, or another program is in front.
                if unsafe { GetCapture() } != panes[0].window {
                    break None;
                }
                if rests.is_some_and(|own| own.elapsed() >= RESTS) {
                    rests = None;
                    let number = under.unwrap_or(panes.len() - 1);
                    opens(&mut panes, number, owner);
                }
            }
            KEY_DOWN | SYSTEM_KEY_DOWN => {
                let last = panes.len() - 1;
                let pane = &panes[last];
                match message.word {
                    0x28 => pane.choose(pane.step(pane.at.get(), 1)),
                    0x26 => pane.choose(pane.step(pane.at.get(), -1)),
                    0x24 => pane.choose(pane.step(None, 1)),
                    0x23 => pane.choose(pane.step(None, -1)),
                    0x0D | 0x20 | 0x27 => {
                        let line = pane.at.get().map(|at| &pane.lines[at]);
                        match line {
                            Some(Line::Does { does, .. }) if message.word != 0x27 => {
                                break Some(*does);
                            }
                            Some(Line::Inside(..)) => {
                                opens(&mut panes, last, owner);
                                let own = &panes[panes.len() - 1];
                                own.choose(own.step(None, 1));
                            }
                            _ => {}
                        }
                    }
                    0x25 | 0x1B if last > 0 => {
                        panes.pop();
                    }
                    0x1B | 0x12 | 0x79 => break None, // Escape, Alt, F10
                    // The keys of letters and digits have the numbers of those.
                    key @ (0x30..=0x39 | 0x41..=0x5A) => {
                        let letter = (key as u8 as char).to_ascii_lowercase();
                        if let Some(at) = pane.begins_with(letter) {
                            pane.choose(Some(at));
                        }
                    }
                    _ => {}
                }
            }
            _ => unsafe {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            },
        }
    };
    unsafe { ReleaseCapture() };
    while panes.pop().is_some() {} // the innermost goes first
    taken
}

/// Shut what is open inside the pane with that *number*, and open what its line has.
fn opens<'a>(panes: &mut Vec<Box<Pane<'a>>>, number: usize, owner: Pointer) {
    let pane = &panes[number];
    let Some(at) = pane.at.get() else { return panes.truncate(number + 1) };
    let lines = pane.lines;
    if let (Some(next), Line::Inside(_, inside)) = (panes.get(number + 1), &lines[at])
        && std::ptr::eq(next.lines, inside.as_slice())
    {
        return;
    }
    let (row, place, look) = (pane.row(at), pane.place, pane.brush);
    panes.truncate(number + 1);
    if let Line::Inside(_, inside) = &lines[at] {
        let y = place.top + row.top - 1 - PAD;
        let above = y + row.bottom - row.top;
        let under = Under { x: place.right - 3, y, above, least: 0 };
        panes.push(Pane::open(owner, inside, look, under, [Some(place.left + 3), None]));
    }
}

/// A menu under a button stays inside the window; one at the mouse has no such edge.
fn edge_of(owner: Pointer, under: &Under) -> Option<i32> {
    if under.above == under.y {
        return None;
    }
    let (mut inside, mut at) = (Rect::default(), Point::default());
    unsafe {
        GetClientRect(owner, &mut inside);
        ClientToScreen(owner, &mut at);
    }
    Some(at.x + inside.right - 4)
}

fn cursor() -> Point {
    let mut at = Point::default();
    unsafe { GetCursorPos(&mut at) };
    at
}
