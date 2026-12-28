//! Some triangles of a model in a given order, and what story_cuts.py asks about them. The
//! rules and their numbers are Python's; here is only what has to look at every triangle.
use crate::boxes::Ends;
use crate::joined::{Fast, Mesh};
use std::collections::HashMap;
use std::hash::Hash;

type Point = [f64; 3];

/// Steps that one triangle can go through: more is no building.
const MOST_STEPS: f64 = 1e6;

pub struct Faces {
    all: Vec<[Point; 3]>,
    /// The numbers that answer the last question.
    pub answer: Vec<f64>,
}

impl Faces {
    /// The triangles *numbers*, of *meshes* in rising order; None when one is in none of them.
    pub fn of(meshes: &[Mesh], numbers: &[u32]) -> Option<Faces> {
        if !meshes.is_sorted_by_key(|mesh| mesh.first) {
            return None;
        }
        let mut all = Vec::with_capacity(numbers.len());
        let mut own: Option<&Mesh> = None;
        for &number in numbers {
            let corners = match own.and_then(|mesh| corners_of(mesh, number)) {
                Some(corners) => corners,
                None => {
                    own = meshes[..meshes.partition_point(|mesh| mesh.first <= number)].last();
                    own.and_then(|mesh| corners_of(mesh, number))?
                }
            };
            let mesh = own?;
            let mut triangle = [[0.0; 3]; 3];
            for (point, &vertex) in triangle.iter_mut().zip(corners) {
                let vertex = vertex as usize;
                *point = [*mesh.x.get(vertex)?, *mesh.y.get(vertex)?, *mesh.z.get(vertex)?]
                    .map(f64::from);
                if point.iter().any(|value| !value.is_finite()) {
                    return None;
                }
            }
            all.push(triangle);
        }
        Some(Faces { all, answer: Vec::new() })
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    /// The box around all corners, None without any.
    pub fn around(&self) -> Option<Ends> {
        ends(self.all.iter()).try_into().ok()
    }

    /// The same of those that reach below *high* and above *low*.
    pub fn between(&self, low: f64, high: f64) -> Option<Ends> {
        let reach = self.all.iter().filter(|own| least(own, 1) < high && most(own, 1) > low);
        ends(reach).try_into().ok()
    }

    /// The same of those that lie above *under*.
    pub fn above(&self, under: f64) -> Option<Ends> {
        ends(self.all.iter().filter(|own| least(own, 1) >= under)).try_into().ok()
    }

    /// Answer question *kind* with its *numbers*; None for one there is not.
    pub fn ask(&mut self, kind: u32, numbers: &[f64]) -> Option<()> {
        self.answer = match (kind, numbers) {
            (0, []) => written(self.around()),
            (1, &[low, high]) => written(self.between(low, high)),
            (2, &[under]) => written(self.above(under)),
            (3, &[low, height, steps, level, upright]) => {
                self.shapes(low, height, steps, level, upright)
            }
            (4, &[every, ground, band]) if every >= 1.0 => {
                self.sizes(every as usize, ground, band)?
            }
            (5, &[every, ground, step]) if every >= 1.0 => {
                self.level_edges(every as usize, ground, step)
            }
            (6, ends) => self.areas(ends)?,
            (7, heights) => self.crossings(heights),
            (8, asked) => {
                let (asked, []) = asked.as_chunks::<16>() else { return None };
                asked.iter().map(|one| self.nearest(one)).collect::<Option<Vec<_>>>()?.concat()
            }
            _ => return None,
        };
        Some(())
    }

    /// The area of the walls and how many level steps follow; of each its number, the area that
    /// looks down and up, and its lowest and highest x and z; then the lowest and highest
    /// corner and the area of each slope.
    pub fn shapes(&self, low: f64, height: f64, steps: f64, level: f64, upright: f64) -> Vec<f64> {
        let mut walls = 0.0;
        let mut flats: Rows<i64, 6> = Rows::new();
        let mut slopes = Vec::new();
        for own in &self.all {
            let (upward, area) = facing(own);
            if area <= 0.0 {
                continue;
            }
            if upward.abs() >= level {
                let middle = (own[0][1] + own[1][1] + own[2][1]) / 3.0;
                let entry = flats.row(
                    ((middle - low) / height * steps) as i64,
                    [0.0, 0.0, f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY],
                );
                entry[usize::from(upward > 0.0)] += area;
                for corner in own {
                    for (axis, value) in [corner[0], corner[2]].into_iter().enumerate() {
                        entry[2 + axis] = entry[2 + axis].min(value);
                        entry[4 + axis] = entry[4 + axis].max(value);
                    }
                }
            } else if upward.abs() <= upright {
                walls += area;
            } else if upward > 0.0 {
                slopes.extend([least(own, 1), most(own, 1), area]);
            }
        }
        let mut found = vec![walls, flats.keys.len() as f64];
        found.extend(flats.written());
        found.extend(slopes);
        found
    }

    /// Of each band that one of *every* so many triangles goes through its number, and the
    /// lowest and highest x, then z of these.
    pub fn sizes(&self, every: usize, ground: f64, band: f64) -> Option<Vec<f64>> {
        let mut found: Rows<i64, 4> = Rows::new();
        for own in self.all.iter().step_by(every) {
            let reach = [least(own, 0), most(own, 0), least(own, 2), most(own, 2)];
            let first = floor_division(least(own, 1) - ground, band);
            let last = floor_division(most(own, 1) - ground, band);
            if !(first.abs() < MOST_STEPS && last.abs() < MOST_STEPS) {
                return None;
            }
            for number in (first as i64).max(0)..=last as i64 {
                let entry = found.row(number, reach);
                entry[0] = entry[0].min(reach[0]);
                entry[1] = entry[1].max(reach[1]);
                entry[2] = entry[2].min(reach[2]);
                entry[3] = entry[3].max(reach[3]);
            }
        }
        Some(found.written().collect())
    }

    /// The number of one of *heights* and x and z of both ends of the line along which a
    /// triangle meets it.
    fn crossings(&self, heights: &[f64]) -> Vec<f64> {
        let mut found = Vec::new();
        for (number, &height) in heights.iter().enumerate() {
            for &[a, b, c] in &self.all {
                let mut ends = [[0.0; 2]; 2];
                let mut count = 0;
                for (from, to) in [(a, b), (b, c), (c, a)] {
                    if (from[1] < height) != (to[1] < height) {
                        let share = (height - from[1]) / (to[1] - from[1]);
                        ends[count] =
                            [0, 2].map(|axis| from[axis] + (to[axis] - from[axis]) * share);
                        count += 1;
                    }
                }
                if count == 2 && ends[0] != ends[1] {
                    found.push(number as f64);
                    found.extend(ends.as_flattened());
                }
            }
        }
        found
    }

    /// *asked*: the first triangle and the one after the last, the lowest height and the one
    /// after the highest, four places. For each of these how far the next middle of an edge of
    /// those triangles is, squared, and where it is.
    fn nearest(&self, asked: &[f64; 16]) -> Option<Vec<f64>> {
        let &[first, end, low, high, ref goals @ ..] = asked;
        let mut best = [[f64::INFINITY, 0.0, 0.0, 0.0]; 4];
        for &[a, b, c] in self.all.get(first as usize..end as usize)? {
            for (from, to) in [(a, b), (b, c), (c, a)] {
                let at = [0, 1, 2].map(|axis| (from[axis] + to[axis]) * 0.5);
                if at[1] < low || at[1] >= high {
                    continue;
                }
                for (best, goal) in best.iter_mut().zip(goals.as_chunks::<3>().0) {
                    let [x, y, z] = [0, 1, 2].map(|axis| at[axis] - goal[axis]);
                    let far = x * x + y * y + z * z;
                    if far < best[0] {
                        *best = [far, at[0], at[1], at[2]];
                    }
                }
            }
        }
        Some(best.as_flattened().to_vec())
    }

    /// How much surface the triangles up to each of *ends* have, from the one before on.
    pub fn areas(&self, ends: &[f64]) -> Option<Vec<f64>> {
        let mut start = 0;
        ends.iter()
            .map(|&end| {
                let own = self.all.get(start..end as usize)?;
                start = end as usize;
                Some(own.iter().fold(0.0, |sum, triangle| sum + facing(triangle).1))
            })
            .collect()
    }

    /// Of each step with level edges its number, how long they are together, and the lowest
    /// and highest x, then z of these.
    pub fn level_edges(&self, every: usize, ground: f64, step: f64) -> Vec<f64> {
        let mut found: Rows<i64, 5> = Rows::new();
        for own in self.all.iter().step_by(every) {
            for (one, two) in [(own[0], own[1]), (own[1], own[2]), (own[2], own[0])] {
                if (two[1] - one[1]).abs() < 0.5 * step {
                    let entry = found.row(
                        ((one[1] - ground) / step) as i64,
                        [0.0, f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY],
                    );
                    let (across, along) = (two[0] - one[0], two[2] - one[2]);
                    entry[0] += (across * across + along * along).sqrt();
                    for end in [one, two] {
                        entry[1] = entry[1].min(end[0]);
                        entry[2] = entry[2].max(end[0]);
                        entry[3] = entry[3].min(end[2]);
                        entry[4] = entry[4].max(end[2]);
                    }
                }
            }
        }
        found.written().collect()
    }
}

/// The three vertices of triangle *number* of the model, when *mesh* has it.
fn corners_of<'a>(mesh: &Mesh<'a>, number: u32) -> Option<&'a [u32]> {
    let at = 3 * number.checked_sub(mesh.first)? as usize;
    mesh.corners.get(at..at + 3)
}

