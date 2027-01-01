//! The questions of the page Tools about the files of a game, without their window: a job asks
//! them, and so does a line in a terminal (the other commands of app/anno_rda_extract.py):
//!
//!     anno_asset_browser --ask <question> <folder of the game> [what it is about] [which files]
use std::fs;
use std::path::{Path, PathBuf};

use anno_files::extract::islands::FOLDER as UNPACKED;
use anno_files::extract::{Choice, PROFILES, Profile, check, free_on, is_in_game, made, sizes};
use anno_files::inspect::{self, Audit, Layer, SUMS};
use anno_files::mounts::Mounts;
use anno_files::scene::{Kept, SCENE, SUFFIX};
use anno_files::sequence::Play;

use super::command::{ASKS as NAME, chosen};
use super::export::{Of, exports};
use super::extract::{DEPTH, MOST};
use super::grouped::{grouped, last_run};
use super::job::{End, Works, stays_awake};
use super::{
    blender, caches, command, is, missing, motions, mounted, patched, report, ruled, versions,
};
use crate::cast;
use crate::installs;
use crate::journal;
use crate::modded;
use crate::owned;
use crate::plays::Picks;
use crate::project;
use crate::shelf::Shelf;
use crate::window::say;

pub(super) const SAMPLES: usize = 3; // of each archive, to try them
const SHOWN: usize = 30; // files that were found
/// The questions that can be asked about some of the files: with the words of `--extract` for them.
const REPORTS: [&str; 3] = ["folder", "patched", ruled::NAME];
const CHOOSE: [&str; 3] = ["folder", "sizes", "find"];

/// All questions, with what each one wants.
const THERE_ARE: &str = "There are: info, order, check [files of each], budget, index, \
    overwrites <to.html>, \
    patched [word in the name | all] [archive] [--report <to.html>], \
    settings-changes <older file, folder or archive> [word or number] [--report <to.html>] \
    [--mod <new folder>], profiles, sizes [depth] [most], ships, mods, mod <folder or zip>, style <folder or zip>, lost, problems [log or last]; \
    find <name> [most], layers <file>, versions <file>, save-versions <file> <to>, object <cfg>, \
    glb <cfg or scene> <to> [model], stage <cfg> <folder>, changes <glb saved in Blender>; \
    folder <extracted>, folders <newer> <older>, named <extracted>, write-sums <folder>, \
    verify-sums <folder> [file]";

/// Which files a question is about, and how a folder is compared with the game.
#[derive(Default)]
pub(super) struct About {
    choice: Choice,
    /// By names and sizes alone.
    is_quick: bool,
    /// Only what the extraction into that folder wrote itself.
    is_own: bool,
    /// Where all differences are written, one a line.
    report: Option<PathBuf>,
    /// The new folder of a mod that puts old settings back.
    takes_back: Option<PathBuf>,
}

const MOD: &str = "--mod";
const QUICK: &str = "--quick";
const REPORT: &str = "--report";
const OWN: &str = "--manifest"; // as in Python

impl About {
    /// The words that stand alone, and what the others say.
    fn read(mut words: Vec<String>) -> Result<(Vec<String>, Self), String> {
        let mut has = |what: &str| {
            let many = words.len();
            words.retain(|own| own != what);
            words.len() < many
        };
        let (is_quick, is_own) = (has(QUICK), has(OWN));
        let mut own = Self { is_quick, is_own, ..Self::default() };
        for (what, to) in [(REPORT, &mut own.report), (MOD, &mut own.takes_back)] {
            if let Some(at) = words.iter().position(|own| own == what) {
                let mut said = words.drain(at..(at + 2).min(words.len())).skip(1);
                *to = Some(said.next().ok_or(format!("{what}: nothing follows it"))?.into());
            }
        }
        let (alone, choice) = chosen(words)?;
        own.choice = choice;
        Ok((alone, own))
    }
}

type Answer = Result<End, String>;

fn audits(shelf: &Shelf, samples: usize, works: &Works) -> Vec<Audit> {
    let told = |own: inspect::Progress| works.counts(own.done, own.all, "archives");
    inspect::audit(&shelf.game, samples, &works.stop, told)
}

/// Of `--ask problems`: only the last run of the program.
const LAST: &str = "last";

