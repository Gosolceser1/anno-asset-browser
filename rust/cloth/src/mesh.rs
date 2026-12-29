//! The simulated form of the cloth of an .rdm, as the loaders of the games build it (0x141c7ea10 in Anno1800.exe,
//! 0x142309df0 in the analysed Anno117.exe): the first colour of a vertex holds its flags (`Marks`); the two sides
//! of a rope's ribbon become one line (0x14230bd50), vertices in one place one particle (0x14a2b08c0), and each
//! particle knows the way to its nearest pin (0x14230c670).
use std::collections::BTreeMap;

use anno_files::cloth::Marks;

use crate::refine::{Edge, Fine, edge};
use crate::solver::{Point, sub};

#[derive(Default)]
pub struct Sheet {
    /// Of each vertex, the new ones behind those of the .rdm.
    pub particle: Vec<u32>,
    /// The two vertices that each new one is halfway between.
    pub blends: Vec<Edge>,
    /// What is drawn, and which of the .rdm's triangles it is a piece of.
    pub triangles: Vec<([u32; 3], u32)>,
    /// The pieces of ropes, from vertex to vertex, and the triangle of the .rdm that each is in the place of.
    pub ropes: Vec<(Edge, u32)>,
    /// The particles.
    pub rest: Vec<Point>,
    pub edges: Vec<Edge>,
    pub pinned: Vec<u32>,
    /// The damage that each of these stands (`Tears`).
    pub tears: Vec<u8>,
    pub anchors: Vec<u32>,
    pub paths: Vec<f64>,
    pub level: usize,
    /// The same cloth on each lower level, the coarsest first: it has the first of these vertices and particles.
    pub coarser: Vec<Self>,
}

fn distance(a: Point, b: Point) -> f64 {
    let [x, y, z] = sub(a, b);
    (x * x + y * y + z * z).sqrt()
}

fn sides([a, b, c]: [u32; 3]) -> [Edge; 3] {
    [edge(a, b), edge(a, c), edge(b, c)]
}

/// Those of *all* once each, in order, without what goes nowhere.
fn unique(mut all: Vec<Edge>) -> Vec<Edge> {
    all.retain(|own| own[0] != own[1]);
    all.sort_unstable();
    all.dedup();
    all
}

/// The vertex that each one is on after the ribbons are lines.
fn ropes(positions: &[Point], triangles: &[[u32; 3]], flags: &[u32], marks: &Marks) -> Vec<u32> {
    let mut found: Vec<u32> = (0..positions.len() as u32).collect();
    let mut nearest = vec![f64::INFINITY; positions.len()];
    let has = |at: u32, bit: u32| flags[at as usize] & bit != 0;
    for [a, b] in unique(triangles.iter().copied().flat_map(sides).collect()) {
        let (keep, merge) = if has(a, marks.keep) && has(b, marks.merge) {
            (a, b)
        } else if has(b, marks.keep) && has(a, marks.merge) {
            (b, a)
        } else {
            continue;
        };
        let away = distance(positions[keep as usize], positions[merge as usize]);
        if away < nearest[merge as usize] {
            nearest[merge as usize] = away;
            found[merge as usize] = keep;
        }
    }
    found
}

/// The first vertex in the place of each of those that *target* keeps; a pin makes all of them pins.
fn weld(positions: &[Point], target: &[u32], flags: &mut [u32], marks: &Marks) -> Vec<u32> {
    let mut first: Vec<u32> = vec![u32::MAX; positions.len()];
    let mut known: BTreeMap<[u64; 3], u32> = BTreeMap::new();
    let kept = (0..positions.len() as u32).filter(|&at| target[at as usize] == at);
    for at in kept {
        let place = positions[at as usize].map(|value| (value + 0.0).to_bits());
        first[at as usize] = *known.entry(place).or_insert(at);
    }
    for at in 0..positions.len() {
        let twin = first[at] as usize;
        if first[at] == u32::MAX || twin == at {
            continue;
        }
        let pin = (flags[at] | flags[twin]) & marks.pin;
        flags[at] |= pin;
        flags[twin] |= pin;
        for mask in marks.fields() {
            if flags[at] & mask != 0 {
                flags[twin] = flags[twin] & !mask | flags[at] & mask;
            } else if flags[twin] & mask != 0 {
                flags[at] = flags[at] & !mask | flags[twin] & mask;
            }
        }
    }
    first
}

