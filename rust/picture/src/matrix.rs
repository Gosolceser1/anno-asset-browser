//! 4x4 matrices, column by column, added up in the order of rdm_skin.mat_mul.
pub type Matrix = [f64; 16];

pub const IDENTITY: Matrix =
    [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

pub fn product(a: &Matrix, b: &Matrix) -> Matrix {
    std::array::from_fn(|at| {
        let (row, first) = (at % 4, at / 4 * 4);
        a[row] * b[first]
            + a[4 + row] * b[first + 1]
            + a[8 + row] * b[first + 2]
            + a[12 + row] * b[first + 3]
    })
}

/// Everything *size* times as large, seen from the point *about* (unit_scale.scaling).
pub fn scaling(size: f64, about: [f64; 3]) -> Matrix {
    let mut made = [0.0; 16];
    (made[0], made[5], made[10], made[15]) = (size, size, size, 1.0);
    for (axis, value) in about.into_iter().enumerate() {
        made[12 + axis] = value * (1.0 - size);
    }
    made
}
