//! The few calls of Windows that this program needs (dxgi1_2.h, d3d11.h), written out by hand:
//! no crate from the internet for them.

use std::ffi::c_void;
use std::ptr::{null, null_mut};

pub type Pointer = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub fn holds(&self, point: Point) -> bool {
        (self.left..self.right).contains(&point.x) && (self.top..self.bottom).contains(&point.y)
    }

    /// The pixels that both have.
    pub fn shared(&self, other: &Rect) -> i64 {
        let wide = self.right.min(other.right) - self.left.max(other.left);
        let high = self.bottom.min(other.bottom) - self.top.max(other.top);
        i64::from(wide.max(0)) * i64::from(high.max(0))
    }

    pub fn moved(&self, x: i32, y: i32) -> Rect {
        Rect {
            left: self.left + x,
            top: self.top + y,
            right: self.right + x,
            bottom: self.bottom + y,
        }
    }
}

/// A place on the desktop, handed over by value.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

const FACTORY: Guid =
    Guid(0x770aae78, 0xf26f, 0x4dba, [0xa8, 0x29, 0x25, 0x3c, 0x83, 0xd1, 0xb3, 0x87]);
const OUTPUT_1: Guid =
    Guid(0x00cddea8, 0x939b, 0x4b83, [0xa3, 0x40, 0xa6, 0x85, 0x22, 0x66, 0x66, 0xcc]);

// Places in the tables of methods.
const QUERY_INTERFACE: usize = 0;
const RELEASE: usize = 2;
const ADAPTERS: usize = 12;
const OUTPUTS: usize = 7;
const OUTPUT_DESCRIPTION: usize = 7;
const DUPLICATE: usize = 22;
const NEXT_FRAME: usize = 8;
const DIRTY: usize = 9;
const MOVED: usize = 10;
const DONE: usize = 14;

const SDK: u32 = 7;
const ALL_SCALES: isize = -4; // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2
const URGENT: i32 = 15; // THREAD_PRIORITY_TIME_CRITICAL
const ROOT: u32 = 2; // GA_ROOT
pub const TIMEOUT: u32 = 0x887A_0027;

#[repr(C)]
struct OutputDescription {
    name: [u16; 32],
    place: Rect,
    attached: i32,
    rotation: u32,
    monitor: Pointer,
}

#[repr(C)]
#[derive(Default)]
struct Frame {
    shown: i64,
    mouse: i64,
    many: u32,
    coalesced: i32,
    masked: i32,
    pointer: [i32; 3],
    metadata: u32,
    shape: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Move {
    from: [i32; 2],
    to: Rect,
}

#[link(name = "dxgi")]
unsafe extern "system" {
    fn CreateDXGIFactory1(kind: *const Guid, made: *mut Pointer) -> u32;
}
#[link(name = "d3d11")]
unsafe extern "system" {
    fn D3D11CreateDevice(
        adapter: Pointer,
        kind: u32,
        software: Pointer,
        flags: u32,
        levels: *const u32,
        many: u32,
        sdk: u32,
        device: *mut Pointer,
        level: *mut u32,
        context: *mut Pointer,
    ) -> u32;
}
#[link(name = "user32")]
unsafe extern "system" {
    fn SetProcessDpiAwarenessContext(kind: isize) -> i32;
    fn GetClientRect(window: Pointer, rect: *mut Rect) -> i32;
    fn ClientToScreen(window: Pointer, point: *mut [i32; 2]) -> i32;
    fn IsWindow(window: Pointer) -> i32;
    fn WindowFromPoint(point: Point) -> Pointer;
    fn GetAncestor(window: Pointer, kind: u32) -> Pointer;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn QueryPerformanceFrequency(ticks: *mut i64) -> i32;
    fn QueryPerformanceCounter(ticks: *mut i64) -> i32;
    fn GetCurrentThread() -> Pointer;
    fn SetThreadPriority(thread: Pointer, level: i32) -> i32;
}

/// Calls the method at that place of the object's table.
macro_rules! call {
    ($object:expr, $place:expr, ($($kind:ty),*), $($given:expr),*) => {{
        // SAFETY: the place and the kinds are those of the interface in the header.
        let table = unsafe { *$object.cast::<*const Pointer>() };
        // SAFETY: as above: that place of the table is a method of these kinds.
        let method: unsafe extern "system" fn(Pointer, $($kind),*) -> u32 =
            unsafe { std::mem::transmute(*table.add($place)) };
        // SAFETY: as above; what is given lives until the call is over.
        unsafe { method($object, $($given),*) }
    }};
}

/// An object of Windows, let go of at the end.
struct Held(Pointer);

impl Drop for Held {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: an object of Windows begins with the place of its table.
            let table = unsafe { *self.0.cast::<*const Pointer>() };
            // SAFETY: Release is the third method of every such object.
            let release: unsafe extern "system" fn(Pointer) -> u32 =
                unsafe { std::mem::transmute(*table.add(RELEASE)) };
            // SAFETY: it is let go of once, here.
            unsafe { release(self.0) };
        }
    }
}

