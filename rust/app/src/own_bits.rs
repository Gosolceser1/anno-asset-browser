//! Bits of the building itself: flat pieces of its own walls and tiles of its own roof, with a
//! patch of its own picture on them. What of the games' debris fits every house is grey stone and
//! bare wood; these have the colour and the bricks of what broke. The viewer's own.
use anno_effects::chips::Kind;
use anno_effects::shape::{Way, length, minus};
use anno_files::material::{Alpha, Material};
use anno_render::scene::Block;
use anno_render::unpacked::{Pixels, as_file};

use crate::figure::EACH;
use crate::model::{Model, plain};
use crate::pieces::Pieces;
use crate::rubble::{Off, Rubble};

const LOOKS: usize = 3; // of so many materials, those with the largest walls,
const EACH_LOOK: usize = 3; // so many different ones
const SIDE: usize = 64; // pixels of a patch
const WIDE: f64 = 0.024; // of the diagonal: so much of a wall is on one
const PIXELS: u32 = 1024; // a side of the picture that they are taken from
const ROOF: [f64; 2] = [0.3, 0.95]; // how much what is tiled looks up
const NAME: &str = "the building's own bits";

/// The outlines of a bit, in shares of its patch, and how thick it is.
const BROKEN: [(&[[f64; 2]], f64); 3] = [
    (&[[0.0, 0.2], [0.55, 0.0], [1.0, 0.3], [0.8, 0.85], [0.25, 0.8]], 0.26),
    (&[[0.1, 0.1], [0.9, 0.05], [1.0, 0.6], [0.45, 0.95], [0.0, 0.65]], 0.34),
    (&[[0.0, 0.35], [0.4, 0.1], [1.0, 0.25], [0.7, 0.7]], 0.22),
];
const TILE: (&[[f64; 2]], f64) = (&[[0.05, 0.15], [0.95, 0.15], [0.95, 0.85], [0.05, 0.85]], 0.09);

/// Where one patch is on its picture: its middle, and the ways along its two sides.
struct Cut {
    look: usize,
    file: usize,
    is_tile: bool,
    middle: [f64; 2],
    sides: [[f64; 2]; 2],
}

/// What is wanted of the model: the rest is done beside the drawing.
#[derive(Default)]
pub struct OwnBits {
    files: Vec<Vec<u8>>,
    /// The number of each material in the model, and its colour.
    looks: Vec<(usize, [f64; 3])>,
    all: Vec<Cut>,
}

