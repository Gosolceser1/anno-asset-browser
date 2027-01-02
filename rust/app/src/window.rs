//! The window: it hands on what the user does and draws nothing itself.
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::Sender;

use crate::camera::OPPOSITE;
use crate::desk::{CONTROL, FULL_SCREEN};
use crate::hover::ON_NAME;
use crate::system::*;
use crate::{Button, Event, Told, tour};

/// The colour of the view while nothing is in it, as Windows has it (red in the lowest byte): that
/// of the window around it.
pub static EMPTY: AtomicU32 = AtomicU32::new(0);

const WIDE: i32 = 1280; // when it opens, at a scale of 100 %
const HIGH: i32 = 800;
const F11: usize = 0x7A;
const NOTCH: f64 = 120.0; // WHEEL_DELTA
const WITH_SHIFT: usize = 0x4; // MK_SHIFT
const USUAL_DPI: i32 = 96;

/// Which window it is, for other threads too.
#[derive(Clone, Copy)]
pub struct Place(isize);

impl Place {
    pub fn of(window: Pointer) -> Self {
        Self(window as isize)
    }

    pub fn pointer(self) -> Pointer {
        self.0 as Pointer
    }
}

/// Closes the window when the thread that draws in it ends.
pub struct Closes(pub Place);

impl Drop for Closes {
    fn drop(&mut self) {
        posts(self.0.pointer(), PICTURE_ENDED, 0, 0);
    }
}

pub struct Window {
    place: Place,
    // It is where the window's own number points to, as long as that is there.
    _tells: Box<Sender<Told>>,
}

impl Window {
    /// Opens one that tells *tell* what happens, *inside* another one; None: out of sight.
    pub fn open(tell: Sender<Told>, inside: Option<Pointer>) -> Result<Self, String> {
        let (name, tells) = (wide("AnnoPicture"), Box::new(tell));
        // SAFETY: null is this program itself. The name ends with a 0 and lives through the call,
        // which copies the class; `answers` is there as long as the program.
        unsafe {
            SetProcessDpiAwarenessContext(ALL_SCALES);
            let module = GetModuleHandleW(std::ptr::null());
            let class = Class {
                size: size_of::<Class>() as u32,
                style: REDRAWS,
                answers,
                class_extra: 0,
                window_extra: 0,
                module,
                icon: null_mut(),
                cursor: LoadCursorW(null_mut(), ARROW),
                background: null_mut(),
                menu: std::ptr::null(),
                name: name.as_ptr(),
                small_icon: null_mut(),
            };
            if RegisterClassExW(&class) == 0 {
                return Err(failed("the window's class"));
            }
            let scaled = |pixels: i32| pixels * GetDpiForSystem() as i32 / USUAL_DPI;
            let window = makes_window(
                &name,
                "",
                [0, if inside.is_some() { CHILD } else { OVERLAPPED }],
                [0, 0, scaled(WIDE), scaled(HIGH)],
                inside.unwrap_or(null_mut()),
            );
            if window.is_null() {
                return Err(failed("the window"));
            }
            keeps_state(window, &raw const *tells);
            Ok(Self { place: Place(window as isize), _tells: tells })
        }
    }

    pub fn place(&self) -> Place {
        self.place
    }