/// Gets ready: true pixels at any scale, and no waiting behind other programs.
pub fn prepare() -> f64 {
    let mut ticks = 0;
    // SAFETY: plain calls; `ticks` outlives them.
    unsafe {
        SetProcessDpiAwarenessContext(ALL_SCALES);
        SetThreadPriority(GetCurrentThread(), URGENT);
        QueryPerformanceFrequency(&mut ticks);
    }
    ticks as f64
}

/// This moment, in seconds of the performance counter.
pub fn now(ticks: f64) -> f64 {
    let mut at = 0;
    // SAFETY: the answer outlives the call.
    unsafe { QueryPerformanceCounter(&mut at) };
    at as f64 / ticks
}

/// Where the inside of the *window* is on the desktop, None once it is gone.
pub fn place_of(window: isize) -> Option<Rect> {
    let (window, mut inside, mut corner) = (window as Pointer, Rect::default(), [0; 2]);
    // SAFETY: Windows checks the handle; both answers outlive the calls.
    unsafe {
        if IsWindow(window) == 0 || GetClientRect(window, &mut inside) == 0 {
            return None;
        }
        ClientToScreen(window, &mut corner);
    }
    Some(inside.moved(corner[0], corner[1]))
}

/// Those of the *points* at which one sees that window and no other one over it.
pub fn seen_at(window: isize, points: &[Point]) -> Vec<Point> {
    // SAFETY: Windows checks all handles, and null is an answer like another.
    unsafe {
        let own = GetAncestor(window as Pointer, ROOT);
        let of = |point| GetAncestor(WindowFromPoint(point), ROOT);
        points.iter().copied().filter(|&point| of(point) == own).collect()
    }
}

/// The picture of one screen as Windows puts it together: it tells each change.
pub struct Screen {
    copy: Held,
    _device: Held,
    pub place: Rect,
    buffer: Vec<u8>,
}

