//! Modders' files in the viewer: `--mods <all, a name or a folder>...` lays mods over the game, and
//! `--model <game> <file on the disk>` opens a .cfg from anywhere with the game behind it.
use std::path::{Path, PathBuf};

use anno_files::game::Game;
use anno_files::mods::{self, Mod};

use crate::window::say;

/// The word that lays mods over the game, and what stands for all that are installed.
const MODS: &str = "--mods";
const ALL: &str = "all";

/// The folders that *word* means: a folder on the disk, or a mod that is installed in *game*.
fn meant(game: &Path, word: &str) -> Result<PathBuf, String> {
    let own = PathBuf::from(word);
    if own.is_absolute() {
        return Ok(own);
    }
    let all = mods::installed(game)?;
    let is_it = |own: &&Mod| {
        let folder = own.folder.file_name().map(|own| own.to_string_lossy());
        let known = [own.id.as_deref(), own.name.as_deref(), folder.as_deref()];
        known.into_iter().flatten().any(|own| own.eq_ignore_ascii_case(word))
    };
    let found = all.iter().find(is_it).map(|own| own.folder.clone());
    found.ok_or_else(|| format!("{MODS} {word}: the game has no such mod installed"))
}

/// Ask for the mods that this program was started with, before the *game* is opened. What *name* is
/// called there: a .cfg on the disk comes with its mod, or alone with what lies beside it.
pub fn laid(game: &Path, name: String) -> Result<String, String> {
    let words = crate::told(MODS).take_while(|own| !own.starts_with("--"));
    let mut wanted = Vec::new();
    for word in words {
        if word == ALL {
            wanted.push(mods::place(game));
        } else {
            wanted.push(meant(game, &word)?);
        }
    }
    let file = Path::new(&name);
    let is_loose = file.is_absolute() && !name.ends_with(anno_files::scene::SUFFIX);
    let called = if is_loose {
        let (with, called) = mods::opened(file)?;
        wanted.push(with);
        called
    } else {
        name
    };
    if !wanted.is_empty() {
        mods::wants(game, wanted);
    }
    Ok(called)
}

/// Say what lies over the *game*, and where the files are that it names.
pub fn tells(game: &Game) {
    if game.mods().is_empty() {
        return;
    }
    for own in game.mods() {
        let laid = own.laid.as_ref().map_or_else(String::new, |own| format!(", laid at {own}"));
        say(&format!("mod: {}: {} files{laid}", own.title(), own.files.len()));
        own.problems.iter().for_each(|own| say(&format!("PROBLEM: {own}")));
    }
    changed(game).iter().for_each(|own| say(own));
    let found = mods::reached(game);
    let (own, games, nowhere) = (found.own, found.games, found.nowhere.len());
    say(&format!(
        "named by the mods: {own} files of theirs, {games} of the game, {nowhere} nowhere"
    ));
    found.nowhere.iter().for_each(|own| say(&format!("NOT FOUND: {own}")));
}

/// What the lists of changes of the mods do to each file of the *game*, and what they could not.
/// Files that nobody has read yet are read for it.
pub fn changed(game: &Game) -> Vec<String> {
    let mut lines: Vec<String> =
        game.undone().iter().map(|own| format!("NOT DONE: {own}")).collect();
    for own in game.changed() {
        let told = match own.told() {
            Ok(told) => told,
            Err(why) => {
                lines.push(format!("PROBLEM: {}: {why}", own.name()));
                continue;
            }
        };
        let sum = |of: fn(&anno_files::patch::ops::Told) -> usize| -> usize {
            told.iter().map(|own| of(&own.1)).sum()
        };
        lines.push(format!(
            "changed: {}: {} changes by {} mods, {} wait for what is not there",
            own.name(),
            sum(|own| own.made),
            told.len(),
            sum(|own| own.unmet)
        ));
        for (title, told) in told {
            lines.extend(told.problems.iter().map(|own| format!("PROBLEM: {title}: {own}")));
        }
    }
    lines
}

/// The mods that are installed in the *game*, a line for each, and what two of them bring.
pub fn lines(game: &Game) -> Result<Vec<String>, String> {
    let all = mods::installed(&game.folder)?;
    let mut lines = Vec::new();
    for own in &all {
        let over = own.files.iter().filter(|own| game.has(&own.name)).count();
        let id = own.id.as_deref().unwrap_or("no id");
        let version = own.version.as_deref().unwrap_or("no version");
        lines.push(format!("{}  ({id}, {version})", own.title()));
        lines.push(format!(
            "    {} files over the game's, {} new, {} lists of changes",
            over,
            own.files.len() - over,
            own.changes.len()
        ));
        lines.extend(own.problems.iter().map(|own| format!("    PROBLEM: {own}")));
    }
    let twice = mods::twice(&all);
    lines.extend(twice.iter().map(|own| format!("{}: in {}", own.0, own.1.join(" and "))));
    if lines.is_empty() {
        lines.push("No mods".into());
    }
    Ok(lines)
}
