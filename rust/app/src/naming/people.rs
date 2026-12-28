//! Who the people in the streets are, and whose house a house is: app/people_names.py. A walker's
//! file only says "residence_tier03_large_m", but assets.xml names the .cfg of each house and who
//! lives in it, and the files of the houses and those of the people name the tier the same way.
//! Which way that is, is each game's own.
use std::collections::BTreeMap;

use anno_files::game::Which;

use super::words::{PEOPLE, is_number};
use crate::titles::words;

const HOUSES: &str = "/buildings/";
const BUILDS: [&str; 7] = ["lean", "muscular", "plus", "large", "small", "normal", "child"];
/// How the games' own assets write it out.
const SEX: [(&str, &str); 2] = [("m", "male"), ("f", "female")];

/// A house as assets.xml has it: its .cfg, who lives there and what it is called.
pub struct Home<'a> {
    pub cfg: &'a str,
    pub lives: &'a str,
    pub house: &'a str,
}

/// The people of one game.
#[derive(Clone, Debug)]
pub struct People {
    which: Which,
    /// Of each tier who they are, and their house.
    known: BTreeMap<String, (String, String)>,
}

fn plain(path: &str) -> String {
    path.trim().replace('\\', "/").to_lowercase()
}

fn stem(path: &str) -> &str {
    let base = path.rsplit('/').next().unwrap_or(path);
    base.rsplit_once('.').map_or(base, |own| own.0)
}

/// How many digits it starts with, and what is behind them; None: with none.
fn digits(own: &str) -> Option<(&str, &str)> {
    let rest = own.trim_start_matches(|own: char| own.is_ascii_digit());
    (rest.len() < own.len()).then(|| own.split_at(own.len() - rest.len()))
}

/// The tier in a file of Anno 1800 named like its houses, and the rest of the name:
/// residence_tier03_large_m_01, residence_colony_01_tier_01_normal_f_02 (TIER in
/// app/asset_facts_1800.py).
fn tier_1800(path: &str) -> Option<(String, String)> {
    let base = stem(path);
    let own = base.strip_prefix("residen")?;
    let own = own.strip_prefix("ce_").or_else(|| own.strip_prefix("t_"))?;
    let of_colony = || {
        let own = own.strip_prefix("col")?;
        let own = own.strip_prefix("ony").or_else(|| own.strip_prefix("on")).unwrap_or(own);
        let own = own.strip_prefix('_').unwrap_or(own);
        let (number, rest) = digits(own).map_or(("", own), |own| own);
        Some((number, rest.strip_prefix('_')?))
    };
    let of_tier = |own: &str| {
        let own = own.strip_prefix("hacienda_").unwrap_or(own).strip_prefix('t')?;
        let own = own.strip_prefix("ier").unwrap_or(own);
        let (number, rest) = digits(own.strip_prefix('_').unwrap_or(own))?;
        rest.starts_with('_').then(|| (number.to_owned(), rest.to_owned()))
    };
    let (colony, rest) = of_colony().unwrap_or(("", own));
    let (number, rest) = of_tier(rest)?;
    Some((format!("{colony}/{number}"), rest))
}

/// Who a file of Anno 117 is of: .../celtic/units/.../resident_tier02_lean_m_01.cfg (PERSON in
/// app/asset_facts_117.py).
fn person_117(path: &str) -> Option<(String, String)> {
    let own = stem(path).strip_prefix("resident_tier")?;
    let (number, rest) = digits(own)?;
    let folder = path.rsplit_once('/')?.0.to_owned() + "/";
    let people = &folder[..folder.rfind("/units/")?];
    let name = people.rsplit('/').next()?;
    Some((format!("{name}/tier{number}"), rest.strip_prefix('_')?.to_owned()))
}

/// The people and the tier of a house of Anno 117: .../celtic/buildings/.../
/// residence_tier02_estate01.cfg (HOUSE in app/asset_facts_117.py).
fn home_117(path: &str) -> Option<String> {
    let at = path.find(HOUSES)?;
    let inside = &path[at + HOUSES.len()..];
    let tier = |(from, _): (usize, &str)| {
        let own = &inside[from + "residence".len()..];
        let own = own.strip_prefix('s').unwrap_or(own).strip_prefix("_tier")?;
        let (number, rest) = digits(own.strip_prefix('_').unwrap_or(own))?;
        rest.starts_with('_').then_some(number)
    };
    // The last one that is named so.
    let number = inside.rmatch_indices("residence").find_map(tier)?;
    Some(format!("{}/tier{number}", path[..at].rsplit('/').next()?))
}

fn person(which: Which, path: &str) -> Option<(String, String)> {
    match which {
        Which::Anno1800 => tier_1800(path),
        Which::Anno117 => person_117(path),
    }
}

/// The tier that a house's file names, in Anno 1800 else one of the folders that it is in.
fn home(which: Which, path: &str) -> Option<String> {
    match which {
        Which::Anno117 => home_117(path),
        Which::Anno1800 => {
            let mut own = path;
            loop {
                if let Some((tier, _)) = tier_1800(own) {
                    return Some(tier);
                }
                own = own.rsplit_once('/')?.0;
            }
        }
    }
}

/// Whether the files of all houses have that in their names, whatever part they are.
fn is_of_a_house(word: &str) -> bool {
    let own = word.to_lowercase();
    let is_counted = |head: &str| own.strip_prefix(head).is_some_and(is_number);
    matches!(
        own.as_str(),
        "roman"
            | "celtic"
            | "egypt"
            | "residence"
            | "residences"
            | "res"
            | "colony"
            | "hacienda"
            | "tier"
            | "estate"
            | "skin"
            | "house"
            | "building"
    ) || own
        .strip_prefix("building")
        .is_some_and(|own| own.len() == 1 && own.as_bytes()[0].is_ascii_lowercase())
        || is_counted("tier")
        || is_counted("t")
}

