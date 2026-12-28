//! What a part of an open model is called: plain words made of the name of its file or material,
//! and the object's own name for what is its main file. app/part_titles.py, whose comments name
//! the objects that each rule is for; `words` itself is in titles.rs.
use std::collections::BTreeSet;

use crate::titles::words;

/// Words of a material's name that tell the shader what to do, not what it shows.
const FOR_THE_SHADER: [&str; 15] = [
    "wtr", "wctout", "grss", "dcl", "pbr", "prlx", "ut", "glw", "wrpl", "plnt", "trn", "tint",
    "mat", "cropped", "atlas",
];
/// As a last word: a "box texture" is a box.
const MADE_AS: [&str; 3] = ["texture", "kit", "set"];
/// Names of a floor that say nothing of it, and those of what a building stands on.
const ANYTHING: [&str; 12] = [
    "unique", "props", "prop", "details", "detail", "decal", "decals", "complete", "part", "parts",
    "tier", "autumn",
];
const GAME: &str = "anno"; // says nothing either
const BENEATH: [&str; 5] = ["base", "socket", "foundation", "ground", "yard"];
/// So many names that start alike: two may well be of two kinds of roof.
const LIKE_THIS: usize = 3;
/// A material called like this tells its colour or its map: the texture says more.
const ONLY_LOOKS: [&str; 18] = [
    "diff", "norm", "metal", "mask", "light", "dark", "bright", "white", "black", "grey", "gray",
    "beige", "brown", "red", "green", "blue", "yellow", "orange",
];
/// The folders of the objects, in both games, and of who walks there.
const OBJECTS: &str = "/buildings/";
pub const PEOPLE: &str = "/inhabitants/";

pub fn is_number(own: &str) -> bool {
    !own.is_empty() && own.bytes().all(|own| own.is_ascii_digit())
}

fn without_digits(own: &str) -> &str {
    own.trim_end_matches(|own: char| own.is_ascii_digit())
}

fn is_word(own: char) -> bool {
    own.is_alphanumeric() || own == '_'
}

/// Whether *own* starts with *head*, whatever is large in it, and what is behind that.
fn behind<'a>(own: &'a str, head: &str) -> Option<&'a str> {
    let start = own.get(..head.len())?;
    start.eq_ignore_ascii_case(head).then(|| &own[head.len()..])
}

/// "wall_diff_02" without what says which map of a texture it is.
fn without_map(name: &str) -> &str {
    let mut own = name;
    loop {
        let rest = without_digits(own);
        if rest.len() == own.len() {
            break;
        }
        let rest =
            rest.strip_suffix(['v', 'V']).filter(|own| own.ends_with(['_', ' '])).unwrap_or(rest);
        let Some(shorter) = rest.strip_suffix(['_', ' ']) else { break };
        own = shorter;
    }
    let low = own.to_ascii_lowercase();
    for map in ["dif", "diff", "norm", "metal", "mask"] {
        if low.strip_suffix(map).is_some_and(|own| own.ends_with(['_', ' '])) {
            return &own[..own.len() - map.len() - 1];
        }
    }
    name
}

/// "02 - wood": the modelling program counts.
fn uncounted(name: &str) -> &str {
    let rest = name.trim_start_matches(|own: char| own.is_ascii_digit());
    let there = || {
        let own = rest.trim_start();
        let after = own.strip_prefix('-').filter(|_| own.len() < rest.len())?;
        let last = after.trim_start();
        (last.len() < after.len()).then_some(last)
    };
    if rest.len() < name.len() { there().unwrap_or(name) } else { name }
}

