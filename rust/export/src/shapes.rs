//! The meshes of the games as glTF has them.
use anno_files::game::Which;
use anno_files::ground::{Follow, Stands};
use anno_files::json::Json;
use anno_files::material::Material;
use anno_files::rdm::{Group, Mesh, Model};
use anno_files::skeleton::Matrix;
use anno_render::matrix::{back, moved, unit};

use crate::glb::{CORNERS, Glb, object};

/// Triangles in the file that have one material: its slot, their corners and which of them they join.
pub struct Piece {
    slot: usize,
    attributes: Json,
    indices: Json,
}

/// Write the corners of *own* into the file, without the slots that are not *seen*. *is_held*: joints hold it.
pub fn pieces(
    own: &Model,
    is_held: bool,
    seen: impl Fn(usize) -> bool,
    glb: &mut Glb,
) -> Vec<Piece> {
    let mut found = Vec::new();
    for mesh in &own.meshes {
        let count = mesh.positions.len();
        let groups: Vec<(&Group, &[u32])> = mesh
            .groups
            .iter()
            .filter_map(|group| {
                let first = group.first as usize;
                let corners = mesh.indices.get(first..first + group.count as usize)?;
                let corners = &corners[..corners.len() / 3 * 3];
                let is_whole =
                    !corners.is_empty() && corners.iter().all(|&at| (at as usize) < count);
                (is_whole && seen(group.material as usize)).then_some((group, corners))
            })
            .collect();
        if groups.is_empty() {
            continue;
        }
        let attributes = Json::Object(corners(mesh, is_held, glb));
        found.extend(groups.into_iter().map(|(group, corners)| Piece {
            slot: group.material as usize,
            attributes: attributes.clone(),
            indices: glb.longs(corners).into(),
        }));
    }
    found
}

/// The number of a mesh of these *pieces*; None: there are none. *material*: the number of a slot's material.
pub fn add(
    pieces: &[Piece],
    name: &str,
    material: impl Fn(usize) -> Option<usize>,
    glb: &mut Glb,
) -> Option<usize> {
    let one = |own: &Piece| {
        let mut found = vec![
            ("attributes".to_owned(), own.attributes.clone()),
            ("indices".to_owned(), own.indices.clone()),
            // By it the scripts of Blender find the same material in a model that the add-on made.
            ("extras".to_owned(), object([("slot", own.slot.into())])),
        ];
        found.extend(material(own.slot).map(|own| ("material".to_owned(), own.into())));
        Json::Object(found)
    };
    (!pieces.is_empty()).then(|| {
        let pieces = pieces.iter().map(one).collect();
        glb.meshes.push(object([("name", name.into()), ("primitives", Json::List(pieces))]));
        glb.meshes.len() - 1
    })
}

/// *own* as it stands on the ground; None: that changes nothing. *place*: where it stands.
pub fn stood(
    own: &Model,
    materials: &[Material],
    place: &Matrix,
    stands: Stands,
    which: Which,
) -> Option<Model> {
    let out = back(place)?;
    let (mut found, mut is_changed) = (own.clone(), false);
    for (mesh, new) in own.meshes.iter().zip(&mut found.meshes) {
        for group in &mesh.groups {
            let follow = materials.get(group.material as usize).and_then(|own| own.follow);
            // Without colours nothing says how much a corner follows: it keeps its height.
            let is_told =
                |own: &Follow| !mesh.colors.is_empty() || !own.is_weighted && !own.has_pivots;
            let Some(follow) = follow.filter(is_told) else { continue };
            let first = group.first as usize;
            for &at in mesh.indices.get(first..first + group.count as usize).unwrap_or_default() {
                let Some(&corner) = mesh.positions.get(at as usize) else { continue };
                let color = mesh.colors.get(at as usize).copied().unwrap_or([0; 4]);
                let height = moved(place, corner.map(f64::from))[1];
                let [drop, _] = stands.lowers(follow, color, which, height, place[13]);
                if drop != 0.0 {
                    // Straight down, in the space of its mesh.
                    let down = [out[4], out[5], out[6]];
                    new.positions[at as usize] =
                        std::array::from_fn(|axis| corner[axis] - (down[axis] * drop) as f32);
                    is_changed = true;
                }
            }
        }
    }
    is_changed.then_some(found)
}

/// The colour of each corner, and what broken pieces fly by where that is more than a colour.
pub const SAID: &str = "_ANNO_COLOR";
const PIVOT: &str = "_ANNO_PIVOT";

