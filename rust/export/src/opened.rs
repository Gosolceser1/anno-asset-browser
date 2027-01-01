//! A GLB file that was saved in Blender, read again: its triangles where they stand and its
//! materials (`GlbModel` of app/mesh_viewer.py, for what such a file has). It stands still: a mesh
//! on joints is as its joints stand in the file. Not read: animations, glow, and moved places on
//! the pictures.
use std::collections::HashSet;

use anno_files::json::Json;
use anno_files::material::Alpha;
use anno_files::rdm::{Group, Mesh};
use anno_files::skeleton::Matrix;
use anno_render::matrix::{moved, times};

use crate::glb::{BYTES_CHUNK, JSON_CHUNK, MAGIC};

#[rustfmt::skip]
const UNMOVED: Matrix =
    [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
/// Materials whose alpha cuts something out (`_CUTOUT_WORDS` of app/blender_project.py).
const CUT: [&str; 13] = [
    "plant",
    "leaf",
    "leaves",
    "foliage",
    "grass",
    "ivy",
    "vine",
    "palm",
    "cutout",
    "fence",
    "hair",
    "cloth_alpha",
    "decal",
];
const TRIANGLES: f64 = 4.0;

/// A material; the pictures are numbers of `Saved::pictures`.
#[derive(Clone, Debug, Default)]
pub struct Look {
    pub name: String,
    pub color: [f64; 3],
    pub opacity: f64,
    pub alpha: Alpha,
    pub is_double_sided: bool,
    pub diffuse: Option<usize>,
    pub normal: Option<usize>,
    /// Its green counts up the picture, as our own files have it; those that the add-on made have the games' own.
    pub is_green_up: bool,
    /// Shade, roughness and metal.
    pub rough: Option<usize>,
    /// Without that picture.
    pub roughness: f64,
}

#[derive(Default)]
pub struct Saved {
    /// Each in one group with the number of its material.
    pub pieces: Vec<(Matrix, Mesh)>,
    pub looks: Vec<Look>,
    /// PNG or JPG files.
    pub pictures: Vec<Vec<u8>>,
    /// What could not be read.
    pub problems: Vec<String>,
}

struct File<'a> {
    own: &'a Json,
    bytes: &'a [u8],
}

fn list<'a>(own: &'a Json, name: &str) -> &'a [Json] {
    if let Some(Json::List(own)) = own.get(name) { own } else { &[] }
}

fn whole(own: &Json, name: &str) -> Option<usize> {
    own.get(name)?.number().map(|own| own as usize)
}

fn numbers(own: Option<&Json>) -> Vec<f64> {
    let Some(Json::List(own)) = own else { return Vec::new() };
    own.iter().filter_map(Json::number).collect()
}

/// Where a node stands on the one above it.
fn matrix(node: &Json) -> Matrix {
    if let Ok(own) = numbers(node.get("matrix")).try_into() {
        return own;
    }
    let [x, y, z, w] = numbers(node.get("rotation")).try_into().unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let [a, b, c]: [f64; 3] = numbers(node.get("scale")).try_into().unwrap_or([1.0; 3]);
    let [u, v, s]: [f64; 3] = numbers(node.get("translation")).try_into().unwrap_or([0.0; 3]);
    let across = [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + z * w), 2.0 * (x * z - y * w)];
    let up = [2.0 * (x * y - z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + x * w)];
    let out = [2.0 * (x * z + y * w), 2.0 * (y * z - x * w), 1.0 - 2.0 * (x * x + y * y)];
    let [across, up, out] =
        [(across, a), (up, b), (out, c)].map(|(own, size)| own.map(|part| part * size));
    [
        across[0], across[1], across[2], 0.0, up[0], up[1], up[2], 0.0, out[0], out[1], out[2],
        0.0, u, v, s, 1.0,
    ]
}

impl<'a> File<'a> {
    /// The bytes of a view.
    fn view(&self, number: usize) -> Option<(&'a [u8], &'a Json)> {
        let own = list(self.own, "bufferViews").get(number)?;
        let at = whole(own, "byteOffset").unwrap_or(0);
        Some((self.bytes.get(at..at.checked_add(whole(own, "byteLength")?)?)?, own))
    }