impl Sheet {
    /// Of that mesh, split once for each of *limits*. Without *colors* all of it is pinned. *marks* and *most*: of `Rules`, its
    /// `Tears`.
    pub fn of(
        positions: &[Point],
        triangles: &[[u32; 3]],
        colors: &[[u8; 4]],
        limits: &[f64],
        (marks, most): (&Marks, u32),
    ) -> Self {
        let count = positions.len();
        let mut flags: Vec<u32> =
            (0..count).map(|at| colors.get(at).map_or(marks.pin, |&own| marks.of(own))).collect();
        let is_there = |own: &[u32; 3]| own.iter().all(|&at| (at as usize) < count);
        let all: Vec<[u32; 3]> = triangles.iter().copied().filter(is_there).collect();
        let target = ropes(positions, &all, &flags, marks);
        let (mut kept, mut lines) = (Vec::new(), BTreeMap::new());
        for (number, own) in triangles.iter().enumerate().filter(|own| is_there(own.1)) {
            let [a, b, c] = own.map(|at| target[at as usize]);
            if a != b && a != c && b != c {
                kept.push(([a, b, c], number as u32));
            } else if a != b || a != c {
                lines.entry(edge(a, if a == b { c } else { b })).or_insert(number as u32);
            }
        }
        let first = weld(positions, &target, &mut flags, marks);
        let mut own = Self::default();
        let mut owner = Vec::new();
        let mut numbers = vec![0; count];
        for at in 0..count {
            if first[at] == at as u32 {
                numbers[at] = owner.len() as u32;
                owner.push(at as u32);
                own.rest.push(positions[at]);
                if flags[at] & marks.pin != 0 {
                    own.pinned.push(numbers[at]);
                    own.tears.push(marks.stands(flags[at]));
                }
            }
        }
        own.particle = (0..count).map(|at| numbers[first[target[at] as usize] as usize]).collect();
        let on = |[a, b]: Edge| edge(own.particle[a as usize], own.particle[b as usize]);
        let joined = kept.iter().flat_map(|own| sides(own.0)).chain(lines.keys().copied());
        own.edges = unique(joined.clone().map(on).collect());
        own.tethers();
        if limits.is_empty() {
            own.triangles = kept;
            own.ropes = lines.into_iter().collect();
            return own;
        }
        let mut order = unique(joined.collect());
        let marked = |[a, b]: Edge| marks.is_pinned_between(flags[a as usize], flags[b as usize]);
        let mut is_pinned = vec![false; own.rest.len()];
        own.pinned.iter().for_each(|&at| is_pinned[at as usize] = true);
        let each = || own.particle.iter().map(|&at| at as usize);
        let mut fine = Fine {
            positions: positions.to_vec(),
            triangles: kept,
            edges: order.iter().map(|&at| (at, (marked(at), lines.get(&at).copied()))).collect(),
            pinned: each().map(|at| is_pinned[at]).collect(),
            weld: each().map(|at| owner[at]).collect(),
            anchors: each().map(|at| owner[own.anchors[at] as usize]).collect(),
            paths: each().map(|at| own.paths[at]).collect(),
            blends: Vec::new(),
            tears: flags.iter().map(|&own| marks.stands(own)).collect(),
            most,
            room: marks.room,
        };
        own.triangles = fine.triangles.clone();
        let mut coarser = vec![own];
        for (at, &limit) in limits.iter().enumerate() {
            fine.split(limit, &mut order);
            coarser.push(Self::finer(&fine, at + 1));
        }
        let finest = coarser.pop().unwrap_or_default();
        Self { coarser, ..finest }
    }

