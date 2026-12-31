//! One figure at many places, the audience of Anno 117: app/model_places.py. The figure is posed
//! once and the card draws it again at each place (model_base.fxh ApplyEntityTransformations:
//! bones, then the place, then the model's own matrix), so all copies of one move alike.
//! Each copy wears its own colours of the palettes of the figure (`Worn`).
use anno_files::audience::Row;
use anno_files::material::{Material, Worn};
use anno_files::parts::Part;
use anno_files::rdm;
use anno_render::gl::*;
use anno_render::matrix::{Matrix, Point, back, times};
use anno_render::scene::Block;
use anno_render::usual;

use crate::simpler;

const FIRST: usize = 2; // the number of the first place, as in scene.vert
const TEXELS: usize = 5; // of a place: three rows of its matrix, two colours
const IN_ROW: usize = 256;
const NUMBERS: usize = 4 * TEXELS;

/// Three rows of the matrix that puts what is posed in the picture there.
pub type Place = [f32; 12];

/// The places *rows* of a figure whose own matrix in the picture is *world*. None: it is flat.
pub fn places(rows: &[Row], world: &Matrix) -> Option<Vec<Place>> {
    let home = back(world)?;
    let one = |row: &Row| {
        // Its columns, as a matrix has them here.
        let mut own: Matrix = std::array::from_fn(|at| match at % 4 {
            3 => 0.0,
            axis => f64::from(row[axis * 4 + at / 4]),
        });
        own[15] = 1.0;
        let whole = times(&times(world, &own), &home);
        std::array::from_fn(|at| whole[at % 4 * 4 + at / 4] as f32)
    };
    Some(rows.iter().map(one).collect())
}

/// Half the size of the box around the *mesh* of a *part* at all its places: so large a crowd counts that is an object of
/// its own, for the game puts it into its list once (0x1425978cf, 0x1424c1ce0). None: the box of the mesh itself counts.
/// So it is with a crowd in a file that another one holds: its sequence plays, therefore the whole object is drawn
/// anew in each picture (0x1424cedcc, 0x14a4b032d), and then one figure counts (0x1424bca6b).
pub fn half(part: &Part, mesh: &rdm::Model) -> Option<Point> {
    if part.is_held || part.places.is_empty() {
        return None;
    }
    Some(half_around(&part.places, simpler::bounds(mesh)))
}

/// Half the size of the box around all that a box with those corners becomes at the places *rows*.
fn half_around(rows: &[Row], [low, high]: [Point; 2]) -> Point {
    // From where to where the box reaches along an axis at one place (0x14a199ed0).
    let reaches = |row: &Row, axis: usize| {
        let own = |at: usize| f64::from(row[4 * axis + at]);
        let ends = (0..3).map(|at| [own(at) * low[at], own(at) * high[at]]);
        ends.fold([own(3); 2], |[from, to], [a, b]| [from + a.min(b), to + a.max(b)])
    };
    std::array::from_fn(|axis| {
        let all = rows.iter().map(|row| reaches(row, axis));
        let none = [f64::INFINITY, f64::NEG_INFINITY];
        let [from, to] = all.fold(none, |[from, to], [a, b]| [from.min(a), to.max(b)]);
        (to - from) / 2.0
    })
}

/// Where *point* is at that *place*.
pub fn at(place: &Place, point: [f64; 3]) -> [f64; 3] {
    let own = place.map(f64::from);
    std::array::from_fn(|axis| {
        let [a, b, c, d] = [0, 1, 2, 3].map(|at| own[4 * axis + at]);
        a * point[0] + b * point[1] + c * point[2] + d
    })
}

/// What the card gets of each copy, for the *numbers* of the pieces or small things that they are.
/// Row 0 of `Moves` never moves, so the card counts them from 1, as for all other corners.
pub fn copies(numbers: &[usize]) -> Vec<[f32; 4]> {
    let one = |(at, &own): (usize, &usize)| [0.0, 0.0, (own + 1) as f32, (at + FIRST) as f32];
    numbers.iter().enumerate().map(one).collect()
}

