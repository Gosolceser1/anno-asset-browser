//! The streets under a production chain. Where they lie is ours (`chain_ways`); which street it is, and which pieces lie
//! on it, is the game's.
//!
//! Which street: the first one that the game itself takes in that region. Anno 1800: `RegionStreets`, `StreetNormal`, in
//! assets.xml. Anno 117: `StreetConfig`, `PerRegion`, `StreetBase`, in properties.xml, and for a region that is not there
//! in assets.xml (Egypt, in the profile of the rivals).
//!
//! Anno 117: the pieces are files of their own (`anno_files::streets_117`), so they stand in the scene as objects. The
//! wedges between a street and a door are NOT DRAWN. Anno 1800: a tile is a part of one picture: NOT DRAWN yet.
use anno_files::catalogue::sources;
use anno_files::cfg::Node;
use anno_files::game::{Game, Which};
use anno_files::scene::Stand;
use anno_files::streets_117::{Link, Piece, Streets};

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

/// The piece as an object of the scene, which is mirrored (`Stand::place`).
fn stand(own: Piece) -> Stand {
    let ([x, _, z], [_, sin, _, cos]) = (own.place.position, own.place.rotation);
    let turn = -2.0 * sin.atan2(cos).to_degrees();
    Stand { cfg: own.cfg, x: -x, z, turn, farm: 0 }
}

/// What lies on the straight parts *links*, from one middle of a tile to another in the scene, and what is to be said.
pub fn pieces(game: &Game, region: &str, links: &[[[f64; 2]; 2]]) -> (Vec<Stand>, Vec<String>) {
    if links.is_empty() {
        return (Vec::new(), Vec::new());
    }
    if game.which == Which::Anno1800 {
        return (Vec::new(), vec!["NOT DRAWN yet: the streets".into()]);
    }
    let missing = |what: &str| (Vec::new(), vec![format!("NOT FOUND: {what}")]);
    let Ok(assets) = game.bytes(sources(game.which).assets) else {
        return missing("the streets of the game");
    };
    let Some(street) = street(game, &String::from_utf8_lossy(&assets), region) else {
        return missing(&format!("the street that is laid in the region {region:?}"));
    };
    let Some(all) = Streets::read(&assets, game) else { return missing("the pieces of streets") };
    let mirrored = |[x, z]: [f64; 2]| [-x, z];
    let link = |own: &[[f64; 2]; 2]| Link { from: mirrored(own[0]), to: mirrored(own[1]), street };
    let way = all.lay(&links.iter().map(link).collect::<Vec<_>>());
    let mut said = vec![format!("{} pieces of the street {street}", way.pieces.len())];
    said.push("NOT DRAWN: the wedges between a street and a door".into());
    said.extend(way.notes.into_iter().map(|own| format!("NOT DRAWN: {own}")));
    (way.pieces.into_iter().map(stand).collect(), said)
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_files::cfg::Place;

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

    #[test]
    fn a_piece_stands_in_the_scene_as_in_the_game() {
        for turn in [0.0_f64, 90.0, 180.0, -90.0, 45.0] {
            let (sin, cos) = (turn.to_radians() / 2.0).sin_cos();
            let rotation = [0.0, -sin, 0.0, cos];
            let place = Place { position: [3.5, 0.0, -2.5], rotation, ..Place::default() };
            let own = stand(Piece { street: 1, cfg: "a.cfg".into(), place }).place();
            assert_eq!(own.position, place.position);
            let same: f64 = own.rotation.iter().zip(rotation).map(|(a, b)| a * b).sum();
            assert!((same.abs() - 1.0).abs() < 1e-12, "{turn}: {:?}", own.rotation);
        }
    }
}