    fn finer(fine: &Fine, level: usize) -> Self {
        let own = |at: &u32| fine.weld[*at as usize] == *at;
        let kept: Vec<u32> = (0..fine.weld.len() as u32).filter(own).collect();
        let mut numbers = vec![0; fine.weld.len()];
        kept.iter().enumerate().for_each(|(number, &at)| numbers[at as usize] = number as u32);
        let of = |at: u32| numbers[fine.weld[at as usize] as usize];
        let pinned = || (0..kept.len()).filter(|&at| fine.pinned[kept[at] as usize]);
        let ropes = fine.edges.iter().filter_map(|(&own, about)| Some((own, about.1?)));
        Self {
            particle: (0..fine.weld.len() as u32).map(of).collect(),
            blends: fine.blends.clone(),
            triangles: fine.triangles.clone(),
            ropes: ropes.collect(),
            rest: kept.iter().map(|&at| fine.positions[at as usize]).collect(),
            edges: fine
                .pulls()
                .iter()
                .map(|&[a, b]| [numbers[a as usize], numbers[b as usize]])
                .collect(),
            pinned: pinned().map(|at| at as u32).collect(),
            tears: pinned().map(|at| fine.tears[kept[at] as usize]).collect(),
            anchors: kept.iter().map(|&at| of(fine.anchors[at as usize])).collect(),
            paths: kept.iter().map(|&at| fine.paths[at as usize]).collect(),
            level,
            coarser: Vec::new(),
        }
    }

    /// Of each particle that the coarsest level does not have the two that it is halfway between.
    pub fn halves(&self) -> Vec<Edge> {
        let Some(coarsest) = self.coarser.first() else { return Vec::new() };
        let (known, first) = (coarsest.rest.len(), coarsest.particle.len());
        let mut found: Vec<Edge> = Vec::with_capacity(self.rest.len() - known);
        for (own, blend) in self.particle[first..].iter().zip(&self.blends) {
            // The first in one place is the particle.
            if *own as usize == known + found.len() {
                found.push(blend.map(|at| self.particle[at as usize]));
            }
        }
        found
    }

    /// The nearest pin of each particle along the edges, and how far it is.
    fn tethers(&mut self) {
        let count = self.rest.len();
        let mut beside = vec![Vec::new(); count];
        for &[a, b] in &self.edges {
            let long = distance(self.rest[a as usize], self.rest[b as usize]);
            beside[a as usize].push((b, long));
            beside[b as usize].push((a, long));
        }
        self.anchors = (0..count as u32).collect();
        self.paths = vec![f64::INFINITY; count];
        // No path is shorter than nothing, so their bits are in the order of the numbers.
        let mut waiting: std::collections::BTreeSet<(u64, u32)> = Default::default();
        for &pin in &self.pinned {
            self.paths[pin as usize] = 0.0;
            waiting.insert((0, pin));
        }
        while let Some((bits, at)) = waiting.pop_first() {
            let path = f64::from_bits(bits);
            if path > self.paths[at as usize] {
                continue;
            }
            for &(other, long) in &beside[at as usize] {
                if path + long < self.paths[other as usize] {
                    self.paths[other as usize] = path + long;
                    self.anchors[other as usize] = self.anchors[at as usize];
                    waiting.insert(((path + long).to_bits(), other));
                }
            }
        }
    }

    /// The square of the length of each edge at rest.
    pub fn squares(&self) -> Vec<f64> {
        let square = |&[a, b]: &Edge| {
            let [x, y, z] = sub(self.rest[a as usize], self.rest[b as usize]);
            x * x + y * y + z * z
        };
        self.edges.iter().map(square).collect()
    }