impl Screen {
    /// The screen that shows most of *inside*.
    pub fn of(inside: &Rect) -> Result<Screen, String> {
        let failed = |what: &str, answer: u32| format!("{what} answered {answer:#010x}");
        let mut factory = Held(null_mut());
        // SAFETY: the answer goes to a pointer of ours, of the kind that is asked for.
        let answer = unsafe { CreateDXGIFactory1(&FACTORY, &mut factory.0) };
        if answer != 0 {
            return Err(failed("CreateDXGIFactory1", answer));
        }
        let mut best: Option<(i64, Held, Held, Rect)> = None;
        for number in 0.. {
            let mut adapter = Held(null_mut());
            if call!(factory.0, ADAPTERS, (u32, *mut Pointer), number, &mut adapter.0) != 0 {
                break;
            }
            let mut found = None;
            for number in 0.. {
                let mut output = Held(null_mut());
                if call!(adapter.0, OUTPUTS, (u32, *mut Pointer), number, &mut output.0) != 0 {
                    break;
                }
                // SAFETY: plain numbers, for which zeros are fine.
                let mut told: OutputDescription = unsafe { std::mem::zeroed() };
                call!(output.0, OUTPUT_DESCRIPTION, (*mut OutputDescription), &mut told);
                let shared = told.place.shared(inside);
                let most = best.as_ref().map_or(0, |one| one.0);
                if shared > most.max(found.as_ref().map_or(0, |one: &(i64, Held, Rect)| one.0)) {
                    found = Some((shared, output, told.place));
                }
            }
            if let Some((shared, output, place)) = found {
                best = Some((shared, adapter, output, place));
            }
        }
        let Some((_, adapter, output, place)) = best else {
            return Err("the window is on no screen".into());
        };
        let mut device = Held(null_mut());
        // SAFETY: all that may be left out is null.
        let answer = unsafe {
            D3D11CreateDevice(
                adapter.0,
                0,
                null_mut(),
                0,
                null(),
                0,
                SDK,
                &mut device.0,
                null_mut(),
                null_mut(),
            )
        };
        if answer != 0 {
            return Err(failed("D3D11CreateDevice", answer));
        }
        let mut newer = Held(null_mut());
        let answer =
            call!(output.0, QUERY_INTERFACE, (*const Guid, *mut Pointer), &OUTPUT_1, &mut newer.0);
        if answer != 0 {
            return Err(failed("IDXGIOutput1", answer));
        }
        let mut copy = Held(null_mut());
        let answer = call!(newer.0, DUPLICATE, (Pointer, *mut Pointer), device.0, &mut copy.0);
        if answer != 0 {
            return Err(failed("DuplicateOutput", answer));
        }
        Ok(Screen { copy, _device: device, place, buffer: Vec::new() })
    }

    /// The tick of the next change within that many ms, 0 when only the mouse moved, and the
    /// parts of the desktop that it touched; the answer of Windows when there is none.
    pub fn next(&mut self, wait: u32) -> Result<(i64, Vec<Rect>), u32> {
        let (mut frame, mut picture) = (Frame::default(), Held(null_mut()));
        let answer = call!(
            self.copy.0,
            NEXT_FRAME,
            (u32, *mut Frame, *mut Pointer),
            wait,
            &mut frame,
            &mut picture.0
        );
        if answer != 0 {
            return Err(answer);
        }
        let mut parts = self.rects::<Rect>(DIRTY, frame.metadata);
        parts.extend(self.rects::<Move>(MOVED, frame.metadata).iter().map(|one| one.to));
        drop(picture);
        // SAFETY: an object of Windows begins with the place of its table.
        let table = unsafe { *self.copy.0.cast::<*const Pointer>() };
        // SAFETY: ReleaseFrame takes nothing but the object.
        let done: unsafe extern "system" fn(Pointer) -> u32 =
            unsafe { std::mem::transmute(*table.add(DONE)) };
        // SAFETY: a frame was taken above, and its picture was let go of.
        unsafe { done(self.copy.0) };
        let parts = parts.iter().map(|one| one.moved(self.place.left, self.place.top)).collect();
        Ok((frame.shown, parts))
    }

    fn rects<T: Copy>(&mut self, method: usize, bytes: u32) -> Vec<T> {
        if bytes == 0 {
            return Vec::new();
        }
        self.buffer.resize(self.buffer.len().max(bytes as usize), 0);
        let mut used = 0u32;
        let answer = call!(
            self.copy.0,
            method,
            (u32, *mut u8, *mut u32),
            self.buffer.len() as u32,
            self.buffer.as_mut_ptr(),
            &mut used
        );
        if answer != 0 {
            return Vec::new();
        }
        let size = std::mem::size_of::<T>();
        (0..(used as usize).min(self.buffer.len()) / size)
            // SAFETY: inside the buffer, plain numbers, read without asking for their alignment.
            .map(|at| unsafe { self.buffer.as_ptr().add(at * size).cast::<T>().read_unaligned() })
            .collect()
    }
}
