//! What each of the people of a building that is full of them goes with (app/spectators.py). A
//! figure is in the model once and drawn at many places, all over the stands. Everybody goes with
//! the piece under their own feet: the nearest box, which is enough for a lamp, does not tell,
//! for the pieces of a large building lie in each other's boxes.
use super::room::{Ends, around, middle};
use crate::ground::{NOTHING, below};
use crate::joined::Mesh;

/// Strips across the building in which places are looked up.
const STRIPS: usize = 2048;

/// A part of people who are there many times.
#[derive(Clone, Debug)]
pub struct Figures {
    pub part: u32,
    /// Where each of them is.
    pub rooms: Vec<Ends>,
}

/// Three corners, each by x and z, where the game cuts the ground away.
pub type Cutout = [[f64; 2]; 3];

/// What is under some people: the triangle and how high it is there.
pub type Under = Option<(u32, f64)>;

/// What is under each of *rooms* in the meshes *solid* or, where the ground is not cut away for
/// an arena or a cellar, in the *paving* that a building lays on it.
pub fn under(
    rooms: &[Ends],
    solid: &[Mesh],
    paving: &[Mesh],
    cutouts: &[Cutout],
) -> Option<Vec<Under>> {
    let heads: Vec<[f64; 3]> = rooms
        .iter()
        .map(|own| {
            let [x, _, z] = middle(own);
            [x, own[4], z]
        })
        .collect();
    let mut found = seen_below(solid, &heads)?;
    if paving.is_empty() {
        return Some(found);
    }
    let corners: Vec<[f64; 2]> = cutouts.as_flattened().to_vec();
    let [x, z] = [0, 1].map(|axis| corners.iter().map(|own| own[axis] as f32).collect::<Vec<_>>());
    let (level, numbers) = (vec![0.0; corners.len()], Vec::from_iter(0..corners.len() as u32));
    let holes = Mesh { x: &x, y: &level, z: &z, corners: &numbers, first: 0 };
    let flat: Vec<_> = heads.iter().map(|&[x, _, z]| [x, 0.0, z]).collect();
    let away = seen_below(&[holes], &flat)?;
    let there: Vec<usize> = (0..heads.len()).filter(|&number| away[number].is_none()).collect();
    let places: Vec<_> = there.iter().map(|&number| heads[number]).collect();
    for (number, hit) in there.into_iter().zip(seen_below(paving, &places)?) {
        if let Some((_, height)) = hit
            && found[number].is_none_or(|(_, other)| height > other)
        {
            found[number] = hit;
        }
    }
    Some(found)
}

fn seen_below(meshes: &[Mesh], places: &[[f64; 3]]) -> Option<Vec<Under>> {
    let mut numbers = vec![NOTHING; places.len()];
    let mut heights = vec![0.0; places.len()];
    below(meshes, places, STRIPS, &mut numbers, &mut heights)?;
    let hits = numbers.into_iter().zip(heights);
    Some(hits.map(|hit| (hit.1 != f64::NEG_INFINITY).then_some(hit)).collect())
}

/// Each piece that some of *rooms* are on, the box around those, and the one with the most
/// first; *under*: the piece of each.
pub fn on_each(rooms: &[Ends], under: &[usize]) -> Option<Vec<(usize, Ends)>> {
    let mut on: Vec<(usize, Vec<&Ends>)> = Vec::new();
    for (room, &piece) in rooms.iter().zip(under) {
        match on.iter_mut().find(|(other, _)| *other == piece) {
            Some((_, own)) => own.push(room),
            None => on.push((piece, vec![room])),
        }
    }
    on.sort_by_key(|(_, own)| std::cmp::Reverse(own.len()));
    on.into_iter().map(|(piece, own)| Some((piece, around(own)?))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_stands_over_a_hole_is_not_on_the_paving() {
        let (x, z) = ([0.0, 20.0, 0.0], [0.0, 0.0, 20.0]);
        let paving = Mesh { x: &x, y: &[0.0; 3], z: &z, corners: &[0, 1, 2], first: 7 };
        let at = |x: f64| [x, 0.0, 1.0, x + 1.0, 2.0, 2.0];
        let hole = [[0.0, 0.0], [4.0, 0.0], [0.0, 4.0]];
        let found = under(&[at(1.0), at(8.0), at(40.0)], &[], &[paving], &[hole]).unwrap();
        assert_eq!(found, [None, Some((7, 0.0)), None]);
    }

    #[test]
    fn the_piece_with_the_most_comes_first() {
        let room = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
        let found = on_each(&[room; 4], &[5, 3, 3, 5]).unwrap();
        assert_eq!(found, [(5, room), (3, room)]);
        assert_eq!(on_each(&[room; 3], &[5, 3, 3]).unwrap()[0].0, 3);
    }
}