impl People {
    /// From all houses that name who lives in them. A tier whose houses do not agree on that has
    /// no name; its house has the shortest: "Engineer Residence", and not "Engineer Skyscraper:
    /// Level 1".
    pub fn of<'a>(which: Which, homes: impl Iterator<Item = Home<'a>>) -> Self {
        let mut found: BTreeMap<String, (Vec<&str>, Vec<&str>)> = BTreeMap::new();
        for own in homes.filter(|own| !own.lives.is_empty()) {
            let Some(tier) = home(which, &plain(own.cfg)) else { continue };
            let (who, houses) = found.entry(tier).or_default();
            if !who.contains(&own.lives) {
                who.push(own.lives);
            }
            houses.push(own.house);
        }
        let one = |(tier, (who, houses)): (String, (Vec<&str>, Vec<&str>))| {
            let &[who] = who.as_slice() else { return None };
            let named = houses.into_iter().filter(|own| !own.is_empty());
            let house = named.min_by_key(|own| own.chars().count()).unwrap_or_default();
            Some((tier, (who.to_owned(), house.to_owned())))
        };
        Self { which, known: found.into_iter().filter_map(one).collect() }
    }

    /// What a part of a house in the model file *path* is called: "Artista Residence", or "roof
    /// double" for more than its walls; "" when it is none.
    pub fn house(&self, path: &str) -> String {
        let path = plain(path);
        let tier = path.contains(HOUSES).then(|| home(self.which, &path)).flatten();
        let Some((_, name)) = tier.and_then(|own| self.known.get(&own)) else {
            return String::new();
        };
        let said = words(stem(&path));
        let is_said = |own: &&str| !is_of_a_house(own) && !is_number(&own.replace('_', ""));
        let said: Vec<&str> = said.split_whitespace().filter(is_said).collect();
        if name.is_empty() || said.is_empty() { name.clone() } else { said.join(" ") }
    }

    /// "Artisans, male, large with cane" for the model or .cfg file *path* of a person, "" when it
    /// is none.
    pub fn title(&self, path: &str) -> String {
        let path = plain(path);
        if !path.contains(PEOPLE) {
            return String::new();
        }
        let own = person(self.which, &path);
        let known = own.and_then(|(tier, rest)| Some((self.known.get(&tier)?.0.as_str(), rest)));
        let sex_of = |word: &str| SEX.iter().find(|own| own.0 == word);
        let without = |said: &[&str], sex: &str| {
            let kept = said.iter().filter(|own| **own != sex && !is_number(own));
            kept.copied().collect::<Vec<_>>().join(" ")
        };
        if let Some((who, rest)) = known {
            let said = words(&rest);
            let said: Vec<&str> = said.split_whitespace().collect();
            let sex = said.iter().find_map(|own| sex_of(own));
            let rest = without(&said, sex.map_or("", |own| own.0));
            let parts = [who, sex.map_or("", |own| own.1), rest.as_str()];
            let parts: Vec<&str> = parts.into_iter().filter(|own| !own.is_empty()).collect();
            return parts.join(", ");
        }
        let said = words(stem(&path));
        let mut said: Vec<&str> = said.split_whitespace().collect();
        if said.len() > 1 && said.last() == Some(&"tier") {
            said.pop(); // "tourism_normal_f_tier07"
        }
        // "m_resident_buy_basket" is a thing that a man holds: only who has a name, or is named
        // "tourism_normal_f", is a person.
        let Some((sex, written)) = said.last().and_then(|own| sex_of(own)) else {
            return String::new();
        };
        let said = without(&said, sex);
        match said.rsplit_once(' ') {
            // "tourism normal" is one of the tourism.
            Some((who, build)) if BUILDS.contains(&build) => format!("{who}, {written}, {build}"),
            _ => said, // basket_f is the basket of a woman
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_game_names_its_people_its_own_way() {
        let homes = [
            Home {
                cfg: "data\\graphics\\buildings\\residence\\residence_tier03\\residence_tier03_01.cfg",
                lives: "Artisans",
                house: "Artisan Residence",
            },
            Home {
                cfg: "data/x/residence_colony_01_tier_01_02.cfg",
                lives: "Jornaleros",
                house: "",
            },
        ];
        let own = People::of(Which::Anno1800, homes.into_iter());
        let folder = "data/graphics/units/inhabitants/";
        let said = own.title(&format!("{folder}residence_tier03_large_m_with_cane_01.cfg"));
        assert_eq!(said, "Artisans, male, large with cane");
        let said = own.title(&format!("{folder}residence_colony_01_tier_01_normal_f_02.cfg"));
        assert_eq!(said, "Jornaleros, female, normal");
        assert_eq!(own.title(&format!("{folder}tourism_normal_f.cfg")), "tourism, female, normal");
        let part = "data/graphics/buildings/residence_tier03/rdm/residence_tier_03_roof.rdm";
        assert_eq!(own.house(part), "roof");

        let homes = [Home {
            cfg: "data/base/graphics/celtic/buildings/residence/residence_tier02_estate01.cfg",
            lives: "Smiths",
            house: "Smith Residence",
        }];
        let own = People::of(Which::Anno117, homes.into_iter());
        let path = "data/base/graphics/celtic/units/inhabitants/residents/a/";
        let said = own.title(&format!("{path}resident_tier02_lean_m_01.cfg"));
        assert_eq!(said, "Smiths, male, lean");
    }
}
