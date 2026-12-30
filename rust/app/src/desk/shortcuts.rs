//! The window with the keyboard shortcuts, in groups, and a search that narrows them
//! (app/shortcuts_dialog.py).
use std::cell::{Cell, RefCell};
use std::ptr::{null, null_mut};

use super::does::Does;
use super::fields::SetWindowTheme;
use super::look::{Font, Letters};
use super::part::{Brush, Kind, Part, Side, holds};
use super::popup::class;
use super::{State, text_of};
use crate::system::*;

type Group = (&'static str, &'static [(&'static str, &'static str)]);

const GROUPS: [Group; 5] = [
    (
        "App",
        &[
            ("Ctrl+K", "Find any object or command"),
            ("?", "This list"),
            ("Ctrl+O", "Choose the game folder"),
            ("Alt+F", "Menu"),
            ("Alt+R  V  H", "Menus: jobs, appearance, help"),
            ("F1", "Read the manual"),
            ("F3  Shift+F3", "Next or previous find"),
            ("Tab", "To the next control"),
            ("Ctrl+Q", "Quit"),
        ],
    ),
    (
        "Extract and check",
        &[
            ("F5", "Extract everything"),
            ("F6", "Trial run (saves nothing)"),
            ("F7", "Check the game files"),
            ("F8", "Patched files"),
            ("F9", "Folder sizes"),
            ("Esc", "Stop the running job"),
            ("Esc", "Skip the show that plays"),
        ],
    ),
    (
        "3D view",
        &[
            ("Drag", "Turn"),
            ("Right-drag", "Move"),
            ("Right-click", "Menu for a part"),
            ("Wheel", "Zoom"),
            ("Home  F", "Reset camera"),
            ("F11", "Full screen"),
            ("Space", "Play or pause"),
            ("←  →", "One frame back or on"),
            ("F12", "Save a picture"),
            ("Ctrl+C", "Copy the picture"),
        ],
    ),
    (
        "3D view: more",
        &[
            ("1  3  7", "Front, right, top (Ctrl: opposite side)"),
            ("2  4  6  8", "Turn a little"),
            ("+  −", "Closer or further away"),
            ("5", "Perspective on or off"),
            (".", "Zoom to the selected part"),
            ("H", "Hide the selected part"),
            ("Alt+H", "Show all parts"),
            ("/", "Show only the selected part"),
            ("N", "Parts and materials"),
            ("E", "Exploded view"),
            ("Double-click", "Exploded view: open one part or floor alone"),
            ("PgUp  PgDn", "Exploded view: next or previous part"),
            ("Ctrl+PgDn  Ctrl+PgUp", "Exploded view: take a floor off, or put it back"),
            ("Shift+drag", "Exploded view: move a part"),
            ("T", "Exploded view: turn by itself"),
            ("C", "Slicing plane"),
            ("G", "Ground grid on or off"),
            ("W", "Wireframe"),
            ("R", "In-game look or plain materials"),
            ("L", "Next light"),
            ("O", "Light and particle markers"),
        ],
    ),
    (
        "Objects",
        &[
            ("Ctrl+F", "Search the asset list"),
            ("Enter", "In the search: open the first one"),
            ("Ctrl+B", "Show or hide the asset list"),
            ("→  ←", "In the list: open or close a group"),
            ("Ctrl/Shift+click", "In the list: choose several"),
            ("←  →  Backspace", "In images: before, after, back to all"),
            ("Ctrl+D", "Add to favorites, or remove"),
            ("I", "Info about the object, or close it"),
            ("Alt+←  Alt+→", "Previous or next object"),
            ("Ctrl+Z", "Undo the last change to a scene"),
            ("R  V  C  M", "Build on one ground: turn, next look, copy, move"),
        ],
    ),
];
/// The groups under each other, from left to right; then where these do not fit side by side.
const COLUMNS: [&[&[usize]]; 3] =
    [&[&[0, 1], &[2, 4], &[3]], &[&[0, 1, 4], &[2, 3]], &[&[0, 1, 4, 2, 3]]];
const BESIDE: i32 = 26; // between two columns
const AROUND: [i32; 2] = [22, 12];
const KEPT_FREE: i32 = 8; // around the window, inside that of the program
const PANEL: u32 = 0x00C8_0000 | 0x0200_0000; // WS_CAPTION, WS_SYSMENU, WS_CLIPCHILDREN
const ESCAPE: usize = 0x1B;
const KEYS: [(usize, i32, bool); 4] =
    [(0x26, -2, false), (0x28, 2, false), (0x21, -1, true), (0x22, 1, true)]; // ↑ ↓ PgUp PgDn

