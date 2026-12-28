//! Some triangles of a mesh as app/compiled_mesh.py hands them over: where its vertices are,
//! and the three corners of each.
use anno_bridge::read;

#[repr(C)]
pub struct Handed {
    vertices: usize,
    axes: [*const f32; 3],
    corners: *const u32,
    numbers: usize,
}

pub struct Mesh<'a> {
    axes: [&'a [f32]; 3],
    pub corners: &'a [[u32; 3]],
}

impl<'a> Mesh<'a> {
    /// None where a corner names a vertex that is not there.
    pub fn new(axes: [&'a [f32]; 3], corners: &'a [[u32; 3]]) -> Option<Self> {
        let vertices = axes[0].len();
        let known = axes.iter().all(|axis| axis.len() == vertices)
            && corners.as_flattened().iter().all(|&corner| (corner as usize) < vertices);
        known.then_some(Self { axes, corners })
    }

    /// # Safety
    /// *handed* is a Handed whose lists are as long as it says, and stay as long as the Mesh.
    pub unsafe fn read(handed: *const Handed) -> Option<Self> {
        let own = unsafe { read(handed, 1) }?.first()?;
        let [x, y, z] = own.axes.map(|axis| unsafe { read(axis, own.vertices) });
        let (corners, []) = unsafe { read(own.corners, own.numbers) }?.as_chunks::<3>() else {
            return None;
        };
        Self::new([x?, y?, z?], corners)
    }

    /// Where the three corners of each triangle are.
    pub fn triangles(&self) -> impl Iterator<Item = [[f64; 3]; 3]> {
        self.corners.iter().map(|triple| {
            triple.map(|corner| self.axes.map(|axis| f64::from(axis[corner as usize])))
        })
    }
}

/// The way from *a* to *b*.
pub fn way(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|axis| b[axis] - a[axis])
}

/// Square to the triangle, as long as twice its area.
pub fn normal([a, b, c]: [[f64; 3]; 3]) -> [f64; 3] {
    let (u, v) = (way(a, b), way(a, c));
    [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
}
