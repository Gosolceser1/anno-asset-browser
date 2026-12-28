//! How high a model is over each square of the ground: the twin of app/open_middle.py (_Map).
use crate::mesh::{Handed, Mesh};
use anno_bridge::{guarded, read, write};

struct Map<'a> {
    low: [f64; 2],
    size: f64,
    wide: usize,
    deep: usize,
    heights: &'a mut [f64],
}

impl Map<'_> {
    fn at(&self, x: f64, z: f64) -> usize {
        let square = |value: f64, low: f64, count: usize| {
            (1 + ((value - low) / self.size) as i64).clamp(0, count as i64 - 1) as usize
        };
        square(z, self.low[1], self.deep) * self.wide + square(x, self.low[0], self.wide)
    }

    fn cover(&mut self, [a, b, c]: [[f64; 3]; 3], reach: f64) {
        let many = (2.0 * reach / self.size) as usize + 1;
        for i in 0..=many {
            for j in 0..=many - i {
                let (u, v) = (i as f64 / many as f64, j as f64 / many as f64);
                let w = 1.0 - u - v;
                let [x, y, z]: [f64; 3] =
                    std::array::from_fn(|axis| a[axis] * w + b[axis] * u + c[axis] * v);
                let at = self.at(x, z);
                if y > self.heights[at] {
                    self.heights[at] = y;
                }
            }
        }
    }

    /// All triangles larger than a square, and of the others every *step*th; the first one has
    /// the number *first*.
    fn take(&mut self, mesh: &Mesh, first: usize, step: usize) {
        for (number, corners) in (first..).zip(mesh.triangles()) {
            let along = |axis: usize| {
                let own = corners.map(|corner| corner[axis]);
                own.into_iter().fold(f64::MIN, f64::max) - own.into_iter().fold(f64::MAX, f64::min)
            };
            let reach = along(0).max(along(2));
            if reach > self.size || number % step == 0 {
                self.cover(corners, reach);
            }
        }
    }
}

/// Raise the *heights* of a map to those of the triangles of *mesh*. *numbers*: how many squares
/// the map is wide and deep, the number of the first triangle, and of how many small ones one is
/// looked at; *ground*: the lowest x and z, and how large a square is.
///
/// # Safety
/// *mesh* is as `Mesh::read` wants it, *numbers* has 4 numbers, *ground* 3, and *heights* one
/// for each square.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_from_above(
    mesh: *const Handed,
    numbers: *const usize,
    ground: *const f64,
    heights: *mut f64,
) -> i32 {
    guarded(|| {
        let mesh = unsafe { Mesh::read(mesh) }?;
        let &[wide, deep, first, step] = unsafe { read(numbers, 4) }? else { return None };
        let &[x, z, size] = unsafe { read(ground, 3) }? else { return None };
        if wide == 0 || deep == 0 || step == 0 || size.is_nan() || size <= 0.0 {
            return None;
        }
        let heights = unsafe { write(heights, wide.checked_mul(deep)?) }?;
        Map { low: [x, z], size, wide, deep, heights }.take(&mesh, first, step);
        Some(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_highest_counts_and_what_lies_beside_goes_to_the_rim() {
        let axes: [&[f32]; 3] =
            [&[0.0, 3.0, 0.0, 99.0], &[1.0, 1.0, 1.0, 7.0], &[0.0, 0.0, 3.0, 99.0]];
        let mut heights = [f64::NEG_INFINITY; 36];
        let mut map = Map { low: [0.0; 2], size: 1.0, wide: 6, deep: 6, heights: &mut heights };
        map.take(&Mesh::new(axes, &[[0, 1, 2], [3, 3, 3]]).unwrap(), 0, 1);
        assert_eq!((heights[7], heights[35], heights[0]), (1.0, 7.0, f64::NEG_INFINITY));
    }
}
