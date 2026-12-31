//! What lies outside the game: a modder's .cfg or folder, laid over the game's own files
//! (`anno_files::mods`), so that it opens as an object of the game does. The card says how many of the
//! files that it names are its own, how many the game's and how many are nowhere.
//! OURS: the games themselves know no such opening.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use anno_files::disk;
use anno_files::game::{Game, Which};
use anno_files::mods::{self, Reached};

use super::job::End;
use super::{News, Page, State, is};
use crate::dialog;
use crate::shelf::Shelf;

const FILE: &str = "Open a file from outside the game";
const FOLDER: &str = "Open a folder from outside the game";
/// What "A file…" offers.
const KINDS: [(&str, &str); 3] =
    [("Object or packed mod", "*.cfg;*.zip"), ("Object", "*.cfg"), ("Packed mod", "*.zip")];
/// For a .cfg that was opened alone, some of whose files are nowhere.
const CLICKS: &str = "Double-click a line to see its building, with colours where they show it";
const AROUND: &str = "Only what lies beside the .cfg was looked for. If its files are elsewhere in the \
                      mod, open the folder around it: ☰ > Open from outside the game > A folder…";
/// The line of the card, and the start of what is said below.
pub const FROM: &str = "From outside the game";

/// What a line of the menu does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    File,
    Folder,
    /// The object on show between those of the game that are nearest to it.
    Beside,
    /// How what the mod brings compares with the game's own buildings.
    Style,
    /// That report, for others.
    Copies,
    /// The game as it is.
    Back,
}

/// What the user has laid over a game.
#[derive(Clone, Debug)]
pub struct Outside {
    pub which: Which,
    /// What was chosen on the disk.
    from: PathBuf,
    /// What opens when the game is read, by its name in the game. None: the first of the folder.
    opens: Option<String>,
    /// It is a .cfg that belongs to no mod.
    is_alone: bool,
    /// The game with it was read: a failure from now on is not its own.
    is_read: bool,
    said: Vec<String>,
    /// How many files the mods bring.
    brings: usize,
    reached: Option<Arc<Reached>>,
}

/// "From outside the game: 171 files. They name 109 of these, 139 of the game's, 7 found nowhere".
/// Both numbers: a mod whose .cfg uses only files of the game names none of its own.
fn line(brings: usize, named: &Reached) -> String {
    let (own, games, nowhere) = (named.own, named.games, named.nowhere.len());
    let files =
        if brings == 1 { "1 file. It names".into() } else { format!("{brings} files. They name") };
    format!("{FROM}: {files} {own} of these, {games} of the game's, {nowhere} found nowhere")
}

/// The files that are nowhere, by name. *said*: `told`, which the line at the bottom shows only for
/// a few seconds.
fn nowhere(brings: usize, own: &Reached, said: &[String]) -> Vec<String> {
    let mut lines = vec![line(brings, own)];
    lines.extend(said.iter().cloned());
    lines.push(String::new());
    if own.nowhere.is_empty() {
        lines.push("Every file that it names is there.".into());
    } else {
        lines.push("Named, but neither beside it nor in the game:".into());
        lines.extend(own.nowhere.iter().map(|own| format!("  {own}")));
    }
    lines
}

/// Whether the report names something that will not work, in the mod as a whole or in one object. That
/// line stands there for a good object, too: "  WILL NOT WORK: nothing".
fn has_faults(report: &[String]) -> bool {
    let mut titles = report.iter().filter(|own| own.trim_start().starts_with("WILL NOT WORK"));
    titles.any(|own| !own.ends_with(": nothing"))
}

/// What is said when it lies there: whose files, and what of them is not done.
fn told(game: &Game) -> Vec<String> {
    let mut said = Vec::new();
    for own in game.mods() {
        let laid = own.laid.as_ref().map_or_else(String::new, |own| format!(", laid at {own}"));
        said.push(format!("{}: {} files{laid}", own.title(), own.files.len()));
        if !own.changes.is_empty() {
            said.push(match own.changes.len() {
                1 => "1 list of changes".into(),
                many => format!("{many} lists of changes"),
            });
        }
        said.extend(own.problems.iter().cloned());
    }
    said
}

/// What is laid over which game, and what opens then.
pub struct Chosen {
    which: Which,
    folder: PathBuf,
    with: PathBuf,
    own: Outside,
}

fn other(which: Which) -> Which {
    match which {
        Which::Anno1800 => Which::Anno117,
        Which::Anno117 => Which::Anno1800,
    }
}

