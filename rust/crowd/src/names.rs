//! What the pieces of a model are called after: the materials on them, and what of these shows
//! from outside (`names_of` in app/exploded_labels.py, `seen` in app/seen_surface.py).
use std::collections::HashMap;
use std::collections::hash_map::Entry;

use crate::boxes::Ends;
use crate::joined::{Fast, Mesh};

type Point = [f64; 3];
/// The piece of a job whose triangles each have their own.
pub const EACH: u32 = u32::MAX;

/// Meshes to look over one after the other.
#[repr(C)]
pub struct Job {
    from: usize,
    to: usize,
    /// The piece that all of them are on, or EACH.
    piece: u32,
    /// The number of what is placed several times, the same for each of its places.
    mesh: u32,
    /// Whether they can hide something: a copy lies in the same place as what it is one of.
    hides: u32,
}

/// A piece that is cut: *cuts* from *start* on, *count* of them. What is below the first cut has
/// the number at *start* + *place* in *numbers*, and so on up.
#[repr(C)]
pub struct Story {
    piece: u32,
    start: u32,
    count: u32,
    place: u32,
}

/// Which piece each triangle is on, by its number in the model.
pub struct Pieces<'a> {
    pub count: usize,
    pub piece_of: &'a [u16],
    /// The piece or thing of each, and those of them that are a crowd, in order.
    pub numbers: &'a [u16],
    pub crowd: &'a [u16],
    pub stories: &'a [Story],
    pub cuts: &'a [f64],
    pub story_numbers: &'a [u32],
}

impl Pieces<'_> {
    fn at(&self, piece: u32, height: f64) -> Option<u32> {
        let Some(story) = self.stories.iter().find(|story| story.piece == piece) else {
            return Some(piece);
        };
        let start = story.start as usize;
        let cuts = self.cuts.get(start..start + story.count as usize)?;
        let level = cuts.partition_point(|&cut| cut <= height);
        self.story_numbers.get(start + story.place as usize + level).copied()
    }
}

/// Values by material, the first one's first.
#[derive(Default)]
pub(crate) struct ByMaterial(pub(crate) Vec<(u32, f64)>);

impl ByMaterial {
    pub(crate) fn add(&mut self, material: u32, value: f64) {
        // Neighbours mostly share one, and a piece has few.
        match self.0.iter_mut().rev().find(|(own, _)| *own == material) {
            Some((_, sum)) => *sum += value,
            None => self.0.push((material, value)),
        }
    }
}

/// Look over *jobs* of *meshes*, whose materials are *materials*. *around*: the box around all
/// pieces, which has *cells* cells along its longest side. The answer: how many areas, cells and
/// clothes there are; how many triangles each piece has; (piece, material, area) and (piece,
/// material, cells) in the order in which they were first met; the materials of the crowd.
/// None when a number is of nothing, or a place is no number.
pub fn look_over(
    meshes: &[Mesh],
    materials: &[u32],
    jobs: &[Job],
    pieces: &Pieces,
    around: &Ends,
    cells: f64,
) -> Option<Vec<f64>> {
    let mut areas: Vec<ByMaterial> = Vec::new();
    areas.resize_with(pieces.count, ByMaterial::default);
    let mut triangles = vec![0.0; pieces.count];
    let mut clothes: Vec<u32> = Vec::new();
    let mut known: HashMap<u32, ByMaterial, Fast> = HashMap::default();
    let mut views = Views::of(around, cells);
    for job in jobs {
        let own = meshes.get(job.from..job.to)?.iter().zip(materials.get(job.from..job.to)?);
        if job.piece != EACH {
            if job.hides != 0 {
                for (mesh, &material) in own.clone() {
                    for corners in mesh.corners.as_chunks::<3>().0 {
                        views.add(&points(mesh, corners)?, (job.piece, material));
                    }
                }
            }
            let sums = match known.entry(job.mesh) {
                Entry::Occupied(before) => before.into_mut(),
                Entry::Vacant(new) => new.insert(measured(own.clone())?),
            };
            let to = areas.get_mut(job.piece as usize)?;
            for &(material, sum) in &sums.0 {
                to.add(material, sum);
            }
            let count: usize = own.map(|(mesh, _)| mesh.corners.len() / 3).sum();
            triangles[job.piece as usize] += count as f64;
            continue;
        }
        for (mesh, &material) in own {
            for (number, corners) in (mesh.first as usize..).zip(mesh.corners.as_chunks::<3>().0) {
                if pieces.crowd.binary_search(pieces.numbers.get(number)?).is_ok() {
                    if !clothes.contains(&material) {
                        clothes.push(material);
                    }
                    continue;
                }
                let points = points(mesh, corners)?;
                let height = (points[0][1] + points[1][1] + points[2][1]) / 3.0;
                let piece = pieces.at((*pieces.piece_of.get(number)?).into(), height)?;
                areas.get_mut(piece as usize)?.add(material, area(&points));
                triangles[piece as usize] += 1.0;
                views.add(&points, (piece, material));
            }
        }
    }
    let shown = views.count(pieces.count);
    let rows = |of: &[ByMaterial]| {
        let each = of.iter().enumerate();
        each.flat_map(|(piece, own)| {
            own.0.iter().map(move |&(material, value)| [piece as f64, material.into(), value])
        })
        .collect::<Vec<_>>()
    };
    let (areas, shown) = (rows(&areas), rows(&shown));
    let mut answer = vec![areas.len() as f64, shown.len() as f64, clothes.len() as f64];
    answer.extend(triangles);
    answer.extend(areas.as_flattened());
    answer.extend(shown.as_flattened());
    answer.extend(clothes.into_iter().map(f64::from));
    Some(answer)
}

