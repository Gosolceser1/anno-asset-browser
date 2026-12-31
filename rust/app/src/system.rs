//! The calls of Windows that the program needs, written out by hand (winuser.h, wingdi.h): no
//! crate from the internet for them.
use std::ffi::{c_char, c_void};

pub type Pointer = *mut c_void;
pub type Answers = unsafe extern "system" fn(Pointer, u32, usize, isize) -> isize;

#[repr(C)]
pub struct Class {
    pub size: u32,
    pub style: u32,
    pub answers: Answers,
    pub class_extra: i32,
    pub window_extra: i32,
    pub module: Pointer,
    pub icon: Pointer,
    pub cursor: Pointer,
    pub background: Pointer,
    pub menu: *const u16,
    pub name: *const u16,
    pub small_icon: Pointer,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct Message {
    pub window: Pointer,
    pub kind: u32,
    pub word: usize,
    pub long: isize,
    pub time: u32,
    pub point: Point,
    pub private: u32,
}

impl Message {
    /// For GetMessageW to fill in.
    pub const NONE: Self = Self {
        window: std::ptr::null_mut(),
        kind: 0,
        word: 0,
        long: 0,
        time: 0,
        point: Point { x: 0, y: 0 },
        private: 0,
    };
}

/// PIXELFORMATDESCRIPTOR
#[repr(C)]
#[derive(Default)]
pub struct Pixels {
    pub size: u16,
    pub version: u16,
    pub flags: u32,
    pub kind: u8,
    pub color_bits: u8,
    pub parts: [u8; 13],
    pub depth_bits: u8,
    pub stencil_bits: u8,
    pub rest: [u8; 3],
    pub masks: [u32; 3],
}

pub const REDRAWS: u32 = 0x1 | 0x2 | 0x20; // CS_VREDRAW | CS_HREDRAW | CS_OWNDC
pub const OVERLAPPED: u32 = 0x00CF_0000 | 0x0200_0000 | 0x0400_0000; // with CLIPCHILDREN, SIBLINGS
pub const ANYWHERE: i32 = i32::MIN; // CW_USEDEFAULT
pub const ARROW: usize = 32512;
pub const CROSS: usize = 32515;
pub const HAND: usize = 32649;
pub const ALL_WAYS: usize = 32646; // arrows to four sides
pub const SHOWN: i32 = 1;
pub const MAXIMIZED: i32 = 3;
pub const USER_DATA: i32 = -21;
pub const ALL_SCALES: isize = -4; // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2
pub const NO_ACTIVATE_NO_ORDER: u32 = 0x10 | 0x4;
pub const ERROR_BOX: u32 = 0x10;
pub const CONSOLE_OF_PARENT: u32 = u32::MAX;
pub const PIXELS_FOR_GL: u32 = 0x4 | 0x20 | 0x1; // DRAW_TO_WINDOW | SUPPORT_OPENGL | DOUBLEBUFFER

pub const DESTROY: u32 = 0x2;
pub const SIZE: u32 = 0x5;
pub const PAINT_BACKGROUND: u32 = 0x14;
pub const CLOSE: u32 = 0x10;
pub const KEY_DOWN: u32 = 0x100;
pub const SYSTEM_KEY_DOWN: u32 = 0x104;
pub const PAINT: u32 = 0xF;
pub const TIMER: u32 = 0x113;
pub const SET_CURSOR: u32 = 0x20;
pub const MOUSE_LEFT: u32 = 0x2A3; // it is outside
pub const DOUBLE_CLICK: u32 = 0x203;
pub const MOUSE_MOVE: u32 = 0x200;
pub const LEFT_DOWN: u32 = 0x201;
pub const LEFT_UP: u32 = 0x202;
pub const RIGHT_DOWN: u32 = 0x204;
pub const RIGHT_UP: u32 = 0x205;
pub const MIDDLE_DOWN: u32 = 0x207;
pub const MIDDLE_UP: u32 = 0x208;
pub const WHEEL: u32 = 0x20A;
pub const SCALE_CHANGED: u32 = 0x2E0;
pub const PICTURE_ENDED: u32 = 0x8000; // WM_APP: from the picture thread

// `safe` is what cannot break the memory of the program, whatever it is given. A window, a device of
// drawing, a brush or a cursor is no address but a number in a table of Windows, which looks it up and
// answers 0 when there is none ("Handles and Objects" in the documentation of Windows); it is a
// `Pointer` only because winuser.h says so. A place that is read or filled in is a reference here, so
// that the compiler sees to it. What takes an address, a length or an unknown message stays unsafe.
#[link(name = "user32")]
unsafe extern "system" {
    pub fn RegisterClassExW(class: *const Class) -> u16;
    pub fn CreateWindowExW(
        extra: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        wide: i32,
        high: i32,
        parent: Pointer,
        menu: Pointer,
        module: Pointer,
        own: Pointer,
    ) -> Pointer;
    pub fn DefWindowProcW(window: Pointer, kind: u32, word: usize, long: isize) -> isize;
    pub safe fn GetMessageW(message: &mut Message, window: Pointer, first: u32, last: u32) -> i32;
    pub fn TranslateMessage(message: *const Message) -> i32;
    pub fn DispatchMessageW(message: *const Message) -> isize;
    pub safe fn GetAncestor(window: Pointer, which: u32) -> Pointer;
    pub fn PostMessageW(window: Pointer, kind: u32, word: usize, long: isize) -> i32;
    pub safe fn PostQuitMessage(code: i32);
    pub safe fn DestroyWindow(window: Pointer) -> i32;
    pub safe fn ShowWindow(window: Pointer, how: i32) -> i32;
    pub safe fn GetClientRect(window: Pointer, rect: &mut Rect) -> i32;
    pub safe fn GetDC(window: Pointer) -> Pointer;
    pub safe fn ReleaseDC(window: Pointer, device: Pointer) -> i32;
    pub safe fn SetCapture(window: Pointer) -> Pointer;
    pub safe fn EnableWindow(window: Pointer, is_on: i32) -> i32;
    pub safe fn ReleaseCapture() -> i32;
    pub safe fn ScreenToClient(window: Pointer, point: &mut Point) -> i32;
    pub safe fn SetCursor(cursor: Pointer) -> Pointer;
    pub safe fn LoadCursorW(module: Pointer, name: usize) -> Pointer;
    pub safe fn SetProcessDpiAwarenessContext(how: isize) -> i32;
    pub safe fn GetDpiForSystem() -> u32;
    pub fn SetWindowLongPtrW(window: Pointer, which: i32, value: isize) -> isize;
    pub safe fn GetWindowLongPtrW(window: Pointer, which: i32) -> isize;
    pub safe fn SetWindowPos(
        window: Pointer,
        after: Pointer,
        x: i32,
        y: i32,
        wide: i32,
        high: i32,
        how: u32,
    ) -> i32;
    pub fn SendMessageW(window: Pointer, kind: u32, word: usize, long: isize) -> isize;
    pub safe fn GetKeyState(key: i32) -> i16;
    /// The key and the shift keys that type that letter on the keyboard in use; -1: none.
    pub safe fn VkKeyScanW(letter: u16) -> i16;
    pub safe fn GetAsyncKeyState(key: i32) -> i16;
    pub safe fn GetDoubleClickTime() -> u32;
    pub safe fn SetFocus(window: Pointer) -> Pointer;
    pub safe fn GetDpiForWindow(window: Pointer) -> u32;
    pub fn InvalidateRect(window: Pointer, rect: *const Rect, clears: i32) -> i32;
    pub fn GetWindowTextW(window: Pointer, text: *mut u16, most: i32) -> i32;
    pub fn FillRect(device: Pointer, rect: *const Rect, brush: Pointer) -> i32;
    pub fn DrawTextW(
        device: Pointer,
        text: *const u16,
        length: i32,
        rect: *mut Rect,
        how: u32,
    ) -> i32;
    pub safe fn GetWindowTextLengthW(window: Pointer) -> i32;
    pub safe fn GetWindowRect(window: Pointer, rect: &mut Rect) -> i32;
    pub safe fn MonitorFromWindow(window: Pointer, how: u32) -> Pointer;
    pub fn GetMonitorInfoW(monitor: Pointer, info: *mut Monitor) -> i32;
    pub safe fn GetParent(window: Pointer) -> Pointer;
    pub safe fn MonitorFromPoint(at: Point, how: u32) -> Pointer;
    pub safe fn GetCursorPos(at: &mut Point) -> i32;
    pub safe fn WindowFromPoint(at: Point) -> Pointer;
    /// The window has the region from then on.
    pub safe fn SetWindowRgn(window: Pointer, region: Pointer, draws: i32) -> i32;
    pub safe fn GetCapture() -> Pointer;
    pub safe fn KillTimer(window: Pointer, number: usize) -> i32;
    pub safe fn GetFocus() -> Pointer;
    pub safe fn IsIconic(window: Pointer) -> i32;
    pub fn GetClassNameW(window: Pointer, name: *mut u16, most: i32) -> i32;
    pub fn SystemParametersInfoW(what: u32, word: u32, into: Pointer, how: u32) -> i32;
    pub fn FindWindowExW(
        owner: Pointer,
        after: Pointer,
        class: *const u16,
        name: *const u16,
    ) -> Pointer;
    pub fn SetTimer(window: Pointer, number: usize, every: u32, calls: *const c_void) -> usize;
    pub safe fn BeginPaint(window: Pointer, paint: &mut Paint) -> Pointer;
    pub safe fn EndPaint(window: Pointer, paint: &Paint) -> i32;
    fn IsWindowVisible(window: Pointer) -> i32;
    pub fn SetWindowTextW(window: Pointer, text: *const u16) -> i32;
    pub safe fn TrackMouseEvent(track: &mut Track) -> i32;
    pub safe fn ClientToScreen(window: Pointer, point: &mut Point) -> i32;
    pub fn OpenClipboard(window: Pointer) -> i32;
    pub fn EmptyClipboard() -> i32;
    pub fn SetClipboardData(kind: u32, own: Pointer) -> Pointer;
    pub fn CloseClipboard() -> i32;
    pub safe fn CreateIconIndirect(info: &IconInfo) -> Pointer;
    pub safe fn IsZoomed(window: Pointer) -> i32;
    pub fn MessageBoxW(parent: Pointer, text: *const u16, title: *const u16, kind: u32) -> i32;
}

/// PAINTSTRUCT
#[repr(C)]
#[derive(Default)]
pub struct Paint {
    pub device: usize,
    pub clears: i32,
    pub place: Rect,
    pub rest: [i32; 10],
}

/// TRACKMOUSEEVENT
#[repr(C)]
pub struct Track {
    pub size: u32,
    pub flags: u32,
    pub window: Pointer,
    pub time: u32,
}

/// BITMAPINFOHEADER
#[repr(C)]
#[derive(Default)]
pub struct BitmapHead {
    pub size: u32,
    pub wide: i32,
    pub high: i32,
    pub planes: u16,
    pub bits: u16,
    pub rest: [u32; 6],
}

/// ICONINFO
#[repr(C)]
pub struct IconInfo {
    pub is_icon: i32,
    pub x: u32,
    pub y: u32,
    pub mask: Pointer,
    pub color: Pointer,
}

/// That *part* of the *window* has to be drawn anew; None: all of it. *clears*: over nothing.
pub fn draws_anew(window: Pointer, part: Option<&Rect>, clears: bool) {
    let part = part.map_or(std::ptr::null(), std::ptr::from_ref);
    // SAFETY: it is null, which means all of the window, or a reference that lives through the call.
    unsafe { InvalidateRect(window, part, i32::from(clears)) };
}

/// Makes a window of that *class* (letters that end with a 0), or null. *more* and *style* are the
/// words of CreateWindowExW, *place* is left, top, width and height.
pub fn makes_window(
    class: &[u16],
    title: &str,
    [more, style]: [u32; 2],
    [x, y, wide, high]: [i32; 4],
    owner: Pointer,
) -> Pointer {
    assert_eq!(class.last(), Some(&0), "the name of a class ends with a 0");
    let (title, none) = (self::wide(title), std::ptr::null_mut());
    let (class, title) = (class.as_ptr(), title.as_ptr());
    // SAFETY: both texts end with a 0 and live through the call. The program is there as long as
    // its windows. What answers a new window finds no state yet (`state_of`) and leaves it to
    // Windows.
    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        CreateWindowExW(more, class, title, style, x, y, wide, high, owner, none, module, none)
    }
}

