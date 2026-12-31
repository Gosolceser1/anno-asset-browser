//! Buildings that are taken away in the build mode, from the click until the scene without them is
//! made. The motion is `effects::razed`, OURS; the dust is that which the game raises when it builds
//! there. The sound is the game's: Anno 1800 plays the `DestroySounds` of a building that is taken
//! away alone (0x14027ef72, 0x140c14892).
//! NOT there: any sound in Anno 117 (NOT FOUND), and the one for several at once in Anno 1800;
//! its water, its pools and the holes in its ground stay.
use std::collections::BTreeSet;
use std::thread::{self, JoinHandle};
use std::time::Instant;

use anno_effects::dust::around;
use anno_effects::razed::{self, Razed, Small, Taken};
use anno_effects::ruins::Ruins;
use anno_effects::shape::{Block, HOME, Pose};
use anno_files::game::Game;
use anno_files::scene::Stand;
use anno_render::ground::Outline;
use anno_sound::happens::{What, Whose};

use crate::carried::Moved;
use crate::debris::Throw;
use crate::heard;
use crate::site_dust::SiteDust;
use crate::trace::mark;

use super::Scene;
use super::set_down::hard;

/// OURS: so much of the bits of a whole floor fly when it breaks.
const BITS: f64 = 0.6;
/// How near to each other two places are the same, in tiles and degrees.
const SAME: f64 = 1e-3;

/// The dust that is being read, where it is to rise (x, y, z and the turn), and when.
type Rises = (JoinHandle<Result<SiteDust, String>>, [f64; 4], f64);

pub(super) struct Going {
    /// The numbers of the buildings in the scene.
    taken: BTreeSet<usize>,
    falls: Vec<Razed>,
    ruins: Ruins,
    dust: Vec<Rises>,
    /// The outlines on the ground that go when it breaks, by their middles: the shade is theirs.
    plots: Vec<(f64, [f64; 2])>,
    /// Those that break next.
    breaks: Vec<(f64, Throw)>,
    poses: Vec<Pose>,
}

impl Default for Going {
    fn default() -> Self {
        Self {
            taken: BTreeSet::new(),
            falls: Vec::new(),
            ruins: razed::nothing(),
            dust: Vec::new(),
            plots: Vec::new(),
            breaks: Vec::new(),
            poses: Vec::new(),
        }
    }
}

fn is_same(one: &Stand, other: &Stand) -> bool {
    let name = |own: &Stand| own.cfg.replace('\\', "/").to_lowercase();
    let near = |a: f64, b: f64| (a - b).abs() < SAME;
    near(one.x, other.x)
        && near(one.z, other.z)
        && near((one.turn - other.turn + 180.0).rem_euclid(360.0), 180.0)
        && name(one) == name(other)
}

fn middle(outline: &Outline) -> [f64; 2] {
    let all = |axis: usize| outline.iter().map(move |own| own[axis]);
    [0, 1].map(|axis| {
        let (low, high) = (all(axis).reduce(f64::min), all(axis).reduce(f64::max));
        (low.unwrap_or(0.0) + high.unwrap_or(0.0)) / 2.0
    })
}

/// Which of the *places* has that point of the ground: of several the one whose middle is nearest.
fn whose(places: &[Option<Block>], [x, z]: [f64; 2]) -> Option<usize> {
    let has = |own: &Block| {
        (own.low[0]..=own.high[0]).contains(&x) && (own.low[2]..=own.high[2]).contains(&z)
    };
    let far = |own: &Block| {
        let [a, _, b] = own.middle();
        (a - x).hypot(b - z)
    };
    let all = places.iter().enumerate().filter_map(|(at, own)| Some((at, own.as_ref()?)));
    all.filter(|own| has(own.1)).min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|own| own.0)
}

impl Scene {
    /// Where its buildings stand, for a check.
    pub fn all_stands(&self) -> &[Stand] {
        &self.stands
    }

