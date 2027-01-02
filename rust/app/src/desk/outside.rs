//! What lies outside the game: a modder's .cfg or folder, laid over the game's own files
//! (`anno_files::mods`), so that it opens as an object of the game does. The card says how many of the
//! files that it names are its own, how many the game's and how many are nowhere.
//! OURS: the games themselves know no such opening.
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use anno_files::disk;
use anno_files::game::{Game, Which};
use anno_files::mods::{self, Reached};
use anno_files::touched::Touched;

use super::job::End;
use super::{News, Page, State, is, status};
use crate::dialog;
use crate::shelf::Shelf;
use crate::wishes::Sees;
use crate::{Told, modded};

const FILE: &str = "Open model or mod (.cfg or .zip)";
const FOLDER: &str = "Open mod folder";
/// File dialog filters.
const KINDS: [(&str, &str); 3] =
    [("Models and mods", "*.cfg;*.zip"), ("Models", "*.cfg"), ("Mod archives", "*.zip")];
/// For a .cfg that was opened alone, some of whose files are nowhere.
const CLICKS: &str = "Double-click a building entry to preview the model.";
const AROUND: &str = "For files outside the model folder, open the full mod using \
                      Mods and external files > Open mod folder…";
/// Keep the existing journal prefix for log readers.
pub const FROM: &str = "From outside the game";

/// What a line of the menu does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    File,
    Folder,
    /// Include the game in the asset list without changing which files are mounted.
    IncludeGame(bool),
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
    preview: Preview,
    /// It is a .cfg that belongs to no mod.
    is_alone: bool,
    /// The game with it was read: a failure from now on is not its own.
    is_read: bool,
    /// The page that asked to open the preview, until another page is selected.
    requested_from: Option<Page>,
    said: Vec<String>,
    /// How many files the mods bring.
    brings: usize,
    reached: Option<Arc<Reached>>,
    report_when_ready: Option<PreviewReport>,
    /// Only the report that took focus automatically should return focus on Close.
    automatic_report: bool,
}

/// A settings change can open an existing asset without supplying any whole models.
/// Keep that choice until the dependency counts arrive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PreviewReport {
    KeepAsset,
    ShowOutput,
}

impl PreviewReport {
    fn for_selection(opens: bool, whole: usize) -> Option<Self> {
        match (opens, whole) {
            (false, _) => Some(Self::ShowOutput),
            (true, 0) => Some(Self::KeepAsset),
            (true, _) => None,
        }
    }

    fn keep_page(self, requested_from: Option<Page>, current: Page) -> bool {
        self == Self::KeepAsset || requested_from.is_none() || current != Page::Assets
    }
}

impl Outside {
    fn should_open(&self, current: Page) -> bool {
        !self.is_read && self.requested_from == Some(current)
    }

    fn ready_for(&self, game: Option<Which>) -> bool {
        self.is_read && Some(self.which) == game
    }
}

/// Only the selected game has this source. A catalogue entry can still belong to the base game.
pub(super) fn source(own: Option<&Outside>, which: Option<Which>) -> Option<(String, String)> {
    let own = own.filter(|own| Some(own.which) == which)?;
    let path = own.from.display().to_string();
    let name = own.from.file_name().unwrap_or(own.from.as_os_str()).to_string_lossy();
    Some((format!("Source · {name}"), path))
}

/// A CLI preview can request a set of overlays without going through the file dialog.
pub(super) fn mounted(shelf: &Shelf) -> Option<(String, String)> {
    shelf.mod_list.as_ref()?;
    let mods = shelf.game.mods();
    let title = match mods {
        [] => "No matching mods".to_string(),
        [one] => one.title(),
        many => format!("{} mods", many.len()),
    };
    let path =
        mods.iter().map(|own| own.folder.display().to_string()).collect::<Vec<_>>().join("\n");
    Some((format!("Source · {title}"), path))
}

/// The preview summary counts references separately from included files.
/// Both numbers: a mod whose .cfg uses only files of the game names none of its own.
fn line(brings: usize, named: &Reached) -> String {
    let (own, games, nowhere) = (named.own, named.games, named.nowhere.len());
    let files = file_count(brings);
    format!("Mod preview · {files} · References: {own} mod, {games} game, {nowhere} missing")
}

fn file_count(count: usize) -> String {
    if count == 1 { "1 file".into() } else { format!("{count} files") }
}

