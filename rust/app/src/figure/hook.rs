//! What is no part and goes with one: a lamp on a joint, on somebody who walks, or on something
//! that turns by itself. Where it is comes from the bones of the picture and from the second;
//! nothing is posed again for it.
use std::rc::Rc;

use anno_files::cfg::Place;
use anno_files::parts::{Hung, Parts};
use anno_files::rdm;
use anno_files::turning::Turn;
use anno_render::matrix::{Matrix, back, times, unit};

use super::{Figure, GONE, joint_of, sized, sizes};

/// Where a hook is now.
pub struct Where {
    pub matrix: Matrix,
    /// The second of what has it.
    pub now: f64,
    /// How much of what has it is to be seen, above 0 and up to 1.
    pub share: f64,
    /// For how many seconds it has been seen by now.
    pub there: f64,
}

/// For how many of the *seconds* that a script has run somebody has been seen without a break.
/// *marks*: the milliseconds and how much of them is seen then; the script is *length* long and
/// repeats from *lead* on.
fn seen_for(marks: &[(i64, f64)], [lead, length]: [i64; 2], seconds: f64) -> f64 {
    let (all, lead, length) = (seconds.max(0.0) * 1e3, lead as f64, length as f64);
    let repeats = all >= length && length > lead;
    let now = if repeats { lead + (all - lead).rem_euclid(length - lead) } else { all };
    // The last moment in which nothing of them was seen.
    let last = |from: f64, to: f64| {
        let own = marks.iter().filter(|own| own.1 <= 0.0).map(|own| own.0 as f64);
        own.filter(|at| (from..=to).contains(at)).reduce(f64::max)
    };
    let gone = if !repeats {
        last(0.0, now).map(|at| now - at)
    } else if let Some(at) = last(lead, now) {
        Some(now - at)
    } else if let Some(at) = last(now, length) {
        Some(now + length - lead - at)
    } else {
        last(0.0, lead).map(|at| all - at)
    };
    gone.unwrap_or(all) / 1e3
}

#[derive(Clone)]
pub struct Hook {
    /// The part whose time is its own; None: of somebody without a part.
    root: Option<usize>,
    on: On,
    /// Where it is while nothing turns, and what turns it.
    place: Matrix,
    turns: Vec<Turn>,
}

#[derive(Clone)]
enum On {
    /// The bone of the figure, where its joint is while the mesh stands as it was made, how large
    /// what is around both is, and the way back from what the joint is in.
    Joint { bone: usize, bind: Box<Matrix>, scale: [f64; 3], out: Box<Matrix> },
    /// Whose way it goes.
    Role(usize),
    /// It only turns by itself, or grows with the object that is open.
    Nothing,
}

impl Figure {
    /// *hung*, *place*, *turns*: as the lists of *found* say them. *person*: whose it is, a number in
    /// `Parts::people`. None: nobody has it and it hangs on no joint, or that is not in the figure.
    pub fn hook(
        &self,
        found: &Parts,
        (hung, place, turns): (&[Hung], &Place, &[Turn]),
        person: Option<usize>,
        mesh: &mut dyn FnMut(&str) -> Option<Rc<rdm::Model>>,
    ) -> Option<Hook> {
        let place = place.matrix();
        // What it hangs on turns with the parts there.
        let turns = turns.iter().filter(|own| own.joints == hung.len());
        let turns: Vec<Turn> = turns.filter(|_| self.turning.is_some()).cloned().collect();
        let Some(hung) = hung.last() else {
            let Some(role) = person.filter(|&own| self.roles[own].is_some()) else {
                let own = Hook { root: None, on: On::Nothing, place, turns };
                return Some(own).filter(|own| !own.turns.is_empty() || self.whole.is_some());
            };
            let root = self.members.iter().find(|own| own.role == Some(role)).map(|own| own.root);
            return Some(Hook { root, on: On::Role(role), place, turns });
        };
        let host = hung.host?;
        let own = &self.members[self.among[host]?];
        let joint = joint_of(&*mesh(&found.all[host].mesh)?, &hung.joint)?;
        // In a pose that moves nothing the joint is where it was made.
        let still = vec![super::UNMOVED; joint + 1];
        let bind = own.skeleton.as_ref()?.stand(&still, joint)?;
        let parent = hung.parent.matrix();
        let (scale, out) = (sizes(&parent), back(&parent)?);
        let on =
            On::Joint { bone: own.first + joint, bind: Box::new(bind), scale, out: Box::new(out) };
        Some(Hook { root: Some(own.root), on, place, turns })
    }

    /// The bone that the *hook* is on; None: it goes with somebody.
    pub fn bone_of(&self, hook: &Hook) -> Option<usize> {
        match hook.on {
            On::Joint { bone, .. } => Some(bone),
            On::Role(_) | On::Nothing => None,
        }
    }

    /// The part whose time is that of the *hook*.
    pub fn root_of(&self, hook: &Hook) -> Option<usize> {
        hook.root
    }

    /// How much of what has the *hook* is to be seen at its second, 0 to 1.
    pub fn share_of(&self, hook: &Hook, seconds: f64) -> f64 {
        let role = match hook.on {
            On::Role(role) => Some(role),
            _ => hook.root.and_then(|own| self.members[own].role),
        };
        let role = role.and_then(|own| self.roles[own].as_ref());
        role.map_or(1.0, |own| self.is_there(own, seconds))
    }

