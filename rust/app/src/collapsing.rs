//! Where each part of a building is while it is taken away in the build mode, as the games do it:
//! `anno_files::collapse` has the formulas, this has which part takes which of them, and when.
//!
//! Anno 1800 takes a skyscraper from the top (0x140d59a20, read 2026-12-30: the roof, whose number
//! stands beside the list of storeys, 0x140d58ce4; then that list from its end; the building itself
//! last): each begins later than the one before, and is over more quickly (100 and -75 ms, say
//! its assets).
//!
//! OURS: the middle of the scene stands for the corner of the island, from which the tilt counts
//! its tiles; a piece of several entries goes with the one that has the most triangles in it.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use anno_effects::shape::{HOME, Pose, Way};
use anno_files::cfg::Node;
use anno_files::collapse::{Collapses, Goes, Rules};
use anno_files::game::Game;
use anno_files::ghost_noise::GhostNoise;
use anno_files::parts::Kind;
use anno_render::collapse::Texts;

use crate::model::{Placed, is_mirrored};
use crate::site_dust::SiteDust;

/// How the buildings of the game in that folder go, once it was asked for.
type Known = (PathBuf, Result<Arc<Collapses>, String>);

static KNOWN: Mutex<Option<Known>> = Mutex::new(None);

/// Read once for each game.
pub fn known(folder: &Path, game: &Game) -> Result<Arc<Collapses>, String> {
    let mut all = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((of, own)) = &*all
        && of == folder
    {
        return own.clone();
    }
    let own = Collapses::read(game).map(Arc::new);
    *all = Some((folder.to_owned(), own.clone()));
    own
}

/// What is read of a building when it is clicked, before any of it moves.
pub struct Read {
    pub rules: Rules,
    pub goes: Goes,
    /// What each of the entries that were asked for is, and its storey.
    pub ones: Vec<(Is, usize)>,
    /// The smoke of each storey from the top, and how high it stands.
    pub smoke: Vec<Result<(SiteDust, f64), String>>,
    /// What draws its walls, or why nothing does.
    pub walls: Result<(Texts, GhostNoise), String>,
    /// The viewer has the x of the game the other way round.
    pub mirrored: bool,
}

/// The files that were read for it.
struct Files<'a>(&'a Game, HashMap<String, Node>);

impl Files<'_> {
    fn of(&mut self, file: &str) -> &Node {
        let game = self.0;
        self.1.entry(file.to_owned()).or_insert_with(|| {
            Node::read(&String::from_utf8_lossy(&game.bytes(file).unwrap_or_default()))
        })
    }

    fn is(&mut self, own: &Placed, rules: &Rules) -> Is {
        match own.kind {
            Kind::Model => {
                let root = self.of(&own.cfg);
                let entry = root.entries("models", "MODEL").nth(own.entry);
                let says = entry.and_then(|own| own.number("ignoreruinstate"));
                Is::Model { ignores: says.is_some_and(|own| own != 0.0) }
            }
            Kind::Prop => {
                let root = self.of(&own.prop);
                let Some(beside) = &rules.beside else {
                    // Anno 117 has a prop as a file of its own in the building's, and its models
                    // go as all models do, each about its own place (0x1424d22be hands the
                    // collapse on to such files; only a model takes it, 0x1424b43e6).
                    let entry = root.entries("models", "MODEL").next();
                    let says = entry.and_then(|own| own.number("ignoreruinstate"));
                    return Is::Model { ignores: says.is_some_and(|own| own != 0.0) };
                };
                let root = if root.name == "prop" { Some(root) } else { root.find("prop") };
                let kind = root.map_or("", |own| own.value("type"));
                Is::Prop { stays: beside.lies(kind) }
            }
            Kind::Decal => Is::Ground,
            _ => Is::Other,
        }
    }
}

impl Read {
    /// That of the building *cfg* of the game in that *folder*, with those *entries*.
    pub fn of(folder: &Path, cfg: &str, entries: &[Placed]) -> Result<Self, String> {
        let game = &*Game::shared(folder)?;
        let all = known(folder, game)?;
        let (rules, goes) = (all.rules.clone(), all.of(cfg));
        let piled = if goes.storeys.is_some() { all.piled(game, cfg) } else { Vec::new() };
        let mut files = Files(game, HashMap::new());
        let its = |own: &str| own.eq_ignore_ascii_case(&cfg.replace('\\', "/"));
        // A floor has its entries at its height or above, the building itself its own file.
        let above = |own: &Placed| {
            let is_on = |own: &Placed, high: f64| !its(&own.cfg) && own.origin[1] > high - NEAR;
            piled.iter().filter(|floor| !is_on(own, floor.1)).count()
        };
        let ones = entries.iter().map(|own| (files.is(own, &rules), above(own))).collect();
        let smoke = |cfg: &str, high: f64| {
            SiteDust::of_going(game, cfg, &rules.smoke).map(|own| (own, high))
        };
        let floors = piled.iter().rev().map(|own| smoke(&own.0, own.1));
        let smoke = floors.chain([smoke(cfg, 0.0)]).collect();
        let walls = Texts::read(game).and_then(|own| Ok((own, GhostNoise::read(game)?)));
        Ok(Self { rules, goes, ones, smoke, walls, mirrored: is_mirrored(game.which) })
    }
}

