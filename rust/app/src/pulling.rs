//! An object of a scene that is pulled over the ground with Shift and the left button:
//! `_start_scene_drag` to `_end_scene_drag` in app/mesh_viewer.py.
use anno_render::matrix::{back, moved, times};

use crate::camera::Matrix;
use crate::ifo_lines::Colored;

const LEAST: f64 = 0.25; // metres: less was a hand that is not quite still
const ABOVE: f32 = 0.05; // the ground
const WHITE: [f32; 3] = [1.0; 3];

pub struct Pulling {
    /// Which object it is.
    pub stand: usize,
    /// Where on the ground it was taken.
    from: [f64; 2],
    way: [f64; 2],
    /// The ground under it: from there, to there, in x and z.
    low: [f64; 2],
    high: [f64; 2],
}

/// The x and z where the ground, so high, is seen at that place of the picture, so large; None:
/// nowhere.
pub fn ground_at(
    (projection, view): (&Matrix, &Matrix),
    [wide, high]: [f64; 2],
    [x, y]: [i32; 2],
    level: f64,
) -> Option<[f64; 2]> {
    let whole = back(&times(projection, view))?;
    let (x, y) = (2.0 * f64::from(x) / wide - 1.0, 1.0 - 2.0 * f64::from(y) / high);
    let [near, far] = [-1.0, 1.0].map(|deep| {
        let [x, y, z, w] = moved(&whole, [x, y, deep]);
        [x / w, y / w, z / w]
    });
    let rise = far[1] - near[1];
    let share = (level - near[1]) / rise;
    (rise.abs() >= 1e-9 && share >= 0.0)
        .then(|| [0, 2].map(|axis| near[axis] + (far[axis] - near[axis]) * share))
}

impl Pulling {
    /// *corners*: those of that object. None: it has none.
    pub fn new<'a>(
        stand: usize,
        from: [f64; 2],
        corners: impl Iterator<Item = &'a [f32; 3]>,
    ) -> Option<Self> {
        let (mut low, mut high) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for corner in corners {
            for (axis, own) in [corner[0], corner[2]].into_iter().enumerate() {
                low[axis] = low[axis].min(own.into());
                high[axis] = high[axis].max(own.into());
            }
        }
        low[0].is_finite().then_some(Self { stand, from, way: [0.0; 2], low, high })
    }

    pub fn goes(&mut self, to: [f64; 2]) {
        self.way = std::array::from_fn(|axis| to[axis] - self.from[axis]);
    }

    /// How far it was pulled; None: it stays.
    pub fn ended(&self) -> Option<[f64; 2]> {
        self.way.iter().any(|own| own.abs() >= LEAST).then_some(self.way)
    }

    /// The ground that it would take.
    pub fn lines(&self) -> Colored {
        let at = |x: [f64; 2], z: [f64; 2]| {
            [(x[0] + self.way[0]) as f32, ABOVE, (z[1] + self.way[1]) as f32]
        };
        let (low, high) = (self.low, self.high);
        let corners = [at(low, low), at(high, low), at(high, high), at(low, high)];
        (WHITE, (0..4).flat_map(|own| [corners[own], corners[(own + 1) % 4]]).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::Camera;

    #[test]
    fn the_middle_of_the_picture_sees_what_the_camera_looks_at() {
        let mut camera = Camera::new([3.0, 0.0, -4.0], 5.0);
        camera.size = [800.0, 600.0];
        let (projection, view) = camera.matrices();
        let found = ground_at((&projection, &view), camera.size, [400, 300], 0.0);
        let [x, z] = found.expect("it looks down");
        assert!((x - 3.0).abs() < 1e-6 && (z + 4.0).abs() < 1e-6, "{x} {z}");
    }

    /// Whatever the size of the window, the zoom, the side and the height of the ground: who clicks
    /// on the middle of a tile gets that tile.
    #[test]
    fn a_click_finds_the_tile_that_is_seen_there() {
        let mut many = 0;
        for size in [[760.0, 420.0], [1337.0, 901.0], [1900.0, 1000.0], [3840.0, 2088.0]] {
            for (zoom, yaw, level) in [(0.4, 0.6, 0.0), (1.0, 2.5, 0.8), (3.0, 4.4, -1.5)] {
                for is_parallel in [false, true] {
                    let mut camera = Camera::new([0.5, 2.0, -1.0], 12.0);
                    (camera.size, camera.zoom, camera.yaw) = (size, zoom, yaw);
                    (camera.is_parallel, camera.pan) = (is_parallel, [31.0, -17.0]);
                    let (projection, view) = camera.matrices();
                    let whole = times(&projection, &view);
                    for own in 0..1600 {
                        let tile = [own % 40 - 20, own / 40 - 20].map(|own| f64::from(own) + 0.5);
                        let [x, y, z, w] = moved(&whole, [tile[0], level, tile[1]]);
                        if w <= 0.0 || [x, y, z].iter().any(|own| own.abs() > w) {
                            continue;
                        }
                        let x = (0.5 + 0.5 * x / w) * size[0];
                        let y = (0.5 - 0.5 * y / w) * size[1];
                        let at = [x.round() as i32, y.round() as i32];
                        let found = ground_at((&projection, &view), size, at, level).unwrap();
                        assert_eq!(found.map(f64::floor), tile.map(f64::floor), "{size:?} {zoom}");
                        many += 1;
                    }
                }
            }
        }
        assert!(many > 10_000, "{many}");
    }

    #[test]
    fn a_small_pull_is_none() {
        let corners = [[0.0, 0.0, 0.0], [2.0, 5.0, 3.0]];
        let mut own = Pulling::new(1, [0.0; 2], corners.iter()).expect("it has corners");
        own.goes([0.2, -0.1]);
        assert_eq!(own.ended(), None);
        own.goes([0.2, -1.0]);
        assert_eq!(own.ended(), Some([0.2, -1.0]));
        assert_eq!(own.lines().1[0], [0.2, ABOVE, -1.0]);
    }
}
