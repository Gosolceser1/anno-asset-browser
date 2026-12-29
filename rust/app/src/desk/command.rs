//! An extraction as a line for a terminal, and the program started with such a line: it opens no
//! window then (shell_command in app/anno_rda_gui.py, the command extract of
//! app/anno_rda_extract.py). A word that it does not know stops it before anything is written.
//!
//!     anno_asset_browser --extract <folder of the game, or 1800 or 117> <into> [words]
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anno_export::images::{Alpha, Way};
use anno_files::extract::{Choice, Existing, Order, PROFILES, Report};
use anno_files::game::{Game, Which};
use anno_files::inspect;

use super::extract::{Inside, PICTURES, Wanted, extracts, shows_folder};
use super::job::{Works, stays_awake};
use super::pictures::{FORMATS, PAGE_ALPHAS};
use super::when::{day, moment, size};
use crate::installs;
use crate::shelf::Shelf;
use crate::window::say;

const NAME: &str = "--extract";
const CHANGED: &str = "--changed";
pub(super) const ASKS: &str = "--ask";
/// Only the numbers of what was done, for another program.
const NUMBERS: &str = "--json";
/// The folder is opened when all is done.
const OPENS: &str = "--open";
const SMALLEST: [&str; 2] = ["--min-size", "--max-size"];
const BETWEEN: [&str; 2] = ["--newer-than", "--older-than"];
/// How the sizes of the textures of an object are named, in the order of `PICTURES`.
const SIZES: [&str; PICTURES.len()] = ["full", "medium", "small", "every"];

/// *text* as one word of the line.
fn word(text: &str) -> String {
    let is_plain = |own: char| own.is_alphanumeric() || r"-_./\:".contains(own);
    if !text.is_empty() && text.chars().all(is_plain) {
        return text.into();
    }
    // A backslash before the last quotation mark would take that one for a letter.
    let ends = text.len() - text.trim_end_matches('\\').len();
    format!("\"{text}{}\"", "\\".repeat(ends))
}

/// This program as the first word of a line.
fn program() -> String {
    let program = std::env::current_exe().unwrap_or_else(|_| "anno_asset_browser.exe".into());
    let program = word(&program.display().to_string());
    // PowerShell takes a program in quotation marks for a text, without this.
    if program.starts_with('"') { format!("& {program}") } else { program }
}

/// The line that asks that *question* about the *game*, a folder or 1800 or 117 (asked.rs).
pub(super) fn asks(question: &str, game: &str, rest: &[&str]) -> String {
    let words = [ASKS, question, game].into_iter().chain(rest.iter().copied()).map(word);
    std::iter::once(program()).chain(words).collect::<Vec<_>>().join(" ")
}

/// The line that does the same as *own* with the game in that folder.
pub(super) fn line(game: &Path, own: &Wanted) -> String {
    let (order, choice) = (&own.order, &own.order.choice);
    let mut words = vec![program(), NAME.into()];
    words.extend([game, &order.to].map(|own| word(&own.display().to_string())));
    let mut says = |name: &str, value: &str| {
        words.push(name.into());
        words.push(word(value));
    };
    if let Some((roots, pictures)) = &own.object {
        roots.iter().for_each(|own| says("--object", own));
        let size = PICTURES.iter().position(|own| own.1 == *pictures).unwrap_or(0);
        says("--textures", SIZES[size]);
    }
    choice.profiles.iter().for_each(|own| says("--profile", own.name));
    choice.files.iter().flatten().for_each(|own| says("--file", own));
    choice.folders.iter().for_each(|own| says("--folder", own));
    choice.without.iter().for_each(|own| says("--without", own));
    choice.types.iter().for_each(|own| says("--type", own));
    choice.without_types.iter().for_each(|own| says("--without-type", own));
    choice.archives.iter().for_each(|own| says("--archive", own));
    choice.without_archives.iter().for_each(|own| says("--without-archive", own));
    for (names, own) in [(SMALLEST, choice.sizes), (BETWEEN, choice.times)] {
        for (name, own) in names.iter().zip(own) {
            // Ten digits: as such a time is not taken for a year.
            own.into_iter().for_each(|own| says(name, &format!("{own:010}")));
        }
    }
    order.percent.iter().for_each(|own| says("--sample", &own.to_string()));
    if order.most > 0 {
        says("--limit", &order.most.to_string());
    }
    if order.most_failed > 0 {
        says("--stop-after", &order.most_failed.to_string());
    }
    if let Some(way) = own.way {
        let format = FORMATS.iter().find(|own| own.1 == way.kind).map_or("", |own| own.0);
        says("--convert", format);
        let alpha = PAGE_ALPHAS.iter().find(|own| own.1 == way.alpha).map_or("", |own| own.0);
        says("--alpha", alpha);
    }
    if !choice.drops.is_empty() {
        says("--drop", &choice.drops);
    }
    let switches = [
        (order.keeps_empty, "--keep-empty"),
        (order.ignores_room, "--force"),
        (choice.is_changed_only, "--changed"),
        (order.existing == Existing::Kept, "--keep"),
        (order.existing == Existing::KeptWhenNew, "--newer"),
        (order.is_trial, "--trial"),
        (own.verifies, "--verify"),
        (own.way.is_some_and(|own| own.deletes_source), "--delete-dds"),
        (own.islands == Inside::Files, "--islands"),
        (own.islands == Inside::WithXml, "--islands-xml"),
        (own.lists, "--list"),
        (order.is_by_archive, "--per-archive"),
        (!order.removes_deleted, "--keep-deleted"),
        (order.keeps_times, "--keep-times"),
    ];
    words.extend(switches.into_iter().filter(|own| own.0).map(|own| own.1.into()));
    words.join(" ")
}

