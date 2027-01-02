//! What the Extract page is set to, and the jobs that it starts: writing files of the game into a
//! folder, and counting how large they are. The page itself: extract_page.rs; the line that tells
//! how far a job is: job.rs. (_build_extract_args, start and _finished in app/anno_rda_gui.py,
//! extract_deps and extract_selected in app/anno_asset_browser.py)
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::ptr::null;
use std::sync::{Arc, Mutex, Once};
use std::time::Duration;

use anno_export::images::Way;
use anno_files::extract::islands::{islands, islands_with_xml};
use anno_files::extract::{
    Choice, Existing, Heard, Order, PROFILES, Pictures, Report, Whole, check, free_on, needs,
    run_told, sizes,
};
use anno_files::game::{Game, Which};
use anno_files::scene::SCENE;

use super::blender::{ADDON_JOB, DRAW, LAUNCH_JOB, LAUNCHED, NOT_READY};
use super::checks::Task;
use super::does::{Does, Page};
use super::export::EXPORT;
use super::fields::Field;
use super::job::{End, Made, Word, Works};
use super::list::thousands;
use super::pictures::{ALPHAS, FORMATS, IMAGES_JOB, KINDS, PAGE_ALPHAS, converts};
use super::popup::Line;
use super::scenes::{objects, short};
use super::{State, WAITS, WAITS_MS, WINDOW_TITLE, ask, command, is, report};
use crate::dialog;
use crate::journal;
use crate::shelf::Shelf;
use crate::system::*;
use crate::tour;

/// What the bottom line says while Blender is being opened, as the Python window does.
const CHECKS_ADDON: &str = "Checking the Anno add-on before opening Blender…";

pub const OWN: usize = 3;
const BLENDER: &str = "blender";
/// What a job for each of the four is called.
const NAMES: [&str; 4] = [
    "extract everything",
    "extract what patches changed",
    "extract everything for Blender",
    "extract my own selection",
];
// Older settings files store these exact strings. Display captions can change independently.
const EXISTING: [&str; 3] =
    ["always (overwrite)", "never (skip existing / resume)", "newer (if archive is newer)"];
pub(super) const EXISTING_LABELS: [&str; EXISTING.len()] =
    ["Overwrite all", "Skip existing", "Replace older files"];
pub(super) const PAGE_ALPHA_LABELS: [&str; PAGE_ALPHAS.len()] = ["Keep", "Separate", "Premultiply"];
const ALPHA_LABELS: [&str; ALPHAS.len()] =
    ["Discard alpha", "Save alpha separately", "Premultiply alpha"];
pub const PICTURES: [(&str, Pictures); 4] = [
    ("Textures: full size", Pictures::Full),
    ("Textures: medium", Pictures::Medium),
    ("Textures: small", Pictures::Small),
    ("Textures: every size", Pictures::Every),
];
/// The switches of "More options", in their order there.
pub const OPENS: usize = 0;
pub const TRIAL: usize = 1;
pub const VERIFIES: usize = 2;
pub const ISLANDS: usize = 3;
pub const DELETES: usize = 4;
pub const LISTS: usize = 5;
pub const MAPS_XML: usize = 6;
/// The textures of an extraction stay as they are.
pub const STAYS: &str = "Keep .dds";
pub(super) const DEPTH: usize = 2; // of the folders whose sizes are told
pub(super) const MOST: usize = 30;
const LISTED: usize = 3000; // files, the last ones
const LONG_JOB: u64 = 10; // seconds; at the end of one the window calls

/// Something of the Extract page, or of a job.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// Start what the page is set to.
    Start,
    /// The entries of the menu, whatever the page is set to.
    Everything,
    Changed,
    ForBlender,
    Own,
    Trial,
    /// The object on show with all that it needs, or just the file that is chosen in the list.
    Object,
    Selected,
    ExportGlb,
    /// Only its pictures, as files for other programs.
    Images,
    /// Whether "Extract" does that.
    OnlyImages(bool),
    DeletesDds,
    /// Of the page Tools.
    Looks(Task),
    ProfileSizes,
    FolderSizes,
    Stop,
    Details,
    /// Open the folder of the last job, and take its line away.
    OpenMade,
    /// Show the file that was saved last, in its folder.
    ShowsSaved,
    Shut,
    Browse,
    OpenFolder,
    Asks(Asked),
    Takes(Asked, usize),
    Switch(usize),
    OnlyChanged,
    /// Add that folder to the selection.
    Adds(usize),
    Clears,
    /// The files on the Output page, or the messages.
    ShowsFiles(bool),
    WrapsLines,
    /// The line for a terminal: of what the page is set to, and of the last extraction.
    Copies,
    CopiesLast,
    ClearsLog,
    SavesLog,
    FindsNext,
}

/// What there is a list of choices for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Asked {
    Existing,
    Profile,
    Pictures,
    Format,
    Alpha,
    /// The same two of the page, for a whole extraction.
    Converts,
    PageAlpha,
}

pub struct Extract {
    pub what: Cell<usize>,
    pub existing: Cell<usize>,
    /// 0: none, then the `PROFILES`.
    pub profile: Cell<usize>,
    pub switches: [Cell<bool>; 7],
    pub only_changed: Cell<bool>,
    pub pictures: Cell<usize>,
    pub shows_files: Cell<bool>,
    pub wraps_lines: Cell<bool>,
    /// "Images only": whether, and numbers among `KINDS` and `ALPHAS`.
    pub only_images: Cell<bool>,
    pub format: Cell<usize>,
    pub alpha: Cell<usize>,
    pub deletes_dds: Cell<bool>,
    /// What a whole extraction makes of its textures: 0: nothing, then the `FORMATS`; and a
    /// number among `PAGE_ALPHAS`.
    pub converts: Cell<usize>,
    pub page_alpha: Cell<usize>,
    /// The last job as a line for a terminal.
    last: RefCell<String>,
    /// The job told something while it ran.
    has_told: Cell<bool>,
}

impl Extract {
    pub fn new() -> Self {
        Self {
            what: Cell::new(0),
            existing: Cell::new(0),
            profile: Cell::new(0),
            switches: std::array::from_fn(|at| Cell::new(at == OPENS)),
            only_changed: Cell::new(false),
            pictures: Cell::new(0),
            shows_files: Cell::new(false),
            wraps_lines: Cell::new(false),
            only_images: Cell::new(false),
            format: Cell::new(0),
            alpha: Cell::new(0),
            deletes_dds: Cell::new(false),
            converts: Cell::new(0),
            page_alpha: Cell::new(0),
            last: RefCell::default(),
            has_told: Cell::new(false),
        }
    }

    pub fn is_on(&self, switch: usize) -> bool {
        self.switches[switch].get()
    }

    /// Whether the files are compared with the game afterwards: what patches changed is no whole
    /// extraction, and a trial run has none.
    pub fn can_verify(&self) -> bool {
        !self.is_on(TRIAL) && self.what.get() != 1
    }

