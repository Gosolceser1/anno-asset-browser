//! Questions in the look of the program (app/ask.py). The buttons say what they do.
use std::cell::Cell;
use std::ptr::{null, null_mut};

use super::look::{Font, Letters, Theme};
use super::part::{Brush, Kind, Part, Side, holds};
use super::status::every_line_plain;
use super::{SHIFT, popup};
use crate::system::*;
use crate::tour;

const WRAP: i32 = 400; // at 100 %
const AROUND: i32 = 20;
const ESCAPE: usize = 0x1B;
const ENTER: usize = 0x0D;
const TAB: usize = 0x09;
const SPACE: usize = 0x20;
const LEFT: usize = 0x25;
const RIGHT: usize = 0x27;

struct Question<'a> {
    window: Pointer,
    look: (&'a Theme, &'a Letters),
    lines: Vec<Part>,
    buttons: Vec<Part>,
    /// The button that Enter takes, and the one under the mouse.
    at: Cell<usize>,
    near: Cell<Option<usize>>,
}

impl Question<'_> {
    fn draw(&self, device: Pointer, whole: Rect) {
        let (theme, letters) = self.look;
        let brush = Brush { device, theme, letters };
        brush.frame(whole, theme.line, theme.back);
        self.lines.iter().for_each(|own| brush.draw(own, false));
        for (number, own) in self.buttons.iter().enumerate() {
            brush.draw(own, self.near.get() == Some(number));
            if self.at.get() == number {
                brush.edge(own.place, theme.accent);
            }
        }
    }

    fn button_at(&self, x: i32, y: i32) -> Option<usize> {
        self.buttons.iter().position(|own| holds(&own.place, x, y))
    }

    fn wait(&self) -> Option<usize> {
        let mut message: Message = unsafe { std::mem::zeroed() };
        let redraw = || unsafe { InvalidateRect(self.window, null(), 0) };
        loop {
            if unsafe { GetMessageW(&mut message, null_mut(), 0, 0) } <= 0 {
                // The program ends: its own loop has to hear of it.
                unsafe { PostQuitMessage(0) };
                return None;
            }
            let long = message.long;
            let (x, y) = (i32::from(long as u16 as i16), i32::from((long >> 16) as u16 as i16));
            let is_own = message.window == self.window;
            match (message.kind, message.word) {
                (KEY_DOWN, ESCAPE) => return None,
                (KEY_DOWN, ENTER | SPACE) => return Some(self.at.get()),
                (KEY_DOWN, TAB | LEFT | RIGHT) => {
                    let many = self.buttons.len();
                    let is_shifted = unsafe { GetKeyState(SHIFT) } < 0;
                    let is_back = message.word == LEFT || message.word == TAB && is_shifted;
                    let by = if is_back { many - 1 } else { 1 };
                    self.at.set((self.at.get() + by) % many);
                    redraw();
                }
                (MOUSE_MOVE, _) if is_own => {
                    let near = self.button_at(x, y);
                    if self.near.replace(near) != near {
                        redraw();
                    }
                }
                (LEFT_UP, _) if is_own => {
                    if let Some(at) = self.button_at(x, y) {
                        return Some(at);
                    }
                }
                // The window behind waits for the answer.
                (KEY_DOWN | SYSTEM_KEY_DOWN | LEFT_DOWN | RIGHT_DOWN | LEFT_UP | RIGHT_UP, _) => {}
                (DOUBLE_CLICK | WHEEL, _) => {}
                _ => unsafe {
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                },
            }
        }
    }
}

unsafe extern "system" fn answers(window: Pointer, kind: u32, word: usize, long: isize) -> isize {
    unsafe {
        let own = (GetWindowLongPtrW(window, USER_DATA) as *const Question).as_ref();
        match (kind, own) {
            (PAINT, Some(own)) => paints(window, |device, whole| own.draw(device, whole)),
            (PAINT_BACKGROUND, _) => return 1,
            _ => return DefWindowProcW(window, kind, word, long),
        }
    }
    0
}

