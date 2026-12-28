//! What is joined corner to corner: a wall, a barrel, a leaf (model_parts._connected).
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// Triangles on the vertices of one mesh.
pub struct Mesh<'a> {
    pub x: &'a [f32],
    pub y: &'a [f32],
    pub z: &'a [f32],
    pub corners: &'a [u32],
    pub first: u32,
}

/// The groups in the order of their first triangle, each with its triangles in turn.
pub struct Joined {
    pub triangles: Vec<u32>,
    /// One past the last triangle of each group.
    pub ends: Vec<u32>,
    /// (group, record) of each of the `boxes`.
    pub owners: Vec<[u32; 2]>,
    /// The lowest x, y and z of its corners, then the highest.
    pub boxes: Vec<[f64; 6]>,
}

const NONE: u32 = u32::MAX;

/// The groups of *meshes*; None for what Python has to do: a corner without a vertex, a place
/// that is no number, or *records* that do not fit.
pub fn find(meshes: &[Mesh], records: Option<&[u32]>) -> Option<Joined> {
    let count: usize = meshes.iter().map(|mesh| mesh.corners.len()).sum();
    if count >= NONE as usize || records.is_some_and(|own| own.len() != count) {
        return None;
    }
    let mut points = Points::default();
    let mut parent: Vec<u32> = Vec::new();
    let mut ends = Vec::with_capacity(count / 3); // a point of each triangle
    for mesh in meshes {
        mesh.first.checked_add(u32::try_from(mesh.corners.len() / 3).ok()?)?;
        let known = points.of(mesh);
        for triple in mesh.corners.as_chunks::<3>().0 {
            let mut roots = [0; 3];
            for (found, &vertex) in roots.iter_mut().zip(triple) {
                let number = points.number(known, mesh, vertex)?;
                if number as usize == parent.len() {
                    parent.push(number);
                }
                *found = root(&mut parent, number);
            }
            let least = roots[0].min(roots[1]).min(roots[2]);
            for own in roots {
                parent[own as usize] = least;
            }
            ends.push(least);
        }
    }
    let mut group_of = vec![NONE; parent.len()];
    let mut sizes: Vec<u32> = Vec::new();
    for own in &mut ends {
        let top = root(&mut parent, *own) as usize;
        if group_of[top] == NONE {
            group_of[top] = sizes.len() as u32;
            sizes.push(0);
        }
        *own = group_of[top];
        sizes[*own as usize] += 1;
    }
    Some(sorted(meshes, records, &ends, &sizes))
}

fn root(parent: &mut [u32], mut number: u32) -> u32 {
    while parent[number as usize] != number {
        let next = parent[parent[number as usize] as usize];
        parent[number as usize] = next;
        number = next;
    }
    number
}

/// *groups*: that of each triangle; *sizes*: how many each has.
fn sorted(meshes: &[Mesh], records: Option<&[u32]>, groups: &[u32], sizes: &[u32]) -> Joined {
    let mut next = Vec::with_capacity(sizes.len());
    let mut total = 0;
    for size in sizes {
        next.push(total);
        total += size;
    }
    let mut found = Joined {
        triangles: vec![0; groups.len()],
        ends: next.iter().zip(sizes).map(|(start, size)| start + size).collect(),
        owners: Vec::new(),
        boxes: Vec::new(),
    };
    let mut box_of: HashMap<u64, usize, Fast> = HashMap::default();
    let mut last = (u64::MAX, 0);
    let mut at = 0; // the triangle's place among all that were given
    for mesh in meshes {
        for (own, triple) in mesh.corners.as_chunks::<3>().0.iter().enumerate() {
            let group = groups[at];
            let place = &mut next[group as usize];
            found.triangles[*place as usize] = mesh.first + own as u32;
            *place += 1;
            for (corner, &vertex) in triple.iter().enumerate() {
                let record = records.map_or(0, |all| all[at * 3 + corner]);
                let key = u64::from(group) << 32 | u64::from(record);
                if key != last.0 {
                    let number = *box_of.entry(key).or_insert_with(|| {
                        found.owners.push([group, record]);
                        found.boxes.push(NOTHING);
                        found.boxes.len() - 1
                    });
                    last = (key, number);
                }
                let vertex = vertex as usize;
                widen(&mut found.boxes[last.1], [mesh.x[vertex], mesh.y[vertex], mesh.z[vertex]]);
            }
            at += 1;
        }
    }
    found
}

const NOTHING: [f64; 6] = [
    f64::INFINITY,
    f64::INFINITY,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NEG_INFINITY,
    f64::NEG_INFINITY,
];