    /// What becomes of the textures; None: they stay.
    pub fn way(&self) -> Option<Way> {
        let kind = FORMATS[self.converts.get().checked_sub(1)?].1;
        let alpha = PAGE_ALPHAS[self.page_alpha.get()].1;
        Some(Way { kind, alpha, deletes_source: self.is_on(DELETES) })
    }

    /// The options in force, for when their card is put away.
    pub fn changed(&self) -> String {
        let format = self.converts.get().checked_sub(1).map(|at| FORMATS[at].0);
        let textures = format!("textures to {}", format.unwrap_or_default());
        let alpha = format!("alpha {}", PAGE_ALPHAS[self.page_alpha.get()].0);
        let converts = format.is_some();
        let names = [
            (self.is_on(TRIAL), "preview only, no files saved"),
            (self.existing.get() == 1, "keeps existing files"),
            (self.existing.get() == 2, "replaces only older files"),
            (converts, textures.as_str()),
            (converts && self.page_alpha.get() > 0, alpha.as_str()),
            (converts && self.is_on(DELETES), "deletes .dds"),
            (self.is_on(ISLANDS) && !self.is_on(MAPS_XML), "unpacks .a7m islands"),
            (self.is_on(ISLANDS) && self.is_on(MAPS_XML), "unpacks .a7m islands with XML"),
            (self.is_on(VERIFIES) && !self.is_on(TRIAL), "verifies files"),
        ];
        let names: Vec<_> = names.into_iter().filter(|own| own.0).map(|own| own.1).collect();
        if names.is_empty() { String::new() } else { format!("Set: {}", names.join(" · ")) }
    }
}

/// The folders that a button adds: those that the archives of the game have.
pub fn folders(which: Option<Which>) -> &'static [(&'static str, &'static str)] {
    match which {
        Some(Which::Anno117) => &[
            ("graphics", "data/base/graphics/"),
            ("config", "data/base/config/"),
            ("shared", "shared/"),
            ("interface", "data/ui/"),
        ],
        Some(Which::Anno1800) => {
            &[("graphics", "data/graphics/"), ("config", "data/config/"), ("interface", "data/ui/")]
        }
        None => &[],
    }
}

/// Where an extraction goes when the user says nothing else.
pub(super) fn usual_folder(which: Which) -> PathBuf {
    let folder = match which {
        Which::Anno1800 => "1800",
        Which::Anno117 => "117",
    };
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default();
    home.join("AnnoRDA").join(folder)
}

/// The deepest folder in *to* that has all of *files* (files or folders of the game); *to* itself
/// when none of them is there.
fn folder_of((to, files): &Made) -> PathBuf {
    let place = |file: &String| {
        // Anno 117 reads data/ where a name begins with shared/.
        let other = file.strip_prefix("shared/").map(|rest| format!("data/{rest}"));
        [Some(file.clone()), other].into_iter().flatten().find_map(|name| {
            let own = name.split('/').fold(to.clone(), |path, part| path.join(part));
            [Some(own.as_path()), own.parent()]
                .into_iter()
                .flatten()
                .find(|own| own.is_dir())
                .map(Path::to_path_buf)
        })
    };
    let common = |one: PathBuf, other: PathBuf| {
        let both = one.components().zip(other.components());
        both.take_while(|own| own.0 == own.1).map(|own| own.0).collect()
    };
    files.iter().filter_map(place).reduce(common).unwrap_or_else(|| to.clone())
}

/// What of the maps is written besides the maps themselves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Inside {
    #[default]
    Nothing,
    /// The files inside.
    Files,
    /// And of two of them the .xml that Blender imports.
    WithXml,
}

/// What is to be written, and what is to be told of it.
#[derive(Debug)]
pub(super) struct Wanted {
    pub order: Order,
    pub verifies: bool,
    pub lists: bool,
    pub way: Option<Way>,
    pub islands: Inside,
    /// Only what these objects or folders need, with these of their textures.
    pub object: Option<(Vec<String>, Pictures)>,
}

/// Runs in the thread of the job.
/// Opens that folder in the Explorer. *window*: for which one; it can be none.
pub(super) fn shows_folder(window: Pointer, folder: &Path) {
    if tour::instead("opens", &folder.display().to_string()) {
        return;
    }
    let (how, folder) = (wide("open"), wide(&folder.display().to_string()));
    // SAFETY: both texts end with 0 and outlive the call.
    unsafe { ShellExecuteW(window, how.as_ptr(), folder.as_ptr(), null(), null(), SHOWN) };
}

pub(super) fn extracts(shelf: &Shelf, own: &Wanted, works: &Works) -> Result<End, String> {
    let Some((roots, pictures)) = &own.object else {
        return writes(shelf, own, &own.order, works);
    };
    let found = needs(&shelf.game, roots, *pictures);
    if found.files.is_empty() {
        return Err(format!("no .cfg belongs to {}", roots.join(" and ")));
    }
    let (many, cfgs) = (found.files.len(), found.cfgs);
    let choice = Choice { files: Some(found.files), ..own.order.choice.clone() };
    let order = Order { to: own.order.to.clone(), choice, ..own.order };
    works.says(format!("dependencies: {} files from {} cfg", thousands(many), thousands(cfgs)));
    let mut end = writes(shelf, own, &order, works)?;
    end.lines.extend(
        found
            .unread
            .iter()
            .map(|(file, why)| format!("{file}: {why}; files that only it names are not included")),
    );
    Ok(end)
}

/// A line of the list of files.
fn row(archive: &str, how: &str, bytes: u64, name: &str) -> String {
    format!("{archive:<20} {how:<6} {:>9}  {name}", report::size(bytes))
}

/// Add each line of *text*, with the time, to the log beside the files.
fn logs(to: &Path, text: &str) -> Result<(), String> {
    let path = to.join("_extract.log");
    let write = || -> std::io::Result<()> {
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(&path)?;
        let row = |own| format!("{}  {own}\n", crate::saved::stamp());
        // At one go: several archives can end at the same moment.
        file.write_all(text.lines().map(row).collect::<String>().as_bytes())
    };
    write().map_err(|why| format!("{}: {why}", path.display()))
}

/// What the log says of an archive that is through: what is in it, and what was written of it.
fn logged(game: &Game, own: &Whole, took: Duration) -> String {
    let entries = game.archives().iter().find(|one| one.name == own.name);
    let entries = entries.map_or(&[][..], |one| &one.entries);
    let live = || entries.iter().filter(|one| !one.is_deleted());
    format!(
        "{}: {} live, {} tombstones, {}; written={} {}, {:.1}s after the start",
        own.name,
        live().count(),
        entries.len() - live().count(),
        report::size(live().map(|one| one.size).sum()),
        own.files,
        report::size(own.bytes),
        took.as_secs_f64()
    )
}

