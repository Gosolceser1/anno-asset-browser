//! Banners that both games draw as stiff shapes with a small ripple flap when the blast of a show hits them or its
//! storm blows, and calm down again. The twin of app/banner_flaps.py; how they move: `banner_flaps` in scene.vert.
//!
//! A look of the viewer, not something of the games: without a show nothing here moves anything. Real cloth is in
//! `cloth`. What flaps is what the game itself lets ripple and what hangs: thin, upright and in one piece.
use std::collections::HashMap;

use anno_render::scene::{Settings, Value};

use crate::swaying::Gale;

/// Of its height: thicker than that is no sheet that hangs.
const THIN: f64 = 0.3;
/// So much of it looks the same way: it hangs against a wall.
const ONE_SIDE: f64 = 0.9;
/// So many blows the shaders have room for.
const MOST: usize = 8;

/// How something hangs, in the space of the game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    /// x and z of its middle.
    pub place: [f64; 2],
    /// x and z of the way across it, one long; away from the wall if there is one.
    pub way: [f64; 2],
    pub walled: bool,
    pub top: f64,
    pub long: f64,
}

impl Sheet {
    /// How far down that height is, 0 to 1.
    pub fn share(&self, y: f64) -> f64 {
        ((self.top - y) / self.long).clamp(0.0, 1.0)
    }
}

/// What hangs in a mesh, by its vertices. *corners*: three of them for each triangle; *place*, *normal*: of a vertex.
pub fn sheets(
    corners: &[u32],
    place: impl Fn(u32) -> [f64; 3],
    normal: impl Fn(u32) -> [f64; 3],
) -> HashMap<u32, Sheet> {
    let mut found = HashMap::new();
    for part in parts(corners, &place) {
        let points: Vec<_> = part.iter().map(|&own| place(own)).collect();
        let normals: Vec<_> = part.iter().map(|&own| normal(own)).collect();
        if let Some(sheet) = sheet(&points, &normals) {
            found.extend(part.into_iter().map(|own| (own, sheet)));
        }
    }
    found
}

/// Some vertices and the box around them.
struct Boxed {
    low: [f64; 3],
    high: [f64; 3],
    part: Vec<u32>,
}

/// The vertices that hang together: joined by triangles, at one place, or with boxes that reach into each other (a
/// fringe, the back of a sheet).
fn parts(corners: &[u32], place: impl Fn(u32) -> [f64; 3]) -> Vec<Vec<u32>> {
    // Every vertex once, in the order of the triangles, with the first one that is at its place.
    let (mut firsts, mut own, mut order) = (HashMap::new(), HashMap::new(), Vec::new());
    for &vertex in corners {
        own.entry(vertex).or_insert_with(|| {
            let key = place(vertex).map(|own| (own * 1e4).round_ties_even() as i64);
            let next = firsts.len();
            let first = *firsts.entry(key).or_insert(next);
            order.push((vertex, first));
            first
        });
    }
    let mut above: Vec<usize> = (0..firsts.len()).collect();
    for triangle in corners.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|vertex| root(&mut above, own[&vertex]));
        above[b] = a;
        let c = root(&mut above, c);
        above[c] = root(&mut above, a);
    }
    let (mut groups, mut numbers) = (Vec::<Boxed>::new(), HashMap::new());
    for (vertex, first) in order {
        let point = place(vertex);
        let number = *numbers.entry(root(&mut above, first)).or_insert_with(|| {
            groups.push(Boxed { low: point, high: point, part: Vec::new() });
            groups.len() - 1
        });
        groups[number].takes(&Boxed { low: point, high: point, part: vec![vertex] });
    }
    touching(groups)
}

fn root(above: &mut [usize], mut one: usize) -> usize {
    while above[one] != one {
        above[one] = above[above[one]];
        one = above[one];
    }
    one
}

impl Boxed {
    fn takes(&mut self, other: &Self) {
        for axis in 0..3 {
            self.low[axis] = self.low[axis].min(other.low[axis]);
            self.high[axis] = self.high[axis].max(other.high[axis]);
        }
        self.part.extend(&other.part);
    }
}

