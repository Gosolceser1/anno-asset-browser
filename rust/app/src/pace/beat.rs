//! Keeps Windows awake while something moves, so that every picture gets its turn in time.
//!
//! Windows puts the pictures of all windows together itself, once for a refresh of the screen.
//! Where nothing new came for a refresh it dozes, and wakes up for the next picture now at once
//! and now a refresh later. A model that turns, drawn for every second refresh, is then seen for
//! one refresh, for three, for two: it seems to tear. So a window of a single pixel gets a new
//! picture for every refresh, from a thread of its own, and Windows stays in step. Measured on
//! 2026-12-25: docs/shared/fixes/performance.md.
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::{Condvar, LazyLock, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use crate::system::{CreateWindowExW, Pointer, wide};

const AWAKE: Duration = Duration::from_millis(500); // from the last picture of a movement on
const REST: Duration = Duration::from_secs(5); // after a failure: the driver may be back then
const STYLE: u32 = 0x4000_0000 | 0x1000_0000 | 0x0800_0000; // WS_CHILD, WS_VISIBLE, WS_DISABLED

const HARDWARE: u32 = 1;
const SDK: u32 = 7;
const LEAVE_THE_KEYS: u32 = 7; // DXGI_MWA_...: no full screen by Alt+Enter, no printing
const BUFFERS: u32 = 4; // some pictures ahead: the thread may come late

type Guid = (u32, u16, u16, [u8; 8]);
const DEVICE: Guid =
    (0x54ec_77fa, 0x1377, 0x44e6, [0x8c, 0x32, 0x88, 0xfd, 0x5f, 0x44, 0xc8, 0x4c]);
const FACTORY: Guid =
    (0x50c8_3a1c, 0xe072, 0x4c48, [0x87, 0xb0, 0x36, 0x30, 0xfa, 0x36, 0xa6, 0xd0]);
// Places in the tables of methods (d3d11.h, dxgi1_2.h).
const QUERY_INTERFACE: usize = 0;
const RELEASE: usize = 2;
const PARENT: usize = 6;
const ADAPTER: usize = 7;
const PRESENT: usize = 8; // of a chain
const ASSOCIATE: usize = 8; // of a factory
const CREATE_CHAIN: usize = 15;

/// DXGI_SWAP_CHAIN_DESC1.
#[repr(C)]
struct Wanted {
    size: [u32; 2],
    format: u32,
    stereo: u32,
    samples: [u32; 2],
    usage: u32,
    buffers: u32,
    scaling: u32,
    effect: u32,
    alpha: u32,
    flags: u32,
}

const WANTED: Wanted = Wanted {
    size: [1, 1],
    format: 28, // DXGI_FORMAT_R8G8B8A8_UNORM
    stereo: 0,
    samples: [1, 0],
    usage: 0x20, // DXGI_USAGE_RENDER_TARGET_OUTPUT
    buffers: BUFFERS,
    scaling: 0,
    effect: 4, // DXGI_SWAP_EFFECT_FLIP_DISCARD
    alpha: 3,  // DXGI_ALPHA_MODE_IGNORE
    flags: 0,
};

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
    ) -> i32;
}

/// An object of Windows, given back when it goes.
struct Object(Pointer);

impl Object {
    /// Its method with that number. *F*: its shape, with the object first.
    unsafe fn method<F: Copy>(&self, number: usize) -> F {
        const { assert!(size_of::<F>() == size_of::<Pointer>()) };
        unsafe {
            let table = *self.0.cast::<*const Pointer>();
            std::mem::transmute_copy(&*table.add(number))
        }
    }

    /// The same one, or what it comes from, as another kind.
    fn known_as(&self, kind: &Guid, number: usize) -> Result<Self, String> {
        type Asks = unsafe extern "system" fn(Pointer, *const Guid, *mut Pointer) -> i32;
        let mut found = null_mut();
        let own = unsafe { self.method::<Asks>(number)(self.0, kind, &mut found) };
        checked(own, "an object of Direct3D").map(|()| Self(found))
    }
}

impl Drop for Object {
    fn drop(&mut self) {
        type Releases = unsafe extern "system" fn(Pointer) -> u32;
        unsafe { self.method::<Releases>(RELEASE)(self.0) };
    }
}

fn checked(result: i32, what: &str) -> Result<(), String> {
    if result < 0 { Err(format!("{what} failed: {result:08x}")) } else { Ok(()) }
}