/// Whether a modelling program or the game's tools gave that name: it says nothing.
fn is_automatic(name: &str) -> bool {
    let low = name.to_lowercase();
    let own = low.as_str();
    let stands_alone = |(at, found): (usize, &str)| {
        let before = own[..at].chars().next_back();
        let after = own[at + found.len()..].chars().next();
        !before.is_some_and(is_word) && !after.is_some_and(is_word)
    };
    let is_hex = |own: &str| own.bytes().all(|own| own.is_ascii_hexdigit());
    let unnumbered = without_digits(own);
    own.contains('#')
        || own.match_indices("default").any(stands_alone)
        || own.strip_prefix("material").is_some_and(is_hex)
        || own.ends_with("material")
        || unnumbered.len() < own.len() && unnumbered.trim_end().ends_with("material")
        || matches!(
            unnumbered,
            "main" | "batch" | "even" | "uneven" | "tiling" | "tiling move" | "lambert"
                | "wtr lambert" | "wtr_lambert" | "standard" | "cutout" | "cut out"
        )
        || own.ends_with("terrain adapt")
        || own == "atlas"
        // What has no name is called after its shader.
        || own.starts_with("anno_")
        || own.starts_with("anno ")
}

/// Whether each word in it starts large and goes on small.
fn is_title(word: &str) -> bool {
    let (mut before, mut any) = (false, false);
    for own in word.chars() {
        if own.is_uppercase() && before || own.is_lowercase() && !before {
            return false;
        }
        before = own.is_uppercase() || own.is_lowercase();
        any |= before;
    }
    any
}

/// "residence tier04" reads "Residence tier 4", as the title of an object without a name.
pub fn headline(name: &str) -> String {
    let mut found = String::new();
    let mut rest = name;
    while let Some(at) = rest.find("tier") {
        let (before, own) = (&rest[..at], &rest[at + 4..]);
        let after = own.trim_start_matches(|own: char| own.is_ascii_digit());
        let number = &own[..own.len() - after.len()];
        let joined = before.chars().next_back().or_else(|| found.chars().next_back());
        found += before;
        found += "tier";
        let is_alone = !joined.is_some_and(is_word) && !after.chars().next().is_some_and(is_word);
        if is_alone && !number.is_empty() {
            let short = number.trim_start_matches('0');
            found.push(' ');
            found += if short.is_empty() { "0" } else { short };
        } else {
            found += number;
        }
        rest = after;
    }
    found += rest;
    let mut letters = found.chars();
    letters.next().map_or(String::new(), |own| own.to_uppercase().chain(letters).collect())
}

/// Without a letter before it, the shader's words and a word said twice in a row; "Roof" reads
/// "roof" like the other names.
fn plain(name: &str) -> String {
    let mut kept: Vec<String> = Vec::new();
    for word in name.split_whitespace() {
        let word = if is_title(word) { word.to_lowercase() } else { word.to_owned() };
        if !FOR_THE_SHADER.contains(&word.to_lowercase().as_str()) && kept.last() != Some(&word) {
            kept.push(word);
        }
    }
    let is_letter = |own: &str| own.chars().count() == 1;
    let low = |own: &[String], back: usize| {
        own.len().checked_sub(back).map(|at| own[at].to_lowercase()).unwrap_or_default()
    };
    if kept.len() > 1 && is_letter(&kept[0]) {
        kept.remove(0);
    }
    if [low(&kept, 3), low(&kept, 2), low(&kept, 1)] == ["adjust", "to", "terrain"] {
        kept.truncate(kept.len() - 2);
    }
    if kept.len() > 1 && low(&kept, 1) == "adjust" {
        // To the ground, or "no adjust".
        let two = low(&kept, 2) == "no" && kept.len() > 2;
        kept.truncate(kept.len() - if two { 2 } else { 1 });
    }
    let is_of_a_tool = |own: &str| {
        own.len() == 3
            && own.bytes().all(|own| own.is_ascii_hexdigit())
            && own.bytes().any(|own| own.is_ascii_digit())
    };
    if kept.len() > 1 && is_of_a_tool(&low(&kept, 1)) {
        kept.pop();
    }
    if kept.len() > 1 && MADE_AS.contains(&low(&kept, 1).as_str()) {
        kept.pop();
    }
    if kept.len() > 1 && kept.last().is_some_and(|own| is_letter(own)) {
        kept.pop(); // "tree beech g": which one
    }
    if kept == ["wooden"] || kept == ["woodens"] {
        return "wood".into();
    }
    kept.join(" ")
}

