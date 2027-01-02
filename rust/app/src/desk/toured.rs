//! The steps of a tour (tour.rs) through the window, and what each of them changed there.
//!
//!     do <command> [@ <menu>]       a command of the menus, by the name that it has there
//!     press <text> [#<number>]      a button, switch or link of the page; the second one: #2
//!     row <number> [menu]           a click on that row of the list that is to be seen; its menu
//!     slide <number> <0 to 1>       pulls the slider of that number, from the top left, to there
//!     light <number> <0 to 1 or twice>   a click on that slider of the Light settings, or two
//!     panel tells | press <box or button> | write <number> <text>    in the Light settings
//!     click <across> <down> [twice, right, over or shift]   in the 3D picture, 0 to 1 of its size
//!     card <text>                   a click on that line of the card in the exploded view
//!     sweep <across> <down> <across> <down>   there too, with Shift and the left button down
//!     arrange [press <text> | <row> <x or z> <metres>]   in Arrange scene; tells its rows
//!     choose <line>                 a line of the menu that was told last
//!     each <menu>                   every command of that menu; "each all": of all menus
//!     each part, each line          every button of the page; every line of the menu told last
//!     skip <name>; <name>           these are left out by "each"
//!     game 117 | 1800               open <file of the game>
//!     search <text>                 write <field> <text>
//!     filter <Folder, Types or Archive> <text>   types it there, and Enter
//!     said <text>                   a double click on the line of the messages with that text
//!     reads <field>                 what stands in that field, a line each
//!     key [ctrl+][alt+][shift+]<name>
//!     sign <number>                 a click on the sign before the thing in that row of the list
//!     pull <row> <row>              from the one to the other with the button down
//!     jitter <row>                  press at its top, move up one pixel and release
//!     wheel <picture or list> <notches>   turns the wheel there; tells the first row of the list
//!     answer <button or path>       what the next question gets
//!     wait <seconds>                before the next step
//!     timeout <seconds>             allow 1..3600 whole seconds for the next step only
//!                                   (default 120; put after any answer or stop steps)
//!     stop <seconds>                presses Stop so long after the next job has begun
//!     tells                         all that is to be seen
//!     picture <name>                saves the picture
//!     firsts <folder>               from now on: the first pictures of each object that is opened,
//!                                   as they go to the screen; without a folder: no more
//!     look <file.png>               every open window as a picture: file.png, file_2.png ...
//!     size <wide> <high>            makes the window that large
//!     shut                          shuts the other windows of the program
//!
//! After a step it waits until nothing loads or works, and tells what is another one than before.
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::PathBuf;
use std::ptr::null_mut;
use std::time::{Duration, Instant};

use super::does::Does;
use super::fields::Field;
use super::part::{Kind, Part, inner};
use super::popup::Line;
use super::seen;
use super::{ALT, CONTROL, SHIFT, State, has_model, hint, is};
use crate::system::*;
use crate::tour::{self, fails, tells};
use crate::{Event, Told};

pub const TOUR: usize = 86; // the number of its timer
const TICK_MS: u32 = 50;
const QUIET: u32 = 5; // so many of them without news: the step is done
const MOST: Duration = Duration::from_secs(120);
const LONGEST: u64 = 3600;
const MOST_LINES: usize = 40;
const KEYS: [(&str, usize); 22] = [
    ("esc", 0x1B),
    ("enter", 0x0D),
    ("space", 0x20),
    ("tab", 0x09),
    ("back", 0x08),
    ("delete", 0x2E),
    ("left", 0x25),
    ("up", 0x26),
    ("right", 0x27),
    ("down", 0x28),
    ("home", 0x24),
    ("end", 0x23),
    ("pageup", 0x21),
    ("pagedown", 0x22),
    ("+", 0xBB),
    ("-", 0xBD),
    (",", 0xBC),
    (".", 0xBE),
    ("/", 0xBF),
    ("menu", 0x5D),
    ("[", 0xDB),
    ("]", 0xDD),
];

#[link(name = "user32")]
unsafe extern "system" {
    fn SetKeyboardState(all: *const [u8; 256]) -> i32;
    fn EnumThreadWindows(
        thread: u32,
        each: unsafe extern "system" fn(Pointer, isize) -> i32,
        own: isize,
    ) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    safe fn GetCurrentThreadId() -> u32;
}

/// What is to be seen at one moment.
#[derive(Clone, Default)]
struct Stand {
    facts: BTreeMap<String, String>,
    parts: Vec<String>,
}

#[derive(Default)]
pub struct Toured {
    /// So long nothing came.
    quiet: Cell<u32>,
    rests: Cell<u32>,
    begun: Cell<Option<Instant>>,
    timeout: Cell<Option<Duration>>,
    next_timeout: Cell<Option<Duration>>,
    before: RefCell<Stand>,
    menu: RefCell<Vec<(String, Does)>>,
    skipped: RefCell<BTreeSet<String>>,
    /// The small picture was asked for.
    is_asked: Cell<bool>,
    /// "stop": so long after the next job began Stop is pressed, and since when that job runs.
    stops_after: Cell<Option<Duration>>,
    job_since: Cell<Option<Instant>>,
}

impl Toured {
    fn allow_next(&self, value: &str) -> bool {
        let seconds = value.parse::<u64>().ok().filter(|n| (1..=LONGEST).contains(n));
        self.next_timeout.set(seconds.map(Duration::from_secs));
        seconds.is_some()
    }

    fn begin_step(&self) {
        self.timeout.set(self.next_timeout.take());
        self.begun.set(None);
    }

    fn overdue(&self, elapsed: Duration) -> bool {
        // A "wait" may take its own time on top; its ticks come late when the computer is busy.
        let rest = Duration::from_millis(u64::from(self.rests.get()) * 2 * u64::from(TICK_MS));
        elapsed > self.timeout.get().unwrap_or(MOST) + rest
    }
}

fn kind(own: Kind) -> &'static str {
    match own {
        Kind::Fill(_) => "",
        Kind::Label(..) => "text",
        Kind::Button | Kind::Accent => "button",
        Kind::Open => "button, open",
        Kind::Segment(true) => "one of several, on",
        Kind::Segment(false) => "one of several",
        Kind::Flat(_) => "word",
        Kind::Choice => "choice",
        Kind::Field => "field",
        Kind::Check(true) => "switch, on",
        Kind::Check(false) => "switch, off",
        Kind::Radio(true) => "choice, on",
        Kind::Radio(false) => "choice, off",
        Kind::Link(..) => "link",
        Kind::Pick(true) => "icon, open",
        Kind::Pick(false) => "icon",
        Kind::Tile => "tile",
        Kind::Card => "card",
        Kind::Position(_) => "line",
        Kind::Slider(_) => "slider",
    }
}

