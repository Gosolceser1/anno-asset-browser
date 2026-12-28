//! Ctrl+K: one box that finds any object of the game and any command of the menus
//! (app/quick_find.py).
use std::cell::{Cell, RefCell};
use std::ptr::{null, null_mut};
use std::rc::Rc;

use super::does::Does;
use super::icons::Icon;
use super::look::{Font, Letters, Theme};
use super::near::near;
use super::part::{Brush, Side, holds, inner};
use super::popup::{self, Line};
use crate::system::*;

const SHOWN: usize = 10;
pub const ICON: i32 = 28;
const HIGH: i32 = ICON + 4; // of a row
const COLUMNS: [i32; 3] = [330, 210, 70]; // the name, where it is, its key
const PAD: i32 = 11; // with the line round it
const BELOW_TOP: i32 = 90;
pub const FOOT: &str = "Type an object or a command · ↑ ↓ choose · Enter opens · Esc closes";
const LINES: [usize; 2] = [0x26, 0x28]; // the keys up and down
const ENTER: usize = 0x0D;
const ESCAPE: usize = 0x1B;

/// What Enter does with a row.
#[derive(Clone, PartialEq, Debug)]
pub enum Runs {
    Does(Does),
    /// Open that file.
    Opens(String),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Entry {
    pub name: String,
    /// Its section, or the menu it is in.
    pub place: String,
    pub key: &'static str,
    pub runs: Runs,
    /// Of an object, as assets.xml names it.
    pub icon: String,
}

/// Every usable command of a menu, those of the menus in it included; a switch says whether it
/// is on.
pub fn of_menu(lines: Vec<Line>, place: &str) -> Vec<Entry> {
    let mut found = Vec::new();
    for line in lines {
        match line {
            Line::Inside(text, lines) => found.extend(of_menu(lines, &text)),
            Line::Does { does: Does::NotNow | Does::Find, .. } | Line::Rule => {}
            Line::Does { text, key, mark, does, is_switch } => {
                let state = match (is_switch, mark) {
                    (false, _) => "",
                    (true, "") => " · off",
                    (true, _) => " · on",
                };
                let place = format!("{place}{state}");
                found.push(Entry {
                    name: text,
                    place,
                    key,
                    runs: Runs::Does(does),
                    icon: "".into(),
                });
            }
        }
    }
    found
}

/// Entries with every word of *query*; names that begin with it come first.
fn find<'a>(query: &str, entries: &'a [Entry]) -> Vec<&'a Entry> {
    let query = query.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ");
    let has = |own: &&Entry| {
        let (name, place) = (own.name.to_lowercase(), own.place.to_lowercase());
        query.split(' ').all(|word| name.contains(word) || place.contains(word))
    };
    let mut hits: Vec<&Entry> = entries.iter().filter(has).collect();
    hits.sort_by_cached_key(|own| {
        let name = own.name.to_lowercase();
        (!name.starts_with(&query), !name.contains(&query), name.chars().count())
    });
    hits.truncate(SHOWN);
    hits
}

/// The box while it is open.
struct Finder<'a> {
    window: Pointer,
    edit: Pointer,
    look: (&'a Theme, &'a Letters),
    field: Pointer,
    first: &'a [Entry],
    entries: &'a [Entry],
    hits: RefCell<Vec<&'a Entry>>,
    foot: &'a str,
    /// What stands beside all of them instead of where they are.
    note: Cell<&'static str>,
    at: Cell<usize>,
    icon: &'a dyn Fn(&str) -> Option<Rc<Icon>>,
}

