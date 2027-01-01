//! Anno 117: beside which buildings the end of a street is not rounded. `Blocking/SuppressesRoundStreetCurves` says it;
//! 0x142a752b0 reads it, and when a street is laid 0x142edff70 looks for such a building at each of its two ends (read by
//! `drawing`, 2026-12-31). Which tiles it looks at is for who draws the streets.
use std::collections::HashSet;

use crate::catalogue::sources;
use crate::game::{Game, Which};
use crate::inherited::{self, Assets};
use crate::modules::Part;

/// The files of these buildings.
#[derive(Clone, Debug, Default)]
pub struct Sharp(HashSet<String>);

impl Sharp {
    /// In Anno 1800 there are none.
    pub fn read(game: &Game) -> Result<Self, String> {
        let mut found = HashSet::new();
        if game.which != Which::Anno117 {
            return Ok(Self(found));
        }
        let text = game.bytes(sources(game.which).assets)?;
        let all = inherited::defaults(game).ok_or("properties.xml is not readable")?;
        let part = Part::new("blocking", game, &all)?;
        let tag = b"<SuppressesRoundStreetCurves>";
        let mut assets = Assets::read(&text, tag).ok_or("assets.xml is not readable")?;
        let is_on = |own: &crate::cfg::Node| own.value("suppressesroundstreetcurves").trim() == "1";
        assets.with_templates(&part.usual, is_on);
        for line in assets.with_tag() {
            if part.of(&mut assets, &line).is_some_and(|own| is_on(&own)) {
                let all = assets.looks(&line).into_iter().flatten();
                found.extend(all.filter(|own| !own.is_empty()));
            }
        }
        Ok(Self(found))
    }

    /// *cfg*: in small letters, as it stands in the archives.
    pub fn keeps_streets_sharp(&self, cfg: &str) -> bool {
        self.0.contains(cfg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run by hand with the folders of the games in ANNO_GAMES.
    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn which_buildings_keep_streets_sharp() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let own = Sharp::read(&game).unwrap();
            let mut all: Vec<_> = own.0.iter().collect();
            all.sort_unstable();
            println!("SHARP {:?}: {} files", game.which, all.len());
            all.iter().for_each(|own| println!("  {own}"));
            assert!(all.iter().all(|own| own.ends_with(".cfg") && **own == own.to_lowercase()));
            assert_eq!(all.is_empty(), game.which != Which::Anno117);
        }
    }
}