/// What the *choice* takes, in the words of Selection.describe in Python.
pub(super) fn filters(choice: &Choice) -> String {
    let mut own = Vec::new();
    let mut says = |what: &str, all: &[String]| {
        if !all.is_empty() {
            own.push(format!("{what} {}", all.join(",")));
        }
    };
    let sorted = |all: &[String]| {
        let all = all.iter().map(|own| own.trim_start_matches('.').to_lowercase());
        all.collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>()
    };
    says("profile", &choice.profiles.iter().map(|own| own.name.to_string()).collect::<Vec<_>>());
    says("include", &choice.folders);
    says("exclude", &choice.without);
    says("ext", &sorted(&choice.types));
    says("skip-ext", &sorted(&choice.without_types));
    says("archives", &choice.archives);
    says("without archives", &choice.without_archives);
    own.extend(choice.files.iter().map(|own| format!("{} paths from a file", own.len())));
    own.extend(choice.times[0].map(|own| format!("newer than {}", day(own))));
    own.extend(choice.times[1].map(|own| format!("older than {}", day(own))));
    if choice.is_changed_only() {
        own.push("changed by patches only".into());
    }
    if own.is_empty() { "everything".into() } else { own.join("; ") }
}

/// *text* in quotation marks, as JSON has it.
fn quoted(text: &str) -> String {
    let mut own = String::from('"');
    for letter in text.chars() {
        match letter {
            '"' | '\\' => own.extend(['\\', letter]),
            ' '.. => own.push(letter),
            _ => own += &format!("\\u{:04x}", u32::from(letter)),
        }
    }
    own + "\""
}

/// What was done, with the names that the JSON of the Python program has. *inside*: files of maps.
pub(super) fn numbers(
    game: &Game,
    order: &Order,
    found: &Report,
    inside: usize,
    lasted: std::time::Duration,
) -> String {
    let name = match game.which {
        Which::Anno1800 => "1800",
        Which::Anno117 => "117",
    };
    let strategy = match (order.choice.is_changed_only(), order.is_by_archive) {
        (true, _) => "changed",
        (_, true) => "layered",
        _ => "index",
    };
    let to = std::path::absolute(&order.to).unwrap_or_else(|_| order.to.clone());
    let rows = [
        ("game", quoted(name)),
        ("out", quoted(&to.display().to_string())),
        ("strategy", quoted(strategy)),
        ("filters", quoted(&filters(&order.choice))),
        ("written", found.written.to_string()),
        ("bytes", found.bytes.to_string()),
        ("skipped", found.kept.to_string()),
        ("deleted", found.deleted.to_string()),
        ("failed", found.failed.len().to_string()),
        ("a7m_members", inside.to_string()),
        ("dry_run", order.is_trial.to_string()),
        ("seconds", format!("{:.1}", lasted.as_secs_f64())),
    ];
    let rows = rows.map(|(name, value)| format!("  \"{name}\": {value}"));
    format!("{{\n{}\n}}", rows.join(",\n"))
}

/// The lines of that file; an empty one and one behind a # say nothing.
fn listed(file: &str) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(file).map_err(|why| format!("{file}: {why}"))?;
    let lines = text.trim_start_matches('\u{feff}').lines().map(str::trim);
    let own: Vec<String> =
        lines.filter(|own| !own.is_empty() && !own.starts_with('#')).map(String::from).collect();
    if own.is_empty() { Err(format!("{file}: nothing is named in it")) } else { Ok(own) }
}

