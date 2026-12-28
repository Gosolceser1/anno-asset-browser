//! How large somebody is drawn from where the camera is: the twin of app/unit_scale.py
//! (UnitScale.sized), which says where its rules come from, for each game its own.
use crate::matrix::{Matrix, product, scaling};

pub struct Eye {
    pub place: [f64; 3],
    pub factor: f64, // unit_scale.camera_factor
}

pub struct Size {
    pub is_117: bool,
    pub rule: [f64; 4], // start, end, and the squared distances where they begin
    pub world: Matrix,
    pub center: [f64; 3],
    pub extent: [f64; 3],
}

impl Size {
    /// *moved* (None: it stands as placed) followed by the sizing.
    pub fn sized(&self, eye: &Eye, moved: Option<Matrix>) -> Option<Matrix> {
        let world = moved.map_or(self.world, |matrix| product(&matrix, &self.world));
        let distance = self.distance_sq(eye, &world) * eye.factor * eye.factor;
        let size = self.scale(distance);
        if size == 1.0 {
            return moved;
        }
        let made = scaling(size, [world[12], world[13], world[14]]);
        Some(moved.map_or(made, |matrix| product(&made, &matrix)))
    }

    fn scale(&self, distance_sq: f64) -> f64 {
        let [start, end, start_sq, end_sq] = self.rule;
        if distance_sq <= end_sq {
            return end;
        }
        if distance_sq > start_sq {
            return start;
        }
        (distance_sq - end_sq) / (start_sq - end_sq) * (start - end) + end
    }

    /// To the upright box around it, as its game measures it.
    fn distance_sq(&self, eye: &Eye, world: &Matrix) -> f64 {
        let ([x, y, z], [a, b, c]) = (self.center, self.extent);
        let offset: [f64; 3] = std::array::from_fn(|i| {
            (eye.place[i] - (world[i] * x + world[4 + i] * y + world[8 + i] * z + world[12 + i]))
                .abs()
        });
        let reach: [f64; 3] = std::array::from_fn(|i| {
            world[i].abs() * a + world[4 + i].abs() * b + world[8 + i].abs() * c
        });
        let squares = |v: [f64; 3]| v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
        if self.is_117 {
            return squares(std::array::from_fn(|i| (offset[i] - reach[i]).max(0.0)));
        }
        (squares(offset) - squares(reach)).max(0.0)
    }
}