/// Two heights are the same then, in tiles.
const NEAR: f64 = 1e-3;

/// What a part is to the games when its building goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Is {
    /// *ignores*: its .cfg says `IgnoreRuinState`.
    Model { ignores: bool },
    /// *stays*: it does not fall over (`Beside::lies`).
    Prop { stays: bool },
    /// A picture on the ground.
    Ground,
    /// Cloth, a light, smoke.
    Other,
}

/// A part of it: a piece or a small thing of the scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct One {
    pub number: usize,
    pub is: Is,
    /// Where its entry stands, as the viewer has it.
    pub origin: Way,
    /// So many storeys are above it, the roof as one of them.
    pub storey: usize,
}

/// Where one is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now {
    pub number: usize,
    pub pose: Pose,
    /// Of its time, from 0 to 1.
    pub share: f64,
    /// The time of the shader of the walls; None: they are drawn as always.
    pub time: Option<f64>,
    pub storey: usize,
    /// How much is seen of the lamps, smoke and cloth on it.
    pub rest: f64,
}

pub struct Collapsing {
    rules: Rules,
    goes: Goes,
    /// The second of the click, and after so many seconds it begins.
    began: f64,
    delay: f64,
    is_mirrored: bool,
    ones: Vec<One>,
    last: usize,
}

impl Collapsing {
    /// *far*: so many tiles from the pointer to the building.
    pub fn new(
        (rules, goes): (Rules, Goes),
        began: f64,
        far: f64,
        is_mirrored: bool,
        ones: Vec<One>,
    ) -> Self {
        let delay = rules.delay(far) / 1000.0;
        let last = ones.iter().map(|own| own.storey).max().unwrap_or(0);
        Self { rules, goes, began, delay, is_mirrored, ones, last }
    }

    /// When a storey begins, and how many seconds it lasts.
    pub fn times(&self, storey: usize) -> [f64; 2] {
        let [later, longer] = self.goes.storeys.unwrap_or([0.0; 2]).map(|own| own / 1000.0);
        let above = storey as f64;
        let begins = self.began + self.delay + later * above;
        [begins, self.goes.lasts / 1000.0 + longer * above]
    }

    /// The second at which nothing is left of it.
    pub fn ends(&self) -> f64 {
        let of = |storey| self.times(storey).iter().sum::<f64>();
        (0..=self.last).map(of).fold(self.began, f64::max)
    }

    /// What is not known to go in some way of its own, for the report: it is there until the end.
    pub fn unknown(&self) -> usize {
        let is_so = |own: &&One| match own.is {
            Is::Model { .. } => false,
            Is::Prop { .. } => self.rules.beside.is_none(),
            Is::Ground | Is::Other => self.rules.rest.is_none(),
        };
        self.ones.iter().filter(is_so).count()
    }

    /// Where all of it is at the second *now*.
    pub fn at(&self, now: f64) -> impl Iterator<Item = Now> + '_ {
        let is_over = now >= self.ends();
        self.ones.iter().map(move |own| {
            let [begins, lasts] = self.times(own.storey);
            let share = ((now - begins) / lasts).clamp(0.0, 1.0);
            let (pose, time) = if is_over || share >= 1.0 {
                (Pose { faded: 1.0, ..HOME }, None)
            } else {
                self.one(own, share)
            };
            let share = if is_over { 1.0 } else { share };
            let rest = if is_over || share >= 1.0 { 0.0 } else { self.rest(false, share) };
            Now { number: own.number, pose, share, time, storey: own.storey, rest }
        })
    }

    /// How much is seen of what is neither a model nor a prop.
    fn rest(&self, is_ground: bool, share: f64) -> f64 {
        self.rules.rest.map_or(1.0, |own| own.seen(is_ground, self.goes.fades, share))
    }

    fn one(&self, own: &One, share: f64) -> (Pose, Option<f64>) {
        if matches!(own.is, Is::Ground | Is::Other) {
            let seen = self.rest(own.is == Is::Ground, share);
            return (Pose { faded: 1.0 - seen, ..HOME }, None);
        }
        if self.goes.fades {
            return (Pose { faded: share, ..HOME }, None);
        }
        let [x, _, z] = own.origin;
        // The game's x runs the other way.
        let at = [if self.is_mirrored { -x } else { x }, z];
        let put = |sunk: f64, [a, b, c, d]: [f64; 4], seen: f64| {
            let turn = if self.is_mirrored { [a, -b, -c, d] } else { [a, b, c, d] };
            let pose = Pose::turned([0.0, -sunk, 0.0], turn, own.origin);
            Pose { faded: 1.0 - seen, ..pose }
        };
        match own.is {
            Is::Model { ignores: false } if share > 0.0 => {
                let there = self.rules.stands(at, share);
                let seen = there.seen.unwrap_or(1.0);
                (put(there.sunk, there.turn, seen), Some(self.rules.time * share))
            }
            Is::Prop { stays } => {
                let falls = self.rules.falls(at, stays, share);
                (falls.map_or(HOME, |own| put(own.sunk, own.turn, own.seen)), None)
            }
            _ => (HOME, None),
        }
    }
}