/// Direct3D 11 for the thread: 0.1 to 0.2 seconds, once.
fn device() -> Result<Object, String> {
    let (none, mut made) = (null_mut(), null_mut());
    let own = unsafe {
        D3D11CreateDevice(
            none,
            HARDWARE,
            none,
            0,
            null(),
            0,
            SDK,
            &mut made,
            null_mut(),
            null_mut(),
        )
    };
    checked(own, "D3D11CreateDevice").map(|()| Object(made))
}

fn chain(device: &Object, window: Pointer) -> Result<Object, String> {
    type Gives = unsafe extern "system" fn(Pointer, *mut Pointer) -> i32;
    type Makes = unsafe extern "system" fn(
        Pointer,
        Pointer,
        Pointer,
        *const Wanted,
        *const c_void,
        Pointer,
        *mut Pointer,
    ) -> i32;
    type Joins = unsafe extern "system" fn(Pointer, Pointer, u32) -> i32;
    let known = device.known_as(&DEVICE, QUERY_INTERFACE)?;
    let mut adapter = null_mut();
    checked(unsafe { known.method::<Gives>(ADAPTER)(known.0, &mut adapter) }, "GetAdapter")?;
    let factory = Object(adapter).known_as(&FACTORY, PARENT)?;
    let mut made = null_mut();
    unsafe {
        let makes = factory.method::<Makes>(CREATE_CHAIN);
        let own = makes(factory.0, device.0, window, &WANTED, null(), null_mut(), &mut made);
        checked(own, "CreateSwapChainForHwnd")?;
        factory.method::<Joins>(ASSOCIATE)(factory.0, window, LEAVE_THE_KEYS);
    }
    Ok(Object(made))
}

/// Which window wants pictures, until when, and which one gets them now.
struct News {
    wanted: isize,
    until: Instant,
    beats: Option<isize>,
}

struct Shared {
    news: Mutex<News>,
    told: Condvar,
}

/// One thread serves all windows, the last one that moved.
static SHARED: LazyLock<Shared> = LazyLock::new(|| {
    let news = News { wanted: 0, until: Instant::now(), beats: None };
    if let Err(why) = thread::Builder::new().name("screen beat".into()).spawn(runs) {
        crate::journal::notes(&format!("no beat for the screen: {why}"));
    }
    Shared { news: Mutex::new(news), told: Condvar::new() }
});

impl Shared {
    fn news(&self) -> MutexGuard<'_, News> {
        self.news.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn runs() {
    let mut ready = None;
    loop {
        let mut news = SHARED.news();
        while Instant::now() >= news.until {
            news.beats = None;
            news = SHARED.told.wait(news).unwrap_or_else(PoisonError::into_inner);
        }
        let window = news.wanted;
        drop(news);
        let made = match ready.take() {
            Some(own) => Ok(own),
            None => device(),
        };
        let beaten = made.and_then(|own| beats(&own, window).map(|()| own));
        match beaten {
            Ok(own) => ready = Some(own),
            Err(why) => {
                // No Direct3D, or its driver was stopped.
                crate::journal::notes(&format!("no beat for the screen: {why}"));
                SHARED.news().beats = None;
                thread::sleep(REST);
            }
        }
    }
}

/// A picture for every refresh, as long as the same *window* wants it.
fn beats(device: &Object, window: isize) -> Result<(), String> {
    type Shows = unsafe extern "system" fn(Pointer, u32, u32) -> i32;
    let chain = chain(device, window as Pointer)?;
    let shows = unsafe { chain.method::<Shows>(PRESENT) };
    loop {
        let news = SHARED.news();
        if news.wanted != window || Instant::now() >= news.until {
            return Ok(());
        }
        drop(news);
        checked(unsafe { shows(chain.0, 1, 0) }, "Present")?; // waits when some are ahead
        SHARED.news().beats = Some(window);
    }
}

/// A window of one pixel in the corner of *parent*; it goes with that. It has to be made by
/// the thread that serves the parent.
pub fn pixel(parent: Pointer) -> Pointer {
    let (class, none) = (wide("STATIC"), null_mut());
    unsafe {
        CreateWindowExW(0, class.as_ptr(), null(), STYLE, 0, 0, 1, 1, parent, none, none, none)
    }
}

/// The pixel of one window.
pub struct Beat(pub isize);

impl Beat {
    /// Something moves in the window: keep Windows awake for a while. False as long as it is not
    /// yet, or where that cannot be done.
    pub fn goes(&self) -> bool {
        if self.0 == 0 {
            return false;
        }
        let mut news = SHARED.news();
        (news.wanted, news.until) = (self.0, Instant::now() + AWAKE);
        SHARED.told.notify_one();
        news.beats == Some(self.0)
    }
}