/// A part in one line; "": it is only a colour, or changes by itself.
pub(super) fn told(own: &Part) -> String {
    let goes = [Does::Time, Does::Goto, Does::Heard, Does::HeardTime];
    if matches!(own.kind, Kind::Fill(_)) || own.does.is_some_and(|own| goes.contains(&own)) {
        return String::new();
    }
    let share = match own.kind {
        Kind::Position(share) | Kind::Slider(share) => format!(" at {share:.2}"),
        _ => String::new(),
    };
    let is_grey = own.does.is_some() && !own.is_used();
    let grey = if is_grey { " (grey)" } else { "" };
    format!("[{}{share}] {}{grey}", kind(own.kind), own.text)
}

/// The lines of a menu, and what each does that can be used.
fn lines(all: &[Line], deep: usize, own: &mut Vec<(String, Does)>, told: &mut Vec<String>) {
    let before = "  ".repeat(deep);
    for line in all {
        match line {
            Line::Rule => told.push(format!("{before}--")),
            Line::Inside(text, inside) => {
                told.push(format!("{before}{text} >"));
                lines(inside, deep + 1, own, told);
            }
            Line::Does { text, key, mark, does, .. } => {
                let is_grey = matches!(does, Does::NotNow);
                let grey = if is_grey { " (grey)" } else { "" };
                let key = if key.is_empty() { String::new() } else { format!("  <{key}>") };
                told.push(format!("{before}{mark}{text}{key}{grey}"));
                if !is_grey {
                    own.push((text.clone(), *does));
                }
            }
        }
    }
}

/// The marks of the menus: which switch is on, and which one of several is chosen.
fn marks(place: &str, all: &[Line], found: &mut BTreeMap<String, String>) {
    for line in all {
        match line {
            Line::Rule => {}
            Line::Inside(text, inside) => marks(text, inside, found),
            Line::Does { text, mark, .. } => {
                let own = if mark.is_empty() { "off" } else { "on" };
                found.insert(format!("{text} @ {place}"), own.into());
            }
        }
    }
}

/// The windows of this program that are open, and their class and title.
fn windows() -> (Vec<Pointer>, Vec<String>) {
    /// # Safety
    /// *own* is the address of those two lists, and nobody else uses them meanwhile.
    unsafe extern "system" fn each(window: Pointer, own: isize) -> i32 {
        let own = own as *mut (Vec<Pointer>, Vec<String>);
        // SAFETY: that is asked above.
        let own = unsafe { &mut *own };
        if is_seen(window) {
            own.0.push(window);
            let title = String::from_utf16_lossy(&letters_in(window));
            own.1.push(format!("{} {title}", class_of(window)));
        }
        1
    }
    let mut found = (Vec::new(), Vec::new());
    // SAFETY: `each` gets the address of the two lists, which live until the call has told all
    // windows.
    unsafe { EnumThreadWindows(GetCurrentThreadId(), each, &raw mut found as isize) };
    found.1.sort();
    found
}

/// The key with that name, and which of Ctrl, Alt and Shift are held with it.
fn key(name: &str) -> Option<(usize, [bool; 3])> {
    let (mut name, mut held) = (name.to_lowercase(), [false; 3]);
    for (at, own) in ["ctrl+", "alt+", "shift+"].iter().enumerate() {
        if let Some(rest) = name.strip_prefix(own).filter(|own| !own.is_empty()) {
            (held[at], name) = (true, rest.to_string());
        }
    }
    let known = KEYS.iter().find(|own| own.0 == name).map(|own| own.1);
    let number = name.strip_prefix('f').and_then(|own| own.parse::<usize>().ok());
    let letter = || name.chars().next().filter(|own| own.is_ascii_alphanumeric());
    let single = || letter().filter(|_| name.len() == 1).map(|own| own.to_ascii_uppercase());
    let code = known.or(number.map(|own| 0x6F + own)).or_else(|| single().map(|own| own as usize));
    code.map(|own| (own, held))
}

fn small() -> PathBuf {
    std::env::temp_dir().join(format!("anno-tour-{}.png", std::process::id()))
}

impl Toured {
    /// Something was told to the window.
    pub fn hears(&self) {
        self.quiet.set(0);
    }
}

/// "Palace Wing*" is each that begins so: a number that changes can stand behind it.
fn is_called(own: &str, asked: &str) -> bool {
    asked.strip_suffix('*').map_or(own == asked, |begins| own.starts_with(begins))
}

// Stored tours address menu items by their displayed text. Resolve the earlier
// names only on input, keeping menu listings and recorded actions current.
const MENU_NAMES: &[(&str, &str)] = &[
    ("Find anything…", "Search assets and commands…"),
    ("Open from outside the game", "Mods and external files"),
    ("A file…", "Open model or mod…"),
    ("A folder…", "Open mod folder…"),
    ("Stand it beside the game's", "Preview with similar buildings"),
    ("Compare its style with the game's", "Analyze mod style"),
    ("Copy the report", "Copy comparison report"),
    ("Back to the game as it is", "Close mod preview"),
    ("Extract everything", "Extract all files"),
    ("Extract what patches changed", "Extract files changed by patches"),
    ("Extract everything for Blender", "Extract all Blender assets"),
    ("My own selection…", "Custom extraction…"),
    ("Trial run", "Preview extraction"),
    ("Check the game files", "Verify game files"),
    ("Check an extraction…", "Verify extracted files…"),
    ("Patched files…", "Save patch report…"),
    ("Check the object in Blender", "Check model in Blender"),
    ("Load order", "View archive load order"),
    ("Profile sizes", "View profile sizes"),
    ("Audit descriptor chains", "Audit archive descriptors"),
    ("Games and programs", "Games and tools"),
    ("Find installed games again", "Rescan for games"),
    ("A random show for each object I open", "Play a random show when opening an asset"),
    ("Extractions and checks", "View extraction and verification log"),
    ("Everything (debug log)", "Open debug log"),
    ("The last opened object", "Open last asset log"),
    ("Folder of all objects opened", "Open asset logs folder"),
    ("Read the manual", "Open user manual"),
    ("Test the app", "Run app diagnostics"),
    ("Write a report", "Save diagnostic report"),
    ("Download the newest version", "View releases on GitHub"),
    ("Open file (.cfg or .zip)…", "Open model or mod…"),
    ("Show beside game buildings", "Preview with similar buildings"),
    ("Compare style with base game", "Analyze mod style"),
    ("Extract and check", "Extraction and verification"),
    ("Folder sizes", "View folder sizes"),
    ("Archive load order", "View archive load order"),
    ("Extraction profile sizes", "View profile sizes"),
    ("Random show on open", "Play a random show when opening an asset"),
    ("Reset window position", "Reset window size and position"),
    ("Extraction and check log", "View extraction and verification log"),
    ("Warnings and errors", "Open warnings and errors log"),
    ("Debug log", "Open debug log"),
    ("Last object log", "Open last asset log"),
    ("User manual", "Open user manual"),
    ("Run diagnostics", "Run app diagnostics"),
    ("Check for updates…", "Check for updates"),
    ("Search objects and commands…", "Search assets and commands…"),
    ("Open object logs folder", "Open asset logs folder"),
];

