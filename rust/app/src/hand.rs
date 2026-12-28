//! Moving a part of the open model with Shift and the left button (app/exploded_hand.py). It
//! follows the pointer in the plane that faces the camera, at the depth where it was taken. Let go
//! on the move, it glides on.
use std::time::Instant;

use anno_render::matrix::Point;

use crate::camera::Matrix;

const LATEST: f64 = 0.4; // how much of the speed is that of the last move
const HELD_STILL: f64 = 0.08; // seconds without a move: then it is put down, not pushed
const LEAST: f64 = 1.0e-3; // seconds between two moves

pub struct Hand {
    pub pieces: Vec<usize>,
    /// Where in the world it holds them.
    point: Point,
    at: [i32; 2],
    speed: Point,
    since: Instant,
}

impl Hand {
    pub fn new(pieces: Vec<usize>, point: Point, at: [i32; 2]) -> Self {
        Self { pieces, point, at, speed: [0.0; 3], since: Instant::now() }
    }

    /// The pointer is there now; how far that moves what it holds. *high*: the picture.
    pub fn goes(
        &mut self,
        to: [i32; 2],
        (projection, view): (&Matrix, &Matrix),
        high: f64,
    ) -> Point {
        let [right, down] = [0, 1].map(|axis| f64::from(to[axis] - self.at[axis]));
        let way = way_of((projection, view), self.point, [right, down], high);
        let seconds = self.since.elapsed().as_secs_f64().max(LEAST);
        for axis in 0..3 {
            self.speed[axis] += LATEST * (way[axis] / seconds - self.speed[axis]);
            self.point[axis] += way[axis];
        }
        (self.at, self.since) = (to, Instant::now());
        way
    }

    /// The speed at which it lets go; None: it was put down.
    pub fn throws(&self) -> Option<Point> {
        (self.since.elapsed().as_secs_f64() < HELD_STILL).then_some(self.speed)
    }
}

/// The way in the world that moves *point* by so many pixels to the *right* and *down* in a
/// picture so *high*.
fn way_of(
    (projection, view): (&Matrix, &Matrix),
    point: Point,
    [right, down]: [f64; 2],
    high: f64,
) -> Point {
    let depth = (0..3).map(|axis| view[2 + 4 * axis] * point[axis]).sum::<f64>() + view[14];
    // The fourth of the projected values: the depth, or 1 without perspective.
    let size = projection[11] * depth + projection[15];
    let pixel = 2.0 * size / (projection[5] * high.max(1.0));
    std::array::from_fn(|axis| (view[4 * axis] * right - view[1 + 4 * axis] * down) * pixel)
}

#[cfg(test)]
mod tests {
    use anno_render::matrix::{moved, times};

    use super::*;
    use crate::camera::Camera;

    /// What is held stays under the pointer, with and without perspective.
    #[test]
    fn it_stays_under_the_pointer() {
        for is_parallel in [false, true] {
            let mut camera = Camera::new([1.0, 2.0, 3.0], 10.0);
            (camera.size, camera.is_parallel) = ([800.0, 600.0], is_parallel);
            let (projection, view) = camera.matrices();
            let seen = |own: Point| {
                let [x, y, _, w] = moved(&times(&projection, &view), own);
                [400.0 * x / w, -300.0 * y / w]
            };
            let point = [2.0, 1.0, 4.0];
            let mut hand = Hand::new(vec![0], point, [100, 100]);
            let way = hand.goes([137, 81], (&projection, &view), 600.0);
            let to = seen(std::array::from_fn(|axis| point[axis] + way[axis]));
            let from = seen(point);
            assert!((to[0] - from[0] - 37.0).abs() < 1e-6, "{from:?} {to:?}");
            assert!((to[1] - from[1] + 19.0).abs() < 1e-6, "{from:?} {to:?}");
        }
    }
}
