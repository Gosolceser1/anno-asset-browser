//! What an open view asks of an effect of the Show menu (rust/effects), and the calls that
//! answer it as long as Python stands between the two libraries.
use std::ffi::c_void;

use crate::turning::{Point, Quaternion, Turn};

/// Where a piece is: its way, how faded, the angle, the axis and the pivot of its turn.
pub type Row = [f64; 11];
/// Where a chunk is: its way and its quaternion.
pub type Chunk = [f64; 7];

pub fn parts(row: &Row) -> (Point, Turn) {
    let point = |first: usize| [row[first], row[first + 1], row[first + 2]];
    (point(0), Turn { axis: point(5), angle: row[4], pivot: point(8) })
}

/// The effect itself.
pub trait Show {
    /// The rows of all pieces after so many real *seconds*.
    fn shown(&self, seconds: f64, found: &mut [Row]) -> Option<()>;
    /// The same of those who have their *feet* there; no axis: they are not moved.
    fn pushes(&self, seconds: f64, feet: &[Point], found: &mut [Row]) -> Option<()>;
    /// The wind at these *places* (x, z), and how fast the show runs then.
    fn blows(&self, seconds: f64, places: &[[f64; 2]], found: &mut [[f64; 2]]) -> Option<f64>;
    /// The second of the show that is played then, and the share of the way back that is over;
    /// in *homes* how far each of the *pieces* is home.
    fn moment(&self, seconds: f64, pieces: &[u32], homes: &mut [f64]) -> Option<(f64, f64)>;
}

/// How a piece leaves its effect for the film of the bodies (rust/effects film.rs, Leaves).
#[repr(C)]
pub struct Leaves {
    pub at: f64,
    pub blends: f64,
    pub frames: f64,
    pub size: f64,
    pub zero: Point,
    pub offset: Point,
    pub axis: Point,
    pub pivot: Point,
    pub angle: f64,
    pub turns: f64,
}

/// What breaks in it, and the film of what hits each other.
pub trait Breaks {
    /// All chunks at the second *now* of the show; *rows*: where the pieces are that break.
    fn chunks(&self, now: f64, rows: &[Row], found: &mut [Chunk]) -> Option<()>;
    fn has_film(&self) -> bool;
    /// The chunks of a piece in the film, whose first is the body *first*; *homes*: their
    /// middles.
    fn filmed(
        &self,
        now: f64,
        first: usize,
        homes: &[Point],
        leaves: &Leaves,
        found: &mut [Chunk],
    ) -> Option<()>;
}

fn done(told: i32) -> Option<()> {
    (told == anno_bridge::DONE).then_some(())
}

type There = *const c_void;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShowCalls {
    show: There,
    shown: unsafe extern "C" fn(There, f64, *mut Row, usize) -> i32,
    pushes: unsafe extern "C" fn(There, f64, *const Point, usize, *mut Row) -> i32,
    blows: unsafe extern "C" fn(There, f64, *const [f64; 2], usize, *mut [f64; 2], *mut f64) -> i32,
    moment: unsafe extern "C" fn(There, f64, *const u32, usize, *mut f64, *mut [f64; 2]) -> i32,
}

// SAFETY of all calls below: who made these structures promised that they fit together and stay
// as long as they are used; every list is as long as is said.
impl Show for ShowCalls {
    fn shown(&self, seconds: f64, found: &mut [Row]) -> Option<()> {
        // SAFETY: `show` belongs to these calls and lives as long as they are used (above); the
        // call writes at most `found.len()` rows into *found*.
        done(unsafe { (self.shown)(self.show, seconds, found.as_mut_ptr(), found.len()) })
    }

    fn pushes(&self, seconds: f64, feet: &[Point], found: &mut [Row]) -> Option<()> {
        let many = feet.len().min(found.len());
        // SAFETY: `show` belongs to these calls and lives as long as they are used (above); it
        // reads and writes *many* values, and both lists have at least so many.
        done(unsafe { (self.pushes)(self.show, seconds, feet.as_ptr(), many, found.as_mut_ptr()) })
    }

    fn blows(&self, seconds: f64, places: &[[f64; 2]], found: &mut [[f64; 2]]) -> Option<f64> {
        let (many, mut runs) = (places.len().min(found.len()), 0.0);
        let (from, to) = (places.as_ptr(), found.as_mut_ptr());
        // SAFETY: `show` belongs to these calls and lives as long as they are used (above); both
        // lists have at least *many* values, and `runs` is one number of its own.
        done(unsafe { (self.blows)(self.show, seconds, from, many, to, &raw mut runs) })?;
        Some(runs)
    }

    fn moment(&self, seconds: f64, pieces: &[u32], homes: &mut [f64]) -> Option<(f64, f64)> {
        let (many, mut found) = (pieces.len().min(homes.len()), [0.0; 2]);
        let (from, to) = (pieces.as_ptr(), homes.as_mut_ptr());
        // SAFETY: `show` belongs to these calls and lives as long as they are used (above); both
        // lists have at least *many* values, and `found` has room for the two numbers it writes.
        done(unsafe { (self.moment)(self.show, seconds, from, many, to, &raw mut found) })?;
        Some((found[0], found[1]))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakCalls {
    shards: There,
    chunks: unsafe extern "C" fn(There, f64, *const Row, usize, *mut Chunk, usize) -> i32,
    filmed: unsafe extern "C" fn(
        *const f32,
        usize,
        usize,
        usize,
        *const Point,
        usize,
        f64,
        *const Leaves,
        *mut Chunk,
    ) -> i32,
    /// The numbers of the film, null before it is there, and how many bodies it has.
    film: *const f32,
    floats: usize,
    bodies: usize,
}

impl Breaks for BreakCalls {
    fn chunks(&self, now: f64, rows: &[Row], found: &mut [Chunk]) -> Option<()> {
        if rows.is_empty() {
            return Some(());
        }
        let (from, to) = (rows.as_ptr(), found.as_mut_ptr());
        // SAFETY: `shards` belongs to these calls and lives as long as they are used (above); each
        // list is handed over with its own length.
        done(unsafe { (self.chunks)(self.shards, now, from, rows.len(), to, found.len()) })
    }

    fn has_film(&self) -> bool {
        !self.film.is_null()
    }

    fn filmed(
        &self,
        now: f64,
        first: usize,
        homes: &[Point],
        leaves: &Leaves,
        found: &mut [Chunk],
    ) -> Option<()> {
        let many = homes.len().min(found.len());
        let (from, to) = (homes.as_ptr(), found.as_mut_ptr());
        // SAFETY: the film has `floats` numbers for `bodies` bodies, as who made these calls
        // promised; both lists have at least *many* values, and `leaves` lives through the call.
        done(unsafe {
            (self.filmed)(self.film, self.floats, self.bodies, first, from, many, now, leaves, to)
        })
    }
}

/// *way* after the quaternion *turn*.
pub fn turned([a, b, c]: Point, [x, y, z, w]: Quaternion) -> Point {
    let (p, q, r) = (2.0 * (y * c - z * b), 2.0 * (z * a - x * c), 2.0 * (x * b - y * a));
    [a + w * p + y * r - z * q, b + w * q + z * p - x * r, c + w * r + x * q - y * p]
}