const PAGE_NAMES: &[(&str, &str)] = &[
    ("Check", "Verify"),
    ("Check…", "Verify…"),
    ("Test", "Run"),
    ("Write", "Save"),
    ("Open last object trace", "Open last asset log"),
    ("Look again", "Rescan tools"),
    (
        "Also read sample files when checking the game files",
        "Read sample files during verification",
    ),
    ("In patches", "Find patch changes"),
    ("Everything", "All files"),
    ("Only what patches changed", "Files changed by patches"),
    ("Everything for Blender", "All Blender assets"),
    ("My own selection", "Custom extraction"),
    ("Delete .dds after converting", "Delete .dds files after conversion"),
    ("List every file in the log", "Log every file"),
    ("Start trial run", "Preview extraction"),
    ("Only patch changes", "Changed files only"),
    ("Show in Assets", "Find in Assets"),
];

const VIEWER_NAMES: &[(&str, &str)] = &[
    ("Lay out its modules", "Edit module layout"),
    ("As I laid it out", "Use custom layout"),
    ("Previous object", "Back"),
    ("Previous asset", "Back"),
    ("Next object", "Forward"),
    ("Next asset", "Forward"),
    ("Compare with another…", "Compare assets…"),
    ("Still picture (Blender)", "Render still in Blender"),
    ("What Extract saves", "Extraction options"),
    ("Show one model", "Isolate model"),
    ("The game's kit of its region", "Shared regional files"),
    ("Buildings that use this file", "Buildings using this file"),
    ("Debug report", "Asset diagnostics"),
    ("List props inside props too", "Include nested props"),
    ("Blueprints of the game", "Construction"),
    ("Take apart", "Destruction"),
    ("Camera", "Camera moves"),
    ("Film camera in the effects", "Use cinematic camera for shows"),
    ("In-game look", "Lighting profile A"),
    ("Game materials", "Lighting profile A"),
    ("Plain materials", "Lighting profile B"),
    ("Game day", "Day"),
    ("Daylight", "Day"),
    ("Game dawn", "Dawn"),
    ("Game dusk", "Dusk"),
    ("Game night", "Night"),
    ("Nighttime", "Night"),
    ("Light settings…", "Lighting settings…"),
    ("Fix Sun Position", "Lock sun position"),
    ("With electricity (Anno 1800)", "Electricity (Anno 1800)"),
    ("Edge smoothing", "Anti-aliasing"),
    ("Zoom to it", "Zoom to selected part"),
    ("Hide it", "Hide selected part"),
    ("Show only it", "Isolate selected part"),
    ("Copy picture", "Copy image"),
    ("Save picture (PNG)", "Save image as PNG"),
    ("As in the game", "Game grid"),
    ("As in Anno 117, slanted", "Angled grid (Anno 117)"),
    ("Quiet", "Subtle grid"),
    ("Clear", "High-contrast grid"),
    ("Speed", "Playback speed"),
    ("One frame back", "Previous frame"),
    ("One frame on", "Next frame"),
    ("Ground of its region", "Regional terrain"),
    ("Use another island's ground", "Switch island terrain"),
    ("Ground height", "Ground height slider"),
    ("Exploded view shows", "Exploded view options"),
    ("Names and lines", "Part labels and guides"),
    ("Facts", "Part details"),
    ("Film camera", "Cinematic camera"),
    ("Parts tree", "Part hierarchy"),
    ("Slicing plane and round hole", "Section cut and circular cutout"),
    ("Zoom to the selected part", "Zoom to selected part"),
    ("Hide the selected part", "Hide selected part"),
    ("Show only the selected part", "Isolate selected part"),
    ("Front and back of surfaces", "Highlight front and back faces"),
    ("Walls seen from inside", "Interior walls"),
    ("Times over the picture", "Frame timing overlay"),
    ("Find what slows it down", "Identify performance bottlenecks"),
    ("Extract the object", "Extract asset"),
    ("Extract only the selected files", "Extract selected files"),
    ("Use this folder on the Extract page", "Use folder for extraction"),
    ("Assemble", "Assembly"),
    ("Build on one ground", "Build mode"),
    ("Leave it", "Cancel move"),
    ("Put them away", "Cancel group"),
    ("Put it away", "Cancel placement"),
    ("Turn (R)", "Rotate (R)"),
    ("Next one (V)", "Next variant (V)"),
    ("Show this chain on the ground", "Preview chain in 3D"),
    ("Take all away", "Clear layout"),
    ("The day goes on by itself", "Advance time of day"),
    ("Light stays in place when the view turns", "Lock studio lighting to the scene"),
    ("The object's own lamps", "Asset lights"),
    ("The game's own light", "Game lighting"),
    ("Background", "Background opacity"),
    ("Sounds of what does not happen here", "Other event sounds"),
    ("Play sounds", "Enable sound"),
    ("Play once", "Preview sound"),
    ("Sharpness of its pictures", "Texture sharpness"),
    ("Brightness beside the game's", "Brightness vs. game assets"),
    ("Show", "Show scene"),
    ("Arrange…", "Arrange scene…"),
    ("Save…", "Save scene…"),
    ("Load…", "Load scene…"),
    ("Clear", "Clear scene"),
    ("Still picture", "Blender render"),
    ("Live 3D", "3D"),
    ("Live 3D", "3D (effects)"),
    ("More ▾", "Asset ▾"),
    ("Light ▾", "Lighting ▾"),
    ("Show ▾", "Shows ▾"),
    ("Turn", "Spin"),
    ("ORIGINAL ⇄ Edited", "Original ⇄ Edited"),
    ("As a ruin", "Ruined"),
    ("This object", "Asset"),
    ("Light", "Lighting"),
    ("All asset files", "Common files"),
    ("Textures (.dds, .png…)", "Textures"),
    ("STYLE", "Analyze mod style"),
    ("3D Models (.rdm)", "3D models (.rdm)"),
    ("Config / Text", "Config and text"),
    ("Everything (*)", "All files (*)"),
    ("The game's kit", "Shared regional files"),
    ("Find in the list", "Find in asset list"),
    ("Check for missing Blender files…", "Missing Blender files…"),
    ("Audit archive descriptors", "Audit descriptors"),
    ("Audit descriptor chains", "Audit descriptors"),
    ("Compare with index", "Check index"),
    ("Show", "Shows"),
    ("More", "Asset"),
    ("Order", "Load order"),
    ("Profiles", "Profile sizes"),
    ("Folders", "Folder sizes"),
    ("Patches", "Find patch changes"),
    ("Object with models and textures", "Asset with models and textures"),
    ("Only its images", "Images only"),
    ("Delete the .dds files afterwards", "Delete .dds files after conversion"),
    ("Copy its path", "Copy linked file path"),
    ("always (overwrite)", "Overwrite all"),
    ("never (skip existing / resume)", "Skip existing"),
    ("newer (if archive is newer)", "Replace older files"),
    ("keep .dds", "Keep .dds"),
    ("none", "Keep"),
    ("separate", "Separate"),
    ("premultiply", "Premultiply"),
    ("Leave alpha out", "Discard alpha"),
    ("Alpha as a file of its own", "Save alpha separately"),
    ("Alpha multiplied in", "Premultiply alpha"),
];