/// The number of the game that has the larger share of what it names, by how many files that are and
/// how many of them each game has; the first one when nothing speaks for another.
fn belongs(counts: &[[usize; 2]]) -> usize {
    let mut best = 0;
    for (at, [named, has]) in counts.iter().enumerate().skip(1) {
        let [all, most] = counts[best];
        if has * all.max(1) > most * (*named).max(1) {
            best = at;
        }
    }
    best
}

/// *games*: that which is chosen first.
fn chosen(
    games: &[(Which, PathBuf, Option<Arc<Shelf>>)],
    from: PathBuf,
    is_file: bool,
) -> Result<Chosen, String> {
    let (with, opens) = if is_file {
        let (with, name) = mods::opened(&from)?;
        (with, Some(name))
    } else {
        (from.clone(), None)
    };
    let mut counts = Vec::new();
    for (_, folder, shelf) in games {
        counts.push(match shelf {
            Some(own) => mods::fits(&own.game, &with)?,
            // A game that cannot be read says nothing of it.
            None => Game::open(folder).map_or(Ok([0, 0]), |own| mods::fits(&own, &with))?,
        });
    }
    let (which, folder, _) = games.get(belongs(&counts)).ok_or("no game was found on this PC")?;
    let (which, folder) = (*which, folder.clone());
    let opens = opens.or_else(|| crate::modded::opens(&folder, &with));
    let own = Outside {
        which,
        is_alone: is_file && with == from,
        from,
        opens,
        is_read: false,
        said: Vec::new(),
        brings: 0,
        reached: None,
    };
    Ok(Chosen { which, folder, with, own })
}

impl State {
    /// Whether the object on show is one of a mod.
    pub(super) fn is_modded(&self) -> bool {
        let own = self.object.borrow();
        let own = own.as_ref().filter(|own| own.is_shown && own.file.ends_with(".cfg"));
        let shelf = own.and_then(|own| Some((self.shelf_of(own.which)?, &own.file)));
        shelf.is_some_and(|(shelf, file)| shelf.game.is_modded(file))
    }

    pub(super) fn does_outside(&self, own: Act) {
        match own {
            Act::Beside => return self.asks_beside(),
            Act::Style => return self.compares_style(),
            Act::Copies => return self.copies(&self.style_report()),
            _ => {}
        }
        let Some(which) = self.which.get() else {
            return self.say("Choose the game first that it belongs to".into());
        };
        if self.reads.borrow().contains(&which) {
            return self.say(format!("{} is still being read", is(which)));
        }
        let Some(game) = self.folder_of(which) else { return };
        if own == Act::Back {
            return self.puts_back(which, &game);
        }
        let from = self.outside.borrow().as_ref().and_then(|own| Some(own.from.parent()?.into()));
        let (from, window): (PathBuf, _) = (from.unwrap_or_default(), self.window.get());
        let chosen = match own {
            Act::File => dialog::open_among(window, FILE, &from, &KINDS),
            _ => dialog::folder(window, FOLDER, &from),
        };
        let Some(from) = chosen else { return };
        // A .zip is the folder that was packed.
        let is_file = own == Act::File && !disk::is_zip(&from);
        self.lays_over(which, from, is_file);
    }

    /// Find out to which game it belongs; `hears_chosen` goes on. *which*: the game that is chosen.
    fn lays_over(&self, which: Which, from: PathBuf, is_file: bool) {
        let mut games = Vec::new();
        for own in [which, other(which)] {
            let Some(folder) = self.folder_of(own) else { continue };
            // One with a mod over it would have files that are not the game's.
            let shelf = self.shelf_of(own).filter(|own| own.game.mods().is_empty());
            games.push((own, folder, shelf));
        }
        self.say(format!("Looking at {} …", from.display()));
        let reporter = self.reporter.clone();
        thread::spawn(move || {
            let found = chosen(&games, from, is_file);
            reporter.tell(News::Outside(which, found));
        });
    }

