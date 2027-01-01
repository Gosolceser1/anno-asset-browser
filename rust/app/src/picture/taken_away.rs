//! Buildings that are taken away in the build mode, from the click until the scene without them is
//! made: each goes as its game does it (`collapsing`), with the smoke that the game raises there.
//! The sound is the game's: Anno 1800 plays the `DestroySounds` of a building that is taken away
//! alone (0x14027ef72, 0x140c14892).
//! OURS: the first one that is taken away is where the pointer is, for the delay by the distance;
//! somebody who is there fades away at once.
//! The walls are drawn by the shipped shader of each game while they fall (`anno_render::collapse`):
//! all of them in Anno 1800, in Anno 117 what bursts off them.
//! NOT there: the sound for several at once in Anno 1800, and that props get darker (Anno 1800). How lamps, smoke, cloth and the ground fade in Anno 117 is NOT FOUND: they
//! stay to the end. The water, the pools and the holes in the ground stay in both games.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use anno_effects::breaks::Breaks;
use anno_effects::chunks::Shards;
use anno_effects::dust::around;
use anno_effects::ruins::Ruins;
use anno_effects::shape::{Block, HOME, Pose, STILL, Spin, Way, minus};
use anno_files::scene::Stand;
use anno_render::collapse::Collapse;
use anno_render::ground::Outline;
use anno_sound::happens::{What, Whose};

use crate::carried::Moved;
use crate::collapsing::{Collapsing, Is, One, Read};
use crate::heard;
use crate::trace::mark;

use super::Scene;

/// OURS: in so many seconds somebody who was there has faded away.
const LEAVES: f64 = 0.5;
/// Radians: a turn that nobody sees, so that a small thing does not turn with its piece.
const UNSEEN: f64 = 1e-9;
/// So far under the ground is a piece that is gone, but that has something of a neighbour on it.
const GONE: f64 = 1000.0;
/// How near to each other two places are the same, in tiles and degrees.
const SAME: f64 = 1e-3;

/// A building that was clicked, while its files are read.
struct Clicked {
    read: JoinHandle<Result<Read, String>>,
    at: usize,
    began: f64,
    far: f64,
    /// Which of the entries that are read for it each of these numbers has.
    entries: Vec<(usize, usize)>,
    origins: Vec<Way>,
}

/// One that goes.
struct Falls {
    way: Collapsing,
    /// The small things of it that are on a piece: their number and that piece.
    small: Vec<(usize, usize)>,
    /// The same of a neighbour, on pieces of this one: they stay.
    others: Vec<(usize, usize)>,
    /// Somebody who is there, on which piece.
    crowd: Vec<(usize, usize)>,
    began: f64,
    /// For each storey where it stands and half of its sides; None: it has no walls.
    rooms: Vec<Option<Room>>,
}

/// Where it stands, x, y, z and the turn, and half of its sides, as the shader of the walls asks.
/// INFERRED: that the box of the game is that of what is drawn above the ground.
type Room = ([f64; 4], [f64; 3]);

/// *walls*: what is drawn of a storey. *low*: how high its foot is.
fn room(walls: &Block, low: f64, turn: f64) -> Room {
    let [x, _, z] = walls.middle();
    let half = |axis: usize| (walls.high[axis] - walls.low[axis]) / 2.0;
    let is_across = (turn.rem_euclid(180.0) - 90.0).abs() < 45.0;
    let [wide, deep] = if is_across { [half(2), half(0)] } else { [half(0), half(2)] };
    ([x, low, z, turn.to_radians()], [wide, (walls.high[1] - low).max(0.0) / 2.0, deep])
}

/// OURS: what a building has under the ground from the beginning fades in this share of its time;
/// later that would be seen, too, which has sunk.
const UNDER: f64 = 0.3;

pub(super) struct Going {
    /// The numbers of the buildings in the scene.
    taken: BTreeSet<usize>,
    clicked: Vec<Clicked>,
    falls: Vec<Falls>,
    ruins: Ruins,
    /// The outlines on the ground that go when it begins, by their middles: the shade is theirs.
    plots: Vec<(f64, [f64; 2])>,
    poses: Vec<Pose>,
    /// What draws the walls of who goes was handed over to this model.
    has_walls: bool,
    /// It draws all of them, so nothing else does.
    hides: bool,
}

impl Default for Going {
    fn default() -> Self {
        let none = Breaks { pieces: Vec::new(), shards: Shards::new(1.0, std::iter::empty()) };
        Self {
            taken: BTreeSet::new(),
            clicked: Vec::new(),
            falls: Vec::new(),
            ruins: Ruins::new(none),
            plots: Vec::new(),
            poses: Vec::new(),
            has_walls: false,
            hides: false,
        }
    }
}