fn writes(shelf: &Shelf, own: &Wanted, order: &Order, works: &Works) -> Result<End, String> {
    let game = &shelf.game;
    let order = &Order { is_recorded: true, ..order.clone() };
    let begins = std::time::Instant::now();
    // Written as the job goes: when the program ends too soon, it tells how far that was. It begins
    // with the first word of how far it is: a folder that is refused, as that of the game, gets none.
    let (has_begun, unlogged) = (Once::new(), Mutex::new(None));
    let log = |text: &str| {
        if !order.is_trial
            && let Err(why) = logs(&order.to, text)
        {
            *unlogged.lock().unwrap_or_else(|own| own.into_inner()) = Some(why);
        }
    };
    let starts = || {
        let (which, to) = (short(shelf.which()), order.to.display());
        let filters = command::filters(&order.choice);
        let line = command::line(&game.folder, own);
        log(&format!("start game={which} out={to} filters={filters}\nstarted with {line}"));
    };
    let goes = |own| {
        has_begun.call_once(starts);
        works.goes(own);
    };
    let heard = |heard: Heard| match heard {
        Heard::File(archive, name, bytes) if own.lists => {
            works.lists(row(archive, "write", bytes, name));
        }
        Heard::File(..) => {}
        Heard::Archive(own) => {
            log(&logged(game, &own, begins.elapsed()));
            works.says(report::archive(&own, order.is_trial));
        }
    };
    works.says(format!("{}  ->  {}", is(shelf.which()), order.to.display()));
    works.says(format!("filters: {}", command::filters(&order.choice)));
    let all: Vec<&str> = game.archive_names().collect();
    let wanted = all.iter().filter(|own| order.choice.wants_archive(own)).count();
    let how = if order.is_trial { "trial, nothing is written" } else { "writing" };
    works.says(format!("archives: {wanted} of {}   mode: {how}\n", all.len()));
    let found = run_told(game, order, &works.stop, goes, heard);
    let counted = match &found {
        Ok(own) => format!(
            "stop written={} deleted={} skipped={} failed={}{}",
            own.written,
            own.deleted,
            own.kept,
            own.failed.len(),
            match (own.gave_up, own.is_stopped) {
                (true, _) => " given up",
                (_, true) => " stopped by the user",
                _ => "",
            }
        ),
        Err(why) => format!("stop {why}"),
    };
    let ends = |end: &str| {
        if has_begun.is_completed() {
            log(&format!("{counted}{end}"));
        }
    };
    let found = found.inspect_err(|_| ends(""))?;
    let (gave_up, was_stopped, has_failed) =
        (found.gave_up, found.is_stopped, !found.failed.is_empty());
    let end = after(shelf, own, order, works, (found, begins));
    ends(&match &end {
        Err(why) => format!(", and what comes after the writing failed: {why}"),
        Ok(own) if own.is_stopped && !was_stopped => {
            " stopped by the user after the writing".into()
        }
        Ok(own) if own.has_problems && !has_failed && !gave_up => {
            " with problems after the writing".into()
        }
        Ok(_) => String::new(),
    });
    let mut end = end?;
    end.lines.extend(unlogged.lock().unwrap_or_else(|own| own.into_inner()).take());
    Ok(end)
}

/// What comes after the files are written: the comparison with the game, the files inside the maps and the pictures.
fn after(
    shelf: &Shelf,
    own: &Wanted,
    order: &Order,
    works: &Works,
    (found, begins): (Report, std::time::Instant),
) -> Result<End, String> {
    let game = &shelf.game;
    let mut lines = vec![String::new()];
    lines.extend(report::extraction(&found, order.is_trial));
    let is_empty = found.written + found.kept + found.deleted + found.failed.len() == 0;
    if is_empty && !found.is_stopped {
        lines.push("No file of the game fits: are the folders and file types right?".into());
    }
    if found.gave_up {
        lines.push(format!("It gave up after {} files that failed", found.failed.len()));
    }
    let named = order.choice.files.iter().flatten();
    let absent: Vec<&String> = named.filter(|own| !game.has(own)).collect();
    lines.extend(absent.iter().map(|own| format!("{own}: the game has no such file")));
    let mut has_problems = !found.failed.is_empty() || !absent.is_empty();
    let mut is_stopped = found.is_stopped;
    let is_whole = order.is_whole();
    if own.verifies && !is_whole {
        lines.push("Not compared with the game: only a part was asked for".into());
    }
    if own.verifies && is_whole && !is_stopped {
        let checked =
            check(game, &order.to, (&order.choice, false), &works.stop, |own| works.goes(own))?;
        lines.extend(report::checked(&checked));
        is_stopped = checked.is_stopped;
        has_problems |= !checked.is_clean() && !is_stopped;
    }
    let mut inside = 0;
    if own.islands != Inside::Nothing && !is_stopped {
        let goes = |own| works.goes(own);
        let found = match own.islands {
            Inside::WithXml => islands_with_xml(game, order, &works.stop, goes)?,
            _ => islands(game, order, &works.stop, goes)?,
        };
        lines.extend(report::islands(&found, order.is_trial));
        inside = found.files;
        has_problems |= !found.failed.is_empty();
        is_stopped = found.is_stopped;
    }
    let mut files = Vec::new();
    if own.lists {
        let how = if order.is_trial { "plan" } else { "write" };
        let row = |(archive, name, bytes): &(String, String, u64)| row(archive, how, *bytes, name);
        let first = found.files.len().saturating_sub(LISTED);
        files = found.files[first..].iter().map(row).collect();
    }
    let done = super::list::thousands(found.written + found.kept);
    let details = format!(" · {done} files · {}", report::size(found.bytes));
    let numbers = command::numbers(game, order, &found, inside, begins.elapsed());
    let mut end =
        End { details, lines, files, has_problems, is_stopped, numbers, ..End::default() };
    // After the check, for which a picture beside a texture would be a difference.
    if let Some(way) = own.way.filter(|_| !end.is_stopped && !order.is_trial) {
        let written: Vec<_> =
            found.files.iter().map(|(archive, name, _)| order.target(archive, name)).collect();
        let all: Vec<&str> = written
            .iter()
            .map(|own| &**own)
            .chain(found.there.iter().map(String::as_str))
            .collect();
        converts(&mut end, &all, &order.to, way, works);
    }
    Ok(end)
}

impl State {
    /// Where files go: what stands in the field, or the folder that is usual for the game.
    pub(super) fn saves_to(&self, which: Which) -> PathBuf {
        let text = self.entries.text(Field::SaveTo);
        if !text.trim().is_empty() {
            return text.trim().into();
        }
        let usual = usual_folder(which);
        self.entries.set(Field::SaveTo, &usual.display().to_string());
        usual
    }

    /// Another game is on show: its own folder, and its own selection.
    pub(super) fn extract_follows(&self, before: Option<Which>, now: Which) {
        let shown = |which| usual_folder(which).display().to_string();
        let to = match before {
            None => self.kept.borrow().get("save to").unwrap_or_default().to_string(),
            Some(before) => {
                self.keeps_selection(before);
                let own = self.entries.text(Field::SaveTo);
                if own.trim().eq_ignore_ascii_case(&shown(before)) { String::new() } else { own }
            }
        };
        let to = if to.trim().is_empty() { shown(now) } else { to };
        self.entries.set(Field::SaveTo, &to);
        self.layers_follow(before);
        for (field, name) in OF_GAME {
            let own = self.kept.borrow().get(&format!("{name} {}", is(now))).map(String::from);
            self.entries.set(field, &own.unwrap_or_default().replace('|', "\n"));
        }
    }

