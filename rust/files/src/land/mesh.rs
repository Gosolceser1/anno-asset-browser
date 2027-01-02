//! Installed 1800 terrain pages. The caller selects the island, level and page explicitly.
//! This does not pick a runtime LOD or infer the boundary of a mine from its building.
//! See ANNO1800-TERRAIN-MAP.md, "Coal example, shipped mesh page coverage".
use crate::filedb::{self, Entry, Held};
use crate::game::{Game, Which};

/// The packed input and the island-local metres consumed by vsTerrain. Keep all original
/// channels, including the normal and tangent bytes shared with the second texture coordinate.
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub packed: [u8; 16],
    pub position: [f64; 3],
}

/// A populated element of Meshes/map. Indices are local to this element.
#[derive(Debug)]
pub struct Cluster {
    pub cell: usize,
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u16>,
    pub material_bits: Option<u32>,
}

#[derive(Debug)]
pub struct Page {
    pub path: String,
    pub cells: usize,
    clusters: Vec<Cluster>,
}

/// Keep the source weights for interpolating material inputs without repacking a vertex.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corner {
    pub position: [f64; 3],
    pub weights: [f64; 3],
}

#[derive(Debug)]
pub struct Triangle {
    /// Index in Page::clusters and the three original vertices in that cluster.
    pub cluster: usize,
    pub source: [u16; 3],
    pub corners: [Corner; 3],
}

fn cluster(cell: usize, fields: &[Entry], unit: f64) -> Result<Option<Cluster>, String> {
    let v = filedb::bytes(fields, "Vertices").unwrap_or_default();
    let i = filedb::bytes(fields, "Indices").unwrap_or_default();
    if v.is_empty() && i.is_empty() {
        return Ok(None);
    }
    let (vertices, tail) = v.as_chunks::<16>();
    if !tail.is_empty() || vertices.is_empty() || i.is_empty() || !i.len().is_multiple_of(6) {
        return Err(format!("cell {cell}: {} vertex bytes and {} index bytes", v.len(), i.len()));
    }
    let indices: Vec<_> = i.as_chunks::<2>().0.iter().copied().map(u16::from_le_bytes).collect();
    if let Some(bad) = indices.iter().find(|&&n| usize::from(n) >= vertices.len()) {
        return Err(format!("cell {cell}: index {bad} outside {} vertices", vertices.len()));
    }
    let material_bits = filedb::bytes(fields, "UsedMaterialBits")
        .map(|value| value.try_into().map(u32::from_le_bytes))
        .transpose()
        .map_err(|_| format!("cell {cell}: invalid UsedMaterialBits"))?;
    let vertices = vertices
        .iter()
        .map(|&packed| {
            let word = |at: usize| f64::from(u16::from_le_bytes([packed[at], packed[at + 1]]));
            // functions_terrain_internal.fxh UNPACK_POSITION on PositionOS.xyz.
            let position = [word(0) * unit, word(2) / 256.0 - 128.0, word(4) * unit];
            Vertex { packed, position }
        })
        .collect();
    Ok(Some(Cluster { cell, vertices, indices, material_bits }))
}

impl Page {
    pub fn clusters(&self) -> &[Cluster] {
        &self.clusters
    }

    pub fn read_1800(
        game: &Game,
        island: &str,
        level: u32,
        [x, z]: [u32; 2],
    ) -> Result<Self, String> {
        if game.which != Which::Anno1800 {
            return Err("expected Anno 1800 terrain".into());
        }
        let (folder, name) = island.rsplit_once('/').ok_or("island folder")?;
        let name = name.strip_suffix(".a7m").ok_or("island file")?;
        let path = format!("{folder}/_gamedata/{name}/meshes/{level}/{x}x{z}.tmc");
        let raw = super::land_file(game, island)?;
        let doc = filedb::read(&raw).ok_or("rd3d.data")?;
        let terrain = filedb::child(&doc, "Terrain").ok_or("Terrain")?;
        let (_, unit) = super::metres(terrain)
            .filter(|(_, unit)| unit.is_finite() && *unit > 0.0)
            .ok_or("invalid terrain dimensions or unit scale")?;
        let data = game.bytes(&path)?;
        let root = filedb::read(&data).ok_or_else(|| format!("invalid FileDB: {path}"))?;
        let mesh = filedb::child(&root, "Meshes").ok_or_else(|| format!("Meshes: {path}"))?;
        let map = filedb::child(mesh, "map").ok_or_else(|| format!("Meshes/map: {path}"))?;
        let mut clusters = Vec::new();
        let mut cells = 0;
        for item in map {
            let Held::Nodes(fields) = &item.held else { continue };
            if let Some(own) =
                cluster(cells, fields, unit).map_err(|why| format!("{path}: {why}"))?
            {
                clusters.push(own);
            }
            cells += 1;
        }
        let expected = super::number(mesh, "width")
            .and_then(|w| w.checked_mul(super::number(mesh, "height")?));
        if expected != Some(cells) {
            return Err(format!("{path}: {cells} cells, expected {expected:?}"));
        }
        Ok(Page { path, cells, clusters })
    }

