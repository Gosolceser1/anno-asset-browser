//! Modders' files in the viewer: `--mods <all, a name or a folder>...` lays mods over the game, and
//! `--model <game> <file on the disk>` opens a .cfg from anywhere with the game behind it.
use std::path::{Path, PathBuf};

use anno_files::catalogue::Catalogue;
use anno_files::game::{Game, Which};
use anno_files::mod_check::{self, Checked};
use anno_files::mods;
use anno_files::mods_on::{self, Installed};
use anno_files::style_looks;
use anno_files::style_report::{self, With};
use anno_files::touched::{self, Touched};
use anno_files::work_area::{Area, Areas, Trees};
use anno_render::unpacked::Pixels;

use crate::window::say;

/// The word that lays mods over the game, and what stands for all that are installed.
const MODS: &str = "--mods";
const ALL: &str = "all";

/// The folders that *word* means: a folder on the disk, or a mod that is installed in *game*.
fn meant(game: &Path, word: &str) -> Result<Vec<mods::Request>, String> {
    let own = PathBuf::from(word);
    if own.is_absolute() {
        return Ok(vec![mods::Request::Preview(own)]);
    }
    let (all, problems) = mods_on::every(game)?;
    for why in problems {
        say(&why);
    }
    installed(word, all)
}

fn installed(word: &str, all: Vec<Installed>) -> Result<Vec<mods::Request>, String> {
    if word == ALL {
        return Ok(mods_on::enabled(all).into_iter().map(mods::Request::Installed).collect());
    }
    let is_it = |Installed { own, .. }: &&Installed| {
        let folder = own.folder.file_name().map(|own| own.to_string_lossy());
        let known = [own.id.as_deref(), own.name.as_deref(), folder.as_deref()];
        known.into_iter().flatten().any(|own| own.eq_ignore_ascii_case(word))
    };
    let found = all.iter().find(is_it).map(|own| mods::Request::Installed(own.own.folder.clone()));
    found
        .map(|one| vec![one])
        .ok_or_else(|| format!("{MODS} {word}: the game has no such mod installed"))
}

/// Ask for the mods that this program was started with, before the *game* is opened. What *name* is
/// called there: a .cfg on the disk comes with its mod, or alone with what lies beside it.
#[cfg(test)]
pub fn laid(game: &Path, name: String) -> Result<String, String> {
    laid_with_steps(game, name, &mut Default::default())
}

fn laid_with_steps(
    game: &Path,
    name: String,
    steps: &mut crate::opening_times::ModSteps,
) -> Result<String, String> {
    asks_whose();
    let mut words = crate::told(MODS).take_while(|own| !own.starts_with("--")).peekable();
    let requested = words.peek().is_some();
    let file = Path::new(&name);
    let is_loose = file.is_absolute() && !name.ends_with(anno_files::scene::SUFFIX);
    if requested || is_loose {
        *steps = crate::opening_times::ModSteps::start("cli");
    }
    let mut wanted = Vec::new();
    for word in words {
        wanted.extend(meant(game, &word).inspect_err(|_| steps.failed("early"))?);
    }
    steps.mark("early", || format!("requests={} external={is_loose}", wanted.len()));
    let called = if is_loose {
        let is_mod = anno_files::disk::is_dir(file);
        let (with, called) = match is_mod.then(|| opens(game, file)).flatten() {
            Some(own) => (file.to_path_buf(), own),
            None => mods::opened(file)
                .map_err(|why| {
                    let brings = is_mod.then(|| mods::read(&[file.into()]).ok()).flatten();
                    let has = brings.iter().flatten().any(|own| !own.changes.is_empty());
                    if has { only_settings(game, file) } else { why }
                })
                .inspect_err(|_| steps.failed("lookup"))?,
        };
        wanted.push(mods::Request::Preview(with));
        called
    } else {
        name
    };
    steps.mark("lookup", || format!("requests={}", wanted.len()));
    if requested || !wanted.is_empty() {
        mods::select(game, wanted);
    }
    Ok(called)
}

/// How many entries are named in one line.
const NAMED: usize = 4;

/// What is said of the mod in the folder or .zip *with*, over the *game*, that has nothing to look at: what it changes.
fn only_settings(game: &Path, with: &Path) -> String {
    let game = Game::open_with(game, &[with.to_path_buf()]);
    let all = game.ok().and_then(|own| touched::touched(&own).ok()).unwrap_or_default();
    settings(&all)
}

