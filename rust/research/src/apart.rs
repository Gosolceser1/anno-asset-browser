//! Did a change for one game change the other one too?
//!
//! The same objects of a game are opened before and after a change, always with the same chance, and a number is kept
//! for each field of what comes out. Any other number means that the code, or the game, changed. A field that only one
//! of the two versions has is named and not compared. Not covered: what the graphics card draws, sounds, everything of
//! the window, and objects outside the sample. What another chat saved in between counts as a change too.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

use anno_files::game::{Game, Which};
use anno_files::parts::{Wish, parts};
use anno_files::rdm;
use anno_files::sequence::Play;

use crate::written;

/// So many objects of each game, evenly over all of them.
const OBJECTS: usize = 400;

/// The first line of a file that says each field by itself; a new one when it is counted anew.
const BY_FIELD: &str = "each field with its own number, without the space behind the last";

/// The fields of an object with their numbers.
type Fields = BTreeMap<String, String>;
type Seen = BTreeMap<String, Fields>;

fn name_of(which: Which) -> &'static str {
    match which {
        Which::Anno117 => "117",
        Which::Anno1800 => "1800",
    }
}

fn look(cfg: &str, game: &Game) -> Fields {
    let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: &|| 1 };
    let own = parts(cfg, &wish, game);
    let mut meshes: Vec<&str> = own.all.iter().map(|own| &own.mesh[..]).collect();
    meshes.sort_unstable();
    meshes.dedup();
    let read = |name: &&str| game.bytes(name).ok().map(|own| rdm::read(&own, false).ok());
    let meshes: Vec<_> = meshes.iter().map(read).collect();
    let all = [written::fields("object", &own), written::fields("meshes", &meshes)];
    all.into_iter().flatten().map(|(name, own)| (name, format!("{own:08x}"))).collect()
}

fn sample(game: &Game) -> Vec<&str> {
    let is_wanted = |own: &&str| own.starts_with("data/") && own.ends_with(".cfg");
    let mut all: Vec<&str> = game.names().filter(is_wanted).collect();
    all.sort_unstable();
    (0..OBJECTS.min(all.len())).map(|at| all[at * all.len() / OBJECTS.min(all.len())]).collect()
}

fn seen<'a>(game: &Game, names: impl IntoIterator<Item = &'a str>) -> Seen {
    names.into_iter().map(|own| (own.to_owned(), look(own, game))).collect()
}

/// What tells one version of the installed game from another.
fn version(game: &Game) -> String {
    let mut own: Vec<_> = game
        .archive_names()
        .map(|own| {
            let path = game.folder.join("maindata").join(own);
            (own, std::fs::metadata(path).map(|own| own.len()).ok())
        })
        .collect();
    own.sort();
    format!("{:08x}", rdm::fnv1a(format!("{own:?}").as_bytes()))
}

/// Writes the numbers of the *games* into the file *to*.
pub fn save(to: &Path, games: &[&Path]) -> Result<String, String> {
    let (mut text, mut told) = (format!("{BY_FIELD}\n"), String::new());
    for folder in games {
        let game = Game::open(folder)?;
        let (which, all) = (name_of(game.which), seen(&game, sample(&game)));
        let _ = writeln!(text, "{which}\t\t{}", version(&game));
        for (name, own) in &all {
            let own: Vec<String> = own.iter().map(|(name, own)| format!("{name}={own}")).collect();
            let _ = writeln!(text, "{which}\t{name}\t{}", own.join(" "));
        }
        let _ = writeln!(told, "Anno {which}: {} objects saved", all.len());
    }
    std::fs::write(to, text).map_err(|why| format!("{}: {why}", to.display()))?;
    Ok(told)
}

/// The fields of a line of the saved file.
fn read(line: &str) -> Fields {
    let own = line.split(' ').filter_map(|own| own.split_once('='));
    own.map(|(name, own)| (name.to_owned(), own.to_owned())).collect()
}

/// The fields that both have, with another number.
fn differs<'a>(before: &'a Fields, now: &Fields) -> Vec<&'a str> {
    let is_other = |(name, own): &(&String, &String)| now.get(*name).is_some_and(|now| now != *own);
    before.iter().filter(is_other).map(|(name, _)| &name[..]).collect()
}

/// The fields of *one* that *other* does not have.
fn lacks(one: &Fields, other: &Fields) -> impl Iterator<Item = String> {
    one.keys().filter(|name| !other.contains_key(*name)).cloned()
}

fn listed<'a>(all: impl IntoIterator<Item = &'a String>) -> String {
    all.into_iter().map(|own| &own[..]).collect::<Vec<_>>().join(", ")
}

/// Looks again. An error when a game changed that was not *meant*: "117", "1800", "both" or "none".
pub fn compare(from: &Path, meant: &Path, games: &[&Path]) -> Result<String, String> {
    let meant = meant.to_str().unwrap_or("");
    if !["117", "1800", "both", "none"].contains(&meant) {
        return Err(format!("{meant}: wanted 117, 1800, both or none"));
    }
    let text = std::fs::read_to_string(from).map_err(|why| format!("{}: {why}", from.display()))?;
    let Some(text) = text.strip_prefix(BY_FIELD) else {
        return Err(format!(
            "{}: written by an older version of this check; save again",
            from.display()
        ));
    };
    let (mut told, mut leaks) = (String::new(), Vec::new());
    for folder in games {
        let game = Game::open(folder)?;
        let which = name_of(game.which);
        let lines = text.lines().filter_map(|own| own.strip_prefix(which)?.strip_prefix('\t'));
        let mut before: BTreeMap<&str, &str> =
            lines.filter_map(|own| own.split_once('\t')).collect();
        let kept = before
            .remove("")
            .ok_or(format!("Anno {which}: nothing saved in {}", from.display()))?;
        if kept != version(&game) {
            return Err(format!("Anno {which}: the installed game changed since; save again"));
        }
        let now = seen(&game, before.keys().copied());
        let (mut changed, mut lines) = (0, String::new());
        let (mut new, mut gone) = (BTreeSet::new(), BTreeSet::new());
        for (name, own) in &before {
            let (own, now) = (read(own), &now[*name]);
            new.extend(lacks(now, &own));
            gone.extend(lacks(&own, now));
            let fields = differs(&own, now);
            if fields.is_empty() {
                continue;
            }
            changed += 1;
            let chance = if look(name, &game) == *now { "" } else { " (differs every time)" };
            let _ = writeln!(lines, "  {name}: {}{chance}", fields.join(", "));
        }
        let _ = writeln!(told, "Anno {which}: {changed} of {} objects changed", before.len());
        for (what, own) in [("new", new), ("gone", gone)] {
            if !own.is_empty() {
                let _ = writeln!(told, "  fields that are {what}, not compared: {}", listed(&own));
            }
        }
        told += &lines;
        if changed > 0 && meant != "both" && meant != which {
            leaks.push(which);
        }
    }
    if leaks.is_empty() {
        return Ok(told + "OK: no other game changed\n");
    }
    Err(format!("{told}LEAK: Anno {} changed too", leaks.join(", ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_field_is_no_change() {
        let (one, other) = (read("a=1 b=2 c=3"), read("a=1 b=4 d=5"));
        assert_eq!(differs(&one, &other), ["b"]);
        assert_eq!(lacks(&other, &one).collect::<Vec<_>>(), ["d"]);
        assert_eq!(lacks(&one, &other).collect::<Vec<_>>(), ["c"]);
    }
}
