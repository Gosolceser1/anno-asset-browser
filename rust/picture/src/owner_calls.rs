//! What Python calls of owners.rs (app/owner_steps.py).
use anno_bridge::{guarded, read, write};

use crate::Crowd;
use crate::matrix::Matrix;
use crate::motion::Constants;
use crate::owners::{Moment, Owner, Owners, Script, Seen};
use crate::packed::Packed;
use crate::unit_scale::Eye;

/// Numbers of one answer: what there is (SEEN, MOVED, TURNED), Seen's local and opacity, and
/// its two matrices.
const ANSWER: usize = 3 + 2 * 16;
const SEEN: u8 = 1;
const MOVED: u8 = 2;
const TURNED: u8 = 4;

impl Packed<'_> {
    fn two(&mut self) -> Option<(Matrix, Matrix)> {
        Some((self.some()?, self.some()?))
    }

    fn owner(&mut self) -> Option<Owner> {
        let script = if self.flag()? {
            Some(Script {
                walker: self.walker()?,
                length: self.one()?,
                lead: self.one()?,
                frame: self.two()?,
                windows: self.many(Self::some)?,
            })
        } else {
            None
        };
        let owner = Owner {
            script,
            size: if self.flag()? { Some(self.size()?) } else { None },
            mirrored: self.flag()?,
            joint: if self.flag()? { Some(self.two()?) } else { None },
            links: self.many(Self::link)?,
        };
        self.is_empty().then_some(owner)
    }
}

/// The owners of one package. *constants*: motion::Constants. Where they walk goes over to them:
/// *crowd* may not be used or freed any more, also when the answer is null.
///
/// # Safety
/// *crowd* comes from its `new` call; *constants* has 3 numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_owners_new(
    constants: *const f64,
    crowd: *mut Crowd,
) -> *mut Owners {
    let mut made = std::ptr::null_mut();
    if crowd.is_null() {
        return made;
    }
    let crowd = unsafe { Box::from_raw(crowd) };
    guarded(|| {
        let &[two_pi, half, oscillation_scale] = unsafe { read(constants, 3) }? else {
            return None;
        };
        made = Box::into_raw(Box::new(Owners {
            timelines: crowd.0,
            constants: Constants { two_pi, half, oscillation_scale },
            all: Vec::new(),
        }));
        Some(())
    });
    made
}

/// # Safety
/// *owners* comes from `anno_picture_owners_new` and is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_owners_free(owners: *mut Owners) {
    if !owners.is_null() {
        drop(unsafe { Box::from_raw(owners) });
    }
}

/// Add an owner (Packed::owner); its number is how many were added before it.
///
/// # Safety
/// *owners* is alive and nobody else uses it; *numbers* has *count* numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_owners_add(
    owners: *mut Owners,
    numbers: *const f64,
    count: usize,
) -> i32 {
    guarded(|| {
        let owners = unsafe { owners.as_mut() }?;
        owners.all.push(Packed(unsafe { read(numbers, count) }?).owner()?);
        Some(())
    })
}

/// All owners at *seconds*, ANSWER numbers each. *eye*: where the camera is and its factor, null
/// without one; *out*: per night how much of its people there is to see.
///
/// # Safety
/// *owners* is alive and nobody changes it; the pointers have as many numbers as the counts say,
/// *eye* 4.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_owners_seen(
    owners: *const Owners,
    seconds: f64,
    eye: *const f64,
    out: *const f64,
    nights: usize,
    answers: *mut f64,
    count: usize,
) -> i32 {
    guarded(|| {
        let owners = unsafe { owners.as_ref() }?;
        let eye = if eye.is_null() {
            None
        } else {
            let &[x, y, z, factor] = unsafe { read(eye, 4) }? else { return None };
            Some(Eye { place: [x, y, z], factor })
        };
        let moment = Moment { seconds, eye, out: unsafe { read(out, nights) }? };
        let (rows, []) = unsafe { write(answers, count) }?.as_chunks_mut::<ANSWER>() else {
            return None;
        };
        if rows.len() != owners.all.len() {
            return None;
        }
        for (at, row) in rows.iter_mut().enumerate() {
            tell(owners.seen(at, &moment)?, row);
        }
        Some(())
    })
}

fn tell(seen: Option<Seen>, row: &mut [f64; ANSWER]) {
    let Some(seen) = seen else {
        row[0] = 0.0;
        return;
    };
    let mut there = SEEN;
    for (matrix, flag, first) in [(seen.moved, MOVED, 3), (seen.turned, TURNED, 3 + 16)] {
        if let Some(matrix) = matrix {
            there |= flag;
            row[first..first + 16].copy_from_slice(&matrix);
        }
    }
    (row[0], row[1], row[2]) = (f64::from(there), seen.local, seen.opacity);
}
