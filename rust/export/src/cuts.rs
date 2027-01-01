//! What a model cuts out of the ground (CUT_OUT_TERRAIN: pools, pits, docks): the pictures that the games paint on their
//! terrain end there, as they do in the window (app/src/model.rs, `cuts`). Without it the picture would lie over the pool.
use std::rc::Rc;

use anno_files::holes::{self, Cutout};
use anno_files::parts::{Kind, Part};
use anno_files::rdm::{Group, Mesh, Model};
use anno_render::matrix::moved;

use crate::shapes;

/// What the *part* cuts, which has that *model*. Nothing if it moves, or is there only at times: such a hole would open and
/// close.
pub fn of(part: &Part, model: &Model) -> Vec<Cutout> {
    let matrix = part.place.matrix();
    let is_hole = |slot: u32| part.materials.get(slot as usize).is_some_and(|own| own.cuts_ground);
    let mut found = Vec::new();
    for mesh in &model.meshes {
        for group in mesh.groups.iter().filter(|own| is_hole(own.material)) {
            let (first, count) = (group.first as usize, group.count as usize);
            let own = mesh.indices.get(first..first + count).unwrap_or_default();
            let place = |number: u32| -> [f64; 2] {
                let [x, _, z, _] = moved(&matrix, mesh.positions[number as usize].map(f64::from));
                [x, z]
            };
            found.extend(own.as_chunks::<3>().0.iter().map(|own| own.map(place)));
        }
    }
    found
}

/// Whether what the *part* cuts stays open and where it is.
pub fn stays(part: &Part) -> bool {
    let is_still = part.hung.is_empty() && part.turns.is_empty() && part.places.is_empty();
    is_still && !part.comes_and_goes && part.gates.is_empty() && part.time_slices.is_empty()
}

pub fn is_any(part: &Part) -> bool {
    part.materials.iter().any(|own| own.cuts_ground)
}

/// What is left of the square of a decal between the *holes*; None: all of it. It has no corners if nothing is left.
pub fn square(part: &Part, holes: &[Cutout]) -> Option<Rc<Model>> {
    let is_ground = part.kind == Kind::Decal
        && part.hung.is_empty()
        && part.materials.first().is_some_and(|own| own.origin.is_ground);
    let left = holes::left_of(&part.place.matrix(), 1.0, holes).filter(|_| is_ground)?;
    let mut whole = shapes::flat_square();
    let corners: Vec<[f32; 2]> =
        left.iter().flatten().map(|own| own.map(|own| own as f32)).collect();
    let count = corners.len() as u32;
    whole.meshes = vec![Mesh {
        positions: corners.iter().map(|&[x, z]| [x, 0.0, z]).collect(),
        normals: vec![[0.0, 1.0, 0.0]; corners.len()],
        uvs: corners.iter().map(|&own| shapes::on_a_decal(own)).collect(),
        indices: (0..count / 3).flat_map(|own| [3 * own, 3 * own + 2, 3 * own + 1]).collect(),
        groups: vec![Group { material: 0, first: 0, count }],
        ..Mesh::default()
    }];
    Some(Rc::new(whole))
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_files::game::Game;
    use anno_files::parts::{Around, Wish, whole};
    use anno_files::rdm;
    use anno_files::sequence::Play;

    fn size(own: &Mesh) -> f64 {
        let at = |number: u32| own.positions[number as usize].map(f64::from);
        let one = |own: &[u32; 3]| {
            let [a, b, c] = own.map(at);
            0.5 * ((b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0])).abs()
        };
        own.indices.as_chunks::<3>().0.iter().map(one).sum()
    }

    /// Of every object that cuts the ground: no place of what is left of its pictures lies in a hole, and they lost as much
    /// as a fine grid says.
    #[test]
    #[ignore = "needs both games"]
    fn pictures_on_the_ground_end_at_the_holes() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let all = game.all(|own| own.ends_with(".cfg"));
            let says = |own: &[u8]| {
                own.windows(15).any(|own| own.eq_ignore_ascii_case(b"CUT_OUT_TERRAIN"))
            };
            let names = all.into_iter().filter(|own| own.1.as_deref().is_ok_and(says));
            let [mut objects, mut cut, mut swallowed, mut closing] = [0; 4];
            let mut worst = (0.0_f64, String::new());
            for (name, _) in names {
                let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: &|| 0 };
                let all = whole(&name, &Around::default(), &wish, &game).all;
                let cutting: Vec<_> = all.iter().filter(|own| is_any(own)).collect();
                closing += cutting.iter().filter(|own| !stays(own)).count();
                let read = |own: &Part| rdm::read(&game.bytes(&own.mesh).ok()?, true).ok();
                let holes: Vec<Cutout> = cutting
                    .iter()
                    .filter(|own| stays(own))
                    .filter_map(|own| Some(of(own, &read(own)?)))
                    .flatten()
                    .collect();
                objects += usize::from(!holes.is_empty());
                for part in &all {
                    let Some(own) = square(part, &holes) else { continue };
                    cut += 1;
                    let own = size(&own.meshes[0]);
                    swallowed += usize::from(own == 0.0);
                    const GRID: usize = 200;
                    let matrix = part.place.matrix();
                    let step = |own: usize| (own as f64 + 0.5) / GRID as f64 * 2.0 - 1.0;
                    let is_open = |x: usize, z: usize| {
                        let [x, _, z, _] = moved(&matrix, [step(x), 0.0, step(z)]);
                        !holes.iter().any(|&[a, b, c]| {
                            let left = |a: [f64; 2], b: [f64; 2]| {
                                (b[0] - a[0]) * (z - a[1]) - (b[1] - a[1]) * (x - a[0])
                            };
                            let all = [left(a, b), left(b, c), left(c, a)];
                            all.iter().all(|&own| own > 0.0) || all.iter().all(|&own| own < 0.0)
                        })
                    };
                    let many = (0..GRID * GRID).filter(|at| is_open(at % GRID, at / GRID)).count();
                    let grid = 4.0 * many as f64 / (GRID * GRID) as f64;
                    if (own - grid).abs() > worst.0 {
                        worst = ((own - grid).abs(), format!("{name}: {own} for {grid}"));
                    }
                }
            }
            println!(
                "{:?}: {objects} objects with holes, {cut} pictures cut, {swallowed} of them whole; {closing} holes that \
                 close; the most that one differs from the grid, of 4: {worst:?}",
                game.which
            );
            assert!(cut > 0 && worst.0 < 0.05, "{worst:?}");
        }
    }
}