/// The entries that a mod changes which has nothing to look at, in one line for the bar.
pub fn settings(all: &[Touched]) -> String {
    let name = |own: &Touched| match own.name.is_empty() {
        true => own.guid.to_string(),
        false => own.name.clone(),
    };
    let mut names: Vec<_> = all.iter().take(NAMED).map(name).collect();
    if all.len() > NAMED {
        names.push(format!("{} more", all.len() - NAMED));
    }
    let nothing = "this mod works in the game, but it has nothing to look at here";
    match names.is_empty() {
        true => format!("{nothing}: it only changes settings"),
        false => format!("{nothing}: it changes settings of {}", names.join(", ")),
    }
}

/// `1 mod`, `2 mods`.
fn counted(many: usize, what: &str) -> String {
    format!("{many} {what}{}", if many == 1 { "" } else { "s" })
}

/// What opens of a mod: the first object of the game's settings that it brings or changes and whose file is its own; else
/// its first file that no other of its files names; else, as it has none, the first object that it changes. None: there
/// is nothing in it to see.
///
/// A great building comes in phases, each an asset of its own (template `Monument`): its building sites are the last choice.
fn first(
    all: &[Touched],
    whole: impl FnOnce() -> Option<String>,
    is_its_own: impl Fn(&str) -> bool,
) -> Option<(String, bool)> {
    let is_site = |own: &&Touched| own.template == "Monument";
    let of_kind = |new: bool, site: bool| {
        all.iter().filter(move |own| own.is_new == new && is_site(own) == site)
    };
    let in_order = || {
        let whole = of_kind(true, false).chain(of_kind(false, false));
        whole.chain(of_kind(true, true)).chain(of_kind(false, true)).flat_map(|own| &own.files)
    };
    let preferred = in_order().find(|own| is_its_own(own));
    let trees = all.iter().filter(|own| !own.files.is_empty()).all(|own| own.template == TREES);
    // Finding all the top-level objects reads every CFG and PRP in the package. Only a
    // tree-only change needs that information when we already have a preferred model.
    if let Some(file) = preferred
        && !trees
    {
        return Some((file.clone(), false));
    }
    let other = whole();
    let own = preferred.or(other.as_ref()).or_else(|| in_order().next())?;
    Some((own.clone(), trees && other.is_none()))
}

/// The same for the mod in the folder or .zip *with*, over the *game*. It is read for this, which takes seconds.
pub fn opens(game: &Path, with: &Path) -> Option<String> {
    opens_how(game, with).map(|own| own.0)
}

/// The same, and whether that is a building of the game that has to be seen with its work area: the mod has nothing of
/// its own to show but the trees that are planted there.
pub fn opens_how(game: &Path, with: &Path) -> Option<(String, bool)> {
    let game = Game::open_with(game, &[with.to_path_buf()]).ok()?;
    let all = touched::touched(&game).unwrap_or_default();
    selected(&game, &all, || mods::wholes(game.mods()).into_iter().next())
}

pub(crate) fn selected(
    game: &Game,
    all: &[Touched],
    whole: impl FnOnce() -> Option<String>,
) -> Option<(String, bool)> {
    let (own, is_trees) = first(all, whole, |own| game.is_modded(own))?;
    // It only changes what somebody plants around a building: that one shows them all.
    let areas = is_trees.then(|| Areas::read(game).ok()).flatten();
    let plants = areas.and_then(|areas| planted_by(&areas.all, all));
    let wants_area = plants.is_some();
    Some((plants.unwrap_or(own), wants_area))
}

/// The template of the trees that a region has for its work areas (`Region/Trees`).
const TREES: &str = "Tree";

/// The first building around which one of the trees *changed* is planted.
fn planted_by(areas: &[Area], changed: &[Touched]) -> Option<String> {
    let is_changed = |own: &Trees| changed.iter().any(|one| Some(one.guid) == own.guid);
    let own = areas.iter().find(|own| !own.files.is_empty() && own.trees.iter().any(is_changed))?;
    own.files.first().cloned()
}