fn widen(around: &mut [f64; 6], point: [f32; 3]) {
    for (axis, value) in point.into_iter().enumerate() {
        let value = f64::from(value);
        if value < around[axis] {
            around[axis] = value;
        }
        if value > around[axis + 3] {
            around[axis + 3] = value;
        }
    }
}

/// Numbers the places in space: corners of several meshes in one place are one point.
#[derive(Default)]
struct Points {
    numbers: HashMap<[u32; 3], u32, Fast>,
    /// Where a mesh keeps its vertices -> the place of its list in `known`.
    meshes: HashMap<(*const f32, *const f32, *const f32, usize), usize>,
    /// The number of each vertex of a mesh, NONE before it was asked for.
    known: Vec<Vec<u32>>,
}

impl Points {
    fn of(&mut self, mesh: &Mesh) -> usize {
        let key = (mesh.x.as_ptr(), mesh.y.as_ptr(), mesh.z.as_ptr(), mesh.x.len());
        *self.meshes.entry(key).or_insert_with(|| {
            self.known.push(vec![NONE; mesh.x.len()]);
            self.known.len() - 1
        })
    }

    fn number(&mut self, known: usize, mesh: &Mesh, vertex: u32) -> Option<u32> {
        let own = self.known[known].get_mut(vertex as usize)?;
        if *own == NONE {
            let vertex = vertex as usize;
            let place = [mesh.x[vertex], mesh.y[vertex], mesh.z[vertex]];
            if place.iter().any(|value| value.is_nan()) {
                return None;
            }
            let next = self.numbers.len() as u32;
            // -0.0 is 0.0, as in Python.
            *own = *self.numbers.entry(place.map(|value| (value + 0.0).to_bits())).or_insert(next);
        }
        Some(*own)
    }
}

pub type Fast = BuildHasherDefault<Mixed>;

/// A quick hash for a few whole numbers; nobody from outside chooses them.
#[derive(Default)]
pub struct Mixed(u64);

impl Mixed {
    fn add(&mut self, value: u64) {
        self.0 = (self.0.rotate_left(26) ^ value).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
}

impl Hasher for Mixed {
    fn finish(&self) -> u64 {
        self.0 ^ self.0 >> 32
    }

    fn write(&mut self, bytes: &[u8]) {
        for some in bytes.chunks(8) {
            let mut whole = [0; 8];
            whole[..some.len()].copy_from_slice(some);
            self.add(u64::from_le_bytes(whole));
        }
    }

    fn write_u32(&mut self, value: u32) {
        self.add(u64::from(value));
    }

    fn write_i64(&mut self, value: i64) {
        self.add(value as u64);
    }

    fn write_u64(&mut self, value: u64) {
        self.add(value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const X: [f32; 7] = [0.0, 1.0, 0.0, 5.0, 6.0, 5.0, -0.0];
    const Y: [f32; 7] = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0];
    const Z: [f32; 7] = [0.0; 7];

    fn mesh(corners: &[u32], first: u32) -> Mesh<'_> {
        Mesh { x: &X, y: &Y, z: &Z, corners, first }
    }

    #[test]
    fn what_shares_a_place_is_one_also_from_another_mesh() {
        let found = find(&[mesh(&[0, 1, 2, 3, 4, 5], 10), mesh(&[6, 6, 6], 90)], None).unwrap();
        assert_eq!(found.triangles, [10, 90, 11]);
        assert_eq!(found.ends, [2, 3]);
        assert_eq!(found.owners, [[0, 0], [1, 0]]);
        assert_eq!(found.boxes[1], [5.0, 0.0, 0.0, 6.0, 1.0, 0.0]);
    }

    #[test]
    fn a_triangle_between_two_groups_joins_them() {
        let found = find(&[mesh(&[0, 1, 2, 3, 4, 5, 2, 3, 3], 0)], None).unwrap();
        assert_eq!((found.triangles, found.ends), (vec![0, 1, 2], vec![3]));
    }

    #[test]
    fn each_record_of_a_group_has_a_box() {
        let found = find(&[mesh(&[0, 1, 2], 0)], Some(&[7, 7, 3])).unwrap();
        assert_eq!(found.owners, [[0, 7], [0, 3]]);
        assert_eq!(found.boxes[1], [0.0, 1.0, 0.0, 0.0, 1.0, 0.0]);
    }

    #[test]
    fn what_does_not_fit_is_refused() {
        assert!(find(&[mesh(&[0, 1, 7], 0)], None).is_none());
        assert!(find(&[mesh(&[0, 1, 2], 0)], Some(&[1])).is_none());
        let nan = [f32::NAN; 7];
        let broken = Mesh { x: &nan, y: &Y, z: &Z, corners: &[0, 1, 2], first: 0 };
        assert!(find(&[broken], None).is_none());
    }
}