impl Finder<'_> {
    fn asked(&self) -> String {
        let mut text = [0_u16; 256];
        let long = unsafe { GetWindowTextW(self.edit, text.as_mut_ptr(), 256) };
        String::from_utf16_lossy(&text[..long.max(0) as usize]).trim().into()
    }

    fn fills(&self) {
        let query = self.asked();
        self.note.set("");
        let mut hits = if query.is_empty() {
            self.first.iter().take(SHOWN).collect()
        } else {
            find(&query, self.entries)
        };
        if hits.is_empty() && !query.is_empty() {
            // Nothing has these words: offer the names spelled nearly like them.
            let names = near(&query, self.entries.iter().map(|own| own.name.as_str()));
            let of = |name: &str| self.entries.iter().find(|own| own.name == name);
            hits = names.into_iter().filter_map(of).collect();
            self.note.set("Did you mean this?");
        }
        self.hits.replace(hits);
        self.choose(0);
    }

    fn choose(&self, at: usize) {
        self.at.set(at);
        unsafe { InvalidateRect(self.window, null(), 0) };
    }

    fn rows(&self) -> Rect {
        let top = PAD + field_high(self.look.1) + 8;
        let wide: i32 = COLUMNS.iter().sum();
        Rect { left: PAD, top, right: PAD + wide, bottom: top + SHOWN as i32 * HIGH }
    }

    fn row_at(&self, x: i32, y: i32) -> Option<usize> {
        let rows = self.rows();
        let at = ((y - rows.top) / HIGH) as usize;
        (holds(&rows, x, y) && at < self.hits.borrow().len()).then_some(at)
    }

    fn draw(&self, device: Pointer, whole: Rect) {
        let (theme, letters) = self.look;
        let brush = Brush { device, theme, letters };
        brush.frame(whole, theme.line, theme.panel);
        let wide = whole.right - PAD;
        let field = Rect { left: PAD, top: PAD, right: wide, bottom: PAD + field_high(letters) };
        brush.frame(field, theme.accent, theme.field);
        let (rows, hits) = (self.rows(), self.hits.borrow());
        for (number, own) in hits.iter().enumerate() {
            let top = rows.top + number as i32 * HIGH;
            let row = Rect { top, bottom: top + HIGH, ..rows };
            let is_chosen = number == self.at.get();
            if is_chosen {
                brush.fill(row, theme.accent);
            }
            let color = if is_chosen { theme.on_accent } else { theme.text };
            if let Some(icon) = (self.icon)(&own.icon) {
                icon.draw(device, Rect { right: row.left + ICON + 4, ..row });
            }
            let name = Rect { left: row.left + ICON + 10, right: row.left + COLUMNS[0] - 4, ..row };
            brush.text(&own.name, name, Font::Usual, color, Side::Left);
            let left = row.left + COLUMNS[0] + 4;
            let place = if self.note.get().is_empty() { &own.place } else { self.note.get() };
            let right = left + COLUMNS[1] - 8;
            brush.text(place, Rect { left, right, ..row }, Font::Usual, color, Side::Left);
            let key = Rect { left: row.right - COLUMNS[2], right: row.right - 4, ..row };
            brush.text(own.key, key, Font::Usual, color, Side::Right);
        }
        if hits.is_empty() && !self.asked().is_empty() {
            let row = Rect { left: rows.left + ICON + 10, bottom: rows.top + HIGH, ..rows };
            brush.text("Nothing found", row, Font::Usual, theme.text, Side::Left);
        }
        let foot =
            Rect { left: PAD, top: rows.bottom + 6, right: wide, bottom: whole.bottom - PAD };
        brush.text(self.foot, foot, Font::Usual, theme.soft, Side::Left);
    }
}

fn field_high(letters: &Letters) -> i32 {
    letters.line_of(Font::Large) + 14
}

unsafe extern "system" fn answers(window: Pointer, kind: u32, word: usize, long: isize) -> isize {
    unsafe {
        let own = (GetWindowLongPtrW(window, USER_DATA) as *const Finder).as_ref();
        let Some(own) = own else { return DefWindowProcW(window, kind, word, long) };
        match kind {
            PAINT => paints(window, |device, whole| own.draw(device, whole)),
            PAINT_BACKGROUND => return 1,
            COMMAND if word >> 16 & 0xFFFF == TEXT_CHANGED => own.fills(),
            EDIT_COLORS => {
                SetTextColor(word as Pointer, own.look.0.text);
                SetBkColor(word as Pointer, own.look.0.field);
                return own.field as isize;
            }
            _ => return DefWindowProcW(window, kind, word, long),
        }
    }
    0
}

