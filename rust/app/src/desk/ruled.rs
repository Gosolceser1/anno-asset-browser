//! `--ask settings-changes`: what is different between an older assets.xml and that of the installed game.
use std::path::Path;

use anno_export::patched::{date, ruled};
use anno_files::archive::{self, Live};
use anno_files::catalogue::sources;
use anno_files::game::Game;
use anno_files::inspect;
use anno_files::inspect::settings::settings;
use anno_files::inspect::settings_lists::{self, List};
use anno_files::inspect::spared::{mods_folders, spares};

use super::is;
use super::job::End;
use super::patched::shared_label;
use crate::graphics::documents;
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

/// The bare data is wanted and not the page.
pub(super) fn is_data(page: &Path) -> bool {
    page.extension().is_some_and(|own| own.eq_ignore_ascii_case("json"))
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

/// The archive that has the newest settings.
fn newest_archive(game: &Game) -> Result<String, String> {
    let name = sources(game.which).assets;
    let (_, all) = inspect::layers(game, name).ok_or(format!("{name}: NOT FOUND"))?;
    all.last().map(|own| own.archive.clone()).ok_or(format!("{name}: NOT FOUND"))
}

/// Another file of the version *own*, as `older` takes it: in the archives up to that one, or beside the assets.xml.
fn beside(game: &Game, own: &str, name: &str) -> Result<Vec<u8>, String> {
    let all = game.archives();
    if let Some(at) = all.iter().position(|one| one.name.eq_ignore_ascii_case(own)) {
        let same = |own: &str| own.replace('\\', "/").eq_ignore_ascii_case(name);
        let found = all[..=at].iter().rev().find_map(|archive| {
            let entry = archive.entries.iter().rfind(|own| same(&own.name))?;
            (!entry.is_deleted()).then_some(Live { archive, entry })
        });
        return archive::bytes(&found.ok_or(format!("NOT FOUND in the archives up to {own}"))?);
    }
    let path = Path::new(own);
    let folder = if path.is_file() { path.parent().unwrap_or(path) } else { path };
    let short = name.rsplit('/').next().unwrap_or(name);
    let file = [folder.join(short), folder.join(name)].into_iter().find(|own| own.is_file());
    let file = file.ok_or("NOT FOUND beside the older assets.xml")?;
    std::fs::read(&file).map_err(|why| format!("{short}: {why}"))
}

/// The other settings files of the two versions. One that is missing says so and is not compared.
fn lists(game: &Game, [old, new]: [&str; 2]) -> Vec<List> {
    settings_lists::all(game.which, |name| {
        beside(game, old, name).and_then(|own| Ok((own, beside(game, new, name)?)))
    })
}

/// Either source can be local, including the right side of archive..folder.
/// Keep archive dates but never put a local folder name in a report.
fn shared_sources(
    sources: [&str; 2],
    mut labels: [String; 2],
    is_archive: impl Fn(&str) -> bool,
) -> [String; 2] {
    for (source, label) in sources.into_iter().zip(&mut labels) {
        if !is_archive(source) {
            *label = "local settings file".into();
        }
    }
    labels
}

/// *older*: one version, or two as `data10.rda..data11.rda`; *word*: only what has it. *page* and *folder*: where the
/// page and the mod that takes it back are written.
pub(super) fn changes(
    shelf: &Shelf,
    (from, word): (&str, &str),
    [page, folder]: [Option<&Path>; 2],
) -> Result<End, String> {
    let game = &shelf.game;
    // Before anything is read: where nothing may be written, nothing begins.
    if page.is_some() || folder.is_some() {
        let documents = documents().ok_or("NOT FOUND: the folder of the documents")?;
        let folders = mods_folders((game.which, &game.folder), &documents)?;
        [page, folder].into_iter().flatten().try_for_each(|to| spares(to, &folders))?;
    }
    let last = newest_archive(game)?;
    let pair = from.split_once("..").filter(|own| of_archive(game, own.0).is_some());
    let pair = pair.unwrap_or((from, &last));
    let (old, new) = (older(game, pair.0)?, older(game, pair.1)?);
    let between = [old.0, new.0];
    let mut own = settings(&old.1, &new.1)?;
    own.lists = lists(game, pair.into());
    let own = ruled::only(own, word);
    let mut lines = vec![format!("{}: what changed in its settings", is(shelf.which()))];
    lines.extend(ruled::lines(&own, &between));
    if let Some(to) = page {
        let word = shared_label(word);
        let between = shared_sources(pair.into(), between.clone(), |source| {
            game.archives().iter().any(|a| a.name.eq_ignore_ascii_case(source))
        });
        let about = if word.is_empty() { String::new() } else { format!(": \"{word}\"") };
        let title = format!("{}: what changed in its settings{about}", is(shelf.which()));
        let text = match is_data(to) {
            true => ruled::file(&own, &between),
            false => ruled::page(&own, &between, &title, &saved::stamp()),
        };
        std::fs::write(to, text).map_err(|why| format!("{}: {why}", to.display()))?;
        lines.extend([String::new(), format!("  page    {}", to.display())]);
    }
    if let Some(to) = folder {
        let which = (shelf.which(), sources(game.which).assets);
        ruled::writes_mod(&own, which, &between, to)?;
        lines.extend([String::new(), format!("  mod     {}", to.display())]);
    }
    let has_problems = !own.problems.is_empty();
    Ok(End { lines, has_problems, opens: page.map(Path::to_path_buf), ..End::default() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_files::game::Which;

    #[test]
    fn either_settings_source_can_be_local_in_html_and_json() {
        let own = anno_files::inspect::settings::Settings::default();
        for game in [Which::Anno1800, Which::Anno117] {
            let archive = "config.rda";
            let local = r"X:\Users\ProbeIdentity";
            for pair in [[archive, local], [local, archive], [archive, archive]] {
                let labels = pair.map(|s| {
                    if s == local { "ProbeIdentity" } else { "config.rda (today)" }.to_string()
                });
                let shared = shared_sources(pair, labels, |s| s.eq_ignore_ascii_case(archive));
                for (source, label) in pair.into_iter().zip(&shared) {
                    assert_eq!(
                        label,
                        if source == local { "local settings file" } else { "config.rda (today)" }
                    );
                }
                for report in
                    [ruled::page(&own, &shared, is(game), "today"), ruled::file(&own, &shared)]
                {
                    assert!(!report.contains("ProbeIdentity"));
                    assert!(report.contains("config.rda (today)"));
                    assert_eq!(report.contains("local settings file"), pair.contains(&local));
                }
            }
        }
    }
}
