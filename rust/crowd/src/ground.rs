//! What people stand on: the surface right below them (`below` in app/standing_on.py).
use crate::joined::Mesh;

type Place = [f64; 3];
/// The number of a triangle for who is over nothing.
pub const NOTHING: u32 = u32::MAX;

/// The places in strips across the building, those of a strip from near to far.
struct Strips {
    strips: Vec<Vec<(Place, usize)>>,
    left: f64,
    right: f64,
    near: f64,
    far: f64,
    highest: f64,
    per: f64,
}

impl Strips {
    fn of(places: &[Place], strips: usize) -> Self {
        let ends = |axis: usize| {
            places.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), place| {
                (low.min(place[axis]), high.max(place[axis]))
            })
        };
        let ((left, right), (near, far)) = (ends(0), ends(2));
        let wide = if right == left { 1.0 } else { right - left };
        let mut made = Self {
            strips: vec![Vec::new(); strips + 1],
            left,
            right,
            near,
            far,
            highest: ends(1).1,
            per: strips as f64 / wide,
        };
        for (number, &place) in places.iter().enumerate() {
            let strip = made.strip(place[0]);
            made.strips[strip].push((place, number));
        }
        for strip in &mut made.strips {
            strip.sort_by(|(a, _), (b, _)| a[2].total_cmp(&b[2]));
        }
        made
    }

    fn strip(&self, x: f64) -> usize {
        ((x - self.left) * self.per) as usize
    }
}

/// For each of *places* the triangle of *meshes* in *numbers* and its height there in *heights*:
/// the highest that is not above it, the first of several, or NOTHING. None when lengths do not
/// fit or a place is no number.
pub fn below(
    meshes: &[Mesh],
    places: &[Place],
    strips: usize,
    numbers: &mut [u32],
    heights: &mut [f64],
) -> Option<()> {
    let fits = strips > 0 && numbers.len() == places.len() && heights.len() == places.len();
    if !fits || !places.as_flattened().iter().all(|value| value.is_finite()) {
        return None;
    }
    numbers.fill(NOTHING);
    heights.fill(f64::NEG_INFINITY);
    if places.is_empty() {
        return Some(());
    }
    let sorted = Strips::of(places, strips);
    for mesh in meshes {
        for (number, corners) in (mesh.first..).zip(mesh.corners.as_chunks::<3>().0) {
            let mut points = [[0.0; 3]; 3];
            for (point, &corner) in points.iter_mut().zip(corners) {
                let at = corner as usize;
                let place = [*mesh.x.get(at)?, *mesh.y.get(at)?, *mesh.z.get(at)?];
                if !place.iter().all(|value| value.is_finite()) {
                    return None;
                }
                *point = place.map(f64::from);
            }
            under(&sorted, points, |place, height| {
                if heights[place] < height {
                    (heights[place], numbers[place]) = (height, number);
                }
            });
        }
    }
    Some(())
}

/// Tell *found* each place over the triangle and how high that is there.
fn under(sorted: &Strips, [a, b, c]: [Place; 3], mut found: impl FnMut(usize, f64)) {
    let low = a[0].min(b[0]).min(c[0]);
    let high = a[0].max(b[0]).max(c[0]);
    let front = a[2].min(b[2]).min(c[2]);
    let back = a[2].max(b[2]).max(c[2]);
    if high < sorted.left
        || low > sorted.right
        || back < sorted.near
        || front > sorted.far
        || a[1].min(b[1]).min(c[1]) > sorted.highest
    {
        return;
    }
    let twice = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2]);
    if twice == 0.0 {
        return; // upright
    }
    let last = sorted.strips.len() - 1;
    let from = if low > sorted.left { sorted.strip(low) } else { 0 };
    let to = if high < sorted.right { sorted.strip(high) } else { last };
    for strip in &sorted.strips[from..=to.min(last)] {
        let start = strip.partition_point(|(place, _)| place[2] < front);
        for &([x, top, z], place) in strip[start..].iter().take_while(|(p, _)| p[2] <= back) {
            let one = ((b[2] - c[2]) * (x - c[0]) + (c[0] - b[0]) * (z - c[2])) / twice;
            let two = ((c[2] - a[2]) * (x - c[0]) + (a[0] - c[0]) * (z - c[2])) / twice;
            if one >= 0.0 && two >= 0.0 && one + two <= 1.0 {
                let height = one * a[1] + two * b[1] + (1.0 - one - two) * c[1];
                if height <= top {
                    found(place, height);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const X: [f32; 6] = [0.0, 4.0, 0.0, 0.0, 4.0, 0.0];
    const Y: [f32; 6] = [1.0, 1.0, 1.0, 3.0, 3.0, 3.0];
    const Z: [f32; 6] = [0.0, 0.0, 4.0, 0.0, 0.0, 4.0];

    #[test]
    fn it_is_the_highest_that_is_not_above() {
        let floors = Mesh { x: &X, y: &Y, z: &Z, corners: &[0, 1, 2, 3, 4, 5], first: 7 };
        let places = [[1.0, 2.0, 1.0], [1.0, 9.0, 1.0], [1.0, 0.5, 1.0], [3.9, 9.0, 3.9]];
        let (mut numbers, mut heights) = ([0; 4], [0.0; 4]);
        below(&[floors], &places, 16, &mut numbers, &mut heights).unwrap();
        assert_eq!(numbers, [7, 8, NOTHING, NOTHING]);
        assert_eq!(heights[..2], [1.0, 3.0]);
    }

    #[test]
    fn a_place_that_is_no_number_is_refused() {
        assert!(below(&[], &[[f64::NAN, 0.0, 0.0]], 16, &mut [0], &mut [0.0]).is_none());
        assert!(below(&[], &[[0.0; 3]], 16, &mut [], &mut []).is_none());
    }
}
