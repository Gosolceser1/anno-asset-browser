//! Where the camera stands so that an object just fills the picture: the twin of app/framing.py
//! and of _fit in app/mesh_viewer.py. A camera shows what is near it larger, so the middle of an
//! object is not the middle of its picture.
use std::f64::consts::FRAC_PI_8;

use crate::camera::{Camera, DISTANCE};

const FILLED: f64 = 0.84; // the share of the picture that a framed object takes
const NEAREST: f64 = 6.0; // the zoom at most,
const FURTHEST: f64 = 0.05; // and at least
const LEAST: f64 = 0.001; // of a radius
const SMALLEST: f64 = 100.0; // pixels of a picture that is worth it
/// Of the depth. What lies in one slice is reckoned as its outermost point: that is wrong by less
/// than 1/4000 of the depth.
const SLICES: usize = 4096;

type Point = [f64; 3];

/// How far out something is on one side, and how near to the camera.
type Edge = (f64, f64);

pub struct Framing {
    middle: Point,
    radius: f64,
    /// To the right and up in the picture.
    ways: [Point; 2],
    /// Right, left, top, bottom.
    edges: [Vec<Edge>; 4],
}

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl Framing {
    /// Of those *points* for a camera with that *yaw* and *pitch*; None: there are none.
    pub fn new<'a>(
        points: impl Iterator<Item = &'a [f32; 3]> + Clone,
        [yaw, pitch]: [f64; 2],
    ) -> Option<Self> {
        let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for own in points.clone() {
            for axis in 0..3 {
                low[axis] = low[axis].min(f64::from(own[axis]));
                high[axis] = high[axis].max(f64::from(own[axis]));
            }
        }
        if low[0] > high[0] {
            return None;
        }
        let middle: Point = std::array::from_fn(|axis| 0.5 * (low[axis] + high[axis]));
        let sizes = [0, 1, 2].map(|axis| high[axis] - low[axis]);
        let radius = LEAST.max(0.5 * sizes.into_iter().fold(0.0, f64::max));
        let ((spin, turn), (tilt, lean)) = (yaw.sin_cos(), pitch.sin_cos());
        let ways = [[turn, 0.0, -spin], [-spin * tilt, lean, -turn * tilt]];
        let toward = [spin * lean, tilt, turn * lean];
        let reach: f64 = (0..3).map(|axis| 0.5 * sizes[axis] * toward[axis].abs()).sum();
        let slices = (SLICES - 1) as f64 / (2.0 * reach).max(LEAST);
        let mut outermost = vec![[(f64::NEG_INFINITY, 0.0); 4]; SLICES];
        for own in points {
            let own: Point = std::array::from_fn(|axis| f64::from(own[axis]) - middle[axis]);
            let ([x, y], near) = (ways.map(|way| dot(way, own)), dot(toward, own));
            let slice = ((near + reach) * slices).clamp(0.0, (SLICES - 1) as f64) as usize;
            for (edge, out) in outermost[slice].iter_mut().zip([x, -x, y, -y]) {
                if out > edge.0 {
                    *edge = (out, near);
                }
            }
        }
        // Only what is further out than all that is nearer to the camera can touch that edge.
        let edges = std::array::from_fn(|side| {
            let mut most = f64::NEG_INFINITY;
            let outer = outermost.iter().rev().map(|own| own[side]).filter(|own| {
                let is_out = own.0 > most;
                most = most.max(own.0);
                is_out
            });
            outer.collect()
        });
        Some(Self { middle, radius, ways, edges })
    }

    /// Right, up and the distance of the camera from the middle. *across*, *up*: how far the used
    /// part of the picture reaches at a distance of 1.
    fn view(&self, across: f64, up: f64) -> [f64; 3] {
        let most = |side: usize, share: f64| {
            let each = self.edges[side].iter().map(|(out, near)| out + share * near);
            each.fold(f64::NEG_INFINITY, f64::max)
        };
        let [right, left] = [0, 1].map(|side| most(side, across));
        let [top, bottom] = [2, 3].map(|side| most(side, up));
        let distance = ((right + left) / (2.0 * across)).max((top + bottom) / (2.0 * up));
        [0.5 * (right - left), 0.5 * (top - bottom), distance]
    }

    /// Let the *camera*, which looks that way, see all of it; false: its picture is too small.
    pub fn fills(&self, camera: &mut Camera) -> bool {
        let [wide, high] = camera.size;
        if wide <= SMALLEST || high <= SMALLEST {
            return false;
        }
        let up = FILLED * FRAC_PI_8.tan(); // half of the 45 degrees that it sees
        let [right, above, distance] = self.view(up * wide / high, up);
        let at = |axis: usize| {
            self.middle[axis] + right * self.ways[0][axis] + above * self.ways[1][axis]
        };
        camera.center = [0, 1, 2].map(at);
        camera.radius = self.radius;
        camera.zoom = (DISTANCE * self.radius / distance.max(1e-6)).clamp(FURTHEST, NEAREST);
        camera.pan = [0.0; 2];
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Event;

    #[test]
    fn what_is_framed_fills_its_share_of_the_picture() {
        // A long hall with a tower at one end.
        let mut points = Vec::new();
        for x in [-9.0_f32, 9.0] {
            for y in [0.0, 4.0] {
                points.extend([[x, y, -3.0], [x, y, 3.0]]);
            }
        }
        points.push([8.0, 15.0, 2.0]);
        let mut camera = Camera::new([0.0; 3], 1.0);
        camera.takes(Event::Size { wide: 1600, high: 900 });
        let own = Framing::new(points.iter(), [camera.yaw, camera.pitch]).expect("it has points");
        own.fills(&mut camera);
        let (projection, view) = camera.matrices();
        let both = crate::camera::times(&projection, &view);
        let seen = points.iter().map(|own| {
            let [x, y, z] = own.map(f64::from);
            let row =
                |at: usize| both[at] * x + both[4 + at] * y + both[8 + at] * z + both[12 + at];
            [row(0) / row(3), row(1) / row(3)]
        });
        let (mut low, mut high) = ([f64::MAX; 2], [f64::MIN; 2]);
        for own in seen {
            for axis in 0..2 {
                (low[axis], high[axis]) = (low[axis].min(own[axis]), high[axis].max(own[axis]));
            }
        }
        // What app/framing.py gives for these points: full from top to bottom, and across the room
        // is shared at the place of the camera, so that it is not the same in the picture.
        let python = ([-0.44986, -0.84], [0.36695, 0.84]);
        for axis in 0..2 {
            assert!((low[axis] - python.0[axis]).abs() < 1e-3, "{low:?}");
            assert!((high[axis] - python.1[axis]).abs() < 1e-3, "{high:?}");
        }
    }
}