    /// These buildings are taken away at this moment, with all that came with them. One that is not
    /// in this scene is passed over.
    pub fn takes_away(&mut self, stands: &[Stand]) {
        if self.show.is_some() || self.was_open {
            return;
        }
        let (there, mut all) = (self.stands.clone(), Vec::new());
        for own in stands {
            let is_it = |&at: &usize| is_same(&there[at], own) && !self.going.taken.contains(&at);
            if let Some(at) = (0..there.len()).find(is_it) {
                self.going.taken.insert(at);
                all.push(at);
            }
        }
        for &at in &all {
            self.razes_one(at, &there[at], all.len() == 1);
        }
    }

    /// *alone*: only then the game lets it be heard.
    fn razes_one(&mut self, at: usize, own: &Stand, alone: bool) {
        let (now, pieces) = (self.last.unwrap_or(0.0), &self.pieces);
        let is_its = |number: usize| pieces.owners.get(number) == Some(&Some(at));
        let all: Vec<usize> = (0..pieces.blocks.len()).filter(|&own| is_its(own)).collect();
        let small = pieces.things().map(|own| Small {
            number: own.number,
            host: own.host,
            block: own.block,
            is_somebody: pieces.crowd.contains(&own.number),
        });
        let (its, not): (Vec<_>, Vec<_>) = small.partition(|own| is_its(own.number));
        let others: Vec<_> = not.into_iter().filter(|own| is_its(own.host)).collect();
        let spared = &pieces.bodies | &pieces.soft;
        let stories = pieces.split.stories.values();
        let taken = Taken {
            blocks: &pieces.blocks,
            pieces: &all,
            ground: pieces.ground(),
            spared: &spared,
            own: &its,
            others: &others,
            level: self.ground,
            triangles: pieces.split.piece_of.len(),
            storeys: stories.map(|own| own.pieces.len()).max().unwrap_or(1),
        };
        let Some(razed) = Razed::new(&taken, &self.stone, now, &mut self.going.ruins) else {
            return;
        };
        let room = razed.room();
        if alone {
            heard::happens(heard::Noise {
                number: 0,
                whose: Some(Whose::File(own.cfg.replace('\\', "/"))),
                what: What::Removed,
                place: room.middle(),
                loud: 1.0,
                lasts: 0.0,
                at: Instant::now(),
            });
        }
        let places = self.places();
        let its = |own: &[f64; 2]| whose(&places, *own) == Some(at);
        let plots = self.plot.iter().map(middle).filter(its);
        self.going.plots.extend(plots.map(|own| (razed.breaks(), own)));
        self.thumps.push((razed.lands(), hard([room.low, room.high])));
        let throw = Throw {
            pieces: all,
            block: room,
            under: [0.0; 3],
            share: BITS,
            stays: false,
            ahead: None,
        };
        self.going.breaks.push((razed.breaks(), throw));
        if let Some((folder, cfg)) = self.folder.clone().zip(Some(own.cfg.clone())) {
            let reads = move || SiteDust::read(&*Game::shared(&folder)?, &cfg);
            let stands = [own.x, self.ground, own.z, own.turn.to_radians()];
            self.going.dust.push((thread::spawn(reads), stands, razed.breaks()));
        }
        self.going.falls.push(razed);
    }

    /// What each of its buildings takes.
    fn places(&self) -> Vec<Option<Block>> {
        let of = |at: usize| {
            let own = self.pieces.blocks.iter().enumerate();
            let own = own.filter(|own| self.pieces.owners.get(own.0) == Some(&Some(at)));
            around(&own.map(|own| *own.1).collect::<Vec<_>>())
        };
        (0..self.stands.len()).map(of).collect()
    }

    /// Whether something of a building is still to be seen that was taken away.
    pub(super) fn is_going(&self) -> bool {
        let now = self.last.unwrap_or(0.0);
        self.going.falls.iter().any(|own| now < own.ends())
    }

    /// The bits that break off since the last picture.
    pub(super) fn breaks_off(&mut self, now: f64) -> Vec<Throw> {
        let (due, left) =
            std::mem::take(&mut self.going.breaks).into_iter().partition(|own| own.0 <= now);
        self.going.breaks = left;
        Vec::into_iter(due).map(|own: (f64, Throw)| own.1).collect()
    }

