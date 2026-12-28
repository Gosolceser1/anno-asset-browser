//! To which side the steps of a foundation go down: the twin of app/front_side.py (sides_of).
use crate::mesh::{Handed, Mesh, normal};
use anno_bridge::{guarded, read, write};

struct Rules {
    low: f64,         // steps begin lower than that
    deep: f64,        // and go at least so far into the ground
    slopes: [f64; 2], // how far up they look
    square: f64,      // so squarely it goes down to one side
}

fn steps(mesh: &Mesh, rules: &Rules, sides: &[[f64; 2]; 4], found: &mut [f64]) {
    for corners in mesh.triangles() {
        let heights = corners.map(|corner| corner[1]);
        let highest = heights.into_iter().fold(f64::MIN, f64::max);
        let lowest = heights.into_iter().fold(f64::MAX, f64::min);
        if highest > rules.low || lowest > rules.deep || highest < rules.deep {
            continue;
        }
        let [x, y, z] = normal(corners);
        let area = (x * x + y * y + z * z).sqrt();
        let up = y.abs() / area;
        if area == 0.0 || !(rules.slopes[0] < up && up < rules.slopes[1]) {
            continue;
        }
        let down = (1.0 / x.hypot(z)).copysign(y); // however it is wound, it looks up
        for (steps, [east, north]) in found.iter_mut().zip(sides) {
            if (x * east + z * north) * down > rules.square {
                *steps += area;
            }
        }
    }
}

/// Add to *found*, one number for each of four sides, how large the steps in *mesh* are that go
/// down there. *rules*: the numbers of Rules, then the way to each side, x and z.
///
/// # Safety
/// *mesh* is as `Mesh::read` wants it, *rules* has 13 numbers, and *found* 4.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_steps_down(
    mesh: *const Handed,
    rules: *const f64,
    found: *mut f64,
) -> i32 {
    guarded(|| {
        let mesh = unsafe { Mesh::read(mesh) }?;
        let (&[low, deep, least, most, square], sides) =
            unsafe { read(rules, 13) }?.split_first_chunk::<5>()?;
        let sides: &[[f64; 2]; 4] = sides.as_chunks::<2>().0.try_into().ok()?;
        let rules = Rules { low, deep, slopes: [least, most], square };
        steps(&mesh, &rules, sides, unsafe { write(found, 4) }?);
        Some(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ramp_counts_for_the_side_it_goes_down_to() {
        let axes: [&[f32]; 3] = [&[0.0, 1.0, 0.0], &[-1.0, -1.0, 0.1], &[1.0, 1.0, 0.0]];
        let mesh = Mesh::new(axes, &[[0, 1, 2]]).unwrap();
        let rules = Rules { low: 1.0, deep: -0.1, slopes: [0.45, 0.88], square: 0.95 };
        let mut found = [0.0; 4];
        steps(&mesh, &rules, &[[0.0, 1.0], [1.0, 0.0], [0.0, -1.0], [-1.0, 0.0]], &mut found);
        assert!(found[0] > 1.0 && found[1..] == [0.0; 3]);
    }
}