/// Puts a message into the *window*'s queue: one of the program's own, or one of Windows.
pub fn posts(window: Pointer, kind: u32, word: usize, long: isize) {
    assert!(!(0x400..0x8000).contains(&kind), "a class of Windows may read an address from it");
    // SAFETY: below 0x400 (WM_USER) Windows itself refuses to post a message that carries an
    // address ("PostMessageW", remarks). From 0x8000 (WM_APP) on they are the program's own, and
    // what answers them reads numbers.
    unsafe { PostMessageW(window, kind, word, long) };
}

/// Tells the *window* what the mouse did, as Windows does: *place* is y << 16 | x.
pub fn mouse_says(window: Pointer, kind: u32, word: usize, place: isize) {
    assert!((0x200..=0x20E).contains(&kind), "no message of the mouse");
    // SAFETY: the messages of the mouse carry the buttons that are held and a place, no address.
    unsafe { SendMessageW(window, kind, word, place) };
}

/// The *window* keeps the address of what `state_of` gives again.
pub fn keeps_state<T>(window: Pointer, state: *const T) {
    // SAFETY: Windows only keeps this number. Whoever reads it as an address is `state_of`.
    unsafe { SetWindowLongPtrW(window, USER_DATA, state as isize) };
}

/// The *window* keeps nothing any more: what it kept may go.
pub fn forgets_state(window: Pointer) {
    keeps_state(window, std::ptr::null::<()>());
}

