//! "Stand it beside the game's": the open building of a modder on one ground between those of the
//! game that are nearest to it, in one light, while the camera rides round them: the check by eye
//! whether it belongs there. Which ones are nearest says `Shelf::neighbours`. OURS: the row, and
//! the shot.
use anno_files::markers::Markers;
use anno_files::neighbours::Near;
use anno_files::scene::{self, Extent, Stand};

use super::scenes::GUESSED;
use super::streets::Laid;
use super::{News, State, Told, is, journal};
use crate::chain_scene::Whole;
use crate::shelf::Shelf;

/// What the scene is called, after the name of the object.
pub(super) const BESIDE: &str = "beside the game's";
/// How many of the game's stand beside it.
const MANY: usize = 4;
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

/// That its kind was guessed, and which one: such neighbours can be the wrong ones.
fn guess(shelf: &Shelf, near: &[Near]) -> Option<String> {
    let first = near.iter().find(|own| own.is_guess)?;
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
            let found = shelf.neighbours(&own.file, MANY);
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
            reporter.tell(News::ChainStands((
                number,
                shelf,
                name,
                found.map(|own| (own, Laid::new())),
            )));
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