/// Which of the archives with the same file counts: the last one in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sorted {
    /// The game's own list of archives.
    Index,
    Name,
    /// By the numbers in their names, as without this word.
    Numeric,
}

const SORTED: [(&str, Sorted); 3] =
    [("index", Sorted::Index), ("name", Sorted::Name), ("numeric", Sorted::Numeric)];

fn sort(game: &mut Game, by: Sorted) -> Result<(), String> {
    let order = match by {
        Sorted::Numeric => return Ok(()),
        Sorted::Index => inspect::order(game)?,
        Sorted::Name => {
            let names: Vec<String> = game.archive_names().map(str::to_lowercase).collect();
            let mut own: Vec<usize> = (0..names.len()).collect();
            own.sort_by_key(|&at| &names[at]);
            own
        }
    };
    game.rearrange(&order);
    Ok(())
}

/// A word that says which files are meant, for `--extract` and for the questions; false: it is another one.
fn chooses(choice: &mut Choice, name: &str, value: &str) -> Result<bool, String> {
    let unknown = || format!("{name}: there is no {value}");
    match name {
        "--profile" => {
            for part in Choice::parts(value) {
                let found = PROFILES.iter().find(|own| own.name == part);
                choice.profiles.push(found.ok_or_else(unknown)?);
            }
        }
        "--file" => {
            let files = choice.files.get_or_insert_with(BTreeSet::new);
            files.insert(value.replace('\\', "/").to_lowercase());
        }
        "--files-from" => {
            let own = listed(value)?.into_iter();
            let own = own.map(|own| own.replace('\\', "/").to_lowercase());
            choice.files.get_or_insert_with(BTreeSet::new).extend(own);
        }
        "--folder" => choice.folders.push(value.into()),
        "--folders-from" => choice.folders.extend(listed(value)?),
        "--without" => choice.without.push(value.into()),
        "--type" => choice.types.extend(Choice::parts(value)),
        "--without-type" => choice.without_types.extend(Choice::parts(value)),
        "--archive" => choice.archives.extend(Choice::parts(value)),
        "--without-archive" => {
            choice.without_archives.extend(Choice::parts(value));
        }
        "--min-size" => choice.sizes[0] = Some(size(value).ok_or_else(unknown)?),
        "--max-size" => choice.sizes[1] = Some(size(value).ok_or_else(unknown)?),
        "--newer-than" => choice.times[0] = Some(moment(value).ok_or_else(unknown)?),
        "--older-than" => choice.times[1] = Some(moment(value).ok_or_else(unknown)?),
        "--drop" => choice.drops = value.into(),
        _ => return Ok(false),
    }
    Ok(true)
}

/// The *words* of a question that stand alone, and the files that the others choose.
pub(super) fn chosen(words: Vec<String>) -> Result<(Vec<String>, Choice), String> {
    let (mut alone, mut choice) = (Vec::new(), Choice::default());
    let mut words = words.into_iter();
    while let Some(own) = words.next() {
        if own == CHANGED {
            choice.is_changed_only = true;
        } else if own.starts_with("--") {
            let value = words.next().ok_or_else(|| format!("{own}: nothing follows it"))?;
            if !chooses(&mut choice, &own, &value)? {
                return Err(format!("{own}: this app does not know it"));
            }
        } else {
            alone.push(own);
        }
    }
    Ok((alone, choice))
}

/// Behind which archive it begins, and with which one it ends.
type Between = [Option<String>; 2];

/// The folder of the game, the job, its archives and their order.
type Read = (PathBuf, Wanted, Between, Sorted);