/// What `keeps_state` gave the *window*; None before that and after `forgets_state`.
///
/// # Safety
/// The window keeps a `T` or nothing, and who gave it takes it back (`forgets_state`, or the end
/// of the window) before the `T` moves or goes. Nobody changes the `T` but through its own
/// cells: what answers a window is called again while it still answers.
pub unsafe fn state_of<'own, T>(window: Pointer) -> Option<&'own T> {
    // SAFETY: null or a `T` that is there and that nobody else may change: that is asked above.
    unsafe { (GetWindowLongPtrW(window, USER_DATA) as *const T).as_ref() }
}

/// All letters in the field, or in the title of the *window*.
pub fn letters_in(window: Pointer) -> Vec<u16> {
    let mut text = vec![0_u16; GetWindowTextLengthW(window).max(0) as usize + 1];
    // SAFETY: the call writes at most as many letters as the list has, the 0 at the end with them.
    let long = unsafe { GetWindowTextW(window, text.as_mut_ptr(), text.len() as i32) };
    text.truncate(long.max(0) as usize);
    text
}

/// The name of the *window*'s class.
pub fn class_of(window: Pointer) -> String {
    let mut name = [0_u16; 64];
    // SAFETY: the call writes at most the 64 letters that there is room for.
    let long = unsafe { GetClassNameW(window, name.as_mut_ptr(), 64) };
    String::from_utf16_lossy(&name[..long.max(0) as usize])
}

