//! What each frame of the 3D viewer needs, called from Python through ctypes.
pub mod census;
pub mod clips;
pub mod corners;
pub mod figure_calls;
pub mod figures;
pub mod from_above;
pub mod gates;
pub mod joints;
pub mod lamp_calls;
pub mod lamp_cells;
pub mod lamps;
pub mod matrix;
pub mod mesh;
pub mod motion;
pub mod owner_calls;
pub mod owners;
pub mod packed;
pub mod people_levels;
pub mod sprite_calls;
pub mod sprites;
pub mod steps_down;
pub mod timeline;
pub mod unit_scale;

use anno_bridge::{guarded, read, write};
use clips::{Layer, Record, Sequence, Step, Window};
use timeline::{Stand, Timeline};

/// The version of the calls below. Python refuses a library with another one and works on alone.
#[unsafe(no_mangle)]
pub extern "C" fn anno_picture_version() -> u32 {
    10
}

/// The timelines of one package's actors.
#[derive(Default)]
pub struct Crowd(Vec<Timeline>);

/// An empty crowd; it belongs to the caller until `anno_picture_crowd_free`.
#[unsafe(no_mangle)]
pub extern "C" fn anno_picture_crowd_new() -> *mut Crowd {
    Box::into_raw(Box::default())
}

/// # Safety
/// *crowd* comes from `anno_picture_crowd_new` and is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_crowd_free(crowd: *mut Crowd) {
    if !crowd.is_null() {
        drop(unsafe { Box::from_raw(crowd) });
    }
}

/// Add an actor; its number is how many were added before it.
///
/// # Safety
/// *crowd* is alive and nobody else uses it; each pointer has as many numbers as its count says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_crowd_add(
    crowd: *mut Crowd,
    motion: *const f64,
    motion_count: usize,
    clips: *const f64,
    clips_count: usize,
    opacity: *const f64,
    opacity_count: usize,
    scales: *const f64,
    scales_count: usize,
    lead: f64,
    length: f64,
) -> i32 {
    guarded(|| {
        let crowd = unsafe { crowd.as_mut() }?;
        let (motion, clips, opacity, scales) = unsafe {
            (
                read(motion, motion_count)?,
                read(clips, clips_count)?,
                read(opacity, opacity_count)?,
                read(scales, scales_count)?,
            )
        };
        crowd.0.push(Timeline::new(motion, clips, opacity, scales, lead, length)?);
        Some(())
    })
}

/// Where the *count* actors with these *numbers* are, each at its own *seconds*: per actor its
/// opacity, its stand (0 as placed, 1 moved, 2 hidden) and 16 numbers of the matrix that moves it.
///
/// # Safety
/// As for `anno_picture_crowd_add`; the outputs have room for *count* actors.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_crowd_moments(
    crowd: *const Crowd,
    count: usize,
    numbers: *const u32,
    seconds: *const f64,
    opacities: *mut f64,
    stands: *mut u8,
    matrices: *mut f64,
) -> i32 {
    guarded(|| {
        let crowd = unsafe { crowd.as_ref() }?;
        let (numbers, seconds) = unsafe { (read(numbers, count)?, read(seconds, count)?) };
        let (opacities, stands, matrices) = unsafe {
            (
                write(opacities, count)?,
                write(stands, count)?,
                write(matrices, count.checked_mul(16)?)?,
            )
        };
        let (matrices, _) = matrices.as_chunks_mut::<16>();
        for at in 0..count {
            let (opacity, stand) = crowd.0.get(numbers[at] as usize)?.moment(seconds[at]);
            opacities[at] = opacity;
            (stands[at], matrices[at]) = match stand {
                Stand::Placed => (0, [0.0; 16]),
                Stand::Moved(matrix) => (1, matrix),
                Stand::Hidden => (2, [0.0; 16]),
            };
        }
        Some(())
    })
}

/// Everything that one package's figures play.
#[derive(Default)]
pub struct Plays {
    sequences: Vec<Sequence>,
    records: Vec<Record>,
}

/// Nothing yet; it belongs to the caller until `anno_picture_plays_free`.
#[unsafe(no_mangle)]
pub extern "C" fn anno_picture_plays_new() -> *mut Plays {
    Box::into_raw(Box::default())
}

