//! The joints of a model as nodes, and the clip that moves them.
//!
//! In the games a clip puts each joint on the one before it. Of a joint that it does not move `skeleton::Rule` says
//! what becomes: glTF gets a movement that stands still, or the joint stands by itself.
use std::collections::HashMap;
use std::rc::Rc;

use anno_files::cfg::{multiplied, rotated, unit};
use anno_files::clip::Clip;
use anno_files::rdm::{Joint, Model, NO_PARENT};
use anno_files::skeleton::{Bound, Matrix, Rule};

use crate::glb::{Glb, Node, list, object};

/// A clip that plays on a model.
#[derive(Clone)]
pub struct Playing {
    pub file: String,
    pub clip: Rc<Clip>,
    pub bound: Rc<Bound>,
    pub rule: Rule,
    /// It begins after so many seconds, and takes so many times as long.
    pub start: f64,
    pub scale: f64,
}

/// Where a joint stands: turn and place.
type Stand = ([f64; 4], [f64; 3]);

/// Where *joint* stands in the mesh: the way back of the way back.
fn stand(joint: &Joint) -> Stand {
    let [x, y, z, w] = unit(joint.rotation);
    let turn = [-x, -y, -z, w];
    (turn, rotated(turn, joint.translation.map(|own| -f64::from(own))))
}

/// *own* as seen from *before*.
fn seen_from(before: &Stand, own: &Stand) -> Stand {
    let ([x, y, z, w], place) = before;
    let back = [-x, -y, -z, *w];
    (
        unit(multiplied(back, own.0)),
        rotated(back, std::array::from_fn(|axis| own.1[axis] - place[axis])),
    )
}

/// The way back from the pose of the mesh, as a skin has it.
fn way_back(joint: &Joint) -> [f32; 16] {
    let turn = unit(joint.rotation);
    let mut found = [0.0; 16];
    for axis in 0..3 {
        let mut one = [0.0; 3];
        one[axis] = 1.0;
        found[4 * axis..4 * axis + 3].copy_from_slice(&rotated(turn, one).map(|own| own as f32));
    }
    found[12..15].copy_from_slice(&joint.translation);
    found[15] = 1.0;
    found
}

/// Where joint *index* stands in the pose of the mesh.
pub fn bind(model: &Model, index: usize) -> Matrix {
    let (turn, place) = stand(&model.skeleton[index]);
    anno_files::cfg::Place { position: place, rotation: turn, scale: [1.0; 3] }.matrix()
}

/// The movement of one clip on one skeleton: for each joint the times and values of its turn and its place.
type Moved = Rc<Vec<Option<[(usize, usize); 2]>>>;

/// What several figures share.
#[derive(Default)]
pub struct Bones {
    backs: HashMap<String, usize>,
    moved: HashMap<(String, String, [u64; 2]), Moved>,
}

/// The joints of a figure in the file.
pub struct Held {
    pub skin: usize,
    pub joints: Vec<usize>,
    /// Those that stand on no other.
    pub roots: Vec<usize>,
    /// The joint on which each stands.
    stands_on: Vec<Option<usize>>,
}

impl Bones {
    /// Write the joints of the *model* in the file *name*, moved by what is *playing*.
    pub fn add(
        &mut self,
        model: &Model,
        name: &str,
        playing: Option<&Playing>,
        glb: &mut Glb,
    ) -> Held {
        let back = *self.backs.entry(name.to_owned()).or_insert_with(|| {
            let backs: Vec<[f32; 16]> = model.skeleton.iter().map(way_back).collect();
            glb.floats(&backs, None, false)
        });
        let stands: Vec<Stand> = model.skeleton.iter().map(stand).collect();
        let stands_on = stands_on(model, playing);
        let first = glb.nodes.len();
        let (mut roots, mut children) = (Vec::new(), vec![Vec::new(); stands.len()]);
        for (index, joint) in model.skeleton.iter().enumerate() {
            let before = stands_on[index];
            let own =
                before.map_or(stands[index], |before| seen_from(&stands[before], &stands[index]));
            match before {
                Some(before) => children[before].push(first + index),
                None => roots.push(first + index),
            }
            let name = joint.name.trim_end_matches('\0').to_owned();
            glb.nodes.push(Node { name, stands: Some(own), ..Node::default() });
        }
        for (index, children) in children.into_iter().enumerate() {
            glb.nodes[first + index].children = children;
        }
        let joints: Vec<usize> = (first..glb.nodes.len()).collect();
        glb.skins.push(object([("inverseBindMatrices", back.into()), ("joints", list(&joints))]));
        let held = Held { skin: glb.skins.len() - 1, joints, roots, stands_on };
        if let Some(playing) = playing {
            self.moves(&held, name, playing, glb);
        }
        held
    }