/// The end of a job that looks whether all is well.
fn ended(lines: Vec<String>, is_good: bool, is_stopped: bool) -> Answer {
    Ok(End { lines, has_problems: !is_good && !is_stopped, is_stopped, ..End::default() })
}

pub(super) fn archives(shelf: &Shelf, works: &Works, samples: usize) -> Answer {
    let own = audits(shelf, samples, works);
    let is_good = own.iter().all(Audit::is_good);
    // The head of the Python report (cmd_check of app/anno_rda_extract.py).
    let game = is(shelf.which());
    let mut lines = vec![format!("checking {} archive(s) for {game}", own.len()), String::new()];
    lines.extend(report::archives(&own, samples > 0));
    ended(lines, is_good, works.is_stopped())
}

pub(super) fn budget(shelf: &Shelf, works: &Works) -> Answer {
    let own = audits(shelf, 0, works);
    let is_good = own.iter().all(Audit::is_good);
    ended(report::budget(&own), is_good, works.is_stopped())
}

pub(super) fn order(shelf: &Shelf, works: &Works) -> Answer {
    let mut own: Vec<Option<Audit>> = audits(shelf, 0, works).into_iter().map(Some).collect();
    let order = inspect::order(&shelf.game)?;
    let own: Vec<Audit> = order.into_iter().filter_map(|at| own[at].take()).collect();
    let folder = shelf.game.folder.display().to_string();
    let is_good = own.iter().all(|own| own.problem.is_none());
    let told = inspect::told(&shelf.game)?;
    let list = (told.place.display().to_string(), told.unnamed);
    let lines = report::order(is(shelf.game.which), &folder, &own, (&list.0, &list.1));
    ended(lines, is_good, works.is_stopped())
}

/// What the game is made of: its folder, its archives, and what its own list of files says.
pub(super) fn info(shelf: &Shelf, works: &Works) -> Answer {
    let archives = audits(shelf, 0, works);
    let told = inspect::told(&shelf.game);
    let free = free_on(&shelf.game.folder);
    let folder = shelf.game.folder.display().to_string();
    let is_good = told.is_ok() && archives.iter().all(|own| own.problem.is_none());
    let lines = report::info(is(shelf.which()), &folder, &archives, &told, free);
    ended(lines, is_good, works.is_stopped())
}

/// What is missing of the object with that .cfg, and what moves of it. *picked*: the sequence that
/// it plays in place of its own.
pub(super) fn object(shelf: &Shelf, works: &Works, cfg: &str, picked: Option<i64>) -> Answer {
    // What it plays decides what is there: the same as in the window.
    let opening = cast::opening(cfg, &shelf.game, &shelf.catalogue);
    let play = Play {
        sequence: picked.or(opening.starts),
        preferred: opening.names.preferred(),
        ..Play::default()
    };
    let stops: &dyn Fn() -> bool = &|| works.is_stopped();
    let (mut lines, is_good) = missing::report(&shelf.game, cfg, (play, &opening.mounts), stops)?;
    match Mounts::read(&shelf.game) {
        Ok(own) => lines.extend(mounted::lines(&own.on(cfg, None, &shelf.game))),
        Err(why) => lines.push(format!("NOT FOUND: what is mounted on it: {why}")),
    }
    lines.extend(owned::lines(shelf, cfg));
    let (moves, problems) = motions::report(shelf, cfg, picked, stops)?;
    if is_good && problems > 0 {
        // The first line must not promise more than the last one.
        lines[0] = format!("Every part was found, but {problems} problem(s) of what moves (below)");
    }
    lines.extend(moves);
    ended(lines, is_good && problems == 0, works.is_stopped())
}

/// Nothing is written into the folder of a game.
fn spares_game(shelf: &Shelf, to: &Path) -> Result<(), String> {
    if is_in_game(to, &shelf.game.folder) {
        return Err("Nothing is written into the folder of the game".into());
    }
    Ok(())
}