    /// The rows of an accessor, N numbers each. None: it is damaged, or packed in another way.
    fn rows<const N: usize>(&self, number: usize) -> Option<Vec<[f64; N]>> {
        let own = list(self.own, "accessors").get(number)?;
        let (bytes, view) = self.view(whole(own, "bufferView")?)?;
        let kind = whole(own, "componentType")?;
        let size = match kind {
            5120 | 5121 => 1,
            5122 | 5123 => 2,
            5125 | 5126 => 4,
            _ => return None,
        };
        let has = match own.get("type")?.text()? {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            "MAT4" => 16,
            _ => return None,
        };
        if has < N || own.get("sparse").is_some() {
            return None;
        }
        let is_share = own.get("normalized").and_then(Json::is).unwrap_or(false);
        let step = whole(view, "byteStride").unwrap_or(size * has);
        let from = whole(own, "byteOffset").unwrap_or(0);
        let one = |at: usize| -> Option<f64> {
            let own = bytes.get(at..at + size)?;
            let (value, most) = match kind {
                5120 => (f64::from(own[0] as i8), 127.0),
                5121 => (f64::from(own[0]), 255.0),
                5122 => (f64::from(i16::from_le_bytes(own.try_into().ok()?)), 32767.0),
                5123 => (f64::from(u16::from_le_bytes(own.try_into().ok()?)), 65535.0),
                5125 => (f64::from(u32::from_le_bytes(own.try_into().ok()?)), 1.0),
                _ => (f64::from(f32::from_le_bytes(own.try_into().ok()?)), 1.0),
            };
            Some(if is_share { (value / most).max(-1.0) } else { value })
        };
        let row = |number: usize| {
            let mut found = [0.0; N];
            for (part, own) in found.iter_mut().enumerate() {
                *own = one(from + number * step + part * size)?;
            }
            Some(found)
        };
        (0..whole(own, "count")?).map(row).collect()
    }

    fn look(&self, own: &Json, number: usize) -> Look {
        let picture = |path: &[&str]| {
            let texture = whole(own.at(path)?, "index")?;
            whole(list(self.own, "textures").get(texture)?, "source")
        };
        let name = own.get("name").and_then(Json::text).map(String::from);
        let name = name.unwrap_or_else(|| format!("material {number}"));
        let surface = "pbrMetallicRoughness";
        let color = numbers(own.at(&[surface, "baseColorFactor"]));
        let [red, green, blue, opacity] = color.try_into().unwrap_or([1.0; 4]);
        let limit = own.get("alphaCutoff").and_then(Json::number).unwrap_or(0.5);
        let low = name.to_lowercase();
        // What was exported by us says it still, under the name of blends.rs.
        let said = own.at(&["extras", "annoRda"]);
        let said_limit = said.and_then(|own| own.get("alphaCutoff")?.number());
        let alpha = match own.get("alphaMode").and_then(Json::text) {
            Some("MASK") => Alpha::Mask(limit),
            _ if said.and_then(|own| own.get("alphaMode")?.text()) == Some("MASK") => {
                Alpha::Mask(said_limit.unwrap_or(limit))
            }
            // Blender calls all of them so whose alpha is connected; the games only cut with it.
            Some("BLEND") if CUT.iter().any(|own| low.contains(own)) => Alpha::Mask(0.5),
            _ => Alpha::Opaque,
        };
        let roughness = own.at(&[surface, "roughnessFactor"]).and_then(Json::number);
        Look {
            color: [red, green, blue],
            opacity: if alpha == Alpha::Opaque { 1.0 } else { opacity },
            alpha,
            is_double_sided: own.get("doubleSided").and_then(Json::is).unwrap_or(false),
            diffuse: picture(&[surface, "baseColorTexture"]),
            normal: picture(&["normalTexture"]),
            is_green_up: said.and_then(|own| own.get("isGreenUp")?.is()).unwrap_or(false),
            rough: picture(&[surface, "metallicRoughnessTexture"]),
            roughness: roughness.unwrap_or(1.0),
            name,
        }
    }