/// The *pose* of a small thing whose piece went that *way*.
fn beside(pose: Pose, way: Way) -> Pose {
    let spin = pose.spin.or(Some(Spin { axis: [0.0, 1.0, 0.0], pivot: STILL }));
    let angle = if pose.angle == 0.0 { UNSEEN } else { pose.angle };
    Pose { way: minus(pose.way, way), angle, spin, ..pose }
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

impl Falls {
    /// Where all of it is at the second *now*, into *poses* and *ruins*, and into *walls* what the
    /// shader of the game draws. *hides*: that draws all of a wall, as in Anno 1800; in Anno 117
    /// only what bursts off it.
    fn puts(
        &self,
        (now, ground, hides): (f64, f64, bool),
        poses: &mut [Pose],
        ruins: &mut Ruins,
        walls: &mut Vec<Collapse>,
    ) {
        let (mut lone, many) = (Vec::new(), poses.len());
        let mut falls: Vec<(BTreeSet<u32>, f64)> = vec![Default::default(); self.rooms.len()];
        for mut own in self.way.at(now) {
            if own.number < many {
                ruins.carries.insert(own.number, own.rest);
            }
            // Something of a neighbour is on it: it goes without the shader, which would hide that.
            let is_shared = self.others.iter().any(|on| on.1 == own.number);
            if let (Some(time), Some(there), false) =
                (own.time, falls.get_mut(own.storey), is_shared)
            {
                there.0.insert(own.number as u32);
                there.1 = time;
                if hides {
                    own.pose.faded = 1.0;
                }
            }
            // The ground hides in the games what is under it; ours is seen from the side, too.
            let under = (own.share / UNDER).min(1.0);
            ruins.leaves.insert(own.number as u32, under.max(own.pose.faded));
            if own.number >= many {
                lone.push((own.number, own.pose));
            } else if is_shared {
                // A small thing is never less faded than its piece, and the neighbour's stays.
                let sinks = if own.pose.faded >= 1.0 { GONE } else { -own.pose.way[1] };
                poses[own.number] = Pose { way: [0.0, -sinks, 0.0], faded: 0.0, ..own.pose };
            } else {
                poses[own.number] = own.pose;
            }
        }
        for (number, host) in &self.small {
            let pose = lone.iter().find(|own| own.0 == *number).map_or(HOME, |own| own.1);
            ruins.beside.push((*number, beside(pose, poses[*host].way)));
        }
        let faded = ((now - self.began) / LEAVES).clamp(0.0, 1.0);
        for (number, host) in &self.crowd {
            ruins.leaves.insert(*number as u32, 1.0);
            ruins.beside.push((*number, beside(Pose { faded, ..HOME }, poses[*host].way)));
        }
        let others = self.others.iter();
        ruins.beside.extend(others.map(|own| (own.0, beside(HOME, poses[own.1].way))));
        for ((pieces, time), room) in falls.into_iter().zip(&self.rooms) {
            let Some((stands, extents)) = room.filter(|_| !pieces.is_empty()) else { continue };
            walls.push(Collapse { pieces, time, stands, extents, ground });
        }
    }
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
        let from = all.first().map(|&at| [there[at].x, there[at].z]);
        for &at in &all {
            let [x, z] = from.unwrap_or_default();
            let far = (there[at].x - x).hypot(there[at].z - z);
            self.goes_away(at, &there[at], far, all.len() == 1);
        }
    }

    /// Which of the numbers of pieces and small things are of that building.
    fn its(&self, at: usize) -> Vec<usize> {
        let own = self.pieces.owners.iter().enumerate();
        own.filter(|own| *own.1 == Some(at)).map(|own| own.0).collect()
    }

    /// *far*: from the pointer; *alone*: only then the game lets it be heard.
    fn goes_away(&mut self, at: usize, own: &Stand, far: f64, alone: bool) {
        let (began, its) = (self.last.unwrap_or(0.0), self.its(at));
        let Some(folder) = self.folder.clone().filter(|_| !its.is_empty()) else { return };
        let (mut placed, mut known) = (Vec::new(), HashMap::new());
        let mut entries = Vec::new();
        for number in its {
            let Some(at) = self.pieces.placements.get(number).copied().flatten() else { continue };
            let entry = *known.entry(at).or_insert(placed.len());
            if entry == placed.len() {
                placed.push(self.pieces.entries[at].clone());
            }
            entries.push((number, entry));
        }
        let origins = placed.iter().map(|own| own.origin).collect();
        let cfg = own.cfg.clone();
        let read = thread::spawn(move || Read::of(&folder, &cfg, &placed));
        if alone {
            let place = self.places()[at].map_or([own.x, self.ground, own.z], |own| own.middle());
            heard::happens(heard::Noise {
                number: 0,
                whose: Some(Whose::File(own.cfg.replace('\\', "/"))),
                what: What::Removed,
                place,
                loud: 1.0,
                lasts: 0.0,
                at: Instant::now(),
            });
        }
        self.going.clicked.push(Clicked { read, at, began, far, entries, origins });
    }

    /// What was read of a building that was clicked: it begins to go.
    fn begins_to_go(&mut self) {
        let (read, waits) = std::mem::take(&mut self.going.clicked)
            .into_iter()
            .partition::<Vec<Clicked>, _>(|own| own.read.is_finished());
        self.going.clicked = waits;
        for own in read {
            let found = own.read.join().unwrap_or_else(|_| Err("a panic".into()));
            let Read { rules, goes, ones: kinds, smoke, walls, mirrored } = match found {
                Ok(read) => read,
                Err(why) => {
                    // It is there until the scene without it comes.
                    crate::journal::tells(&format!("NOT FOUND, how it goes: {why}"));
                    continue;
                }
            };
            if !self.going.has_walls {
                let has = walls.and_then(|(own, noise)| {
                    self.going.hides = own.casts(); // only Anno 1800 has a shadow of them
                    self.model.has_collapse(own, &noise)
                });
                self.going.has_walls = has.is_ok();
                if let Err(why) = has {
                    crate::journal::tells(&format!("NOT FOUND, how walls fall: {why}"));
                }
            }
            let pieces = &self.pieces;
            let its: BTreeSet<usize> = self.its(own.at).into_iter().collect();
            let small = pieces.things().map(|own| (own.number, own.host));
            let small = small.filter(|own| its.contains(&own.0));
            let (crowd, small) = small.partition(|own| pieces.crowd.contains(&own.0));
            let others = pieces.things().filter(|own| !its.contains(&own.number));
            let others = others.filter(|own| its.contains(&own.host));
            let others = others.map(|own| (own.number, own.host)).collect();
            let one = |&(number, entry): &(usize, usize)| {
                let (is, storey) = kinds[entry];
                One { number, is, origin: own.origins[entry], storey }
            };
            let ones: Vec<One> = own.entries.iter().map(one).collect();
            // What has no entry is there until the end, as what is not known.
            let known: BTreeSet<usize> = ones.iter().map(|own| own.number).collect();
            let without = its.len() - known.len();
            if without > 0 {
                crate::journal::tells(&format!(
                    "NOT DRAWN: how {without} parts go: they have no entry"
                ));
            }
            let left = its.difference(&known).map(|&number| One {
                number,
                is: Is::Model { ignores: true },
                origin: STILL,
                storey: 0,
            });
            let ones: Vec<One> = ones.into_iter().chain(left).collect();
            let mut walls_of: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
            for own in &ones {
                if own.is == (Is::Model { ignores: false }) {
                    walls_of.entry(own.storey).or_default().push(own.number);
                }
            }
            let way = Collapsing::new((rules, goes), own.began, own.far, mirrored, ones);
            if way.unknown() > 0 {
                let many = way.unknown();
                crate::journal::tells(&format!(
                    "NOT FOUND: how {many} parts (cloth, light, smoke, ground) fade: they stay"
                ));
            }
            let (stand, places) = (&self.stands[own.at], self.places());
            for (storey, dust) in smoke.into_iter().enumerate() {
                let put = [stand.x, self.ground, stand.z, stand.turn.to_radians()];
                let begins = way.times(storey)[0].max(self.last.unwrap_or(0.0));
                match (dust, &mut self.particles) {
                    (Ok((mut dust, high)), Some(to)) => {
                        dust.add(self.model.gl(), (to, &mut self.flights));
                        dust.falls([put[0], put[1] + high, put[2], put[3]], begins);
                        self.settling.push(dust);
                    }
                    (Err(why), _) => crate::journal::tells(&format!("NOT FOUND, no smoke: {why}")),
                    _ => {} // nothing of this game's smoke can be drawn
                }
            }
            let is_its = |on: &[f64; 2]| whose(&places, *on) == Some(own.at);
            let plots = self.plot.iter().map(middle).filter(is_its);
            let begins = way.times(0)[0];
            self.going.plots.extend(plots.map(|own| (begins, own)));
            let began = own.began;
            let blocks = &self.pieces.blocks;
            let storeys = 0..=walls_of.keys().max().copied().unwrap_or(0);
            let lowest = storeys.clone().next_back();
            let rooms = storeys.map(|storey| {
                let all: Vec<Block> = walls_of
                    .get(&storey)?
                    .iter()
                    .filter_map(|&own| blocks.get(own))
                    .copied()
                    .collect();
                let walls = around(&all)?;
                // The lowest one stands on the ground, whatever of it is below.
                let is_lowest = Some(storey) == lowest;
                let low = if is_lowest { self.ground } else { walls.low[1].max(self.ground) };
                Some(room(&walls, low, stand.turn))
            });
            let rooms = rooms.collect();
            self.going.falls.push(Falls { way, small, others, crowd, began, rooms });
        }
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
        !self.going.clicked.is_empty() || self.going.falls.iter().any(|own| now < own.way.ends())
    }

    /// Go on to *now* with what was taken away; whether it moves. *before*: the second of the last
    /// picture.
    pub(super) fn razes(&mut self, before: f64, now: f64) -> Result<bool, String> {
        mark(&mut self.trace, "what is taken away is read");
        self.begins_to_go();
        if self.going.falls.is_empty() {
            return Ok(!self.going.clicked.is_empty());
        }
        mark(&mut self.trace, "what is taken away goes");
        let goes = |own: &[f64; 2]| {
            let mut due = self.going.plots.iter().filter(|own| own.0 <= now);
            due.any(|gone| gone.1 == *own)
        };
        self.plot.retain(|own| !goes(&middle(own)));
        // Once more after the end, when all of it is left out.
        if self.going.falls.iter().all(|own| own.way.ends() <= before) {
            return Ok(!self.going.clicked.is_empty());
        }
        let own = &mut self.going;
        own.poses.clear();
        own.poses.resize(self.pieces.blocks.len(), HOME);
        own.ruins.now.clear();
        own.ruins.beside.clear();
        own.ruins.leaves.clear();
        own.ruins.carries.clear();
        let (mut walls, hides) = (Vec::new(), own.has_walls && own.hides);
        for falls in &own.falls {
            let at = (now, self.ground, hides);
            falls.puts(at, &mut own.poses, &mut own.ruins, &mut walls);
        }
        if own.has_walls {
            self.model.falls_alone(&walls);
        }
        let (poses, ruins, floor) = (&own.poses[..], &own.ruins, Some(self.ground));
        self.model.take(&self.pieces, poses, Some(ruins), &[], floor)?;
        let moved = Moved { poses, thrown: &ruins.beside, ruins: Some(ruins), floor };
        self.signs_now = Some(self.signs.moved(self.side, self.carried.now(&moved)));
        self.model.hold(self.lived, poses, &ruins.beside, Some(ruins), &[]);
        Ok(true)
    }

    /// A show or an open model has all pieces for itself.
    pub(super) fn forgets_going(&mut self) {
        if !self.going.falls.is_empty() || !self.going.clicked.is_empty() {
            self.model.falls_alone(&[]);
            let Going { has_walls, hides, .. } = self.going;
            self.going = Going { has_walls, hides, ..Going::default() };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "reads installed game assets: ANNO_GAMES"]
    fn teardown_smoke_windows_and_particle_lifetimes() {
        use anno_files::cfg::Node;
        use anno_files::collapse::Rules;
        use anno_files::emitter::played;
        use anno_files::game::{Game, Which};
        use anno_files::rdp::Rdp;
        use anno_files::sequence::Sequences;

        let games = std::env::var("ANNO_GAMES").expect("set ANNO_GAMES to both installations");
        let mut checked = Vec::new();
        for folder in games.split(';').map(str::trim).filter(|folder| !folder.is_empty()) {
            let game = Game::open(std::path::Path::new(folder)).unwrap();
            let cfg = Rules::read(&game).unwrap().smoke;
            let bytes = game.bytes(&game.loaded_cfg(&cfg)).unwrap();
            let text = String::from_utf8_lossy(&bytes);
            let root = Node::read(&text);
            let units = game.effect_units().unwrap();
            let mut tested = 0;
            for sequence in Sequences::read(&root).all {
                let emitters = played(&cfg, &root, sequence.id, &game);
                for window in sequence.effects {
                    assert!(window.end > window.start && sequence.speed > 0.0);
                    let emitter = emitters.iter().find(|e| e.entry == window.effect).unwrap();
                    let start = window.start / sequence.speed;
                    assert_eq!(emitter.run.since(start), Some(0.0));
                    if start > 0.0 {
                        assert_eq!(emitter.run.since(0.0), None);
                    }
                    let effect = Rdp::read(&game.bytes(&emitter.file).unwrap(), units).unwrap();
                    assert!(!effect.particles.is_empty());
                    assert!(effect.duration().is_finite() && effect.duration() > 0.0);
                    assert!(effect.particles.iter().all(|p| p.life > 0));
                    println!(
                        "{:?} {cfg} sequence {} {window:?} {} particles in {}",
                        game.which,
                        sequence.id,
                        effect.particles.len(),
                        emitter.file
                    );
                    tested += 1;
                }
            }
            assert!(tested > 0, "no smoke window tested for {:?}", game.which);
            checked.push(game.which);
        }
        for which in [Which::Anno1800, Which::Anno117] {
            assert!(checked.contains(&which), "ANNO_GAMES is missing {which:?}");
        }
    }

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