/// The files that are nowhere, by name. *said*: `told`, which the line at the bottom shows only for
/// a few seconds.
fn nowhere(brings: usize, own: &Reached, said: &[String]) -> Vec<String> {
    // A mod that only changes settings has no files and names none.
    if brings == 0 && own.own + own.games + own.nowhere.len() == 0 {
        return said.to_vec();
    }
    let mut lines = vec![line(brings, own)];
    lines.extend(said.iter().cloned());
    lines.push(String::new());
    if own.nowhere.is_empty() {
        lines.push("All referenced files were found.".into());
    } else {
        lines.push("Files missing from the mod and game:".into());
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
        said.push(format!("{}: {}{laid}", own.title(), file_count(own.files.len())));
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

/// What the bar says when it is known which entries the mods change. *opens*: something of them does.
fn summed(said: &str, changed: &[Touched], opens: bool, many: usize) -> String {
    if !opens {
        return format!("{said} · {}", modded::settings(changed));
    }
    let mut said = said.to_owned();
    match changed.len() {
        0 => {}
        1 => said += " · 1 modified game entry",
        many => said += &format!(" · {many} modified game entries"),
    }
    if many > 1 {
        said += &format!(" · {many} assets");
    }
    said
}

/// An explicit CFG wins over the package's first object.
#[derive(Clone, Debug)]
pub(super) struct Preview {
    pub(super) steps: crate::opening_times::ModSteps,
    opens: Option<String>,
    packed: Option<Packed>,
}

/// Keep only the summary needed from a single ZIP. Folder contents can change independently,
/// and a collection can lose members when ordered for a particular game.
#[derive(Clone, Debug)]
struct Packed {
    path: PathBuf,
    folder: PathBuf,
    stamp: (u64, std::time::SystemTime),
    first: Option<String>,
    many: usize,
}

fn stamp(path: &Path) -> Option<(u64, std::time::SystemTime)> {
    let metadata = path.metadata().ok()?;
    Some((metadata.len(), metadata.modified().ok()?))
}

impl Packed {
    fn matches(&self, mounted: &[mods::Mod]) -> bool {
        matches!(mounted, [one] if one.folder == self.folder)
            && stamp(&self.path) == Some(self.stamp)
    }
}

pub(super) struct Opening {
    steps: crate::opening_times::ModSteps,
    pub(super) opens: Option<String>,
    has_area: bool,
    pub(super) many: usize,
}

impl Preview {
    /// Called on the shelf reader. Resolve against the ordered, patched game that will be shown.
    pub(super) fn read(self, game: &Game, touched: &[Touched]) -> Opening {
        let (first, many) = match self.packed.filter(|own| own.matches(game.mods())) {
            Some(own) => (own.first, own.many),
            None => {
                let all = mods::wholes(game.mods());
                (all.first().cloned(), all.len())
            }
        };
        let (opens, has_area) = match self.opens {
            Some(name) => (Some(name), false),
            None => modded::selected(game, touched, || first)
                .map_or((None, false), |(name, area)| (Some(name), area)),
        };
        Opening { opens, has_area, many, steps: self.steps }
    }
}

/// What is laid over which game, and what opens then.
pub struct Chosen {
    which: Which,
    folder: PathBuf,
    with: PathBuf,
    own: Outside,
}

/// The worker can stop between stages. Queued replies use the same flag so a
/// retired read cannot install its shelf or clear a newer read's progress.
#[derive(Clone)]
pub(super) struct Load(pub(super) Which, Arc<AtomicBool>);

impl Load {
    fn new(which: Which) -> Self {
        Self(which, Arc::default())
    }

    pub(super) fn cancelled(&self) -> bool {
        self.1.load(Ordering::Relaxed)
    }

    fn cancel(&self) {
        self.1.store(true, Ordering::Relaxed);
    }
}

/// Only one file probe is active. Shelf reads are independent for each game.
#[derive(Default)]
pub(super) struct Requests {
    serial: Cell<u64>,
    requested_from: Cell<Option<Page>>,
    probe: RefCell<Option<(Load, PathBuf)>>,
    shelves: RefCell<Vec<Load>>,
}

impl Requests {
    pub(super) fn next(&self) -> u64 {
        self.requested_from.take();
        if let Some((worker, _)) = self.probe.take() {
            worker.cancel();
        }
        let next = self.serial.get().wrapping_add(1);
        self.serial.set(next);
        next
    }

    fn current(&self, request: u64) -> bool {
        self.serial.get() == request
    }

    fn begin(&self, which: Which, path: &Path, page: Page) -> (u64, Load) {
        let request = self.next();
        self.requested_from.set(Some(page));
        let worker = Load::new(which);
        self.probe.replace(Some((worker.clone(), path.into())));
        (request, worker)
    }

    pub(super) fn pending(&self, which: Option<Which>) -> Option<(String, String)> {
        let active = self.probe.borrow();
        let (_, path) = active.as_ref().filter(|(load, _)| Some(load.0) == which)?;
        let name = path.file_name().unwrap_or(path.as_os_str()).to_string_lossy();
        Some((format!("Opening · {name}"), path.display().to_string()))
    }

    pub(super) fn probing(&self, which: Option<Which>) -> bool {
        self.probe.borrow().as_ref().is_some_and(|(worker, _)| Some(worker.0) == which)
    }

    fn retire(&self, which: Which) {
        self.shelves.borrow_mut().retain(|worker| {
            if worker.0 == which {
                worker.cancel();
                false
            } else {
                true
            }
        });
    }

    pub(super) fn read(&self, which: Which) -> Load {
        self.retire(which);
        let worker = Load::new(which);
        self.shelves.borrow_mut().push(worker.clone());
        worker
    }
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

/// How much of *with* speaks for that game: the files that it names, and the lists of the game that
/// it changes, which have other names in each game. A mod that only changes settings names no file.
fn speaks(game: &Game, with: &mods::Prepared) -> [usize; 2] {
    let [mut named, mut has] = with.fits(game);
    for change in with.mods().iter().flat_map(|own| &own.changes) {
        named += 1;
        has += usize::from(game.has(&change.name));
    }
    if !game.mods().is_empty() {
        return [named, has];
    }
    with_overrides([named, has], with.mods(), |path| game.has(path))
}

/// A binary replacement may name no other file. Only then check its exact
/// path in the unmodified archive index. Loose files can have inferred paths.
fn with_overrides(
    [mut named, mut has]: [usize; 2],
    package: &[mods::Mod],
    in_base: impl Fn(&str) -> bool,
) -> [usize; 2] {
    if named == 0 {
        for file in package.iter().filter(|own| own.is_whole).flat_map(|own| &own.files) {
            named += 1;
            has += usize::from(in_base(&file.name));
        }
    }
    [named, has]
}

/// *games*: that which is chosen first.
fn chosen(
    games: &[(Which, PathBuf, Option<Arc<Shelf>>)],
    from: PathBuf,
    is_file: bool,
    worker: &Load,
) -> Result<Chosen, String> {
    let mut steps = crate::opening_times::ModSteps::start("match");
    let (with, opens) = if is_file {
        let (with, name) = mods::opened(&from).inspect_err(|_| steps.failed("prepare"))?;
        (with, Some(name))
    } else {
        (from.clone(), None)
    };
    let before = disk::is_zip(&with).then(|| stamp(&with)).flatten();
    let prepared = mods::Prepared::read(&with).inspect_err(|_| steps.failed("prepare"))?;
    steps.mark("prepare", || format!("mods={}", prepared.mods().len()));
    let mut counts = Vec::new();
    for (which, folder, shelf) in games {
        if worker.cancelled() {
            return Err("Mod preview cancelled".into());
        }
        let score = match shelf {
            Some(own) => Some(speaks(&own.game, &prepared)),
            // A game that cannot be read says nothing of it.
            None => Game::open(folder).ok().map(|own| speaks(&own, &prepared)),
        };
        let [named, hits] = score.unwrap_or_default();
        steps.game(*which);
        steps.mark("compare", || {
            format!("ok={} named={named} hits={hits} cached={}", score.is_some(), shelf.is_some())
        });
        counts.push([named, hits]);
    }
    let (which, folder, _) = games
        .get(belongs(&counts))
        .ok_or("no game was found on this PC")
        .inspect_err(|_| steps.failed("compare"))?;
    let (which, folder) = (*which, folder.clone());
    steps.game(which);
    let packed = match (before, prepared.mods()) {
        (Some(stamp), [one]) => {
            let names = prepared.wholes();
            Some(Packed {
                path: with.clone(),
                folder: one.folder.clone(),
                stamp,
                many: names.len(),
                first: names.into_iter().next(),
            })
        }
        _ => None,
    };
    let own = Outside {
        which,
        is_alone: is_file && with == from,
        from,
        preview: Preview { opens, packed, steps },
        is_read: false,
        requested_from: None,
        said: Vec::new(),
        brings: 0,
        reached: None,
        report_when_ready: None,
        automatic_report: false,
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
            Act::IncludeGame(yes) => {
                self.include_game.set(yes);
                self.is_built.set(false);
                return self.lists();
            }
            Act::Beside => return self.asks_beside(),
            Act::Style => return self.compares_style(),
            Act::Copies => return self.copies(&self.style_report()),
            _ => {}
        }
        let Some(which) = self.which.get() else {
            return self.say("Select the target game first.".into());
        };
        let Some(game) = self.folder_of(which) else { return };
        if own == Act::Back {
            let pending = self.outside_request.probing(Some(which));
            self.outside_request.next();
            if !self.has_outside(Some(which)) {
                if pending {
                    self.say("Mod preview cancelled.".into());
                    self.lay_out();
                }
                return;
            }
            if let Some(own) = self.outside.borrow().as_ref() {
                self.page.set(page_after_close(self.page.get(), own.automatic_report));
            }
            return self.puts_back(which, &game);
        }
        if self.reads.borrow().contains(&which) && !self.has_outside(Some(which)) {
            return self.say(format!("{} is still being read", is(which)));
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
        let (request, worker) = self.outside_request.begin(which, &from, self.page.get());
        self.lay_out();
        let reporter = self.reporter.clone();
        thread::spawn(move || {
            let found = chosen(&games, from, is_file, &worker);
            if !worker.cancelled() {
                reporter.tell(News::Outside(which, request, found));
            }
        });
    }

    /// *before*: the game that was chosen when the user asked for it.
    pub(super) fn hears_chosen(&self, before: Which, request: u64, found: Result<Chosen, String>) {
        if !self.outside_request.current(request) || self.which.get() != Some(before) {
            return;
        }
        let requested_from = self.outside_request.requested_from.take();
        self.outside_request.next();
        self.lay_out();
        let Chosen { which, folder, with, mut own } = match found {
            Ok(own) => own,
            Err(why) => {
                self.say(String::new());
                return self.tells("Unable to open mod preview", &why);
            }
        };
        if self.reads.borrow().contains(&which) && !self.has_outside(Some(which)) {
            return self.say("The selected game changed. Reopen the preview.".into());
        }
        // Only one game has something over it.
        let last = self.outside.replace(None).filter(|own| own.which != which);
        if let Some(last) = last
            && let Some(game) = self.folder_of(last.which)
        {
            mods::wants(&game, Vec::new());
            self.retire_preview(last.which);
            self.forgets_game(last.which);
        }
        self.retire_preview(which);
        mods::wants(&folder, vec![with]);
        own.requested_from = requested_from;
        self.outside.replace(Some(own));
        self.style.take(); // a comparison that still runs writes into the one before
        self.reads_anew(which);
    }

    fn retire_preview(&self, which: Which) {
        self.outside_request.retire(which);
        self.reads.borrow_mut().retain(|game| *game != which);
        if self.far.get().is_some_and(|own| own.0 == which) {
            self.far.take();
        }
    }

    pub(super) fn leave_folder(&self, which: Which, game: &Path) {
        self.retire_preview(which);
        mods::wants(game, Vec::new());
        if self.outside.borrow_mut().take_if(|own| own.which == which).is_some() {
            self.style.take();
        }
    }

    fn puts_back(&self, which: Which, game: &Path) {
        self.leave_folder(which, game);
        if self.which.get() == Some(which) {
            self.reads_anew(which);
        } else {
            // Restore the inactive game's base trail without opening it over the current game.
            self.forgets_game(which);
        }
    }

    pub(super) fn stays_on_page(&self) {
        self.outside_request.requested_from.take();
        if let Some(own) = self.outside.borrow_mut().as_mut() {
            own.requested_from = None;
            own.automatic_report = false;
        }
    }

    pub(super) fn replaces_preview_report(&self) {
        if let Some(own) = self.outside.borrow_mut().as_mut() {
            own.automatic_report = false;
        }
    }

    pub(super) fn show_preview(&self, which: Which) -> bool {
        self.outside
            .borrow()
            .as_ref()
            .is_some_and(|own| own.which == which && own.should_open(self.page.get()))
    }

    pub(super) fn can_analyze(&self) -> bool {
        self.outside.borrow().as_ref().is_some_and(|own| {
            own.ready_for(self.which.get()) && self.shelf_of(own.which).is_some()
        })
    }

    /// Whether something lies over that game.
    pub(super) fn has_outside(&self, which: Option<Which>) -> bool {
        self.outside.borrow().as_ref().is_some_and(|own| Some(own.which) == which)
            || which.and_then(|game| self.shelf_of(game)).is_some_and(|s| s.mod_list.is_some())
    }

    /// What the program itself wishes to see, for a while.
    fn wishes_for(&self, own: Sees) {
        let mut now = self.now.get();
        now.wishes.take(own);
        self.now.set(now);
        let _ = self.tell.send(Told::Sees(own));
    }

    /// *file* is opened: the work area that was switched on for the trees of a mod goes, and what
    /// the user had chosen before comes back.
    pub(super) fn ends_area(&self, file: &str) {
        let is_other = |own: &mut (String, [bool; 2])| own.0 != file.to_lowercase();
        let Some((_, [modules, laid])) = self.area_for.borrow_mut().take_if(is_other) else {
            return;
        };
        self.wishes_for(match (modules, laid) {
            (true, _) => Sees::Modules(true),
            (_, true) => Sees::Laid(true),
            _ => Sees::Area(false),
        });
    }

    pub(super) fn preview(&self, which: Which) -> Option<Preview> {
        let outside = self.outside.borrow();
        let own = outside.as_ref().filter(|own| own.which == which && !own.is_read)?;
        Some(own.preview.clone())
    }

    /// A switch during loading must not open an asset over the other game.
    /// Remember the completed scope so a later reload won't repeat the first opening.
    pub(super) fn cache_outside(&self, shelf: &Shelf) -> Option<String> {
        let mut outside = self.outside.borrow_mut();
        let own = outside.as_mut().filter(|own| own.which == shelf.which() && !own.is_read)?;
        own.is_read = true;
        own.said = told(&shelf.game);
        own.brings = shelf.game.mods().iter().map(|own| own.files.len()).sum();
        Some(own.said.join(" · "))
    }

    /// The game was read with it: open what was chosen.
    pub(super) fn opens_outside(&self, shelf: &Arc<Shelf>, opening: Opening) {
        let Opening { opens, has_area, many, steps } = opening;
        let mut steps = steps.worker("ui");
        let Some(said) = self.cache_outside(shelf) else { return };
        crate::journal::tells(&format!("{FROM}: {said}"));
        // Many mods bring no object and only change those of the game.
        let report = PreviewReport::for_selection(opens.is_some(), many);
        if let Some(file) = &opens {
            if has_area {
                self.ends_area(file); // that of a mod before
                let own = self.now.get().wishes;
                if !own.area {
                    let was = [own.modules, own.laid];
                    self.area_for.replace(Some((file.to_lowercase(), was)));
                }
                self.wishes_for(Sees::Area(true));
            }
            self.load_selection(file, false);
        }
        steps.mark("handoff", || format!("model={} whole={many}", opens.is_some()));
        let Some(report) = report else {
            return self.say(summed(&said, &[], true, many));
        };
        let opens = opens.is_some();
        let Some(list) = &shelf.mod_list else { return };
        let changed = list.touched.as_deref().unwrap_or_else(|why| {
            self.tells("Unable to identify mod changes", why);
            &[]
        });
        if !opens && let Some(own) = self.outside.borrow_mut().as_mut() {
            // The messages have a bar of their own, so that it stands in them, too.
            own.said.insert(0, status::sentence(&modded::settings(changed)));
        }
        if !opens || !changed.is_empty() {
            // The shelf reader sends its dependency counts after the shelf. Waiting here would
            // either block the window or produce a report with zero missing files by mistake.
            if shelf.game.mods().is_empty() {
                self.preview_report(report);
            } else if let Some(own) = self.outside.borrow_mut().as_mut() {
                own.report_when_ready = Some(report);
            }
        }
        self.say(summed(&said, changed, opens, many));
    }

    /// The game could not be read with it; whether that was the reason. Then it goes.
    pub(super) fn drops_outside(&self, which: Which, why: &str) -> bool {
        let is_new =
            self.outside.borrow().as_ref().is_some_and(|own| own.which == which && !own.is_read);
        let game = self.folder_of(which).filter(|_| is_new);
        let Some(game) = game else { return false };
        self.puts_back(which, &game);
        self.tells("Unable to open mod preview", why);
        true
    }

    pub(super) fn hears_reached(&self, shelf: &Arc<Shelf>, reached: Reached) {
        let which = shelf.which();
        if !self.shelf_of(which).is_some_and(|own| Arc::ptr_eq(&own, shelf)) {
            return;
        }
        let report = {
            let mut outside = self.outside.borrow_mut();
            let Some(own) = outside.as_mut().filter(|own| own.which == which) else { return };
            own.reached = Some(Arc::new(reached));
            own.report_when_ready.take()
        };
        if let Some(report) = report
            && self.which.get() == Some(which)
        {
            self.preview_report(report);
        }
        self.lay_out();
    }

    fn preview_report(&self, report: PreviewReport) {
        let page = self.page.get();
        // Read this at delivery, since an explicit tab choice can follow the shelf result.
        let from = self.outside.borrow().as_ref().and_then(|own| own.requested_from);
        self.lists_nowhere();
        if report.keep_page(from, page) {
            self.page.set(page);
        } else if self.page.get() == Page::Output
            && let Some(own) = self.outside.borrow_mut().as_mut()
        {
            own.automatic_report = true;
        }
    }

    fn reached(&self) -> Option<(usize, Arc<Reached>)> {
        let outside = self.outside.borrow();
        let own = outside.as_ref().filter(|own| Some(own.which) == self.which.get())?;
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
        self.can_analyze() && !self.style_report().is_empty()
    }

    fn style_report(&self) -> String {
        let own = self.style.borrow();
        own.lock().unwrap_or_else(|own| own.into_inner()).clone()
    }

    /// Compare each object of the mod with the game's own buildings, as a job: some seconds each.
    pub(super) fn compares_style(&self) {
        let own = self
            .outside
            .borrow()
            .as_ref()
            .filter(|own| own.ready_for(self.which.get()))
            .map(|own| (own.which, own.from.clone()));
        let own = own.and_then(|(which, from)| Some((self.shelf_of(which)?, from)));
        let Some((shelf, from)) = own else {
            return self.say("Choose a file or folder in Mods and external files first.".into());
        };
        let kept = Arc::clone(&self.style.borrow());
        self.starts("Analyze mod style", "", None, move |works| {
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
        self.starts("Mod preview", "", None, move |_| {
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
                let Some(list) = &own.mod_list else { return Vec::new() };
                crate::modded::objects(
                    list.touched.as_deref().unwrap_or_default(),
                    Some(&own.catalogue),
                )
            });
            if !objects.is_empty() {
                lines.extend([String::new(), "Modified game entries:".into()]);
                lines.extend(objects.into_iter().map(|own| format!("  {own}")));
            }
            if !changed.is_empty() {
                lines.extend([String::new(), "Modified game lists:".into()]);
                lines.extend(changed.into_iter().map(|own| format!("  {own}")));
            }
            Ok(End { lines, has_problems, ..End::default() })
        });
    }
}

fn page_after_close(current: Page, automatic_report: bool) -> Page {
    if automatic_report && current == Page::Output { Page::Assets } else { current }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_leaves_only_the_automatic_preview_report() {
        assert_eq!(page_after_close(Page::Output, true), Page::Assets);
        assert_eq!(page_after_close(Page::Output, false), Page::Output);
        for page in [Page::Assets, Page::Extract, Page::Tools] {
            assert_eq!(page_after_close(page, true), page);
            assert_eq!(page_after_close(page, false), page);
        }
    }

    #[test]
    fn cancel_a_probe_before_mount_without_retiring_the_current_shelf() {
        for which in [Which::Anno1800, Which::Anno117] {
            let requests = Requests::default();
            let game = requests.read(which);
            let (id, worker) = requests.begin(which, Path::new("first.zip"), Page::Tools);
            assert!(requests.probing(Some(which)));
            assert!(requests.pending(Some(other(which))).is_none());
            let (new_id, new_worker) = requests.begin(which, Path::new("second.zip"), Page::Assets);
            assert!(worker.cancelled() && !requests.current(id));
            assert!(requests.pending(Some(which)).unwrap().0.contains("second.zip"));
            requests.next();
            assert!(new_worker.cancelled() && !requests.current(new_id));
            assert!(!requests.probing(Some(which)) && !game.cancelled());
        }
    }

    #[test]
    fn close_or_replace_retires_queued_shelf_updates_for_one_game_only() {
        for which in [Which::Anno1800, Which::Anno117] {
            let requests = Requests::default();
            let background = requests.read(other(which));
            let first = requests.read(which);
            let queued = [first.clone(), first.clone(), first];
            let replacement = requests.read(which);
            assert!(queued.iter().all(Load::cancelled));
            assert!(!replacement.cancelled() && !background.cancelled());
            requests.retire(which);
            let base = requests.read(which);
            assert!(replacement.cancelled() && !base.cancelled() && !background.cancelled());
        }
    }

    #[test]
    fn new_choices_and_game_switches_retire_old_answers_in_either_order() {
        for which in [Which::Anno1800, Which::Anno117] {
            for reverse in [false, true] {
                let requests = Requests::default();
                let first = requests.next();
                let last = requests.next();
                let replies = if reverse { [last, first] } else { [first, last] };
                assert_eq!(replies.map(|id| requests.current(id)), [reverse, !reverse]);
                for _ in [other(which), which] {
                    requests.next();
                    assert!(!requests.current(last));
                }
                let probe = requests.next();
                requests.next(); // Back
                assert!(!requests.current(probe));
            }
        }
    }

    #[test]
    fn a_packed_summary_needs_the_same_single_mount_and_unchanged_archive() {
        let path = std::env::current_exe().unwrap();
        let one = mods::Mod { folder: path.join("inside"), ..Default::default() };
        let mut packed = Packed {
            folder: one.folder.clone(),
            stamp: stamp(&path).unwrap(),
            path,
            first: Some("data/object.cfg".into()),
            many: 1,
        };
        let same = std::slice::from_ref(&one);
        assert!(packed.matches(same));
        assert!(!packed.matches(&[]));
        assert!(!packed.matches(&[mods::Mod::default()]));
        assert!(!packed.matches(&[one.clone(), one.clone()]));
        packed.stamp.0 += 1;
        assert!(!packed.matches(same));
        packed.stamp.0 -= 1;
        packed.stamp.1 = std::time::UNIX_EPOCH;
        assert!(!packed.matches(same));
    }

    #[test]
    #[ignore = "needs ANNO_GAMES (1800;117) and one Anno 117 mod with its own model in ANNO_MODS"]
    fn preview_opens_a_model_on_the_selected_game() {
        let folders = std::env::var("ANNO_GAMES").unwrap();
        let folders: Vec<_> = folders.split(';').map(PathBuf::from).collect();
        let games = [
            (Which::Anno1800, folders[0].clone(), None),
            (Which::Anno117, folders[1].clone(), None),
        ];
        let from = PathBuf::from(std::env::var_os("ANNO_MODS").unwrap());
        let start = std::time::Instant::now();
        let Chosen { which, folder, with, own } =
            chosen(&games, from, false, &Load::new(Which::Anno117)).unwrap();
        println!("Selection {:?}", start.elapsed());
        assert_eq!(which, Which::Anno117);
        mods::wants(&folder, vec![with]);
        let mut steps = own.preview.steps.worker("shelf");
        let shelf = Shelf::read_told(&folder, &|_, _| (), true, &mut steps).unwrap();
        println!("Shelf {:?}", start.elapsed());
        mods::wants(&folder, Vec::new());
        let list = crate::shelf::ModList::read(&shelf.game, &mut steps);
        let Opening { opens, many, .. } =
            own.preview.read(&shelf.game, list.touched.as_ref().unwrap());
        let first = opens.expect("no model selected");
        println!("Ready {:?}, {many} objects, {first}", start.elapsed());
        assert!(shelf.game.has(&first));
        assert!(shelf.game.is_modded(&first));
        let limits = super::super::filters::Filters::default().limits();
        let rows = super::super::leads::all_in(&shelf, "", &limits, &list.scope);
        assert!(rows.iter().any(|row| row.files.contains(&first)));
        println!("Mod only: {} rows", rows.len());
    }

    #[test]
    fn deferred_report_preserves_changed_asset_and_explicit_page_choices() {
        let changed = PreviewReport::for_selection(true, 0).unwrap();
        assert!(changed.keep_page(Some(Page::Assets), Page::Assets));
        assert!(changed.keep_page(Some(Page::Tools), Page::Assets));
        assert_eq!(PreviewReport::for_selection(true, 1), None);

        let settings = PreviewReport::for_selection(false, 0).unwrap();
        // An explicit Tools → Assets selection clears requested_from via stays_on_page.
        assert!(settings.keep_page(None, Page::Assets));
        assert!(settings.keep_page(Some(Page::Assets), Page::Tools));
        assert!(settings.keep_page(Some(Page::Assets), Page::Extract));
        // With no intervening navigation the report remains the intended result.
        assert!(!settings.keep_page(Some(Page::Tools), Page::Assets));
        assert!(!settings.keep_page(Some(Page::Assets), Page::Assets));
    }

    #[test]
    fn background_preview_failure_restores_only_the_inactive_game_history() {
        use super::super::trail::Trails;
        for inactive in [Which::Anno117, Which::Anno1800] {
            let active = other(inactive);
            let requests = Requests::default();
            let mut trail = Trails::default();
            trail.opens(inactive, "original.cfg");
            trail.counts(inactive);
            trail.change_source(inactive, true);
            let mounting = requests.read(inactive);
            trail.opens(active, "other.cfg");
            trail.counts(active);
            let current = requests.read(active);
            requests.retire(inactive);
            // forgets_game after removing the failed source, without switching games.
            trail.change_source(inactive, false);
            assert!(mounting.cancelled() && !current.cancelled());
            assert_eq!(trail.resume(inactive, |_| true).as_deref(), Some("original.cfg"));
            assert_eq!(trail.resume(active, |_| true), None);
            trail.opens(active, "next.cfg");
            assert_eq!(trail.goes(active, false).as_deref(), Some("other.cfg"));
        }
    }

    #[test]
    fn the_source_names_the_selection_only_for_its_game() {
        for which in [Which::Anno1800, Which::Anno117] {
            for name in ["[Content] Quays", "Quays.zip", "quay.cfg"] {
                let from = Path::new("mods").join(name);
                let path = from.display().to_string();
                let mut own = Outside {
                    which,
                    from,
                    preview: Preview {
                        opens: Some("data/another.cfg".into()),
                        packed: None,
                        steps: Default::default(),
                    },
                    is_alone: false,
                    is_read: true,
                    requested_from: None,
                    said: Vec::new(),
                    brings: 0,
                    reached: None,
                    report_when_ready: None,
                    automatic_report: false,
                };
                assert_eq!(
                    source(Some(&own), Some(which)),
                    Some((format!("Source · {name}"), path))
                );
                assert_eq!(source(Some(&own), Some(other(which))), None);
                assert_eq!(source(Some(&own), None), None);
                assert_eq!(source(None, Some(which)), None);
                assert!(own.ready_for(Some(which)));
                assert!(!own.ready_for(Some(other(which))));
                own.is_read = false;
                assert!(!own.ready_for(Some(which)));
                for start in [Page::Assets, Page::Tools, Page::Extract] {
                    own.requested_from = Some(start);
                    assert!(own.should_open(start));
                    assert_eq!(own.should_open(Page::Tools), start == Page::Tools);
                    assert_eq!(own.should_open(Page::Extract), start == Page::Extract);
                    own.requested_from = None;
                    assert!(!own.should_open(start));
                }
            }
        }
    }

    #[test]
    fn a_mod_of_settings_says_what_it_changes() {
        let one = |name: &str| Touched {
            guid: 7,
            name: name.into(),
            template: String::new(),
            is_new: false,
            files: Vec::new(),
            whose: String::new(),
        };
        let said = summed("Rain: 0 files", &[one("Phase 0")], false, 0);
        assert!(said.starts_with("Rain: 0 files · ") && said.contains("Phase 0"), "{said}");
        assert!(!said.contains("1 modified game entry"), "{said}");
        let trees = [one("Birch"), one("Oak")];
        assert_eq!(summed("Trees", &trees, true, 0), "Trees · 2 modified game entries");
        assert_eq!(summed("Pack", &[], true, 3), "Pack · 3 assets");
    }

    #[test]
    fn exact_replacements_break_only_an_empty_match() {
        let mut package = [mods::Mod {
            is_whole: true,
            files: vec![mods::Own { name: "data/ui/generated/item".into(), path: PathBuf::new() }],
            ..Default::default()
        }];
        let hit = with_overrides([0, 0], &package, |path| path == "data/ui/generated/item");
        let miss = with_overrides([0, 0], &package, |path| path == "data/elsewhere/item");
        assert_eq!([hit, miss], [[1, 1], [1, 0]]);
        assert_eq!(belongs(&[miss, hit]), 1);
        assert_eq!(belongs(&[hit, miss]), 0);
        assert_eq!(belongs(&[hit, hit]), 0);
        assert_eq!(belongs(&[miss, miss]), 0);
        for score in [[1, 0], [1, 1], [4, 3]] {
            assert_eq!(with_overrides(score, &package, |_| panic!("extra scan")), score);
        }
        package[0].is_whole = false;
        assert_eq!(with_overrides([0, 0], &package, |_| panic!("loose path")), [0, 0]);
    }

    /// ANNO_MODS: Anno 117 settings or replacement mods, separated by `;`.
    #[test]
    #[ignore = "needs the games: ANNO_GAMES, and ANNO_MODS"]
    fn a_mod_of_settings_finds_its_game() {
        let folders = std::env::var("ANNO_GAMES").unwrap();
        let games: Vec<_> =
            folders.split(';').map(|own| Game::open(own.as_ref()).unwrap()).collect();
        for own in std::env::var("ANNO_MODS").unwrap().split(';') {
            let prepared = mods::Prepared::read(Path::new(own)).unwrap();
            let counts: Vec<_> = games.iter().map(|game| speaks(game, &prepared)).collect();
            assert_eq!(games[belongs(&counts)].which, Which::Anno117, "{own}: {counts:?}");
            println!("SPEAKS {own}: {counts:?}");
        }
    }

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
        assert_eq!(file_count(1), "1 file");
        let mut own = Reached { own: 109, games: 139, nowhere: vec!["data/a.psd".into(); 7] };
        let told = "Mod preview · 171 files · References: 109 mod, 139 game, ";
        assert_eq!(line(171, &own), format!("{told}7 missing"));
        let said = ["Winery: 109 files".to_owned()];
        assert_eq!(nowhere(171, &own, &said)[1], said[0]);
        assert_eq!(
            nowhere(171, &own, &said).iter().filter(|own| own.contains("data/a.psd")).count(),
            7
        );
        own.nowhere.clear();
        assert_eq!(line(171, &own), format!("{told}0 missing"));
        assert!(nowhere(171, &own, &said).last().unwrap().starts_with("All referenced files"));
        assert_eq!(nowhere(0, &Reached::default(), &said), said);
    }
}
