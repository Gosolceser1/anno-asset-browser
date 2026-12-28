//! The exploded view: where each part of a model goes when it opens, and how it gets there.
pub mod fronts;
pub mod landings;
pub mod layers;
pub mod plan;
pub mod spread;
pub mod trays;

/// One of two or more ways is as good as none.
const NEAR: f64 = 1e-6;
const STILL: [f64; 3] = [0.0; 3];
const UP: [f64; 3] = [0.0, 1.0, 0.0];
