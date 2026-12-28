//! The strip of a piece of a rope, which faces the camera.
use anno_files::cloth::ropes::Ropes;

use crate::solver::{Point, add, cross, dot, sub, times};

/// The corners of a strip in the order of its two triangles; the first two are at its start.
pub const ORDER: [u32; 6] = [0, 1, 2, 2, 1, 3];

/// What the camera has to do with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub eye: Point,
    /// Half of what it sees upwards, as a tangent, and how many pixels high the picture is.
    pub half: f64,
    pub high: f64,
}

fn unit(own: Point) -> Point {
    let long = dot(own, own).sqrt();
    if long > 0.0 { times(own, 1.0 / long) } else { [0.0; 3] }
}

/// Place and normal of the four corners between *start* and *end*.
pub fn strip(start: Point, end: Point, look: &Look, rules: &Ropes) -> [(Point, Point); 4] {
    let along = sub(end, start);
    let way = unit(along);
    let far = sub(start, look.eye);
    let pixel = dot(far, far).sqrt() * look.half / look.high;
    let thick = rules.width * (pixel + (rules.size - pixel) * rules.share);
    let up = cross(times(look.eye, -1.0), way);
    let towards = cross(up, way);
    let normal = |side: f64| {
        let own = times(up, side);
        unit(add(towards, times(sub(own, towards), rules.round)))
    };
    let corner = |at: Point, stretch: f64, side: f64| {
        let across = unit(cross(sub(look.eye, at), along));
        let away = add(times(across, side), times(way, stretch));
        (add(at, times(away, thick)), normal(side))
    };
    let longer = rules.longer;
    [
        corner(start, -longer, 1.0),
        corner(start, -longer, -1.0),
        corner(end, longer, 1.0),
        corner(end, longer, -1.0),
    ]
}