/// Whether a row has every word of *wanted*; "ctrl k" finds Ctrl+K.
fn fits(wanted: &str, title: &str, key: &str, action: &str) -> bool {
    let plain = |own: &str| own.to_lowercase().replace('+', " ");
    let held = plain(&format!("{title} {key} {action}"));
    plain(wanted).split_whitespace().all(|word| held.contains(word))
}

/// What is drawn: a title, a key, or what it does.
enum Shows {
    Title,
    Key,
    Action,
}

/// Go through what has the words of *wanted*, each with its place from the corner on; how much
/// room all of it takes.
fn walks(
    wanted: &str,
    columns: &[&[usize]],
    letters: &Letters,
    mut draws: impl FnMut(Shows, &str, Rect),
) -> [i32; 2] {
    let (title_high, line) = (letters.line_of(Font::Heading), letters.line + 6);
    let [mut left, mut right, mut bottom] = [0; 3];
    for groups in columns {
        let has = |group: usize| {
            let (title, rows) = GROUPS[group];
            rows.iter().filter(move |own| fits(wanted, title, own.0, own.1))
        };
        let all = || groups.iter().flat_map(|&own| has(own));
        if all().next().is_none() {
            continue;
        }
        let key = all().map(|own| letters.wide(own.0, Font::Usual)).max().unwrap_or(0) + 16;
        let action = all().map(|own| letters.wide(own.1, Font::Usual)).max().unwrap_or(0);
        let mut top = 0;
        for &group in groups.iter() {
            let mut rows = has(group).peekable();
            if rows.peek().is_none() {
                continue;
            }
            top += if top > 0 { 12 } else { 0 };
            let place =
                Rect { left, top, right: left + key + 12 + action, bottom: top + title_high };
            draws(Shows::Title, GROUPS[group].0, place);
            right = right.max(left + letters.wide(GROUPS[group].0, Font::Heading));
            top += title_high + 4;
            for (name, does) in rows {
                let wide = letters.wide(name, Font::Usual) + 16;
                let place = Rect { left, top: top + 1, right: left + wide, bottom: top + line - 1 };
                draws(Shows::Key, name, place);
                let from = left + key + 12;
                draws(Shows::Action, does, Rect { left: from, right: from + action, ..place });
                top += line;
            }
        }
        right = right.max(left + key + 12 + action);
        bottom = bottom.max(top);
        left = right + BESIDE;
    }
    [right, bottom]
}

pub struct Shortcuts {
    window: Cell<Pointer>,
    field: Cell<Pointer>,
    letters: RefCell<Option<Letters>>,
    columns: Cell<usize>,
    /// How far it is scrolled, and how far it can be.
    down: Cell<i32>,
    most: Cell<i32>,
    close: RefCell<Option<Part>>,
    is_near: Cell<bool>,
    wheel: super::wheel::Wheel,
}

impl Default for Shortcuts {
    fn default() -> Self {
        Self {
            window: Cell::new(null_mut()),
            wheel: super::wheel::Wheel::default(),
            field: Cell::new(null_mut()),
            letters: RefCell::default(),
            columns: Cell::new(0),
            down: Cell::new(0),
            most: Cell::new(0),
            close: RefCell::default(),
            is_near: Cell::new(false),
        }
    }
}

impl Shortcuts {
    pub fn is(&self, window: Pointer) -> bool {
        !self.window.get().is_null() && self.window.get() == window
    }

    fn top_of_list(letters: &Letters) -> i32 {
        AROUND[1] + letters.high + 10
    }

    /// How far it can be scrolled now, from its top again.
    fn measures(&self) {
        let letters = self.letters.borrow();
        let Some(letters) = letters.as_ref() else { return };
        let mut inside = Rect::default();
        unsafe { GetClientRect(self.window.get(), &mut inside) };
        let columns = COLUMNS[self.columns.get()];
        let [_, high] = walks(&text_of(self.field.get()), columns, letters, |_, _, _| {});
        let room = inside.bottom - Self::top_of_list(letters) - AROUND[1];
        self.most.set((high - room).max(0));
        self.down.set(0);
        self.redraws();
    }

    fn redraws(&self) {
        unsafe { InvalidateRect(self.window.get(), null(), 0) };
    }

    fn scrolls(&self, by: i32) {
        self.down.set((self.down.get() + by).clamp(0, self.most.get()));
        self.redraws();
    }