/// The field writes with that *font*.
pub fn gives_font(field: Pointer, font: Pointer) {
    // SAFETY: the message carries the font's handle and no address.
    unsafe { SendMessageW(field, SET_FONT, font as usize, 1) };
}

/// What stands grey in the *field* as long as nothing is written there.
pub fn hints(field: Pointer, text: &str) {
    let text = wide(text);
    // SAFETY: the letters end with a 0 and live through the call, which copies them.
    unsafe { SendMessageW(field, SET_HINT, 1, text.as_ptr() as isize) };
}

/// Marks the letters of the *field* from the first to before the last; 0 and -1: all of them.
pub fn marks_letters(field: Pointer, from: usize, to: isize) {
    // SAFETY: EM_SETSEL carries two numbers and no address.
    unsafe { SendMessageW(field, 0xB1, from, to) };
}

/// A setting of the *window*'s frame (DWMWINDOWATTRIBUTE) that is one number.
pub fn sets_frame(window: Pointer, what: u32, to: i32) {
    // SAFETY: the call reads the 4 bytes of the number, which lives through it.
    unsafe { DwmSetWindowAttribute(window, what, (&raw const to).cast(), 4) };
}

/// What the task bar leaves free of the main screen.
pub fn free_place() -> Rect {
    let mut free = Rect::default();
    // SAFETY: SPI_GETWORKAREA writes one RECT, and there is one.
    unsafe { SystemParametersInfoW(0x30, 0, (&raw mut free).cast(), 0) };
    free
}

/// The screen on which the *window* is for the most part.
pub fn screen_of(window: Pointer) -> Monitor {
    screen(MonitorFromWindow(window, 2)) // MONITOR_DEFAULTTONEAREST
}

/// The screen nearest to that place.
pub fn screen_at(place: Point) -> Monitor {
    screen(MonitorFromPoint(place, 2))
}

fn screen(monitor: Pointer) -> Monitor {
    let mut own = Monitor { size: size_of::<Monitor>() as u32, ..Monitor::default() };
    // SAFETY: the call writes one MONITORINFO, whose size stands in it as it is asked for.
    unsafe { GetMonitorInfoW(monitor, &mut own) };
    own
}

