//! The streets under a production chain. Where they lie is ours (`chain_ways`); which street it is, is the game's.
//!
//! Which street: the first one that the game itself takes in that region. Anno 1800: `RegionStreets`, `StreetNormal`, in
//! assets.xml. Anno 117: `StreetConfig`, `PerRegion`, `StreetBase`, in properties.xml, and for a region that is not there
//! in assets.xml (Egypt, in the profile of the rivals).
//!
//! How it is drawn is not here: that is one way for these and for the streets that somebody lays.
use std::collections::BTreeMap;

use anno_files::catalogue::sources;
use anno_files::cfg::Node;
use anno_files::game::{Game, Which};

/// The middle of each tile in quarters of a tile, and which street it has.
pub type Tiles = BTreeMap<[i64; 2], i64>;

/// The elements *name* of the *text*, one after the other. None lies in another one of that name.
fn parts<'a>(text: &'a str, name: &str) -> impl Iterator<Item = Node> + 'a {
    let (opens, closes) = (format!("<{name}>"), format!("</{name}>"));
    let mut left = text;
    std::iter::from_fn(move || {
        let from = left.find(&opens)?;
        let to = from + left[from..].find(&closes)? + closes.len();
        let own = Node::read(&left[from..to]);
        left = &left[to..];
        Some(own)
    })
}

/// The first street that such parts of the *text* name for the *region*.
fn named(which: Which, text: &str, region: &str) -> Option<i64> {
    let region = region.to_lowercase();
    let (part, street) = match which {
        Which::Anno1800 => ("RegionStreets", "streetnormal"),
        Which::Anno117 => ("StreetConfig", "streetbase"),
    };
    let of = |own: Node| {
        let all = own.child(&part.to_lowercase())?;
        let all = if which == Which::Anno117 { all.child("perregion")? } else { all };
        all.child(&region)?.value(street).trim().parse().ok()
    };
    parts(text, part).find_map(of)
}

/// Which street is laid in the *region* of the *game*. None: NOT FOUND.
fn street(game: &Game, assets: &str, region: &str) -> Option<i64> {
    let which = game.which;
    let usual = (which == Which::Anno117).then(|| game.bytes(sources(which).properties).ok());
    let usual =
        usual.flatten().and_then(|own| named(which, &String::from_utf8_lossy(&own), region));
    usual.or_else(|| named(which, assets, region))
}

/// The street of the *region* on these tiles, the middles of which are *roads*: each in quarters of a tile, x and z of
/// the scene, as the window keeps the streets that somebody lays (`desk::streets::Laid`). Err: what was NOT FOUND.
pub fn tiles(game: &Game, region: &str, roads: &[[f64; 2]]) -> Result<Tiles, String> {
    if roads.is_empty() {
        return Ok(Tiles::new());
    }
    let assets = game.bytes(sources(game.which).assets).map_err(|why| why.to_string())?;
    let missing = || format!("NOT FOUND: the street that is laid in the region {region:?}");
    let street = street(game, &String::from_utf8_lossy(&assets), region).ok_or_else(missing)?;
    let quarters = |own: &[f64; 2]| own.map(|own| (4.0 * own).round() as i64);
    Ok(roads.iter().map(|own| (quarters(own), street)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_region_has_the_street_that_its_game_names() {
        let text = "<A><RegionStreets><Moderate><StreetNormal>7</StreetNormal></Moderate>\
                    <Colony01><StreetNormal>8</StreetNormal></Colony01></RegionStreets></A>";
        assert_eq!(named(Which::Anno1800, text, "Colony01"), Some(8));
        assert_eq!(named(Which::Anno1800, text, "Arctic"), None);
        // What the other game says does not count.
        assert_eq!(named(Which::Anno117, text, "Moderate"), None);
        let text = "<StreetConfig><PerRegion><Roman><StreetUpgrade1>1</StreetUpgrade1></Roman>\
                    </PerRegion></StreetConfig><StreetConfig><PerRegion><Roman><StreetBase>2\
                    </StreetBase></Roman></PerRegion></StreetConfig>";
        assert_eq!(named(Which::Anno117, text, "Roman"), Some(2));
    }
}