#[cfg(test)]
mod tests {
    use anno_effects::shape::STILL;

    use super::*;

    fn way(folder: &str, storeys: Option<[f64; 2]>, ones: Vec<One>) -> (Collapsing, bool) {
        let game = Game::open(folder.as_ref()).unwrap();
        let rules = Rules::read(&game).unwrap();
        let is_1800 = rules.beside.is_some();
        let goes = Goes { lasts: 3000.0, fades: false, storeys };
        (Collapsing::new((rules, goes), 10.0, 0.0, true, ones), is_1800)
    }

    /// Both games: a model, one that ignores it, a barrel, its ground, and a flag.
    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn each_part_goes_as_its_game_says() {
        let all = [
            Is::Model { ignores: false },
            Is::Model { ignores: true },
            Is::Prop { stays: false },
            Is::Ground,
            Is::Other,
        ];
        let one = |(number, is)| One { number, is, origin: [1.0, 0.0, 2.3], storey: 0 };
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let ones = all.into_iter().enumerate().map(one).collect();
            let (own, is_1800) = way(folder, None, ones);
            let at = |now: f64| own.at(now).collect::<Vec<_>>();
            assert_eq!(own.ends(), 13.0);
            assert!(at(10.0).iter().all(|own| own.pose == HOME && own.time.is_none()));
            assert!(at(13.0).iter().all(|own| own.pose.faded == 1.0));
            let [model, ignores, prop, ground, other] = at(12.7)[..] else { panic!() };
            // The walls: turned a little, and only in one game sunk by the program itself.
            assert!(model.time.is_some_and(|own| (own - 1.35).abs() < 1e-6));
            assert!(model.pose.spin.is_some() && (model.pose.way[1] == 0.0) == is_1800);
            assert_eq!(model.pose.faded == 0.0, is_1800);
            assert!(ignores.pose == HOME && ignores.time.is_none());
            // Without a rule a prop is there until the end.
            assert_eq!(prop.pose != HOME, is_1800, "{prop:?}");
            if is_1800 {
                assert!(prop.pose.way[1] < -1.9 && prop.pose.faded > 0.5);
            }
            // After 9 / 10 of the time; the ground of Anno 1800 begins later than all else.
            let gone = |from: f64| ((0.9 - from) / (1.0 - from)).sqrt();
            let first = if is_1800 { 1.0 / 1.5 } else { 0.5 };
            assert!(ground.pose.way == STILL && (ground.pose.faded - gone(first)).abs() < 1e-6);
            assert!((other.pose.faded - gone(0.5)).abs() < 1e-6);
            assert!((other.rest + other.pose.faded - 1.0).abs() < 1e-9);
            assert_eq!(own.unknown(), if is_1800 { 0 } else { 1 });
        }
    }

    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn the_roof_goes_first_and_the_ground_floor_last() {
        let games = std::env::var("ANNO_GAMES").unwrap();
        let is = Is::Model { ignores: false };
        let one = |storey| One { number: storey, is, origin: [0.0; 3], storey };
        let (own, _) =
            way(games.split(';').next().unwrap(), Some([100.0, -75.0]), (0..3).map(one).collect());
        let times = [own.times(0), own.times(2)];
        assert!((times[0][0] - 10.0).abs() < 1e-9 && (times[0][1] - 3.0).abs() < 1e-9);
        assert!((times[1][0] - 10.2).abs() < 1e-9 && (times[1][1] - 2.85).abs() < 1e-9);
        let begun: Vec<bool> = own.at(10.15).map(|own| own.time.is_some()).collect();
        assert_eq!(begun, [true, true, false]);
    }
}