    /// For how many seconds what has the *hook* has been seen by its script at its second.
    // Who comes out or goes home by the hour is not reckoned with.
    pub fn there_for(&self, hook: &Hook, seconds: f64) -> f64 {
        let role = match hook.on {
            On::Role(role) => Some(role),
            _ => hook.root.and_then(|own| self.members[own].role),
        };
        let role = role.and_then(|own| self.roles[own].as_ref());
        role.map_or(seconds, |own| {
            let script = &own.timeline;
            seen_for(&script.opacity, [script.lead, script.length], seconds)
        })
    }

    /// Where the *hook* is in the game's own space, when its own time is *seconds*. *bone*: gives
    /// the matrix of the bone with that number in the same space. None: what has it is not seen.
    pub fn where_is(
        &self,
        hook: &Hook,
        seconds: f64,
        bone: impl Fn(usize) -> Matrix,
    ) -> Option<Matrix> {
        let on = match hook.on {
            On::Role(role) => Some(role),
            _ => hook.root.and_then(|own| self.members[own].role),
        };
        let way = on.and_then(|own| self.roles[own].as_ref());
        let way = way.map(|own| own.way(seconds, self.eye.as_ref()));
        let place = self.with_turns(&hook.turns, seconds, &hook.place, way.as_ref());
        // What belongs to the object that is open grows with it as a whole, and not joint by joint.
        let role = hook.root.and_then(|own| self.members[own].role);
        let whole = if role.is_none() { self.whole_size() } else { 1.0 };
        match &hook.on {
            On::Joint { bone: number, bind, scale, out } => {
                let mut from = Some(bone(*number)).filter(|own| *own != GONE)?;
                from = times(&sized(&from, 1.0 / whole), bind);
                // As `Figure::stand`: the place and the turn of the joint, not its size.
                for (at, scale) in [0, 4, 8].into_iter().zip(scale) {
                    let way = unit([from[at], from[at + 1], from[at + 2]]);
                    from[at..at + 3].copy_from_slice(&way.map(|part| scale * part));
                }
                Some(sized(&times(&from, &times(out, &place)), whole))
            }
            On::Nothing => Some(sized(&place, whole)),
            On::Role(role) => {
                let role = self.roles[*role].as_ref()?;
                let is_seen = self.is_there(role, seconds) > 0.0;
                is_seen.then(|| way.map_or(place, |way| times(&way, &place)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{Where, seen_for};
    use crate::shelf::Shelf;

    #[test]
    fn who_comes_late_has_been_there_since_then() {
        // Nobody for 2 s, in within 1 s, out from 8 to 9 s; it repeats from 1 s on, after 10 s.
        let marks = [(0, 0.0), (2000, 0.0), (3000, 1.0), (8000, 1.0), (9000, 0.0)];
        let there = |seconds| seen_for(&marks, [1000, 10_000], seconds);
        assert_eq!([there(2.5), there(7.0)], [0.5, 5.0]);
        assert_eq!([there(11.5), there(16.0)], [0.5, 5.0]);
        // Somebody who is always there, and one who comes once and stays.
        assert_eq!(seen_for(&[(0, 1.0)], [0, 4000], 9.0), 9.0);
        assert_eq!(seen_for(&[(0, 0.0), (500, 1.0)], [1000, 4000], 9.0), 9.0);
        // Seen over the end of a round.
        let marks = [(0, 1.0), (1000, 0.0), (2000, 0.0), (3000, 1.0)];
        assert_eq!(seen_for(&marks, [0, 4000], 4.5), 2.5);
    }

    /// Prints where the lamps and effects of the objects in ANNO_HOOKS are at some seconds. A line
    /// of it: the folder of the game, a tab, the .cfg.
    #[test]
    #[ignore]
    fn where_lamps_and_effects_go() {
        let list = std::fs::read_to_string(std::env::var("ANNO_HOOKS").unwrap()).unwrap();
        for (folder, file) in list.lines().filter_map(|own| own.split_once('\t')) {
            let shelf = Shelf::read(Path::new(folder)).unwrap();
            let model = shelf.model(file, Default::default()).unwrap();
            println!("{file}");
            let Some(living) = &model.living else {
                println!("  nothing moves");
                continue;
            };
            let at = [0.0, 0.1, 0.4, 1.0, 2.5, 12.0, 46.0];
            let bones = at.map(|seconds| living.bones(seconds));
            for (kind, hooks) in [("lamp", living.lamps()), ("effect", living.effects())] {
                for (number, hook) in hooks.iter().enumerate() {
                    let Some(hook) = hook.as_ref().filter(|own| !own.turns.is_empty()) else {
                        continue;
                    };
                    for (seconds, bones) in at.iter().zip(&bones) {
                        let Some(Where { matrix: own, .. }) =
                            living.where_is(hook, *seconds, bones)
                        else {
                            println!("  {kind} {number} at {seconds}: not seen");
                            continue;
                        };
                        let [place, down] = [12, 4].map(|at| [own[at], own[at + 1], own[at + 2]]);
                        println!("  {kind} {number} at {seconds}: {place:.4?}, up {down:.3?}");
                    }
                }
            }
        }
    }
}