/// The objects of the game that its mods change, a line for each: by the name that the player knows,
/// else as the settings call it. *names*: those of the game, when they were read.
pub fn objects(all: &[Touched], names: Option<&Catalogue>) -> Vec<String> {
    let one = |own: &Touched| {
        let mut things = names.into_iter().flat_map(|own| &own.things);
        let known = things.find(|thing| thing.guids.contains(&own.guid));
        let name = known.map_or(&own.name, |own| &own.name);
        let name = if name.is_empty() { "without a name" } else { name };
        let does = if own.is_new { "new" } else { "changed" };
        let shows = match &own.files[..] {
            [] => "nothing to see: only settings".into(),
            [file] => file.clone(),
            [file, more @ ..] => format!("{file} and {} more", more.len()),
        };
        format!("{does}: {name} ({}, {}): {shows}", own.template, own.guid)
    };
    all.iter().map(one).collect()
}

/// Say what lies over the *game*, and where the files are that it names.
pub fn tells(game: &Game, steps: &mut crate::opening_times::ModSteps) {
    if game.mods().is_empty() {
        return;
    }
    for own in game.mods() {
        let laid = own.laid.as_ref().map_or_else(String::new, |own| format!(", laid at {own}"));
        let files = counted(own.files.len(), "file");
        say(&format!("mod: {}: {files}{laid}", own.title()));
        own.problems.iter().for_each(|own| say(&format!("PROBLEM: {own}")));
    }
    changed(game).iter().for_each(|own| say(own));
    let touched = touched::touched(game);
    let count = touched.as_ref().map_or(0, Vec::len);
    let ok = touched.is_ok();
    match touched {
        Ok(all) => objects(&all, None).iter().for_each(|own| say(own)),
        Err(why) => say(&format!("PROBLEM: {why}")),
    }
    steps.mark("report", || format!("ok={ok} mods={} touched={count}", game.mods().len()));
    let found = mods::reached(game);
    let (own, games, nowhere) = (found.own, found.games, found.nowhere.len());
    say(&format!(
        "named by the mods: {own} files of theirs, {games} of the game, {nowhere} nowhere"
    ));
    found.nowhere.iter().for_each(|own| say(&format!("NOT FOUND: {own}")));
    steps.mark("references", || format!("own={own} game_files={games} absent={nowhere}"));
}

/// What the lists of changes of the mods do to each file of the *game*, and what they could not.
/// Files that nobody has read yet are read for it.
pub fn changed(game: &Game) -> Vec<String> {
    let mut lines: Vec<String> =
        game.undone().iter().map(|own| format!("NOT DONE: {own}")).collect();
    lines.extend(lacking(game));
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
            "changed: {}: {} by {}, {} wait for what is not there",
            own.name(),
            counted(sum(|own| own.made), "change"),
            counted(told.len(), "mod"),
            sum(|own| own.unmet)
        ));
        for (title, told) in told {
            lines.extend(told.problems.iter().map(|own| format!("PROBLEM: {title}: {own}")));
        }
    }
    lines
}

/// The mods that those of the *game* need and that are not open with them, and whether the player has them.
fn lacking(game: &Game) -> Vec<String> {
    let lacks = mods::lacking(game.mods());
    let has = if lacks.is_empty() { Ok(Vec::new()) } else { mods::installed(&game.folder) };
    let has = has.unwrap_or_default();
    let one = |(title, id): (String, String)| {
        let is_there = has.iter().any(|own| own.known_as().eq_ignore_ascii_case(&id));
        let place = if is_there { "it is installed: open both" } else { "it is not installed" };
        format!("MISSING: {title} needs the mod {id}; {place}")
    };
    lacks.into_iter().map(one).collect()
}

/// Say where the player's lists are, which tell the mods that are on and their options.
fn asks_whose() {
    mods_on::documents_are(crate::graphics::documents());
}

/// The desk opens the game independently, so select its mods before starting either thread.
/// The picture thread uses that same choice for every --steps repeat and reports any error.
pub fn asks_early(
    steps: &mut crate::opening_times::ModSteps,
) -> Result<Option<(PathBuf, String)>, String> {
    asks_whose();
    let mut words = crate::told("--model");
    let (Some(game), Some(name)) = (words.next(), words.next()) else { return Ok(None) };
    let folder = PathBuf::from(game);
    let name = laid_with_steps(&folder, name, steps)?;
    Ok(Some((folder, name)))
}

