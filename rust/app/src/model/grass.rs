//! The viewer keeps the interiors of Anno 1800 street tiles clear. A clump's
//! root can stand on the next tile while some of its blades reach across.
//! Test the assembled ground vegetation only, never work trees or scenery.
use super::{Making, Mesh, Mount, Parts, Stills, Which, moved};

type Point = [f64; 2];

/// Separating axes of the tile and the projected triangle, including edge-on
/// grass cards. Touching the boundary alone leaves the tile clear.
fn enters(tri: [Point; 3], centre: Point) -> bool {
    let p = tri.map(|v| [v[0] - centre[0], v[1] - centre[1]]);
    for i in 0..2 {
        if p.iter().all(|v| v[i] <= -0.5) || p.iter().all(|v| v[i] >= 0.5) {
            return false;
        }
    }
    for (a, b) in p.iter().zip(p.iter().cycle().skip(1)) {
        let [x, z] = [a[1] - b[1], b[0] - a[0]];
        let half = (x.abs() + z.abs()) / 2.;
        if half == 0. {
            continue;
        }
        let dot = |v: &Point| x * v[0] + z * v[1];
        if p.iter().all(|v| dot(v) <= -half) || p.iter().all(|v| dot(v) >= half) {
            return false;
        }
    }
    true
}

fn crosses(mesh: &Mesh, matrix: &[f64; 16], roads: &[Point], points: &mut Vec<Point>) -> bool {
    let mut low = [f64::INFINITY; 2];
    let mut high = [f64::NEG_INFINITY; 2];
    points.clear();
    for p in &mesh.positions {
        // Both meshes and roads are still in game space, before the X mirror.
        let [x, _, z, _] = moved(matrix, p.map(f64::from));
        let point = [x, z];
        for i in 0..2 {
            low[i] = low[i].min(point[i]);
            high[i] = high[i].max(point[i]);
        }
        points.push(point);
    }
    let start = roads.partition_point(|p| p[0] + 0.5 <= low[0]);
    roads[start..].iter().take_while(|p| p[0] - 0.5 < high[0]).any(|&cell| {
        if cell[1] + 0.5 <= low[1] || cell[1] - 0.5 >= high[1] {
            return false;
        }
        // RDM checks the vertex indices on input.
        mesh.indices
            .as_chunks::<3>()
            .0
            .iter()
            .any(|tri| enters(tri.map(|i| points[i as usize]), cell))
    })
}

pub(super) fn clear(
    parts: &mut Parts,
    plants: &[Mount],
    roads: &mut [Point],
    making: &mut Making,
    stills: Option<&Stills>,
) {
    if roads.is_empty() || parts.all.is_empty() || making.game.which != Which::Anno1800 {
        return;
    }
    let start = std::time::Instant::now();
    roads.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
    let mut points = Vec::new();
    let mut blocked = vec![false; plants.len()];
    let mut coarse_only = 0;
    for part in &parts.all {
        let Some(hit) = part.mount.and_then(|i| blocked.get_mut(i)) else { continue };
        if *hit {
            continue;
        }
        // A missing mesh is still reported by the normal model loader.
        if let Ok(model) = making.mesh(&part.mesh) {
            let matrix = part.place.matrix();
            let mut enters = |m: &Mesh| crosses(m, &matrix, roads, &mut points);
            *hit = model.meshes.iter().any(&mut enters);
            if !*hit && let Some(read) = stills.and_then(|s| making.coarser(s, part, &model)) {
                *hit = read.1.iter().flat_map(|(_, model)| &model.meshes).any(enters);
                coarse_only += usize::from(*hit);
            }
        }
    }
    let before = parts.all.len();
    parts.all.retain(|part| !part.mount.and_then(|i| blocked.get(i)).copied().unwrap_or(false));
    let mut kinds = std::collections::BTreeMap::new();
    for (plant, hit) in plants.iter().zip(blocked) {
        if hit {
            *kinds.entry(plant.label.as_str()).or_insert(0usize) += 1;
        }
    }
    crate::journal::tells(&format!(
        "Street clearance: {} tiles, {} plant mounts, {} of {before} parts excluded \
         by mesh overlap, mounts by source {kinds:?}, {coarse_only} found on coarser meshes, {} ms",
        roads.len(),
        plants.len(),
        before - parts.all.len(),
        start.elapsed().as_millis()
    ));
}

#[cfg(test)]
pub(crate) fn check(game: &super::Game, plants: &[Mount], roads: &mut [Point]) {
    let mut parts = super::street(plants, &super::Opening::default(), game);
    let mut making = Making::new(game);
    let before = parts.all.len();
    assert!(parts.all.iter().all(|part| part.mount.is_some()));
    let stills = Stills::read(game, &[]);
    clear(&mut parts, plants, roads, &mut making, stills.as_ref());
    let kept = parts.all.len();
    assert!(kept > 0 && kept < before);
    clear(&mut parts, plants, roads, &mut making, stills.as_ref());
    assert_eq!(kept, parts.all.len());
}

#[test]
fn an_off_centre_blade_can_enter_but_a_shared_edge_does_not() {
    let tile = [-1.25, 0.75];
    assert!(enters([[-3., 0.5], [0., 0.5], [0., 0.5]], tile));
    assert!(enters([[-3., -2.], [1., -2.], [-1., 4.]], tile));
    assert!(!enters([[-3., 0.25], [0., 0.25], [-1., -1.]], tile));
    assert!(!enters([[-2., 0.5], [-1.5, 0.], [-2., 0.]], tile));
}
