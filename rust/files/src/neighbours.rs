//! The buildings of the game that come nearest to one that a modder made: whom it should stand
//! beside, and with whom it is compared. This is the viewer's own, and no rule of a game.
//!
//! What a building is made of says most: files that few buildings name speak louder than those that
//! all name (a file counts ln(all / those that name it)). Two are as near as the share of what they
//! have in common is of all that both name, times the smaller of their grounds through the larger.
//!
//! Only the same kind and region are compared. An object that the game's list knows (`Catalogue`)
//! has both; for a loose one the nearest `VOTES` vote, each as strongly as it is near.
use std::collections::{HashMap, HashSet};

use crate::catalogue::{Catalogue, Rank, Thing};
use crate::cores::shared;
use crate::extract::{Said, said};
use crate::footprints::Ground;
use crate::game::Game;

/// So many of the nearest say what a loose object is.
const VOTES: usize = 12;

#[derive(Clone, Debug, PartialEq)]
pub struct Near {
    pub cfg: String,
    pub name: String,
    pub guid: i64,
    /// Its regions, its kind, its ground, and what it has in common; also when the kind is only
    /// guessed, because the object is in no list of the game.
    pub why: String,
}

/// How many tiles it is wide and deep, and how many it takes.
fn ground(cfg: &str, game: &Game) -> Option<([usize; 2], usize)> {
    let own = Ground::read(cfg, game)?;
    let long = |at: usize| {
        let all = || own.tiles.iter().map(|own| own[at]);
        let ends = all().fold(f64::MIN, f64::max) - all().fold(f64::MAX, f64::min);
        ends.round() as usize + 1
    };
    (!own.tiles.is_empty()).then(|| ([long(0), long(1)], own.tiles.len()))
}

struct One<'a> {
    thing: &'a Thing,
    cfg: String,
    regions: Vec<String>,
    sides: [usize; 2],
    tiles: usize,
    files: HashSet<u32>,
}

/// How much two have in common of all that both name, and how many files that are.
fn common(own: &HashSet<u32>, other: &HashSet<u32>, loud: &dyn Fn(u32) -> f64) -> (f64, usize) {
    // In an order of their own, so that the sum is the same each time.
    let sum = |all: &mut dyn Iterator<Item = &u32>| {
        let mut all: Vec<u32> = all.copied().collect();
        all.sort_unstable();
        (all.iter().map(|own| loud(*own)).sum::<f64>(), all.len())
    };
    let (shared, count) = sum(&mut own.intersection(other));
    let (all, _) = sum(&mut own.union(other));
    (if all > 0.0 { shared / all } else { 0.0 }, count)
}

/// What most of *votes* say, each with its weight; of equal ones the first by name.
fn most<'a>(votes: impl Iterator<Item = (&'a str, f64)>) -> Option<&'a str> {
    let mut all: HashMap<&str, f64> = HashMap::new();
    votes.for_each(|(own, weight)| *all.entry(own).or_default() += weight);
    let mut all: Vec<_> = all.into_iter().collect();
    all.sort_by(|one, other| other.1.total_cmp(&one.1).then(one.0.cmp(other.0)));
    all.first().map(|own| own.0)
}

/// The *many* buildings of the *game* nearest to the object *cfg*, the nearest first; never one of
/// an open mod. *regions*: those of an asset. Err: why there is nothing to compare it with.
pub fn neighbours(
    game: &Game,
    catalogue: &Catalogue,
    regions: &dyn Fn(i64) -> Vec<String>,
    cfg: &str,
    many: usize,
) -> Result<Vec<Near>, String> {
    Town::new((game, catalogue), None, regions).among(cfg, many, true)
}

fn regions_of(thing: &Thing, regions: &dyn Fn(i64) -> Vec<String>) -> Vec<String> {
    let mut all: Vec<String> = thing.guids.iter().flat_map(|own| regions(*own)).collect();
    all.sort();
    all.dedup();
    all
}

/// All buildings of the game, read once for many questions.
pub struct Town<'a> {
    game: &'a Game,
    catalogue: &'a Catalogue,
    regions: &'a dyn Fn(i64) -> Vec<String>,
    web: Said,
    all: Vec<One<'a>>,
}

impl<'a> Town<'a> {
    /// *bare*: the same game without the mods that lie over *game*. With it the buildings that the mods
    /// replace are there as the game ships them; else they are left out.
    pub fn new(
        (game, catalogue): (&'a Game, &'a Catalogue),
        bare: Option<(&'a Game, &'a Catalogue)>,
        regions: &'a dyn Fn(i64) -> Vec<String>,
    ) -> Self {
        let of_mods: HashSet<&str> =
            game.mods().iter().flat_map(|own| &own.files).map(|own| own.name.as_str()).collect();
        let web: Said = said(game);
        let (theirs, listed) = bare.unwrap_or((game, catalogue));
        let things = listed.things.iter().filter(|own| own.rank != Rank::Other);
        let things: Vec<(&Thing, &String)> = things
            .filter_map(|own| Some((own, own.files.iter().find(|own| own.ends_with(".cfg"))?)))
            .filter(|own| bare.is_some() || !of_mods.contains(own.1.as_str()))
            .collect();
        let found = shared(things.len(), |at| {
            let cfg = things[at].1;
            Some((ground(cfg, theirs)?, web.reached(cfg)))
        });
        let all = things.iter().zip(found).filter_map(|((thing, cfg), found)| {
            let ((sides, tiles), files) = found?;
            let regions = regions_of(thing, regions);
            Some(One { thing, cfg: (*cfg).clone(), regions, sides, tiles, files })
        });
        let all = all.collect();
        Self { game, catalogue, regions, web, all }
    }