/// What a modder wants to know before a mod is published: the folder or .zip *with*, over the *game*
/// as it is.
pub fn check(game: &Game, with: &Path) -> Result<Vec<String>, String> {
    let with = std::path::absolute(with).map_err(|why| format!("{}: {why}", with.display()))?;
    let game = Game::open_with(&game.folder, &[with])?;
    let mut lines = checked(&mod_check::checked(&game));
    // What its lists of changes do and could not do, also the paths that were refused.
    let lists = changed(&game);
    if !lists.is_empty() {
        lines.push(String::new());
        lines.push("What its lists change in the game".into());
        lines.extend(lists.into_iter().map(|own| format!("    {own}")));
    }
    Ok(lines)
}

/// How what a modder made compares with the game's own buildings: the folder, .cfg or .zip *with*,
/// over the *game* as it is. In the folder *caches* it keeps what it measured
/// of the game: the first report takes a minute, the next ones some seconds.
pub fn style(game: &Game, with: &Path, caches: Option<&Path>) -> Result<Vec<String>, String> {
    let with = std::path::absolute(with).map_err(|why| format!("{}: {why}", with.display()))?;
    let game = Game::open_with(&game.folder, &[with])?;
    let unpack = |file: &[u8]| {
        let own = Pixels::read(file, style_looks::SIDE)?;
        Some((own.across, own.own))
    };
    // The two games differ in all of it. "Clear cache" takes what ends so (`desk::caches::LIST`).
    let own = if game.which == Which::Anno117 { "style-117.list" } else { "style-1800.list" };
    let kept = caches.map(|folder| folder.join(own));
    let with = With { unpack: &unpack, kept: kept.as_deref() };
    style_report::lines(&game, &mod_check::checked(&game), with)
}

/// What `check` found as lines: each kind with its number, then by name.
pub fn checked(own: &Checked) -> Vec<String> {
    let mut lines = Vec::new();
    for (title, has_about) in &own.mods {
        let about = if *has_about { "with" } else { "without" };
        lines.push(format!("{title}: {about} a modinfo.json"));
    }
    lines.extend(own.laid.iter().map(|own| format!("laid at {own}")));
    lines.push(format!(
        "{} files, {} of them over one of the game's, and {} lists of changes",
        own.files, own.over, own.lists
    ));
    let missing = own.missing.len();
    lines.push(format!(
        "they name {} files: {} are with them, {} in the game, {missing} nowhere",
        own.own + own.games + missing,
        own.own,
        own.games
    ));
    let mut tells = |title: &str, all: Vec<String>| {
        lines.push(String::new());
        lines.push(format!(
            "{title}: {}",
            if all.is_empty() { "none".into() } else { all.len().to_string() }
        ));
        lines.extend(all.into_iter().map(|own| format!("    {own}")));
    };
    let by = |all: &[String]| match all {
        [first] => first.clone(),
        [first, more @ ..] => format!("{first} and {} more", more.len()),
        [] => String::new(),
    };
    let named = |is_own: bool| {
        let all = own.missing.iter().filter(|own| own.game_has.is_none() == is_own);
        all.map(|own| {
            let far = match own.game_has.as_deref() {
                None => String::new(),
                Some("") => ", the game has nothing of this path".into(),
                Some(far) => format!(", the game has no more of it than {far}"),
            };
            format!("{} (named by {}{far})", own.name, by(&own.by))
        })
        .collect()
    };
    tells("Files of the mod that are named and not in it", named(true));
    tells("Paths that this game does not have", named(false));
    let unmade = own.unmade.iter().map(|own| format!("{} is there, {} is not", own.0, own.1));
    tells("Pictures without the .dds that the game reads", unmade.collect());
    let models = own.models.iter().map(|own| format!("{}: {}", own.0, own.1));
    tells("Models without a mesh or a material", models.collect());
    tells("Files that nothing names", own.unnamed.clone());
    tells("Whole objects", own.wholes.clone());
    tells("Not taken or not read", own.problems.clone());
    lines
}