/// The area of each material of a mesh.
fn measured<'a>(own: impl Iterator<Item = (&'a Mesh<'a>, &'a u32)>) -> Option<ByMaterial> {
    let mut sums = ByMaterial::default();
    for (mesh, &material) in own {
        for corners in mesh.corners.as_chunks::<3>().0 {
            sums.add(material, area(&points(mesh, corners)?));
        }
    }
    Some(sums)
}

fn points(mesh: &Mesh, corners: &[u32; 3]) -> Option<[Point; 3]> {
    let mut found = [[0.0; 3]; 3];
    for (point, &corner) in found.iter_mut().zip(corners) {
        let at = corner as usize;
        let place = [*mesh.x.get(at)?, *mesh.y.get(at)?, *mesh.z.get(at)?];
        if !place.iter().all(|value| value.is_finite()) {
            return None;
        }
        *point = place.map(f64::from);
    }
    Some(found)
}

pub(crate) fn area(&[a, b, c]: &[Point; 3]) -> f64 {
    let [d, e, f] = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let [g, h, i] = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let (x, y, z) = (e * i - f * h, f * g - d * i, d * h - e * g);
    (x * x + y * y + z * z).sqrt() / 2.0
}

/// A look at all from both ends of an axis, or from one.
struct View {
    across: usize,
    up: usize,
    along: usize,
    wide: i64,
    /// Whether the nearest is the highest along the axis; what each cell shows, the first
    /// that was filled first.
    ends: Vec<(bool, Shown)>,
}

#[derive(Default)]
struct Shown {
    places: HashMap<i64, usize, Fast>,
    cells: Vec<(f64, (u32, u32))>,
}

pub(crate) struct Views {
    low: Point,
    cell: f64,
    views: Vec<View>,
}

impl Views {
    pub(crate) fn of(around: &Ends, cells: f64) -> Self {
        let low = [around[0], around[1], around[2]];
        let sizes = [0, 1, 2].map(|axis| around[axis + 3] - around[axis]);
        let cell = sizes[0].max(sizes[1]).max(sizes[2]) / cells;
        let look = |across: usize, up, along, ends: &[bool]| View {
            across,
            up,
            along,
            wide: (sizes[across] / cell) as i64 + 1,
            ends: ends.iter().map(|&end| (end, Shown::default())).collect(),
        };
        let views = match cell > 0.0 {
            // From the four sides, and from above.
            true => vec![
                look(0, 1, 2, &[false, true]),
                look(2, 1, 0, &[false, true]),
                look(0, 2, 1, &[true]),
            ],
            false => Vec::new(),
        };
        Self { low, cell, views }
    }