    /// The triangles between particles.
    pub fn faces(&self) -> Vec<[u32; 3]> {
        let on = |own: &([u32; 3], u32)| own.0.map(|at| self.particle[at as usize]);
        let is_flat = |[a, b, c]: &[u32; 3]| a == b || a == c || b == c;
        self.triangles.iter().map(on).filter(|own| !is_flat(own)).collect()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub const MARKS: Marks = Marks {
        full: 255,
        stays: [126, 3],
        pin: 1,
        keep: 2,
        merge: 4,
        group: 0x78,
        up: 3,
        counted: 15,
        apart: 1,
        tears: 7,
        room: 0xffff,
    };

    const PIN: [u8; 4] = [255; 4];
    const FREE: [u8; 4] = [0; 4];

    /// A square of two triangles that hangs from its upper side.
    fn square() -> ([Point; 4], [[u32; 3]; 2], [[u8; 4]; 4]) {
        let positions = [[0.0, 1.0, 0.0], [1.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0; 3]];
        (positions, [[0, 1, 2], [0, 2, 3]], [PIN, PIN, FREE, FREE])
    }

    #[test]
    fn it_hangs_by_its_pins() {
        let (positions, triangles, colors) = square();
        let own = Sheet::of(&positions, &triangles, &colors, &[], (&MARKS, 257));
        assert_eq!((own.pinned, own.edges.len()), (vec![0, 1], 5));
        assert_eq!((own.anchors, own.paths), (vec![0, 1, 1, 0], vec![0.0, 0.0, 1.0, 1.0]));
    }

    #[test]
    fn a_finer_one_has_only_short_edges() {
        let (positions, triangles, colors) = square();
        let own = Sheet::of(&positions, &triangles, &colors, &[0.5, 0.4], (&MARKS, 257));
        let longest = own.squares().into_iter().fold(0.0, f64::max).sqrt();
        assert!(longest <= 0.4 + 1e-6 && own.rest.len() == own.particle.len());
        assert_eq!(own.pinned.len(), 2); // no group, no mark
    }

    #[test]
    fn a_coarser_one_has_the_first_particles_of_a_finer_one() {
        let (positions, triangles, colors) = square();
        let limits = [0.5, 0.4, 0.3];
        let own = Sheet::of(&positions, &triangles, &colors, &limits, (&MARKS, 257));
        assert_eq!(own.coarser.len(), 3);
        for (level, coarse) in own.coarser.iter().enumerate() {
            let alone = Sheet::of(&positions, &triangles, &colors, &limits[..level], (&MARKS, 257));
            assert_eq!((&coarse.rest, &coarse.edges), (&alone.rest, &alone.edges));
            assert_eq!((&coarse.paths, &coarse.triangles), (&alone.paths, &alone.triangles));
            assert_eq!(coarse.rest, own.rest[..coarse.rest.len()]);
            assert_eq!(coarse.particle, own.particle[..coarse.particle.len()]);
        }
        let halves = own.halves();
        let first = own.coarser[0].rest.len();
        assert_eq!(first + halves.len(), own.rest.len());
        for (at, [a, b]) in halves.into_iter().enumerate() {
            assert!((a as usize) < first + at && (b as usize) < first + at);
            for axis in 0..3 {
                let middle = (own.rest[a as usize][axis] + own.rest[b as usize][axis]) * 0.5;
                assert!((middle - own.rest[first + at][axis]).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn a_ribbon_becomes_a_line() {
        let (positions, triangles, _) = square();
        let (keep, merge) = ([0, 0, 128, 0], [0, 0, 255, 0]);
        let own =
            Sheet::of(&positions, &triangles, &[keep, merge, merge, keep], &[], (&MARKS, 257));
        assert_eq!((own.triangles.len(), own.ropes.len()), (0, 1));
        assert_eq!((own.rest.len(), own.edges.len()), (2, 1));
    }
}
