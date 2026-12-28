//! The calls from Python (app/rust_*.py): only for as long as a part of the program is that.
use crate::billows::{Billow, Course};
use crate::chunks::Shards;
use crate::debris::Bit;
use crate::film::{Film, Leaves};
use crate::inside::{Inside, Room};
use crate::shape::{Pose, STILL};
use crate::shell_ride::Ride;
use crate::told::{Numbers, Pieces, Show};
use anno_bridge::{guarded, read, write};

/// The version of the calls below. Python refuses a library with another one and works on alone.
#[unsafe(no_mangle)]
pub extern "C" fn anno_effects_version() -> u32 {
    12
}

/// Where the chunks of one piece are *seconds* after the start (app/collisions.py, poses).
/// *film*: *floats* numbers, 8 for each picture and each of *bodies*; *homes*: the middle of
/// each of the *chunks*, the first of which is the body *first*; *found*: gets for each how far
/// it is from home and its turn, 7 numbers.
///
/// # Safety
/// All pointers are as long as they say and stay unchanged during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_poses(
    film: *const f32,
    floats: usize,
    bodies: usize,
    first: usize,
    homes: *const [f64; 3],
    chunks: usize,
    seconds: f64,
    leaves: *const Leaves,
    found: *mut [f64; 7],
) -> i32 {
    guarded(|| {
        let film = Film::new(unsafe { read(film, floats) }?, bodies)?;
        let leaves = unsafe { read(leaves, 1) }?.first()?;
        let homes = unsafe { read(homes, chunks) }?;
        let found = unsafe { write(found, chunks) }?;
        if first.checked_add(chunks)? > bodies {
            return None;
        }
        for (body, (home, own)) in (first..).zip(homes.iter().zip(found)) {
            *own = leaves.pose(&film, body, home, seconds);
        }
        Some(())
    })
}

/// A show that takes a building apart or puts it together, made of *many* numbers (told.rs); null
/// when they do not fit together. It has to be given back to `anno_effects_flight_free`.
///
/// # Safety
/// *numbers* is as long as it says and stays unchanged during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_flight_new(
    numbers: *const f64,
    many: usize,
    found: *mut *mut Show,
) -> i32 {
    guarded(|| {
        let made = crate::told::Numbers::new(unsafe { read(numbers, many) }?).show()?;
        *unsafe { write(found, 1) }?.first_mut()? = Box::into_raw(Box::new(made));
        Some(())
    })
}

/// # Safety
/// *flight* is of `anno_effects_flight_new` and not used any more.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_flight_free(flight: *mut Show) {
    if !flight.is_null() {
        drop(unsafe { Box::from_raw(flight) });
    }
}

/// Write down the *poses*: the way of each piece, how much of it is not drawn, its angle, and the
/// axis and pivot of that.
fn rows(poses: &[Pose], found: &mut [[f64; 11]]) -> Option<()> {
    if poses.len() != found.len() {
        return None;
    }
    for (own, pose) in found.iter_mut().zip(poses) {
        let spin = pose.spin.filter(|_| pose.angle != 0.0);
        let ([a, b, c], [d, e, f]) = spin.map_or((STILL, STILL), |spin| (spin.axis, spin.pivot));
        let angle = if spin.is_some() { pose.angle } else { 0.0 };
        let [x, y, z] = pose.way;
        *own = [x, y, z, pose.faded, angle, a, b, c, d, e, f];
    }
    Some(())
}

/// Where each of the *pieces* is at the second *then* of the show, with the share *gone* of the
/// way back; see `rows`.
///
/// # Safety
/// *flight* is of `anno_effects_flight_new`; *found* has room for all *pieces*.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_flight_at(
    flight: *const Show,
    then: f64,
    gone: f64,
    found: *mut [f64; 11],
    pieces: usize,
) -> i32 {
    guarded(|| {
        let mut poses = Vec::with_capacity(pieces);
        unsafe { flight.as_ref() }?.at(then, gone, &mut poses);
        rows(&poses, unsafe { write(found, pieces) }?)
    })
}

