//! Finer cloth near the camera (`CClothEdgeTessellator`), read in each exe on its own and the same in both.
//! Anno1800.exe / Anno117.exe (analysed build):
//!
//! - `TessellateEdges` 0x141c7c330 / 0x1423075c0 splits the longest edge first (0x141cefd30 / 0x142307930: a list by
//!   length, of equal ones the last that came) until none is longer than the limit;
//! - 0x141c7d110 and 0x141c859c0 / 0x142308300 and 0x142310d80 make the new vertex halfway: what it has is the mean,
//!   its way to the pin is that of the nearer end and half the edge, and it is a pin only when the edge is marked;
//! - 0x141c7efd0 / 0x142309df0 marks an edge whose ends are of groups exactly one apart;
//! - 0x14f908470 / 0x14a296770 welds the middles of the two copies of a seam, and 0x141c7e240 / 0x14a2a1180 keeps an
//!   edge that pulls when one of its ends is a particle of its own.
use std::collections::{BTreeMap, BinaryHeap, HashMap};

use crate::solver::Point;

pub type Edge = [u32; 2];

/// Where something was before it was split: the number of a triangle, or of a rope.
pub type From = Option<u32>;

pub fn edge(a: u32, b: u32) -> Edge {
    if a < b { [a, b] } else { [b, a] }
}

#[derive(Default)]
pub struct Fine {
    pub positions: Vec<Point>,
    /// With the authored triangle that each is a piece of.
    pub triangles: Vec<([u32; 3], u32)>,
    /// Whether the middle of an edge is a pin too, and the rope that it is a piece of.
    pub edges: BTreeMap<Edge, (bool, From)>,
    pub pinned: Vec<bool>,
    /// The damage that each stands as a pin, and the most that the middle of an edge gets (`Tears`).
    pub tears: Vec<u8>,
    pub most: u32,
    /// With so many vertices it ends (`Marks`).
    pub room: usize,
    /// The vertex whose particle each one is.
    pub weld: Vec<u32>,
    pub anchors: Vec<u32>,
    pub paths: Vec<f64>,
    /// The two vertices that each new one is halfway between.
    pub blends: Vec<Edge>,
}

/// An edge that waits: the longest first, of equal ones the last that came.
#[derive(PartialEq)]
struct Waits {
    long: f32,
    came: u32,
    edge: Edge,
    about: (bool, From),
}

impl Eq for Waits {}

impl Ord for Waits {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.long.total_cmp(&other.long).then(self.came.cmp(&other.came))
    }
}

impl PartialOrd for Waits {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Fine {
    /// The games have it as a single number.
    fn long(&self, [a, b]: Edge) -> f32 {
        let (a, b) = (self.positions[a as usize], self.positions[b as usize]);
        a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum::<f64>().sqrt() as f32
    }

    /// Split every edge that is longer than *limit*. *order*: the edges as they are put into the list.
    pub fn split(&mut self, limit: f64, order: &mut Vec<Edge>) {
        let limit = limit as f32;
        let mut faces: HashMap<Edge, Vec<([u32; 3], u32)>> = HashMap::new();
        for &(own, from) in &self.triangles {
            for (a, b) in [(0, 1), (0, 2), (1, 2)] {
                faces.entry(edge(own[a], own[b])).or_default().push((own, from));
            }
        }
        let (mut waiting, mut came) = (BinaryHeap::new(), 0);
        let mut done: Vec<(Edge, (bool, From))> = Vec::new();
        for &own in order.iter() {
            let (long, about) = (self.long(own), self.edges[&own]);
            if long >= limit {
                came += 1;
                waiting.push(Waits { long, came, edge: own, about });
            } else {
                done.push((own, about));
            }
        }
        let mut halves: BTreeMap<Edge, u32> = BTreeMap::new();
        while self.positions.len() < self.room {
            let Some(Waits { edge: own, about, .. }) = waiting.pop() else { break };
            let new = self.halfway(own, about.0);
            halves.insert(own, new);
            let mut pieces = Vec::new();
            for (face, from) in faces.remove(&own).unwrap_or_default() {
                let at = (0..3).find(|&at| edge(face[at], face[(at + 1) % 3]) == own).unwrap_or(0);
                let [start, end, apex] = [0, 1, 2].map(|step| face[(at + step) % 3]);
                let (one, two) = ([start, new, apex], [end, apex, new]);
                for (side, piece) in [(edge(start, apex), one), (edge(end, apex), two)] {
                    let group = faces.entry(side).or_default();
                    if let Some(old) = group.iter_mut().find(|old| old.0 == face) {
                        *old = (piece, from);
                    }
                }
                faces.entry(edge(start, new)).or_default().push((one, from));
                faces.entry(edge(end, new)).or_default().push((two, from));
                faces.entry(edge(new, apex)).or_default().extend([(one, from), (two, from)]);
                pieces.push((edge(new, apex), (false, None)));
            }
            pieces.extend([(edge(own[0], new), about), (edge(own[1], new), about)]);
            for (own, about) in pieces {
                let long = self.long(own);
                if long > limit {
                    came += 1;
                    waiting.push(Waits { long, came, edge: own, about });
                } else {
                    done.push((own, about));
                }
            }
        }
        // As they would have been split next.
        while let Some(own) = waiting.pop() {
            done.push((own.edge, own.about));
        }
        order.clear();
        self.edges.clear();
        for (own, about) in done {
            if self.edges.insert(own, about).is_none() {
                order.push(own);
            }
        }
        self.triangles = faces.into_values().flatten().collect();
        self.triangles.sort_unstable();
        self.triangles.dedup();
        for ([a, b], &new) in &halves {
            let (one, two) = (self.weld[*a as usize], self.weld[*b as usize]);
            if one != *a && two != *b {
                self.weld[new as usize] = halves.get(&edge(one, two)).copied().unwrap_or(new);
            }
        }
    }

    fn halfway(&mut self, [a, b]: Edge, marked: bool) -> u32 {
        let new = self.positions.len() as u32;
        let half = f64::from((f64::from(self.long([a, b])) * 0.5) as f32);
        let (one, two) = (self.positions[a as usize], self.positions[b as usize]);
        self.positions.push([0, 1, 2].map(|axis| (one[axis] + two[axis]) * 0.5));
        self.blends.push([a, b]);
        let near = if self.paths[b as usize] <= self.paths[a as usize] { b } else { a } as usize;
        self.anchors.push(self.anchors[near]);
        self.paths.push(self.paths[near] + half);
        self.pinned.push(marked);
        self.tears.push((2 * u32::from(self.tears[a as usize])).min(self.most) as u8);
        self.weld.push(new);
        new
    }

    /// The edges that pull, between the vertices whose particles they join; copies are kept.
    pub fn pulls(&self) -> Vec<Edge> {
        let mut found: Vec<Edge> = self
            .edges
            .keys()
            .filter_map(|&[a, b]| {
                let (one, two) = (self.weld[a as usize], self.weld[b as usize]);
                ((one == a || two == b) && one != two).then(|| edge(one, two))
            })
            .collect();
        found.sort_unstable();
        found
    }
}