/// Whether an extracted folder is the same as the installed game.
pub(super) fn folder(shelf: &Shelf, works: &Works, folder: &Path, about: &About) -> Answer {
    let told = |own| works.goes(own);
    let mut choice = about.choice.clone();
    if about.is_own {
        choice.files = Some(made(folder)?);
    }
    let choice = &choice;
    let own = check(&shelf.game, folder, (choice, about.is_quick), &works.stop, told)?;
    let mut lines = vec![format!("{} and the installed game", folder.display())];
    let extra = inspect::extra(&shelf.game, folder, choice)?;
    lines.push(report::counted(&own, extra.len()));
    lines.extend(report::checked(&own));
    lines.extend(report::extra(&extra));
    if about.is_quick {
        lines.push("Only names and sizes were compared".into());
    }
    if let Some(to) = &about.report {
        spares_game(shelf, to)?;
        let text = report::differences(&own, &extra);
        fs::write(to, text).map_err(|why| format!("{}: {why}", to.display()))?;
        lines.push(format!("All differences are in {}", to.display()));
    }
    let is_clean = own.is_clean() && extra.is_empty();
    lines.extend(report::clean(is_clean, own.is_stopped));
    ended(lines, is_clean, own.is_stopped)
}

pub(super) fn folders(works: &Works, newer: &Path, older: &Path) -> Answer {
    let told = |own: inspect::Progress| works.counts(own.done, own.all, "files");
    let own = inspect::compare(newer, older, &works.stop, told)?;
    let (new, old) = (newer.display(), older.display());
    let mut lines = vec![format!("compare {new}"), format!("     vs {old}")];
    lines.extend(report::compared(&own));
    ended(lines, own.is_clean(), own.is_stopped)
}

/// Whether an extracted folder has all that its .cfg files name.
pub(super) fn named(shelf: &Shelf, works: &Works, folder: &Path) -> Answer {
    let told = |own: inspect::Progress| works.counts(own.done, own.all, "files");
    let own = inspect::named(&shelf.game, folder, &works.stop, told)?;
    let mut lines = vec![format!("Blender check of {}", folder.display())];
    lines.extend(report::named(&own));
    ended(lines, own.is_clean(), own.is_stopped)
}

/// What the files of the game itself name and it does not ship.
fn lost(shelf: &Shelf, works: &Works) -> Answer {
    let told = |own: inspect::Progress| works.counts(own.done, own.all, "files");
    let own = inspect::lost(&shelf.game, &works.stop, told);
    let mut lines = report::named(&own);
    lines.truncate(3); // the counts; the names follow whole
    lines.push(format!("  {} names lead to nothing in the game", own.absent.len()));
    lines.extend(own.absent.iter().map(|own| format!("{}   (from {})", own.0, own.1)));
    lines.extend(own.unread.iter().map(|own| format!("cannot be read: {}", report::problem(own))));
    ended(lines, own.is_clean(), own.is_stopped)
}

pub(super) fn writes_sums(works: &Works, folder: &Path) -> Answer {
    let told = |own: inspect::Progress| works.counts(own.done, own.all, "files");
    let own = inspect::write(folder, &works.stop, told)?;
    let is_good = own.unread.is_empty();
    let mut lines = report::sums_written(&own, &folder.join(SUMS).display().to_string());
    // `--with-sidecar` of app/anno_rda_extract.py took them in; here they are left out, and said.
    if folder.join(UNPACKED).is_dir() {
        lines.push(format!("the files inside maps ({UNPACKED}/) have no checksums"));
    }
    ended(lines, is_good, own.is_stopped)
}

pub(super) fn verifies_sums(works: &Works, folder: &Path, sums: &Path) -> Answer {
    let told = |own: inspect::Progress| works.counts(own.done, own.all, "files");
    let own = inspect::verify(folder, sums, &works.stop, told)?;
    let mut lines = vec![format!("{} and {}", folder.display(), sums.display())];
    lines.extend(report::sums(&own));
    ended(lines, own.is_clean(), own.is_stopped)
}

pub(super) fn finds(shelf: &Shelf, text: &str) -> Answer {
    finds_most(shelf, text, SHOWN, &Choice::default())
}

fn finds_most(shelf: &Shelf, text: &str, most: usize, choice: &Choice) -> Answer {
    let mut own = inspect::find(&shelf.game, text);
    own.iter_mut().for_each(|own| own.1.retain(|own| choice.wants_archive(&own.archive)));
    own.retain(|own| !own.1.is_empty() && choice.wants_file(&own.0));
    // Files alone can be chosen. By name on the screen it finds what the list finds.
    let called = if *choice == Choice::default() { shelf.called(text, most) } else { None };
    // Nothing found is a problem, as it is for the Python program.
    let is_good = !own.is_empty() || called.is_some();
    let files = (!own.is_empty() || called.is_none()).then(|| report::found(text, &own, most));
    let lines = called.into_iter().chain(files).flatten().collect();
    ended(lines, is_good, false)
}

