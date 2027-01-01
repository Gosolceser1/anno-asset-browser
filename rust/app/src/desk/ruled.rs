//! `--ask settings-changes`: what is different between an older assets.xml and that of the installed game.
use std::path::Path;

use anno_export::patched::{date, ruled};
use anno_files::archive::{self, Live};
use anno_files::catalogue::sources;
use anno_files::game::Game;
use anno_files::inspect::settings::settings;
use anno_files::{inspect, mods};

use super::is;
use super::job::End;
use crate::saved;
use crate::shelf::Shelf;

pub(super) const NAME: &str = "settings-changes";

/// A text of the settings and what it is called: the archive with its date, or the name of the folder or file. Never
/// where it lies on this PC, because that would stand on a page for others.
type Settings = (String, Vec<u8>);

fn of_archive(game: &Game, name: &str) -> Option<Result<Settings, String>> {
    let wanted = sources(game.which).assets;
    let archive = game.archives().iter().find(|own| own.name.eq_ignore_ascii_case(name))?;
    let same = |own: &str| own.replace('\\', "/").eq_ignore_ascii_case(wanted);
    let entry = archive.entries.iter().rfind(|own| !own.is_deleted() && same(&own.name));
    Some(match entry {
        Some(entry) => archive::bytes(&Live { archive, entry })
            .map(|own| (format!("{} ({})", archive.name, day(entry.time)), own)),
        None => Err(format!("{name} has no {wanted}")),
    })
}

fn day(time: u64) -> String {
    date(time).chars().take(10).collect()
}

/// *own*: an archive of the game, an assets.xml, or a folder that has one, alone or where the game has it.
fn older(game: &Game, own: &str) -> Result<Settings, String> {
    if let Some(found) = of_archive(game, own) {
        return found;
    }
    let path = Path::new(own);
    let all = [path.to_path_buf(), path.join("assets.xml"), path.join(sources(game.which).assets)];
    let file = all.iter().find(|own| own.is_file());
    let file =
        file.ok_or_else(|| format!("{own}: no archive of the game and no assets.xml in it"))?;
    let named = if path.is_file() { path.parent().unwrap_or(path) } else { path };
    let name = named.file_name().map_or("an older file".into(), |own| own.to_string_lossy());
    let text = std::fs::read(file).map_err(|why| format!("{}: {why}", file.display()))?;
    let from = "by the name of its folder, not read from a program";
    Ok((format!("\"{name}\" ({from})"), text))
}

fn newest(game: &Game) -> Result<Settings, String> {
    let name = sources(game.which).assets;
    let (_, all) = inspect::layers(game, name).ok_or(format!("{name}: NOT FOUND"))?;
    let last = all.last().ok_or(format!("{name}: NOT FOUND"))?;
    of_archive(game, &last.archive).ok_or(format!("{}: NOT FOUND", last.archive))?
}

/// *older*: one version, or two as `data10.rda..data11.rda`; *word*: only what has it. *page* and *folder*: where the
/// page and the mod that takes it back are written.
pub(super) fn changes(
    shelf: &Shelf,
    (from, word): (&str, &str),
    [page, folder]: [Option<&Path>; 2],
) -> Result<End, String> {
    let game = &shelf.game;
    let (old, new) = match from.split_once("..").filter(|own| of_archive(game, own.0).is_some()) {
        Some((old, new)) => (older(game, old)?, older(game, new)?),
        None => (older(game, from)?, newest(game)?),
    };
    let between = [old.0, new.0];
    let own = ruled::only(settings(&old.1, &new.1)?, word);
    let mut lines = vec![format!("{}: what changed in its settings", is(shelf.which()))];
    lines.extend(ruled::lines(&own, &between));
    if let Some(to) = page {
        let about = if word.is_empty() { String::new() } else { format!(": \"{word}\"") };
        let title = format!("{}: what changed in its settings{about}", is(shelf.which()));
        let text = ruled::page(&own, &between, &title, &saved::stamp());
        std::fs::write(to, text).map_err(|why| format!("{}: {why}", to.display()))?;
        lines.extend([String::new(), format!("  page    {}", to.display())]);
    }
    if let Some(to) = folder {
        if mods::place(&game.folder) == to || to.starts_with(mods::place(&game.folder)) {
            return Err("Nothing is written into the folder of the mods: name another one".into());
        }
        let which = (shelf.which(), sources(game.which).assets);
        ruled::writes_mod(&own, which, &between, to)?;
        lines.extend([String::new(), format!("  mod     {}", to.display())]);
    }
    let has_problems = !own.problems.is_empty();
    Ok(End { lines, has_problems, opens: page.map(Path::to_path_buf), ..End::default() })
}