fn earlier(text: &str) -> impl Iterator<Item = &'static str> + '_ {
    let text = match text.split_once(": ") {
        Some((name @ ("Lighting profile A" | "Lighting profile B"), _)) => name,
        _ => text,
    };
    MENU_NAMES
        .iter()
        .chain(PAGE_NAMES)
        .chain(VIEWER_NAMES)
        .chain(super::menus::SHOW_LABELS)
        .filter_map(move |&(old, new)| (new == text).then_some(old))
}

/// Preserve the variable part (asset name, variant number, etc.) on recorded tours.
fn previous_label(text: &str) -> Option<String> {
    if let Some((title, _)) = text.split_once(": ")
        && matches!(title, "Lighting profile A" | "Lighting profile B")
    {
        return Some(title.to_string());
    }
    if let Some(("Switch to day" | "Switch to night", detail)) = text.split_once(" (")
        && let Some(count) = detail.strip_suffix(" night-only lights and effects)")
    {
        return Some(format!("Night: {count} more fires and lamps"));
    }
    if text.ends_with(" (V)") {
        if let Some(rest) = text.strip_prefix("Variant ") {
            return Some(format!("Look {rest}"));
        }
        if let Some(rest) = text.strip_prefix("Tree ") {
            return Some(format!("Kind {rest}"));
        }
    }
    if let Some(name) = text.strip_prefix("Play on ") {
        return Some(format!("Play it on {name}"));
    }
    text.strip_prefix("Open parent asset (").map(|name| format!("Open the whole object ({name}"))
}

pub(super) fn same_name(text: &str, asked: &str) -> bool {
    text == asked
        || earlier(text).any(|old| old == asked)
        || previous_label(text).as_deref() == Some(asked)
}

fn menu_match(text: &str, asked: &str) -> bool {
    is_called(text, asked)
        || earlier(text).any(|old| is_called(old, asked))
        || previous_label(text).is_some_and(|old| is_called(&old, asked))
}

// Keep the extraction checkboxes separate from commands like "Open output folder".
const EXTRACTION_BUTTONS: &[(&str, &str)] = &[
    ("Open the folder when done", "Open folder when done"),
    ("Open output folder when finished", "Open folder when done"),
    ("Trial run (only count, save nothing)", "Preview only"),
    ("Preview only (count files without saving)", "Preview only"),
    ("Islands also as XML for Blender (large)", "Export island XML"),
    ("Export island XML for Blender (large)", "Export island XML"),
];

fn button_match(text: &str, asked: &str) -> bool {
    menu_match(text, asked)
        || text.strip_suffix(" ▾").is_some_and(|bare| same_name(bare, asked))
        || EXTRACTION_BUTTONS.iter().any(|&(old, new)| text == new && is_called(old, asked))
}

impl State {
    pub(super) fn begins_tour(&self) {
        if tour::is_on() {
            tour::begins();
            rings(self.window.get(), TOUR, TICK_MS);
        }
    }

    /// On a tour a menu is told and not opened.
    pub(super) fn tells_menu(&self, all: &[Line]) {
        let (mut own, mut told) = (Vec::new(), Vec::new());
        lines(all, 2, &mut own, &mut told);
        told.iter().for_each(|own| tells(own));
        self.toured.menu.replace(own);
    }

    fn is_at_work(&self) -> bool {
        let waits =
            |own: &super::Object| !own.is_shown && own.why.is_empty() && has_model(&own.file);
        self.jobs.runs()
            || self.judging.is_asked()
            || !self.reads.borrow().is_empty()
            || self.step.borrow().is_some()
            || self.object.borrow().as_ref().is_some_and(waits)
    }

    /// Once more time went by: when all is done, tell what is another one and take the next step.
    pub(super) fn tours(&self) {
        let own = &self.toured;
        let began = own.begun.get().unwrap_or_else(Instant::now);
        own.begun.set(Some(began));
        let is_late = own.overdue(began.elapsed());
        if let (Some(after), true) = (own.stops_after.get(), self.jobs.runs()) {
            let since = own.job_since.get().unwrap_or_else(Instant::now);
            own.job_since.set(Some(since));
            if since.elapsed() >= after {
                own.stops_after.set(None);
                tells("  Stop is pressed while the job runs");
                self.does(Does::Extract(super::extract::Act::Stop));
            }
        }
        if self.is_at_work() && !is_late {
            return own.quiet.set(0);
        }
        own.quiet.set(own.quiet.get() + 1);
        if own.quiet.get() < QUIET + own.rests.get() && !is_late {
            return;
        }
        if is_late {
            let whats = [
                (self.jobs.runs(), "a job"),
                (!self.reads.borrow().is_empty(), "a file is read"),
                (self.step.borrow().is_some(), "a step"),
            ];
            let what: Vec<&str> = whats.iter().filter(|own| own.0).map(|own| own.1).collect();
            let what = if what.is_empty() {
                let object = self.object.borrow();
                let file = object.as_ref().map_or("", |own| own.file.as_str());
                format!("nothing by name; the object is {file}")
            } else {
                what.join(", ")
            };
            let seconds = own.timeout.get().unwrap_or(MOST).as_secs();
            fails(&format!("it still works after {seconds} s: {what}"));
        } else if self.sees_model() && !own.is_asked.replace(true) {
            let _ = std::fs::remove_file(small());
            let _ = self.tell.send(Told::Keeps(small())); // gone only when all closes
            return own.quiet.set(0);
        }
        self.tells_change();
        own.is_asked.set(false);
        own.rests.set(0);
        own.quiet.set(0);
        own.begin_step();
        let Some(step) = tour::next() else {
            KillTimer(self.window.get(), TOUR);
            tells(&format!("The tour is over, {} steps went wrong", tour::wrong()));
            let _ = std::fs::remove_file(small());
            let _ = self.tell.send(Told::Does(Event::Close));
            return;
        };
        tells(&format!("> {step}"));
        self.takes_step(&step);
    }

