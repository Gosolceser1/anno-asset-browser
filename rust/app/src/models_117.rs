//! Which models of an object of Anno 117 are left out from far away. A model is not asked for its own size as the other
//! parts are (0x1424ca5d7 passes by kind 2). It goes with the whole object, whose size is that of its largest part and
//! endless with a collision (0x1423506b0, 0x14abb6500), or when it covers too little of the picture (0x1424b60c0).
//!
//! What it covers is told by a ball where the mesh stands, not by the middle of its box, that reaches from the middle
//! of the box to a corner (0x142597921 to 0x1425979d8), as it is drawn now: it is made anew when the mesh moves, or grows
//! with its object (0x1424bd290). So also what moves is asked, and what somebody has.
//!
//! OPEN: a collision that stands only in a nested file is not seen here (2 of 19,444 files), and
//! lights and effects do not count for the size of the whole object, which matters only where
//! nothing in it is over 5 m.
use std::ops::Range;

use anno_files::cfg::Node;
use anno_files::game::{Game, Which};
use anno_files::least_area_117::LeastArea;
use anno_files::parts::Part;
use anno_files::rdm;
use anno_render::matrix::{Matrix, Point};

struct Ball {
    blocks: Range<usize>,
    /// Half the size of the box of the mesh, or of the one around a whole crowd (`places::half`).
    half: Point,
    /// Where it is in the space of the game, and how large.
    middle: Point,
    radius: f64,
    /// It is told where it is (`Models::stands`); else it stands still, and only grows with the object.
    moves: bool,
    is_out: bool,
}

impl Ball {
    fn stands(&mut self, world: &Matrix) {
        let long =
            |axis: usize| crate::simpler::length(std::array::from_fn(|at| world[4 * axis + at]));
        self.middle = [world[12], world[13], world[14]];
        self.radius =
            crate::simpler::length(std::array::from_fn(|axis| self.half[axis] * long(axis)));
    }
}

pub struct Models {
    rule: LeastArea,
    /// As large as the largest of its own parts, 0: it has none.
    whole: f64,
    all: Vec<Ball>,
}

/// From where the models are looked at.
pub struct Look<'a> {
    pub projection: &'a Matrix,
    pub view: &'a Matrix,
    /// -1: the picture has left and right the other way round.
    pub side: f64,
    /// How many dots it has.
    pub dots: f64,
    /// So many times as far away, to compare.
    pub farther: f64,
    /// How many times as large the object is drawn from there (`Figure::whole_size`).
    pub grown: f64,
    /// Whether the whole object is large enough.
    pub is_whole_seen: bool,
}

impl Models {
    /// A part of the object itself is so large; what somebody has is not one.
    pub fn counts(&mut self, size: f64) {
        self.whole = self.whole.max(size);
    }

    /// How large the whole object counts. Without a part that has a size it never goes as a whole. That is a guard of
    /// ours, no rule of the game: there each person is an object of its own, and lights and effects count (OPEN above).
    pub fn size(&self) -> f64 {
        if self.whole > 0.0 { self.whole } else { f64::INFINITY }
    }

    /// None: Anno 1800, or NOT FOUND, which is told.
    pub fn read(game: &Game, root: &Node) -> Option<Self> {
        if game.which != Which::Anno117 {
            return None;
        }
        let rule = LeastArea::read(game).inspect_err(|why| crate::journal::tells(why)).ok()?;
        let is_solid = root.entries("collisions", "COLLISION").next().is_some();
        let whole = if is_solid { f64::INFINITY } else { 0.0 };
        Some(Self { rule, whole, all: Vec::new() })
    }

    /// Those *blocks* are a *part* with that *mesh*. *moves*: it will be told where that is.
    /// The number for `stands`; None: it has no mesh.
    pub fn add(
        &mut self,
        blocks: Range<usize>,
        part: &Part,
        mesh: &rdm::Model,
        moves: bool,
    ) -> Option<usize> {
        let half = crate::places::half(part, mesh).unwrap_or_else(|| crate::simpler::half(mesh));
        if blocks.is_empty() || half[0] < 0.0 {
            return None;
        }
        let (middle, radius) = Default::default();
        let mut own = Ball { blocks, half, middle, radius, moves, is_out: false };
        own.stands(&part.place.matrix());
        self.all.push(own);
        Some(self.all.len() - 1)
    }

    /// The model with that *number* is drawn there now, in the space of the game.
    pub fn stands(&mut self, number: usize, world: &Matrix) {
        self.all[number].stands(world);
    }

