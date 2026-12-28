//! What each piece of a cut model is covered with: how much of each material, what of that shows
//! from outside, and where the line of a name may touch it. `_looked_over` in
//! app/exploded_labels.py and app/surface_points.py; names.rs does the first part for Python.
use std::ops::Range;

use crate::boxes::Ends;
use crate::cutting::split::{Model, Split, Stories};
use crate::names::{ByMaterial, Views, area};
use crate::seen_box::{Bounds, distance};
use crate::turning::Point;

/// Cells along the longest side of the model, to see what shows: the viewer's choice.
const CELLS: f64 = 96.0;
/// Triangles of a model that are looked at for the places, evenly spread over it.
const MOST_LOOKED_AT: usize = 20_000;

/// Of each piece the number of each material, and how much of it there is.
pub type Covers = Vec<Vec<(u32, f64)>>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Surface {
    /// Their area, and how many cells of the views from outside they fill.
    pub areas: Covers,
    pub shown: Covers,
    pub triangles: Vec<usize>,
    /// What a crowd wears: it says nothing of the pieces that it is on.
    pub clothes: Vec<u32>,
    /// Of each piece the places on it that are next to the sides of its box.
    pub places: Vec<Vec<Point>>,
}

impl Stories {
    /// The piece at that height.
    pub fn at(&self, height: f64) -> usize {
        self.pieces[self.cuts.partition_point(|&cut| cut <= height)]
    }
}

fn corners_of(model: &Model, triangle: usize) -> [Point; 3] {
    std::array::from_fn(|corner| {
        let from = model.corners[3 * triangle + corner] as usize * model.each;
        std::array::from_fn(|axis| f64::from(model.numbers[from + axis]))
    })
}

impl Surface {
    /// Of the *split* of *model*, whose triangles have those *materials*; *around*: all of it.
    pub fn of(
        model: &Model,
        split: &Split,
        materials: &[(Range<usize>, u32)],
        around: &Ends,
    ) -> Self {
        let mut material_of = vec![0; split.piece_of.len()];
        for (triangles, own) in materials {
            material_of[triangles.clone()].fill(*own);
        }
        let mut areas: Vec<ByMaterial> = Vec::new();
        areas.resize_with(split.boxes.len(), ByMaterial::default);
        let mut found = Self { triangles: vec![0; split.boxes.len()], ..Self::default() };
        let mut views = Views::of(around, CELLS);
        let is_crowd = |own: usize| split.people.contains(&(split.numbers[own] as usize));
        for run in model.runs {
            for triangle in run.triangles.start as usize..run.triangles.end as usize {
                let material = material_of[triangle];
                if !split.people.is_empty() && is_crowd(triangle) {
                    if !found.clothes.contains(&material) {
                        found.clothes.push(material);
                    }
                    continue;
                }
                let corners = corners_of(model, triangle);
                let whole = split.piece_of[triangle] as usize;
                let middle = (corners[0][1] + corners[1][1] + corners[2][1]) / 3.0;
                let piece = split.stories.get(&whole).map_or(whole, |own| own.at(middle));
                areas[piece].add(material, area(&corners));
                found.triangles[piece] += 1;
                views.add(&corners, (piece as u32, material));
            }
        }
        let shown = views.count(split.boxes.len());
        found.shown = shown.into_iter().map(|own| own.0).collect();
        found.areas = areas.into_iter().map(|own| own.0).collect();
        found.places = places(model, split);
        found
    }
}

/// The middles of edges next to the middles of the upright sides of each piece.
fn places(model: &Model, split: &Split) -> Vec<Vec<Point>> {
    let count = split.piece_of.len();
    let sides: Vec<[Point; 4]> = split.boxes.iter().map(|own| Bounds::of(own).sides()).collect();
    let mut found = vec![[(f64::INFINITY, [0.0; 3]); 4]; split.boxes.len()];
    for triangle in (0..count).step_by((count / MOST_LOOKED_AT).max(1)) {
        if split.people.contains(&(split.numbers[triangle] as usize)) {
            continue; // they are drawn elsewhere, all over the piece
        }
        let whole = split.piece_of[triangle] as usize;
        let stories = split.stories.get(&whole);
        let corners = corners_of(model, triangle);
        for (one, two) in [(0, 1), (1, 2), (2, 0)] {
            let at: Point =
                std::array::from_fn(|axis| (corners[one][axis] + corners[two][axis]) * 0.5);
            let piece = stories.map_or(whole, |own| own.at(at[1]));
            for (best, &side) in found[piece].iter_mut().zip(&sides[piece]) {
                let far = distance(at, side);
                if far < best.0 {
                    *best = (far, at);
                }
            }
        }
    }
    let kept = |own: [(f64, Point); 4]| {
        let mut places: Vec<Point> = Vec::new();
        for (_, at) in own.into_iter().filter(|own| own.0.is_finite()) {
            if !places.contains(&at) {
                places.push(at);
            }
        }
        places
    };
    found.into_iter().map(kept).collect()
}