    /// The *many* nearest to *cfg*; of every kind where not *is_same_kind*.
    pub fn among(&self, cfg: &str, many: usize, is_same_kind: bool) -> Result<Vec<Near>, String> {
        let (game, catalogue) = (self.game, self.catalogue);
        let own_files = self.web.reached(cfg);
        let of = |thing: &Thing| regions_of(thing, self.regions);
        let all: Vec<&One> = self.all.iter().filter(|own| own.cfg != cfg).collect();
        if all.is_empty() {
            return Err("the game has no buildings to compare it with".into());
        }
        let mut users: HashMap<u32, u32> = HashMap::new();
        all.iter().flat_map(|own| &own.files).for_each(|own| *users.entry(*own).or_default() += 1);
        let count = all.len() as f64;
        let loud = |file: u32| (count / f64::from(users.get(&file).copied().unwrap_or(1))).ln();
        let its = ground(cfg, game);
        let mut near: Vec<(f64, usize, &One)> = all
            .iter()
            .map(|own| {
                let own: &One = own;
                let (shared, count) = common(&own_files, &own.files, &loud);
                let size = its
                    .map_or(1.0, |its| its.1.min(own.tiles) as f64 / its.1.max(own.tiles) as f64);
                (shared * size, count, own)
            })
            .collect();
        near.sort_by(|one, other| other.0.total_cmp(&one.0).then(one.2.cfg.cmp(&other.2.cfg)));
        let known = catalogue.things.iter().find(|own| own.files.iter().any(|own| own == cfg));
        let known = known.filter(|own| own.rank != Rank::Other);
        let first = || near.iter().take(VOTES).filter(|own| own.0 > 0.0);
        let kind = known.map(|own| own.group.as_str());
        let kind = kind.or_else(|| most(first().map(|own| (own.2.thing.group.as_str(), own.0))));
        let kind = kind.ok_or(
            "it is in no list of the game, and names nothing that a building of the game names",
        )?;
        let its_regions = known.map(of).filter(|own| !own.is_empty()).unwrap_or_else(|| {
            let same = first().filter(|own| own.2.thing.group == kind);
            let votes =
                same.flat_map(|own| own.2.regions.iter().map(|name| (name.as_str(), own.0)));
            most(votes).map(String::from).into_iter().collect()
        });
        let is_there = |own: &One| {
            own.regions.is_empty() && its_regions.is_empty()
                || own.regions.iter().any(|own| its_regions.contains(own))
        };
        let fits = near
            .iter()
            .filter(|own| (!is_same_kind || own.2.thing.group == kind) && is_there(own.2));
        let guess = if known.is_some() { "" } else { "; the kind is guessed from such files" };
        let found: Vec<Near> = fits
            .take(many)
            .map(|(_, count, own)| Near {
                cfg: own.cfg.clone(),
                name: own.thing.name.clone(),
                guid: own.thing.guids.first().copied().unwrap_or_default(),
                why: format!(
                    "{}{}, {} x {} tiles, {count} files in common{guess}",
                    own.regions.iter().map(|own| format!("{own}, ")).collect::<String>(),
                    own.thing.group,
                    own.sides[0],
                    own.sides[1],
                ),
            })
            .collect();
        if found.is_empty() {
            let place = its_regions.join(" and ");
            return Err(format!("the game has no other building of the kind {kind} in {place}"));
        }
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regions::Regions;

    #[test]
    fn rare_files_speak_louder() {
        let loud = |own: u32| if own == 1 { 0.0 } else { 2.0 };
        let [one, other, third]: [HashSet<u32>; 3] =
            [[1, 2, 3].into(), [1, 2].into(), [1, 4].into()];
        assert_eq!(common(&one, &other, &loud), (0.5, 2));
        assert_eq!(common(&one, &third, &loud), (0.0, 1));
        assert_eq!(most([("b", 1.0), ("a", 0.5), ("a", 0.6)].into_iter()), Some("a"));
        assert_eq!(most([("b", 1.0), ("a", 1.0)].into_iter()), Some("a"));
        assert_eq!(most([].into_iter()), None);
    }

    #[test]
    #[ignore = "needs the games, and a loose object in ANNO_LOOSE"]
    fn a_building_stands_among_its_kind() {
        let loose = std::env::var("ANNO_LOOSE").unwrap();
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let is_117 = folder.contains("117");
            let mut game = Game::open(std::path::Path::new(folder)).unwrap();
            let mut asked: Vec<String> = Vec::new();
            if is_117 {
                let (with, name) = crate::mods::opened(std::path::Path::new(&loose)).unwrap();
                game = Game::open_with(std::path::Path::new(folder), &[with]).unwrap();
                asked.push(name);
            }
            let catalogue = Catalogue::read(&game).unwrap();
            let (regions, _) = Regions::open(&game).unwrap();
            let regions =
                |own: i64| regions.of(own).into_iter().map(String::from).collect::<Vec<_>>();
            let built = catalogue.things.iter().filter(|own| own.rank == Rank::Built);
            let built: Vec<&Thing> = built.filter(|own| !own.files.is_empty()).collect();
            asked.extend([3, 5, 8].map(|part| built[built.len() * part / 10].files[0].clone()));
            for cfg in asked {
                let start = std::time::Instant::now();
                let found = neighbours(&game, &catalogue, &regions, &cfg, 6);
                println!("{cfg}, {} ms", start.elapsed().as_millis());
                match found {
                    Ok(all) => {
                        assert!(all.iter().all(|own| own.cfg != cfg && game.has(&own.cfg)));
                        all.iter().for_each(|own| println!("  {}: {}", own.name, own.why));
                    }
                    Err(why) => println!("  {why}"),
                }
            }
        }
    }
}