/// The lowest x, y and z of all corners, then the highest; nothing without a triangle.
fn ends<'a>(triangles: impl Iterator<Item = &'a [Point; 3]>) -> Vec<f64> {
    let mut found: Option<[f64; 6]> = None;
    for corner in triangles.flatten() {
        let around =
            found.get_or_insert([corner[0], corner[1], corner[2], corner[0], corner[1], corner[2]]);
        for axis in 0..3 {
            around[axis] = around[axis].min(corner[axis]);
            around[axis + 3] = around[axis + 3].max(corner[axis]);
        }
    }
    found.map_or(Vec::new(), Vec::from)
}

fn written(own: Option<Ends>) -> Vec<f64> {
    own.map_or(Vec::new(), Vec::from)
}

fn least(own: &[Point; 3], axis: usize) -> f64 {
    own[0][axis].min(own[1][axis]).min(own[2][axis])
}

fn most(own: &[Point; 3], axis: usize) -> f64 {
    own[0][axis].max(own[1][axis]).max(own[2][axis])
}

/// story_cuts.facing: the upward share of the normal, the area.
fn facing(own: &[Point; 3]) -> (f64, f64) {
    let [[a, b, c], [d, e, f], [g, h, i]] = *own;
    let (d, e, f, g, h, i) = (d - a, e - b, f - c, g - a, h - b, i - c);
    let (x, y, z) = (e * i - f * h, f * g - d * i, d * h - e * g);
    let length = (x * x + y * y + z * z).sqrt();
    if length == 0.0 { (0.0, 0.0) } else { (y / length, length / 2.0) }
}