/// # Safety
/// *plays* comes from `anno_picture_plays_new` and is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_plays_free(plays: *mut Plays) {
    if !plays.is_null() {
        drop(unsafe { Box::from_raw(plays) });
    }
}

/// A number of something in a list; None when there is none (it is below 0).
fn number(value: f64) -> Option<usize> {
    (value >= 0.0).then_some(value as usize)
}

/// Add a sequence; its number is how many were added before it. *head*: clip, speed, length,
/// looped, alone. *windows*: per clip its number, duration, start, end, scale, loops (not a
/// number: none) and the sequence inside it (below 0: none).
///
/// # Safety
/// *plays* is alive and nobody else uses it; *head* has 5 numbers, *windows* as many as it says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_plays_sequence(
    plays: *mut Plays,
    head: *const f64,
    windows: *const f64,
    count: usize,
) -> i32 {
    guarded(|| {
        let plays = unsafe { plays.as_mut() }?;
        let (head, windows) = unsafe { (read(head, 5)?, read(windows, count)?) };
        let (rows, []) = windows.as_chunks::<7>() else { return None };
        let windows = rows
            .iter()
            .map(|&[clip, duration, start, end, scale, loops, inside]| Window {
                clip: clip as u32,
                duration,
                start,
                end,
                scale,
                loops: (!loops.is_nan()).then_some(loops),
                inside: number(inside),
            })
            .collect();
        plays.sequences.push(Sequence {
            clip: head[0] as u32,
            speed: head[1],
            length: head[2],
            looped: head[3] != 0.0,
            alone: head[4] != 0.0,
            windows,
        });
        Some(())
    })
}

/// Add an actor's record. *head*: length, lead, blend, floor. *steps*: per play its start, since,
/// number in the CFG, sequence and the seconds after which it has ended (below 0: it repeats).
///
/// # Safety
/// As for `anno_picture_plays_sequence`; *head* has 4 numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_plays_record(
    plays: *mut Plays,
    head: *const f64,
    steps: *const f64,
    count: usize,
) -> i32 {
    guarded(|| {
        let plays = unsafe { plays.as_mut() }?;
        let (head, steps) = unsafe { (read(head, 4)?, read(steps, count)?) };
        let (rows, []) = steps.as_chunks::<5>() else { return None };
        let steps: Vec<Step> = rows
            .iter()
            .map(|&[start, since, sequence, plays, once]| Step {
                start,
                since,
                sequence: sequence as i64,
                plays: plays as usize,
                once: (once >= 0.0).then_some(once),
            })
            .collect();
        if steps.is_empty() || steps.iter().any(|step| step.plays >= plays.sequences.len()) {
            return None;
        }
        plays.records.push(Record {
            steps,
            length: head[0],
            lead: head[1],
            blend: head[2],
            floor: head[3],
        });
        Some(())
    })
}

/// What the *count* records with these *numbers* show, each at its own *seconds*: per record how
/// many layers it has, and up to *room* of them, each a clip, the seconds into it and its share.
/// A count above *room* says that the rest found no place.
///
/// # Safety
/// As for `anno_picture_plays_sequence`; *layers* has room for *count* * *room* * 3 numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_plays_layers(
    plays: *const Plays,
    count: usize,
    numbers: *const u32,
    seconds: *const f64,
    room: usize,
    counts: *mut u32,
    layers: *mut f64,
) -> i32 {
    guarded(|| {
        let plays = unsafe { plays.as_ref() }?;
        let (numbers, seconds) = unsafe { (read(numbers, count)?, read(seconds, count)?) };
        let size = count.checked_mul(room)?.checked_mul(3)?;
        let (counts, layers) = unsafe { (write(counts, count)?, write(layers, size)?) };
        let (mut recent, mut shown) = (Vec::new(), Vec::<Layer>::new());
        for at in 0..count {
            let record = plays.records.get(numbers[at] as usize)?;
            record.layers(&plays.sequences, seconds[at], &mut recent, &mut shown)?;
            counts[at] = shown.len() as u32;
            for (place, &(clip, local, share)) in shown.iter().take(room).enumerate() {
                let first = (at * room + place) * 3;
                layers[first..first + 3].copy_from_slice(&[clip, local, share]);
            }
        }
        Some(())
    })
}