    fn keeps_selection(&self, which: Which) {
        for (field, name) in OF_GAME {
            let own = self.entries.lines(field).join("|");
            self.keeps(&format!("{name} {}", is(which)), &own);
        }
    }

    /// Set the page as it was the last time.
    pub(super) fn reads_extract(&self) {
        let kept = self.kept.borrow();
        let own = &self.extract;
        let known = |name: &str, all: &mut dyn Iterator<Item = &str>| {
            let value = kept.get(name)?.to_string();
            all.enumerate().find(|own| own.1 == value).map(|own| own.0)
        };
        let what = known("extract", &mut NAMES.into_iter());
        own.what.set(what.unwrap_or(0));
        own.existing.set(known("existing files", &mut EXISTING.into_iter()).unwrap_or(0));
        let profile = known("profile", &mut PROFILES.iter().map(|own| own.name));
        own.profile.set(profile.map_or(0, |own| own + 1));
        own.pictures.set(known("textures", &mut PICTURES.iter().map(|own| own.0)).unwrap_or(0));
        for (switch, name) in SWITCHES {
            if let Some(value) = kept.get(name) {
                own.switches[switch].set(value == "on");
            }
        }
        own.only_changed.set(kept.get("only patch changes") == Some("on"));
        own.only_images.set(kept.get("only pictures") == Some("on"));
        own.deletes_dds.set(kept.get("delete the .dds") == Some("on"));
        own.format.set(known("picture format", &mut KINDS.iter().map(|own| own.0)).unwrap_or(0));
        let format = known("convert textures", &mut FORMATS.iter().map(|own| own.0));
        own.converts.set(format.map_or(0, |own| own + 1));
        let alpha = known("alpha of textures", &mut PAGE_ALPHAS.iter().map(|own| own.0));
        own.page_alpha.set(alpha.unwrap_or(0));
        own.alpha.set(known("alpha", &mut ALPHAS.iter().map(|own| own.0)).unwrap_or(0));
        for (field, name) in OF_BOTH {
            self.entries.set(field, kept.get(name).unwrap_or_default());
        }
    }

    pub(super) fn keeps_extract(&self) {
        let own = &self.extract;
        let on = |is_on: bool| if is_on { "on" } else { "off" };
        self.keeps("extract", NAMES[own.what.get()]);
        self.keeps("existing files", EXISTING[own.existing.get()]);
        let profile = own.profile.get().checked_sub(1).map_or("", |at| PROFILES[at].name);
        self.keeps("profile", profile);
        self.keeps("textures", PICTURES[own.pictures.get()].0);
        for (switch, name) in SWITCHES {
            self.keeps(name, on(own.is_on(switch)));
        }
        self.keeps("only patch changes", on(own.only_changed.get()));
        self.keeps("only pictures", on(own.only_images.get()));
        self.keeps("delete the .dds", on(own.deletes_dds.get()));
        self.keeps("picture format", KINDS[own.format.get()].0);
        let format = own.converts.get().checked_sub(1).map_or("", |at| FORMATS[at].0);
        self.keeps("convert textures", format);
        self.keeps("alpha of textures", PAGE_ALPHAS[own.page_alpha.get()].0);
        self.keeps("alpha", ALPHAS[own.alpha.get()].0);
        for (field, name) in OF_BOTH {
            self.keeps(name, self.entries.text(field).trim());
        }
        if let Some(which) = self.which.get() {
            let (to, usual) = (self.entries.text(Field::SaveTo), usual_folder(which));
            let is_usual = to.trim().eq_ignore_ascii_case(&usual.display().to_string());
            self.keeps("save to", if is_usual { "" } else { to.trim() });
            self.keeps_selection(which);
        }
    }

    /// Whether the program may end; a job is stopped for it when the user says so.
    pub(super) fn may_close(&self) -> bool {
        if let Some(name) = self.jobs.name() {
            let text = format!("Closing the app will stop the current job: {name}.");
            let buttons = ["Continue job", "Stop job and exit"];
            if self.chooses("A job is still running", &text, &buttons) != Some(1) {
                return false;
            }
            self.jobs.ends_now();
        }
        self.keeps_extract();
        true
    }

    pub(super) fn chooses(&self, title: &str, text: &str, buttons: &[&str]) -> Option<usize> {
        let look = (self.theme(), &self.own_letters());
        ask::ask(self.window.get(), look, (title, text), buttons)
    }

    pub(super) fn opens_folder(&self, folder: &Path) {
        shows_folder(self.window.get(), folder);
    }

    fn choice(&self, what: usize) -> Choice {
        let profile = |name: &str| PROFILES.iter().find(|own| own.name == name);
        let line = |field| Choice::parts(&self.entries.text(field));
        match what {
            1 => Choice { is_changed_only: true, ..Choice::default() },
            2 => Choice { profiles: profile(BLENDER).into_iter().collect(), ..Choice::default() },
            OWN => Choice {
                profiles: self
                    .extract
                    .profile
                    .get()
                    .checked_sub(1)
                    .map(|at| &PROFILES[at])
                    .into_iter()
                    .collect(),
                folders: self.entries.lines(Field::Folders),
                without: self.entries.lines(Field::LeaveOut),
                types: line(Field::Types),
                without_types: line(Field::LeaveOutTypes),
                archives: line(Field::Archives),
                is_changed_only: self.extract.only_changed.get(),
                files: None,
                ..Choice::default()
            },
            _ => Choice::default(),
        }
    }

    /// The game on show, when it is read and nothing else runs.
    pub(super) fn ready(&self) -> Option<Arc<Shelf>> {
        if self.jobs.runs() {
            self.say("Wait for the current job to finish or press Esc to stop.".into());
            return None;
        }
        let has_game = !self.installs.borrow().is_empty();
        if !has_game {
            let (title, text) =
                ("No game selected", "Choose the installation folder for Anno 117 or Anno 1800.");
            if self.chooses(title, text, &["Choose game folder…", "Cancel"]) == Some(0) {
                self.takes_folder();
            }
            return None;
        }
        let shelf = self.shelf();
        if shelf.is_none() {
            self.say("Game files are not ready yet.".into());
        }
        shelf
    }

    /// Start a job; *line*: what does the same in a terminal, empty: nothing does. Without a folder
    /// that it writes to, it is its messages that count.
    pub(super) fn starts(
        &self,
        name: &str,
        line: &str,
        made: Option<Made>,
        work: impl FnOnce(&Works) -> Result<End, String> + Send + 'static,
    ) {
        if self.jobs.runs() {
            // A second one would take its place, and nothing could stop the first any more.
            return self.say("Wait for the current job to finish or press Esc to stop.".into());
        }
        self.replaces_preview_report();
        self.keeps_extract();
        self.extract.has_told.set(false);
        let head = if line.is_empty() {
            format!("{name}…\n")
        } else {
            self.extract.last.replace(line.into());
            format!("$ {line}\n\n")
        };
        self.entries.set(Field::Messages, &head);
        self.entries.set(Field::Files, "");
        *self.summary.borrow_mut() = String::new();
        // The add-on and Blender leave the user on Tools, as the Python window does; a box tells
        // how it ended.
        let stays = name == ADDON_JOB || name == LAUNCH_JOB;
        if made.is_none() && !stays {
            self.page.set(Page::Output);
        }
        self.jobs.starts(name, made, self.reporter.clone(), work);
        self.jobs.taskbar.begins(self.window.get());
        self.is_called(name);
        self.watches_job();
        let says = if name == LAUNCH_JOB { CHECKS_ADDON } else { "" };
        self.say(says.into());
    }