    fn stand(&self) -> Stand {
        let mut facts = BTreeMap::new();
        for (place, all) in self.menus() {
            marks(place, &all, &mut facts);
        }
        let mut puts = |name: &str, own: String| _ = facts.insert(name.into(), own);
        puts("page", format!("{:?}", self.page.get()));
        puts("game", self.which.get().map_or("", is).into());
        puts("line", self.says.borrow().clone());
        let object = self.object.borrow().as_ref().map(|own| own.file.clone());
        puts("object", object.unwrap_or_default());
        for (at, own) in windows().1.into_iter().enumerate() {
            puts(&format!("window {}", at + 1), own);
        }
        for field in [Field::SaveTo, Field::Messages, Field::Files] {
            let text = self.entries.text(field);
            let last = text.lines().next_back().unwrap_or_default().to_string();
            puts(&format!("{field:?}"), format!("{} lines, {last}", text.lines().count()));
        }
        if self.toured.is_asked.get() {
            // How long its file is: another picture has nearly never the same.
            let own = std::fs::read(small()).unwrap_or_default();
            let sum = own.iter().fold(0_u32, |all, &own| all.rotate_left(5) ^ u32::from(own));
            puts("picture", format!("{sum:08x}"));
        }
        let parts = self.parts.borrow().iter().map(told).filter(|own| !own.is_empty()).collect();
        Stand { facts, parts }
    }

    fn tells_change(&self) {
        let now = self.stand();
        let before = self.toured.before.replace(now.clone());
        let mut all = Vec::new();
        for (name, own) in &now.facts {
            match before.facts.get(name) {
                Some(old) if old == own => {}
                Some(old) if name != "picture" => all.push(format!("{name}: {old} -> {own}")),
                Some(_) => all.push("the picture is another one".into()),
                None if own == "off" || own.is_empty() || name == "picture" => {}
                None => all.push(format!("{name}: {own}")),
            }
        }
        for (name, own) in &before.facts {
            if name.starts_with("window") && !now.facts.contains_key(name) {
                all.push(format!("{name} is shut: {own}"));
            }
        }
        let without = |own: &[String], other: &[String], sign: &str| {
            let mut left = other.to_vec();
            let mut found = Vec::new();
            for part in own {
                match left.iter().position(|own| own == part) {
                    Some(at) => _ = left.swap_remove(at),
                    None => found.push(format!("{sign} {part}")),
                }
            }
            found
        };
        all.extend(without(&before.parts, &now.parts, "-"));
        all.extend(without(&now.parts, &before.parts, "+"));
        if all.is_empty() {
            tells("  nothing is another one");
        }
        all.iter().take(MOST_LINES).for_each(|own| tells(&format!("  {own}")));
        if all.len() > MOST_LINES {
            tells(&format!("  … and {} more", all.len() - MOST_LINES));
        }
    }

    /// Every command of the menus with that name; "all": of all of them.
    fn of_menu(&self, wanted: &str) -> Vec<(String, String, Does, bool)> {
        fn walks(place: &str, all: Vec<Line>, found: &mut Vec<(String, String, Does, bool)>) {
            for line in all {
                match line {
                    Line::Inside(text, inside) => walks(&text, inside, found),
                    Line::Does { does: Does::NotNow, .. } | Line::Rule => {}
                    Line::Does { text, does, is_switch, .. } => {
                        found.push((text, place.into(), does, is_switch));
                    }
                }
            }
        }
        let mut found = Vec::new();
        for (place, all) in self.menus() {
            walks(place, all, &mut found);
        }
        // "Studio light: City" is "Studio light" with what is on.
        let plain = |place: &str| place.split_once(": ").is_some_and(|own| own.0 == wanted);
        found.retain(|own| wanted == "all" || same_name(&own.1, wanted) || plain(&own.1));
        found
    }

    fn takes_each(&self, of: &str) {
        let skipped = self.toured.skipped.borrow();
        let is_left =
            |own: &String| !skipped.contains(own) && !earlier(own).any(|old| skipped.contains(old));
        let steps: Vec<String> = match of {
            "part" => {
                let parts = self.parts.borrow();
                let used = parts.iter().filter(|own| own.is_used() && !own.text.is_empty());
                used.map(|own| own.text.clone())
                    .filter(|text| {
                        is_left(text) && !skipped.iter().any(|asked| button_match(text, asked))
                    })
                    .map(|own| format!("press? {own}"))
                    .collect()
            }
            "line" => {
                let menu = self.toured.menu.borrow();
                let names = menu.iter().map(|own| own.0.clone()).filter(is_left);
                names.map(|own| format!("choose {own}")).collect()
            }
            _ => {
                let own = self.of_menu(of).into_iter().filter(|own| is_left(&own.0));
                own.flat_map(|(name, place, _, is_switch)| {
                    vec![format!("do? {name} @ {place}"); if is_switch { 2 } else { 1 }]
                })
                .collect()
            }
        };
        if steps.is_empty() {
            fails("there is none");
        }
        tour::comes_first(steps);
    }