fn corners(own: &Mesh, is_held: bool, glb: &mut Glb) -> Vec<(String, Json)> {
    let count = own.positions.len();
    let mut found =
        vec![("POSITION".to_owned(), Json::from(glb.floats(&own.positions, Some(CORNERS), true)))];
    let mut add = |name: String, number: usize| found.push((name, number.into()));
    if own.normals.len() == count {
        // glTF wants them one long.
        let normals: Vec<[f32; 3]> =
            own.normals.iter().map(|&way| long(way, [0.0, 1.0, 0.0])).collect();
        add("NORMAL".into(), glb.floats(&normals, Some(CORNERS), false));
        if own.tangents.len() == count {
            // The games store it against the picture's u and turn it in their shaders; the third direction, against its
            // v, is that of glTF: with the other two turned, its side turns too.
            let one = |&[x, y, z, side]: &[f32; 4]| {
                let [x, y, z] = long([x, y, z], [-1.0, 0.0, 0.0]);
                [-x, -y, -z, if side < 0.0 { 1.0 } else { -1.0 }]
            };
            let tangents: Vec<[f32; 4]> = own.tangents.iter().map(one).collect();
            add("TANGENT".into(), glb.floats(&tangents, Some(CORNERS), false));
        }
    }
    for (number, places) in [&own.uvs, &own.second_uvs].into_iter().enumerate() {
        if places.len() == count {
            add(format!("TEXCOORD_{number}"), glb.floats(places, Some(CORNERS), false));
        }
    }
    // What the corners say of wind and ground, 0 to 1 as the shaders of the games read it. Blender makes an attribute of
    // every name that begins with "_"; as floats, because it does not read bytes exactly.
    if own.colors.len() == count && count > 0 {
        let shares: Vec<[f32; 4]> =
            own.colors.iter().map(|own| own.map(|own| f32::from(own) / 255.0)).collect();
        add(SAID.into(), glb.floats(&shares, Some(CORNERS), false));
        // Pieces that fly do so by the same numbers, which can be larger than a colour holds.
        let is_more = |(own, share): (&[f32; 3], &[f32; 4])| own[..] != share[..3];
        if own.pivots.len() == count && own.pivots.iter().zip(&shares).any(is_more) {
            add(PIVOT.into(), glb.floats(&own.pivots, Some(CORNERS), false));
        }
    }
    if is_held {
        let sets: Vec<_> = own
            .influences
            .iter()
            .filter(|own| own.joints.len() == count && own.weights.len() == count)
            .collect();
        if sets.is_empty() {
            // What nothing holds follows the first joint.
            add("JOINTS_0".into(), glb.bytes(&vec![[0; 4]; count]));
            add(
                "WEIGHTS_0".into(),
                glb.floats(&vec![[1.0_f32, 0.0, 0.0, 0.0]; count], Some(CORNERS), false),
            );
        }
        let sum =
            |at: usize| sets.iter().flat_map(|own| own.weights[at]).map(f32::from).sum::<f32>();
        let sums: Vec<f32> = (0..count).map(sum).collect();
        for (number, own) in sets.iter().enumerate() {
            let weight = |at: usize| match sums[at] {
                0.0 if number == 0 => [1.0, 0.0, 0.0, 0.0],
                0.0 => [0.0; 4],
                sum => own.weights[at].map(|own| f32::from(own) / sum),
            };
            let weights: Vec<[f32; 4]> = (0..count).map(weight).collect();
            let used = |at: usize| {
                std::array::from_fn(
                    |part| if weights[at][part] > 0.0 { own.joints[at][part] } else { 0 },
                )
            };
            let joints: Vec<[u8; 4]> = (0..count).map(used).collect();
            add(format!("JOINTS_{number}"), glb.bytes(&joints));
            add(format!("WEIGHTS_{number}"), glb.floats(&weights, Some(CORNERS), false));
        }
    }
    found
}

/// *way* one long; one without any length becomes *without*.
fn long(way: [f32; 3], without: [f32; 3]) -> [f32; 3] {
    let way = way.map(f64::from);
    if way.iter().map(|own| own * own).sum::<f64>() < 1e-12 {
        without
    } else {
        unit(way).map(|own| own as f32)
    }
}