    /// What the page is set to.
    fn wanted(&self, what: usize, is_trial: bool, to: PathBuf) -> Wanted {
        let own = &self.extract;
        let choice = self.choice(what);
        let is_whole = what != 1 && !choice.is_changed_only;
        Wanted {
            verifies: own.is_on(VERIFIES) && !is_trial && is_whole,
            lists: own.is_on(LISTS),
            way: own.way(),
            islands: match (own.is_on(ISLANDS), own.is_on(MAPS_XML)) {
                (false, _) => Inside::Nothing,
                (true, false) => Inside::Files,
                (true, true) => Inside::WithXml,
            },
            object: None,
            order: Order {
                to,
                choice,
                existing: [Existing::Written, Existing::Kept, Existing::KeptWhenNew]
                    [own.existing.get()],
                removes_deleted: true,
                is_trial,
                is_recorded: true,
                ..Order::default()
            },
        }
    }

    /// What the page is set to, as a line for a terminal; empty while no game is read.
    pub(super) fn command(&self) -> String {
        let Some(shelf) = self.shelf() else { return String::new() };
        let text = self.entries.text(Field::SaveTo);
        let to = match text.trim() {
            "" => usual_folder(shelf.which()),
            own => own.into(),
        };
        let own = &self.extract;
        command::line(&shelf.game.folder, &self.wanted(own.what.get(), own.is_on(TRIAL), to))
    }

    fn copies_command(&self, line: &str) {
        if !line.is_empty() {
            self.copies(line);
        }
        self.say(if line.is_empty() { "no command yet" } else { "command line copied" }.into());
    }

    fn extracts(&self, what: usize, name: &str, is_trial: bool, asks: bool) {
        let Some(shelf) = self.ready() else { return };
        let to = self.saves_to(shelf.which());
        if asks {
            let title = format!("{}{}?", name[..1].to_uppercase(), &name[1..]);
            let drive = to.components().next().map(|own| own.as_os_str().to_string_lossy());
            let free = free_on(&to).zip(drive).map_or(String::new(), |(free, drive)| {
                format!(" Drive {drive} has {} free.", report::size(free))
            });
            let text = format!(
                "A full extraction can take time and use considerable disk space.{free}\n\n\
                 Output folder:\n{}",
                to.display()
            );
            if self.chooses(&title, &text, &["Extract", "Cancel"]) != Some(0) {
                return;
            }
        }
        let own = &self.extract;
        let wanted = self.wanted(what, is_trial, to.clone());
        if tour::is_on() && !is_trial && wanted.order.choice.folders.is_empty() {
            return tour::fails("a tour extracts only folders that it names, not a whole game");
        }
        own.shows_files.set(wanted.lists && !is_trial);
        let leaves_out = own.is_on(VERIFIES) && !is_trial && !wanted.verifies;
        let made = (!is_trial).then_some((to, Vec::new()));
        let line = command::line(&shelf.game.folder, &wanted);
        self.starts(name, &line, made, move |works| {
            if leaves_out {
                let text = "Not verified: that is only done for everything that a choice names\n";
                works.says(text.into());
            }
            extracts(&shelf, &wanted, works)
        });
    }

    /// The object on show with all models and textures that it needs.
    fn extracts_object(&self) {
        let Some(own) = self.object.borrow().clone() else {
            return self.say("Select an asset first.".into());
        };
        if self.ready().is_none() {
            return;
        }
        let Some(shelf) = self.shelf_of(own.which) else { return };
        // An object with what it needs, or the folder that a file lies in.
        let root = |file: String| match file.rsplit_once('/') {
            _ if file.to_lowercase().ends_with(".cfg") => file,
            own => own.map_or("", |own| own.0).to_owned(),
        };
        let mut roots = if own.file == SCENE {
            self.stands().into_iter().map(|own| own.cfg).collect()
        } else {
            vec![root(own.file.clone())]
        };
        let several = self.list.several();
        let is_of_list = several.len() > 1 && several.contains(&own.file);
        if is_of_list {
            roots = several.into_iter().map(root).collect();
        }
        roots.sort();
        roots.dedup();
        let name = if is_of_list && roots.len() > 1 {
            format!("Extract {}?", objects(roots.len()))
        } else if own.file == SCENE {
            format!("Extract the {} of the scene?", objects(roots.len()))
        } else {
            format!("Extract {}?", own.lead.name)
        };
        let mut to = self.saves_to(own.which);
        loop {
            let text = format!(
                "Include required models and textures.\n\nOutput folder:\n{}",
                to.display()
            );
            match self.chooses(&name, &text, &["Extract", "Choose output folder…", "Cancel"]) {
                Some(0) => break,
                Some(1) => self.browses(),
                _ => return,
            }
            to = self.saves_to(own.which);
        }
        let pictures = PICTURES[self.extract.pictures.get()].1;
        let lists = self.extract.is_on(LISTS);
        self.extract.shows_files.set(lists);
        let made = (to.clone(), roots.clone());
        let object = Some((roots, pictures));
        let order = Order { to, removes_deleted: true, ..Order::default() };
        let wanted =
            Wanted { order, verifies: false, lists, way: None, islands: Inside::Nothing, object };
        let line = command::line(&shelf.game.folder, &wanted);
        self.starts(&format!("extract {}", own.lead.name), &line, Some(made), move |works| {
            extracts(&shelf, &wanted, works)
        });
    }

    fn extracts_selected(&self) {
        let picked = self.list.picked();
        if picked.is_empty() {
            return self.say("Select one or more files first".into());
        }
        let Some(shelf) = self.ready() else { return };
        let to = self.saves_to(shelf.which());
        let files: BTreeSet<String> = picked.iter().map(|own| own.to_lowercase()).collect();
        let many = files.len();
        let order = Order {
            to: to.clone(),
            choice: Choice { files: Some(files), ..Choice::default() },
            ..Order::default()
        };
        let lists = self.extract.is_on(LISTS);
        self.extract.shows_files.set(lists);
        let wanted = Wanted {
            order,
            verifies: false,
            lists,
            way: None,
            islands: Inside::Nothing,
            object: None,
        };
        let line = command::line(&shelf.game.folder, &wanted);
        let made = Some((to, picked));
        let work = move |works: &Works| extracts(&shelf, &wanted, works);
        let end = if many == 1 { "" } else { "s" };
        self.starts(&format!("extract {many} selected file{end}"), &line, made, work);
    }