/// Without a plural or possessive s: "governor villa left wing" is in "governors villa".
fn of_one(name: &str) -> Vec<String> {
    let one = |own: &str| {
        let own = own.replace('\'', "");
        own.strip_suffix('s').map(str::to_owned).unwrap_or(own)
    };
    name.to_lowercase().split_whitespace().map(one).collect()
}

fn unnumbered(word: &str) -> String {
    without_digits(&word.to_lowercase()).to_owned()
}

/// Without the words at its start that the object's names have in another order or number. One
/// such word alone may well be what it is made of.
fn without_its_words<'a>(said: &[&'a str], own_names: &[String]) -> Vec<&'a str> {
    let known: BTreeSet<String> =
        own_names.iter().flat_map(|own| own.split_whitespace()).map(unnumbered).collect();
    let count = said.iter().take_while(|own| known.contains(&unnumbered(own))).count();
    let rest = &said[count..];
    if count < 2 {
        said.to_vec()
    } else if rest.iter().all(|own| unnumbered(own).chars().count() < 2) {
        Vec::new()
    } else {
        rest.to_vec()
    }
}

/// Without the object's own names at its start: in "Institution Roman Fire", "institution roman
/// fire walls" are "walls".
pub fn without_object(name: &str, own_names: &[String]) -> String {
    let said: Vec<&str> = name.split_whitespace().collect();
    let mut said = without_its_words(&said, own_names);
    let mut names: Vec<Vec<String>> = own_names.iter().map(|own| of_one(own)).collect();
    names.sort_by_key(|own| std::cmp::Reverse(own.len()));
    for own in names.iter().filter(|own| !own.is_empty()) {
        let start = &said[..own.len().min(said.len())];
        if of_one(&start.join(" ")) == *own {
            said.drain(..own.len());
        }
    }
    let is_which = |own: &str| {
        let own = own.to_ascii_lowercase();
        let of_many = own.strip_prefix("building");
        matches!(own.as_str(), "main" | "batch")
            || of_many.is_some_and(|own| {
                own.is_empty() || own.len() == 1 && own.as_bytes()[0].is_ascii_lowercase()
            })
    };
    if said.first().is_some_and(|own| is_which(own)) {
        said.remove(0);
    }
    without_its_words(&said, own_names).join(" ")
}

fn says_something(own: &str) -> bool {
    own != GAME && !ANYTHING.contains(&own)
}

/// Whether a *name*, like "props", tells nothing of what bears it.
pub fn fits_anything(name: &str) -> bool {
    !name.to_lowercase().split_whitespace().any(says_something)
}

/// If that name of a material can name the floor with this *number* from the ground up.
pub fn suits_floor(name: &str, number: usize) -> bool {
    let low = name.to_lowercase();
    let mut said = low.split_whitespace();
    !fits_anything(name)
        && if number > 0 {
            !said.any(|own| BENEATH.contains(&own))
        } else {
            said.any(|own| own != "ground" && own != "yard")
        }
}

/// The words that all of the *names* start with.
pub fn shared_start(names: &[String]) -> String {
    let kinds: BTreeSet<Vec<&str>> = names
        .iter()
        .filter(|own| !own.is_empty())
        .map(|own| own.split_whitespace().collect())
        .collect();
    let Some(first) = kinds.first().filter(|_| kinds.len() >= LIKE_THIS) else {
        return String::new();
    };
    let shortest = kinds.iter().map(Vec::len).min().unwrap_or(0);
    let is_shared = |at: &usize| kinds.iter().all(|own| own[*at] == first[*at]);
    let count = (0..shortest).take_while(is_shared).count();
    first[..count.min(shortest.saturating_sub(1))].join(" ")
}