    fn shuts(&self) {
        let window = self.window.replace(null_mut());
        unsafe {
            SetWindowLongPtrW(window, USER_DATA, 0);
            DestroyWindow(window);
        }
    }

    /// A key while the window has them; whether it was one of its own.
    pub fn takes(&self, key: usize) -> bool {
        if key == ESCAPE {
            // It empties the search first.
            if text_of(self.field.get()).is_empty() {
                self.shuts();
            } else {
                unsafe { SetWindowTextW(self.field.get(), wide("").as_ptr()) };
            }
            return true;
        }
        let Some((_, by, is_page)) = KEYS.iter().find(|own| own.0 == key) else { return false };
        let line = self.letters.borrow().as_ref().map_or(0, |own| own.line + 6);
        self.scrolls(by * if *is_page { 12 * line } else { line });
        true
    }
}

impl State {
    /// Open the window, or bring the open one forward.
    pub(super) fn shows_shortcuts(&self) {
        let own = &self.shortcuts;
        if !own.window.get().is_null() {
            unsafe { SetFocus(own.field.get()) };
            return;
        }
        let letters = self.own_letters();
        let owner = self.window.get();
        let mut room = Rect::default();
        let mut corner = Point { x: 0, y: 0 };
        unsafe {
            GetClientRect(owner, &mut room);
            ClientToScreen(owner, &mut corner);
        }
        let sizes = COLUMNS.map(|own| walks("", own, &letters, |_, _, _| {}));
        let free = |own: &[i32; 2]| own[0] + 2 * (AROUND[0] + KEPT_FREE) <= room.right;
        let columns = sizes.iter().position(free).unwrap_or(COLUMNS.len() - 1);
        own.columns.set(columns);
        let top = Shortcuts::top_of_list(&letters);
        let across = sizes[columns][0] + 2 * AROUND[0];
        let high = sizes[columns][1] + top + AROUND[1];
        let class = class("AnnoShortcuts", answers);
        let (none, module) = (null_mut(), unsafe { GetModuleHandleW(null()) });
        let title = wide("Keyboard shortcuts");
        unsafe {
            let (class, title) = (class.as_ptr(), title.as_ptr());
            let window = CreateWindowExW(
                0, class, title, PANEL, 0, 0, across, high, owner, none, module, none,
            );
            if window.is_null() {
                return self.say(crate::window::failed("the window of the shortcuts"));
            }
            own.window.set(window);
            let is_dark = i32::from(self.theme().name != "light");
            DwmSetWindowAttribute(window, DARK_TITLE, (&raw const is_dark).cast(), 4);
            // Its own frame and title belong to what must fit.
            let (mut whole, mut inside) = (Rect::default(), Rect::default());
            GetWindowRect(window, &mut whole);
            GetClientRect(window, &mut inside);
            let across = across + (whole.right - whole.left) - inside.right;
            let high = high + (whole.bottom - whole.top) - inside.bottom;
            let high = high.min(room.bottom - 2 * KEPT_FREE);
            let x = corner.x + (room.right - across) / 2;
            let y = (corner.y + (room.bottom - high) / 2).max(0);
            SetWindowPos(window, null_mut(), x, y, across, high, NO_ACTIVATE_NO_ORDER);
            let look = wide(if is_dark == 1 { "DarkMode_Explorer" } else { "Explorer" });
            let (kind, style) = (wide("EDIT"), CHILD | EDIT);
            let up = AROUND[1] + (letters.high - letters.line) / 2;
            let long = 34 * letters.wide("0", Font::Usual);
            let field = CreateWindowExW(
                0,
                kind.as_ptr(),
                null(),
                style,
                AROUND[0] + 7,
                up,
                long,
                letters.line,
                window,
                none,
                module,
                none,
            );
            SetWindowTheme(field, look.as_ptr(), null());
            SendMessageW(field, SET_FONT, letters.font(Font::Usual) as usize, 1);
            let hint = wide("Search: a key or what it does");
            SendMessageW(field, SET_HINT, 1, hint.as_ptr() as isize);
            own.field.set(field);
            let button = letters.wide("Close", Font::Usual) + 20;
            GetClientRect(window, &mut inside);
            let right = inside.right - AROUND[0];
            let place = Rect {
                left: right - button,
                top: AROUND[1],
                right,
                bottom: AROUND[1] + letters.high,
            };
            own.close.replace(Some(Part::new(place, Kind::Button, "Close", Some(Does::Keys))));
            own.letters.replace(Some(letters));
            SetWindowLongPtrW(window, USER_DATA, (&raw const *self) as isize);
            own.measures();
            ShowWindow(window, SHOWN);
            SetFocus(field);
        }
    }