/// What the *words* after `--extract` ask for.
fn read(words: impl IntoIterator<Item = String>) -> Result<Read, String> {
    let mut words = words.into_iter();
    let mut folder = |what: &str| {
        let own = words.next().filter(|own| !own.starts_with("--"));
        own.map(PathBuf::from).ok_or_else(|| format!("{NAME}: {what} is missing"))
    };
    let game = folder("the folder of the game")?;
    let to = folder("the folder to extract into")?;
    let order = Order { to, removes_deleted: true, ..Order::default() };
    let mut own = Wanted {
        order,
        verifies: false,
        lists: false,
        way: None,
        islands: Inside::Nothing,
        object: None,
    };
    let (mut kind, mut alpha, mut deletes) = (None, Alpha::Kept, false);
    let mut pictures = PICTURES[0].1;
    let mut between = Between::default();
    let mut sorted = Sorted::Numeric;
    while let Some(name) = words.next() {
        let choice = &mut own.order.choice;
        match name.as_str() {
            CHANGED => choice.is_changed_only = true,
            "--keep" => own.order.existing = Existing::Kept,
            "--newer" => own.order.existing = Existing::KeptWhenNew,
            "--trial" => own.order.is_trial = true,
            "--verify" => own.verifies = true,
            "--delete-dds" => deletes = true,
            "--islands" => own.islands = Inside::Files,
            "--islands-xml" => own.islands = Inside::WithXml,
            "--list" => own.lists = true,
            "--per-archive" => own.order.is_by_archive = true,
            "--keep-deleted" => own.order.removes_deleted = false,
            "--keep-times" => own.order.keeps_times = true,
            "--keep-empty" => own.order.keeps_empty = true,
            "--force" => own.order.ignores_room = true,
            NUMBERS | OPENS => {}
            _ => {
                let value = words.next().ok_or_else(|| format!("{name}: nothing follows it"))?;
                let unknown = || format!("{name}: there is no {value}");
                match name.as_str() {
                    _ if chooses(choice, &name, &value)? => {}
                    "--object" => {
                        own.object.get_or_insert_with(|| (Vec::new(), pictures)).0.push(value);
                    }
                    "--textures" => {
                        let at = SIZES.iter().position(|own| *own == value).ok_or_else(unknown)?;
                        pictures = PICTURES[at].1;
                    }
                    "--sample" => {
                        let own_part = value.parse().ok().filter(|own| (1..=100).contains(own));
                        own.order.percent = Some(own_part.ok_or_else(unknown)?);
                    }
                    "--order" => {
                        let found = SORTED.iter().find(|own| own.0 == value);
                        sorted = found.ok_or_else(unknown)?.1;
                    }
                    "--after" => between[0] = Some(value),
                    "--until" => between[1] = Some(value),
                    "--stop-after" => {
                        own.order.most_failed = value.parse().map_err(|_| unknown())?;
                    }
                    "--limit" => own.order.most = value.parse().map_err(|_| unknown())?,
                    "--convert" => {
                        let found = FORMATS.iter().find(|own| own.0 == value);
                        kind = Some(found.ok_or_else(unknown)?.1);
                    }
                    "--alpha" => {
                        let found = PAGE_ALPHAS.iter().find(|own| own.0 == value);
                        alpha = found.ok_or_else(unknown)?.1;
                    }
                    _ => return Err(format!("{name}: this app does not know it")),
                }
            }
        }
    }
    if let Some(own) = &mut own.object {
        own.1 = pictures;
    }
    own.way = kind.map(|kind| Way { kind, alpha, deletes_source: deletes });
    if between.iter().any(Option::is_some) && own.order.choice.is_changed_only() {
        return Err("--after and --until do not go with --changed, which needs all archives".into());
    }
    Ok((game, own, between, sorted))
}

