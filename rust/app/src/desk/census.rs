//! What the triangles of an object lack, for the Debug report: normals, texture corners, an area
//! (app/triangle_census.py and `model_health` of app/debug_tools.py). Each mesh is looked at once
//! and counts as often as it stands there.
use std::collections::{BTreeMap, BTreeSet};

use anno_files::game::Game;
use anno_files::parts::Part;
use anno_files::rdm::{self, Mesh};

use super::list::thousands;

/// A triangle with a smaller squared normal has no area.
const FLAT: f64 = 1e-14;
/// So many materials are named of those with flat triangles.
const WORST: usize = 3;

#[derive(Clone, Debug, Default, PartialEq)]
struct Census {
    triangles: usize,
    without_normals: usize,
    without_uvs: usize,
    /// By the number of the material.
    flat: BTreeMap<u32, usize>,
}

fn is_flat(corners: [[f32; 3]; 3]) -> bool {
    let [a, b, c] = corners.map(|own| own.map(f64::from));
    let way = |to: [f64; 3]| [to[0] - a[0], to[1] - a[1], to[2] - a[2]];
    let (u, v) = (way(b), way(c));
    let normal = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    normal.iter().map(|own| own * own).sum::<f64>() < FLAT
}

fn of(meshes: &[Mesh]) -> Census {
    let mut found = Census::default();
    for mesh in meshes {
        for group in &mesh.groups {
            let own = mesh.indices.iter().skip(group.first as usize).take(group.count as usize);
            let own: Vec<usize> = own.map(|&at| at as usize).collect();
            for &[a, b, c] in own.as_chunks::<3>().0 {
                let all = [a, b, c];
                found.triangles += 1;
                let lacks = |many: usize| usize::from(all.iter().any(|&at| at >= many));
                found.without_normals += lacks(mesh.normals.len());
                found.without_uvs += lacks(mesh.uvs.len());
                let corners = all.map(|at| mesh.positions.get(at).copied().unwrap_or_default());
                if is_flat(corners) {
                    *found.flat.entry(group.material).or_default() += 1;
                }
            }
        }
    }
    found
}

/// The lines about the triangles of all *parts*.
/// *unread* takes the meshes whose bytes come but do not say what they should.
pub fn lines(
    game: &Game,
    parts: &[Part],
    stops: &dyn Fn() -> bool,
    unread: &mut BTreeSet<String>,
) -> Vec<String> {
    let mut seen: BTreeMap<&str, Census> = BTreeMap::new();
    let (mut all, mut flat) = (Census::default(), BTreeMap::<String, usize>::new());
    for part in parts.iter().filter(|own| !own.mesh.is_empty()).take_while(|_| !stops()) {
        let own = seen.entry(&part.mesh).or_insert_with(|| {
            // Those without bytes are among what is missing.
            let Ok(bytes) = game.bytes(&part.mesh) else { return Census::default() };
            rdm::read(&bytes, false).map(|own| of(&own.meshes)).unwrap_or_else(|_| {
                unread.insert(part.mesh.clone());
                Census::default()
            })
        });
        all.triangles += own.triangles;
        all.without_normals += own.without_normals;
        all.without_uvs += own.without_uvs;
        for (&material, many) in &own.flat {
            let name = part.materials.get(material as usize).map(|own| own.name.clone());
            let name = name.filter(|own| !own.is_empty());
            let name = name.unwrap_or_else(|| format!("material {}", material + 1));
            *flat.entry(name).or_default() += many;
        }
    }
    told(&all, flat)
}

fn told(all: &Census, flat: BTreeMap<String, usize>) -> Vec<String> {
    let mut lines = vec![format!("Triangles: {}", thousands(all.triangles as usize))];
    if all.without_normals > 0 {
        lines.push(format!("  {} without normals: they look blocky", all.without_normals));
    }
    if all.without_uvs > 0 {
        lines.push(format!("  {} without a place in a texture", all.without_uvs));
    }
    let sum: usize = flat.values().sum();
    if sum > 0 {
        let mut worst: Vec<_> = flat.into_iter().collect();
        worst.sort_by_key(|own| std::cmp::Reverse(own.1));
        let worst: Vec<String> =
            worst.iter().take(WORST).map(|(name, many)| format!("{name} {many}")).collect();
        lines.push(format!("  {sum} without an area (most in: {})", worst.join(", ")));
    }
    lines
}

#[cfg(test)]
mod tests {
    use anno_files::rdm::Group;

    use super::*;

    #[test]
    fn a_flat_triangle_is_counted_with_its_material() {
        let mesh = Mesh {
            positions: vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [2.0, 0.0, 0.0]],
            normals: vec![[0.0, 0.0, 1.0]; 3],
            uvs: vec![[0.0; 2]; 4],
            indices: vec![0, 1, 2, 0, 1, 3],
            groups: vec![Group { material: 1, first: 0, count: 6 }],
            ..Mesh::default()
        };
        let own = of(&[mesh]);
        let wanted = Census {
            triangles: 2,
            without_normals: 1,
            without_uvs: 0,
            flat: BTreeMap::from([(1, 1)]),
        };
        assert_eq!(own, wanted);
        let lines = told(&own, BTreeMap::from([("wall".into(), 1)]));
        assert_eq!(lines.last().unwrap(), "  1 without an area (most in: wall 1)");
    }
}