/// Whether the *window* is one that is shown (it can lie behind others).
pub fn is_seen(window: Pointer) -> bool {
    // SAFETY: Windows looks the window up in its table; one that is gone is not seen.
    unsafe { IsWindowVisible(window) != 0 }
}

/// Writes *text* in the title of the *window*, or in the field.
pub fn labels(window: Pointer, text: &str) {
    let text = wide(text);
    // SAFETY: the letters end with a 0 (`wide`) and live through the call, which copies them.
    unsafe { SetWindowTextW(window, text.as_ptr()) };
}

/// The *window* gets the message TIMER with that *number* so many thousandths of a second from now,
/// and again and again until KillTimer.
pub fn rings(window: Pointer, number: usize, every: u32) {
    // SAFETY: null for what it calls means that it calls nothing and sends the message.
    unsafe { SetTimer(window, number, every, std::ptr::null()) };
}

/// Fills that place of the drawing with the *brush*.
pub fn fills(device: Pointer, place: &Rect, brush: Pointer) {
    // SAFETY: the place is a reference, and the call only reads it.
    unsafe { FillRect(device, place, brush) };
}

/// Draws the *window* as `draws` says, in one go and without flicker.
pub fn paints(window: Pointer, draws: impl FnOnce(Pointer, Rect)) {
    let (mut paint, mut inside) = (Paint::default(), Rect::default());
    {
        let device = BeginPaint(window, &mut paint);
        GetClientRect(window, &mut inside);
        let own = CreateCompatibleDC(device);
        let bitmap = CreateCompatibleBitmap(device, inside.right.max(1), inside.bottom.max(1));
        let before = SelectObject(own, bitmap);
        draws(own, inside);
        BitBlt(device, 0, 0, inside.right, inside.bottom, own, 0, 0, 0x00CC_0020); // SRCCOPY
        SelectObject(own, before);
        DeleteObject(bitmap);
        DeleteDC(own);
        EndPaint(window, &paint);
    }
}

/// MONITORINFO
#[repr(C)]
#[derive(Default)]
pub struct Monitor {
    pub size: u32,
    pub whole: Rect,
    pub free: Rect,
    pub flags: u32,
}

pub const CHILD: u32 = 0x4000_0000 | 0x1000_0000 | 0x0400_0000; // WS_CHILD, VISIBLE, CLIPSIBLINGS
pub const POPUP: u32 = 0x8000_0000 | 0x1000_0000 | 0x0200_0000; // WS_POPUP, VISIBLE, CLIPCHILDREN
pub const STYLE: i32 = -16; // GWL_STYLE
pub const FRAME_CHANGED: u32 = 0x20 | 0x4; // SWP_FRAMECHANGED, NOZORDER
pub const COMMAND: u32 = 0x111;
pub const EDIT_COLORS: u32 = 0x133; // WM_CTLCOLOREDIT
pub const SET_FONT: u32 = 0x30;
pub const TEXT_CHANGED: usize = 0x300; // EN_CHANGE
pub const SET_HINT: u32 = 0x1501; // EM_SETCUEBANNER
pub const EDIT: u32 = 0x80 | 0x0001_0000; // ES_AUTOHSCROLL, WS_TABSTOP
pub const ONE_LINE: u32 = 0x20 | 0x800 | 0x8000; // DT_SINGLELINE, NOPREFIX, END_ELLIPSIS
pub const MIDDLE: u32 = 0x4; // DT_VCENTER
pub const CENTERED: u32 = 0x1; // DT_CENTER
pub const DEVICE_BRUSH: i32 = 18; // DC_BRUSH
pub const NO_PEN: i32 = 8;
pub const COVERS_BY_ALPHA: u32 = 0x01FF_0000; // AC_SRC_OVER, 255, AC_SRC_ALPHA
pub const ROUND_CORNERS: u32 = 33; // DWMWA_WINDOW_CORNER_PREFERENCE
pub const DARK_TITLE: u32 = 20; // DWMWA_USE_IMMERSIVE_DARK_MODE
pub const CURRENT_USER: isize = 0x8000_0001_u32 as i32 as isize;
pub const LOCAL_MACHINE: isize = 0x8000_0002_u32 as i32 as isize;
const TEXT_ONLY: u32 = 0x2; // RRF_RT_REG_SZ
const NUMBER_ONLY: u32 = 0x10; // RRF_RT_REG_DWORD
const MAY_READ: u32 = 0x2_0019; // KEY_READ

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegGetValueW(
        hive: Pointer,
        key: *const u16,
        value: *const u16,
        how: u32,
        kind: *mut u32,
        into: *mut c_void,
        size: *mut u32,
    ) -> i32;
    fn RegOpenKeyExW(
        hive: Pointer,
        key: *const u16,
        none: u32,
        how: u32,
        found: *mut Pointer,
    ) -> i32;
    fn RegEnumKeyExW(
        key: Pointer,
        number: u32,
        name: *mut u16,
        length: *mut u32,
        none: *mut u32,
        class: *mut u16,
        class_length: *mut u32,
        written: *mut u64,
    ) -> i32;
    fn RegCloseKey(key: Pointer) -> i32;
}