/// The mods that are installed in the *game*, a line for each, and what two of them bring.
pub fn lines(game: &Game) -> Result<Vec<String>, String> {
    asks_whose();
    let (all, problems) = mods_on::every(&game.folder)?;
    let mut lines: Vec<String> = problems.iter().map(|own| format!("PROBLEM: {own}")).collect();
    for Installed { own, off } in &all {
        let over = own.files.iter().filter(|own| game.has(&own.name)).count();
        let id = own.id.as_deref().unwrap_or("no id");
        let version = own.version.as_deref().unwrap_or("no version");
        let off = off.as_ref().map_or_else(String::new, |why| format!(", OFF: {why}"));
        lines.push(format!("{}  ({id}, {version}){off}", own.title()));
        lines.push(format!(
            "    {} files over the game's, {} new, {} lists of changes",
            over,
            own.files.len() - over,
            own.changes.len()
        ));
        lines.extend(own.problems.iter().map(|own| format!("    PROBLEM: {own}")));
    }
    let on: Vec<_> = all.into_iter().filter(|own| own.off.is_none()).map(|own| own.own).collect();
    let twice = mods::twice(&on);
    lines.extend(twice.iter().map(|own| format!("{}: in {}", own.0, own.1.join(" and "))));
    if lines.is_empty() {
        lines.push("No mods".into());
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installed_words_and_absolute_paths_keep_their_origin() {
        let root = std::env::temp_dir().join("mod-selection");
        let example = || {
            let own = mods::Mod {
                folder: root.clone(),
                id: Some("fixture-id".into()),
                name: Some("Fixture name".into()),
                ..Default::default()
            };
            vec![Installed { own, off: None }]
        };
        for word in [ALL, "fixture-id", "Fixture name", "mod-selection"] {
            assert_eq!(
                installed(word, example()).unwrap(),
                [mods::Request::Installed(root.clone())]
            );
        }
        let mut off = example();
        off[0].off = Some("disabled".into());
        assert!(installed(ALL, off).unwrap().is_empty());
        for path in [root.clone(), root.join("child.zip")] {
            assert_eq!(
                meant(&root, path.to_str().unwrap()).unwrap(),
                [mods::Request::Preview(path)]
            );
        }
    }

    #[test]
    fn a_mod_of_settings_says_what_it_changes() {
        let one = |guid: i64| Touched {
            guid,
            is_new: false,
            name: if guid == 2 { String::new() } else { format!("Region {guid}") },
            template: String::new(),
            files: vec![],
            whose: String::new(),
        };
        let all: Vec<_> = (1..=6).map(one).collect();
        assert!(settings(&all).ends_with("of Region 1, 2, Region 3, Region 4, 2 more"));
        assert!(settings(&all[..1]).ends_with("it changes settings of Region 1"));
        assert!(settings(&[]).ends_with("it only changes settings"));
    }

    #[test]
    fn a_mod_opens_as_the_object_that_it_is_about() {
        let one = |guid, is_new, file: &str| Touched {
            guid,
            is_new,
            name: String::new(),
            template: String::new(),
            files: vec![file.into()],
            whose: String::new(),
        };
        let all = [one(1, false, "theirs.cfg"), one(2, false, "mod/old.cfg")];
        let is_its_own = |own: &str| own.starts_with("mod/");
        let wholes = ["mod/railing.cfg".to_owned()];
        let opens = |all: &[Touched], wholes: &[String]| {
            first(all, || wholes.first().cloned(), is_its_own).map(|own| own.0)
        };
        assert_eq!(
            first(&all, || panic!("unexpected scan"), is_its_own),
            Some(("mod/old.cfg".into(), false))
        );
        let trees = [Touched { template: TREES.into(), ..one(4, false, "mod/tree.cfg") }];
        assert_eq!(first(&trees, || None, is_its_own), Some(("mod/tree.cfg".into(), true)));
        assert_eq!(
            first(&trees, || Some("other.cfg".into()), is_its_own),
            Some(("mod/tree.cfg".into(), false))
        );
        assert_eq!(opens(&all, &wholes).unwrap(), "mod/old.cfg");
        // What is new comes before what is changed.
        let more = [&all[..], &[one(3, true, "mod/temple.cfg")]].concat();
        assert_eq!(opens(&more, &wholes).unwrap(), "mod/temple.cfg");
        let site = Touched { template: "Monument".into(), ..one(0, true, "mod/site.cfg") };
        assert_eq!(opens(&[&[site], &more[..]].concat(), &wholes).unwrap(), "mod/temple.cfg");
        assert_eq!(opens(&all[..1], &wholes).unwrap(), "mod/railing.cfg");
        assert_eq!(opens(&all[..1], &[]).unwrap(), "theirs.cfg");
        assert_eq!(opens(&[], &[]), None);
    }
}
