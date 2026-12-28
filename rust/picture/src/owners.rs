//! Where the owner of an effect or a lamp is at a moment and what it does: the twin of
//! app/actor_effects.py (seen_at), which says where its rules come from. An owner whose steps
//! need more than the clock stays with Python (motion.rs).
use crate::figures::{MIRROR_X, Walker};
use crate::matrix::{Matrix, product};
use crate::motion::{Constants, Link, delta};
use crate::timeline::{Stand, Timeline, clock};
use crate::unit_scale::{Eye, Size};

pub struct Script {
    pub walker: Walker,
    pub length: f64,
    pub lead: f64,
    pub windows: Vec<[f64; 3]>, // from, until, and when the sequence began
    pub frame: (Matrix, Matrix), // of the object that scripts it, and its inverse
}

pub struct Owner {
    pub script: Option<Script>,
    pub size: Option<Size>,
    pub links: Vec<Link>,
    pub mirrored: bool,
    pub joint: Option<(Matrix, Matrix)>, // where it stands itself when it hangs on a joint,
                                         // and the inverse
}

#[derive(Debug, Default, PartialEq)]
pub struct Seen {
    pub local: f64,
    pub opacity: f64,
    pub moved: Option<Matrix>,
    pub turned: Option<Matrix>,
}

pub struct Owners {
    pub timelines: Vec<Timeline>,
    pub constants: Constants,
    pub all: Vec<Owner>,
}

/// What all owners see of a picture. *out*: per night how much of its people there is to see.
pub struct Moment<'a> {
    pub seconds: f64,
    pub eye: Option<Eye>,
    pub out: &'a [f64],
}

impl Owners {
    /// Owner *at* now, `Some(None)` while it is out of sight; None: its numbers do not fit.
    pub fn seen(&self, at: usize, moment: &Moment) -> Option<Option<Seen>> {
        let owner = self.all.get(at)?;
        let mut seen = Seen { local: moment.seconds, opacity: 1.0, ..Seen::default() };
        if let Some(script) = &owner.script {
            match self.played(script, moment)? {
                Some(now) => seen = now,
                None => return Some(None),
            }
        }
        if let (Some(size), Some(eye)) = (&owner.size, &moment.eye) {
            seen.moved = size.sized(eye, seen.moved);
        }
        if !owner.links.is_empty() {
            let mut turn = delta(&owner.links, moment.seconds, &self.constants);
            if owner.mirrored {
                turn = product(&MIRROR_X, &product(&turn, &MIRROR_X));
            }
            if let Some((place, unplace)) = &owner.joint {
                seen.turned = Some(product(unplace, &product(&turn, place)));
            } else {
                seen.moved = Some(seen.moved.map_or(turn, |moved| product(&moved, &turn)));
            }
        }
        Some(Some(seen))
    }

    /// ActorScript.at.
    fn played(&self, script: &Script, moment: &Moment) -> Option<Option<Seen>> {
        let out = match script.walker.night {
            Some(night) => *moment.out.get(night)?,
            None => 1.0,
        };
        let now = clock(moment.seconds.max(0.0), script.length, script.lead);
        let window = script.windows.iter().find(|window| window[0] <= now && now < window[1]);
        let Some(&[_, _, since]) = window.filter(|_| out > 0.0) else {
            return Some(None);
        };
        let (opacity, stand) = self.timelines.get(script.walker.timeline?)?.moment(moment.seconds);
        let moved = match stand {
            Stand::Hidden => return Some(None),
            Stand::Placed => None,
            Stand::Moved(delta) => {
                Some(product(&product(&script.frame.0, &delta), &script.frame.1))
            }
        };
        Some(Some(Seen { local: now - since, opacity: out * opacity, moved, turned: None }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matrix::IDENTITY;

    fn owners(script: Option<Script>) -> Owners {
        // Walks from 0 to 10 along x in two seconds, and is gone from the third on.
        let walk = [
            0.0, 0.0, 1.0, 2000.0, 0.0, 0.0, 0.0, 10.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, //
        ];
        let opacity = [0.0, 1.0, 2999.0, 1.0, 3000.0, 0.0];
        let timeline = Timeline::new(&walk, &[], &opacity, &[0.0, 1.0], 0.0, 4000.0).unwrap();
        Owners {
            timelines: vec![timeline],
            constants: Constants { two_pi: 0.0, half: 0.0, oscillation_scale: 0.0 },
            all: vec![Owner { script, size: None, links: vec![], mirrored: false, joint: None }],
        }
    }

    fn at(owners: &Owners, seconds: f64, out: &[f64]) -> Option<Seen> {
        owners.seen(0, &Moment { seconds, eye: None, out }).unwrap()
    }

    fn script(night: Option<usize>) -> Script {
        Script {
            walker: Walker { timeline: Some(0), night },
            length: 4.0,
            lead: 0.0,
            windows: vec![[0.5, 4.0, 0.25]],
            frame: (IDENTITY, IDENTITY),
        }
    }

    #[test]
    fn it_walks_within_its_windows_and_goes_when_its_owner_does() {
        let made = owners(Some(script(None)));
        assert_eq!(at(&made, 0.25, &[]), None);
        let seen = at(&made, 1.0, &[]).unwrap();
        assert_eq!((seen.local, seen.opacity, seen.moved.unwrap()[12]), (0.75, 1.0, 5.0));
        assert_eq!(at(&made, 3.5, &[]), None);
    }

    #[test]
    fn who_stays_in_at_night_takes_it_along() {
        let made = owners(Some(script(Some(0))));
        assert_eq!(at(&made, 1.0, &[0.0]), None);
        assert_eq!(at(&made, 1.0, &[0.5]).unwrap().opacity, 0.5);
    }

    #[test]
    fn without_a_script_it_is_always_there() {
        let seen = at(&owners(None), 7.0, &[]).unwrap();
        assert_eq!(seen, Seen { local: 7.0, opacity: 1.0, moved: None, turned: None });
    }
}