/// The same after so many real *seconds*, once `anno_effects_flight_times` has told its times.
///
/// # Safety
/// As for `anno_effects_flight_at`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_flight_shown(
    flight: *const Show,
    seconds: f64,
    found: *mut [f64; 11],
    pieces: usize,
) -> i32 {
    guarded(|| {
        let mut poses = Vec::with_capacity(pieces);
        unsafe { flight.as_ref() }?.shown(seconds, &mut poses)?;
        rows(&poses, unsafe { write(found, pieces) }?)
    })
}

/// When the show is where, in *many* numbers (clock.rs, Times).
///
/// # Safety
/// *flight* is of `anno_effects_flight_new`, nobody else uses it meanwhile, and *numbers* is as
/// long as it says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_flight_times(
    flight: *mut Show,
    numbers: *const f64,
    many: usize,
) -> i32 {
    guarded(|| {
        let times = crate::clock::Times::told(unsafe { read(numbers, many) }?)?;
        unsafe { flight.as_mut() }?.times = Some(times);
        Some(())
    })
}

/// What the show does to who stands on the ground and to the air, in *many* numbers (told.rs,
/// Show::feels). It is told again when its blows change.
///
/// # Safety
/// As for `anno_effects_flight_times`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_flight_feels(
    flight: *mut Show,
    numbers: *const f64,
    many: usize,
) -> i32 {
    guarded(|| unsafe { flight.as_mut() }?.feels(unsafe { read(numbers, many) }?))
}

/// Where those are after so many real *seconds* who have their *feet* there; see `rows`. The axis
/// of who is not moved is 0, 0, 0.
///
/// # Safety
/// *flight* is of `anno_effects_flight_new`; *feet* and *found* are as long as *many* says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_flight_pushes(
    flight: *const Show,
    seconds: f64,
    feet: *const [f64; 3],
    many: usize,
    found: *mut [f64; 11],
) -> i32 {
    guarded(|| {
        let (feet, found) = unsafe { (read(feet, many)?, write(found, many)?) };
        for (own, pose) in found.iter_mut().zip(unsafe { flight.as_ref() }?.pushed(seconds, feet)?)
        {
            *own = [0.0; 11];
            if let Some(Pose { way, angle, faded, spin: Some(spin) }) = pose {
                own[..3].copy_from_slice(&way);
                (own[3], own[4]) = (faded, angle);
                own[5..8].copy_from_slice(&spin.axis);
                own[8..].copy_from_slice(&spin.pivot);
            }
        }
        Some(())
    })
}

/// In *found* the second of the show that is seen after so many real *seconds*, and the share of
/// the way back that is over; in *homes* how far each of these *pieces* is home, 0 to 1. There
/// may be none of those.
///
/// # Safety
/// *flight* is of `anno_effects_flight_new`; *pieces* and *homes* are as long as *many* says, and
/// *found* is two numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_flight_moment(
    flight: *const Show,
    seconds: f64,
    pieces: *const u32,
    many: usize,
    homes: *mut f64,
    found: *mut [f64; 2],
) -> i32 {
    guarded(|| {
        let flight = unsafe { flight.as_ref() }?;
        let (then, gone) = flight.moment(seconds)?;
        *unsafe { write(found, 1) }?.first_mut()? = [then, gone];
        if many > 0 {
            let (pieces, homes) = unsafe { (read(pieces, many)?, write(homes, many)?) };
            for (own, &piece) in homes.iter_mut().zip(pieces) {
                *own = flight.home(piece as usize, gone)?;
            }
        }
        Some(())
    })
}

/// The wind (x, z) that the blows of the show make at these *places* (x, z) after so many real
/// *seconds*, and in *runs* how fast it runs then.
///
/// # Safety
/// *flight* is of `anno_effects_flight_new`; *places* and *found* are as long as *many* says, and
/// *runs* is one number.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_flight_blows(
    flight: *const Show,
    seconds: f64,
    places: *const [f64; 2],
    many: usize,
    found: *mut [f64; 2],
    runs: *mut f64,
) -> i32 {
    guarded(|| {
        let (places, found) = unsafe { (read(places, many)?, write(found, many)?) };
        let pace = unsafe { flight.as_ref() }?.blows(seconds, places, found)?;
        *unsafe { write(runs, 1) }?.first_mut()? = pace;
        Some(())
    })
}