    fn counts(&self, name: &str, question: &str, count: fn(&Shelf) -> Vec<String>) {
        let Some(shelf) = self.ready() else { return };
        self.extract.shows_files.set(false);
        let line = command::asks(question, &shelf.game.folder.display().to_string(), &[]);
        self.starts(name, &line, None, move |works| {
            works.cannot_stop();
            Ok(End { lines: count(&shelf), ..End::default() })
        });
    }

    fn browses(&self) {
        let Some(which) = self.which.get() else { return };
        let from = self.saves_to(which);
        if let Some(own) = dialog::folder(self.window.get(), "Choose output folder", &from) {
            self.entries.set(Field::SaveTo, &own.display().to_string());
            self.keeps_extract();
        }
    }

    /// A job has something to say.
    pub(super) fn hears_job(&self, word: Word) {
        let ended = match word {
            Word::Goes(own, what) => {
                self.jobs.goes(own, what);
                let share = self.jobs.share().into_iter();
                share.for_each(|own| self.jobs.taskbar.goes(self.window.get(), own));
                return self.redraws_bottom();
            }
            Word::Lists(lines) => return self.entries.adds(Field::Files, &lines),
            Word::Says(line) => {
                self.extract.has_told.set(true);
                return self.entries.adds(Field::Messages, &line);
            }
            // A job that could not hear Stop was let go; what it answers later is dropped.
            Word::Ended(number, _) if !self.jobs.is_now(number) => return,
            Word::Ended(_, own) => own,
        };
        let is_good =
            ended.as_ref().is_ok_and(|own| !own.has_problems && !own.is_stopped && !own.stays);
        let is_bad = ended.as_ref().map_or(true, |own| own.has_problems);
        let name = self.jobs.called().unwrap_or_default();
        let (text, took) = self.jobs.ended(&ended);
        if text.is_empty() {
            return; // it was stopped because the program ends
        }
        let addon = (name == ADDON_JOB).then(|| match &ended {
            Ok(own) => ("The Blender add-on is ready", own.lines.join("\n")),
            Err(why) => ("The Blender add-on was not set up", why.clone()),
        });
        // Stopped by the user: the bottom line says so, and nothing is ready.
        let addon = addon.filter(|_| !ended.as_ref().is_ok_and(|own| own.is_stopped));
        let is_export = is_model_export(&name);
        let made = is_export.then(|| match &ended {
            Ok(own) if own.is_stopped => None,
            Ok(own) if !own.tells => None, // the line at the bottom says it
            Ok(own) => Some(("Model exported", own.lines.join("\n"), true)),
            Err(why) => Some(("Model export failed", why.clone(), false)),
        });
        let unopened = ended.as_ref().err().filter(|_| name == LAUNCH_JOB).cloned();
        if name == LAUNCH_JOB {
            // "Checking the Anno add-on…" is over: Python's line at the end, or none.
            let is_open = ended.as_ref().is_ok_and(|own| !own.is_stopped);
            self.say(if is_open { LAUNCHED.into() } else { String::new() });
        }
        let undrawn = ended.as_ref().err().filter(|_| name.starts_with(DRAW)).cloned();
        let own = ended
            .unwrap_or_else(|why| End { lines: vec![format!("error: {why}")], ..End::default() });
        self.is_called("");
        if !own.lines.is_empty() {
            self.entries.adds(Field::Messages, &own.lines.join("\n"));
        }
        if !self.extract.has_told.get() {
            // The first line of an answer says how it is; what came while it ran is read to its end.
            self.entries.shows_begin(Field::Messages);
        }
        self.entries.set(Field::Files, &own.files.join("\n"));
        *self.summary.borrow_mut() = text;
        *self.programs.borrow_mut() = None; // the add-on may be another one now
        let is_picture = own.draws.is_some();
        if let Some((file, picture)) = own.draws {
            self.gets_still(file, picture);
        }
        if is_good && !is_export && !is_picture && self.extract.is_on(OPENS) {
            self.opens_made();
        }
        own.opens.into_iter().for_each(|own| self.opens_folder(&own));
        let is_unseen = took.as_secs() > LONG_JOB && calls(self.window.get());
        self.jobs.taskbar.ends(self.window.get(), is_unseen && is_bad);
        self.lay_out();
        if let Some((title, told)) = addon {
            self.chooses(title, &told, &["Close"]);
        }
        if let Some(why) = unopened {
            self.chooses(unopened_title(&why), &why, &["Close"]);
        }
        if let Some(why) = undrawn {
            let told = format!("{why}\n\nThe asset remains available in the 3D view.");
            self.chooses("Blender rendering failed", &told, &["Close"]);
        }
        if let Some((title, told, has_file)) = made.flatten() {
            let buttons = if has_file { &["Open folder", "Close"][..] } else { &["Close"] };
            if self.chooses(title, told.trim(), buttons) == Some(0) && has_file {
                self.opens_made();
            }
        }
    }

    /// The title of the window names the job; empty: none runs.
    fn is_called(&self, job: &str) {
        let title =
            if job.is_empty() { WINDOW_TITLE.into() } else { format!("{WINDOW_TITLE} — {job}") };
        labels(self.window.get(), &title);
    }

    /// Its line moves while nobody knows how much there is to do.
    pub(super) fn watches_job(&self) {
        let window = self.window.get();
        if self.jobs.waits() {
            rings(window, WAITS, WAITS_MS);
            self.redraws_bottom();
        } else {
            KillTimer(window, WAITS);
        }
    }

    fn redraws_bottom(&self) {
        let whole = self.inside();
        let top = whole.bottom - 2 * self.letters.borrow().high;
        draws_anew(self.window.get(), Some(&Rect { top, ..whole }), false);
    }

    fn opens_made(&self) {
        let folder = self.jobs.made.borrow().as_ref().map(folder_of);
        folder.filter(|own| own.is_dir()).into_iter().for_each(|own| self.opens_folder(&own));
    }

    /// The menu of a choice.
    fn lines_of(&self, asked: Asked) -> Vec<Line> {
        let line = |now: usize| {
            move |(at, text): (usize, &str)| {
                Line::choice(text, at == now, Does::Extract(Act::Takes(asked, at)))
            }
        };
        let own = &self.extract;
        match asked {
            Asked::Existing => {
                EXISTING_LABELS.into_iter().enumerate().map(line(own.existing.get())).collect()
            }
            Asked::Profile => {
                let names = PROFILES.iter().map(|own| (own.name, own.about));
                let row = |(at, (name, about)): (usize, (&'static str, &'static str))| {
                    let about = about.split(':').next().unwrap_or_default();
                    let does = Does::Extract(Act::Takes(asked, at));
                    Line::explained(name, about, at == own.profile.get(), does)
                };
                std::iter::once(("(none)", "")).chain(names).enumerate().map(row).collect()
            }
            Asked::Pictures => {
                let names = PICTURES.iter().map(|own| own.0);
                names.enumerate().map(line(own.pictures.get())).collect()
            }
            Asked::Format => {
                let names = KINDS.iter().map(|own| own.0);
                names.enumerate().map(line(own.format.get())).collect()
            }
            Asked::Converts => {
                let names = std::iter::once(STAYS).chain(FORMATS.iter().map(|own| own.0));
                names.enumerate().map(line(own.converts.get())).collect()
            }
            Asked::PageAlpha => {
                let names = PAGE_ALPHA_LABELS.into_iter();
                names.enumerate().map(line(own.page_alpha.get())).collect()
            }
            Asked::Alpha => {
                let names = ALPHA_LABELS.into_iter();
                names.enumerate().map(line(own.alpha.get())).collect()
            }
        }
    }