impl Dyed {
    pub fn places(&self) -> &[Place] {
        &self.places
    }
}

/// Two colours of a copy, the last number of the first: it has some.
type Colors = [f32; 8];

/// The places as the card gets them.
pub struct Dyed {
    places: Vec<Place>,
    colors: Vec<Colors>,
}

impl Dyed {
    /// A figure has a palette for its skin and one for its clothes, and a place has room for one: a
    /// block with another one gets the places of the figure again, and their *numbers* too.
    pub fn new(
        places: &[Place],
        blocks: &mut [Block],
        numbers: &mut Vec<usize>,
        looks: &[Material],
    ) -> Self {
        let mut own = Self { places: places.to_vec(), colors: vec![[0.0; 8]; places.len()] };
        // The first of each run of places, the palette in it, and where it went.
        let mut known: Vec<(u32, &Worn, u32)> = Vec::new();
        for block in blocks {
            let worn = looks.get(block.material).and_then(|own| own.worn.as_ref());
            let (Some(range), Some(worn)) = (block.copies.clone(), worn) else { continue };
            let count = range.end - range.start;
            let seen = known.iter().find(|own| (own.0, own.1) == (range.start, worn));
            let start = seen.map(|own| own.2).unwrap_or_else(|| {
                let all = range.start as usize..range.end as usize;
                let is_free = known.iter().all(|own| own.0 != range.start);
                let start = if is_free { all.start } else { own.places.len() };
                if !is_free {
                    own.places.extend_from_slice(&places[all.clone()]);
                    own.colors.resize(own.places.len(), [0.0; 8]);
                    numbers.extend_from_within(all);
                }
                for (copy, into) in own.colors[start..][..count as usize].iter_mut().enumerate() {
                    let [[a, b, c], [d, e, f]] = worn.of(copy);
                    *into = [a, b, c, 1.0, d, e, f, 1.0];
                }
                known.push((range.start, worn, start as u32));
                start as u32
            });
            block.copies = Some(start..start + count);
        }
        own
    }
}

fn unit() -> u32 {
    usual::unit("u_places").unwrap_or_default()
}

/// All places on the card.
pub struct Table {
    texture: u32,
    /// glDeleteTextures.
    deletes: unsafe extern "system" fn(i32, *const u32),
}

impl Table {
    pub fn new(gl: &Gl, Dyed { places, colors }: &Dyed) -> Self {
        let mut own = Self { texture: 0, deletes: gl.glDeleteTextures };
        let high = places.len().div_ceil(IN_ROW);
        let mut found = vec![0.0_f32; high * IN_ROW * NUMBERS];
        for (into, (place, colors)) in
            found.as_chunks_mut::<NUMBERS>().0.iter_mut().zip(places.iter().zip(colors))
        {
            into[..12].copy_from_slice(place);
            into[12..].copy_from_slice(colors);
        }
        unsafe {
            (gl.glGenTextures)(1, &mut own.texture);
            (gl.glActiveTexture)(TEXTURE0 + unit());
            (gl.glBindTexture)(TEXTURE_2D, own.texture);
            for (what, how) in [(TEXTURE_MIN_FILTER, NEAREST), (TEXTURE_MAG_FILTER, NEAREST)] {
                (gl.glTexParameteri)(TEXTURE_2D, what, how);
            }
            let (wide, high, from) = ((IN_ROW * TEXELS) as i32, high as i32, found.as_ptr());
            (gl.glTexImage2D)(TEXTURE_2D, 0, RGBA32F, wide, high, 0, RGBA, FLOAT, from.cast());
            (gl.glActiveTexture)(TEXTURE0);
        }
        own
    }