    fn takes_step(&self, step: &str) {
        let (word, rest) = step.split_once(' ').unwrap_or((step, ""));
        let rest = rest.trim();
        let window = self.window.get();
        // A step that "each" listed can be gone or grey after the ones before it: that is told,
        // and is no fault of the window.
        let (word, is_listed) = word.strip_suffix('?').map_or((word, false), |own| (own, true));
        let fails = |why: &str| {
            if is_listed {
                tells(&format!("  after the steps before it: {why}"))
            } else {
                fails(why)
            }
        };
        // The keys that the step before held are up again: with Ctrl a click on a row only adds it.
        // SAFETY: the call reads 256 bytes, one for each key, and the array has them.
        unsafe { SetKeyboardState(&[0; 256]) };
        match word {
            "do" => {
                let (name, place) = rest.split_once(" @ ").unwrap_or((rest, "all"));
                match self.of_menu(place).into_iter().find(|own| same_name(&own.0, name)) {
                    Some(own) => self.does(own.2),
                    None => fails("there is no such command, or it is grey"),
                }
            }
            "press" => {
                let (name, number) = match rest.rsplit_once(" #") {
                    Some((name, own)) => (name, own.parse().unwrap_or(1)),
                    None => (rest, 1_usize),
                };
                let all = self.parts.borrow().clone();
                let mut own =
                    all.iter().filter(|own| own.is_used() && button_match(&own.text, name));
                match own.nth(number.max(1) - 1).and_then(|own| own.does) {
                    Some(own) => {
                        SetFocus(window); // as a click does (`presses`)
                        self.does(own);
                    }
                    None => fails("there is no such button, or it is grey"),
                }
            }
            "slide" => {
                let all = self.parts.borrow().clone();
                let is_slider =
                    |own: &&Part| matches!(own.kind, Kind::Slider(_) | Kind::Position(_));
                let mut own = all.iter().filter(is_slider);
                let (number, to) = rest.split_once(' ').unwrap_or((rest, ""));
                let number = number.parse::<usize>().ok().and_then(|own| own.checked_sub(1));
                match (number.and_then(|at| own.nth(at)), to.parse::<f32>()) {
                    (Some(Part { place, does: Some(does), .. }), Ok(to)) => {
                        let wide = (place.right - place.left) as f32;
                        self.slides_to(*does, place.left + (wide * to) as i32);
                    }
                    _ => fails("there is no such slider"),
                }
            }
            "light" => {
                let (number, how) = rest.split_once(' ').unwrap_or((rest, "twice"));
                let at = number.parse::<usize>().unwrap_or(1).max(1) - 1;
                let share = how.parse::<f32>().unwrap_or(0.5);
                match self.clicks_light(at, share, how == "twice") {
                    Some(own) => tells(&format!("  {own}")),
                    None => fails("the light settings have no such slider now"),
                }
            }
            "arrange" => match self.tours_arrange(rest) {
                Some(all) => all.iter().for_each(|own| tells(&format!("  {own}"))),
                None => fails("Arrange scene is not open, or has no such thing"),
            },
            "card" if self.card.presses(|own| menu_match(own, rest)) => {}
            "card" => fails("the card has no such line that can be pressed"),
            // A click in the 3D picture, by shares of its width and height.
            "click" => {
                let mut own = rest.split(' ');
                let mut share = || own.next().and_then(|own| own.parse::<f32>().ok());
                let (Some(across), Some(down)) = (share(), share()) else {
                    return fails("a click needs two numbers from 0 to 1");
                };
                let to = self.picture.get();
                let mut inside = Rect::default();
                {
                    GetClientRect(to, &mut inside);
                    let x = (inside.right as f32 * across) as isize;
                    let y = (inside.bottom as f32 * down) as isize;
                    let place = y << 16 | x;
                    mouse_says(to, MOUSE_MOVE, 0, place);
                    let how = own.next();
                    if how == Some("right") {
                        mouse_says(to, RIGHT_DOWN, 2, place);
                        mouse_says(to, RIGHT_UP, 0, place);
                        return;
                    }
                    if how == Some("over") {
                        return;
                    }
                    let held = if how == Some("shift") { 4 } else { 0 }; // MK_SHIFT
                    mouse_says(to, LEFT_DOWN, 1 | held, place);
                    mouse_says(to, LEFT_UP, held, place);
                    if how == Some("twice") {
                        // The viewport counts consecutive releases itself (no CS_DBLCLKS).
                        mouse_says(to, LEFT_DOWN, 1, place);
                        mouse_says(to, LEFT_UP, 0, place);
                    }
                }
            }
            // With Shift and the left button down from there to there.
            "sweep" => {
                let all: Vec<f32> = rest.split(' ').filter_map(|own| own.parse().ok()).collect();
                let [from_x, from_y, to_x, to_y] = all[..] else {
                    return fails("a sweep needs four numbers from 0 to 1");
                };
                const STEPS: u8 = 60;
                let to = self.picture.get();
                let mut inside = Rect::default();
                GetClientRect(to, &mut inside);
                let at = |step: u8| {
                    let share = f32::from(step) / f32::from(STEPS);
                    let x = inside.right as f32 * (from_x + (to_x - from_x) * share);
                    let y = inside.bottom as f32 * (from_y + (to_y - from_y) * share);
                    (y as isize) << 16 | x as isize
                };
                mouse_says(to, LEFT_DOWN, 1 | 4, at(0)); // MK_LBUTTON, MK_SHIFT
                for step in 1..=STEPS {
                    mouse_says(to, MOUSE_MOVE, 1 | 4, at(step));
                }
                mouse_says(to, LEFT_UP, 4, at(STEPS));
            }
            // The panel "Light settings": all of it, a box or button of it, or a field.
            // The whole tree of the menus, also what is grey.
            "names" => {
                for (place, all) in self.menus() {
                    let mut found = Vec::new();
                    lines(&all, 1, &mut Vec::new(), &mut found);
                    tells(&format!("  {place} >"));
                    found.iter().for_each(|own| tells(&format!("  {own}")));
                }
            }
            "panel" => {
                let (what, rest) = rest.split_once(' ').unwrap_or((rest, ""));
                match what {
                    "press" if !self.presses_light(rest) => {
                        fails("the panel has no such box or button, or it is off")
                    }
                    "write" => {
                        let (number, text) = rest.split_once(' ').unwrap_or((rest, ""));
                        self.writes_light(number.parse::<usize>().unwrap_or(1).max(1) - 1, text);
                    }
                    _ => {}
                }
                let all = self.tells_light();
                if all.is_empty() {
                    fails("the light settings are not open");
                }
                all.iter().for_each(|own| tells(&format!("  {own}")));
            }
            "row" => {
                let (number, how) = rest.split_once(' ').unwrap_or((rest, ""));
                let (list, line) = (self.places.get().list, self.letters.borrow().line);
                let row = number.parse::<i32>().unwrap_or(1).max(1) - 1;
                let x = (list.left + list.right) / 2;
                let y = list.top + 1 + row * (line + 1) + line / 2;
                if y >= list.bottom {
                    fails("so many rows are not to be seen");
                } else if how == "menu" {
                    self.asks_object(x, y);
                } else {
                    self.presses(x, y, false);
                    self.releases(x, y);
                }
            }
            // The rows of the list that are to be seen.
            "rows" => {
                let (list, line) = (self.places.get().list, self.letters.borrow().line);
                let own = self.list.told(&inner(list, 1), line);
                own.iter().for_each(|own| tells(&format!("  | {own}")));
            }
            "choose" => {
                let own =
                    self.toured.menu.borrow().iter().find(|own| menu_match(&own.0, rest)).cloned();
                own.map_or_else(|| fails("the menu has no such line"), |own| self.does(own.1));
            }
            "each" => self.takes_each(rest),
            "skip" => {
                let own = rest.split(';').map(|own| own.trim().to_string());
                self.toured.skipped.borrow_mut().extend(own);
            }
            "game" => {
                let at = self.installs.borrow().iter().position(|own| is(own.0).ends_with(rest));
                at.map_or_else(|| fails("it is not there"), |own| self.does(Does::Game(own)));
            }
            "open" => self.opens_marked(Some(&(rest.into(), String::new()))),
            "search" => {
                SetFocus(self.search.get());
                labels(self.search.get(), rest);
            }
            "filter" => {
                let (name, text) = rest.split_once(' ').unwrap_or((rest, ""));
                let Some(at) = super::filters::NAMES.iter().position(|own| *own == name) else {
                    return fails("there is no such filter");
                };
                let own = self.fields.get()[at];
                SetFocus(own);
                labels(own, text);
                tour::comes_first(vec!["key enter".into()]);
            }
            "write" => {
                let (name, text) = rest.split_once(' ').unwrap_or((rest, ""));
                match Field::named(name) {
                    Some(own) => {
                        self.entries.set(own, text);
                        // Whoever types there has the keys there.
                        SetFocus(self.entries.window(own));
                    }
                    None => fails("there is no such field"),
                }
            }
            // A double click on the first line of the messages with that text.
            "said" => match self.entries.finds(Field::Messages, rest) {
                Some(_) => posts(self.entries.window(Field::Messages), DOUBLE_CLICK, 1, 0),
                None => fails("no line of the messages says so"),
            },
            // What stands in a field, a line each: fields draw themselves and are in no part.
            "reads" => match Field::named(rest) {
                Some(own) => {
                    let text = self.entries.text(own);
                    tells(&format!("  {rest} has {} line(s)", text.lines().count()));
                    text.lines().for_each(|own| tells(&format!("  | {own}")));
                }
                None => fails("there is no such field"),
            },
            "key" => {
                let Some((code, held)) = key(rest) else { return fails("there is no such key") };
                let mut all = [0_u8; 256];
                for (own, code) in held.into_iter().zip([CONTROL, ALT, SHIFT]) {
                    all[code as usize] = if own { 0x80 } else { 0 };
                }
                let message = if held[1] { SYSTEM_KEY_DOWN } else { KEY_DOWN };
                let focus = GetFocus();
                let to = if focus.is_null() { window } else { focus };
                let whose = match to {
                    _ if to == window && focus.is_null() => "the window; nothing has the keys",
                    _ if to == window => "the window",
                    _ if to == self.search.get() => "the search",
                    _ if to == self.picture.get() => "the picture",
                    _ => "another field or window",
                };
                tells(&format!("  the key goes to {whose}"));
                // SAFETY: the call reads 256 bytes, one for each key, and `all` has them.
                unsafe { SetKeyboardState(&all) };
                posts(to, message, code, 0);
            }
            "sign" | "pull" | "jitter" => {
                let (from, to) = rest.split_once(' ').unwrap_or((rest, rest));
                let (list, line) = (self.places.get().list, self.letters.borrow().line);
                let number = |own: &str| own.parse::<i32>().unwrap_or(1).max(1) - 1;
                let height = |own: &str| list.top + 1 + number(own) * (line + 1) + line / 2;
                let x = if word == "sign" { list.left + 27 } else { (list.left + list.right) / 2 };
                let (from, to) = if word == "jitter" {
                    let edge = height(from) - line / 2;
                    (edge, edge - 1)
                } else {
                    (height(from), height(to))
                };
                self.presses(x, from, false);
                let place = |y: i32| (y as isize) << 16 | x as isize;
                if word != "jitter" {
                    mouse_says(window, MOUSE_MOVE, 1, place(to - 1));
                }
                mouse_says(window, MOUSE_MOVE, 1, place(to));
                self.releases(x, to);
                tells(&format!("  chosen: {}", self.list.picked().join(", ")));
            }
            "wheel" => {
                let (place, notches) = rest.split_once(' ').unwrap_or((rest, "1"));
                let notches = notches.parse::<i16>().unwrap_or(1);
                let is_list = place == "list" || place == "icons";
                let to = if is_list { window } else { self.picture.get() };
                let places = self.places.get();
                let mut own = if place == "icons" { places.icons } else { places.list };
                {
                    if !is_list {
                        GetClientRect(to, &mut own);
                    }
                    let mut at =
                        Point { x: (own.left + own.right) / 2, y: (own.top + own.bottom) / 2 };
                    ClientToScreen(to, &mut at);
                    let before = self.list.first();
                    let word = usize::from((notches * 120) as u16) << 16;
                    let long = (at.y as u16 as isize) << 16 | at.x as u16 as isize;
                    mouse_says(to, WHEEL, word, long);
                    tells(&format!("  first row of the list: {before} -> {}", self.list.first()));
                }
            }
            // Every level of every row on that page of Graphics settings that does something, and
            // back.
            "levels" => {
                let page = rest.parse::<usize>().unwrap_or(1).max(1) - 1;
                self.does(Does::Graphics(super::graphics::Act::Menu(page)));
                let mut steps = Vec::new();
                for (number, _, names, taken) in self.levels_of_graphics() {
                    for level in (0..names.len()).chain(taken) {
                        steps.push(format!("level {number} {level}"));
                        steps.push("wait 2".into());
                    }
                }
                if steps.is_empty() {
                    tells("  no row of that page does something here, or it is not open");
                }
                tour::comes_first(steps);
            }
            "level" => {
                let mut own = rest.split(' ').filter_map(|own| own.parse::<usize>().ok());
                if let (Some(number), Some(level)) = (own.next(), own.next()) {
                    self.does(Does::Graphics(super::graphics::Act::Take(number, level)));
                    let all = self.levels_of_graphics();
                    let now = all.into_iter().find(|own| own.0 == number);
                    match now {
                        Some((_, row, names, Some(taken))) if taken == level => {
                            tells(&format!("  {}: {}", row.title, names[level]));
                        }
                        _ => fails("that level was not taken"),
                    }
                }
            }
            // The right button on an icon of the build menu.
            "icon" => {
                let is_it = |own: &&Part| matches!(own.kind, Kind::Pick(_)) && own.text == rest;
                let place = self.parts.borrow().iter().find(is_it).map(|own| own.place);
                match place {
                    Some(own) => self.asks_object(own.left + 3, own.top + 3),
                    None => fails("there is no such icon"),
                }
            }
            "size" => {
                let own = rest.split_once(' ').unwrap_or((rest, ""));
                let [wide, high] = [own.0, own.1].map(|own| own.parse::<i32>().unwrap_or(0));
                ShowWindow(window, 1); // SW_SHOWNORMAL: a zoomed one keeps its size
                SetWindowPos(window, null_mut(), 40, 40, wide, high, NO_ACTIVATE_NO_ORDER);
                let own = self.inside();
                tells(&format!("  inside it is {} x {}", own.right, own.bottom));
            }
            "answer" => tour::answers(rest),
            "timeout" => {
                if !self.toured.allow_next(rest) {
                    fails(&format!("timeout requires whole seconds from 1 to {LONGEST}"));
                }
            }
            "stop" => {
                let seconds = rest.parse::<f64>().unwrap_or(1.0);
                self.toured.stops_after.set(Some(Duration::from_secs_f64(seconds)));
                self.toured.job_since.set(None);
            }
            "wait" => {
                let ticks = rest.parse::<f64>().unwrap_or(1.0) * 1000.0 / f64::from(TICK_MS);
                self.toured.rests.set(ticks as u32);
            }
            "tells" => {
                let all = self.parts.borrow().clone();
                tells(&format!("  bottom line: {}", self.says.borrow()));
                // The time changes with every picture, so `told` leaves it out: here it is
                // named once, with the hint that is made when the mouse rests there.
                let is_time = |own: &&Part| matches!(own.does, Some(Does::Time));
                if all.iter().any(|own| is_time(&own)) {
                    tells(&format!("  [time]  ({})", self.clip_told().replace('\n', " / ")));
                }
                for own in all.iter().filter(|own| !told(own).is_empty()) {
                    let about = own.does.map(hint::about).unwrap_or_default();
                    let about = own.hint.as_deref().unwrap_or(about);
                    let about = if about.is_empty() { "" } else { &format!("  ({about})") };
                    tells(&format!("  {}{about}", told(own)));
                }
                // What draws itself is in no picture of the window.
                let own = self.places.get();
                for (name, own) in [("list", own.list), ("3D", own.picture), ("Info", own.about)] {
                    let is_there = own.right > own.left && own.bottom > own.top;
                    let Rect { left, top, right, bottom } = own;
                    let place = format!("{left},{top} to {right},{bottom}");
                    tells(&format!(
                        "  place of {name}: {}",
                        if is_there { &place } else { "none" }
                    ));
                }
            }
            "picture" => {
                let name = PathBuf::from(rest).file_stem().map(OsStr::to_os_string);
                let name = name.unwrap_or_default().to_string_lossy().into_owned();
                let _ = self.tell.send(Told::Saves(name)); // gone only when all closes
            }
            "firsts" => tour::keeps_firsts((!rest.is_empty()).then(|| rest.into())),
            "look" => {
                let mut all = windows().0;
                all.sort_by_key(|own| *own != window);
                for (at, own) in all.into_iter().enumerate() {
                    let to = PathBuf::from(rest);
                    let to = if at == 0 {
                        to
                    } else {
                        let name = to.file_stem().unwrap_or_default().to_string_lossy();
                        to.with_file_name(format!("{name}_{}.png", at + 1))
                    };
                    match seen::keeps(own, &to) {
                        Ok([wide, high]) => tells(&format!("  {} {wide}x{high}", to.display())),
                        Err(why) => tells(&format!("  window {}: {why}", at + 1)),
                    }
                }
            }
            "shut" => {
                let others = windows().0.into_iter().filter(|own| *own != window);
                others.for_each(|own| posts(own, CLOSE, 0, 0));
            }
            _ => fails("there is no such step"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slow_export_gets_one_longer_step_without_extending_later_stalls() {
        let tour = Toured::default();
        let tavern = Duration::from_millis(134_558);
        assert!(tour.allow_next("300"));
        assert!(tour.overdue(tavern));
        tour.begin_step();
        assert!(!tour.overdue(tavern));
        assert!(!tour.overdue(Duration::from_secs(300)));
        assert!(tour.overdue(Duration::from_secs(301)));
        tour.begin_step();
        assert!(tour.overdue(tavern));
        assert!(!tour.overdue(MOST));
    }

    #[test]
    fn invalid_timeouts_leave_the_next_step_at_default_and_wait_and_stop_are_independent() {
        let tour = Toured::default();
        for bad in ["", "0", "-2", "1.5", "inf", "NaN", "3601", "18446744073709551616"] {
            assert!(!tour.allow_next(bad));
            tour.begin_step();
            assert_eq!(tour.timeout.get(), None);
        }
        tour.stops_after.set(Some(Duration::from_secs(4)));
        assert!(tour.allow_next("3600"));
        tour.begin_step();
        tour.rests.set(20);
        assert!(!tour.overdue(Duration::from_secs(3602)));
        assert!(tour.overdue(Duration::from_secs(3603)));
        assert_eq!(tour.stops_after.get(), Some(Duration::from_secs(4)));
    }

    #[test]
    fn keys_have_names() {
        assert_eq!(key("ctrl+k"), Some((0x4B, [true, false, false])));
        assert_eq!(key("alt+left"), Some((0x25, [false, true, false])));
        assert_eq!(key("F5"), Some((0x74, [false; 3])));
        assert_eq!(key("f"), Some((0x46, [false; 3])));
        assert_eq!(key("+"), Some((0xBB, [false; 3])));
        assert_eq!(key("nothing"), None);
    }

    #[test]
    fn viewer_actions_accept_old_and_new_names_without_decorations() {
        for (old, current) in [
            ("More", "Asset"),
            ("Light", "Lighting"),
            ("Show", "Shows"),
            ("View", "View"),
            ("Sound", "Sound"),
        ] {
            let button = format!("{current} ▾");
            for label in [current, old] {
                assert!(button_match(&button, label));
                assert!(button_match(&button, &format!("{label} ▾")));
                assert!(button_match(&button, &format!("{label}*")));
            }
        }
        assert!(!button_match("Assets", "Show in Assets"));
        assert!(button_match("3D", "Live 3D"));
        assert!(button_match("3D (effects)", "Live 3D"));
        assert!(!button_match("Blender render", "Live 3D"));
        assert!(button_match("Find in Assets", "Show in Assets"));
        assert!(button_match("Find patch changes", "In patches"));
        assert!(!button_match("Asset list", "Asset"));
        for &(old, new) in EXTRACTION_BUTTONS {
            assert!(button_match(new, old));
            assert!(!same_name(new, old));
        }
    }

    #[test]
    fn stored_tour_names_still_select_the_current_menu() {
        fn collect(menu: &[Line], names: &mut Vec<String>) {
            for line in menu {
                match line {
                    Line::Inside(title, items) => {
                        names.push(title.clone());
                        collect(items, names);
                    }
                    Line::Does { text, .. } => names.push(text.clone()),
                    Line::Rule => {}
                }
            }
        }
        use super::super::menus::{self, Now};
        use anno_files::game::Which;
        for game in [Which::Anno117, Which::Anno1800] {
            let mut names = Vec::new();
            collect(&menus::main(Now { which: Some(game), ..Now::default() }), &mut names);
            for &(old, new) in MENU_NAMES {
                assert_eq!(names.iter().filter(|name| same_name(name, old)).count(), 1, "{old}");
                assert!(same_name(new, new) && menu_match(new, old));
                assert!(!names.iter().any(|name| name == old));
            }
        }
        for &(old, new) in
            PAGE_NAMES.iter().chain(VIEWER_NAMES).chain(super::super::menus::SHOW_LABELS)
        {
            assert!(menu_match(new, old), "{old}");
        }
        assert!(menu_match("Variant 1 of 4 (V)", "Look 1 of 4 (V)"));
        assert!(menu_match("Tree 3 of 4 (V)", "Kind*"));
        assert!(!menu_match("Tree house", "Kind*"));
        assert!(menu_match("Play on cart", "Play it on *"));
        assert!(same_name("Open parent asset (villa.cfg)", "Open the whole object (villa.cfg)"));
        assert!(menu_match("Open model or mod…", "Open file*"));
        assert!(menu_match("Open model or mod…", "A file*"));
        assert!(!same_name("Open mod folder…", "A file…"));
    }

    #[test]
    fn a_menu_is_told_with_its_marks_and_keys() {
        let inside = vec![Line::choice("Best", true, Does::Level(None))];
        let all = [
            Line::switch("Grid", "G", true, Does::Details),
            Line::Rule,
            Line::Inside("Detail".into(), inside),
            Line::new("Gone", "", Does::NotNow),
        ];
        let (mut own, mut told) = (Vec::new(), Vec::new());
        lines(&all, 0, &mut own, &mut told);
        assert_eq!(told, ["✓Grid  <G>", "--", "Detail >", "  ●Best", "Gone (grey)"]);
        assert_eq!(own.len(), 2);
        let mut found = BTreeMap::new();
        marks("View", &all, &mut found);
        assert_eq!(found["Grid @ View"], "on");
        assert_eq!(found["Best @ Detail"], "on");
    }
}