    /// Hands on what happens until the window is gone, but for what *takes* has dealt with.
    pub fn serve(&self, takes: impl Fn(&Message) -> bool) {
        let mut message = Message::NONE;
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            if takes(&message) {
                continue;
            }
            // SAFETY: GetMessageW has filled in the message, and it goes on as it came.
            unsafe {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
}

pub fn failed(what: &str) -> String {
    format!("Windows did not make {what}: {}", std::io::Error::last_os_error())
}

/// How large the inside of the window is, never nothing.
pub fn size_of_inside(place: Place) -> (i32, i32) {
    let mut rect = Rect::default();
    GetClientRect(place.pointer(), &mut rect);
    (rect.right.max(1), rect.bottom.max(1))
}

/// The milliseconds between the clicks of a double click, as the user has set them in Windows.
pub fn double_click() -> u32 {
    GetDoubleClickTime()
}

/// Two signed numbers of 16 bits in one.
fn halves(long: isize) -> (i32, i32) {
    (i32::from(long as u16 as i16), i32::from((long >> 16) as u16 as i16))
}

/// The Event that a message of Windows is, None for all others.
fn event_of(window: Pointer, kind: u32, word: usize, long: isize) -> Option<Event> {
    let (x, y) = halves(long);
    let press = |button| Some(Event::Press { button, x, y });
    let release = |button| Some(Event::Release(button, std::time::Instant::now()));
    match kind {
        SIZE => Some(Event::Size { wide: x.max(1), high: y.max(1) }),
        LEFT_DOWN => press(Button::Left),
        MIDDLE_DOWN => press(Button::Middle),
        RIGHT_DOWN => press(Button::Right),
        LEFT_UP => release(Button::Left),
        MIDDLE_UP => release(Button::Middle),
        RIGHT_UP => release(Button::Right),
        MOUSE_MOVE => Some(Event::Move { x, y }),
        MOUSE_LEFT => Some(Event::Leaves),
        WHEEL => {
            // The place is on the screen here, and not in the window as in all others.
            let mut point = Point { x, y };
            ScreenToClient(window, &mut point);
            let notches = f64::from(halves(word as isize).1) / NOTCH;
            Some(Event::Wheel { notches, x: point.x, y: point.y })
        }
        KEY_DOWN if word != F11 => {
            let with = if GetKeyState(CONTROL) < 0 { OPPOSITE } else { 0 };
            Some(Event::Key(word as u32 | with))
        }
        CLOSE => Some(Event::Close),
        _ => None,
    }
}

/// The next click says where something goes: the pointer over the picture is a cross.
pub static PLACES: AtomicBool = AtomicBool::new(false);
/// In full screen the mouse rests: no pointer over the picture.
pub static RESTS: AtomicBool = AtomicBool::new(false);
const INSIDE: isize = 1; // of the window, not on its edge

/// # Safety
/// Only Windows calls it, with its messages for a window that keeps a `Sender` or nothing.
unsafe extern "system" fn answers(window: Pointer, kind: u32, word: usize, long: isize) -> isize {
    // SAFETY: `Window` has the sender in a box, and PICTURE_ENDED takes its address back before that
    // goes. A sender is not changed by what it sends.
    let tell = unsafe { state_of::<Sender<Told>>(window) };
    if let (Some(event), Some(tell)) = (event_of(window, kind, word, long), tell) {
        let own = match event {
            Event::Press { button: Button::Left, x, y } if word & WITH_SHIFT != 0 => {
                Told::Pulls([x, y])
            }
            own => Told::Does(own),
        };
        // When nobody listens any more the window is about to go.
        let _ = tell.send(own);
    }
    // SAFETY: with SCALE_CHANGED Windows gives the address of a RECT that lives through the call. What
    // this does not answer goes on to Windows as it came.
    unsafe {
        match kind {
            LEFT_DOWN | MIDDLE_DOWN | RIGHT_DOWN => {
                SetFocus(window); // the keys are for the picture then
                SetCapture(window); // or a drag would end at the window's edge
            }
            LEFT_UP | MIDDLE_UP | RIGHT_UP => {
                ReleaseCapture();
            }
            MOUSE_MOVE => {
                let size = size_of::<Track>() as u32;
                let mut track = Track { size, flags: 2, window, time: 0 }; // TME_LEAVE
                TrackMouseEvent(&mut track);
            }
            KEY_DOWN if word == F11 => {
                posts(GetParent(window), FULL_SCREEN, 0, 0);
            }
            PAINT_BACKGROUND => return 1, // the picture covers all of it: no flicker
            SET_CURSOR if long & 0xFFFF == INSIDE && RESTS.load(Ordering::Relaxed) => {
                SetCursor(null_mut());
                return 1;
            }
            SET_CURSOR if long & 0xFFFF == INSIDE && PLACES.load(Ordering::Relaxed) => {
                SetCursor(LoadCursorW(null_mut(), CROSS));
                return 1;
            }
            SET_CURSOR if long & 0xFFFF == INSIDE && ON_NAME.load(Ordering::Relaxed) => {
                SetCursor(LoadCursorW(null_mut(), HAND));
                return 1;
            }
            CLOSE => {} // the picture ends first, and then the window goes
            SCALE_CHANGED => {
                if let Some(&Rect { left, top, right, bottom }) = (long as *const Rect).as_ref() {
                    let (wide, high) = (right - left, bottom - top);
                    SetWindowPos(window, null_mut(), left, top, wide, high, NO_ACTIVATE_NO_ORDER);
                }
            }
            PICTURE_ENDED => {
                forgets_state(window);
                DestroyWindow(window);
            }
            DESTROY => PostQuitMessage(0),
            _ => return DefWindowProcW(window, kind, word, long),
        }
    }
    0
}

/// Tell the user in a box why the program cannot go on.
pub fn warn(why: &str) {
    if tour::instead("a box", why) {
        return;
    }
    let (text, title) = (wide(why), wide("Anno Asset Browser"));
    // SAFETY: both texts end with a 0 and live through the call.
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), ERROR_BOX) };
}

/// Tell it to who started the program from a console, which a program with windows has none of.
pub fn say(what: &str) {
    AttachConsole(CONSOLE_OF_PARENT);
    // The one who reads can be gone already (`| head`): no reason to stop.
    let _ = std::io::Write::write_fmt(&mut std::io::stdout(), format_args!("{what}\n"));
    crate::journal::notes(what);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_left_of_the_window_are_less_than_nothing() {
        let long = ((-7_i16 as u16 as isize) << 16) | (-3_i16 as u16 as isize);
        assert_eq!(halves(long), (-3, -7));
        assert_eq!(event_of(null_mut(), MOUSE_MOVE, 0, long), Some(Event::Move { x: -3, y: -7 }));
    }

    #[test]
    fn what_windows_says_besides_is_no_event() {
        assert_eq!(event_of(null_mut(), DESTROY, 0, 0), None);
    }
}