    /// *before*: the game that was chosen when the user asked for it.
    pub(super) fn hears_chosen(&self, before: Which, found: Result<Chosen, String>) {
        let Chosen { which, folder, with, own } = match found {
            Ok(own) => own,
            Err(why) => {
                self.say(String::new());
                return self.tells("It cannot be opened", &why);
            }
        };
        if self.which.get() != Some(before) || self.reads.borrow().contains(&which) {
            return self.say("Another game was chosen meanwhile; open it again".into());
        }
        // Only one game has something over it.
        let last = self.outside.replace(None).filter(|own| own.which != which);
        if let Some(last) = last
            && let Some(game) = self.folder_of(last.which)
        {
            mods::wants(&game, Vec::new());
            self.forgets_game(last.which);
        }
        mods::wants(&folder, vec![with]);
        self.outside.replace(Some(own));
        self.style.take(); // a comparison that still runs writes into the one before
        self.reads_anew(which);
    }

    fn puts_back(&self, which: Which, game: &Path) {
        mods::wants(game, Vec::new());
        self.outside.replace(None);
        self.style.take();
        self.reads_anew(which);
    }

    /// Whether something lies over that game.
    pub(super) fn has_outside(&self, which: Option<Which>) -> bool {
        self.outside.borrow().as_ref().is_some_and(|own| Some(own.which) == which)
    }

    /// The game was read with it: open what was chosen.
    pub(super) fn opens_outside(&self, shelf: &Shelf) {
        let which = shelf.which();
        let (opens, said) = {
            let mut outside = self.outside.borrow_mut();
            let Some(own) = outside.as_mut().filter(|own| own.which == which && !own.is_read)
            else {
                return;
            };
            own.is_read = true;
            own.said = told(&shelf.game);
            own.brings = shelf.game.mods().iter().map(|own| own.files.len()).sum();
            (own.opens.take(), own.said.join(" · "))
        };
        crate::journal::tells(&format!("{FROM}: {said}"));
        let all = mods::wholes(shelf.game.mods());
        // Many mods bring no object and only change those of the game.
        let changed = if all.is_empty() {
            anno_files::touched::touched(&shelf.game).unwrap_or_else(|why| {
                self.tells("What it changes cannot be told", &why);
                Vec::new()
            })
        } else {
            Vec::new()
        };
        let said = match changed.len() {
            0 => said,
            1 => format!("{said} · it changes 1 entry of the game"),
            many => format!("{said} · it changes {many} entries of the game"),
        };
        let Some(file) = opens else {
            self.lists_nowhere();
            return self.say(format!("{said} · nothing in it can be seen: only settings"));
        };
        self.page.set(Page::Assets);
        self.puts(&file, false);
        if !changed.is_empty() {
            self.lists_nowhere();
        }
        self.say(match all.len() {
            0 | 1 => said,
            many => format!("{said} · {many} objects in it"),
        });
    }

    /// The game could not be read with it; whether that was the reason. Then it goes.
    pub(super) fn drops_outside(&self, which: Which, why: &str) -> bool {
        let is_new =
            self.outside.borrow().as_ref().is_some_and(|own| own.which == which && !own.is_read);
        let game = self.folder_of(which).filter(|_| is_new);
        let Some(game) = game else { return false };
        self.tells("It cannot be opened", why);
        self.puts_back(which, &game);
        true
    }

    pub(super) fn hears_reached(&self, which: Which, reached: Reached) {
        if let Some(own) = self.outside.borrow_mut().as_mut().filter(|own| own.which == which) {
            own.reached = Some(Arc::new(reached));
        }
        self.lay_out();
    }

    fn reached(&self) -> Option<(usize, Arc<Reached>)> {
        let outside = self.outside.borrow();
        let own = outside.as_ref()?;
        Some((own.brings, own.reached.clone()?))
    }

    /// The line of the card, for an object that is not the game's.
    pub(super) fn tells_outside(&self, shelf: Option<&Arc<Shelf>>, file: &str) -> Option<String> {
        shelf.filter(|own| own.game.is_modded(file))?;
        let (brings, own) = self.reached()?;
        Some(line(brings, &own))
    }

    /// "Copy the report" has something to copy.
    pub(super) fn has_style(&self) -> bool {
        !self.style_report().is_empty()
    }

    fn style_report(&self) -> String {
        let own = self.style.borrow();
        own.lock().unwrap_or_else(|own| own.into_inner()).clone()
    }