fn cross(u: Way, v: Way) -> Way {
    [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
}

fn dot(u: Way, v: Way) -> f64 {
    u.iter().zip(v).map(|(a, b)| a * b).sum()
}

/// How far one goes on the picture for one unit level along a wall, and for one unit up it. *at*:
/// the places of the corners, *on*: those on the picture.
fn scaled([a, b, c]: [Way; 3], on: [[f64; 2]; 3]) -> Option<([[f64; 2]; 2], Way)> {
    let (u, v) = (minus(b, a), minus(c, a));
    let normal = cross(u, v);
    let long = length(normal);
    if long < 1e-9 {
        return None;
    }
    let normal = normal.map(|own| own / long);
    let level = match cross([0.0, 1.0, 0.0], normal) {
        way if length(way) > 1e-3 => way.map(|own| own / length(way)),
        _ => [1.0, 0.0, 0.0],
    };
    let up = cross(normal, level);
    let ways = [level, up].map(|way| {
        // way = s * u + t * v in the plane of the triangle.
        let [s, t] = [dot(cross(way, v), normal) / long, dot(cross(u, way), normal) / long];
        std::array::from_fn(|axis| {
            s * (on[1][axis] - on[0][axis]) + t * (on[2][axis] - on[0][axis])
        })
    });
    Some((ways, normal))
}

impl OwnBits {
    pub fn of(model: &Model, pieces: &Pieces) -> Self {
        let fits = |own: &Material| own.alpha == Alpha::Opaque && own.diffuse.is_some();
        let (from, each) =
            if model.rest.is_empty() { (&model.numbers, model.each) } else { (&model.rest, 3) };
        let corners = |triangle: usize| {
            [0, 1, 2].map(|corner| model.first_like[3 * triangle + corner] as usize)
        };
        let places = |triangle: usize| {
            corners(triangle).map(|own| {
                std::array::from_fn::<_, 3, _>(|axis| f64::from(from[own * each + axis]))
            })
        };
        // Of each material its area, and its largest triangles.
        let mut sums = vec![(0.0_f64, [(0.0_f64, 0_usize); EACH_LOOK]); model.looks.len()];
        for block in model.blocks.iter().filter(|own| fits(&model.looks[own.material])) {
            let own = &mut sums[block.material];
            for triangle in block.corners.start as usize / 3..block.corners.end as usize / 3 {
                let piece = pieces.split.piece_of[triangle] as usize;
                if piece >= pieces.blocks.len() || pieces.split.ground[piece] {
                    continue;
                }
                let [a, b, c] = places(triangle);
                let area = 0.5 * length(cross(minus(b, a), minus(c, a)));
                own.0 += area;
                let slot = &mut own.1[triangle / 2 % EACH_LOOK];
                if area > slot.0 {
                    *slot = (area, triangle);
                }
            }
        }
        let mut order: Vec<usize> = (0..sums.len()).filter(|&own| sums[own].0 > 0.0).collect();
        order.sort_by(|&a, &b| sums[b].0.total_cmp(&sums[a].0));
        let wide = WIDE * pieces.whole().diagonal();
        let mut found = Self::default();
        for look in order.into_iter().take(LOOKS) {
            let material = &model.looks[look];
            let Some(file) = material.diffuse.as_ref().and_then(|own| model.pictures.get(own))
            else {
                continue;
            };
            let file_number = found.files.len();
            for (_, triangle) in sums[look].1.into_iter().filter(|own| own.0 > 0.0) {
                let on = corners(triangle)
                    .map(|own| [3, 4].map(|at| f64::from(model.numbers[own * model.each + at])));
                let Some((ways, normal)) = scaled(places(triangle), on) else { continue };
                let middle =
                    std::array::from_fn(|axis| on.iter().map(|own| own[axis]).sum::<f64>() / 3.0);
                let sides = ways.map(|way: [f64; 2]| way.map(|own| own * wide));
                let is_tile = (ROOF[0]..ROOF[1]).contains(&normal[1]);
                let (look, file) = (found.looks.len(), file_number);
                found.all.push(Cut { look, file, is_tile, middle, sides });
            }
            found.files.push(file.to_vec());
            found.looks.push((look, material.color));
        }
        found
    }

    /// All patches beside each other as one picture, and which of them could be read.
    fn picture(&self) -> (Vec<u8>, Vec<bool>) {
        let read: Vec<Option<Pixels>> =
            self.files.iter().map(|own| Pixels::read(own, PIXELS)).collect();
        let across = SIDE * self.all.len();
        let mut pixels = vec![0; across * SIDE * 4];
        for (number, own) in self.all.iter().enumerate() {
            let Some(from) = &read[own.file] else { continue };
            for (row, column) in (0..SIDE).flat_map(|row| (0..SIDE).map(move |at| (row, at))) {
                let [x, y] = [column, row].map(|at| (at as f64 + 0.5) / SIDE as f64 - 0.5);
                let place = std::array::from_fn(|axis| {
                    own.middle[axis] + x * own.sides[0][axis] - y * own.sides[1][axis]
                });
                let [red, green, blue, _] = from.at(place);
                let to = 4 * (row * across + number * SIDE + column);
                pixels[to..to + 4].copy_from_slice(&[red, green, blue, 255]);
            }
        }
        let there = self.all.iter().map(|own| read[own.file].is_some()).collect();
        (as_file(across as u32, SIDE as u32, &pixels), there)
    }

    /// Put them to the kinds of the *rubble*.
    pub fn joins(self, rubble: &mut Rubble) {
        if self.all.is_empty() {
            return;
        }
        let (picture, there) = self.picture();
        rubble.pictures.insert(NAME.into(), std::sync::Arc::new(picture));
        let first = rubble.looks.len();
        for &(_, color) in &self.looks {
            rubble.looks.push(Material {
                diffuse: Some(NAME.into()),
                is_double_sided: true,
                ..plain(color)
            });
        }
        let many = self.all.len() as f64;
        for (number, own) in self.all.iter().enumerate().filter(|own| there[own.0]) {
            let (outline, thick) = if own.is_tile { TILE } else { BROKEN[number % BROKEN.len()] };
            let begins = rubble.first_like.len() as u32;
            for (place, [u, v], looks) in slab(outline, thick) {
                rubble.first_like.push((rubble.numbers.len() / EACH) as u32);
                rubble.numbers.extend(place.map(|own| own as f32));
                rubble.numbers.extend([((number as f64 + u) / many) as f32, v as f32]);
                rubble.numbers.extend(looks.map(|own| own as f32));
                rubble.numbers.extend([0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
            }
            let corners = begins..rubble.first_like.len() as u32;
            let material = first + own.look;
            let block = Block { material, corners, copies: None, middle: [0.0; 3] };
            rubble.blocks.push((rubble.kinds.len(), block));
            rubble.kinds.push(Kind { long: 1.0, middle: [0.0; 3], is_tile: own.is_tile });
            rubble.offs.push(Off::Own(self.looks[own.look].0));
        }
    }
}

/// The corners of a flat bit with that *outline*, three of each triangle: place, place on its
/// patch, and the way it looks.
fn slab(outline: &[[f64; 2]], thick: f64) -> Vec<(Way, [f64; 2], Way)> {
    let half = 0.5 * thick;
    let place = |[x, y]: [f64; 2], z: f64| [x - 0.5, 0.5 - y, z];
    // A little inside of the patch: its neighbour's colours stay out.
    let on = |own: [f64; 2]| own.map(|own| 0.5 + 0.94 * (own - 0.5));
    let mut found = Vec::new();
    for at in 2..outline.len() {
        for (z, order) in [(half, [0, at, at - 1]), (-half, [0, at - 1, at])] {
            let looks = [0.0, 0.0, z.signum()];
            found.extend(order.map(|own| (place(outline[own], z), on(outline[own]), looks)));
        }
    }
    for (at, &one) in outline.iter().enumerate() {
        let other = outline[(at + 1) % outline.len()];
        let [a, b, c, d] =
            [place(one, half), place(other, half), place(other, -half), place(one, -half)];
        let looks = cross(minus(c, b), minus(a, b));
        let long = length(looks).max(1e-12);
        let looks = looks.map(|own| own / long);
        // The broken edge has what is under the face of it, a few pixels wide.
        let inner = |own: [f64; 2]| on(own.map(|own| 0.5 + 0.8 * (own - 0.5)));
        let (one, other) = ((on(one), inner(one)), (on(other), inner(other)));
        let quad = [(a, one.0), (b, other.0), (c, other.1), (a, one.0), (c, other.1), (d, one.1)];
        found.extend(quad.map(|(place, on)| (place, on, looks)));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_patch_is_as_large_on_its_picture_as_on_its_wall() {
        // A wall 4 wide and 2 high, on which the picture lies once.
        let wall = [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 2.0, 0.0]];
        let ([level, up], normal) = scaled(wall, [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0]]).unwrap();
        assert_eq!(normal, [0.0, 0.0, 1.0]);
        let near = |own: [f64; 2], wanted: [f64; 2]| {
            assert!((own[0] - wanted[0]).abs() + (own[1] - wanted[1]).abs() < 1e-9, "{own:?}");
        };
        near(level, [0.25, 0.0]);
        near(up, [0.0, -0.5]);
        assert!(scaled([[0.0; 3]; 3], [[0.0; 2]; 3]).is_none());
    }

    #[test]
    fn all_sides_of_a_bit_look_outward() {
        for (outline, thick) in BROKEN.into_iter().chain([TILE]) {
            let all = slab(outline, thick);
            assert_eq!(all.len(), 6 * (outline.len() - 2) + 6 * outline.len());
            for own in all.as_chunks::<3>().0 {
                let [a, b, c] = [0, 1, 2].map(|at| own[at].0);
                let way = cross(minus(b, a), minus(c, a));
                assert!(dot(way, own[0].2) > 0.0, "it is wound as it looks");
                assert!(own.iter().all(|own| own.1.iter().all(|on| (0.0..=1.0).contains(on))));
                // The outline is around the middle.
                assert!(dot(a, own[0].2) > 0.0);
            }
        }
    }
}