    /// Viewer crop of the explicit TerrainDefaultSimple TriList, in island metres.
    /// Preserve vertical faces and winding. No change to the source page or its materials.
    pub fn crop(&self, low: [f64; 2], high: [f64; 2]) -> Result<Vec<Triangle>, String> {
        if !(0..2).all(|i| low[i].is_finite() && high[i].is_finite() && low[i] < high[i]) {
            return Err("invalid terrain crop".into());
        }
        let mut result = Vec::new();
        for (cluster, part) in self.clusters.iter().enumerate() {
            for &source in part.indices.as_chunks::<3>().0 {
                let p = source.map(|n| part.vertices[usize::from(n)].position);
                if [0, 2].into_iter().enumerate().any(|(at, axis)| {
                    p.iter().all(|v| v[axis] < low[at]) || p.iter().all(|v| v[axis] > high[at])
                }) {
                    continue;
                }
                let mut poly: Vec<_> = p
                    .into_iter()
                    .enumerate()
                    .map(|(n, position)| {
                        let mut weights = [0.0; 3];
                        weights[n] = 1.0;
                        Corner { position, weights }
                    })
                    .collect();
                for (i, axis) in [0, 2].into_iter().enumerate() {
                    poly = clip(&poly, axis, low[i], true);
                    poly = clip(&poly, axis, high[i], false);
                }
                for end in poly.windows(2).skip(1) {
                    let corners = [poly[0], end[0], end[1]];
                    result.push(Triangle { cluster, source, corners });
                }
            }
        }
        Ok(result)
    }
}

fn clip(poly: &[Corner], axis: usize, edge: f64, above: bool) -> Vec<Corner> {
    let mut out = Vec::new();
    for (a, b) in poly.iter().zip(poly.iter().cycle().skip(1)) {
        let (x, y) = (a.position[axis], b.position[axis]);
        if x == edge || (x > edge) == above {
            out.push(*a);
        }
        if (x < edge && y > edge) || (x > edge && y < edge) {
            let t = (edge - x) / (y - x);
            let mix = |u: [f64; 3], v: [f64; 3]| [0, 1, 2].map(|i| u[i] + t * (v[i] - u[i]));
            let mut position = mix(a.position, b.position);
            position[axis] = edge;
            out.push(Corner { position, weights: mix(a.weights, b.weights) });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Page {
        let vertices = [[0., 0., 0.], [2., 2., 0.], [0., 0., 2.], [0., 2., 0.]]
            .map(|position| Vertex { position, packed: [0; 16] })
            .to_vec();
        Page {
            path: String::new(),
            cells: 1,
            clusters: vec![Cluster {
                cell: 0,
                material_bits: None,
                vertices,
                indices: vec![0, 1, 2, 0, 3, 2],
            }],
        }
    }

    #[test]
    fn clips_with_source_weights_and_keeps_vertical_faces() {
        let page = example();
        let result = page.crop([0., 0.25], [0.75, 1.25]).unwrap();
        assert!(result.iter().any(|t| t.source == [0, 3, 2]));
        assert!(result.iter().any(|t| t.source == [0, 1, 2]));
        for t in result {
            let p = t.source.map(|i| page.clusters()[t.cluster].vertices[usize::from(i)].position);
            for c in t.corners {
                assert!((0.0..=0.75).contains(&c.position[0]));
                assert!((0.25..=1.25).contains(&c.position[2]));
                for i in 0..3 {
                    let actual: f64 = (0..3).map(|j| c.weights[j] * p[j][i]).sum();
                    assert!((actual - c.position[i]).abs() < 1e-12);
                }
            }
        }
        assert!(page.crop([2., 2.], [3., 3.]).unwrap().is_empty());
        assert!(page.crop([0., 0.], [0., 1.]).is_err());
        assert!(page.crop([f64::NAN, 0.], [1., 1.]).is_err());
    }

    #[test]
    fn malformed_cells_report_errors() {
        let input = |v: &[u8], i: &[u8]| {
            cluster(
                0,
                &[
                    Entry { name: "Vertices".into(), held: Held::Bytes(v) },
                    Entry { name: "Indices".into(), held: Held::Bytes(i) },
                ],
                1.,
            )
        };
        assert!(input(&[], &[]).unwrap().is_none());
        assert!(input(&[0; 17], &[0; 6]).is_err());
        assert!(input(&[0; 16], &[0; 5]).is_err());
        assert!(input(&[0; 16], &[1, 0, 0, 0, 0, 0]).is_err());
    }

    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn installed_mine_square() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let island = "data/sessions/islands/pool/moderate/moderate_l_08/moderate_l_08.a7m";
            let page = Page::read_1800(&game, island, 2, [1, 1]);
            if game.which == Which::Anno117 {
                assert_eq!(page.unwrap_err(), "expected Anno 1800 terrain");
                continue;
            }
            let page = page.unwrap();
            let crop = page.crop([160., 192.], [192., 224.]).unwrap();
            let mut range = [f64::INFINITY, f64::NEG_INFINITY];
            for c in crop.iter().flat_map(|t| t.corners) {
                let [x, y, z] = c.position;
                assert!((160.0..=192.0).contains(&x) && (192.0..=224.0).contains(&z));
                range = [range[0].min(y), range[1].max(y)];
            }
            println!(
                "{} {} clusters of {}, {} triangles, y {range:?}",
                page.path,
                page.clusters().len(),
                page.cells,
                crop.len()
            );
            assert!(range[0] <= 2.125 && range[1] >= 16.875);
        }
    }
}