/// Open the box over the *owner* and wait for what the user takes; None: nothing.
/// *first*: what is offered before anything is typed.
pub fn ask(
    owner: Pointer,
    (entries, first): (&[Entry], &[Entry]),
    look: (&Theme, &Letters),
    icon: &dyn Fn(&str) -> Option<Rc<Icon>>,
    foot: &str,
) -> Option<Runs> {
    let (theme, letters) = look;
    let class = popup::class("AnnoFind", answers);
    let mut own = Box::new(Finder {
        window: null_mut(),
        edit: null_mut(),
        look,
        field: unsafe { CreateSolidBrush(theme.field) },
        first,
        entries,
        foot,
        hits: RefCell::default(),
        note: Cell::new(""),
        at: Cell::new(0),
        icon,
    });
    let high = own.rows().bottom + 6 + letters.line + PAD;
    let across = own.rows().right + PAD;
    let none = null_mut();
    unsafe {
        let (mut inside, mut at) = (Rect::default(), Point::default());
        GetClientRect(owner, &mut inside);
        ClientToScreen(owner, &mut at);
        let (x, y) = (at.x + (inside.right - across) / 2, at.y + BELOW_TOP);
        let module = GetModuleHandleW(null());
        let (class, style) = (class.as_ptr(), 0x8000_0000); // WS_POPUP
        let window = CreateWindowExW(
            0x80,
            class,
            null(),
            style,
            x,
            y,
            across,
            high,
            owner,
            none,
            module,
            none,
        );
        own.window = window;
        let field = Rect { left: PAD, top: PAD, right: across - PAD, bottom: 0 };
        let field = inner(Rect { bottom: PAD + field_high(letters), ..field }, 7);
        let (kind, wide_field) = (wide("EDIT"), field.right - field.left);
        let (kind, tall) = (kind.as_ptr(), field.bottom - field.top);
        let (left, top, style) = (field.left, field.top, CHILD | EDIT);
        own.edit = CreateWindowExW(
            0,
            kind,
            null(),
            style,
            left,
            top,
            wide_field,
            tall,
            window,
            none,
            module,
            none,
        );
        SendMessageW(own.edit, SET_FONT, letters.font(Font::Large) as usize, 1);
        SetWindowLongPtrW(window, USER_DATA, (&raw const *own).cast::<Finder>() as isize);
        own.fills();
        ShowWindow(window, SHOWN_WINDOW);
        SetFocus(own.edit);
    }
    let found = wait(&own);
    unsafe {
        SetWindowLongPtrW(own.window, USER_DATA, 0);
        DestroyWindow(own.window);
        DeleteObject(own.field);
        SetFocus(owner);
    }
    found
}

const SHOWN_WINDOW: i32 = 5; // SW_SHOW

fn wait(own: &Finder) -> Option<Runs> {
    let mut message: Message = unsafe { std::mem::zeroed() };
    let taken = || own.hits.borrow().get(own.at.get()).map(|own| own.runs.clone());
    loop {
        if unsafe { GetMessageW(&mut message, null_mut(), 0, 0) } <= 0 {
            // The program ends: its own loop has to hear of it.
            unsafe { PostQuitMessage(0) };
            return None;
        }
        // A click elsewhere closes it.
        if unsafe { GetFocus() } != own.edit {
            unsafe { DispatchMessageW(&message) };
            return None;
        }
        let (x, y) =
            (i32::from(message.long as u16 as i16), i32::from((message.long >> 16) as u16 as i16));
        let is_own = message.window == own.window;
        match (message.kind, message.word) {
            (KEY_DOWN, ESCAPE) => return None,
            (KEY_DOWN, ENTER) => {
                if let Some(runs) = taken() {
                    return Some(runs);
                }
            }
            (KEY_DOWN, key) if LINES.contains(&key) => {
                let many = own.hits.borrow().len().max(1);
                let by = if key == LINES[0] { many - 1 } else { 1 };
                own.choose((own.at.get() + by) % many);
            }
            (LEFT_DOWN, _) if !is_own && message.window != own.edit => return None,
            (MOUSE_MOVE, _) if is_own => {
                own.row_at(x, y).into_iter().for_each(|at| own.choose(at));
            }
            (LEFT_UP, _) if is_own && own.row_at(x, y).is_some() => return taken(),
            _ => unsafe {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, place: &str) -> Entry {
        let (name, place) = (name.into(), place.into());
        Entry { name, place, key: "", runs: Runs::Does(Does::Quit), icon: String::new() }
    }

    #[test]
    fn names_that_begin_with_it_come_first() {
        let all = [entry("Old Bakery", "Food"), entry("Bakery", "Food"), entry("Mill", "Bakeries")];
        let names =
            |query| find(query, &all).iter().map(|own| own.name.clone()).collect::<Vec<_>>();
        assert_eq!(names("baker"), ["Bakery", "Old Bakery", "Mill"]);
        assert_eq!(names("food old"), ["Old Bakery"]);
    }

    #[test]
    fn a_menu_gives_what_can_be_used() {
        let lines = vec![
            Line::new("Not now", "", Does::NotNow),
            Line::Rule,
            Line::Inside("Look".into(), vec![Line::switch("Larger", "", true, Does::Larger)]),
        ];
        let found = of_menu(lines, "Menu");
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].name.as_str(), found[0].place.as_str()), ("Larger", "Look · on"));
    }
}
