//! What turns, swings and bobs by itself: the twin of rdm_skin.motion_delta for links whose motion
//! depends on the clock alone. rdm_skin says where the rules come from; springs, alignment,
//! gates, switches and sizes keep a state or ask for more and stay with Python.
use std::f64::consts::PI;

use crate::matrix::{IDENTITY, Matrix, product};

type Turn = [f64; 4]; // x, y, z, w

/// The game's own numbers (rdm_skin._motion_constants) that a turn needs.
#[derive(Clone, Copy)]
pub struct Constants {
    pub two_pi: f64,
    pub half: f64,
    pub oscillation_scale: f64,
}

pub struct Link {
    pub world: Matrix, // where it stands still
    pub back: Matrix,  // and its inverse
    pub still: Turn,   // and its rotation
    pub offset: [f64; 3],
    pub offset_speed: f64,
    pub offset_turns: bool,
    pub axis: Option<[f64; 3]>, // of its turn, and
    pub angle: f64,             // the angle at rest (rdm_skin._turn)
    pub speed: f64,
    pub oscillation: f64,
}

fn after(a: Turn, b: Turn) -> Turn {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

fn whole(turn: Turn) -> Turn {
    let length = turn.iter().map(|value| value * value).sum::<f64>().sqrt();
    if length <= 0.0 { [0.0, 0.0, 0.0, 1.0] } else { turn.map(|value| value / length) }
}

fn about(axis: usize, angle: f64) -> Turn {
    let mut turn = [0.0, 0.0, 0.0, (angle / 2.0).cos()];
    turn[axis] = (angle / 2.0).sin();
    turn
}

fn turned(turn: Turn, v: [f64; 3]) -> [f64; 3] {
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    };
    let own = [turn[0], turn[1], turn[2]];
    let t = cross(own, v).map(|value| 2.0 * value);
    let c = cross(own, t);
    std::array::from_fn(|k| v[k] + turn[3] * t[k] + c[k])
}

/// rdm_skin.quat_to_matrix.
pub fn matrix_of(turn: Turn) -> Matrix {
    let length = turn.iter().map(|value| value * value).sum::<f64>().sqrt();
    if length <= 1e-8 {
        return IDENTITY;
    }
    let [x, y, z, w] = turn.map(|value| value / length);
    let (xx, yy, zz) = (x * x, y * y, z * z);
    let (xy, xz, yz, wx, wy, wz) = (x * y, x * z, y * z, w * x, w * y, w * z);
    [
        1.0 - 2.0 * (yy + zz),
        2.0 * (xy + wz),
        2.0 * (xz - wy),
        0.0,
        2.0 * (xy - wz),
        1.0 - 2.0 * (xx + zz),
        2.0 * (yz + wx),
        0.0,
        2.0 * (xz + wy),
        2.0 * (yz - wx),
        1.0 - 2.0 * (xx + yy),
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
    ]
}

impl Link {
    fn offset_at(&self, t: f64) -> [f64; 3] {
        let base = self.offset;
        if base == [0.0; 3] {
            return base;
        }
        let phase = (t * self.offset_speed) % (2.0 * PI);
        let (sin, cos) = (phase.sin(), phase.cos());
        let offset = [base[0] * sin, base[1] * cos, -base[2] * sin];
        if !self.offset_turns {
            return offset;
        }
        turned(after(about(1, -phase), after(about(0, -phase), about(2, -phase))), offset)
    }

    fn rotation_at(&self, t: f64, constants: &Constants) -> Option<Turn> {
        let axis = self.axis?;
        let phase = (t * self.angle * self.speed) % constants.two_pi;
        let angle = if self.oscillation != 0.0 {
            phase.sin() * self.oscillation * constants.oscillation_scale
        } else {
            phase
        };
        if angle == 0.0 {
            return None;
        }
        let (sin, cos) = ((-angle * constants.half).sin(), (angle * constants.half).cos());
        Some([axis[0] * sin, axis[1] * sin, axis[2] * sin, cos])
    }

    fn at(&self, t: f64, constants: &Constants) -> Matrix {
        let mut target = whole(self.still);
        if let Some(rotation) = self.rotation_at(t, constants) {
            target = whole(after(target, rotation));
        }
        let still = self.still;
        let own = whole(after([-still[0], -still[1], -still[2], still[3]], target));
        let turn = product(&product(&self.world, &matrix_of(own)), &self.back);
        let mut shift = IDENTITY;
        shift[12..15].copy_from_slice(&self.offset_at(t));
        product(&shift, &turn)
    }
}

/// What *chain* does *t* seconds in, seen from where the thing stands still.
pub fn delta(chain: &[Link], t: f64, constants: &Constants) -> Matrix {
    chain.iter().fold(IDENTITY, |moved, link| product(&moved, &link.at(t, constants)))
}