/// A text of the registry; None: it is not there.
pub fn registry_text(hive: Pointer, key: &str, value: &str) -> Option<String> {
    let (key, value, mut text) = (wide(key), wide(value), [0_u16; 1024]);
    let mut size = size_of_val(&text) as u32;
    // SAFETY: the texts end with a 0, and the call writes at most `size` bytes, which is what the
    // list has.
    let failed = unsafe {
        let into = text.as_mut_ptr().cast();
        let (key, value) = (key.as_ptr(), value.as_ptr());
        RegGetValueW(hive, key, value, TEXT_ONLY, std::ptr::null_mut(), into, &mut size)
    };
    let long = (size as usize / 2).saturating_sub(1); // without the 0 at its end
    (failed == 0 && long > 0).then(|| String::from_utf16_lossy(&text[..long]))
}

/// Whether "Make text bigger" of Windows is in use.
pub fn has_larger_text() -> bool {
    let (key, value) = (wide(r"Software\Microsoft\Accessibility"), wide("TextScaleFactor"));
    let (mut percent, mut size) = (0_u32, 4);
    // SAFETY: the texts end with a 0, and the call writes at most `size` bytes, which is that of
    // the number.
    let failed = unsafe {
        let (into, none) = ((&raw mut percent).cast(), std::ptr::null_mut());
        let (hive, key, value) = (CURRENT_USER as Pointer, key.as_ptr(), value.as_ptr());
        RegGetValueW(hive, key, value, NUMBER_ONLY, none, into, &mut size)
    };
    failed == 0 && percent > 100
}

/// The names of the keys in *key*.
pub fn registry_names(hive: Pointer, key: &str) -> Vec<String> {
    let (key, mut own, mut found) = (wide(key), std::ptr::null_mut(), Vec::new());
    // SAFETY: the key ends with a 0; it is open until RegCloseKey. The call writes at most `length`
    // letters and then says how many, the 0 not with them; null: what is not asked for.
    unsafe {
        if RegOpenKeyExW(hive, key.as_ptr(), 0, MAY_READ, &mut own) != 0 {
            return found;
        }
        loop {
            let (mut name, mut length) = ([0_u16; 256], 256);
            let into = name.as_mut_ptr();
            let number = found.len() as u32;
            let (none, class) = (std::ptr::null_mut(), std::ptr::null_mut());
            let (long, written) = (std::ptr::null_mut(), std::ptr::null_mut());
            if RegEnumKeyExW(own, number, into, &mut length, none, class, long, written) != 0 {
                break;
            }
            found.push(String::from_utf16_lossy(&name[..length as usize]));
        }
        RegCloseKey(own);
    }
    found
}