    /// Go on to *now* with what was taken away; whether it moves. *before*: the second of the last
    /// picture.
    pub(super) fn razes(&mut self, before: f64, now: f64) -> Result<bool, String> {
        if self.going.falls.is_empty() {
            return Ok(false);
        }
        mark(&mut self.trace, "dust of what is taken away");
        self.dust_rises();
        mark(&mut self.trace, "what is taken away falls");
        let goes = |own: &[f64; 2]| {
            let mut due = self.going.plots.iter().filter(|own| own.0 <= now);
            due.any(|gone| gone.1 == *own)
        };
        self.plot.retain(|own| !goes(&middle(own)));
        // Once more after the end, when all of it is left out.
        if self.going.falls.iter().all(|own| own.ends() <= before) {
            return Ok(!self.going.dust.is_empty());
        }
        let own = &mut self.going;
        own.poses.clear();
        own.poses.resize(self.pieces.blocks.len(), HOME);
        own.ruins.now.clear();
        own.ruins.beside.clear();
        own.falls.iter().for_each(|razed| razed.at(now, &mut own.poses, &mut own.ruins));
        let (poses, ruins, floor) = (&own.poses[..], &own.ruins, Some(self.ground));
        self.model.take(&self.pieces, poses, Some(ruins), &[], floor)?;
        let moved = Moved { poses, thrown: &ruins.beside, ruins: Some(ruins), floor };
        self.signs_now = Some(self.signs.moved(self.side, self.carried.now(&moved)));
        self.model.hold(self.lived, poses, &ruins.beside, Some(ruins), &[]);
        Ok(true)
    }

    /// What was read of the dust comes to the card.
    fn dust_rises(&mut self) {
        let (read, waits) = std::mem::take(&mut self.going.dust)
            .into_iter()
            .partition::<Vec<Rises>, _>(|own| own.0.is_finished());
        self.going.dust = waits;
        for (read, stands, at) in read {
            let read = read.join().unwrap_or_else(|_| Err("a panic".into()));
            match (read, &mut self.particles) {
                (Ok(mut dust), Some(to)) => {
                    dust.add(self.model.gl(), (to, &mut self.flights));
                    dust.falls(stands, at.max(self.last.unwrap_or(0.0)));
                    self.settling.push(dust);
                }
                (Err(why), _) => crate::journal::tells(&format!("NOT FOUND, no dust: {why}")),
                _ => {} // nothing of this game's dust can be drawn
            }
        }
    }

    /// A show or an open model has all pieces for itself.
    pub(super) fn forgets_going(&mut self) {
        if !self.going.falls.is_empty() {
            self.going = Going::default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plot_belongs_to_the_building_that_stands_on_it() {
        let of =
            |low: f64, high: f64| Some(Block { low: [low, 0.0, -2.0], high: [high, 3.0, 2.0] });
        // The second one reaches over the first, and one has no pieces.
        let places = [of(-3.0, 1.0), of(-2.0, 8.0), None];
        assert_eq!(middle(&vec![[-3.0, -2.0], [1.0, -2.0], [1.0, 2.0]]), [-1.0, 0.0]);
        assert_eq!(whose(&places, [-1.0, 0.0]), Some(0));
        assert_eq!(whose(&places, [3.0, 0.0]), Some(1));
        assert_eq!(whose(&places, [3.0, 5.0]), None);
    }

    #[test]
    fn a_building_is_known_by_its_file_and_its_place() {
        let of = |cfg: &str, x, turn| Stand { cfg: cfg.into(), x, z: 1.0, turn, farm: 0 };
        let own = of("data/A.cfg", 2.0, 0.0);
        assert!(is_same(&own, &of("data\\a.cfg", 2.0, 360.0)));
        assert!(is_same(&own, &of("data/a.cfg", 2.0, -0.0001)));
        for other in [of("data/b.cfg", 2.0, 0.0), of("data/a.cfg", 3.0, 0.0)] {
            assert!(!is_same(&own, &other));
        }
        assert!(!is_same(&own, &of("data/a.cfg", 2.0, 90.0)));
    }
}
