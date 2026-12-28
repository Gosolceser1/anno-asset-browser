//! What the triangles of one mesh lack: the twin of app/triangle_census.py (_looked_at).
use crate::mesh::{Handed, Mesh, normal};
use anno_bridge::{guarded, write};

/// Triangles with normals, those without texture corners, and flat ones.
type Found = [u64; 3];

fn count(mesh: &Mesh, textured: usize, faced: usize, least: f64) -> Found {
    let mut found = [0; 3];
    for (triple, places) in mesh.corners.iter().zip(mesh.triangles()) {
        let last = triple.iter().fold(0, |last, &corner| last.max(corner as usize));
        let [x, y, z] = normal(places);
        found[0] += u64::from(last < faced);
        found[1] += u64::from(last >= textured);
        found[2] += u64::from(x * x + y * y + z * z < least);
    }
    found
}

/// Counts for the triangles of *mesh*. *textured*, *faced*: how many of its vertices have a
/// texture corner and a normal; *least*: a triangle with a smaller squared normal is flat.
///
/// # Safety
/// *mesh* is as `Mesh::read` wants it, and *out* has room for 3 numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_census(
    mesh: *const Handed,
    textured: usize,
    faced: usize,
    least: f64,
    out: *mut u64,
) -> i32 {
    guarded(|| {
        let mesh = unsafe { Mesh::read(mesh) }?;
        let found = count(&mesh, textured, faced, least);
        unsafe { write(out, 3) }?.copy_from_slice(&found);
        Some(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const AXES: [&[f32]; 3] = [&[0.0, 1.0, 0.0, 2.0], &[0.0, 0.0, 1.0, 0.0], &[0.0; 4]];

    #[test]
    fn each_lack_is_counted() {
        let mesh = Mesh::new(AXES, &[[0, 1, 2], [0, 1, 3]]).unwrap();
        assert_eq!(count(&mesh, 4, 4, 1e-14), [2, 0, 1]);
        assert_eq!(count(&mesh, 3, 0, 1e-14), [0, 1, 1]);
    }

    #[test]
    fn a_vertex_that_is_not_there_is_refused() {
        assert!(Mesh::new(AXES, &[[0, 1, 4]]).is_none());
    }
}