/// *text* with paths broken behind a slash where they are wider than the room.
fn broken(letters: &Letters, text: &str, room: i32) -> Vec<String> {
    let mut found = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            found.push(String::new());
        }
        for own in letters.lines(line, room) {
            let mut now = String::new();
            for part in own.split_inclusive(['\\', '/']) {
                if !now.is_empty() && letters.wide(&format!("{now}{part}"), Font::Usual) > room {
                    found.push(std::mem::take(&mut now));
                }
                now += part;
            }
            found.push(now);
        }
    }
    found
}

/// Ask over the *owner*, and wait for the number of the button; None: Esc. The first *button*
/// is what is proposed.
pub fn ask(
    owner: Pointer,
    look: (&Theme, &Letters),
    (title, text): (&str, &str),
    buttons: &[&str],
) -> Option<usize> {
    let text = &every_line_plain(text);
    if let Some(own) = tour::chooses(title, text, buttons) {
        return own;
    }
    let (theme, letters) = look;
    let room = letters.scaled(WRAP);
    let mut own = Box::new(Question {
        window: null_mut(),
        look,
        lines: Vec::new(),
        buttons: Vec::new(),
        at: Cell::new(0),
        near: Cell::new(None),
    });
    let mut top = AROUND;
    let texts = letters.lines_in(title, room, Font::Title).into_iter();
    let texts = texts.map(|line| (line, Font::Title, theme.text));
    let detail = broken(letters, text, room).into_iter();
    for (line, font, color) in texts.chain(detail.map(|line| (line, Font::Usual, theme.soft))) {
        if font == Font::Usual && own.lines.iter().all(|one| one.kind != usual(theme)) {
            top += 8;
        }
        let bottom = top + letters.line_of(font);
        let place = Rect { left: AROUND, top, right: AROUND + room, bottom };
        own.lines.push(Part::new(place, Kind::Label(font, color, Side::Left), line, None));
        top = bottom;
    }
    top += 16;
    let wide_of = |text: &str| letters.wide(text, Font::Usual) + 30;
    let mut left = AROUND + room - buttons.iter().map(|own| wide_of(own) + 6).sum::<i32>() + 6;
    for (number, text) in buttons.iter().enumerate() {
        let place = Rect { left, top, right: left + wide_of(text), bottom: top + letters.high };
        let kind = if number == 0 { Kind::Accent } else { Kind::Button };
        own.buttons.push(Part::new(place, kind, *text, Some(super::Does::Quit)));
        left = place.right + 6;
    }
    let (across, high) = (room + 2 * AROUND, top + letters.high + AROUND);
    let (class, none) = (popup::class("AnnoAsk", answers), null_mut());
    unsafe {
        let (mut inside, mut at) = (Rect::default(), Point::default());
        GetClientRect(owner, &mut inside);
        ClientToScreen(owner, &mut at);
        let (x, y) = (at.x + (inside.right - across) / 2, at.y + (inside.bottom - high) / 3);
        // The window can stand partly beside the screen; the question does not.
        let free = popup::free_at(x, y);
        let x = x.min(free.right - across).max(free.left);
        let y = y.min(free.bottom - high).max(free.top);
        let (class, module) = (class.as_ptr(), GetModuleHandleW(null()));
        let style = 0x8000_0000; // WS_POPUP
        own.window = CreateWindowExW(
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
        if own.window.is_null() {
            return None;
        }
        SetWindowLongPtrW(own.window, USER_DATA, (&raw const *own).cast::<Question>() as isize);
        ShowWindow(own.window, 5); // SW_SHOW
        SetFocus(own.window);
    }
    let found = own.wait();
    unsafe {
        SetWindowLongPtrW(own.window, USER_DATA, 0);
        DestroyWindow(own.window);
        SetFocus(owner);
    }
    found
}

fn usual(theme: &Theme) -> Kind {
    Kind::Label(Font::Usual, theme.soft, Side::Left)
}
