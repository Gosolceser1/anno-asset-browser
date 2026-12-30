//! "Stand it beside the game's": the open building of a modder on one ground between those of the
//! game that are nearest to it, in one light, while the camera rides round them: the check by eye
//! whether it belongs there. Which ones are nearest says `Shelf::neighbours`. OURS: the row, and
//! the shot.
use std::collections::HashSet;

use anno_files::markers::Markers;
use anno_files::neighbours::Near;
use anno_files::scene::{self, Extent, Stand};

use super::scenes::GUESSED;
use super::{News, State, Told, is, journal};
use crate::chain_scene::Whole;
use crate::shelf::Shelf;

/// What the scene is called, after the name of the object.
pub(super) const BESIDE: &str = "beside the game's";
/// How many of the game's stand beside it.
const MANY: usize = 4;
/// Among how many of the nearest it looks for that many that are not of one family.
const ASKED: usize = 48;
/// What the .ifo of a building at the shore or in the water has, in both games.
const SHORE: [&str; 3] = ["QuayArea", "InvisibleQuayArea", "WaterBlocker"];
/// In what the search says of a neighbour whose kind was not known.
const IS_GUESS: &str = "is guessed";
/// "Once around it, low" of the Show menu.
const ROUND: usize = 1;

/// One row: that object in the middle, the nearest one of the game at its left, the second at its
/// right, and so on outward; all on the tiles.
fn row(own: (&str, Extent), others: &[(String, Extent)]) -> Vec<Stand> {
    let mut all = vec![(own.0.to_owned(), own.1)];
    for (at, other) in others.iter().enumerate() {
        if at % 2 == 0 {
            all.insert(0, other.clone());
        } else {
            all.push(other.clone());
        }
    }
    let (stands, extents): (Vec<_>, Vec<_>) =
        all.into_iter().map(|(cfg, own)| (Stand { cfg, ..Stand::default() }, own)).unzip();
    scene::lined_up(&stands, &extents).iter().map(Stand::snapped).collect()
}

/// The first *MANY* of *near* that lie each in a folder of its own: the looks of one building (four
/// farms of the hacienda) say no more than one of them. Too few folders: the next nearest as well.
fn different(near: Vec<Near>) -> Vec<Near> {
    let folder = |own: &Near| own.cfg.rsplit_once('/').map(|own| own.0.to_owned());
    let mut seen = HashSet::new();
    let (first, more): (Vec<_>, Vec<_>) =
        near.into_iter().partition(|own| seen.insert(folder(own)));
    first.into_iter().chain(more).take(MANY).collect()
}

/// That object and the *others* in one row, all of that game.
fn stood(shelf: &Shelf, cfg: &str, others: Vec<String>) -> Vec<Stand> {
    let extent = |own: &str| scene::extent(&Markers::read(own, &shelf.game), 0.0);
    let others: Vec<_> = others.into_iter().map(|own| (own.clone(), extent(&own))).collect();
    let all = row((cfg, extent(cfg)), &others);
    for own in &all {
        let [low, high] = extent(&own.cfg);
        journal::tells(&format!("{BESIDE}: {} at {}, {low:.1} to {high:.1}", own.cfg, own.x));
    }
    all
}

fn is_at_shore(own: &Markers) -> bool {
    own.outlines.iter().any(|own| SHORE.contains(&own.0))
}

/// Not those at the shore, for a building that stands on land: quays on flat ground say nothing of
/// how it looks. Without an .ifo nobody knows where it stands, and all stay.
fn on_its_ground(shelf: &Shelf, cfg: &str, mut near: Vec<Near>) -> Vec<Near> {
    let of = |own: &str| Markers::read(own, &shelf.game);
    let its = of(cfg);
    if !its.outlines.is_empty() && !is_at_shore(&its) {
        near.retain(|own| !is_at_shore(&of(&own.cfg)));
    }
    near
}