/// From now on what the way *way* hits is over at the second *at*: its last blow, once the pieces
/// hit each other (app/collisions.py).
///
/// # Safety
/// *flight* is of `anno_effects_flight_new`, and nobody else uses it meanwhile.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_flight_lands(flight: *mut Show, way: usize, at: f64) -> i32 {
    guarded(|| {
        let Pieces::Apart(flight) = &mut unsafe { flight.as_mut() }?.pieces else {
            return None;
        };
        let way = flight.ways.get_mut(way)?;
        way.core_mut().strikes.last_mut()?.at = at;
        Some(())
    })
}

/// Where all *clouds* of dust are at the second *clock* in that *wind*: a row of seven numbers for
/// each (billows.rs), its size 0 for one that is not there. *courses*: all moments of all of them
/// one after the other, each course as many as *moments*.
///
/// # Safety
/// *courses* holds *kinds* times *moments* rows, *clouds* and *found* as many as *many*.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_billows(
    courses: *const [f64; 4],
    kinds: usize,
    moments: usize,
    clouds: *const Billow,
    many: usize,
    clock: f64,
    wind: *const f64,
    found: *mut [f64; 7],
) -> i32 {
    guarded(|| {
        let rows = unsafe { read(courses, kinds.checked_mul(moments)?) }?;
        let own: Vec<Course> =
            rows.chunks_exact(moments.max(1)).map(|own| Course(own.to_vec())).collect();
        let wind = <[f64; 2]>::try_from(unsafe { read(wind, 2) }?).ok()?;
        let (clouds, found) = unsafe { (read(clouds, many)?, write(found, many)?) };
        for (cloud, row) in clouds.iter().zip(found) {
            let course = own.get(cloud.course as usize)?;
            *row = crate::billows::now(cloud, course, clock, wind).unwrap_or([0.0; 7]);
        }
        Some(())
    })
}

/// The pieces of a show that break, made of *many* numbers (chunks.rs); null when they do not fit
/// together. They have to be given back to `anno_effects_shards_free`.
///
/// # Safety
/// *numbers* is as long as it says and stays unchanged during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_shards_new(
    numbers: *const f64,
    many: usize,
    found: *mut *mut Shards,
) -> i32 {
    guarded(|| {
        let made = Shards::told(unsafe { read(numbers, many) }?)?;
        *unsafe { write(found, 1) }?.first_mut()? = Box::into_raw(Box::new(made));
        Some(())
    })
}

/// # Safety
/// *shards* is of `anno_effects_shards_new` and not used any more.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_shards_free(shards: *mut Shards) {
    if !shards.is_null() {
        drop(unsafe { Box::from_raw(shards) });
    }
}

/// The way and the turn of each of all *chunks* at the second *now* of the show; *rows*: where the
/// *pieces* are, as `anno_effects_flight_at` says it.
///
/// # Safety
/// *shards* is of `anno_effects_shards_new`; *rows* and *found* are as long as they say.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_shards_at(
    shards: *const Shards,
    now: f64,
    rows: *const [f64; 11],
    pieces: usize,
    found: *mut [f64; 7],
    chunks: usize,
) -> i32 {
    guarded(|| {
        let shards = unsafe { shards.as_ref() }?;
        let (rows, found) = unsafe { (read(rows, pieces)?, write(found, chunks)?) };
        shards.at(now, rows, found)
    })
}

/// The matrix of each of *many* *bits* of debris at *clock*, in a building of that *diagonal*,
/// after the share *gone* of the way home.
///
/// # Safety
/// *bits* and *found* are as long as *many* says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_debris(
    bits: *const Bit,
    many: usize,
    clock: f64,
    diagonal: f64,
    gone: f64,
    found: *mut [f32; 16],
) -> i32 {
    guarded(|| {
        let (bits, found) = unsafe { (read(bits, many)?, write(found, many)?) };
        for (own, bit) in found.iter_mut().zip(bits) {
            *own = bit.stands(clock, diagonal, gone).map(|value| value as f32);
        }
        Some(())
    })
}