    /// Whether what is *playing* can move the joints as they are in the file: in the games it could put them on others.
    pub fn fits(held: &Held, model: &Model, playing: &Playing) -> bool {
        held.stands_on == stands_on(model, Some(playing))
    }

    /// What is *playing* moves the joints of the model in the file *name*.
    pub fn moves(&mut self, held: &Held, name: &str, playing: &Playing, glb: &mut Glb) {
        let key = (
            name.to_owned(),
            playing.file.clone(),
            [playing.start, playing.scale].map(f64::to_bits),
        );
        let moved = self
            .moved
            .entry(key)
            .or_insert_with(|| Rc::new(tracks(held.joints.len(), playing, glb)))
            .clone();
        for (&joint, own) in held.joints.iter().zip(&*moved) {
            for (&own, path) in own.iter().flatten().zip(["rotation", "translation"]) {
                glb.moves(own, joint, path);
            }
        }
    }
}

/// The joint on which each stands while that is *playing*.
fn stands_on(model: &Model, playing: Option<&Playing>) -> Vec<Option<usize>> {
    let is_moved = |index: usize| {
        playing.is_none_or(|own| own.rule.is_live() || own.bound.track(index).is_some())
    };
    let before = |(index, joint): (usize, &Joint)| {
        let before = (joint.parent != NO_PARENT).then(|| usize::from(joint.parent));
        // What a clip leaves alone with Rule::Baked stands by itself, and so does what is on it.
        before.filter(|&before| is_moved(index) && is_moved(before))
    };
    model.skeleton.iter().enumerate().map(before).collect()
}

fn tracks(count: usize, playing: &Playing, glb: &mut Glb) -> Vec<Option<[(usize, usize); 2]>> {
    // Tracks with the same times share them.
    let mut known: HashMap<Vec<u32>, usize> = HashMap::new();
    let mut still = None;
    let mut one = |index: usize| {
        let Some(track) = playing.bound.track(index) else {
            // It stands exactly on the joint before it.
            return playing.rule.is_live().then(|| {
                *still.get_or_insert_with(|| {
                    let times = glb.floats(&[[playing.start.max(0.0) as f32]], None, true);
                    let turn = glb.floats(&[[0.0_f32, 0.0, 0.0, 1.0]], None, false);
                    let place = glb.floats(&[[0.0_f32; 3]], None, false);
                    [(times, turn), (times, place)]
                })
            });
        };
        let (mut times, mut turns, mut places) = (Vec::new(), Vec::new(), Vec::new());
        // A clip with a scale below 0 runs backwards.
        let keys = &playing.clip.tracks[track].keys;
        let long = playing.clip.seconds();
        let is_back = playing.scale < 0.0;
        for at in 0..keys.len() {
            let key = &keys[if is_back { keys.len() - 1 - at } else { at }];
            let time = if is_back { long - key.time } else { key.time };
            let time = (playing.start + time * playing.scale.abs()).max(0.0) as f32;
            // glTF wants each time to be later than the one before it.
            if times.last().is_some_and(|&[last]: &[f32; 1]| time <= last) {
                continue;
            }
            times.push([time]);
            turns.push(unit(key.turn).map(|own| own as f32));
            places.push(key.place.map(|own| own as f32));
        }
        let bits = times.iter().map(|own| own[0].to_bits()).collect();
        let times = *known.entry(bits).or_insert_with(|| glb.floats(&times, None, true));
        let (turns, places) = (glb.floats(&turns, None, false), glb.floats(&places, None, false));
        Some([(times, turns), (times, places)])
    };
    (0..count).map(&mut one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_joint_stands_where_its_way_back_begins() {
        let joint = Joint {
            name: "one".into(),
            hash: 0,
            parent: NO_PARENT,
            rotation: unit([0.1, 0.2, 0.3, 0.9]),
            translation: [1.0, 2.0, 3.0],
        };
        let own = stand(&joint);
        let there = rotated(joint.rotation, own.1);
        assert!((0..3).all(|axis| (there[axis] + f64::from(joint.translation[axis])).abs() < 1e-9));
        let (turn, place) = seen_from(&own, &own);
        assert!((turn[3] - 1.0).abs() < 1e-9 && place.iter().all(|own| own.abs() < 1e-9));
        assert!((way_back(&joint)[12] - 1.0).abs() < 1e-6);
    }
}