    fn draws_shortcuts(&self, device: Pointer, inside: Rect) {
        let (own, theme) = (&self.shortcuts, self.theme());
        let letters = own.letters.borrow();
        let Some(letters) = letters.as_ref() else { return };
        let brush = Brush { device, theme, letters };
        brush.fill(inside, theme.back);
        let (left, first) = (AROUND[0], Shortcuts::top_of_list(letters));
        let top = first - own.down.get();
        let wanted = text_of(own.field.get());
        let columns = COLUMNS[own.columns.get()];
        let room = walks(&wanted, columns, letters, |what, text, own| {
            let place = Rect {
                left: own.left + left,
                top: own.top + top,
                right: own.right + left,
                bottom: own.bottom + top,
            };
            match what {
                Shows::Title => brush.text(text, place, Font::Heading, theme.text, Side::Left),
                Shows::Key => {
                    brush.frame(place, theme.line, theme.panel);
                    brush.text(text, place, Font::Usual, theme.text, Side::Middle);
                }
                Shows::Action => brush.text(text, place, Font::Usual, theme.soft, Side::Left),
            }
        });
        if room == [0; 2] {
            let text = format!("No shortcut for “{}”", wanted.trim());
            let place =
                Rect { left, top: first, right: inside.right, bottom: first + letters.line };
            brush.text(&text, place, Font::Usual, theme.soft, Side::Left);
        }
        // What is scrolled up goes behind the search.
        brush.fill(Rect { bottom: first - 4, ..inside }, theme.back);
        let field = Rect {
            left,
            top: AROUND[1],
            right: left + 34 * letters.wide("0", Font::Usual) + 14,
            bottom: AROUND[1] + letters.high,
        };
        brush.frame(field, theme.line, theme.field);
        if let Some(close) = own.close.borrow().as_ref() {
            brush.draw(close, own.is_near.get());
        }
        if own.most.get() > 0 {
            let long = inside.bottom - first - AROUND[1];
            let all = long + own.most.get();
            let top = first + long * own.down.get() / all;
            let right = inside.right - 4;
            let bar = Rect { left: right - 6, top, right, bottom: top + long * long / all };
            brush.fill(bar, theme.line);
        }
    }
}

unsafe extern "system" fn answers(window: Pointer, kind: u32, word: usize, long: isize) -> isize {
    let state = unsafe { GetWindowLongPtrW(window, USER_DATA) } as *const State;
    let Some(state) = (unsafe { state.as_ref() }) else {
        return unsafe { DefWindowProcW(window, kind, word, long) };
    };
    let own = &state.shortcuts;
    let (x, y) = (i32::from(long as u16 as i16), i32::from((long >> 16) as u16 as i16));
    let is_close = || own.close.borrow().as_ref().is_some_and(|own| holds(&own.place, x, y));
    match kind {
        PAINT => paints(window, |device, inside| state.draws_shortcuts(device, inside)),
        PAINT_BACKGROUND => return 1,
        EDIT_COLORS => unsafe {
            let theme = state.theme();
            SetTextColor(word as Pointer, theme.text);
            SetBkColor(word as Pointer, theme.field);
            return state.field.get() as isize;
        },
        COMMAND if word >> 16 & 0xFFFF == TEXT_CHANGED => own.measures(),
        MOUSE_MOVE => {
            let is_near = is_close();
            if own.is_near.replace(is_near) != is_near {
                own.redraws();
            }
        }
        LEFT_UP if is_close() => own.shuts(),
        WHEEL => {
            let line = own.letters.borrow().as_ref().map_or(0, |own| own.line + 6);
            own.scrolls(-own.wheel.turns(word) as i32 * line);
        }
        CLOSE => own.shuts(),
        _ => return unsafe { DefWindowProcW(window, kind, word, long) },
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_group_stands_once_in_each_order() {
        for columns in COLUMNS {
            let mut all: Vec<usize> = columns.iter().flat_map(|own| own.iter().copied()).collect();
            all.sort_unstable();
            assert_eq!(all, [0, 1, 2, 3, 4]);
        }
    }

    #[test]
    fn a_search_finds_a_key_or_what_it_does() {
        assert!(fits("ctrl k", "App", "Ctrl+K", "Find any object or command"));
        assert!(fits("GRID", "3D view: more", "G", "Ground grid on or off"));
        assert!(!fits("grid ctrl", "3D view: more", "G", "Ground grid on or off"));
        assert!(fits(" ", "App", "?", "This list"));
    }
}