/// The way of a camera from *first* to *last* through *triangles* (through.rs): its points, and
/// then the middle of the place it goes through, (how near to that it is slower, 0, 0), and where
/// the most of the pieces are. Without a way it says so and *found* stays as it is.
///
/// # Safety
/// *triangles* is as long as *many* says, *first* and *last* are three numbers each.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_through(
    triangles: *const [[f64; 3]; 3],
    many: usize,
    ground: f64,
    first: *const [f64; 3],
    last: *const [f64; 3],
    found: *mut [f64; 3],
) -> i32 {
    guarded(|| {
        let triangles = unsafe { read(triangles, many) }?;
        let (first, last) = unsafe { (read(first, 1)?[0], read(last, 1)?[0]) };
        let way = crate::through::find(triangles, ground, first, last)?;
        let found = unsafe { write(found, crate::through::POINTS + 3) }?;
        let (points, rest) = found.split_at_mut(crate::through::POINTS);
        points.copy_from_slice(&way.points);
        rest.copy_from_slice(&[way.middle, [way.near, 0.0, 0.0], way.heart]);
        Some(())
    })
}

/// The camera that rides with a shell, told in *many* numbers (shell_ride.rs): where it is and
/// what it looks at, at that second of an effect that *ends* then; *last*: the same two for the
/// picture of the whole building.
///
/// # Safety
/// *numbers* is as long as it says; *last* and *found* are two points of three numbers each.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_shell_ride(
    numbers: *const f64,
    many: usize,
    seconds: f64,
    last: *const [[f64; 3]; 2],
    ends: f64,
    found: *mut [[f64; 3]; 2],
) -> i32 {
    guarded(|| {
        let ride = Ride::told(&mut Numbers::new(unsafe { read(numbers, many) }?))?;
        let last = unsafe { read(last, 1) }?[0];
        *unsafe { write(found, 1) }?.first_mut()? = ride.at(seconds, last, ends);
        Some(())
    })
}

/// The way of the camera through an open_middle.Room, told in *many* numbers (inside.rs) with the
/// *heights* over its squares, and the *seconds* that it takes. *ends*: where it comes from and
/// goes to, and what it looks at at both; without *sees* that is the room. It has to be given
/// back to `anno_effects_inside_free`.
///
/// # Safety
/// *numbers* and *heights* are as long as they say; *ends* is four points of
/// three numbers each, and *seconds* one number.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_inside_new(
    numbers: *const f64,
    many: usize,
    heights: *const f64,
    squares: usize,
    ends: *const [[f64; 3]; 4],
    sees: i32,
    found: *mut *mut Inside,
    seconds: *mut f64,
) -> i32 {
    guarded(|| {
        let heights = unsafe { read(heights, squares) }?;
        let room = Room::told(&mut Numbers::new(unsafe { read(numbers, many) }?), heights)?;
        let [first, last, one, two] = unsafe { read(ends, 1) }?[0];
        let made = Inside::new(&room, first, last, (sees != 0).then_some([one, two]));
        *unsafe { write(seconds, 1) }?.first_mut()? = made.seconds;
        *unsafe { write(found, 1) }?.first_mut()? = Box::into_raw(Box::new(made));
        Some(())
    })
}

/// The camera after that *share* of its way: see inside.rs, Inside::at.
///
/// # Safety
/// *inside* is of `anno_effects_inside_new`, *found* has room for six numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_inside_at(
    inside: *const Inside,
    share: f64,
    found: *mut [f64; 6],
) -> i32 {
    guarded(|| {
        *unsafe { write(found, 1) }?.first_mut()? = unsafe { inside.as_ref() }?.at(share);
        Some(())
    })
}

/// # Safety
/// *inside* is of `anno_effects_inside_new` and not used any more.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_effects_inside_free(inside: *mut Inside) {
    if !inside.is_null() {
        drop(unsafe { Box::from_raw(inside) });
    }
}