    /// One part of a mesh; None: it has no triangles, or they cannot be read.
    fn piece(&self, own: &Json, joints: Option<&[Matrix]>) -> Option<Mesh> {
        if own.get("mode").and_then(Json::number).is_some_and(|own| own != TRIANGLES) {
            return None;
        }
        let has = |name: &str| whole(own.get("attributes")?, name);
        let mut positions = self.rows::<3>(has("POSITION")?)?;
        let mut normals =
            has("NORMAL").and_then(|own| self.rows::<3>(own)).unwrap_or_else(Vec::new);
        let indices = match whole(own, "indices") {
            Some(own) => self.rows::<1>(own)?.iter().map(|own| own[0] as u32).collect(),
            None => (0..positions.len() as u32).collect::<Vec<_>>(),
        };
        if indices.iter().any(|&own| own as usize >= positions.len()) {
            return None;
        }
        if let Some(joints) = joints {
            let (on, shares) =
                (self.rows::<4>(has("JOINTS_0")?)?, self.rows::<4>(has("WEIGHTS_0")?)?);
            for (at, (on, shares)) in on.iter().zip(&shares).enumerate().take(positions.len()) {
                let sum: f64 = shares.iter().sum();
                if sum <= 0.0 {
                    continue;
                }
                let all = on.iter().zip(shares);
                let all =
                    all.filter_map(|(&own, share)| Some((joints.get(own as usize)?, share / sum)));
                let all: Vec<_> = all.collect();
                let whole: Matrix =
                    std::array::from_fn(|at| all.iter().map(|(own, share)| own[at] * share).sum());
                let place = |own: [f64; 3]| {
                    let [x, y, z, _] = moved(&whole, own);
                    [x, y, z]
                };
                let from = place([0.0; 3]);
                positions[at] = place(positions[at]);
                if let Some(own) = normals.get_mut(at) {
                    let to = place(*own);
                    *own = std::array::from_fn(|axis| to[axis] - from[axis]);
                }
            }
        }
        let count = indices.len() as u32 / 3 * 3;
        let material = whole(own, "material").unwrap_or(0) as u32;
        let uvs = has("TEXCOORD_0").and_then(|own| self.rows::<2>(own)).unwrap_or_default();
        Some(Mesh {
            positions: positions.iter().map(|own| own.map(|part| part as f32)).collect(),
            normals: normals.iter().map(|own| own.map(|part| part as f32)).collect(),
            uvs: uvs.iter().map(|own| own.map(|part| part as f32)).collect(),
            indices,
            groups: vec![Group { material, first: 0, count }],
            ..Mesh::default()
        })
    }
}

/// The two parts of the file.
fn parts(file: &[u8]) -> Option<(Json, &[u8])> {
    let long =
        |at: usize| Some(u32::from_le_bytes(file.get(at..at + 4)?.try_into().ok()?) as usize);
    if !file.starts_with(MAGIC) || file.get(16..20)? != JSON_CHUNK {
        return None;
    }
    let end = 20 + long(12)?;
    let own = Json::read(std::str::from_utf8(file.get(20..end)?).ok()?.trim_end())?;
    let bytes = match file.get(end + 4..end + 8) {
        Some(kind) if kind == BYTES_CHUNK => file.get(end + 8..end + 8 + long(end)?)?,
        _ => &[],
    };
    Some((own, bytes))
}

/// What the corners of all meshes in the *file* say under that *name*.
#[cfg(test)]
pub(crate) fn said(file: &[u8], name: &str) -> Vec<[f64; 4]> {
    let (own, bytes) = parts(file).unwrap();
    let file = File { own: &own, bytes };
    let pieces = list(&own, "meshes").iter().flat_map(|own| list(own, "primitives"));
    let numbers = pieces.filter_map(|own| whole(own.get("attributes")?, name));
    numbers.flat_map(|own| file.rows::<4>(own).unwrap()).collect()
}