    /// *change* gets each block that comes or goes, and whether it is out. *all*: whether every part is wanted now.
    pub fn looked_at(&mut self, look: &Look, all: bool, mut change: impl FnMut(usize, bool)) {
        let has_eye = look.projection[15] == 0.0;
        let mut too_small = 0;
        for own in &mut self.all {
            let grown = if own.moves { 1.0 } else { look.grown };
            let [x, y, z] = own.middle.map(|own| own * grown);
            let middle = at(look.view, [look.side * x, y, z]).map(|own| own * look.farther);
            // A camera without perspective is the viewer's own: there all are large enough.
            let area = if has_eye {
                crate::simpler::area(middle, own.radius * grown, look.projection, false)
            } else {
                f64::INFINITY
            };
            let is_out = !all && !(look.is_whole_seen && self.rule.is_seen(area, look.dots));
            if std::mem::replace(&mut own.is_out, is_out) != is_out {
                too_small += usize::from(is_out);
                own.blocks.clone().for_each(|block| change(block, is_out));
            }
        }
        if too_small > 0 && !look.is_whole_seen {
            crate::journal::tells("the whole object is too small from here");
        } else if too_small > 0 {
            let told = format!("{too_small} more models cover too little of the picture");
            crate::journal::tells(&told);
        }
    }

    pub fn is_there(&self) -> bool {
        !self.all.is_empty()
    }
}

fn at(matrix: &Matrix, [x, y, z]: Point) -> Point {
    let row = |axis: usize| {
        matrix[axis] * x + matrix[axis + 4] * y + matrix[axis + 8] * z + matrix[axis + 12]
    };
    std::array::from_fn(row)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figure::UNMOVED;

    #[rustfmt::skip]
    const EYE: Matrix =
        [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, -1.0, -1.0, 0.0, 0.0, -1.0, 0.0];

    /// Which blocks go and come when *models* are seen by a picture of so many *dots*, the object so many times as large.
    fn seen(models: &mut Models, dots: f64, grown: f64) -> Vec<(usize, bool)> {
        let (projection, view) = (&EYE, &UNMOVED);
        let look =
            Look { projection, view, side: 1.0, dots, farther: 1.0, grown, is_whole_seen: true };
        let mut found = Vec::new();
        models.looked_at(&look, false, |block, is_out| found.push((block, is_out)));
        found
    }

    #[test]
    fn a_file_with_nothing_but_people_never_goes_as_a_whole() {
        let rule = LeastArea { least: 25.0, share: 0.25, bias: 1.0 };
        let mut own = Models { rule, whole: 0.0, all: Vec::new() };
        assert_eq!(own.size(), f64::INFINITY);
        own.counts(2.0);
        own.counts(1.0);
        assert_eq!(own.size(), 2.0);
    }

    #[test]
    fn a_model_goes_by_where_it_is_now() {
        let rule = LeastArea { least: 25.0, share: 0.25, bias: 1.0 };
        let ball = |blocks, moves| Ball {
            blocks,
            half: [0.5; 3],
            middle: [0.0, 0.0, -10.0],
            radius: 0.75_f64.sqrt(),
            moves,
            is_out: false,
        };
        let all = vec![ball(0..1, false), ball(1..3, true)];
        let mut own = Models { rule, whole: f64::INFINITY, all };
        // Each covers 0.0304 of 4: 25 dots of about 3,300.
        assert_eq!(seen(&mut own, 3400.0, 1.0), []);
        assert_eq!(seen(&mut own, 3200.0, 1.0), [(0, true), (1, true), (2, true)]);
        // What stands still grows with the object about its own place: as large in the picture as before.
        assert_eq!(seen(&mut own, 3400.0, 2.0), [(0, false), (1, false), (2, false)]);
        // The one that moves has come nearer, then it is far away.
        let mut world = UNMOVED;
        world[14] = -5.0;
        own.stands(1, &world);
        assert_eq!(seen(&mut own, 1700.0, 1.0), [(0, true)]);
        world[14] = -50.0;
        own.stands(1, &world);
        assert_eq!(seen(&mut own, 3400.0, 1.0), [(0, false), (1, true), (2, true)]);
        // As large as it is far away.
        [0, 5, 10].into_iter().for_each(|at| world[at] = 5.0);
        own.stands(1, &world);
        assert_eq!(seen(&mut own, 3400.0, 1.0), [(1, false), (2, false)]);
    }
}
