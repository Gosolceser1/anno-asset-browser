//! Where a small thing of the open model is now: a man walks on, and his box was measured when
//! the model was taken apart: app/thing_tracker.py.
// CLOSE: each corner goes with its strongest joint, and of those of one joint only the box is kept.
use std::collections::BTreeMap;

use anno_crowd::cutting::room::{Ends, around};
use anno_crowd::cutting::split::Split;
use anno_render::matrix::moved;

use crate::figure::EACH;
use crate::living::ON_BONES;
use crate::model::Model;
use crate::naming::rows;
use crate::places::{self, Place};

/// Of each small thing that moves for itself the boxes of its corners by their joint.
#[derive(Default)]
pub struct Follows {
    by_joint: BTreeMap<usize, Vec<(usize, Ends)>>,
    /// Where the copies of an audience are, for what is one of them.
    places: BTreeMap<usize, Place>,
}

/// The box around the corners of *own* after *put*.
pub(crate) fn put(own: &Ends, put: impl Fn([f64; 3]) -> [f64; 3]) -> Ends {
    let corner = |at: usize| {
        put(std::array::from_fn(|axis| own[if at >> axis & 1 == 0 { axis } else { axis + 3 }]))
    };
    let all: [Ends; 8] = std::array::from_fn(|at| {
        let [x, y, z] = corner(at);
        [x, y, z, x, y, z]
    });
    around(&all).unwrap_or(*own)
}

impl Follows {
    /// *numbers*: which piece or small thing each copy of a figure is.
    pub fn of(model: &Model, split: &Split, numbers: &[usize]) -> Self {
        let mut own = Self::default();
        let Some(living) = model.living.as_ref().filter(|_| model.each == EACH) else {
            return own;
        };
        for (thing, number) in split.things.iter().zip(split.boxes.len()..) {
            let mut by_joint: BTreeMap<usize, Ends> = BTreeMap::new();
            let corners = rows::triangles(split, thing).iter().flat_map(|&triangle| {
                let first = triangle as usize * 3;
                model.first_like.get(first..first + 3).unwrap_or_default()
            });
            for &corner in corners {
                let own = &model.numbers[corner as usize * EACH..][..EACH];
                let (joints, weights) = own[ON_BONES..ON_BONES + 8].split_at(4);
                let most = (0..4).max_by(|&a, &b| weights[a].total_cmp(&weights[b])).unwrap_or(0);
                let [x, y, z] = [own[0], own[1], own[2]].map(f64::from);
                let point = [x, y, z, x, y, z];
                let room = by_joint.entry(joints[most] as usize).or_insert(point);
                *room = around([&*room, &point]).unwrap_or(point);
            }
            // The first bone never moves.
            if by_joint.keys().any(|&joint| joint > 0) {
                own.by_joint.insert(number, by_joint.into_iter().collect());
            }
        }
        for (place, number) in living.places().iter().zip(numbers) {
            if own.by_joint.contains_key(number) {
                own.places.insert(*number, *place);
            }
        }
        own
    }

    /// The box of that small thing while the joints stand in *bones*, before it is moved off its
    /// place; None: no joint moves it.
    pub fn room(&self, number: usize, bones: &[[f32; 16]]) -> Option<Ends> {
        let all = self.by_joint.get(&number)?.iter().filter_map(|(joint, own)| {
            let bone = bones.get(*joint)?.map(f64::from);
            Some(put(own, |point| {
                let [x, y, z, _] = moved(&bone, point);
                [x, y, z]
            }))
        });
        let all: Vec<Ends> = all.collect();
        let room = around(&all)?;
        // Who is out of sight has no size at all.
        let is_seen = (0..3).any(|axis| room[axis + 3] > room[axis]);
        let room = is_seen.then_some(room)?;
        Some(
            self.places.get(&number).map_or(room, |place| put(&room, |own| places::at(place, own))),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thing_goes_with_its_joint() {
        let own = Follows {
            by_joint: [(5, vec![(1, [0.0, 0.0, 0.0, 1.0, 2.0, 1.0])])].into(),
            places: BTreeMap::new(),
        };
        let mut bone = [0.0_f32; 16];
        (bone[0], bone[5], bone[10], bone[15], bone[12]) = (1.0, 1.0, 1.0, 1.0, 3.0);
        assert_eq!(own.room(5, &[bone, bone]), Some([3.0, 0.0, 0.0, 4.0, 2.0, 1.0]));
        assert_eq!(own.room(6, &[bone, bone]), None);
        assert_eq!(own.room(5, &[bone, [0.0; 16]]), None);
    }
}
