//! The cloth of both games, stepped for the viewer, called from Python through ctypes.
pub mod mesh;
pub mod moving;
mod refine;
pub mod solver;
pub mod strips;
pub mod together;

use anno_bridge::{guarded, read, write};
use solver::{Cloth, Collider, Mesh, Place, Point, ROW, Step};

/// The version of the calls below. Python refuses a library with another one and works on alone.
#[unsafe(no_mangle)]
pub extern "C" fn anno_cloth_version() -> u32 {
    2
}

/// A mesh as Python has it (solver::Mesh).
#[repr(C)]
pub struct Given {
    rest: *const Point,
    anchors: *const u32,
    paths: *const f64,
    particles: usize,
    edges: *const [u32; 2],
    squares: *const f64,
    edge_count: usize,
    faces: *const [u32; 3],
    face_count: usize,
    pinned: *const u32,
    pinned_count: usize,
    colliders: *const [f64; ROW],
    collider_count: usize,
    vertices: f64,
    half: f64,
    slack: f64,
}

/// Make the cloth of *given*, at rest. *made* gets what `anno_cloth_free` has to give back.
///
/// # Safety
/// All pointers are as long as they say.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_cloth_new(given: *const Given, made: *mut *mut Cloth) -> i32 {
    guarded(|| {
        let [own] = unsafe { read(given, 1) }? else { return None };
        let [made] = unsafe { write(made, 1) }? else { return None };
        let mesh = unsafe {
            Mesh {
                rest: read(own.rest, own.particles)?.to_vec(),
                edges: read(own.edges, own.edge_count)?.to_vec(),
                squares: read(own.squares, own.edge_count)?.to_vec(),
                faces: read(own.faces, own.face_count)?.to_vec(),
                pinned: read(own.pinned, own.pinned_count)?.to_vec(),
                tears: Vec::new(),
                anchors: read(own.anchors, own.particles)?.to_vec(),
                paths: read(own.paths, own.particles)?.to_vec(),
                colliders: read(own.colliders, own.collider_count)?
                    .iter()
                    .map(Collider::of)
                    .collect::<Option<_>>()?,
                vertices: own.vertices,
                half: own.half,
                slack: own.slack,
            }
        };
        *made = Box::into_raw(Box::new(Cloth::of(mesh)?));
        Some(())
    })
}

/// Advance *cloth* by *step*, or put it back to rest where that is null. *residual*: how far
/// its edges are from their lengths.
///
/// # Safety
/// *cloth* is from `anno_cloth_new`, not freed, and nobody else uses it meanwhile.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_cloth_step(
    cloth: *mut Cloth,
    step: *const Step,
    residual: *mut f64,
) -> i32 {
    guarded(|| {
        let [cloth] = unsafe { write(cloth, 1) }? else { return None };
        let [residual] = unsafe { write(residual, 1) }? else { return None };
        match unsafe { step.as_ref() } {
            Some(step) => cloth.step(step),
            None => cloth.reset(),
        }
        *residual = cloth.residual;
        Some(())
    })
}

/// `anno_cloth_step` for *count* cloths at once. Refused, before anything moves, when one of them
/// is there twice.
///
/// # Safety
/// As for `anno_cloth_step` for each of them; all lists have *count* entries.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_cloth_step_all(
    cloths: *const *mut Cloth,
    steps: *const Step,
    residuals: *mut f64,
    count: usize,
) -> i32 {
    guarded(|| {
        let (cloths, steps) = unsafe { (read(cloths, count)?, read(steps, count)?) };
        let residuals = unsafe { write(residuals, count) }?;
        let mut different = cloths.to_vec();
        different.sort_unstable();
        different.dedup();
        if different.len() != count || cloths.iter().any(|cloth| cloth.is_null()) {
            return None;
        }
        let each = cloths.iter().zip(steps);
        let each: Option<Vec<_>> =
            each.map(|(&cloth, step)| Some((unsafe { cloth.as_mut() }?, step))).collect();
        together::step_all(each?);
        for (residual, &cloth) in residuals.iter_mut().zip(cloths) {
            *residual = unsafe { cloth.as_ref() }?.residual;
        }
        Some(())
    })
}

/// Copy the positions and the normals of the *count* particles of *cloth*.
///
/// # Safety
/// As for `anno_cloth_step`; both lists have *count* points.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_cloth_particles(
    cloth: *const Cloth,
    count: usize,
    positions: *mut Point,
    normals: *mut Point,
) -> i32 {
    guarded(|| {
        let [cloth] = unsafe { read(cloth, 1) }? else { return None };
        if cloth.now.len() != count {
            return None;
        }
        unsafe {
            write(positions, count)?.copy_from_slice(&cloth.now);
            write(normals, count)?.copy_from_slice(&cloth.normals);
        }
        Some(())
    })
}

/// Write the *count* *corners* of *cloth* at *place* (null: where it is) into *data*
/// (`Cloth::show`).
///
/// # Safety
/// As for `anno_cloth_step`; the lists are as long as they say.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_cloth_show(
    cloth: *mut Cloth,
    place: *const Place,
    corners: *const u32,
    count: usize,
    stride: usize,
    data: *mut f32,
    length: usize,
) -> i32 {
    guarded(|| {
        let [cloth] = unsafe { write(cloth, 1) }? else { return None };
        let corners = unsafe { read(corners, count) }?;
        cloth.show(unsafe { place.as_ref() }, corners, stride, unsafe { write(data, length) }?)
    })
}

/// Give *cloth* back.
///
/// # Safety
/// *cloth* is from `anno_cloth_new`, or null, and is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_cloth_free(cloth: *mut Cloth) {
    if !cloth.is_null() {
        guarded(|| {
            drop(unsafe { Box::from_raw(cloth) });
            Some(())
        });
    }
}