/// *own* as it is while its joints stand like *pose*.
pub fn posed(own: &Model, pose: &[Matrix]) -> Model {
    let mut found = own.clone();
    for mesh in &mut found.meshes {
        let sets = std::mem::take(&mut mesh.influences);
        let sum_of = |at: usize, own: [f32; 3], is_place: bool| {
            let (mut sum, mut whole) = ([0.0; 3], 0.0);
            for (joints, weights) in
                sets.iter().filter_map(|own| Some((own.joints.get(at)?, own.weights.get(at)?)))
            {
                for (&joint, &weight) in joints.iter().zip(weights).filter(|own| *own.1 > 0) {
                    let Some(matrix) = pose.get(usize::from(joint)) else { continue };
                    let there = moved(matrix, own.map(f64::from));
                    let from =
                        if is_place { [0.0; 3] } else { [matrix[12], matrix[13], matrix[14]] };
                    (0..3).for_each(|axis| {
                        sum[axis] += (there[axis] - from[axis]) * f64::from(weight)
                    });
                    whole += f64::from(weight);
                }
            }
            if whole > 0.0 { sum.map(|own| (own / whole) as f32) } else { own }
        };
        for (at, place) in mesh.positions.iter_mut().enumerate() {
            *place = sum_of(at, *place, true);
        }
        for (at, way) in mesh.normals.iter_mut().enumerate() {
            *way = sum_of(at, *way, false);
        }
        for (at, way) in mesh.tangents.iter_mut().enumerate() {
            let [x, y, z] = sum_of(at, [way[0], way[1], way[2]], false);
            *way = [x, y, z, way[3]];
        }
    }
    found
}

/// Where in its picture that place of a decal's square lies.
pub fn on_a_decal([x, z]: [f32; 2]) -> [f32; 2] {
    [0.5 + 0.5 * x, 0.5 - 0.5 * z]
}

/// What a decal lies on: from -1 to 1 along x and z, seen from above (`parts::Kind::Decal`).
pub fn flat_square() -> Model {
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let mesh = Mesh {
        positions: corners.map(|[x, z]| [x, 0.0, z]).to_vec(),
        normals: vec![[0.0, 1.0, 0.0]; 4],
        uvs: corners.map(on_a_decal).to_vec(),
        indices: vec![0, 2, 1, 0, 3, 2],
        groups: vec![Group { material: 0, first: 0, count: 6 }],
        ..Mesh::default()
    };
    Model { meshes: vec![mesh], materials: Vec::new(), skeleton: Vec::new(), is_skinned: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_corners_say_is_written() {
        let mesh = |pivots: Vec<[f32; 3]>| Mesh {
            positions: vec![[0.0; 3]; 2],
            colors: vec![[0, 51, 255, 102], [255, 0, 0, 0]],
            pivots,
            ..Mesh::default()
        };
        let names = |own: Mesh| -> Vec<String> {
            corners(&own, false, &mut Glb::default()).into_iter().map(|own| own.0).collect()
        };
        assert_eq!(names(mesh(vec![])), ["POSITION", SAID]);
        let same = vec![[0.0, 0.2, 1.0], [1.0, 0.0, 0.0]];
        assert_eq!(names(mesh(same)), ["POSITION", SAID]);
        assert_eq!(names(mesh(vec![[-3.0, 0.0, 9.0]; 2])), ["POSITION", SAID, PIVOT]);
        assert_eq!(names(Mesh { colors: vec![], ..mesh(vec![]) }), ["POSITION"]);
    }

    #[test]
    fn what_follows_the_ground_goes_down_with_it() {
        let group = Group { material: 0, first: 0, count: 3 };
        let mesh = Mesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 2.0, 1.0]],
            // Red says how much a corner of Anno 1800 stays.
            colors: vec![[0, 0, 0, 0], [255, 0, 0, 0], [0, 0, 0, 0]],
            indices: vec![0, 1, 2],
            groups: vec![group],
            ..Mesh::default()
        };
        let own =
            Model { meshes: vec![mesh], materials: vec![], skeleton: vec![], is_skinned: false };
        let follow = Follow { is_weighted: true, ..Follow::default() };
        let material = Material { follow: Some(follow), ..Material::default() };
        // Twice as large and three above the ground.
        let place: Matrix = std::array::from_fn(|at| match at {
            0 | 5 | 10 => 2.0,
            15 => 1.0,
            _ => 0.0,
        });
        let stands = Stands { above: 3.0, ..Stands::default() };
        let found = stood(&own, &[material], &place, stands, Which::Anno1800).unwrap();
        let heights: Vec<f32> = found.meshes[0].positions.iter().map(|own| own[1]).collect();
        assert_eq!(heights, [-1.5, 0.0, 0.5]);
        let fixed = stood(&own, &[Material::default()], &place, stands, Which::Anno1800);
        assert!(fixed.is_none());
    }
}
