//! What makes a building whole, as lines of the facts: the spot of the island that it stands on,
//! what stands apart from it there, the spots of its modules, and the ground that it works on. All
//! of it from `anno_files::whole_building`; the fertility and the modules have lines already.
use std::sync::Arc;

use anno_files::facts::{Facts, Line};
use anno_files::footprints::Ground;
use anno_files::game::{Game, Which};
use anno_files::whole_building::{Piece, Spots, Stand, Whole};
use anno_files::work_area::{Area, Areas, Counted, Needed};

use crate::journal;
use crate::shelf::Shelf;

/// Read once for each game. Err: said in the log.
pub type Read = Option<Result<Spots, String>>;

/// The words of the game's data are written together: "GoldOre", "RiverSmall".
pub(super) fn apart(kind: &str) -> String {
    let mut found = String::new();
    for letter in kind.chars() {
        if letter.is_uppercase() && found.ends_with(char::is_lowercase) {
            found.push(' ');
            found.extend(letter.to_lowercase());
        } else {
            found.push(letter);
        }
    }
    found
}

pub(super) fn spot(own: &Stand) -> String {
    format!("Island slot: {}", apart(&own.kind))
}

fn ground(own: &Area) -> String {
    let needed = match own.needed {
        None => String::new(),
        Some(Needed::Percent(many)) => format!(", {many}% free space required"),
        Some(Needed::Tiles(many)) => format!(", {many} free tiles required"),
    };
    // The orchard that is planted with nothing yet has the word None there.
    let kind = Some(apart(&own.kind)).filter(|own| own != "None" && !own.is_empty());
    let kind = kind.map_or_else(String::new, |own| format!(" ({own})"));
    format!("Radius {} tiles{needed}{kind}", own.radius)
}

/// What the building makes of its ground when it stands there alone. None: the asset does not say how
/// much it needs, or its own ground is not known.
fn alone(area: &Area, areas: &Areas, game: &Game) -> Option<Counted> {
    let own = Ground::read(area.files.first()?, game)?;
    let is_own = |at: [f64; 2]| {
        own.tiles.iter().any(|one| (0..2).all(|axis| (one[axis] - at[axis]).abs() < 0.5))
    };
    areas.counted(area, own.is_on_line, is_own, &[])
}

/// "100% in isolation · 240 of 256 tiles free · 205 required".
fn productive(own: &Counted, kind: &str, which: Which) -> String {
    let percent = (own.productivity * 100.0).round();
    let [free, all, needed] = [own.free.floor(), own.all, own.needed.ceil()];
    // Under these a tile stays free for a beekeeper of Anno 117 (`Areas::leaves_free`).
    let has_meadows = which == Which::Anno117 && kind.eq_ignore_ascii_case("beehive");
    let more = if has_meadows { ". Fields with flowers count as free space" } else { "" };
    format!("{percent}% in isolation · {free} of {all} tiles free · {needed} required{more}")
}

/// What stands apart from the building: its name is one of the makers' own, and only copied.
fn second(label: &'static str, own: &Piece) -> Line {
    let mut copies = vec![own.name.clone(), format!("GUID {}", own.guid)];
    copies.extend(own.files.iter().cloned());
    let text = "Separate building component".into();
    Line { label, text, copies: Some(copies.join("\n")) }
}

fn lines(own: &Whole, productivity: Option<String>) -> Vec<Line> {
    let mut found = Vec::new();
    let says = |label, text| Line { label, text, copies: None };
    if let Some(stand) = own.stands_on {
        found.push(says("Required site", spot(stand)));
        found.extend(stand.second.as_ref().map(|own| second("Companion asset", own)));
        found.extend(stand.on_volcano.as_ref().map(|own| second("Volcanic variant", own)));
    }
    let mut spots: Vec<String> = Vec::new();
    for own in own.modules.iter().filter_map(|own| own.1).map(spot) {
        if !spots.contains(&own) {
            spots.push(own);
        }
    }
    if !spots.is_empty() {
        found.push(says("Module sites", spots.join(", ")));
    }
    if let Some(area) = own.area {
        found.push(says("Work area", ground(area)));
        found.extend(productivity.map(|own| says("Productivity", own)));
    }
    found
}

