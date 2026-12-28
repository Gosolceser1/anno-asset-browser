//! An object drawn very small by the processor, before anything of it is on the screen: how much
//! there is to see of it from each side.
use std::collections::HashMap;

use anno_effects::shape::Way;
use anno_render::matrix::dot;
use anno_render::unpacked::Pixels;

use crate::model::Model;

const SIDE: usize = 128; // dots
const HALF: f64 = SIDE as f64 / 2.0;
const TEXTURE: u32 = 128; // a side of the textures' copies: the whole object has no more dots
const GAMMA: f64 = 2.2;
const ROOM: f64 = 1.05; // so much larger than the object the picture is
const DEEP: f64 = 3.0; // dots that one thing stands before another when that makes an edge

pub struct Small<'a> {
    model: &'a Model,
    /// Which triangles are drawn.
    drawn: Vec<bool>,
    /// Where the triangles of a material begin, and which it is.
    materials: Vec<(usize, usize)>,
    /// Of each material the number of its texture and its tint.
    looks: Vec<(Option<usize>, [f64; 3])>,
    textures: Vec<Option<Pixels>>,
    middle: Way,
    /// Dots a metre.
    scale: f64,
}

/// What there is to see from one side.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sight {
    /// How much the colours of neighbours differ, all together.
    pub colors: f64,
    /// How many neighbours have an edge between them.
    pub edges: f64,
}

impl<'a> Small<'a> {
    /// Without the triangles that are not *drawn*, or with all if there are no others.
    pub fn new(model: &'a Model, mut drawn: Vec<bool>) -> Self {
        if !drawn.contains(&true) {
            drawn.fill(true);
        }
        let mut materials: Vec<(usize, usize)> =
            model.blocks.iter().map(|own| (own.corners.start as usize / 3, own.material)).collect();
        materials.sort_unstable();
        let (mut numbers, mut textures) = (HashMap::new(), Vec::new());
        let looks = model.looks.iter().map(|look| {
            let texture = look.diffuse.as_deref().map(|name| {
                *numbers.entry(name).or_insert_with(|| {
                    let file = model.pictures.get(name);
                    textures.push(file.and_then(|own| Pixels::read(own, TEXTURE)));
                    textures.len() - 1
                })
            });
            (texture, look.color.map(|own| f64::from(own).max(0.0).powf(1.0 / GAMMA)))
        });
        let looks = looks.collect();
        let mut own =
            Self { model, drawn, materials, looks, textures, middle: [0.0; 3], scale: 1.0 };
        let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for triangle in own.triangles() {
            for point in own.points(triangle) {
                low = std::array::from_fn(|axis| low[axis].min(point[axis]));
                high = std::array::from_fn(|axis| high[axis].max(point[axis]));
            }
        }
        let half: Way = std::array::from_fn(|axis| 0.5 * (high[axis] - low[axis]));
        own.middle = std::array::from_fn(|axis| 0.5 * (low[axis] + high[axis]));
        own.scale = HALF / (ROOM * half[0].hypot(half[2]).max(half[1]).max(1e-6));
        own
    }

    fn triangles(&self) -> impl Iterator<Item = usize> {
        (0..self.drawn.len()).filter(|&triangle| self.drawn[triangle])
    }

    fn points(&self, triangle: usize) -> [Way; 3] {
        let model = self.model;
        let (from, each) =
            if model.rest.is_empty() { (&model.numbers, model.each) } else { (&model.rest, 3) };
        [0, 1, 2].map(|corner| {
            let at = model.first_like[3 * triangle + corner] as usize * each;
            [0, 1, 2].map(|axis| f64::from(from[at + axis]))
        })
    }

    /// The one colour of a triangle, without any light: that in the middle of its texture.
    fn color(&self, triangle: usize) -> [f64; 3] {
        let after = self.materials.partition_point(|own| own.0 <= triangle);
        let (texture, tint) = self.looks[self.materials[after - 1].1];
        let Some(texture) = texture.and_then(|own| self.textures[own].as_ref()) else {
            return tint;
        };
        let (numbers, each) = (&self.model.numbers, self.model.each);
        let corners = &self.model.first_like[3 * triangle..3 * triangle + 3];
        let middle = [3, 4].map(|axis| {
            corners.iter().map(|&own| f64::from(numbers[own as usize * each + axis])).sum::<f64>()
                / 3.0
        });
        let seen = texture.at(middle);
        std::array::from_fn(|at| f64::from(seen[at]) / 255.0 * tint[at])
    }

