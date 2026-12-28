//! The refreshes of the screen that a window stands on, and when a picture has to be there.
//!
//! Windows puts all windows together itself, at the refreshes of the fastest screen, and takes
//! the picture that a window has at that moment. On that screen every picture has to come between
//! the same two refreshes. A slower screen shows, at each refresh of its own, what Windows had put
//! together last: there a picture has to come right after the refresh that shows the one before.
//! All that holds only while Windows is awake (beat.rs). Measured on 2026-12-25 on Windows 11 with
//! 159.975 and 59.997 Hz: docs/shared/fixes/performance.md.
use std::collections::HashMap;
use std::ptr::{null, null_mut};

use crate::system::{DeleteDC, GetMonitorInfoW, MonitorFromWindow, Pointer};

const TAKEN: f64 = 0.0012; // seconds after a refresh the last picture has been taken surely
const COPIED: f64 = 0.001; // seconds the card needs at most to copy a picture into the window
const PUT_TOGETHER: f64 = 0.0025; // seconds Windows needs for the picture of the whole screen
const IN_GOOD_TIME: [f64; 2] = [0.0024, 0.004]; // before it is too late: Windows' own screen, others
const SAME_RATE: f64 = 0.01; // screens that differ by less than this share go alike
const RATES_HOLD: f64 = 1.0; // seconds: then Windows is asked for the screens' rates again
const RECENT: f64 = 5.0; // seconds: a refresh this long ago still tells when the next is
const DRIFT: f64 = 1e-4; // seconds a second: how much less exactly it does by then
const ACTIVE_PATHS: u32 = 2;
const SOURCE_NAME: u32 = 1;
const NEAREST: u32 = 2;

/// DISPLAYCONFIG_PATH_INFO: all of it are whole numbers.
type Path = [u32; 18];
/// DISPLAYCONFIG_MODE_INFO of a target: its signal.
#[repr(C, align(8))]
#[derive(Clone, Copy, Default)]
struct Mode([u32; 16]);

/// D3DKMT_OPENADAPTERFROMHDC.
#[repr(C)]
struct Opened {
    device: Pointer,
    adapter: u32,
    luid: [u32; 2],
    source: u32,
}

/// D3DKMT_GETSCANLINE.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct Line {
    pub(super) adapter: u32,
    pub(super) source: u32,
    pub(super) blank: u8,
    pub(super) line: u32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetDisplayConfigBufferSizes(what: u32, paths: *mut u32, modes: *mut u32) -> i32;
    fn QueryDisplayConfig(
        what: u32,
        paths: *mut u32,
        path: *mut Path,
        modes: *mut u32,
        mode: *mut Mode,
        topology: *mut u32,
    ) -> i32;
    fn DisplayConfigGetDeviceInfo(asked: *mut u32) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateDCW(
        driver: *const u16,
        device: *const u16,
        port: *const u16,
        mode: *const u16,
    ) -> Pointer;
    fn D3DKMTOpenAdapterFromHdc(own: *mut Opened) -> i32;
    fn D3DKMTGetScanLine(own: *mut Line) -> i32;
}

/// A screen that shows a new picture every *step* seconds, once at the moment *at*. The picture
/// for a refresh may come from *opens* to *closes* seconds after it, and should come at *wants*;
/// below 0 is before it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Refresh {
    pub step: f64,
    pub at: f64,
    pub opens: f64,
    pub wants: f64,
    pub closes: f64,
}

impl Refresh {
    /// Of a screen with *rate* refreshes a second, one of them *at* that moment, where the
    /// fastest screen has *fastest*.
    pub(super) fn of(rate: f64, fastest: f64, at: f64) -> Self {
        let (step, whole) = (1.0 / rate, 1.0 / fastest);
        if step < whole * (1.0 + SAME_RATE) {
            let (opens, wants) = (TAKEN - step, -COPIED - IN_GOOD_TIME[0]);
            return Self { step, at, opens, wants, closes: -COPIED };
        }
        let closes = TAKEN.max(step - whole - PUT_TOGETHER);
        Self { step, at, opens: TAKEN, wants: TAKEN.max(closes - IN_GOOD_TIME[1]), closes }
    }

    /// The first refresh that is not before *moment*.
    pub fn after(&self, moment: f64) -> f64 {
        self.at - ((self.at - moment) / self.step).floor() * self.step
    }
}

/// What Windows calls a screen: \\.\DISPLAY1.
type Name = [u16; 32];

/// Refreshes a second, lines it shows, lines it counts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Rate {
    pub often: f64,
    pub high: u32,
    pub lines: u32,
}

/// A refresh that is known, and by how much it may be wrong.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Known {
    pub at: f64,
    pub doubt: f64,
}