/// What a surface is called: after its *material*, or after the file name of its *texture* where
/// the material's name says nothing.
pub fn surface(material: &str, texture: &str) -> String {
    let material = without_map(uncounted(material));
    let is_told = !material.is_empty() && !is_automatic(material);
    let said = if is_told { plain(&words(material)) } else { String::new() };
    let only_looks =
        !texture.is_empty() && said.split_whitespace().all(|own| ONLY_LOOKS.contains(&own));
    if !said.is_empty() && !is_number(&said) && !is_automatic(&said) && !only_looks {
        return said;
    }
    let called = if texture.is_empty() { said } else { plain(&words(without_map(texture))) };
    if is_automatic(&called) { String::new() } else { called }
}

/// The name of a surface as the files write it, for one that `surface` has no words for.
pub fn as_in_the_file(material: &str, texture: &str) -> String {
    let is_told = !material.is_empty()
        && !is_number(material)
        && !is_automatic(uncounted(&material.replace('_', " ")));
    without_map(if is_told { material } else { texture }).to_owned()
}

/// What the part of the model *file* is called in the object whose .cfg is named *own_file* and
/// which the game calls *own_name*, "" when it does not.
pub fn title(file: &str, own_file: &str, own_name: &str) -> String {
    let (low, own_low) = (file.to_lowercase(), own_file.to_lowercase());
    let bare = without_digits(&low);
    let bare = bare.strip_suffix('_').filter(|_| bare.len() < low.len()).unwrap_or(&low);
    if !own_name.is_empty() && own_low.starts_with(&format!("{bare}_")) {
        return own_name.to_owned();
    }
    let own_words = words(own_file);
    let own_name = if own_name.is_empty() { own_words.as_str() } else { own_name };
    let Some(rest) = behind(file, own_file).filter(|_| !own_file.is_empty()) else {
        let said = words(file);
        // 3rd_party_shipwreck_cloth in 3rd_party_03_shipwreck
        return behind(&said, &format!("{own_words} ")).map(str::to_owned).unwrap_or(said);
    };
    let rest = rest.trim_matches('_');
    if rest.is_empty() {
        return own_name.to_owned();
    }
    if is_number(&rest.replace('_', "")) {
        // quay_system_04_02 in quay_system
        let parts = rest.split('_').filter(|own| !own.is_empty()).map(|own| {
            let short = own.trim_start_matches('0');
            if short.is_empty() { "0" } else { short }
        });
        return format!("{own_name} {}", parts.collect::<Vec<_>>().join("-"));
    }
    words(rest)
}

/// Without the kit that a prop is from: "park prop tree" is a "tree". A name with nothing behind
/// the kit stays, "gargoyle prop" as "gargoyle".
pub fn out_of_kit(name: &str) -> String {
    let said: Vec<&str> = name.split_whitespace().collect();
    let is_kit = |own: &&str| matches!(own.to_ascii_lowercase().as_str(), "prop" | "props");
    let Some(at) = said.iter().position(is_kit) else { return name.to_owned() };
    let is_size = |own: &str| {
        let own = own.to_ascii_lowercase();
        own == "system" || own.split_once('x').is_some_and(|(a, b)| is_number(a) && is_number(b))
    };
    let rest: Vec<&str> = said[at + 1..].iter().copied().filter(|own| !is_size(own)).collect();
    let rest = rest.join(" ");
    if !fits_anything(&rest) {
        rest
    } else if at > 0 && at == said.len() - 1 {
        said[..at].join(" ")
    } else {
        name.to_owned()
    }
}

/// "on roof of Pub" for the thing *title* on *places*, the nearest first; without those that the
/// words before them say already. Without a *title* the nearest is always there.
pub fn on(title: &str, places: &[&str]) -> String {
    let (mut said, mut kept) = (title.to_owned(), Vec::new());
    for place in places.iter().copied().filter(|own| !own.is_empty()) {
        if !said.contains(place) && (said.is_empty() || !place.contains(&said)) {
            kept.push(place);
            said = format!("{said} {place}");
        }
    }
    if kept.is_empty() { String::new() } else { format!("on {}", kept.join(" of ")) }
}