/// Do what the program was started with; None: that is no extraction. Else whether all went well.
pub fn runs(words: impl IntoIterator<Item = String>) -> Option<Result<bool, String>> {
    let mut words = words.into_iter().skip_while(|own| own != NAME);
    words.next()?;
    let does = || {
        let words: Vec<String> = words.collect();
        let numbers = words.iter().any(|own| own == NUMBERS);
        let opens = words.iter().any(|own| own == OPENS);
        let (game, mut wanted, [after, until], sorted) = read(words)?;
        stays_awake();
        let shelf = Shelf::read(&installs::meant(&game.to_string_lossy())?)?;
        let shelf = shelf.arranged(|game| sort(game, sorted))?;
        if after.is_some() || until.is_some() {
            let all: Vec<&str> = shelf.game.archive_names().collect();
            wanted.order.choice.only_between(&all, after.as_deref(), until.as_deref())?;
        }
        let works = if numbers { Works::quiet() } else { Works::alone() };
        let end = extracts(&shelf, &wanted, &works)?;
        match numbers {
            true => say(&end.numbers),
            false => end.files.iter().chain(&end.lines).for_each(|own| say(own)),
        }
        if opens && !wanted.order.is_trial {
            shows_folder(std::ptr::null_mut(), &wanted.order.to);
        }
        Ok(!end.has_problems)
    };
    Some(does())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words of a line as Windows parts them, without backslashes before quotation marks.
    fn parted(line: &str) -> Vec<String> {
        let mut words = vec![String::new()];
        let mut is_inside = false;
        for letter in line.chars() {
            match letter {
                '"' => is_inside = !is_inside,
                ' ' if !is_inside => words.push(String::new()),
                _ => words.last_mut().unwrap().push(letter),
            }
        }
        words
    }

    #[test]
    fn a_line_says_all_and_is_read_back() {
        let choice = Choice {
            drops: "data/base".into(),
            profiles: vec![&PROFILES[0], &PROFILES[1]],
            folders: vec!["data/a b".into(), "data/c*".into()],
            without: vec!["data/d".into()],
            types: vec!["dds".into(), "cfg".into()],
            without_types: vec!["rdm".into()],
            archives: vec!["ui*".into()],
            without_archives: vec!["ui2".into()],
            is_changed_only: true,
            files: Some(BTreeSet::from(["data/x.dds".into()])),
            sizes: [Some(1024), None],
            times: [Some(1_700_000_000), Some(1_750_000_000)],
        };
        let to = PathBuf::from(r"D:\my files\out");
        let order = Order {
            keeps_empty: true,
            ignores_room: true,
            to,
            choice,
            existing: Existing::KeptWhenNew,
            removes_deleted: false,
            is_trial: true,
            is_recorded: false,
            percent: Some(20),
            most: 7,
            is_by_archive: true,
            most_failed: 3,
            keeps_times: true,
        };
        let kind = FORMATS[1].1;
        let way = Some(Way { kind, alpha: Alpha::Apart, deletes_source: true });
        let object = Some((vec!["data/e f.cfg".into(), "data/g.cfg".into()], PICTURES[2].1));
        let own =
            Wanted { order, verifies: true, lists: true, way, islands: Inside::WithXml, object };
        let line = line(Path::new(r"C:\Anno 1800"), &own);
        let words = parted(&line).into_iter().skip_while(|own| own != NAME).skip(1);
        let (game, back, ..) = read(words).unwrap();
        assert_eq!(game, Path::new(r"C:\Anno 1800"));
        assert_eq!(format!("{back:?}"), format!("{own:?}"));
    }

    #[test]
    fn a_question_is_a_line_too() {
        let own = asks("folders", r"C:\Anno 1800", &[r"D:\new", "a b"]);
        assert!(own.ends_with(r#" --ask folders "C:\Anno 1800" D:\new "a b""#), "{own}");
    }

    #[test]
    fn filters_are_said_as_python_says_them() {
        let own = Choice {
            types: vec!["dds".into(), ".CFG".into()],
            folders: vec!["data/a".into()],
            ..Choice::default()
        };
        assert_eq!(filters(&own), "include data/a; ext cfg,dds");
        assert_eq!(filters(&Choice::default()), "everything");
        assert_eq!(quoted("C:\\a \"b\"\n"), r#""C:\\a \"b\"\u000a""#);
    }

    /// A shelf that was just read has its game alone, and `--order` puts the archives as before.
    #[test]
    #[ignore = "needs the games"]
    fn the_archives_come_in_the_order_that_is_asked_for() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let names = |own: &Game| own.archive_names().map(String::from).collect::<Vec<_>>();
            for (_, by) in SORTED {
                let mut alone = Game::open(folder.as_ref()).unwrap();
                sort(&mut alone, by).unwrap();
                let shelf = Shelf::read(folder.as_ref()).unwrap();
                let shelf = shelf.arranged(|game| sort(game, by)).unwrap();
                assert_eq!(names(&shelf.game), names(&alone), "{by:?}");
            }
        }
    }

    #[test]
    fn what_is_not_known_stops_it() {
        let of = |line: &str| read(line.split(' ').map(String::from)).map(|own| own.1.lists);
        assert_eq!(of("game to --list"), Ok(true));
        assert!(of("game to --after data1 --changed").unwrap_err().contains("all archives"));
        assert!(of("game to --order size").unwrap_err().contains("no size"));
        let by_name = read("1800 to --order name".split(' ').map(String::from)).unwrap();
        assert_eq!((by_name.0, by_name.3), (PathBuf::from("1800"), Sorted::Name));
        assert!(of("game").unwrap_err().contains("extract into"));
        assert!(of("game to --lists x").unwrap_err().contains("does not know"));
        assert!(of("game to --convert gif").unwrap_err().contains("no gif"));
        assert!(of("game to --folder").unwrap_err().contains("nothing follows"));
        assert!(runs(["--model".into()]).is_none());
        assert_eq!(word(r"C:\a b\"), r#""C:\a b\\""#);
    }

    #[test]
    fn a_question_can_be_about_some_files() {
        let words = ["there", "--type", "dds;cfg", "--changed", "--drop", "data", "4"];
        let (alone, own) = chosen(words.map(String::from).into()).unwrap();
        assert_eq!(alone, ["there", "4"]);
        assert_eq!((own.types.len(), own.is_changed_only, own.drops.as_str()), (2, true, "data"));
        assert!(chosen(vec!["--trial".into(), "x".into()]).unwrap_err().contains("does not know"));
    }
}
