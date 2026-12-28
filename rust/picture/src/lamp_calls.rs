//! What Python calls of lamps.rs (app/lamp_steps.py).
use anno_bridge::{guarded, read, write};

use crate::lamps::{Game, Lamp, NOW, ROW, strongest};

pub struct Lamps {
    game: Game,
    lamps: Vec<Lamp>,
}

/// The lamps of a game: 117, 1800 with its three *rules* (lamps.rs), or another.
///
/// # Safety
/// *rules* has 3 numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_lamps_new(game: u32, rules: *const f64) -> *mut Lamps {
    let mut made = std::ptr::null_mut();
    guarded(|| {
        let game = match game {
            117 => Game::Anno117,
            1800 => Game::Anno1800(unsafe { read(rules, 3)? }.try_into().ok()?),
            _ => Game::Other,
        };
        made = Box::into_raw(Box::new(Lamps { game, lamps: Vec::new() }));
        Some(())
    });
    made
}

/// # Safety
/// *lamps* comes from `anno_picture_lamps_new` and is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_lamps_free(lamps: *mut Lamps) {
    if !lamps.is_null() {
        drop(unsafe { Box::from_raw(lamps) });
    }
}

/// Add a lamp; its number is how many were added before it. *numbers*: diffuse, intensity, gain,
/// falloff, whether it shines on surfaces, cos_outer, delta, whether it swings, how far, how
/// fast, the graph's duration, and 4 numbers of each of its keys.
///
/// # Safety
/// *lamps* is alive and nobody else uses it; *numbers* has *count* numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_lamps_add(
    lamps: *mut Lamps,
    numbers: *const f64,
    count: usize,
) -> i32 {
    guarded(|| {
        let lamps = unsafe { lamps.as_mut() }?;
        let (head, graph) = unsafe { read(numbers, count)? }.split_at_checked(15)?;
        let (graph, []) = graph.as_chunks::<4>() else { return None };
        lamps.lamps.push(Lamp {
            diffuse: [head[0], head[1], head[2]],
            intensity: head[3],
            gain: head[4],
            falloff: head[5],
            shines: head[6] != 0.0,
            cone: [head[7], head[8]],
            swing: (head[9] != 0.0).then_some(([head[10], head[11], head[12]], head[13])),
            duration: head[14],
            graph: graph.to_vec(),
        });
        Some(())
    })
}

/// The rows (lamps.rs, ROW) of *count* lamps as they are *now* (lamps.rs, NOW), *seconds* in.
///
/// # Safety
/// As for `anno_picture_lamps_add`; *rows* has room for *count* rows.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_lamps_rows(
    lamps: *const Lamps,
    now: *const f64,
    count: usize,
    seconds: f64,
    rows: *mut f64,
) -> i32 {
    guarded(|| {
        let lamps = unsafe { lamps.as_ref() }?;
        let now = unsafe { read(now, count.checked_mul(NOW)?)? };
        let rows = unsafe { write(rows, count.checked_mul(ROW)?)? };
        for (now, row) in now.as_chunks::<NOW>().0.iter().zip(rows.as_chunks_mut::<ROW>().0) {
            *row = lamps.lamps.get(now[0] as usize)?.row(lamps.game, seconds, &now[1..]);
        }
        Some(())
    })
}

/// Which *most* of the *count* rows light each of the *many* *places* most: *found* has their
/// numbers, *counts* how many there are.
///
/// # Safety
/// Every pointer has as many numbers as the counts say.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_lamps_strongest(
    rows: *const f64,
    count: usize,
    share: f64,
    places: *const f64,
    many: usize,
    most: usize,
    found: *mut u32,
    counts: *mut u32,
) -> i32 {
    guarded(|| {
        let rows = unsafe { read(rows, count.checked_mul(ROW)?)? }.as_chunks::<ROW>().0;
        let places = unsafe { read(places, many.checked_mul(3)?)? }.as_chunks::<3>().0;
        let found = unsafe { write(found, many.checked_mul(most)?)? };
        let counts = unsafe { write(counts, many)? };
        if most == 0 {
            return None;
        }
        for ((place, found), count) in places.iter().zip(found.chunks_mut(most)).zip(counts) {
            *count = strongest(rows, share, *place, found) as u32;
        }
        Some(())
    })
}
