//! The open burning hole, for what is found on the model: slice_hole.Hole in Python.
use anno_effects::shape::Way;
use anno_render::matrix::dot;

use super::edge::{Burn, ragged};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hole {
    pub centre: Way,
    pub radius: f64,
    pub burn: Burn,
}

pub fn minus(a: Way, b: Way) -> Way {
    [0, 1, 2].map(|axis| a[axis] - b[axis])
}

pub fn distance(a: Way, b: Way) -> f64 {
    dot(minus(a, b), minus(a, b)).sqrt()
}

impl Hole {
    /// Whether *point* burns away; quicker than `burnt_away`, which most need not ask.
    pub fn is_gone(&self, point: Way) -> bool {
        let away = distance(point, self.centre) - self.radius;
        let own = &self.burn;
        if away.abs() >= own.ragged {
            return away <= 0.0;
        }
        away + ragged(point, own.cell) * own.ragged <= 0.0
    }

    /// The shares of the way from *a* to *b* at which the skin of the ball is.
    pub fn crossings(&self, a: Way, b: Way) -> Vec<f64> {
        let (way, start) = (minus(b, a), minus(a, self.centre));
        let (square, half) = (dot(way, way), dot(way, start));
        let under = half * half - square * (dot(start, start) - self.radius * self.radius);
        if square == 0.0 || under <= 0.0 {
            return Vec::new();
        }
        let root = under.sqrt();
        let both = [(-half - root) / square, (-half + root) / square];
        both.into_iter().filter(|share| (0.0..1.0).contains(share) && *share > 0.0).collect()
    }

    /// How far *point* is outside its ragged edge.
    pub fn burnt_away(&self, point: Way) -> f64 {
        let away = distance(point, self.centre) - self.radius;
        let own = &self.burn;
        if own.ragged > 0.0 && away.abs() < own.ragged + own.charred {
            return away + ragged(point, own.cell) * own.ragged;
        }
        away
    }
}