/// Tell it behind the other lines of these *facts*. One that only other objects place has no
/// number of its own and stays as it is.
pub fn told_in(shelf: &Arc<Shelf>, spots: &mut Read, facts: &mut Facts) {
    let number = facts.entry.iter().find(|own| own.label == "GUID");
    let number = number.filter(|_| !facts.name.is_empty()).and_then(|own| own.text.parse().ok());
    let Some(guid) = number else { return };
    let spots = spots.get_or_insert_with(|| {
        let fails = |why: &String| journal::tells(&format!("NOT FOUND: the spots: {why}"));
        Spots::read(&shelf.game).inspect_err(fails)
    });
    let (Ok(spots), Ok(areas), Ok(owners)) = (&*spots, shelf.areas(), shelf.modules()) else {
        return;
    };
    let own = spots.whole(guid, owners, areas);
    let productivity = own.area.and_then(|area| {
        let counted = alone(area, areas, &shelf.game)?;
        Some(productive(&counted, &area.kind, shelf.which()))
    });
    facts.lines.extend(lines(&own, productivity));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mine_tells_its_spot_and_what_comes_with_it() {
        let gallery = Piece { guid: 7, name: "Gallery".into(), ..Piece::default() };
        let stand = Stand { kind: "GoldOre".into(), second: Some(gallery), ..Stand::default() };
        let own = Whole { stands_on: Some(&stand), ..Whole::default() };
        let all_told = lines(&own, None);
        let told: Vec<_> = all_told.iter().map(|own| (own.label, own.text.as_str())).collect();
        let all = [
            ("Required site", "Island slot: Gold ore"),
            ("Companion asset", "Separate building component"),
        ];
        assert_eq!(told, all);
        assert_eq!(all_told[1].copies.as_deref(), Some("Gallery\nGUID 7"));
        assert!(lines(&Whole::default(), None).is_empty());
        assert_eq!(["Oil", "NPCTown", "RiverSmall"].map(apart), ["Oil", "NPCTown", "River small"]);
    }

    #[test]
    fn what_a_building_makes_of_its_ground_is_told() {
        let own = Counted { free: 180.5, all: 256.0, needed: 204.8, productivity: 0.881 };
        let told = "88% in isolation · 180 of 256 tiles free · 205 required";
        assert_eq!(productive(&own, "Lumberjack", Which::Anno117), told);
        let bees = productive(&own, "Beehive", Which::Anno117);
        assert!(bees.starts_with(told) && bees.contains("flowers"));
        assert_eq!(productive(&own, "Beehive", Which::Anno1800), told);
    }

    /// Every building with a spot or an area says so, and nothing is said twice.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn each_game_tells_what_makes_its_buildings_whole() {
        use anno_files::facts::{Book, Hosts};

        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Arc::new(Shelf::read(folder.as_ref()).unwrap());
            let book = Book::read(&shelf.game).unwrap();
            shelf.modules().unwrap();
            let mut spots = None;
            let clock = std::time::Instant::now();
            told_in(&shelf, &mut spots, &mut Facts::default());
            assert!(spots.is_none());
            let mut kinds = std::collections::BTreeMap::new();
            for thing in &shelf.catalogue.things {
                let Some(file) = thing.files.first() else { continue };
                let facts = book.of(file, &shelf.catalogue, Hosts::default);
                let Some(mut facts) = facts else { continue };
                let before = facts.lines.len();
                told_in(&shelf, &mut spots, &mut facts);
                for own in &facts.lines[before..] {
                    assert!(!facts.lines[..before].iter().any(|one| one.label == own.label));
                    let of = kinds.entry(own.label).or_insert_with(|| (0, Vec::new()));
                    of.0 += 1;
                    let text = format!("{} ({file}): {}", facts.name, own.text);
                    of.1.extend((of.1.len() < 6).then_some(text));
                }
            }
            println!("{:?} in {:.1?}: {kinds:#?}", shelf.which(), clock.elapsed());
            assert!(kinds.contains_key("Required site") && kinds.contains_key("Work area"));
            println!("productivity: {} of {}", kinds["Productivity"].0, kinds["Work area"].0);
        }
    }
}