/// That its kind was guessed, and which one: such neighbours can be the wrong ones.
fn guess(shelf: &Shelf, near: &[Near]) -> Option<String> {
    let first = near.iter().find(|own| own.why.contains(IS_GUESS))?;
    let thing = shelf.catalogue.things.iter().find(|own| own.guids.contains(&first.guid));
    let kind = thing.map_or("", |own| own.group.as_str());
    Some(format!(
        "{GUESSED}{kind}, by the files of the game that it names; no list of the game has it"
    ))
}

impl State {
    /// Find the nearest ones of the game; `hears_chain` goes on.
    pub(super) fn asks_beside(&self) {
        let own = self.object.borrow().clone();
        let own = own.and_then(|own| Some((self.shelf_of(own.which)?, own)));
        let Some((shelf, own)) = own.filter(|own| own.0.game.is_modded(&own.1.file)) else {
            return self.say("Open a building from outside the game first".into());
        };
        let (number, reporter) = (self.asks_no_more(), self.reporter.clone());
        self.say(format!("Looking for its neighbors in {} …", is(shelf.which())));
        std::thread::spawn(move || {
            let found = shelf.neighbours(&own.file, ASKED);
            let found = found.map(|near| different(on_its_ground(&shelf, &own.file, near)));
            let found = found.and_then(|near| {
                if near.is_empty() {
                    return Err("the game has no building of its kind on such ground".into());
                }
                for own in &near {
                    journal::tells(&format!("{BESIDE}: {}: {}, {}", own.name, own.cfg, own.why));
                }
                let said = guess(&shelf, &near).into_iter().collect();
                let stands =
                    stood(&shelf, &own.file, near.into_iter().map(|own| own.cfg).collect());
                Ok(Whole { stands, goes: Vec::new(), tour: None, said })
            });
            if let Err(why) = &found {
                journal::tells(&format!("{BESIDE}: {why}"));
            }
            let name = format!("{} {BESIDE}", own.lead.name);
            reporter.tell(News::ChainStands((number, shelf, name, found)));
        });
    }

    /// The scene is there: the camera rides round it, once.
    pub(super) fn rides_round(&self) {
        if self.rounds.replace(false) && self.is_scene() {
            let _ = self.tell.send(Told::Films(ROUND));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quay_is_at_the_shore() {
        let of = |kinds: &[&'static str]| {
            let outlines = kinds.iter().map(|own| (*own, vec![[0.0, 0.0], [1.0, 1.0]])).collect();
            is_at_shore(&Markers { outlines, ..Markers::default() })
        };
        assert_eq!(
            [of(&[]), of(&["BuildBlocker"]), of(&["BuildBlocker", "QuayArea"])],
            [false, false, true]
        );
    }

    #[test]
    fn one_of_each_family() {
        let near = |all: &[&str]| {
            let of = |own: &&str| Near {
                cfg: (*own).into(),
                name: String::new(),
                guid: 0,
                why: String::new(),
                is_guess: false,
            };
            let all = different(all.iter().map(of).collect());
            all.into_iter().map(|own| own.cfg).collect::<Vec<_>>().join(" ")
        };
        let all = ["a/1", "a/2", "b/1", "c/1", "a/3", "d/1", "e/1"];
        assert_eq!(near(&all), "a/1 b/1 c/1 d/1");
        assert_eq!(near(&all[..5]), "a/1 b/1 c/1 a/2");
    }

    #[test]
    fn it_stands_between_the_nearest() {
        let other = |name: &str| (name.to_owned(), [-2.0, 2.0]);
        let names = |many: usize| {
            let others: Vec<_> = ["a", "b", "c", "d"].map(other).into_iter().take(many).collect();
            let all = row(("own", [-4.0, 4.0]), &others);
            assert!(all.windows(2).all(|own| own[0].x < own[1].x));
            assert!(all.iter().all(|own| own.x.fract() == 0.0));
            all.into_iter().map(|own| own.cfg).collect::<Vec<_>>().join(" ")
        };
        assert_eq!([0, 1, 4].map(names), ["own", "a own", "c a own b d"]);
    }
}