    /// "What Extract saves" (_fill_extract_menu).
    pub(super) fn picture_lines(&self) -> Vec<Line> {
        let own = &self.extract;
        let only = own.only_images.get();
        let act = |act| Does::Extract(act);
        let mut lines = vec![
            Line::choice("Asset with models and textures", !only, act(Act::OnlyImages(false))),
            Line::choice("Images only", only, act(Act::OnlyImages(true))),
            Line::Rule,
        ];
        if !only {
            lines.extend(self.lines_of(Asked::Pictures));
            return lines;
        }
        lines.extend(self.lines_of(Asked::Format));
        lines.push(Line::Rule);
        lines.extend(self.lines_of(Asked::Alpha));
        lines.push(Line::Rule);
        let deletes = own.deletes_dds.get();
        let text = "Delete .dds files after conversion";
        lines.push(Line::switch(text, "", deletes, act(Act::DeletesDds)));
        lines
    }

    fn takes_choice(&self, asked: Asked, number: usize) {
        match asked {
            Asked::Existing => self.extract.existing.set(number),
            Asked::Pictures => self.extract.pictures.set(number),
            Asked::Format => self.extract.format.set(number),
            Asked::Alpha => self.extract.alpha.set(number),
            Asked::Converts => self.extract.converts.set(number),
            Asked::PageAlpha => self.extract.page_alpha.set(number),
            Asked::Profile => {
                self.extract.profile.set(number);
                self.extract.what.set(OWN);
            }
        }
    }

    fn clears(&self) {
        self.extract.profile.set(0);
        self.extract.only_changed.set(false);
        let all = OF_GAME.iter().chain(&OF_BOTH);
        all.for_each(|own| self.entries.set(own.0, ""));
    }

    fn adds(&self, number: usize) {
        let Some((_, folder)) = folders(self.which.get()).get(number) else { return };
        let mut lines = self.entries.lines(Field::Folders);
        if !lines.iter().any(|own| own == folder) {
            lines.push((*folder).into());
            self.entries.set(Field::Folders, &lines.join("\n"));
        }
    }

    fn log(&self) -> Field {
        if self.extract.shows_files.get() { Field::Files } else { Field::Messages }
    }

    fn wraps_lines(&self) {
        let wraps = !self.extract.wraps_lines.get();
        self.extract.wraps_lines.set(wraps);
        if let Err(why) = self.entries.wraps(self.window.get(), wraps) {
            self.say(why);
        }
        self.entries.letter(&self.letters.borrow());
        self.entries.paint(self.theme());
    }

    /// Say where a file went, with a button that shows it.
    pub(super) fn saved(&self, what: &str, to: &Path) {
        journal::notes(&format!("{what}: {}", to.display()));
        if !self.jobs.saved(what, to) {
            self.say(format!("{what}: {}", to.display()));
        }
        self.lay_out();
    }

    fn shows_saved(&self) {
        let own = self.jobs.saved.borrow().clone();
        if !own.is_file() {
            self.jobs.shuts();
            return self.say("The file is no longer available.".into());
        }
        let own = own.display().to_string().replace('/', "\\");
        if tour::instead("opens the folder with", &own) {
            return;
        }
        let (how, program) = (wide("open"), wide("explorer.exe"));
        let words = wide(&format!("/select,\"{own}\""));
        let window = self.window.get();
        // SAFETY: all texts end with a 0 and live through the call; null: no folder.
        unsafe {
            ShellExecuteW(window, how.as_ptr(), program.as_ptr(), words.as_ptr(), null(), SHOWN);
        }
    }

    fn saves_log(&self) {
        if self.entries.text(self.log()).trim().is_empty() {
            return self.say("The log is empty".into());
        }
        let which = self.which.get().unwrap_or(Which::Anno117);
        let what = if self.log() == Field::Files { "files" } else { "extract" };
        let reports = journal::beside("reports").filter(|own| std::fs::create_dir_all(own).is_ok());
        let folder = reports.unwrap_or_else(|| usual_folder(which));
        let to = folder.join(format!("{what}-{}.log", short(which)));
        let title = "Save log";
        let Some(to) = dialog::save(self.window.get(), title, &to, "Log files", "log") else {
            return;
        };
        if self.shelves_hold(&to) {
            return self.say("Choose a destination outside the game folder.".into());
        }
        let written = std::fs::write(&to, self.entries.text(self.log()));
        match written {
            Ok(()) => self.saved("Log saved", &to),
            Err(why) => self.tells("The log was not saved", &format!("{}: {why}", to.display())),
        }
    }

    pub(super) fn acts(&self, act: Act) {
        let own = &self.extract;
        match act {
            Act::Start => {
                let (what, is_trial) = (own.what.get(), own.is_on(TRIAL));
                let begins = if is_trial { "trial run · " } else { "" };
                self.extracts(what, &format!("{begins}{}", NAMES[what]), is_trial, false);
            }
            Act::Everything => self.extracts(0, NAMES[0], false, true),
            Act::Changed => self.extracts(1, "patch changes", false, false),
            Act::ForBlender => self.extracts(2, "all Blender object assets", false, false),
            Act::Trial => self.extracts(0, "trial run", true, false),
            Act::Own => {
                own.what.set(OWN);
                self.page.set(Page::Extract);
            }
            Act::Object => self.extracts_object(),
            Act::Selected => self.extracts_selected(),
            Act::ExportGlb => self.exports_object(),
            Act::Images => self.exports_images(),
            Act::OnlyImages(only) => own.only_images.set(only),
            Act::DeletesDds => own.deletes_dds.set(!own.deletes_dds.get()),
            Act::Looks(look) => self.looks(look),
            Act::ProfileSizes => self.counts("profiles", "profiles", |own| {
                report::profiles(is(own.which()), &sizes::of_profiles(&own.game))
            }),
            Act::FolderSizes => self.counts("folder sizes", "sizes", |own| {
                let found = sizes::of_folders(&own.game, &Choice::default(), DEPTH, MOST);
                report::folders((is(own.which()), "everything"), &found, (DEPTH, MOST))
            }),
            Act::Stop => {
                self.jobs.stops();
                if let Some(number) = self.jobs.is_deaf() {
                    let stopped = End { is_stopped: true, ..End::default() };
                    self.hears_job(Word::Ended(number, Ok(stopped)));
                }
            }
            Act::Details => {
                self.stays_on_page();
                self.page.set(Page::Output);
            }
            Act::OpenMade => self.opens_made(),
            Act::ShowsSaved => self.shows_saved(),
            Act::Shut => self.jobs.shuts(),
            Act::Browse => self.browses(),
            Act::OpenFolder => {
                let to = PathBuf::from(self.entries.text(Field::SaveTo).trim());
                if !to.as_os_str().is_empty() && to.is_dir() {
                    self.opens_folder(&to);
                } else {
                    self.say("The first extraction creates the output folder.".into());
                }
            }
            Act::Asks(asked) => {
                self.asks(Does::Extract(act), &self.lines_of(asked));
            }
            Act::Takes(asked, number) => self.takes_choice(asked, number),
            Act::Switch(number) => own.switches[number].set(!own.is_on(number)),
            Act::OnlyChanged => own.only_changed.set(!own.only_changed.get()),
            Act::Adds(number) => self.adds(number),
            Act::Clears => self.clears(),
            Act::ShowsFiles(shows) => own.shows_files.set(shows),
            Act::WrapsLines => self.wraps_lines(),
            Act::Copies => self.copies_command(&self.command()),
            Act::CopiesLast => self.copies_command(&own.last.borrow()),
            Act::ClearsLog => {
                self.entries.set(Field::Messages, "");
                self.entries.set(Field::Files, "");
                self.summary.borrow_mut().clear();
                own.last.borrow_mut().clear();
                self.say(String::new());
            }
            Act::SavesLog => self.saves_log(),
            Act::FindsNext => {
                let what = self.entries.text(Field::Find);
                let what = what.trim();
                match self.entries.finds(self.log(), what) {
                    _ if what.is_empty() => {}
                    Some(line) => self.say(format!("found '{what}' at line {line}")),
                    None => self.say(format!("no match for '{what}' in log")),
                }
            }
        }
        self.lay_out();
    }
}

