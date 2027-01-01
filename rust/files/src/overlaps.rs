//! Buildings whose radius may not reach into that of another of their kind: a guild house beside a guild house, a villa
//! beside a guest house. Both games refuse the second one. Here is which building has such a radius, how large it is and
//! whose it may not meet; to refuse it in the hand is the work of the window.
//!
//! The middles of two buildings are dx and dz apart, in tiles; they stand too near if `(r1 + r2)^2 > dx^2 + dz^2`. Just
//! touching is allowed.
//! - Anno 1800, `ItemContainer`: both have the `SocketScope` Radius and the same `SocketScopeRadiusOverlapCategory`, which
//!   is not None; r is `SocketScopeRadius`. The check of what is in the hand is 0x140b331c0, that of each that stands
//!   0x140b33450. Confirmed by `checks`, 2026-12-30.
//! - Anno 117, `BuildingRestriction`: the `RestrictionCategory` of the one that stands is in the `CheckAgainstList` of the
//!   one in the hand; r is `RestrictionRadius`. 0x1434fa650 goes through all that stand (the compare is at 0x1434fabc4),
//!   0x1434fae60 gives r. For a military tower that r gets smaller by the percents of what works on it there; nothing
//!   does in this program, so r is as the data says. Read 2026-12-31.
use std::collections::HashMap;

use crate::catalogue::sources;
use crate::game::{Game, Which};
use crate::inherited::{self, Assets};
use crate::modules::Part;

/// The radius of a building that keeps others away.
#[derive(Clone, Debug, PartialEq)]
pub struct Radius {
    /// In tiles, from the middle of the building.
    pub tiles: f64,
    /// As the data calls it: "Guildhouse", "Villa". Empty: it has none, and keeps nobody away itself.
    pub category: String,
    /// The categories that it may not meet when it is in the hand.
    pub against: Vec<String>,
}

impl Radius {
    /// Whether it may not be set down so far from *other*, which stands there. *off*: from middle to middle, in tiles.
    pub fn meets(&self, other: &Self, off: [f64; 2]) -> bool {
        let reach = self.tiles + other.tiles;
        let is_kept = self.against.iter().any(|own| own.eq_ignore_ascii_case(&other.category));
        is_kept && reach * reach > off[0] * off[0] + off[1] * off[1]
    }
}

/// All such buildings of a game.
#[derive(Clone, Debug, Default)]
pub struct Radii {
    by_asset: HashMap<i64, Radius>,
    by_file: HashMap<String, i64>,
}

impl Radii {
    pub fn read(game: &Game) -> Result<Self, String> {
        let text = game.bytes(sources(game.which).assets)?;
        let all = inherited::defaults(game).ok_or("properties.xml is not readable")?;
        let (path, tag): (_, &[u8]) = match game.which {
            Which::Anno1800 => ("itemcontainer", b"<ItemContainer>\n<ItemContainer />"),
            _ => ("buildingrestriction", b"<BuildingRestriction>\n<BuildingRestriction />"),
        };
        let part = Part::new(path, game, &all)?;
        let mut assets = Assets::read(&text, tag).ok_or("assets.xml is not readable")?;
        assets.with_templates(&part.usual, |_| true);
        let mut found = Self::default();
        for line in assets.with_tag() {
            let Some(own) = part.of(&mut assets, &line) else { continue };
            let value = |name: &str| own.value(name).trim();
            let (radius, category, against) = match game.which {
                Which::Anno1800 if value("socketscope").eq_ignore_ascii_case("Radius") => {
                    let own = value("socketscoperadiusoverlapcategory");
                    (value("socketscoperadius"), own, own)
                }
                Which::Anno1800 => continue,
                _ => {
                    let own = value("restrictioncategory");
                    (value("restrictionradius"), own, value("checkagainstlist"))
                }
            };
            let is_one = |own: &&str| !own.is_empty() && !own.eq_ignore_ascii_case("None");
            let against = against.split(';').map(str::trim).filter(is_one);
            let Ok(tiles) = radius.parse() else { continue };
            let own = Radius {
                tiles,
                category: Some(category).filter(is_one).unwrap_or_default().to_owned(),
                against: against.map(str::to_owned).collect(),
            };
            if own.category.is_empty() && own.against.is_empty() {
                continue;
            }
            for file in assets.first(&line, |own| inherited::files(own, game)) {
                found.by_file.entry(file).or_insert(line[0]);
            }
            found.by_asset.insert(line[0], own);
        }
        Ok(found)
    }

    /// None: nothing keeps it apart from others.
    pub fn of(&self, guid: i64) -> Option<&Radius> {
        self.by_asset.get(&guid)
    }

    /// That of the first building that shows the file *cfg*, in small letters.
    pub fn of_file(&self, cfg: &str) -> Option<&Radius> {
        self.of(*self.by_file.get(cfg)?)
    }

    pub fn all(&self) -> impl Iterator<Item = (i64, &Radius)> {
        self.by_asset.iter().map(|own| (*own.0, own.1))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    #[test]
    fn two_that_just_touch_may_stand() {
        let one = |tiles, category: &str, against: &[&str]| Radius {
            tiles,
            category: category.into(),
            against: against.iter().map(|own| (*own).to_owned()).collect(),
        };
        let villa = one(3.0, "Villa", &["Villa", "GuestHouse"]);
        let tower = one(2.0, "Tower", &["Tower"]);
        assert!(villa.meets(&villa, [5.9, 0.0]));
        assert!(!villa.meets(&villa, [6.0, 0.0]));
        assert!(!villa.meets(&villa, [-4.5, 4.5]));
        assert!(!villa.meets(&tower, [0.0, 0.0]));
    }

    /// Run by hand: `cargo test -p anno_files what_keeps_apart -- --ignored --nocapture`, with the folders of the games in
    /// ANNO_GAMES.
    #[test]
    #[ignore = "needs the games"]
    fn what_keeps_apart() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let all = Radii::read(&game).unwrap();
            let mut kinds = BTreeMap::<_, Vec<_>>::new();
            for (guid, own) in all.all() {
                assert!(own.tiles > 0.0, "{guid}");
                let kind = (own.category.clone(), own.against.join(" "));
                kinds.entry(kind).or_default().push((guid, own.tiles));
            }
            for ((category, against), mut own) in kinds {
                own.sort_by_key(|own| own.0);
                println!(
                    "APART {:?} {category} against {against}: {} {own:?}",
                    game.which,
                    own.len()
                );
            }
            println!("APART {:?}: {} files", game.which, all.by_file.len());
        }
    }
}