pub(super) fn layers(shelf: &Shelf, text: &str) -> Answer {
    let own = inspect::layers(&shelf.game, text);
    let (name, all): (String, Vec<Layer>) =
        own.ok_or(format!("{text} is not in any of the archives"))?;
    ended(report::layers(&name, &all), true, false)
}

/// The hulls that several ships share, and those.
fn ships(shelf: &Shelf) -> Answer {
    let own = Mounts::read(&shelf.game)?.ships;
    let mut lines = Vec::new();
    for hull in own.shared() {
        lines.push(hull.into());
        let all = cast::choices(own.of(hull), &shelf.catalogue);
        lines.extend(all.into_iter().map(|own| format!("  {}", own.text)));
    }
    ended(lines, true, false)
}

/// The problems of a log, each kind once. Without a file the program's
/// own; "last": only since it was started last.
fn problems(rest: &[String]) -> Answer {
    let own = rest
        .iter()
        .find(|own| *own != LAST)
        .map(PathBuf::from)
        .or_else(|| Some(journal::beside("logs")?.join("problems.log")));
    let own = own.ok_or("there is no folder for logs")?;
    let text = fs::read(&own).map_err(|why| format!("{}: {why}", own.display()))?;
    let text = String::from_utf8_lossy(&text);
    let is_last = rest.iter().any(|own| own == LAST);
    let found = grouped(if is_last { last_run(&text) } else { &text });
    let mut lines = vec![own.display().to_string()];
    lines.extend(if found.is_empty() { vec!["No problems".into()] } else { found });
    ended(lines, true, false)
}