/// Whether the job of that name writes a model; "export images" begins alike and writes pictures.
fn is_model_export(called: &str) -> bool {
    called != IMAGES_JOB && called.starts_with(EXPORT)
}

/// The box after "Launch Blender" (`finish_setup` and `_popen_blender` in app/anno_rda_gui.py):
/// Blender was not even asked, or it did not come.
fn unopened_title(why: &str) -> &'static str {
    if why.starts_with(NOT_READY) { "Blender was not started" } else { "Blender did not start" }
}

/// The button of the window in the task bar calls until the user comes, when another window is
/// in front.
fn calls(window: Pointer) -> bool {
    #[repr(C)]
    struct Call {
        size: u32,
        window: Pointer,
        how: u32,
        many: u32,
        every: u32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetForegroundWindow() -> Pointer;
        fn FlashWindowEx(own: *const Call) -> i32;
    }
    // SAFETY: the call reads one FLASHWINFO that says its own size and lives through it.
    unsafe {
        let is_unseen = GetForegroundWindow() != window;
        if is_unseen {
            let size = size_of::<Call>() as u32;
            FlashWindowEx(&Call { size, window, how: 0x2 | 0xC, many: 0, every: 0 });
        }
        is_unseen
    }
}

/// The fields of the selection, and their names among what is kept: for each game its own, as a
/// folder of one holds nothing in the other's archives, and the same for both.
const OF_GAME: [(Field, &str); 3] =
    [(Field::Folders, "folders"), (Field::LeaveOut, "left out"), (Field::Archives, "archives")];
const OF_BOTH: [(Field, &str); 2] =
    [(Field::Types, "file types"), (Field::LeaveOutTypes, "file types left out")];
const SWITCHES: [(usize, &str); 7] = [
    (OPENS, "open the folder when done"),
    (TRIAL, "trial run"),
    (VERIFIES, "verify extracted files"),
    (ISLANDS, "unpack islands"),
    (DELETES, "delete .dds after converting"),
    (LISTS, "list every file"),
    (MAPS_XML, "maps as xml"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_labels_keep_the_saved_extraction_choices() {
        use anno_export::images::Alpha;

        assert_eq!(
            EXISTING_LABELS.into_iter().zip(EXISTING).collect::<Vec<_>>(),
            [
                ("Overwrite all", "always (overwrite)"),
                ("Skip existing", "never (skip existing / resume)"),
                ("Replace older files", "newer (if archive is newer)"),
            ]
        );
        assert_eq!(
            PAGE_ALPHA_LABELS.into_iter().zip(PAGE_ALPHAS).collect::<Vec<_>>(),
            [
                ("Keep", ("none", Alpha::Kept)),
                ("Separate", ("separate", Alpha::Apart)),
                ("Premultiply", ("premultiply", Alpha::MultipliedIn)),
            ]
        );
        assert_eq!(
            ALPHA_LABELS.into_iter().zip(ALPHAS).collect::<Vec<_>>(),
            [
                ("Discard alpha", ("Leave alpha out", Alpha::LeftOut)),
                ("Save alpha separately", ("Alpha as a file of its own", Alpha::Apart)),
                ("Premultiply alpha", ("Alpha multiplied in", Alpha::MultipliedIn)),
            ]
        );
    }

    #[test]
    fn the_folder_that_opens_is_that_of_the_object() {
        let to = std::env::temp_dir().join(format!("anno-made-{}", std::process::id()));
        std::fs::create_dir_all(to.join("data/a/b")).unwrap();
        std::fs::create_dir_all(to.join("data/a/c")).unwrap();
        let of = |files: &[&str]| {
            folder_of(&(to.clone(), files.iter().map(|own| (*own).into()).collect()))
        };
        assert_eq!(of(&["data/a/b/x.cfg"]), to.join("data/a/b"));
        assert_eq!(of(&["shared/a/b"]), to.join("data/a/b"));
        assert_eq!(of(&["data/a/b", "data/a/c/y"]), to.join("data/a"));
        assert_eq!(of(&[]), to);
        std::fs::remove_dir_all(to).unwrap();
    }

    #[test]
    fn a_job_ends_with_the_box_of_its_name() {
        assert!(is_model_export("export heavy_06"));
        assert!(!is_model_export(IMAGES_JOB));
        assert!(!is_model_export("extract heavy_06"));
        assert_eq!(unopened_title(&format!("{NOT_READY}no disk")), "Blender was not started");
        assert_eq!(unopened_title("no such file"), "Blender did not start");
    }

    #[test]
    fn options_that_are_put_away_are_named() {
        let own = Extract::new();
        assert_eq!(own.changed(), "");
        own.existing.set(1);
        own.switches[VERIFIES].set(true);
        assert_eq!(own.changed(), "Set: keeps existing files · verifies files");
        own.switches[TRIAL].set(true);
        assert_eq!(own.changed(), "Set: preview only, no files saved · keeps existing files");
        own.switches[TRIAL].set(false);
        own.converts.set(2);
        own.page_alpha.set(1);
        let told = "Set: keeps existing files · textures to tga · alpha separate · verifies files";
        assert_eq!(own.changed(), told);
        own.switches[ISLANDS].set(true);
        assert!(own.changed().contains(" · unpacks .a7m islands · "));
        own.switches[MAPS_XML].set(true);
        assert!(own.changed().contains(" · unpacks .a7m islands with XML · "));
        own.switches[ISLANDS].set(false);
        assert_eq!(own.changed(), told);
    }
}