fn touching(mut boxes: Vec<Boxed>) -> Vec<Vec<u32>> {
    boxes.sort_by(|one, two| one.low[0].total_cmp(&two.low[0]));
    let (mut done, mut still) = (Vec::new(), Vec::<Boxed>::new());
    for mut next in boxes {
        let mut apart = Vec::new();
        for other in still {
            let meets = |axis: usize| {
                other.low[axis] <= next.high[axis] && next.low[axis] <= other.high[axis]
            };
            if other.high[0] < next.low[0] {
                done.push(other.part);
            } else if meets(1) && meets(2) {
                next.takes(&other);
            } else {
                apart.push(other);
            }
        }
        apart.push(next);
        still = apart;
    }
    done.extend(still.into_iter().map(|own| own.part));
    done
}

/// None: it is no sheet or does not hang.
fn sheet(points: &[[f64; 3]], normals: &[[f64; 3]]) -> Option<Sheet> {
    let top = points.iter().map(|own| own[1]).fold(f64::NEG_INFINITY, f64::max);
    let low = points.iter().map(|own| own[1]).fold(f64::INFINITY, f64::min);
    let long = top - low;
    if long <= 0.0 {
        return None;
    }
    let many = points.len() as f64;
    let place = [0, 2].map(|axis| points.iter().map(|own| own[axis]).sum::<f64>() / many);
    let away: Vec<_> = points.iter().map(|own| [own[0] - place[0], own[2] - place[1]]).collect();
    let sum = |one: usize, two: usize| away.iter().map(|own| own[one] * own[two]).sum::<f64>();
    // Its width; across that it is thin.
    let along = 0.5 * (2.0 * sum(0, 1)).atan2(sum(0, 0) - sum(1, 1));
    let [mut x, mut z] = [-along.sin(), along.cos()];
    let across = away.iter().map(|own| own[0] * x + own[1] * z);
    let thick =
        across.clone().fold(f64::NEG_INFINITY, f64::max) - across.fold(f64::INFINITY, f64::min);
    if thick > THIN * long {
        return None;
    }
    let looks = normals.iter().map(|own| own[0] * x + own[2] * z);
    let seen: f64 = looks.clone().map(f64::abs).sum();
    let side = if seen > 1e-6 { looks.sum::<f64>() / seen } else { 0.0 };
    let walled = side.abs() > ONE_SIDE;
    // Two sides of one banner must agree which way is which.
    if if walled { side < 0.0 } else { 0.8 * x + 0.6 * z < 0.0 } {
        (x, z) = (-x, -z);
    }
    Some(Sheet { place, way: [x, z], walled, top, long })
}

/// For the shaders: the *flaps* (`Air::flaps`) around a model of that *size*; *side*: -1 where their x is the other way
/// round.
pub fn settings(flaps: &[[f64; 4]], size: f64, side: f64, gale: Option<Gale>) -> Settings {
    let rows = flaps.iter().flat_map(|&[x, z, gone, strong]| [side * x, z, gone, strong]);
    let mut rows: Vec<f32> = rows.map(|own| own as f32).collect();
    rows.resize(4 * MOST, 0.0);
    let ([x, z], share) = gale.map_or(([0.0; 2], 0.0), |own| (own.way, own.share));
    vec![
        ("u_flap_count".into(), Value::Ints(1, vec![flaps.len().min(MOST) as i32])),
        ("u_flaps".into(), Value::Floats(4, rows)),
        ("u_flap_size".into(), Value::Floats(1, vec![size as f32])),
        ("u_flap_storm".into(), Value::Floats(3, [x, z, share].map(|own| own as f32).to_vec())),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A square that hangs in the plane of x and y, and one that lies.
    #[test]
    fn what_hangs_is_found() {
        let places = [[0., 0., 5.], [1., 0., 5.], [1., 2., 5.], [0., 2., 5.]];
        let hangs = sheets(&[0, 1, 2, 0, 2, 3], |own| places[own as usize], |_| [0.0, 0.0, -1.0]);
        let own = hangs[&0];
        assert_eq!((hangs.len(), own.walled, own.place), (4, true, [0.5, 5.0]));
        assert!((own.way[1] + 1.0).abs() < 1e-12 && own.share(0.5) == 0.75);
        let lies = |own: u32| [places[own as usize][0], 0.0, places[own as usize][1]];
        assert!(sheets(&[0, 1, 2, 0, 2, 3], lies, |_| [0.0, 1.0, 0.0]).is_empty());
    }
}