    pub(crate) fn add(&mut self, points: &[Point; 3], owner: (u32, u32)) {
        let (cell, low) = (self.cell, self.low);
        // Most triangles are smaller than a cell and cover the middle of none.
        let covers = [0, 1, 2].map(|axis| {
            let from = low[axis] / cell + 0.5;
            let [a, b, c] = points.map(|point| point[axis]);
            (a.min(b).min(c) / cell - from).ceil() <= a.max(b).max(c) / cell - from
        });
        for view in &mut self.views {
            if !(covers[view.across] && covers[view.up]) {
                continue;
            }
            let flat = points.map(|point| {
                let across = (point[view.across] - low[view.across]) / cell;
                [across, (point[view.up] - low[view.up]) / cell, point[view.along]]
            });
            let (wide, ends) = (view.wide, &mut view.ends);
            fill(flat, |x, y, depth| {
                for (end, shown) in ends.iter_mut() {
                    let place = *shown.places.entry(y * wide + x).or_insert(shown.cells.len());
                    match shown.cells.get_mut(place) {
                        None => shown.cells.push((depth, owner)),
                        Some(before) if depth != before.0 && (depth > before.0) == *end => {
                            *before = (depth, owner);
                        }
                        Some(_) => (),
                    }
                }
            });
        }
    }

    /// Per piece, how many cells each material has.
    pub(crate) fn count(self, pieces: usize) -> Vec<ByMaterial> {
        let mut found = Vec::new();
        found.resize_with(pieces, ByMaterial::default);
        for (_, shown) in self.views.into_iter().flat_map(|view| view.ends) {
            for (_, (piece, material)) in shown.cells {
                found[piece as usize].add(material, 1.0);
            }
        }
        found
    }
}

/// Tell *each* the cells whose middle a flat triangle covers, and how deep it is there.
fn fill([a, b, c]: [Point; 3], mut each: impl FnMut(i64, i64, f64)) {
    let ends = |axis: usize| {
        let low = (a[axis].min(b[axis]).min(c[axis]) - 0.5).ceil() as i64;
        (low, (a[axis].max(b[axis]).max(c[axis]) - 0.5).floor() as i64)
    };
    let ((low_x, high_x), (low_y, high_y)) = (ends(0), ends(1));
    let size = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
    if size == 0.0 {
        return;
    }
    for y in low_y..=high_y {
        for x in low_x..=high_x {
            let (to_x, to_y) = (x as f64 + 0.5 - a[0], y as f64 + 0.5 - a[1]);
            let second = (to_x * (c[1] - a[1]) - (c[0] - a[0]) * to_y) / size;
            let third = ((b[0] - a[0]) * to_y - to_x * (b[1] - a[1])) / size;
            if second >= 0.0 && third >= 0.0 && second + third <= 1.0 {
                each(x, y, a[2] + second * (b[2] - a[2]) + third * (c[2] - a[2]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const X: [f32; 6] = [0.0, 8.0, 0.0, 0.0, 8.0, 0.0];
    const Y: [f32; 6] = [0.0, 0.0, 8.0, 0.0, 0.0, 8.0];
    const Z: [f32; 6] = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];

    fn look(piece_of: &[u16], stories: &[Story], jobs: &[Job]) -> Option<Vec<f64>> {
        let meshes = [
            Mesh { x: &X, y: &Y, z: &Z, corners: &[0, 1, 2], first: 0 },
            Mesh { x: &X, y: &Y, z: &Z, corners: &[3, 4, 5], first: 1 },
        ];
        let pieces = Pieces {
            count: 2,
            piece_of,
            numbers: piece_of,
            crowd: &[],
            stories,
            cuts: &[1.0],
            story_numbers: &[1, 0],
        };
        look_over(&meshes, &[5, 6], jobs, &pieces, &[0.0, 0.0, 0.0, 8.0, 8.0, 1.0], 8.0)
    }

    const ALL: Job = Job { from: 0, to: 2, piece: EACH, mesh: 0, hides: 1 };

    #[test]
    fn each_side_shows_what_is_nearest() {
        let found = look(&[0, 1], &[], &[ALL]).unwrap();
        let cells = found[11 + 2];
        assert!(cells > 20.0);
        // One area and one shown material each, 32 square metres of it.
        assert_eq!(
            found,
            [
                2.0, 2.0, 0.0, 1.0, 1.0, 0.0, 5.0, 32.0, 1.0, 6.0, 32.0, 0.0, 5.0, cells, 1.0, 6.0,
                cells
            ]
        );
    }

    #[test]
    fn a_cut_piece_has_another_number_above() {
        let cut = Story { piece: 0, start: 0, count: 1, place: 0 };
        let found = look(&[0, 0], &[cut], &[ALL]).unwrap();
        assert_eq!(found[3..5], [2.0, 0.0]); // both lie above the cut, which has the number 0
        assert!(look(&[0], &[], &[ALL]).is_none());
    }
}