    /// For the next picture: another model may have had the unit.
    pub fn bind(&self, gl: &Gl) {
        unsafe {
            (gl.glActiveTexture)(TEXTURE0 + unit());
            (gl.glBindTexture)(TEXTURE_2D, self.texture);
            (gl.glActiveTexture)(TEXTURE0);
        }
    }
}

impl Drop for Table {
    fn drop(&mut self) {
        unsafe { (self.deletes)(1, &self.texture) };
    }
}

#[cfg(test)]
mod tests {
    use anno_render::matrix::moved;

    use super::*;
    use std::sync::Arc;

    #[test]
    fn a_figure_with_two_palettes_has_its_places_twice() {
        let look = |own: f32| {
            let columns = Arc::new(vec![[[own; 3]; 2], [[own + 0.5; 3]; 2]]);
            Material { worn: Some(Worn { columns, number: 1 }), ..crate::model::plain([1.0; 3]) }
        };
        let looks = [look(0.0), look(0.25), crate::model::plain([1.0; 3])];
        let block =
            |material| Block { material, corners: 0..3, copies: Some(1..3), middle: [0.0; 3] };
        let mut blocks = [0, 1, 2, 1].map(block);
        let mut numbers = vec![7, 8, 9];
        let own = Dyed::new(&[[0.0; 12], [1.0; 12], [2.0; 12]], &mut blocks, &mut numbers, &looks);
        assert_eq!(blocks.map(|own| own.copies.unwrap()), [1..3, 3..5, 1..3, 3..5]);
        assert_eq!((numbers, own.places.len()), (vec![7, 8, 9, 8, 9], 5));
        let first: Vec<f32> = own.colors.iter().map(|own| own[0]).collect();
        assert_eq!(first, [0.0, 0.5, 0.0, 0.75, 0.25]);
    }

    #[test]
    fn a_crowd_reaches_from_its_first_figure_to_its_last() {
        // One at the start, one 10 m away that is turned a quarter round, one twice as large above the first.
        #[rustfmt::skip]
        let rows: [Row; 3] = [
            [1.0, 0.0, 0.0, 0.0,   0.0, 1.0, 0.0, 0.0,  0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0, 10.0,  0.0, 1.0, 0.0, 0.0,  -1.0, 0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0, 0.0,   0.0, 2.0, 0.0, 3.0,  0.0, 0.0, 2.0, 0.0],
        ];
        let figure = [[-0.5, 0.0, -0.25], [0.5, 2.0, 0.25]];
        assert_eq!(half_around(&rows[..1], figure), [0.5, 1.0, 0.25]);
        assert_eq!(half_around(&rows[1..2], figure), [0.25, 1.0, 0.5]);
        // x from -1 to 10.25, y from 0 to 7, z from -0.5 to 0.5.
        assert_eq!(half_around(&rows, figure), [5.625, 3.5, 0.5]);
    }

    #[test]
    fn a_copy_is_as_far_from_the_first_as_its_row_says() {
        // The figure's file puts it at x 10, turned a quarter round; the row says 2 along its x.
        #[rustfmt::skip]
        let world: Matrix = [0.0, 0.0, -1.0, 0.0,  0.0, 1.0, 0.0, 0.0,
                             1.0, 0.0, 0.0, 0.0,  10.0, 0.0, 0.0, 1.0];
        let mut row: Row = [0.0; 12];
        (row[0], row[5], row[10], row[3]) = (1.0, 1.0, 1.0, 2.0);
        let own = places(&[row], &world).unwrap();
        let [x, y, z, _] = moved(&world, [0.5, 0.0, 0.0]);
        let wanted = moved(&world, [2.5, 0.0, 0.0]);
        let found = at(&own[0], [x, y, z]);
        assert!((0..3).all(|axis| (found[axis] - wanted[axis]).abs() < 1e-6), "{found:?}");
        assert_eq!(copies(&[7]), [[0.0, 0.0, 8.0, 2.0]]);
    }
}
