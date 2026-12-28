//! The boxes of what moves together in some meshes (`_record_boxes` in app/model_parts.py).
use crate::joined::Mesh;

/// The lowest x, y and z, then the highest.
pub type Ends = [f64; 6];
/// A box with nothing in it.
const NOTHING: Ends = {
    const FAR: f64 = f64::INFINITY;
    [FAR, FAR, FAR, -FAR, -FAR, -FAR]
};

/// Make each of *boxes* the one around the corners of *meshes* that have its number in *records*;
/// without records the first gets all. Corners that *records* is too short for are left out.
/// None when a number is of no box or vertex, or a place is no number.
pub fn measure(meshes: &[Mesh], records: Option<&[u32]>, boxes: &mut [Ends]) -> Option<()> {
    boxes.fill(NOTHING);
    let corners = meshes.iter().flat_map(|mesh| mesh.corners.iter().map(move |&at| (mesh, at)));
    match records {
        None => {
            let own = boxes.first_mut()?;
            corners.map(|(mesh, at)| widen(own, mesh, at)).collect()
        }
        Some(records) => corners
            .zip(records)
            .map(|((mesh, at), &record)| widen(boxes.get_mut(record as usize)?, mesh, at))
            .collect(),
    }
}

fn widen(own: &mut Ends, mesh: &Mesh, at: u32) -> Option<()> {
    let at = at as usize;
    let place = [*mesh.x.get(at)?, *mesh.y.get(at)?, *mesh.z.get(at)?];
    for (axis, value) in place.into_iter().enumerate() {
        if !value.is_finite() {
            return None;
        }
        own[axis] = own[axis].min(value.into());
        own[3 + axis] = own[3 + axis].max(value.into());
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLACE: [f32; 4] = [0.0, 1.0, 2.0, -3.0];

    fn mesh(corners: &[u32]) -> Mesh<'_> {
        Mesh { x: &PLACE, y: &PLACE, z: &PLACE, corners, first: 0 }
    }

    #[test]
    fn each_record_has_its_own_box() {
        let mut boxes = [NOTHING; 3];
        measure(&[mesh(&[0, 1, 2]), mesh(&[3, 3, 0])], Some(&[1, 1, 0, 0, 1]), &mut boxes).unwrap();
        assert_eq!(boxes[0], [-3.0, -3.0, -3.0, 2.0, 2.0, 2.0]);
        assert_eq!(boxes[1], [-3.0, -3.0, -3.0, 1.0, 1.0, 1.0]);
        assert_eq!(boxes[2], NOTHING);
    }

    #[test]
    fn what_does_not_fit_is_refused() {
        let mut one = [NOTHING];
        assert!(measure(&[mesh(&[0, 1, 4])], None, &mut one).is_none());
        assert!(measure(&[mesh(&[0, 1, 2])], Some(&[0, 0, 1]), &mut one).is_none());
        assert!(measure(&[mesh(&[0, 1, 2])], None, &mut []).is_none());
    }
}