/// Without what only repeats a folder that the model file *path* is in: of another object, of a
/// kind of people, or of a kind of props that has more than one word.
pub fn without_folder(name: &str, path: &str) -> String {
    let (said, path) = (name.split_whitespace().collect::<Vec<_>>(), path.replace('\\', "/"));
    let mut folders: Vec<&str> = path.split('/').collect();
    folders.pop();
    let folders = folders.into_iter().rev().filter(|own| *own != "rdm");
    let (is_object, is_person) = (path.contains(OBJECTS), path.contains(PEOPLE));
    for (near, folder) in folders.enumerate() {
        let folder = words(folder);
        let folder: Vec<&str> = folder.split_whitespace().collect();
        let count = said.iter().zip(&folder).take_while(|(one, other)| one == other).count();
        let whole = count == folder.len() && (is_person || is_object && near == 0 && count > 1);
        let is_kind = 1 < count && count < folder.len() && !is_object;
        if count < said.len() && (whole || is_kind) {
            return said[count..].join(" ");
        }
    }
    name.to_owned()
}

/// The name of something of Anno 1800 without the land at its end: a "tree moderate" is a tree.
pub fn without_land(name: &str) -> String {
    let mut said: Vec<&str> = name.split_whitespace().collect();
    let is_land = |own: &str| {
        let own = own.to_ascii_lowercase();
        own == "moderate" || without_digits(&own) == "colony"
    };
    while said.len() > 1 && said.last().is_some_and(|own| is_land(own)) {
        said.pop();
    }
    said.join(" ")
}

/// Whether *name* is one of *own_names* with one letter wrong: the Town Hall's material is called
/// "tawn hall" in the game's files.
pub fn nearly(name: &str, own_names: &[String]) -> bool {
    let name: Vec<char> = name.to_lowercase().chars().collect();
    own_names.iter().any(|own| {
        let (low, own): (Vec<char>, Vec<char>) =
            (own.to_lowercase().chars().collect(), own.chars().collect());
        let differs = |own: &[char]| -> Vec<(char, char)> {
            own.iter().copied().zip(name.iter().copied()).filter(|(a, b)| a != b).collect()
        };
        own.len() > 4
            && own.len() == name.len()
            && differs(&low).len() == 1
            && !differs(&own).iter().any(|(a, b)| a.is_ascii_digit() && b.is_ascii_digit())
    })
}

/// Without the words of the *region* whose object it is in.
pub fn without_region(name: &str, region: &[String]) -> String {
    let said: Vec<&str> = name.split_whitespace().collect();
    let is_region = |own: &str| region.contains(&own.to_lowercase());
    let most = said.len().saturating_sub(1);
    let count = said.iter().take(most).take_while(|own| is_region(own)).count();
    said[count..].join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(own: &[&str]) -> Vec<String> {
        own.iter().map(|own| (*own).to_owned()).collect()
    }

    #[test]
    fn a_surface_has_plain_words() {
        assert_eq!(surface("02 - Roof_diff_01", ""), "roof");
        assert_eq!(surface("Material #5", "wall_brick_diff"), "wall brick");
        assert_eq!(surface("T_wall_37f", ""), "wall");
        assert_eq!(as_in_the_file("lambert1", "wall_norm"), "wall");
    }

    #[test]
    fn a_part_does_not_say_what_the_object_is() {
        let own = names(&["institution roman fire", "governors villa"]);
        assert_eq!(without_object("institution roman fire walls", &own), "walls");
        assert_eq!(without_object("governor villa left wing", &own), "left wing");
        assert_eq!(title("quay_system_04_02", "quay_system", "Quay"), "Quay 4-2");
        assert!(nearly("tawn hall", &names(&["town hall"])));
    }

    #[test]
    fn a_name_is_without_its_kit_folder_and_land() {
        assert_eq!(out_of_kit("park prop tree"), "tree");
        assert_eq!(out_of_kit("gargoyle prop"), "gargoyle");
        assert_eq!(without_land("tree moderate"), "tree");
        assert_eq!(headline("residence tier04"), "Residence tier 4");
        assert_eq!(on("lamp", &["roof", "Pub"]), "on roof of Pub");
        let all = names(&["epona walls", "epona roof", "epona socket"]);
        assert_eq!(shared_start(&all), "epona");
    }
}