/// All that such a *file* shows.
pub fn read(file: &[u8]) -> Result<Saved, String> {
    let (own, bytes) = parts(file).ok_or("it is no GLB file, or it is damaged")?;
    let file = File { own: &own, bytes };
    let nodes = list(&own, "nodes");
    let scene = list(&own, "scenes").get(whole(&own, "scene").unwrap_or(0));
    let mut left: Vec<(usize, Matrix)> = match scene {
        Some(own) => numbers(own.get("nodes")).iter().map(|&own| (own as usize, UNMOVED)).collect(),
        None => (0..nodes.len()).map(|own| (own, UNMOVED)).collect(),
    };
    left.reverse();
    let (mut seen, mut order) = (HashSet::new(), Vec::new());
    let mut stands = vec![UNMOVED; nodes.len()];
    while let Some((number, above)) = left.pop() {
        let Some(node) = nodes.get(number).filter(|_| seen.insert(number)) else { continue };
        if numbers(node.get("scale")) == [0.0; 3] {
            continue; // nothing of it is seen
        }
        stands[number] = times(&above, &matrix(node));
        order.push(number);
        let children = numbers(node.get("children"));
        left.extend(children.iter().rev().map(|&own| (own as usize, stands[number])));
    }
    let mut found = Saved::default();
    let materials = list(&own, "materials").iter().enumerate();
    found.looks = materials.map(|(number, own)| file.look(own, number)).collect();
    if found.looks.is_empty() {
        let name = "material 0".into();
        found.looks.push(Look { name, color: [1.0; 3], opacity: 1.0, ..Look::default() });
    }
    for (number, own) in list(&own, "images").iter().enumerate() {
        let bytes = whole(own, "bufferView").and_then(|own| file.view(own));
        if bytes.is_none() {
            found.problems.push(format!("picture {number} is not in the file"));
        }
        found.pictures.push(bytes.map_or_else(Vec::new, |own| own.0.to_vec()));
    }
    for number in order {
        let node = &nodes[number];
        let Some(mesh) = whole(node, "mesh").and_then(|at| list(&own, "meshes").get(at)) else {
            continue;
        };
        let skin = whole(node, "skin").and_then(|at| list(&own, "skins").get(at));
        let joints: Option<Vec<Matrix>> = skin.map(|own| {
            let ways = whole(own, "inverseBindMatrices").and_then(|own| file.rows::<16>(own));
            let on = numbers(own.get("joints"));
            let one = |(at, &joint): (usize, &f64)| {
                let stand = stands.get(joint as usize).unwrap_or(&UNMOVED);
                let way = ways.as_ref().and_then(|own| own.get(at));
                way.map_or(*stand, |way| times(stand, way))
            };
            on.iter().enumerate().map(one).collect()
        });
        let place = if joints.is_some() { UNMOVED } else { stands[number] };
        for own in list(mesh, "primitives") {
            match file.piece(own, joints.as_deref()) {
                Some(own) => found.pieces.push((place, own)),
                None => {
                    let name = node.get("name").and_then(Json::text).unwrap_or("?");
                    found.problems.push(format!("a part of {name} cannot be read"));
                }
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glb::{CORNERS, Glb, Node, object};

    #[test]
    fn what_was_written_is_read() {
        let mut own = Glb::default();
        let places =
            own.floats(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], Some(CORNERS), true);
        let order = own.longs(&[0, 1, 2]);
        let attributes = object([("POSITION", places.into())]);
        let part = object([("attributes", attributes), ("indices", order.into())]);
        own.meshes.push(object([("primitives", Json::List(vec![part]))]));
        let mut place = UNMOVED;
        place[12] = 5.0;
        own.nodes.push(Node { matrix: Some(place), children: vec![1], ..Node::default() });
        own.nodes.push(Node { mesh: Some(0), matrix: Some(place), ..Node::default() });
        let file = own.file(&[0], &[], "", object([("version", "2.0".into())])).unwrap();
        let found = read(&file).unwrap();
        assert_eq!(found.pieces.len(), 1);
        assert_eq!(found.pieces[0].0[12], 10.0);
        assert_eq!(found.pieces[0].1.indices, [0, 1, 2]);
        assert_eq!(found.pieces[0].1.positions[1], [1.0, 0.0, 0.0]);
        assert!(read(b"glTF").is_err());
    }

    #[test]
    fn leaves_stay_leaves() {
        let text = r#"{"name":"tree","extras":{"annoRda":{"alphaMode":"MASK","alphaCutoff":0.3}}}"#;
        let own = Json::read(text).unwrap();
        let file = File { own: &own, bytes: &[] };
        assert_eq!(file.look(&own, 0).alpha, Alpha::Mask(0.3));
        let own = Json::read(r#"{"name":"wall"}"#).unwrap();
        assert_eq!(file.look(&own, 0).alpha, Alpha::Opaque);
    }

    #[test]
    fn a_turn_is_a_matrix() {
        let half = std::f64::consts::FRAC_1_SQRT_2;
        let own = Json::read(&format!("{{\"rotation\":[0,0,{half},{half}],\"scale\":[2,1,1]}}"));
        let [x, y, ..] = moved(&matrix(&own.unwrap()), [1.0, 0.0, 0.0]);
        assert!(x.abs() < 1e-9 && (y - 2.0).abs() < 1e-9);
    }
}