#[link(name = "dwmapi")]
unsafe extern "system" {
    pub fn DwmSetWindowAttribute(
        window: Pointer,
        which: u32,
        value: *const c_void,
        size: u32,
    ) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn GetLocaleInfoEx(name: *const u16, kind: u32, found: *mut u16, room: i32) -> i32;
    pub fn GetModuleHandleW(name: *const u16) -> Pointer;
    pub fn GetProcAddress(module: Pointer, name: *const c_char) -> Pointer;
    pub fn GlobalAlloc(how: u32, size: usize) -> Pointer;
    pub fn GlobalFree(own: Pointer) -> Pointer;
    pub fn GlobalLock(own: Pointer) -> Pointer;
    pub fn GlobalUnlock(own: Pointer) -> i32;
    pub safe fn AttachConsole(process: u32) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    pub safe fn CreateRectRgn(left: i32, top: i32, right: i32, bottom: i32) -> Pointer;
    pub fn ChoosePixelFormat(device: Pointer, pixels: *const Pixels) -> i32;
    pub fn SetPixelFormat(device: Pointer, format: i32, pixels: *const Pixels) -> i32;
    pub fn SwapBuffers(device: Pointer) -> i32;
    pub fn CreateBitmap(
        wide: i32,
        high: i32,
        planes: u32,
        bits: u32,
        pixels: *const c_void,
    ) -> Pointer;
    pub safe fn GetStockObject(which: i32) -> Pointer;
    pub safe fn SetDCBrushColor(device: Pointer, color: u32) -> u32;
    pub safe fn CreateCompatibleDC(device: Pointer) -> Pointer;
    pub safe fn DeleteDC(device: Pointer) -> i32;
    pub safe fn CreateCompatibleBitmap(device: Pointer, wide: i32, high: i32) -> Pointer;
    pub safe fn BitBlt(
        to: Pointer,
        x: i32,
        y: i32,
        wide: i32,
        high: i32,
        from: Pointer,
        from_x: i32,
        from_y: i32,
        how: u32,
    ) -> i32;
    pub safe fn Ellipse(device: Pointer, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    pub fn GetTextExtentPoint32W(
        device: Pointer,
        text: *const u16,
        many: i32,
        size: *mut Point,
    ) -> i32;
    pub fn CreateDIBSection(
        device: Pointer,
        head: *const BitmapHead,
        how: u32,
        pixels: *mut Pointer,
        none: Pointer,
        at: u32,
    ) -> Pointer;
    pub safe fn IntersectClipRect(device: Pointer, l: i32, t: i32, r: i32, b: i32) -> i32;
    pub safe fn SetStretchBltMode(device: Pointer, how: i32) -> i32;
    pub safe fn StretchBlt(
        to: Pointer,
        x: i32,
        y: i32,
        wide: i32,
        high: i32,
        from: Pointer,
        from_x: i32,
        from_y: i32,
        from_wide: i32,
        from_high: i32,
        how: u32,
    ) -> i32;
    pub safe fn SaveDC(device: Pointer) -> i32;
    pub safe fn RestoreDC(device: Pointer, which: i32) -> i32;
    pub safe fn CreateSolidBrush(color: u32) -> Pointer;
    pub safe fn SetTextColor(device: Pointer, color: u32) -> u32;
    pub safe fn SetBkColor(device: Pointer, color: u32) -> u32;
    pub safe fn SetBkMode(device: Pointer, how: i32) -> i32;
    pub safe fn GdiFlush() -> i32;
    pub safe fn SelectObject(device: Pointer, own: Pointer) -> Pointer;
    pub safe fn DeleteObject(own: Pointer) -> i32;
    pub fn CreateFontW(
        high: i32,
        wide: i32,
        turn: i32,
        lean: i32,
        weight: i32,
        italic: u32,
        underlined: u32,
        struck: u32,
        letters: u32,
        precision: u32,
        clips: u32,
        quality: u32,
        family: u32,
        name: *const u16,
    ) -> Pointer;
}

#[link(name = "shell32")]
unsafe extern "system" {
    pub fn ShellExecuteW(
        window: Pointer,
        how: *const u16,
        file: *const u16,
        words: *const u16,
        folder: *const u16,
        shown: i32,
    ) -> Pointer;
    pub fn SHGetFolderPathW(
        window: Pointer,
        folder: i32,
        user: Pointer,
        how: u32,
        path: *mut u16,
    ) -> i32;
}

#[link(name = "msimg32")]
unsafe extern "system" {
    /// How they are mixed is a structure of four bytes, which come in one number.
    pub safe fn AlphaBlend(
        to: Pointer,
        x: i32,
        y: i32,
        wide: i32,
        high: i32,
        from: Pointer,
        from_x: i32,
        from_y: i32,
        from_wide: i32,
        from_high: i32,
        how: u32,
    ) -> i32;
}

#[link(name = "opengl32")]
unsafe extern "system" {
    pub fn wglCreateContext(device: Pointer) -> Pointer;
    pub fn wglDeleteContext(context: Pointer) -> i32;
    pub fn wglMakeCurrent(device: Pointer, context: Pointer) -> i32;
    pub fn wglGetProcAddress(name: *const c_char) -> Pointer;
}

/// *text* as Windows wants it.
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}