fn answer(
    question: &str,
    shelf: &Shelf,
    works: &Works,
    (rest, files): (&[String], &About),
) -> Answer {
    let choice = &files.choice;
    if (files.is_quick || files.is_own) && question != "folder" {
        return Err(format!("{QUICK} and {OWN} are only for the question folder"));
    }
    if files.report.is_some() && !REPORTS.contains(&question) {
        return Err(format!("{REPORT} is only for the questions {}", REPORTS.join(", ")));
    }
    if files.takes_back.is_some() && question != ruled::NAME {
        return Err(format!("{MOD} is only for the question {}", ruled::NAME));
    }
    if *choice != Choice::default() && !CHOOSE.contains(&question) {
        return Err(format!("{question}: only {} take a choice of files", CHOOSE.join(", ")));
    }
    let about = |at: usize| {
        rest.get(at).map(String::as_str).ok_or(format!("{question}: what it is about is missing"))
    };
    let path = |at| about(at).map(Path::new);
    let number = |at: usize, usual: usize| {
        let own = rest.get(at).map(|own| own.parse());
        own.unwrap_or(Ok(usual)).map_err(|_| format!("{question}: {} is no number", rest[at]))
    };
    // Where these write to.
    match question {
        "overwrites" | "write-sums" => spares_game(shelf, path(0)?)?,
        "glb" | "stage" | "save-versions" => spares_game(shelf, path(1)?)?,
        _ => {}
    }
    match question {
        "order" => order(shelf, works),
        "info" => info(shelf, works),
        "check" => archives(shelf, works, number(0, SAMPLES)?),
        "budget" => budget(shelf, works),
        "index" => patched::beside(shelf, works),
        "overwrites" => patched::report(shelf, path(0)?, works),
        "patched" => {
            let page = files.report.as_deref();
            page.map_or(Ok(()), |own| spares_game(shelf, own))?;
            let patch = rest.get(1).map(String::as_str);
            let word = rest.first().and_then(|own| patched::one(own));
            patched::by_name(shelf, (word, patch), page, works)
        }
        ruled::NAME => {
            let (page, takes_back) = (files.report.as_deref(), files.takes_back.as_deref());
            for to in [page, takes_back].into_iter().flatten() {
                spares_game(shelf, to)?;
            }
            let word = rest.get(1).map_or("", String::as_str);
            ruled::changes(shelf, (about(0)?, word), [page, takes_back])
        }
        "profiles" => {
            let own = sizes::of_profiles(&shelf.game);
            let mut lines = report::profiles(is(shelf.which()), &own);
            lines.push(String::new());
            let what = |own: &Profile| format!("  {:<16} {}", own.name, own.summary());
            lines.extend(PROFILES.iter().map(what));
            ended(lines, true, false)
        }
        "sizes" => {
            let (depth, most) = (number(0, DEPTH)?, number(1, MOST)?);
            let own = sizes::of_folders(&shelf.game, choice, depth, most);
            ended(
                report::folders(
                    (is(shelf.which()), &command::filters(choice)),
                    &own,
                    (depth, most),
                ),
                true,
                false,
            )
        }
        "find" => finds_most(shelf, about(0)?, number(1, SHOWN)?, choice),
        "layers" => layers(shelf, about(0)?),
        "versions" => ended(versions::compares(shelf, about(0)?)?, true, false),
        "save-versions" => ended(versions::saves(shelf, about(0)?, path(1)?)?, true, false),
        // A scene as the window saves it, or a third word: the .rdm that alone is wanted.
        "glb" if about(0)?.ends_with(SUFFIX) => {
            let text = fs::read_to_string(about(0)?).map_err(|own| own.to_string())?;
            let own = Kept::read(&text)?;
            let of = Of::Scene(own.stands, own.streets);
            exports(shelf, SCENE, (&of, Picks::default()), path(1)?, works)
        }
        "glb" => {
            let of = rest.get(2).map_or(Of::Whole, |own| Of::Model(own.to_lowercase()));
            exports(shelf, about(0)?, (&of, Picks::default()), path(1)?, works)
        }
        "changes" => {
            let lines = project::compared(shelf, about(0)?)?;
            ended(lines, true, false)
        }
        "ships" => ships(shelf),
        "mods" => ended(modded::lines(&shelf.game)?, true, false),
        "mod" => ended(modded::check(&shelf.game, path(0)?)?, true, false),
        "style" => {
            ended(modded::style(&shelf.game, path(0)?, caches::folder().as_deref())?, true, false)
        }
        "problems" => problems(rest),
        "object" => {
            let own = rest.get(1).map(|own| own.parse()).transpose();
            let picked = own.map_err(|_| format!("{question}: {} is no sequence", rest[1]))?;
            object(shelf, works, about(0)?, picked)
        }
        // tools/dev/stage_blender_bundle.py: an object with all that the add-on needs of it.
        "stage" => {
            let (cfg, _) = blender::stages(shelf, about(0)?, path(1)?, works)?;
            ended(
                vec![format!("Ready for the add-on: {}", cfg.display())],
                true,
                works.is_stopped(),
            )
        }
        "folder" => folder(shelf, works, path(0)?, files),
        "folders" => folders(works, path(0)?, path(1)?),
        "named" => named(shelf, works, path(0)?),
        "lost" => lost(shelf, works),
        "write-sums" => writes_sums(works, path(0)?),
        "verify-sums" => {
            let folder = path(0)?;
            let own = rest.get(1).map_or_else(|| folder.join(SUMS), PathBuf::from);
            verifies_sums(works, folder, &own)
        }
        _ => Err(format!("{NAME}: there is no question {question}. {THERE_ARE}")),
    }
}

/// Answer what the program was started with; None: that is no question. Else whether all is well.
pub fn runs(words: impl IntoIterator<Item = String>) -> Option<Result<bool, String>> {
    let mut words = words.into_iter().skip_while(|own| own != NAME);
    words.next()?;
    let does = || {
        let question =
            words.next().ok_or(format!("{NAME}: the question is missing. {THERE_ARE}"))?;
        let game = words.next().ok_or(format!("{NAME}: the folder of the game is missing"))?;
        let (rest, about) = About::read(words.collect())?;
        stays_awake();
        let end = answer(
            &question,
            &Shelf::read(&installs::meant(&game)?)?,
            &Works::alone(),
            (&rest, &about),
        )?;
        end.lines.iter().for_each(|own| say(own));
        Ok(!end.has_problems)
    };
    Some(does())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_question_is_answered() {
        assert!(runs(["--model".into()]).is_none());
        assert!(runs([NAME.into()]).unwrap().unwrap_err().contains("question is missing"));
        let own = runs([NAME.into(), "order".into()]);
        assert!(own.unwrap().unwrap_err().contains("folder of the game"));
    }
}