    /// From a camera with that *yaw* and *pitch*.
    pub fn seen(&self, yaw: f64, pitch: f64) -> Sight {
        let (of, near) = self.dots(yaw, pitch);
        let colors: Vec<_> = of.iter().map(|own| own.map(|own| self.color(own))).collect();
        let mut found = Sight::default();
        for at in 0..SIDE * SIDE {
            let Some(own) = colors[at] else { continue };
            let right = (at % SIDE + 1 < SIDE).then_some(at + 1);
            for other in [right, Some(at + SIDE)].into_iter().flatten() {
                let Some(Some(next)) = colors.get(other) else { continue };
                found.colors += (0..3).map(|one| (own[one] - next[one]).abs()).sum::<f64>() / 3.0;
                found.edges += f64::from(u8::from((near[at] - near[other]).abs() > DEEP));
            }
        }
        found
    }

    /// Of each dot the triangle that one sees there, and how near that is, in dots.
    fn dots(&self, yaw: f64, pitch: f64) -> (Vec<Option<usize>>, Vec<f64>) {
        let ((spin, turn), (tilt, lean)) = (yaw.sin_cos(), pitch.sin_cos());
        let ways = [
            [turn, 0.0, -spin],
            [-spin * tilt, lean, -turn * tilt],
            [spin * lean, tilt, turn * lean],
        ];
        let (mut near, mut of) = (vec![f64::NEG_INFINITY; SIDE * SIDE], vec![None; SIDE * SIDE]);
        for triangle in self.triangles() {
            let own = self.points(triangle).map(|own| {
                let way = std::array::from_fn(|axis| (own[axis] - self.middle[axis]) * self.scale);
                [HALF + dot(way, ways[0]), HALF - dot(way, ways[1]), dot(way, ways[2])]
            });
            let mut put = |x: usize, y: usize, z: f64| {
                let at = y * SIDE + x;
                if z > near[at] {
                    (near[at], of[at]) = (z, Some(triangle));
                }
            };
            // Its middle always counts, however small it is.
            let [x, y, z]: Way =
                std::array::from_fn(|at| (own[0][at] + own[1][at] + own[2][at]) / 3.0);
            let is_inside = |own: f64| own >= 0.0 && own < SIDE as f64;
            if is_inside(x) && is_inside(y) {
                put(x as usize, y as usize, z);
            }
            let ends = |axis: usize| {
                let [a, b, c] = own.map(|own| own[axis]);
                (a.min(b).min(c), a.max(b).max(c))
            };
            let ((left, right), (top, low)) = (ends(0), ends(1));
            let is_dot = right - left < 0.5 && low - top < 0.5;
            if is_dot || right < 0.0 || low < 0.0 || left >= SIDE as f64 || top >= SIDE as f64 {
                continue;
            }
            let bounded = |own: f64| (own.max(0.0) as usize).min(SIDE - 1);
            for y in bounded(top)..=bounded(low) {
                for x in bounded(left)..=bounded(right) {
                    if let Some([a, b, c]) = shares(&own, x, y) {
                        put(x, y, own[0][2] * a + own[1][2] * b + own[2][2] * c);
                    }
                }
            }
        }
        (of, near)
    }
}

/// How much each corner of a triangle counts in the middle of a dot; None: that is beside it.
fn shares([a, b, c]: &[Way; 3], x: usize, y: usize) -> Option<[f64; 3]> {
    let whole = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    if whole.abs() < 1e-9 {
        return None;
    }
    let (x, y) = (x as f64 + 0.5 - a[0], y as f64 + 0.5 - a[1]);
    let second = (x * (c[1] - a[1]) - y * (c[0] - a[0])) / whole;
    let third = ((b[0] - a[0]) * y - (b[1] - a[1]) * x) / whole;
    let first = 1.0 - second - third;
    (first >= 0.0 && second >= 0.0 && third >= 0.0).then_some([first, second, third])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dot_is_in_a_triangle_or_beside_it() {
        let own = [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [0.0, 4.0, 0.0]];
        let shown = shares(&own, 0, 0).unwrap();
        assert!(
            (shown[1] - 0.125).abs() < 1e-12 && (shown.iter().sum::<f64>() - 1.0).abs() < 1e-12
        );
        assert!(shares(&own, 3, 3).is_none());
        assert!(shares(&[own[0]; 3], 0, 0).is_none());
    }
}