    /// Compare each object of the mod with the game's own buildings, as a job: some seconds each.
    pub(super) fn compares_style(&self) {
        let own = self.outside.borrow().as_ref().map(|own| (own.which, own.from.clone()));
        let own = own.and_then(|(which, from)| Some((self.shelf_of(which)?, from)));
        let Some((shelf, from)) = own else {
            return self.say("Open something from outside the game first".into());
        };
        let kept = Arc::clone(&self.style.borrow());
        self.starts("compare with the style of the game", "", None, move |works| {
            works.cannot_stop();
            let mut lines =
                crate::modded::style(&shelf.game, &from, super::caches::folder().as_deref())?;
            *kept.lock().unwrap_or_else(|own| own.into_inner()) = lines.join("\n");
            let has_problems = has_faults(&lines);
            lines.push(String::new());
            lines.push(CLICKS.into());
            Ok(End { lines, has_problems, ..End::default() })
        });
    }

    /// The files that are nowhere, as the result of a job.
    pub(super) fn lists_nowhere(&self) {
        // Not counted yet: a mod that only changes settings names no file of its own.
        let (brings, own) = self.reached().unwrap_or_default();
        let said = self.outside.borrow().as_ref().map_or_else(Vec::new, |own| own.said.clone());
        let is_alone = self.outside.borrow().as_ref().is_some_and(|own| own.is_alone);
        let which = self.outside.borrow().as_ref().map(|own| own.which);
        let shelf = which.and_then(|which| self.shelf_of(which));
        self.starts("files from outside the game", "", None, move |_| {
            let mut lines = nowhere(brings, &own, &said);
            if is_alone && !own.nowhere.is_empty() {
                lines.extend([String::new(), AROUND.into()]);
            }
            // It reads every file that is changed: seconds, with many mods.
            let mods = shelf.iter().flat_map(|own| own.game.mods());
            // Also a path that was refused, or a file that cannot be read: `said` names them.
            let is_broken = mods.into_iter().any(|own| !own.problems.is_empty());
            let changed =
                shelf.as_ref().map_or_else(Vec::new, |own| crate::modded::changed(&own.game));
            let is_bad = |own: &String| own.starts_with("PROBLEM") || own.starts_with("NOT DONE");
            let has_problems = is_broken || !own.nowhere.is_empty() || changed.iter().any(is_bad);
            let objects = shelf.as_ref().map_or_else(Vec::new, |own| {
                let all = anno_files::touched::touched(&own.game).unwrap_or_default();
                crate::modded::objects(&all, Some(&own.catalogue))
            });
            if !objects.is_empty() {
                lines.extend([String::new(), "The entries of the game that it changes:".into()]);
                lines.extend(objects.into_iter().map(|own| format!("  {own}")));
            }
            if !changed.is_empty() {
                lines.extend([String::new(), "What it changes in the game's lists:".into()]);
                lines.extend(changed.into_iter().map(|own| format!("  {own}")));
            }
            Ok(End { lines, has_problems, ..End::default() })
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_belongs_where_more_of_it_is() {
        // Nothing speaks for one, or as much for both: the one that is chosen.
        assert_eq!([belongs(&[[0, 0], [0, 0]]), belongs(&[[9, 5], [9, 5]])], [0, 0]);
        assert_eq!([belongs(&[[146, 0], [146, 139]]), belongs(&[[146, 139], [146, 2]])], [1, 0]);
        assert_eq!([belongs(&[[0, 0], [4, 1]]), belongs(&[[3, 3]])], [1, 0]);
    }

    #[test]
    fn a_fault_of_one_object_is_a_problem() {
        let has =
            |lines: &[&str]| has_faults(&lines.iter().map(ToString::to_string).collect::<Vec<_>>());
        assert!(!has(&["data/a.cfg", "  WILL NOT WORK: nothing", "  STANDS OUT: 2"]));
        assert!(has(&["  WILL NOT WORK: nothing", "  WILL NOT WORK: 2"]));
        assert!(has(&["WILL NOT WORK, the mod as a whole: 7"]));
    }

    #[test]
    fn the_card_says_what_is_nowhere() {
        let mut own = Reached { own: 109, games: 139, nowhere: vec!["data/a.psd".into(); 7] };
        let told = "From outside the game: 171 files. They name 109 of these, 139 of the game's, ";
        assert_eq!(line(171, &own), format!("{told}7 found nowhere"));
        let said = ["Winery: 109 files".to_owned()];
        assert_eq!(nowhere(171, &own, &said)[1], said[0]);
        assert_eq!(
            nowhere(171, &own, &said).iter().filter(|own| own.contains("data/a.psd")).count(),
            7
        );
        own.nowhere.clear();
        assert_eq!(line(171, &own), format!("{told}0 found nowhere"));
        assert!(nowhere(171, &own, &said).last().unwrap().starts_with("Every file"));
    }
}
