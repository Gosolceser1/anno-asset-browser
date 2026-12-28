//! What turns, swings or bobs by itself, as nodes that an animation moves: one round of each.
//!
//! The Python program only wrote down for its own viewer how such a part moves. Here it really does.
#[cfg(test)]
use anno_files::cfg::Place;
use anno_files::skeleton::Matrix;
use anno_files::turning::{Moves, Rules, Turn, View};

use crate::glb::{Glb, Node};

/// So many steps for the faster of the two movements of a part, turning and bobbing: between them a program goes
/// straight. Our own choice, as is the most of them.
const STEPS: f64 = 24.0;
const MOST: f64 = 960.0;

/// The nodes that move something, one in the other.
pub struct Rounds {
    pub outermost: usize,
    pub innermost: usize,
    /// About what the innermost turns: what is in it stands that much back.
    about: [f64; 3],
}

impl Rounds {
    /// *place* as seen from the innermost node.
    pub fn within(&self, place: &Matrix) -> Matrix {
        let mut own = *place;
        (0..3).for_each(|axis| own[12 + axis] -= self.about[axis]);
        own
    }
}

/// Write how the *turns* go, the outermost first. None: there are none.
pub fn add(turns: &[&Turn], rules: &Rules, name: &str, glb: &mut Glb) -> Option<Rounds> {
    let mut found: Option<Rounds> = None;
    for turn in turns {
        let [long, short] = turn.rounds(rules)?;
        let about = turn.place.position;
        let before = found.as_ref().map_or([0.0; 3], |own| own.about);
        let count = (STEPS * long / short).min(MOST).ceil() as usize;
        let (mut times, mut ways, mut places) = (Vec::new(), Vec::new(), Vec::new());
        let mut last: Option<[f64; 4]> = None;
        for step in 0..=count {
            let at = long * step as f64 / count as f64;
            let (mut way, place) = turn.stands(at, rules, &View::default())?;
            // Both signs are the same turn: with the one that is near the last it goes the short way.
            if last.is_some_and(|last| (0..4).map(|own| last[own] * way[own]).sum::<f64>() < 0.0) {
                way = way.map(|own| -own);
            }
            last = Some(way);
            times.push([at as f32]);
            ways.push(way.map(|own| own as f32));
            places.push(std::array::from_fn::<_, 3, _>(|own| (place[own] - before[own]) as f32));
        }
        let times = glb.floats(&times, None, true);
        let (ways, places) = (glb.floats(&ways, None, false), glb.floats(&places, None, false));
        let (first, place) = turn.stands(0.0, rules, &View::default())?;
        let stands = Some((first, std::array::from_fn(|own| place[own] - before[own])));
        let node = glb.nodes.len();
        glb.nodes.push(Node { name: format!("{name} turns"), stands, ..Node::default() });
        for (values, path) in [(ways, "rotation"), (places, "translation")] {
            let sampler = glb.sampler(times, values);
            glb.moves(sampler, node, path);
        }
        if let Some(own) = &found {
            glb.nodes[own.innermost].children.push(node);
        }
        let outermost = found.as_ref().map_or(node, |own| own.outermost);
        found = Some(Rounds { outermost, innermost: node, about });
    }
    found
}

/// Whether the file can say how that goes: always the same, and not by something outside.
pub fn is_steady(turn: &Turn, rules: &Rules) -> bool {
    matches!(turn.moves, Moves::Motion(_)) && turn.need == 0 && turn.rounds(rules).is_some()
}

#[cfg(test)]
fn shifted(own: [f64; 3]) -> Matrix {
    Place { position: own, ..Place::default() }.matrix()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_turns_stands_back_by_what_it_turns_about() {
        let own = Rounds { outermost: 0, innermost: 0, about: [1.0, 2.0, 3.0] };
        assert_eq!(own.within(&shifted([1.0, 2.0, 3.5])), shifted([0.0, 0.0, 0.5]));
    }
}