/// The last refresh, from the *line* that the screen drew between *started* and *ended*. When
/// Windows took long to answer, an earlier answer tells it better.
pub(super) fn last(
    known: Option<Known>,
    line: &Line,
    rate: &Rate,
    started: f64,
    ended: f64,
) -> Option<Known> {
    let known = known.filter(|own| ended - own.at <= RECENT);
    let doubt = (ended - started) / 2.0;
    let is_better = known.is_none_or(|own| doubt < own.doubt + DRIFT * (ended - own.at));
    // Between two pictures the lines are not counted on.
    if line.blank != 0 || !is_better {
        return known;
    }
    let since = f64::from(line.line) - f64::from(rate.high);
    let at = started + doubt - since / rate.often / f64::from(rate.lines);
    Some(Known { at, doubt })
}

/// The screens as Windows tells them.
#[derive(Default)]
pub struct Screens {
    asked: Option<i64>,
    rates: HashMap<Name, Rate>,
    /// What asks a screen for its line, and its last refresh.
    lines: HashMap<Name, (Line, Option<Known>)>,
}

impl Screens {
    /// The Refresh of the screen that *window* stands on; None: Windows does not say.
    pub fn of(&mut self, window: Pointer, clock: impl Fn() -> f64) -> Option<Refresh> {
        let name = screen_of(window)?;
        let when = (clock() / RATES_HOLD) as i64;
        if self.asked != Some(when) {
            (self.asked, self.rates) = (Some(when), rates().unwrap_or_default());
        }
        let rate = *self.rates.get(&name)?;
        let fastest = self.rates.values().map(|own| own.often).fold(0.0, f64::max);
        let at = self.last_refresh(&name, &rate, clock)?;
        Some(Refresh::of(rate.often, fastest, at))
    }

    fn last_refresh(&mut self, name: &Name, rate: &Rate, clock: impl Fn() -> f64) -> Option<f64> {
        let (mut line, known) = match self.lines.get(name) {
            Some(own) => *own,
            None => (opened(name)?, None),
        };
        let started = clock();
        let failed = unsafe { D3DKMTGetScanLine(&mut line) } != 0;
        let ended = clock();
        if failed {
            self.lines.remove(name); // another screen now: opened again next time
            return None;
        }
        let known = last(known, &line, rate, started, ended);
        self.lines.insert(*name, (line, known));
        known.map(|own| own.at)
    }
}

fn name_of(own: &[u32]) -> Name {
    std::array::from_fn(|at| (own[at / 2] >> (16 * (at % 2))) as u16)
}

/// The screen that most of *window* is on.
fn screen_of(window: Pointer) -> Option<Name> {
    let mut info = [0_u32; 26]; // MONITORINFOEXW
    info[0] = size_of_val(&info) as u32;
    let is_known = unsafe {
        GetMonitorInfoW(MonitorFromWindow(window, NEAREST), info.as_mut_ptr().cast()) != 0
    };
    is_known.then(|| name_of(&info[10..]))
}

fn rates() -> Option<HashMap<Name, Rate>> {
    let (mut paths, mut modes) = (0, 0);
    if unsafe { GetDisplayConfigBufferSizes(ACTIVE_PATHS, &mut paths, &mut modes) } != 0 {
        return None;
    }
    let (mut path, mut mode) =
        (vec![[0_u32; 18]; paths as usize], vec![Mode::default(); modes as usize]);
    let (to, into) = (path.as_mut_ptr(), mode.as_mut_ptr());
    let failed =
        unsafe { QueryDisplayConfig(ACTIVE_PATHS, &mut paths, to, &mut modes, into, null_mut()) };
    if failed != 0 {
        return None;
    }
    let mut found = HashMap::new();
    for own in &path[..path.len().min(paths as usize)] {
        let mut name = [0_u32; 21]; // DISPLAYCONFIG_SOURCE_DEVICE_NAME
        name[..5].copy_from_slice(&[
            SOURCE_NAME,
            size_of::<[u32; 21]>() as u32,
            own[0],
            own[1],
            own[2],
        ]);
        if unsafe { DisplayConfigGetDeviceInfo(name.as_mut_ptr()) } != 0 || own[13] == 0 {
            continue;
        }
        // No signal of its own: such a screen is left out.
        let Some(Mode(signal)) = mode[..mode.len().min(modes as usize)].get(own[8] as usize) else {
            continue;
        };
        let often = f64::from(own[12]) / f64::from(own[13]);
        if often > 1.0 && signal[13] != 0 {
            found.insert(name_of(&name[5..]), Rate { often, high: signal[11], lines: signal[13] });
        }
    }
    Some(found)
}

fn opened(name: &Name) -> Option<Line> {
    unsafe {
        let device = CreateDCW(name.as_ptr(), null(), null(), null());
        if device.is_null() {
            return None;
        }
        let mut own = Opened { device, adapter: 0, luid: [0; 2], source: 0 };
        let failed = D3DKMTOpenAdapterFromHdc(&mut own) != 0;
        DeleteDC(device);
        (!failed).then_some(Line { adapter: own.adapter, source: own.source, blank: 0, line: 0 })
    }
}
