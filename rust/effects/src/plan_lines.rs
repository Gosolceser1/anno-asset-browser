//! The lines along the edges of a planned building, as both games find them in its triangles:
//! corners that lie together and look the same way are one, and an edge is drawn when it does not
//! have exactly two triangles or when those two stand at an angle to each other. Anno 1800:
//! 0x141e39d00, 0x141e39480; Anno 117: 0x142509f10, 0x142509090.
use std::collections::HashMap;

type Point = [f32; 3];

/// What the game takes for one corner, and for an edge.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    /// The square of how far apart corners are at most that are one, and the least cosine
    /// between their normals.
    pub near: f32,
    pub alike: f32,
    /// The largest angle between two triangles without a line, in radians.
    pub angle: f32,
}

/// The size of the boxes in which corners are looked for. Any that is larger than `Rules::near`
/// finds the same.
const BOX: f32 = 0.05;

fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn minus(a: Point, b: Point) -> Point {
    [0, 1, 2].map(|axis| a[axis] - b[axis])
}

/// The unit normal of a triangle; None: it has no area.
fn normal([a, b, c]: [Point; 3]) -> Option<Point> {
    let (u, v) = (minus(b, a), minus(c, a));
    let own = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let long = dot(own, own).sqrt();
    (long > 0.0).then(|| own.map(|part| part / long))
}

/// For each corner the number of the first one that it is one with, its own when there is none.
fn joined(corners: &[(Point, Point)], rules: &Rules) -> Vec<u32> {
    let reach = rules.near.sqrt();
    let mut boxes: HashMap<[i32; 3], Vec<u32>> = HashMap::with_capacity(corners.len());
    let mut found = Vec::with_capacity(corners.len());
    for (number, &(place, looks)) in corners.iter().enumerate() {
        let at = |away: f32| place.map(|own| ((own + away) / BOX).floor() as i32);
        let (low, own, high) = (at(-reach), at(0.0), at(reach));
        let mut first = number as u32;
        for x in low[0]..=high[0] {
            for y in low[1]..=high[1] {
                for z in low[2]..=high[2] {
                    let there = boxes.get(&[x, y, z]).into_iter().flatten();
                    let is_one = |&&other: &&u32| {
                        let (at, way) = corners[other as usize];
                        let between = minus(place, at);
                        dot(between, between) <= rules.near && dot(looks, way) >= rules.alike
                    };
                    // They are in the order of their numbers.
                    first = there
                        .take_while(|&&own| own < first)
                        .find(is_one)
                        .map_or(first, |&own| own);
                }
            }
        }
        found.push(first);
        boxes.entry(own).or_default().push(number as u32);
    }
    found
}

/// Both ends of each line of one part. *corners*: place and normal; *list*: three for each
/// triangle.
pub fn lines(corners: &[(Point, Point)], list: &[u32], rules: &Rules) -> Vec<[Point; 2]> {
    let one = joined(corners, rules);
    let place = |own: u32| corners[own as usize].0;
    let mut edges: HashMap<[u32; 2], (u32, [Point; 2])> = HashMap::with_capacity(list.len());
    let mut order = Vec::new();
    for three in list.as_chunks::<3>().0 {
        let own = [0, 1, 2].map(|at| one[three[at] as usize]);
        let Some(looks) = normal(own.map(place)) else { continue };
        for (a, b) in [(own[0], own[1]), (own[1], own[2]), (own[2], own[0])] {
            let key = [a.min(b), a.max(b)];
            let (count, ways) = edges.entry(key).or_insert_with(|| {
                order.push(key);
                (0, [[0.0; 3]; 2])
            });
            if *count < 2 {
                ways[*count as usize] = looks;
            }
            *count += 1;
        }
    }
    let least = rules.angle.cos();
    let is_drawn = |key: &[u32; 2]| {
        let (count, [a, b]) = edges[key];
        count != 2 || dot(a, b) < least
    };
    order.into_iter().filter(is_drawn).map(|own| own.map(place)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULES: Rules = Rules { near: 4e-6, alike: 0.95, angle: std::f32::consts::FRAC_PI_3 };

    /// Two triangles of a square, and a third one that goes on from it with that slope.
    fn bent(up: f32, normals: [Point; 2]) -> (Vec<(Point, Point)>, Vec<u32>) {
        let [flat, other] = normals;
        let mut corners: Vec<_> = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0]]
            .into_iter()
            .chain([[0.0, 0.0005, 0.0], [1.0, 0.0, 1.0], [0.0, 0.0, 1.0]])
            .map(|own| (own, flat))
            .collect();
        corners.extend([[1.0, 0.0, 0.0], [2.0, up, 0.0], [1.0, 0.0, 1.0]].map(|own| (own, other)));
        (corners, (0..9).collect())
    }

    #[test]
    fn a_flat_square_has_no_line_across_and_a_slight_bend_none() {
        let up = [0.0, 1.0, 0.0];
        let (corners, list) = bent(0.2, [up, up]);
        // The two sides of the square and its end, and two of the triangle.
        assert_eq!(lines(&corners, &list, &RULES).len(), 5);
        let (corners, list) = bent(5.0, [up, up]);
        assert_eq!(lines(&corners, &list, &RULES).len(), 6);
    }

    #[test]
    fn corners_that_look_another_way_are_not_one() {
        let (corners, list) = bent(5.0, [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0]]);
        // The edge between them is there twice, once for each side.
        assert_eq!(lines(&corners, &list, &RULES).len(), 7);
    }

    #[test]
    fn a_triangle_without_area_has_no_edges() {
        let corners =
            [[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]].map(|own| (own, [0.0, 1.0, 0.0]));
        assert!(lines(&corners, &[0, 1, 2], &RULES).is_empty());
    }
}