/// Python's *a* // *b* for floats, which is not always the floor of their quotient.
fn floor_division(a: f64, b: f64) -> f64 {
    let rest = a % b;
    let mut whole = (a - rest) / b;
    if rest != 0.0 && (b < 0.0) != (rest < 0.0) {
        whole -= 1.0;
    }
    let found = whole.floor();
    if whole - found > 0.5 { found + 1.0 } else { found }
}

/// Rows of numbers by a key, in the order in which the keys came.
struct Rows<K, const WIDE: usize> {
    places: HashMap<K, usize, Fast>,
    keys: Vec<K>,
    rows: Vec<[f64; WIDE]>,
}

impl<K: Hash + Eq + Copy, const WIDE: usize> Rows<K, WIDE> {
    fn new() -> Self {
        Rows { places: HashMap::default(), keys: Vec::new(), rows: Vec::new() }
    }

    fn row(&mut self, key: K, new: [f64; WIDE]) -> &mut [f64; WIDE] {
        let place = *self.places.entry(key).or_insert_with(|| {
            self.keys.push(key);
            self.rows.push(new);
            self.rows.len() - 1
        });
        &mut self.rows[place]
    }
}

impl<const WIDE: usize> Rows<i64, WIDE> {
    fn written(&self) -> impl Iterator<Item = f64> {
        self.keys
            .iter()
            .zip(&self.rows)
            .flat_map(|(&key, row)| std::iter::once(key as f64).chain(row.iter().copied()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_division_rounds_down_as_python_does() {
        assert_eq!(floor_division(-0.1, 1.0), -1.0);
        assert_eq!(floor_division(1.0, 0.1), 9.0);
        assert_eq!(floor_division(6.0, 2.0), 3.0);
    }

    #[test]
    fn a_number_outside_the_meshes_is_refused() {
        let (x, y, z) = ([0.0, 1.0, 0.0], [0.0; 3], [0.0, 0.0, 1.0]);
        let mesh = |first| Mesh { x: &x, y: &y, z: &z, corners: &[0, 1, 2], first };
        assert!(Faces::of(&[mesh(4)], &[3]).is_none());
        assert!(Faces::of(&[mesh(4)], &[5]).is_none());
        assert!(Faces::of(&[mesh(4), mesh(2)], &[4]).is_none());
        let mut found = Faces::of(&[mesh(2), mesh(4)], &[4, 2]).unwrap();
        found.ask(0, &[]).unwrap();
        assert_eq!(found.answer, [0.0, 0.0, 0.0, 1.0, 0.0, 1.0]);
        assert!(found.ask(9, &[]).is_none());
    }
}
