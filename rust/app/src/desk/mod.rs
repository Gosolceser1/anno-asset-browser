//! The window of the program, laid out as the Python one: the bar with menu, pages and game, the
//! bar of the object, the list at the left, the picture (window.rs) and the bar under it. Reading
//! goes on in other threads, so that it always answers.
mod about;
mod acts;
mod arrange;
mod ask;
mod asked;
mod bars;
mod beside;
mod blender;
mod brush;
mod build_bar;
mod build_menu;
mod building;
pub mod caches;
mod card;
mod census;
mod chain;
mod checks;
mod colored;
mod command;
mod condition;
mod does;
mod emblem;
mod export;
mod extract;
mod extract_page;
pub mod farms;
mod field;
mod fields;
mod filters;
mod find;
mod graphics;
mod group;
mod grouped;
mod health;
mod hint;
mod homes;
mod icons;
mod images;
pub mod in_hand;
mod inventory;
mod job;
mod judging;
pub mod leads;
mod lighting;
mod list;
mod listen;
pub mod look;
mod marked;
mod menus;
mod missing;
mod motions;
mod mounted;
mod near;
mod note;
mod outline;
mod output;
mod outside;
pub mod owner;
mod pages;
mod paper;
mod part;
mod patched;
mod pictures;
pub(crate) mod piece;
mod placed;
pub mod plot;
mod popup;
mod portrait_view;
mod projects;
mod readable;
mod report;
mod rests;
mod rich;
mod ring;
mod ruled;
mod said_files;
mod scenes;
mod script;
mod seen;
mod shortcuts;
mod sounds;
mod speeds;
mod status;
mod street_price;
mod street_way;
mod street_way_117;
mod streets;
mod strip;
mod tagged;
mod texts;
mod title;
mod toured;
mod town;
mod trail;
pub(crate) mod tree;
mod trees;
mod updates;
mod used;
mod versions;
pub mod views;
mod wheel;
mod when;
mod whole;
mod windows;
mod zoom;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, Weak};
use std::thread;
use std::time::Instant;

pub use asked::runs as asks;
pub use command::runs as extracts;
pub use export::as_exported;
#[cfg(test)]
pub use export::{object_exported, scene_exported};

use anno_crowd::opening::spread::Direction;
use anno_files::game::Which;
use anno_files::mods;
use anno_files::scene::{SCENE, Stand};
use anno_render::ground::Look;
use anno_render::studio_worlds::WORLDS;

use crate::camera::{Camera, OPPOSITE};
use crate::choice::{Part as Of, Picked};
use crate::clock;
use crate::ifo_lines;
use crate::journal;
use crate::kept::Kept;
use crate::naming;
use crate::naming::clicked::Piece;
use crate::naming::words::headline;
use crate::nothing;
use crate::opening::{Opened, Opens};
use crate::pace::VSync;
use crate::picture::{HOME, HOME_KEY, TOO_FAR, Timed};
use crate::plays::{Choice, Picks, Plays, PreviewGroup, model_title, models_of};
use crate::project::{Project, is_saved};
use crate::saved;
use crate::shelf::Shelf;
use crate::slice_tool::{self, SliceTool, Slices, With};
use crate::steps;
use crate::system::*;
use crate::titles;
use crate::tour;
use crate::window::{Place, failed};
use crate::wishes::{Sees, Time, Wishes};
use crate::{Event, Told, dialog, installs};
use about::{About, Asked};
use arrange::Arrange;
use blender::Programs;
use card::{Card, Press};
use checks::Task;
use does::{Does, Page};
use extract::{Act, Extract};
use extract_page::Stands;
use fields::{Field, Fields};
use filters::{FOLDER, Filters, NAMES, TYPES};
use find::{Entry, Runs};
use graphics::GraphicsPanel;
use hint::Hint;
use icons::Icons;
use images::Images;
use job::{Jobs, Word};
use leads::{KINDS, Lead};
use lighting::Lighting;
pub use list::thousands;
use list::{Chosen, List};
use listen::Listen;
use look::{Font, Letters, THEMES, Theme};
use marked::Marked;
use note::Note;
use outline::Outline;
use pages::TILES;
use part::{Brush, Kind, Part, Side, holds, inner};
use popup::{Line, Under};
use ring::Ring;
use scenes::Scenes;
use shortcuts::Shortcuts;
use sounds::{Heard, Order, Sounds};
use texts::{Texts, What};
use trail::Trails;

const LONGEST_ASKED: usize = 40; // letters of a search that a title repeats
const WIDE: i32 = 1520; // when it opens and does not fill the screen, at a scale of 100 %
const HIGH: i32 = 960;
const USUAL_DPI: i32 = 96;
const TITLE: &str = "Anno Asset Browser";
/// What the bar of the window says: the name with the version of this build.
const WINDOW_TITLE: &str = concat!("Anno Asset Browser v", env!("CARGO_PKG_VERSION"));
const READS: &str = "Reading the files of";
/// The line of the entry that says how the object is called in the files.
const ASSET_NAME: &str = "Asset name";
/// From other threads, and from the picture: F11.
const NEWS: u32 = 0x8001;
pub const FULL_SCREEN: u32 = 0x8002;
/// From the text field: a click on the name of a file (0), or the right button (1).
const LINK: u32 = 0x8005;
const NOTIFY: u32 = 0x4E; // WM_NOTIFY
/// The timer that waits for the mouse to rest.
const HINT: usize = 1;
const TIME: usize = 2;
/// The timer of the page of a sound file.
const LISTEN: usize = 80;
const NOTE: usize = 3;
/// The timer of the message at the top.
const LIMITS: u32 = 0x24; // WM_GETMINMAXINFO
const SAYS: usize = 81;
const VISITED: usize = 82;
const PULLS: usize = 87; // a pull past the edge of the list goes on
const PULLS_MS: u32 = 50;
// WinUser.h, the vertical drag tolerance and the messages ending a mouse capture.
const SM_CYDRAG: i32 = 69;
const WM_CANCELMODE: u32 = 0x001F;
const WM_CAPTURECHANGED: u32 = 0x0215;
const VK_LBUTTON: i32 = 0x01;
const SETTLED: usize = 83; // the user has stopped typing what to search for
const SETTLES_AFTER_MS: u32 = 350;
/// An object was seen so long that its picture is kept for the start page.
const LOOKED: usize = 84;
const LOOKED_AFTER_MS: u32 = 5000;
/// How often the line of a job is drawn that does not know yet how much there is to do.
const WAITS: usize = 85;
const WAITS_MS: u32 = 30;
const REST: usize = 4;
const NOTE_MS: u32 = 5000;
const LIMIT: &str = "What slows it down";
const WHATS_NEW: &str = "What's new";
/// The change log as it was when this program was built.
const CHANGES: &str = include_str!("../../CHANGELOG.md");

/// The change log from its first version on, without the signs of its file.
fn changes() -> String {
    let from = CHANGES.find("\n## v").map_or(0, |at| at + 1);
    let plain = CHANGES[from..].replace("**", "").replace('`', "");
    // A line that goes on in the file goes on here too: the window breaks it where it has to.
    let mut lines: Vec<String> = Vec::new();
    for own in plain.lines().map(|own| own.strip_prefix("## ").unwrap_or(own)) {
        match (own.strip_prefix("  "), lines.last_mut()) {
            (Some(more), Some(last)) if !last.is_empty() => {
                *last = format!("{last} {}", more.trim())
            }
            _ => lines.push(own.to_owned()),
        }
    }
    lines.join("\n")
}
const WATCHES: &str = "Watching every frame. Switch it off again for the report";
const ONE_AT_A_TIME: &str = "One at a time: the other one still measures";
const TIME_MS: u32 = 33; // between two looks at the clock
const ACTIVATE: u32 = 0x06;
const FIELD_COLORS: u32 = 0x138; // WM_CTLCOLORSTATIC: of a field that is only to read
// Keys.
const TAB: usize = 0x09;
const ENTER: usize = 0x0D;
const BACKSPACE: usize = 0x08;
pub const SHIFT: i32 = 0x10;
pub const CONTROL: i32 = 0x11;
const ALT: i32 = 0x12;
const ESCAPE: usize = 0x1B;
const SPACE: usize = 0x20;
const PAGE_UP: usize = 0x21;
const PAGE_DOWN: usize = 0x22;
const LEFT: usize = 0x25;
const RIGHT: usize = 0x27;
const DOWN: usize = 0x28;
const SIDES: &str =
    "Blue: the front of a surface. Red: its back. Grey: floors, seen from both sides";
const FRONTS: &str =
    "Walls now show only from their front, as in the game: look from inside or below";
const UP: usize = 0x26;
const F1: usize = 0x70;
const F3: usize = 0x72;
const F5: usize = 0x74;
const F6: usize = 0x75;
const F7: usize = 0x76;
const F8: usize = 0x77;
const F9: usize = 0x78;
const F11: usize = 0x7A;
const F12: usize = 0x7B;
/// Whether that key, with Shift or without, types that *sign* on the keyboard in use: on a German
/// one "?" is Shift and ß and "/" is Shift and 7, not the key beside the right Shift.
fn types(sign: u8, key: usize, with_shift: bool) -> bool {
    let typed = VkKeyScanW(u16::from(sign));
    let (needs, shifts) = ((typed & 0xFF) as usize, typed >> 8);
    typed != -1 && key == needs && shifts & 6 == 0 && with_shift == (shifts & 1 == 1)
}

const DIVIDE: usize = 0x6F; // of the number pad
const POINT: usize = 0xBE;
const PAD_POINT: usize = 0x6E;
// What is kept, by its names.
const V_SYNC: &str = "v-sync";
const FOLDER_OF: &str = "folder of ";
const GAME: &str = "game";
const THEME: &str = "theme";
const LARGER: &str = "larger text";
const INFO: &str = "info";
const MORE_OPTIONS: &str = "more options";
const MORE_TOOLS: &str = "more tools";
const CARD_SECTIONS: &str = "card sections";
const DETAILS: &str = "details bar";
const GRID: &str = "ground grid";
const LOOKS: [(&str, Option<Look>); 5] = [
    ("off", None),
    ("game", Some(Look::Game)),
    ("slanted", Some(Look::Slanted)),
    ("quiet", Some(Look::Quiet)),
    ("clear", Some(Look::Clear)),
];
const PLOT: &str = "building plot";
const LAND: &str = "ground of its region";
/// "Ground of its region", for the thread that reads the models: whoever asks for one need not say it.
static HAS_LAND: AtomicBool = AtomicBool::new(true);
const SURPRISE: &str = "show at opening";
const NOT_ZOOMED: &str = "smaller window";
const PLACE: &str = "window";
const RECENT: &str = "recent";
const STARRED: &str = "favorites";

/// What other threads have to say.
enum News {
    Shelf(outside::Load, Result<Arc<Shelf>, String>, Option<outside::Opening>),
    /// Where the files are that a mod names, which lies over that game.
    Reached(Arc<Shelf>, mods::Reached),
    /// What the user chose from outside, and where it belongs.
    Outside(Which, u64, Result<outside::Chosen, String>),
    /// The list without a search is there.
    Listed(outside::Load),
    /// So many of the archives of that game are read, of so many.
    Reads(outside::Load, usize, usize),
    Says(String),
    LatestVersion(Result<String, String>),
    /// What is done of the object that is read, and how far along that is, 0 to 1.
    Step(Weak<()>, String, f64),
    /// That file is in the picture now, and whether something of it moves; or why it is not.
    Shown(Weak<()>, String, Result<Box<PreparedModel>, String>),
    /// What the game says of that file.
    Facts(Arc<Shelf>, String, Box<about::Told>),
    /// Whether the game ships it with its fields and modules.
    Farm(String, farms::Known, farms::Ground),
    /// The rules by which the modules of that building lie.
    Site(String, Result<Arc<plot::Site>, String>),
    /// A building for the hand, or the ground that it goes on.
    Building(Box<building::Answer>),
    Hand(building::HandModel),
    /// What the player of that game can build.
    BuildMenu(Arc<Shelf>, Result<Arc<anno_files::build_menu::Menu>, String>),
    Chains(Arc<Shelf>, Result<Arc<anno_files::whole_chain::Chains>, String>),
    ChainStands(chain::Stands),
    /// What the style check found of the pictures of those.
    Judged(judging::Which, Box<judging::Judged>),
    /// How large what is in the picture is, and its triangles.
    Measures([String; 2]),
    /// Which part was clicked, and whether some are hidden.
    Picked(Picked),
    /// The exploded view is so now.
    Opened(Opened),
    /// How the pictures come.
    Timed(Timed),
    /// Pictures that this file names.
    Images(Arc<Shelf>, String, Box<images::Found>),
    /// That text of that file.
    Text(Arc<Shelf>, String, texts::What, Box<texts::Read>),
    /// A picture was read.
    Redraws,
    /// What it says of it.
    Piece(Box<piece::Shown>),
    /// The small picture of a texture on the card; None: it cannot be read.
    Small(String, Option<anno_render::unpacked::Pixels>),
    /// From the job that runs.
    Job(Word),
    Sounds(sounds::Told),
    /// A sound file was read.
    File(String, listen::Read),
}

/// Tells the desk something from another thread.
#[derive(Clone)]
pub struct Reporter {
    news: Sender<News>,
    desk: isize,
}

impl Reporter {
    fn tell(&self, news: News) {
        // Without a desk there is nobody to hear it.
        if self.news.send(news).is_ok() {
            posts(self.desk as Pointer, NEWS, 0, 0);
        }
    }

    pub fn says(&self, what: String) {
        self.tell(News::Says(what));
    }

    pub fn measures(&self, own: [String; 2]) {
        self.tell(News::Measures(own));
    }

    pub fn opens(&self, own: Opened) {
        self.tell(News::Opened(own));
    }

    pub fn times(&self, own: Timed) {
        self.tell(News::Timed(own));
    }

    pub fn picks(&self, own: Picked) {
        self.tell(News::Picked(own));
    }

    fn pictures(&self, shelf: &Arc<Shelf>, cfg: &str, found: images::Found) {
        self.tell(News::Images(shelf.clone(), cfg.into(), Box::new(found)));
    }

    fn reads_text(&self, shelf: Arc<Shelf>, file: String, what: texts::What, own: texts::Read) {
        self.tell(News::Text(shelf, file, what, Box::new(own)));
    }

    fn redraws(&self) {
        self.tell(News::Redraws);
    }

    fn hears_file(&self, file: String, own: listen::Read) {
        self.tell(News::File(file, own));
    }

    fn hears_sounds(&self, own: sounds::Told) {
        self.tell(News::Sounds(own));
    }

    fn works(&self, own: Word) {
        self.tell(News::Job(own));
    }
}

/// The window alone owns the latest model request. A queued result cannot
/// outlive its selection, even when the same file is opened again.
struct ModelRequests<T> {
    sender: Sender<(Weak<()>, T)>,
    active: RefCell<Option<Arc<()>>>,
}

impl<T> ModelRequests<T> {
    fn new(sender: Sender<(Weak<()>, T)>) -> Self {
        Self { sender, active: RefCell::default() }
    }

    fn send(&self, wanted: T) -> bool {
        let id = Arc::new(());
        let request = Arc::downgrade(&id);
        self.active.replace(Some(id));
        self.sender.send((request, wanted)).is_ok()
    }

    fn cancel(&self) {
        self.active.take();
    }
}

/// A Blender preview belongs to one mounted source. The job number is
/// checked in hears_job before a result reaches this cache.
struct Still<T> {
    request: Option<(Weak<T>, String)>,
    ready: Option<(Weak<T>, String, PathBuf)>,
}

impl<T> Default for Still<T> {
    fn default() -> Self {
        Self { request: None, ready: None }
    }
}

impl<T> Still<T> {
    fn request(&mut self, shelf: &Arc<T>, file: &str) {
        // A failed retry must not hide the last completed render.
        self.request = Some((Arc::downgrade(shelf), file.into()));
    }

    fn finish(&mut self, shelf: &Arc<T>, file: &str, picture: PathBuf) -> bool {
        let same = |(source, path): &mut (Weak<T>, String)| {
            source.ptr_eq(&Arc::downgrade(shelf)) && path.eq_ignore_ascii_case(file)
        };
        let Some((source, file)) = self.request.take_if(same) else { return false };
        self.ready = Some((source, file, picture));
        true
    }

    fn for_asset(&self, shelf: &Arc<T>, file: &str) -> Option<&PathBuf> {
        let (source, path, picture) = self.ready.as_ref()?;
        (source.ptr_eq(&Arc::downgrade(shelf)) && path.eq_ignore_ascii_case(file))
            .then_some(picture)
    }
}

struct PreparedModel {
    model: Box<crate::model::Model>,
    plays: Plays,
    moves: bool,
    streets: Option<streets::Laid>,
}

/// A model that is to be read.
struct Wanted {
    shelf: Arc<Shelf>,
    file: String,
    /// What the user picked for it; None: it was not on show before.
    picks: Option<Picks>,
    /// What was picked for it when it was on show the last time.
    before: Option<Picks>,
    /// What a new object plays first; None: as the game does.
    starts: Option<i64>,
    /// The objects of a scene, whose file is SCENE.
    stands: Vec<Stand>,
    /// Streets and painted trees from the same edit as the stands.
    floor: scenes::Floor,
    /// Which sites the user placed on bare ground in Build.
    fresh: Vec<Option<f64>>,
    /// What drives between them, if they are a chain.
    carts: Option<Arc<scenes::Carts>>,
    /// Something came to that scene.
    is_wider: bool,
    /// What a building stands with.
    with: farms::With,
}

/// What is open.
#[derive(Clone)]
struct Object {
    which: Which,
    lead: Lead,
    file: String,
    /// It is in the picture, and not only on its way there.
    is_shown: bool,
    /// Why it cannot be; "": it can, or that is not known yet.
    why: String,
}

fn preview_groups<'a>(own: Option<&Object>, plays: &'a Plays) -> &'a [PreviewGroup] {
    let supported = |own: &Object| {
        own.which == Which::Anno117
            && own.is_shown
            && own.file != SCENE
            && own.file.rsplit_once('.').is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("cfg"))
    };
    if !plays.picks.is_ruin && own.is_some_and(supported) { &plays.preview } else { &[] }
}

fn preview_choice(
    groups: &[PreviewGroup],
    pick: Option<(usize, u32)>,
    current: u32,
) -> Option<u32> {
    if groups.is_empty() {
        return None;
    }
    let Some((index, bit)) = pick else { return Some(0) };
    let group = groups.get(index)?;
    (bit == 0 || group.choices.iter().any(|(value, _)| bit == *value))
        .then(|| group.select(current, bit))
}

/// A temporary model or water connection ends on leaving the asset, including Back and Forward.
fn remembered(picks: Picks) -> Picks {
    Picks { model: None, before: None, preview: 0, ..picks }
}

/// Where the parts are that are no `Part`.
#[derive(Clone, Copy, Default)]
struct Places {
    /// The icons of the build menu.
    icons: Rect,
    list: Rect,
    bar: Rect,
    search: Rect,
    /// The fields of the filters.
    fields: [Rect; 3],
    picture: Rect,
    about: Rect,
    outline: Rect,
    tree: Rect,
    images: Rect,
    text: Rect,
    /// The files that the object needs.
    table: Rect,
}

struct State {
    window: Cell<Pointer>,
    tell: Sender<Told>,
    wants: ModelRequests<Wanted>,
    asks_facts: Sender<Asked>,
    asks_farm: Sender<farms::Asked>,
    /// The object that was asked about, and the answer.
    farm: RefCell<(String, farms::Known, farms::Ground)>,
    /// The list shows the build menu of the game, and which region of each game.
    is_built: Cell<bool>,
    include_game: Cell<bool>,
    region: Cell<[usize; 2]>,
    /// It is shown as rows, and how far its icons are scrolled down.
    built_rows: Cell<bool>,
    built_down: Cell<i32>,
    built: RefCell<Vec<(Which, build_menu::Read)>>,
    /// The answer to a search opens as soon as the build menu is read.
    is_owed: Cell<bool>,
    /// The chains of each game, read when the first graph is seen, and what is added to them.
    chains: RefCell<Vec<(Which, chain::Read)>>,
    added: Cell<anno_files::helps::Added>,
    asks_piece: Sender<piece::Asked>,
    /// What the card says of a piece; None: it is about the whole object.
    piece: RefCell<Option<Box<piece::Shown>>>,
    smalls: strip::Smalls,
    about: About,
    card: Card,
    /// What a switch shows, for some seconds, and how the pictures come.
    note: Note,
    times: Note,
    /// The time under the mouse on the time line.
    pointed: Note,
    ring: Ring,
    images: Images,
    asks_images: Sender<images::Asked>,
    /// The pictures of the object are to be seen, and not its model.
    has_images: Cell<bool>,
    /// The picture that Blender made: of which object, and its file; and whether it is on show.
    still: RefCell<Still<Shelf>>,
    /// The camera is so far away that nothing of the object is drawn.
    is_gone: Cell<bool>,
    /// The pictures of the list are seen instead of the object.
    has_thumbs: Cell<bool>,
    /// A text is seen instead of either.
    has_text: Cell<Option<What>>,
    /// What the user has laid over a game.
    outside: RefCell<Option<outside::Outside>>,
    outside_request: outside::Requests,
    /// The last comparison of a mod with the style of the game.
    style: RefCell<Arc<Mutex<String>>>,
    /// The picture that is seen was opened from that list.
    from_table: RefCell<Option<(What, Chosen)>>,
    /// The file for which the program itself switched the work area on, and whether the fields or
    /// the user's own layout were seen before.
    area_for: RefCell<Option<(String, [bool; 2])>>,
    /// What the object plays first that is opened now.
    starts: Cell<Option<i64>>,
    /// The object that the animation on show belongs to, and its sequence.
    clip_on: RefCell<Option<(String, Option<i64>)>>,
    /// A lone model and the .cfg that it belongs to.
    owner: RefCell<Option<(String, String)>>,
    /// The button went down in the list: more rows are chosen by pulling.
    pulls_list: Cell<list::Pull>,
    /// What a search without an answer may have meant.
    meant: RefCell<Vec<Marked>>,
    /// The last search had none, and nothing was opened since.
    is_empty: Cell<bool>,
    texts: Texts,
    asks_texts: Sender<texts::Asked>,
    measures: RefCell<Option<[String; 2]>>,
    /// What the page says while an object is read; None: it takes no time yet.
    step: RefCell<Option<(String, f64)>>,
    /// Its "Opening …", and what is said once it is really drawn.
    drawn: RefCell<Option<[String; 2]>>,
    picked: RefCell<Picked>,
    opened: Cell<Opened>,
    sliced: Cell<SliceTool>,
    /// The list of its parts.
    outline: Outline,
    tree: tree::Tree,
    /// What the object on show can play.
    plays: RefCell<Plays>,
    news: Receiver<News>,
    reporter: Reporter,
    checking_updates: Cell<bool>,
    installs: RefCell<Vec<(Which, PathBuf)>>,
    search: Cell<Pointer>,
    fields: Cell<[Pointer; 3]>,
    filters: Filters,
    picture: Cell<Pointer>,
    letters: RefCell<Letters>,
    field: Cell<Pointer>,
    icons: Icons,
    which: Cell<Option<Which>>,
    shelves: RefCell<Vec<Arc<Shelf>>>,
    /// Those that are being read.
    reads: RefCell<Vec<Which>>,
    /// How far that is with one of them: so many of its archives, of so many.
    far: Cell<Option<(Which, usize, usize)>>,
    /// The games whose files could not be read.
    unread: RefCell<Vec<Which>>,
    list: List,
    parts: RefCell<Vec<Part>>,
    places: Cell<Places>,
    /// What the mouse is over.
    near: Cell<Option<usize>>,
    /// The part under the mouse that has a hint; it need not do anything.
    hinted: Cell<Option<usize>>,
    /// The row of the parts tree that the mouse is over, as the picture knows it.
    under_row: Cell<Option<anno_crowd::motion::alone::Place>>,
    /// The field to write in that the mouse is over.
    near_field: Cell<Pointer>,
    pressed: Cell<Option<Does>>,
    wheel: wheel::Wheel,
    /// The one on the screen, and when the last one went.
    hint: RefCell<Option<Box<Hint>>>,
    hint_gone: Cell<Option<Instant>>,
    /// The thumb of the list is held, so far below its upper edge.
    held: Cell<Option<i32>>,
    /// The knob of that slider is held; and whether what moves goes on afterwards.
    slides: Cell<Option<(Does, bool)>>,
    says: RefCell<String>,
    trails: RefCell<Trails>,
    object: RefCell<Option<Object>>,
    /// What the user picked for the objects that were on show, by game and file.
    picked_for: RefCell<HashMap<(&'static str, String), Picks>>,
    views: views::Views,
    page: Cell<Page>,
    is_listed: Cell<bool>,
    list_hidden: Cell<bool>,
    has_info: Cell<bool>,
    has_filters: Cell<bool>,
    now: Cell<menus::Now>,
    rests: Cell<bool>,
    /// The camera rides round the next scene that opens.
    rounds: Cell<bool>,
    /// Something of the object on show moves by itself (`Model::has_motion`).
    moves: Cell<bool>,
    /// The picture tries what holds it up.
    finds: Cell<bool>,
    /// The user walks through the list with the keys: all that it knows are for it then.
    is_walking: Cell<bool>,
    sounds: Sounds,
    /// Its page is open while `has_thumbs` is.
    listen: Listen,
    extract: Extract,
    /// The fields of the pages Extract and Output.
    entries: Fields,
    jobs: Jobs,
    /// Blender and what belongs to it. None: not looked for yet.
    programs: RefCell<Option<Programs>>,
    /// How the last job ended.
    summary: RefCell<String>,
    more_options: Cell<bool>,
    more_tools: Cell<bool>,
    /// How far the page Tools is scrolled.
    tools_down: Cell<i32>,
    extract_down: Cell<i32>,
    /// The check of the game unpacks some files as well.
    tries_files: Cell<bool>,
    kept: RefCell<Kept>,
    scenes: Scenes,
    arrange: Arrange,
    laying: plot::Laying,
    building: building::Building,
    judging: judging::Judging,
    /// The scene that was opened last of those saved in Blender.
    project: RefCell<Option<Project>>,
    lighting: Lighting,
    graphics: GraphicsPanel,
    shortcuts: Shortcuts,
    toured: toured::Toured,
    /// The style and the place that it has when it does not fill the screen.
    before: Cell<Option<(isize, Rect)>>,
    bar_rests: rests::Rests,
    /// So many rows at the lower edge of the picture show the bar.
    uncovered: Cell<i32>,
}

pub struct Desk {
    window: Pointer,
    state: Box<State>,
}

/// For a test: the program starts as on a computer where no launcher knows a game. A folder that the
/// settings name counts all the same.
const NO_GAMES: &str = "--no-games";

fn random_shows(kept: &Kept) -> bool {
    kept.get(SURPRISE) == Some("on")
}

/// Where the games are: first what the user chose, then what the launchers say. The first one of
/// each game is the one that is read.
fn installed(kept: &Kept) -> Vec<(Which, PathBuf)> {
    let launchers = match std::env::args().any(|own| own == NO_GAMES) {
        true => Vec::new(),
        false => installs::all(),
    };
    let own = [Which::Anno1800, Which::Anno117].into_iter().filter_map(|which| {
        let folder = PathBuf::from(kept.get(&format!("{FOLDER_OF}{}", is(which)))?);
        // One that is not recognised was named by the user when it was chosen.
        if installs::which(&folder).is_none() && folder.join("maindata").is_dir() {
            installs::says(&folder, which);
        }
        (installs::which(&folder) == Some(which)).then_some((which, folder))
    });
    let mut found: Vec<(Which, PathBuf)> = Vec::new();
    for own in own.chain(launchers) {
        if !found.iter().any(|one| installs::is_same(&one.1, &own.1)) {
            found.push(own);
        }
    }
    found
}

/// What each of them is called: with its folder where a game is there twice
/// (_format_install_labels of app/anno_rda_gui.py).
fn called(installs: &[(Which, PathBuf)]) -> Vec<String> {
    let label = |(which, folder): &(Which, PathBuf)| {
        if installs.iter().filter(|own| own.0 == *which).count() < 2 {
            return is(*which).to_string();
        }
        let name = folder.file_name().unwrap_or_default().to_string_lossy();
        format!("{} ({name})", is(*which))
    };
    installs.iter().map(label).collect()
}

/// How large a scene is, and what one can do there (budget_text in app/scene_layout.py; there is
/// no limit here that it could come near to).
fn scene_told(objects: usize, triangles: usize) -> String {
    let end = if objects == 1 { "" } else { "s" };
    let (objects, triangles) = (thousands(objects), thousands(triangles));
    format!("{objects} object{end} · {triangles} triangles · Shift+drag an object to move it")
}

/// It can be seen in 3D.
fn has_model(file: &str) -> bool {
    file.ends_with(".cfg") || file.ends_with(".rdm") || is_saved(file)
}

/// What the user wrote in that field.
fn text_of(field: Pointer) -> String {
    String::from_utf16_lossy(&letters_in(field)).trim().into()
}

pub(crate) fn is(which: Which) -> &'static str {
    match which {
        Which::Anno1800 => "Anno 1800",
        Which::Anno117 => "Anno 117: Pax Romana",
    }
}

/// Reads one model after the other. Of all that were wanted meanwhile only the last one counts.
fn reads(wanted: &Receiver<(Weak<()>, Wanted)>, reporter: &Reporter) {
    let mut turn = 0;
    while let Ok((mut request, first)) = wanted.recv() {
        let mut is_same = first.picks.is_some();
        let mut own = first;
        for (id, next) in wanted.try_iter() {
            request = id;
            is_same &= next.picks.is_some(); // not when one between them is left out
            own = next;
        }
        if request.strong_count() == 0 {
            continue;
        }
        let Wanted {
            shelf,
            file,
            picks,
            before,
            starts,
            stands,
            floor,
            fresh,
            carts,
            is_wider,
            with,
        } = own;
        let picks = picks.unwrap_or_else(|| {
            let before = before.unwrap_or_default();
            Picks { sequence: starts.or(before.sequence), ..before }
        });
        let picks = Picks { on_ground: HAS_LAND.load(Relaxed), ..picks };
        turn += 1;
        let says = reporter.clone();
        let id = request.clone();
        steps::begins(
            turn,
            Box::new(move |own, share| says.tell(News::Step(id.clone(), own, share))),
        );
        let read = match file == SCENE {
            true => {
                let goes = carts.as_ref().map_or(&[][..], |own| &own.goes);
                shelf
                    .edited_scene(
                        &stands,
                        (&floor.0, &floor.1, floor.2.as_ref()),
                        &fresh,
                        goes,
                        Picks {
                            area: with == farms::With::Area,
                            chain_ground: carts.as_ref().is_some_and(|c| c.automatic),
                            ..picks
                        },
                    )
                    .map(|mut model| {
                        model.tour = carts.as_ref().and_then(|own| own.tour.clone());
                        model
                    })
            }
            false => farms::opened(&shelf, &file, picks, with).map(|mut model| {
                model.seen = portrait_view::of(&shelf, &file);
                model
            }),
        };
        steps::ends();
        let read = read.map(|mut model| {
            (model.plays.is_same, model.plays.is_wider) = (is_same, is_wider);
            Box::new(PreparedModel {
                plays: model.plays.clone(),
                moves: model.has_motion(),
                model: Box::new(model),
                streets: (file == SCENE).then_some(floor.0),
            })
        });
        reporter.tell(News::Shown(request, file, read));
    }
}

fn open_window() -> Result<Pointer, String> {
    let name = wide("AnnoAssetBrowser");
    // SAFETY: null is this program itself. The name ends with a 0 and lives through the call, which
    // copies the class; `answers` is there as long as the program.
    unsafe {
        SetProcessDpiAwarenessContext(ALL_SCALES);
        let module = GetModuleHandleW(null());
        let class = Class {
            size: size_of::<Class>() as u32,
            style: 0x8, // CS_DBLCLKS
            answers,
            class_extra: 0,
            window_extra: 0,
            module,
            icon: emblem::icon(64),
            cursor: LoadCursorW(null_mut(), ARROW),
            background: null_mut(),
            menu: null(),
            name: name.as_ptr(),
            small_icon: emblem::icon(16 * GetDpiForSystem() as usize / 96),
        };
        if RegisterClassExW(&class) == 0 {
            return Err(failed("the window's class"));
        }
        let scaled = |pixels: i32| pixels * GetDpiForSystem() as i32 / USUAL_DPI;
        let (across, down) = (scaled(WIDE), scaled(HIGH));
        let at = ANYWHERE;
        let window =
            makes_window(&name, WINDOW_TITLE, [0, OVERLAPPED], [at, at, across, down], null_mut());
        if window.is_null() { Err(failed("the window")) } else { Ok(window) }
    }
}

impl Desk {
    pub fn open(tell: Sender<Told>) -> Result<Self, String> {
        let window = open_window()?;
        let (says, news) = mpsc::channel();
        let (wants, wanted) = mpsc::channel();
        let reporter = Reporter { news: says, desk: window as isize };
        let by = reporter.clone();
        thread::spawn(move || reads(&wanted, &by));
        let (asks_facts, asked) = mpsc::channel();
        let by = reporter.clone();
        thread::spawn(move || about::reads(&asked, &by));
        let (asks_farm, asked) = mpsc::channel();
        let by = reporter.clone();
        thread::spawn(move || farms::reads(&asked, &by));
        let (asks_piece, asked) = mpsc::channel();
        let by = reporter.clone();
        thread::spawn(move || piece::reads(&asked, &by));
        let (asks_images, asked) = mpsc::channel();
        let by = reporter.clone();
        thread::spawn(move || images::reads(&asked, &by));
        let (asks_texts, asked) = mpsc::channel();
        let by = reporter.clone();
        thread::spawn(move || texts::reads(&asked, &by));
        let (orders, ordered) = mpsc::channel();
        let by = reporter.clone();
        thread::spawn(move || sounds::plays(&ordered, &by));
        let kept = Kept::read();
        let theme = THEMES.iter().position(|own| Some(own.name) == kept.get(THEME)).unwrap_or(0);
        let mut wishes = Wishes::default();
        let look = LOOKS.iter().find(|own| Some(own.0) == kept.get(GRID));
        let is_marked = kept.get(PLOT) != Some("off");
        let surprises = random_shows(&kept);
        let has_land = kept.get(LAND) != Some("off");
        HAS_LAND.store(has_land, Relaxed);
        let choices = [Sees::Plot(is_marked), Sees::Land(has_land), Sees::Surprise(surprises)];
        for own in look.map(|own| Sees::Grid(own.1)).into_iter().chain(choices) {
            wishes.take(own);
            let shown = match own {
                Sees::Grid(look) => Sees::Grid(menus::grid_for(None, look)),
                other => other,
            };
            let _ = tell.send(Told::Sees(shown));
        }
        let now = menus::Now {
            last_grid: wishes.grid.or(Some(Look::Game)),
            theme,
            // Until the user chooses it follows "Make text bigger" of Windows.
            is_larger: kept.get(LARGER).map_or_else(has_larger_text, |own| own == "on"),
            waits: VSync::of(kept.get(V_SYNC)),
            is_exploded: false,
            is_sliced: false,
            has_ground: false,
            deep: false,
            has_details: kept.get(DETAILS) == Some("on"),
            has_parts: false,
            counts: false,
            watches: false,
            has_object: false,
            is_cfg: false,
            saves_model: false,
            has_mesh: false,
            has_time: false,
            can_judge: false,
            is_favorite: false,
            trail: [false; 2],
            can_close_asset: false,
            which: None,
            on_show: None,
            farm: farms::Known::Nothing,
            ground: farms::Ground::Nothing,
            is_laid: false,
            is_laying: false,
            is_outside: false,
            can_close_preview: false,
            is_modded: false,
            has_style: false,
            wishes,
        };
        let dpi = GetDpiForWindow(window) as i32;
        let state = Box::new(State {
            window: Cell::new(window),
            tell,
            wants: ModelRequests::new(wants),
            asks_facts,
            asks_farm,
            farm: RefCell::default(),
            is_built: Cell::new(false),
            include_game: Cell::new(false),
            built_rows: Cell::new(false),
            built_down: Cell::new(0),
            region: Cell::default(),
            built: RefCell::default(),
            is_owed: Cell::new(false),
            chains: RefCell::default(),
            added: Cell::default(),
            asks_piece,
            smalls: strip::Smalls::default(),
            piece: RefCell::default(),
            about: About::default(),
            card: Card::new(),
            note: Note::new(false),
            times: Note::new(true),
            pointed: Note::new(false),
            ring: Ring::default(),
            images: Images::default(),
            asks_images,
            has_images: Cell::new(false),
            still: RefCell::default(),
            is_gone: Cell::new(false),
            has_thumbs: Cell::new(false),
            has_text: Cell::new(None),
            outside: RefCell::default(),
            outside_request: outside::Requests::default(),
            from_table: RefCell::default(),
            area_for: RefCell::default(),
            starts: Cell::default(),
            clip_on: RefCell::default(),
            owner: RefCell::default(),
            pulls_list: Cell::default(),
            meant: RefCell::default(),
            is_empty: Cell::new(false),
            texts: Texts::default(),
            asks_texts,
            measures: RefCell::default(),
            step: RefCell::default(),
            drawn: RefCell::default(),
            picked: RefCell::default(),
            opened: Cell::default(),
            sliced: Cell::default(),
            outline: Outline::default(),
            tree: tree::Tree::default(),
            plays: RefCell::default(),
            news,
            icons: Icons::new(reporter.clone()),
            reporter,
            checking_updates: Cell::new(false),
            installs: RefCell::new(installed(&kept)),
            search: Cell::new(null_mut()),
            fields: Cell::new([null_mut(); 3]),
            filters: Filters::default(),
            picture: Cell::new(null_mut()),
            letters: RefCell::new(Letters::new(dpi, now.is_larger)),
            field: Cell::new(null_mut()),
            which: Cell::new(None),
            shelves: RefCell::default(),
            reads: RefCell::default(),
            far: Cell::new(None),
            unread: RefCell::default(),
            list: List::default(),
            parts: RefCell::default(),
            places: Cell::default(),
            near: Cell::new(None),
            hinted: Cell::new(None),
            under_row: Cell::new(None),
            near_field: Cell::new(null_mut()),
            pressed: Cell::new(None),
            wheel: wheel::Wheel::default(),
            hint: RefCell::default(),
            hint_gone: Cell::new(None),
            held: Cell::new(None),
            slides: Cell::new(None),
            says: RefCell::default(),
            trails: RefCell::default(),
            object: RefCell::new(None),
            picked_for: RefCell::default(),
            views: views::Views::default(),
            page: Cell::new(Page::Assets),
            is_listed: Cell::new(false),
            list_hidden: Cell::new(false),
            has_info: Cell::new(kept.get(INFO) == Some("on")),
            has_filters: Cell::new(false),
            now: Cell::new(now),
            rests: Cell::new(false),
            rounds: Cell::new(false),
            style: RefCell::default(),
            moves: Cell::new(false),
            finds: Cell::new(false),
            is_walking: Cell::new(false),
            sounds: Sounds::new(orders),
            listen: Listen::default(),
            extract: Extract::new(),
            entries: Fields::new(),
            jobs: Jobs::default(),
            programs: RefCell::default(),
            summary: RefCell::default(),
            more_options: Cell::new(kept.get(MORE_OPTIONS) == Some("on")),
            more_tools: Cell::new(kept.get(MORE_TOOLS) == Some("on")),
            tools_down: Cell::new(0),
            extract_down: Cell::new(0),
            tries_files: Cell::new(true),
            kept: RefCell::new(kept),
            scenes: Scenes::default(),
            arrange: Arrange::default(),
            laying: plot::Laying::default(),
            building: building::Building::default(),
            judging: judging::Judging::default(),
            project: RefCell::new(None),
            lighting: Lighting::default(),
            graphics: GraphicsPanel::default(),
            shortcuts: Shortcuts::default(),
            toured: toured::Toured::default(),
            before: Cell::new(None),
            bar_rests: rests::Rests::new(),
            uncovered: Cell::new(0),
        });
        state.entries.make(window)?;
        state.make_search()?;
        state.reads_extract();
        state.card.make(window)?;
        state.card.opens(state.kept.borrow().get(CARD_SECTIONS).unwrap_or_default());
        state.note.make(window)?;
        state.times.make(window)?;
        state.pointed.make(window)?;
        state.texts.make(window)?;
        state.paint_frame();
        keeps_state(window, &raw const *state);
        Ok(Self { window, state })
    }

    /// The window in which the picture belongs.
    pub fn window(&self) -> Pointer {
        self.window
    }

    /// Keys of the window, also while the picture has the keyboard; whether it was one.
    pub fn takes(&self, message: &Message) -> bool {
        let state = &self.state;
        if message.kind == MOUSE_MOVE && message.window != self.window {
            state.nears_field(message.window);
        }
        if message.kind == DOUBLE_CLICK
            && message.window == state.entries.window(Field::Messages)
            && state.opens_said()
        {
            return true;
        }
        if message.kind != KEY_DOWN && message.kind != SYSTEM_KEY_DOWN {
            return false;
        }
        // A report has its own window; its keys are not for the picture.
        let root = GetAncestor(message.window, 2); // GA_ROOT
        if state.keys_of_graphics(root, message.word) {
            return true;
        }
        if state.lighting.is(root) {
            return state.keys_of_light(message);
        }
        if state.arrange.is(root) {
            return state.keys_of_arrange(message);
        }
        if state.shortcuts.is(root) {
            return state.shortcuts.takes(message.word);
        }
        if root != self.window {
            let held = [SHIFT, CONTROL].map(|own| GetKeyState(own) < 0);
            if paper::takes(root, message.word, held) {
                return true;
            }
            if message.word == ESCAPE {
                posts(root, CLOSE, 0, 0);
            }
            return false;
        }
        // Esc puts a hint away and does nothing else then.
        if state.hides_hint() && message.word == ESCAPE {
            return true;
        }
        let is_held = |key: i32| GetKeyState(key) < 0;
        let (key, writes) = (message.word, message.window == state.search.get());
        let field = state.fields.get().iter().position(|&own| own == message.window);
        let entry = state.entries.of(message.window);
        // What is written into has its keys for itself (`_hotkey` of app/anno_rda_gui.py).
        let is_written = writes || field.is_some() || entry.is_some();
        if is_held(CONTROL) {
            match u8::try_from(key) {
                Ok(b'K') => state.does(Does::Find),
                Ok(b'B' | b'D' | b'O' | b'Q') if is_written => {}
                Ok(b'F') if state.page.get() == Page::Output => {
                    state.entries.takes_keys(Field::Find);
                }
                Ok(b'F') if state.places.get().text.right > 0 || state.has_table() => {
                    state.entries.takes_keys(Field::InText);
                }
                Ok(b'F') => state.looks_for(),
                Ok(b'A') if entry.is_some() => {
                    entry.into_iter().for_each(|own| state.entries.select_all(own));
                }
                Ok(b'D') => state.does(Does::Star),
                Ok(b'Z') if state.undoes().is_some() && field.is_none() && !writes => {
                    if entry.is_some() {
                        return false;
                    }
                    state.does(Does::Scene(scenes::Act::Undo));
                }
                Ok(b'B') => state.does(Does::List),
                Ok(b'Q') => state.does(Does::Quit),
                Ok(b'O') => state.does(Does::GameFolder),
                Ok(b'C') if state.has_table() && state.texts.table.has_keys.get() => {
                    let own = state.texts.table.paths();
                    if !own.is_empty() {
                        state.copies(&own.join("\n"));
                    }
                }
                Ok(b'C') if [self.window, state.picture.get()].contains(&message.window) => {
                    state.does(Does::CopyPicture);
                }
                _ if matches!(key, PAGE_DOWN | PAGE_UP) && state.now.get().is_exploded => {
                    let more = if key == PAGE_DOWN { 1 } else { -1 };
                    let _ = state.tell.send(Told::Opens(Opens::Floors(more)));
                }
                _ if message.window == self.window => {
                    return state.turns_picture(key as u32 | OPPOSITE);
                }
                _ => return false,
            }
            return true;
        }
        if is_held(ALT) {
            match key {
                LEFT | RIGHT if is_written => return false,
                LEFT => state.does(Does::Neighbour(false)),
                RIGHT => state.does(Does::Neighbour(true)),
                _ if key == usize::from(b'F') => state.does(Does::Menu),
                _ if key == usize::from(b'R') => state.opens_menu(menus::EXTRACTION),
                _ if key == usize::from(b'V') => state.opens_menu("Appearance"),
                // With a model on show, Alt+H brings back what is hidden.
                _ if key == usize::from(b'H') && !state.sees_model() => state.opens_menu("Help"),
                _ if key == usize::from(b'H') => state.does(Does::Part(Of::All)),
                _ => return false,
            }
            return true;
        }
        if key == TAB && (writes || field.is_some() || entry.is_some()) {
            Fields::goes_on(self.window, message.window, is_held(SHIFT));
            return true;
        }
        let is_free = !writes && field.is_none() && entry.is_none();
        if is_free && key == TAB && message.window != state.texts.window() {
            state.ring.goes_on(&state.parts.borrow(), is_held(SHIFT));
            state.hinted.set(state.ring.part(&state.parts.borrow()));
            rings(self.window, HINT, hint::RESTS_MS);
            state.redraw();
            return true;
        }
        if is_free && state.keys_of_ring(key) {
            return true;
        }
        if let Some(entry) = entry {
            let own = match entry {
                Field::Find => Some(Act::FindsNext),
                Field::FindFile => Some(Act::Looks(Task::File)),
                Field::Layers => Some(Act::Looks(Task::Layers)),
                _ => None,
            };
            // F3 finds the next one also while a field of Output has the keys: Find, or the text
            // that it looks through.
            let texts = matches!(entry, Field::Find | Field::Messages | Field::Files);
            if texts && key == F3 && state.page.get() == Page::Output {
                state.does(Does::Extract(Act::FindsNext));
                return true;
            }
            let finds = own.is_some() && key == ENTER;
            if let Some(own) = own.filter(|_| finds) {
                state.does(Does::Extract(own));
            }
            if entry == Field::InText && state.has_table() {
                return state.keys_of_search(key);
            }
            if entry == Field::InText && key == ENTER {
                state.does(Does::Finds(!is_held(SHIFT)));
                return true;
            }
            if entry == Field::Parts && key == ESCAPE {
                state.does(Does::ClearParts);
                return true;
            }
            if entry == Field::InText && key == ESCAPE {
                state.entries.set(entry, "");
                SetFocus(state.texts.window());
                return true;
            }
            return finds; // the others belong to the text
        }
        if message.window == state.texts.window() {
            if key == ESCAPE {
                state.does(Does::Model);
            }
            return key == ESCAPE;
        }
        match key {
            // While something is written no key begins a job.
            F1 | F5 | F6 | F7 | F8 | F9 | F11 if writes || field.is_some() => return false,
            F1 => state.does(Does::Web(menus::MANUAL)),
            F3 if state.page.get() == Page::Output => state.does(Does::Extract(Act::FindsNext)),
            F3 if state.places.get().text.right > 0 => state.does(Does::Finds(!is_held(SHIFT))),
            F5 => state.does(Does::Extract(Act::Everything)),
            F6 => state.does(Does::Extract(Act::Trial)),
            F7 => state.does(Does::Extract(Act::Looks(Task::Game))),
            F8 => state.does(Does::Extract(Act::Looks(Task::Patched))),
            F9 => state.does(Does::Extract(Act::FolderSizes)),
            F11 => state.does(Does::FullScreen),
            F12 => state.does(Does::SavePicture),
            ESCAPE if state.before.get().is_some() => state.does(Does::FullScreen),
            ESCAPE | BACKSPACE
                if !writes
                    && field.is_none()
                    && state.sees_images()
                    && (key == ESCAPE || state.images.alone().is_some()) =>
            {
                let left = state.images.alone().filter(|_| state.sees_pictures());
                let from_table = state.from_table.borrow().is_some();
                state.does(match from_table {
                    true if state.has_thumbs.get() => Does::Table,
                    _ if state.images.is_of_part() => Does::Model,
                    _ if state.images.path().is_some() => Does::Images,
                    _ => Does::Model,
                });
                if let Some(own) = left.filter(|_| state.sees_pictures()) {
                    state.ring.stands_at(Does::Image(own));
                    state.images.sees(own);
                    state.lay_out();
                }
            }
            LEFT | RIGHT
                if !writes
                    && field.is_none()
                    && state.sees_pictures()
                    && let Some(own) = state.images.beside(key == RIGHT) =>
            {
                state.does(Does::Image(own));
            }
            ESCAPE if writes && text_of(state.search.get()).is_empty() => {
                SetFocus(self.window);
                state.does(Does::List);
            }
            ESCAPE if writes => state.does(Does::ClearSearch),
            // The first answer, and one can go on writing.
            ENTER if writes => state.opens_first(),
            DOWN if writes => {
                SetFocus(self.window);
                state.moves(DOWN);
            }
            _ if writes => return false,
            // What is chosen in the open model goes first: Esc must not end a job by mistake.
            ESCAPE
                if field.is_none()
                    && state.now.get().is_exploded
                    && !state.sees_images()
                    && state.picked.borrow().chosen.is_some() =>
            {
                let _ = state.tell.send(Told::Opens(Opens::Back));
            }
            ESCAPE if field.is_some() => {
                state.show_filters();
                SetFocus(self.window);
            }
            ESCAPE if state.jobs.runs() => state.does(Does::Extract(Act::Stop)),
            ENTER if let Some(field) = field => state.filters_by(field, &text_of(message.window)),
            DOWN if let Some(field) = field.filter(|&own| own != TYPES) => {
                state.does(Does::Choices(field));
            }
            _ if field.is_some() => return false,
            _ if types(b'?', key, is_held(SHIFT)) => state.does(Does::Keys),
            SPACE if state.listen.is_open() && state.page.get() == Page::Assets => {
                state.does(Does::Listen);
            }
            _ if state.tree.has_keys.get() && state.keys_of_tree(key) => {}
            _ if state.outline.has_keys.get() && state.keys_of_parts(key) => {}
            _ if state.has_table() && state.keys_of_table(key) => {}
            SPACE => state.does(Does::Play),
            _ if key == DIVIDE || types(b'/', key, is_held(SHIFT)) => {
                state.does(Does::Part(Of::Alone));
            }
            POINT | PAD_POINT => state.does(Does::Part(Of::Zoom)),
            _ if key == usize::from(b'H') => state.does(Does::Part(Of::Hide)),
            _ if key == usize::from(b'N') && state.has_view() => state.does(Does::Parts),
            _ if key == usize::from(b'I') => state.does(Does::Info),
            _ if key == usize::from(b'E') => state.does(Does::Exploded),
            _ if key == usize::from(b'C') && state.building.is_on() => {
                state.does(Does::Building(building::Act::Copies));
            }
            _ if key == usize::from(b'M') && state.building.is_on() => {
                state.does(Does::Building(building::Act::Moves));
            }
            _ if key == usize::from(b'C') => state.does(Does::Slicing),
            ESCAPE if state.now.get().is_exploded => {
                let _ = state.tell.send(Told::Opens(Opens::Back));
            }
            ESCAPE if !writes && field.is_none() && state.is_holding() => {
                state.does(Does::Building(building::Act::Drops));
            }
            ESCAPE if !writes && field.is_none() && state.building.is_on() => {
                state.does(Does::Building(building::Act::Done));
            }
            ESCAPE => {
                let _ = state.tell.send(Told::Skips);
            }
            PAGE_UP | PAGE_DOWN
                if state.now.get().is_exploded
                    && (message.window != self.window || !state.is_walking.get()) =>
            {
                let by = if key == PAGE_UP { 1 } else { -1 };
                let _ = state.tell.send(Told::Opens(Opens::Beside(by)));
            }
            _ if key == usize::from(b'R') && state.building.is_on() => {
                let by = if is_held(SHIFT) { -1 } else { 1 };
                state.does(Does::Building(building::Act::Turns(by)));
            }
            _ if key == usize::from(b'V') && state.building.is_on() => {
                let by = if is_held(SHIFT) { -1 } else { 1 };
                state.does(Does::Building(building::Act::Looks(by)));
            }
            _ if key == usize::from(b'R') && state.laying.is_on() => {
                state.does(Does::Plot(plot::Act::Turns));
            }
            _ if key == usize::from(b'V') && state.laying.is_on() => {
                let by = if is_held(SHIFT) { -1 } else { 1 };
                state.does(Does::Plot(plot::Act::Looks(by)));
            }
            _ if key == usize::from(b'T') && state.now.get().is_exploded => {
                state.does(Does::Turntable);
            }
            // Without an object they would change what nobody sees, and the grid even for next time.
            _ if state.has_view()
                && let Some(own) = state.seen_by(key) =>
            {
                state.does(Does::Sees(own));
            }
            _ if message.window == self.window => return state.moves_or_turns(key),
            LEFT | RIGHT => state.does(Does::Frame(key == RIGHT)),
            _ => return false,
        }
        true
    }

    pub fn reporter(&self) -> Reporter {
        self.state.reporter.clone()
    }

    /// That is the picture; now all is there and can be seen.
    pub fn holds(&self, picture: Place) {
        let state = &self.state;
        state.picture.set(picture.pointer());
        let _ = state.tell.send(Told::Waits(state.now.get().waits));
        state.opens_any();
        placed::puts(self.window, state.kept.borrow().get(PLACE).unwrap_or_default());
        let is_smaller = state.kept.borrow().get(NOT_ZOOMED) == Some("on");
        ShowWindow(self.window, if is_smaller { SHOWN } else { MAXIMIZED });
        state.begins_tour();
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        forgets_state(self.window);
    }
}

/// An icon of the build menu with its frame, at 96 points an inch.
const ICON_TILE: i32 = 44;

/// How wide the list of assets is in a window so *wide*.
fn list_width(wide: i32) -> i32 {
    (wide as f32 * 0.28).clamp(386.0, 760.0) as i32
}

fn source_row(line: &mut bars::Line<'_>, title: &str, path: &str, color: u32) {
    line.end(Kind::Button, "Close mod preview", Some(Does::Outside(outside::Act::Back)));
    let label = Kind::Label(Font::Usual, color, Side::Left);
    let (top, left) = (line.top, line.left);
    let place = Rect { left, top, right: line.right - 6, bottom: top + line.letters.high };
    line.parts.push(Part::new(place, label, title, None).hinted(path));
}

impl State {
    fn theme(&self) -> &'static Theme {
        &THEMES[self.now.get().theme]
    }

    /// The game of what is on show, or of the list.
    fn game_shown(&self) -> Option<Which> {
        self.object.borrow().as_ref().map(|own| own.which).or(self.which.get())
    }

    /// How it stands for a menu that opens now.
    fn now(&self) -> menus::Now {
        let object = self.object.borrow();
        let is_favorite = object
            .as_ref()
            .is_some_and(|own| marked::holds(&marked::listed(&self.marked(STARRED).1), &own.file));
        let trail = self.which.get().map_or([false; 2], |which| self.trails.borrow().can(which));
        let (has_object, which) = (object.is_some(), self.which.get());
        let is_cfg = object.as_ref().is_some_and(|own| own.file.ends_with(".cfg"));
        // What plays is still that of the object before until this one is in the picture.
        let is_shown = object.as_ref().is_some_and(|own| own.is_shown);
        let plays = self.plays.borrow();
        // An object that has only effects has one triangle for the camera, that counts as none.
        let has_mesh = is_shown && plays.parts.iter().any(|own| own.triangles() > 0);
        let has_time = is_shown && plays.loops.is_some();
        let laid = |own: &Object| !plot::laid(own.which, &own.file).is_empty();
        let is_laid = object.as_ref().is_some_and(laid);
        let farm = self.farm.borrow();
        let is_asked = object.as_ref().is_some_and(|own| own.file == farm.0);
        let (farm, ground) = if is_asked { (farm.1, farm.2) } else { Default::default() };
        let may_have = |own: &Object| has_model(&own.file) && !own.is_shown && own.why.is_empty();
        let saves_model = has_mesh || object.as_ref().is_some_and(may_have);
        menus::Now {
            has_object,
            is_cfg,
            saves_model,
            has_mesh,
            has_time,
            can_judge: self.can_judge(),
            is_favorite,
            trail,
            can_close_asset: self.can_close_asset(),
            which,
            on_show: object.as_ref().map(|own| own.which).or(which),
            farm,
            ground,
            is_laid,
            is_laying: self.laying.is_on(),
            is_outside: self.can_analyze(),
            can_close_preview: self.has_outside(self.which.get())
                || self.outside_request.probing(self.which.get()),
            is_modded: self.is_modded(),
            has_style: self.has_style(),
            ..self.now.get()
        }
    }

    fn visible_grid(
        which: Option<Which>,
        requested: Option<Look>,
        building: bool,
        laying: bool,
    ) -> Option<Look> {
        if building || laying { None } else { menus::grid_for(which, requested) }
    }

    /// Hide the ordinary grid while the placement tool draws its own.
    fn send_grid(&self) {
        let requested = self.now.get().wishes.grid;
        let grid = Self::visible_grid(
            self.game_shown(),
            requested,
            self.building.is_on(),
            self.laying.is_on(),
        );
        let _ = self.tell.send(Told::Sees(Sees::Grid(grid)));
    }

    /// What a key changes in how the model is seen.
    fn seen_by(&self, key: usize) -> Option<Sees> {
        let own = self.now.get().wishes;
        Some(match u8::try_from(key).ok()? {
            b'L' => {
                // The next one: the times of the game's day, the studios, and the game again.
                let next = match (own.time(), own.world()) {
                    (Some(time), _) => {
                        Time::ALL.iter().position(|&own| own == time).map_or(0, |own| own + 1)
                    }
                    (None, name) => {
                        let at = WORLDS.iter().position(|own| Some(own.name) == name);
                        Time::ALL.len() + 1 + at.unwrap_or(0)
                    }
                };
                let studio = || WORLDS.get(next - Time::ALL.len());
                match Time::ALL.get(next) {
                    Some(&time) => Sees::Game(time),
                    None => studio().map_or(Sees::Game(Time::Day), |own| Sees::Studio(own.name)),
                }
            }
            b'5' | 0x65 => Sees::Perspective(!own.perspective), // that of the number pad too
            b'R' => Sees::InGame(!own.is_in_game()),
            b'W' => Sees::Wireframe(!own.wireframe),
            b'O' => Sees::Signs(!own.signs),
            b'G' if own.grid.is_some() => Sees::Grid(None),
            b'G' => Sees::Grid(self.now.get().last_grid),
            _ => return None,
        })
    }

    fn has(&self, which: Which) -> bool {
        self.installs.borrow().iter().any(|own| own.0 == which)
    }

    fn redraw(&self) {
        draws_anew(self.window.get(), None, false);
    }

    fn say(&self, what: String) {
        if !what.is_empty() && *self.says.borrow() != what {
            journal::notes(&what);
        }
        let what = status::sentence(&status::plain(&what));
        let window = self.window.get();
        if what.is_empty() || status::lasts(&what) {
            KillTimer(window, SAYS);
        } else {
            rings(window, SAYS, status::SHOWN_MS);
        }
        *self.says.borrow_mut() = what;
        self.lay_out();
    }

    /// Its file is read, but the card may still take seconds for it: "Opening …" stays until then.
    fn says_when_drawn(&self, what: String) {
        let says = self.says.borrow().clone();
        if self.plays.borrow().is_same || !status::opens(&says) {
            return self.say(what);
        }
        self.drawn.replace(Some([says, what]));
    }

    /// The first picture of it is there. What was said since then stays: that it cannot be drawn.
    fn is_drawn(&self) {
        let Some([opening, what]) = self.drawn.take() else { return };
        if *self.says.borrow() == opening {
            self.say(what);
        }
    }

    fn keeps(&self, name: &str, value: &str) {
        let kept = self.kept.borrow_mut().set(name, value);
        if let Err(why) = kept {
            self.say(why);
        }
    }

    /// A field to write in.
    fn make_field(&self) -> Result<Pointer, String> {
        let class = wide("EDIT");
        let own = {
            let window = self.window.get();
            let style = CHILD | EDIT;
            makes_window(&class, "", [0, style], [0, 0, 0, 0], window)
        };
        if own.is_null() { Err(failed("a field to write in")) } else { Ok(own) }
    }

    fn make_search(&self) -> Result<(), String> {
        let own = self.make_field()?;
        self.search.set(own);
        self.fields.set([self.make_field()?, self.make_field()?, self.make_field()?]);
        self.show_filters();
        hints(own, "Search by name or GUID");
        self.letter_search();
        Ok(())
    }

    /// The search and the fields of the filters.
    fn writing(&self) -> [Pointer; 4] {
        let [folder, types, archive] = self.fields.get();
        [self.search.get(), folder, types, archive]
    }

    /// What is in force stands in the fields.
    fn show_filters(&self) {
        for (number, own) in self.fields.get().into_iter().enumerate() {
            labels(own, &self.filters.shown(number));
        }
    }

    fn filters_by(&self, field: usize, text: &str) {
        self.filters.takes(field, text);
        self.show_filters();
        self.lists();
        self.opens_first();
    }

    /// What can be chosen beside that field.
    fn offers(&self, field: usize) {
        let Some(shelf) = self.shelf() else { return };
        let all = if field == FOLDER {
            let mut limits = self.filters.limits();
            limits.folder.clear();
            filters::folders(&self.asset_list(&shelf, &self.asked(), &limits))
        } else {
            let mut own: Vec<String> = shelf.game.archive_names().map(String::from).collect();
            own.sort_by_key(|own| filters::by_number(own));
            own
        };
        self.filters.offers(field, &text_of(self.fields.get()[field]), all);
    }

    fn letter_search(&self) {
        let font = self.letters.borrow().font(Font::Usual) as usize;
        for own in self.writing() {
            gives_font(own, font as Pointer);
        }
        self.entries.letter(&self.letters.borrow());
    }

    /// The parts that Windows draws have the colours of the theme as well.
    fn paint_frame(&self) {
        let theme = self.theme();
        let is_dark = i32::from(theme.name != "light");
        {
            sets_frame(self.window.get(), DARK_TITLE, is_dark);
            let before = self.field.replace(CreateSolidBrush(theme.field));
            if !before.is_null() {
                DeleteObject(before);
            }
            for own in self.writing() {
                draws_anew(own, None, true);
            }
        }
        self.entries.paint(theme);
        self.texts.paints((theme, &self.letters.borrow()));
    }

    /// The letters as large as the screen and the user want them.
    fn scale(&self) {
        let dpi = GetDpiForWindow(self.window.get()) as i32;
        let own = Letters::new(dpi, self.now.get().is_larger);
        let before = self.letters.replace(own);
        self.letter_search(); // before the font goes that it had
        self.texts.paints((self.theme(), &self.letters.borrow()));
        drop(before);
        self.lay_out();
        self.scales_light(0);
        self.scales_arrange(0);
        self.scales_graphics(0);
    }

    fn inside(&self) -> Rect {
        let mut inside = Rect::default();
        GetClientRect(self.window.get(), &mut inside);
        inside
    }

    /// Put all parts at their places.
    fn lay_out(&self) {
        if self.listen.is_open() && !self.has_thumbs.get() {
            self.listen.closes(); // something else is there now
        }
        self.sounds.hides(self.sees_images());
        crate::window::EMPTY.store(self.theme().back, Relaxed);
        let inside = self.inside();
        let (mut parts, mut places) = (Vec::new(), Places::default());
        let (mut entries, mut bar) = (Vec::new(), 0);
        if self.before.get().is_some() {
            places.picture = rests::picture_of(inside); // it covers the rest, but for a row
            bar = self.lay_bar(&mut parts, inside);
        } else {
            entries = self.lay_parts(&mut parts, &mut places, inside);
        }
        let has_object = self.object.borrow().as_ref().is_some_and(|own| own.is_shown);
        let shows = |own: Pointer, place: Rect| {
            let is_seen = place.right > place.left && place.bottom > place.top;
            if is_seen {
                let (wide, high) = (place.right - place.left, place.bottom - place.top);
                let (x, y) = (place.left, place.top);
                SetWindowPos(own, null_mut(), x, y, wide, high, NO_ACTIVATE_NO_ORDER);
            }
            ShowWindow(own, if is_seen { 4 } else { 0 }); // SW_SHOWNOACTIVATE, SW_HIDE
        };
        shows(self.search.get(), places.search);
        self.entries.lay(&entries, &self.letters.borrow(), self.window.get());
        for (own, place) in self.fields.get().into_iter().zip(places.fields) {
            shows(own, place);
        }
        shows(self.picture.get(), if has_object { places.picture } else { Rect::default() });
        self.uncovers(inside, if self.bar_rests.sees_bar.get() { bar } else { 0 });
        shows(self.texts.window(), places.text);
        let above = Rect { bottom: places.picture.bottom - bar, ..places.picture };
        self.lay_card(if has_object { above } else { Rect::default() });
        self.tells_names();
        {
            let letters = self.letters.borrow();
            parts.iter_mut().for_each(|own| own.fits(&letters));
        }
        *self.parts.borrow_mut() = parts;
        self.places.set(places);
        self.lay_notes();
        self.near.set(self.part_under_mouse());
        self.hinted.set(None);
        self.redraw();
    }

    /// What the mouse rests on while the window is laid anew.
    fn part_under_mouse(&self) -> Option<usize> {
        let (window, mut at) = (self.window.get(), Point::default());
        if GetCursorPos(&mut at) == 0 || WindowFromPoint(at) != window {
            return None; // another window is above it
        }
        ScreenToClient(window, &mut at);
        self.part_at(at.x, at.y)
    }

    /// In full screen: the bar of the player over the lower edge of the picture; how high it is.
    fn lay_bar(&self, parts: &mut Vec<Part>, inside: Rect) -> i32 {
        let (letters, plays) = (self.letters.borrow(), self.plays.borrow());
        let (wide, high) = (inside.right, inside.bottom);
        let look = (&*letters, self.theme());
        let top = bars::player(parts, look, (wide, high), &self.playing(&plays));
        let top = self.building.lay(parts, look, (wide, top));
        high - self.laying.lay(parts, look, (wide, top))
    }

    /// The picture leaves its lowest *bar* rows of pixels to what is under it.
    fn uncovers(&self, inside: Rect, bar: i32) {
        if self.uncovered.replace(bar) != bar {
            let region = match bar {
                0 => null_mut(), // all of it is seen
                _ => CreateRectRgn(0, 0, inside.right, inside.bottom - bar),
            };
            SetWindowRgn(self.picture.get(), region, 1);
        }
    }

    /// Where the picture that is seen alone was opened, and what leads there.
    fn back_of_picture(&self, object: Option<&Object>) -> Option<(String, Does)> {
        if self.images.is_of_part() {
            return Some(("← 3D view".into(), Does::Model));
        }
        if let Some((own, _)) = &*self.from_table.borrow() {
            return Some((format!("← {}", own.title()), Does::Table));
        }
        if self.has_thumbs.get() {
            let is_one = object.is_some_and(|own| images::is_picture(&own.file));
            return (!is_one).then(|| ("← Images".into(), Does::Images));
        }
        Some((format!("← {}", object?.lead.name), Does::Images))
    }

    /// Blender has made a *picture* of the object *file*: it is shown when that is still open.
    fn gets_still(&self, file: String, picture: PathBuf) {
        let Some(shelf) = self.shelf() else { return };
        if self.still.borrow_mut().finish(&shelf, &file, picture) {
            self.shows_still();
        }
    }

    fn shows_still(&self) {
        let Some(shelf) = self.shelf() else { return };
        let Some(file) = self.object.borrow().as_ref().map(|own| own.file.clone()) else { return };
        let Some(picture) = self.still.borrow().for_asset(&shelf, &file).cloned() else {
            return;
        };
        let which = shelf.which();
        if !self.images.shows_still(which, &file, &picture) {
            return self.say(format!("The image cannot be read: {}", picture.display()));
        }
        self.has_text.set(None);
        self.has_thumbs.set(false);
        self.has_images.set(true);
        self.page.set(Page::Assets);
        self.lay_out();
    }

    /// Pictures are where the object would be.
    fn sees_pictures(&self) -> bool {
        self.has_text.get().is_none() && (self.has_images.get() || self.has_thumbs.get())
    }

    /// The archive of a file that is no model on show, its size, and what is known of it.
    fn comes_from(&self, own: &Object) -> String {
        let Some(shelf) = self.shelf_of(own.which) else { return String::new() };
        let mut line = images::from(&shelf.game, &own.file);
        let about = if self.has_text.get().is_some() {
            self.texts.about()
        } else if self.listen.is_open() {
            self.listen.facts()
        } else if self.sees_pictures() {
            let (models, images) = (self.plays.borrow().models.len(), self.images.files().len());
            return format!("this cfg only   |   {models} models · {images} unique images");
        } else if own.why.is_empty() && !own.is_shown {
            "loading…".into()
        } else {
            String::new()
        };
        if !about.is_empty() {
            line += &format!("   |   {about}");
        }
        line
    }

    /// Pictures or a text are where the object would be.
    fn sees_images(&self) -> bool {
        self.has_text.get().is_some() || self.sees_pictures()
    }

    /// The text of that object, and under it the bar to look for words.
    fn lay_text(
        &self,
        parts: &mut Vec<Part>,
        places: &mut Places,
        own: &Object,
        what: What,
        free: Rect,
    ) -> Vec<(Field, Rect)> {
        let (letters, theme) = (&*self.letters.borrow(), self.theme());
        if let Some(shelf) = self.shelf_of(own.which) {
            let region = self.plays.borrow().region.clone();
            self.texts.follows(shelf, &own.file, (what, region), &self.asks_texts);
        }
        let Rect { left, right, .. } = free;
        parts.push(Part::new(free, Kind::Fill(theme.field), "", None));
        if !self.texts.is_there() {
            let words = match what {
                What::Source => "Loading the file…",
                What::Needs { .. } => "Collecting asset dependencies…",
                What::Changes => "Comparing with the original asset…",
                What::Kit => "Loading shared regional files…",
                What::Users => "Finding buildings that use this file…",
            };
            let kind = Kind::Label(Font::Bold, theme.text, Side::Middle);
            parts.push(Part::new(free, kind, words, None));
            return Vec::new();
        }
        let is_table = self.texts.is_table();
        let hint = if is_table { "Find a file (Ctrl+F)" } else { "Find in this text (Ctrl+F)" };
        self.entries.hints(Field::InText, hint);
        let above = free.bottom - letters.high - 9;
        let bar = Rect { top: above, ..free };
        parts.push(Part::new(bar, Kind::Fill(theme.bar), "", None));
        let rule = Rect { bottom: above + 1, ..bar };
        parts.push(Part::new(rule, Kind::Fill(theme.line), "", None));
        let (top, bottom) = (above + 5, above + 5 + letters.high);
        let wide = letters.wide("Find in this text (Ctrl+F)", Font::Usual) + 50;
        let field = Rect { left: left + 8, top, right: (left + 8 + wide).min(right - 8), bottom };
        parts.push(Part::new(field, Kind::Field, "", None));
        if is_table {
            let wide = letters.wide("Full report", Font::Usual) + 20;
            let report = Rect { left: right - 8 - wide, top, right: right - 8, bottom };
            let does = Some(Does::FullReport);
            parts.push(Part::new(report, Kind::Button, "Full report", does));
            let place = Rect { left: field.right + 12, right: report.left - 8, ..report };
            let kind = Kind::Label(Font::Usual, theme.soft, Side::Left);
            parts.push(Part::new(place, kind, self.texts.summary(), None));
            places.table = Rect { bottom: above, ..free };
            return vec![(Field::InText, field)];
        }
        let mut at = field.right + 4;
        for (sign, is_next) in [("‹", false), ("›", true)] {
            let place = Rect { left: at, top, right: at + letters.high, bottom };
            parts.push(Part::new(place, Kind::Button, sign, Some(Does::Finds(is_next))));
            at = place.right + 4;
        }
        let place = Rect { left: at + 8, top, right: right - 8, bottom };
        let count = self.texts.count(&self.entries.text(Field::InText));
        let soft = |side| Kind::Label(Font::Usual, theme.soft, side);
        parts.push(Part::new(place, soft(Side::Left), count, None));
        parts.push(Part::new(place, soft(Side::Right), self.texts.about(), None));
        let beside = self.texts.numbers(letters).max(10);
        places.text = Rect { left: left + beside, top: free.top + 6, right, bottom: above };
        vec![(Field::InText, field)]
    }

    fn has_table(&self) -> bool {
        self.places.get().table.right > 0
    }

    /// Open a file of the table; a picture leads back to it.
    fn opens_used(&self, file: Option<String>) {
        let (Some(file), Some(shelf)) = (file, self.shelf()) else { return self.redraw() };
        if self.shows_alone(&file) {
            return;
        }
        // A picture becomes the object: the way back leads to the one that has the table.
        let what = self.has_text.get().filter(|_| images::is_picture(&file));
        let own = self.object.borrow().as_ref().map(|own| (own.lead.clone(), own.file.clone()));
        let own = own.map(|(lead, file)| Chosen { lead, file });
        self.shows(Some(Chosen { lead: leads::of(&shelf, &file), file }));
        self.from_table.replace(what.zip(own));
    }

    /// A key while the table is seen, for it; whether it was one of its own.
    fn keys_of_table(&self, key: usize) -> bool {
        let table = &self.texts.table;
        if !table.has_keys.get() {
            return false;
        }
        let (is_one, file) = { table.key(key, &self.places.get().table, &self.letters.borrow()) };
        if is_one {
            self.opens_used(file);
        }
        is_one
    }

    /// A key in the search over the table.
    fn keys_of_search(&self, key: usize) -> bool {
        match key {
            ENTER | DOWN => {
                SetFocus(self.window.get());
                self.texts.table.enters(&self.places.get().table, &self.letters.borrow());
                self.redraw();
            }
            ESCAPE if self.entries.text(Field::InText).is_empty() => self.does(Does::Model),
            ESCAPE => self.entries.set(Field::InText, ""),
            _ => return false,
        }
        true
    }

    /// The text field tells of the mouse; whether it is to do nothing itself.
    fn hears_text(&self, own: rich::Told) -> bool {
        let rich::Told { kind, word, long, .. } = own;
        let (x, y) = (i32::from(long as u16 as i16), i32::from((long >> 16) as u16 as i16));
        match kind {
            MOUSE_MOVE if word & 1 == 0 => {
                let which = self.object.borrow().as_ref().map(|own| own.which);
                let Some(shelf) = which.and_then(|own| self.shelf_of(own)) else { return false };
                let is_link = self.texts.nears(x, y, &shelf.game);
                if is_link {
                    SetCursor(LoadCursorW(null_mut(), HAND));
                }
                return is_link;
            }
            LEFT_DOWN => self.texts.presses(x, y),
            // It must have done all it does itself before its text goes.
            LEFT_UP if self.texts.releases(x, y).is_some() => {
                posts(self.window.get(), LINK, 0, 0);
            }
            RIGHT_UP => {
                let mut at = Point { x, y };
                ClientToScreen(self.texts.window(), &mut at);
                posts(self.window.get(), LINK, 1, at.x as u16 as isize | (at.y as isize) << 16);
            }
            _ => {}
        }
        false
    }

    /// Ask for what the game says of that object, once.
    fn asks_about(&self, own: &Object) {
        if own.file == SCENE {
            // It is known here, and another one with each change of the scene.
            if let Some(shelf) = self.shelf_of(own.which) {
                self.about.follows(SCENE);
                let mut told = scenes::about(&shelf, &self.stands(), self.scenes.chain().as_ref());
                if own.which == Which::Anno1800
                    && let Some(text) = self.plays.borrow().rails.clone()
                {
                    told.lines.push(anno_files::facts::Line { label: "Rails", text, copies: None });
                }
                self.about.hears(SCENE, Ok(Some(told)));
            }
            return;
        }
        if self.about.follows(&own.file)
            && let Some(shelf) = self.shelf_of(own.which)
        {
            // Its thread is there as long as this window.
            let _ = self.asks_facts.send((shelf, own.file.clone()));
        }
    }

    /// Whether the switches "Fields and modules" and "Work area and trees" are of use for it.
    fn asks_farm(&self, own: &Object) {
        let is_scene = own.file == SCENE;
        let is_asked = is_scene || own.file.ends_with(".cfg");
        let shelf = self.shelf_of(own.which).filter(|_| is_asked);
        let known = match shelf.is_some() {
            true if is_scene => (farms::Known::Nothing, farms::Ground::Asked),
            true => (farms::Known::Asked, farms::Ground::Asked),
            false => Default::default(),
        };
        let stands = if is_scene { self.stands() } else { Vec::new() };
        self.farm.replace((own.file.clone(), known.0, known.1));
        if let Some(shelf) = shelf {
            // Its thread is there as long as this window.
            let _ = self.asks_farm.send((shelf, own.file.clone(), stands));
        }
    }

    /// The card stands in the picture while the exploded view is on.
    fn lay_card(&self, picture: Rect) {
        if let Some(own) = self.card_of_building().filter(|_| picture.right > picture.left) {
            let look = (self.theme(), self.own_letters());
            return self.card.tells(look, picture, &own, &self.smalls);
        }
        let object = self.object.borrow();
        let now = self.now.get();
        let is_seen = now.is_exploded && now.wishes.facts && picture.right > picture.left;
        let Some(own) = object.as_ref().filter(|_| is_seen) else { return self.card.hides() };
        self.asks_about(own);
        let shelf = self.shelf_of(own.which);
        let icon = |icon: &str, size: i32| self.icons.give(shelf.as_ref()?, icon, size);
        let look = (self.theme(), self.own_letters());
        if let Some(own) = self.piece.borrow().as_ref() {
            return self.card.tells(look, picture, own, &self.smalls);
        }
        let known = self.about.with(|file, facts| {
            let measures = self.measures.borrow();
            let plays = self.plays.borrow();
            let facts = (facts, measures.as_ref(), &*plays.about);
            let plain = card::plain(&plays.summary);
            let stem = own.lead.name.rsplit_once('.').map_or(&*own.lead.name, |own| own.0);
            let called = headline(&titles::words(stem));
            let outside = self.tells_outside(shelf.as_ref(), file);
            let more = (plain, outside.as_deref());
            self.card.shows(look, picture, (&called, file), facts, more, &icon);
        });
        if known.is_none() {
            self.card.hides(); // nothing is read yet
        }
    }

    /// Texture *number* of the card's piece, as large as the picture.
    fn enlarges(&self, number: usize) {
        let piece = self.piece.borrow();
        let lines = piece.iter().flat_map(|own| &own.top);
        let found = lines
            .filter_map(|own| match own {
                piece::Line::Pictures(_, own) => own.large(number),
                _ => None,
            })
            .next();
        let object = self.object.borrow();
        if let (Some(files), Some(own)) = (found, object.as_ref())
            && let Some(shelf) = self.shelf_of(own.which)
        {
            self.images.enlarges((shelf, &self.asks_images), &own.file, files);
            self.has_images.set(true);
        }
        drop((object, piece));
        self.lay_out();
    }

    /// The card is about that piece now, once its files are read.
    fn hears_about(&self, own: Option<Box<Piece>>) {
        let object = self.object.borrow();
        let shelf = object.as_ref().and_then(|own| self.shelf_of(own.which));
        if let (Some(own), Some(shelf)) = (own, shelf) {
            // Its thread is there as long as this window.
            let _ = self.asks_piece.send((shelf, own));
            return;
        }
        drop(object);
        if self.piece.take().is_some() {
            self.lay_out();
        }
    }

    /// The picture hears how the object is called and how names look now.
    fn tells_names(&self) {
        let object = self.object.borrow();
        let Some(own) = object.as_ref() else { return };
        let known = self.about.with(|file, facts| {
            let facts = facts.filter(|_| file == own.file)?;
            let others = facts.entry.iter().filter(|own| own.label == ASSET_NAME);
            Some((facts.name.clone(), others.map(|own| own.text.clone()).collect()))
        });
        let (name, others) = known.flatten().unwrap_or_default();
        let (theme, now) = (self.theme(), self.now.get());
        let dpi = GetDpiForWindow(self.window.get()) as i32;
        let told = naming::Told {
            file: own.file.clone(),
            name,
            others,
            look: naming::Look {
                dpi,
                is_larger: now.is_larger,
                usual: [theme.soft, theme.bar],
                marked: [theme.text, theme.back],
            },
            taken: self.card.taken(),
        };
        if naming::tells(told) {
            let _ = self.tell.send(Told::Names);
        }
    }

    /// Put them all there; where the fields of the pages are.
    fn lay_parts(
        &self,
        parts: &mut Vec<Part>,
        places: &mut Places,
        inside: Rect,
    ) -> Vec<(Field, Rect)> {
        let (letters, theme) = (&*self.letters.borrow(), self.theme());
        let inside = self.jobs.lay(parts, (letters, theme), inside);
        let (wide, mut high) = (inside.right, inside.bottom);
        let installs = self.installs.borrow();
        let at = installs.iter().position(|own| Some(own.0) == self.which.get());
        let game = at.map_or("No game found".into(), |at| called(&installs)[at].clone());
        drop(installs);
        let game = game.as_str();
        let look = (letters, theme);
        let mut top = bars::top(parts, look, wide, (self.page.get(), game, &self.says.borrow()));
        if let (Some(at), Some(own)) =
            (at, parts.iter_mut().rfind(|own| own.does == Some(Does::Games)))
        {
            let (which, folder) = &self.installs.borrow()[at];
            let other = "Use Games and tools > Choose game folder… to select another installation.";
            own.hint = Some(format!("{}\n{}\n{other}", is(*which), folder.display()).into());
        }
        let whole = Rect { top, ..inside };
        match self.page.get() {
            Page::Extract => {
                let has_more = self.more_options.get();
                let command = if has_more { self.command() } else { String::new() };
                let (which, is_busy) = (self.which.get(), self.jobs.runs());
                let now = Stands { which, has_more, is_busy, command };
                let mut page = pages::Page { parts, letters, theme };
                let down = self.extract_down.get();
                let (fields, over) = page.extract(whole, &self.extract, &now, down);
                self.extract_down.set(down.min(over));
                // Only when it changed, or what the user marked in it would be lost.
                if self.entries.text(Field::Command) != now.command {
                    self.entries.set(Field::Command, &now.command);
                }
                return fields;
            }
            Page::Tools => {
                let now = pages::Tools {
                    has_more: self.more_tools.get(),
                    tries_files: self.tries_files.get(),
                    is_busy: self.jobs.runs(),
                    usual: checks::usual(self.which.get()).map(|own| own.0),
                    programs: self.programs(),
                };
                let mut page = pages::Page { parts, letters, theme };
                let (fields, over) = page.scrolled_tools(whole, &now, self.tools_down.get());
                self.tools_down.set(self.tools_down.get().min(over));
                return fields;
            }
            Page::Output => {
                let (summary, own) = (self.summary.borrow(), &self.extract);
                let is_busy = self.jobs.runs();
                return pages::Page { parts, letters, theme }.output(whole, own, &summary, is_busy);
            }
            Page::Assets => {}
        }
        let has_no_answer = self.has_no_answer();
        let object = self.object.borrow();
        let object = object.as_ref().filter(|_| !has_no_answer);
        if self.now.get().has_details {
            let (plays, picked) = (self.plays.borrow(), self.picked.borrow());
            let is_seen = object.is_some_and(|own| own.is_shown);
            let picture = self.images.facts().filter(|_| self.sees_pictures());
            let gone = format!("{}  |  The whole object {TOO_FAR}", plays.summary);
            let summary = match &picture {
                Some(own) => own.as_str(),
                None if is_seen && !self.sees_images() && self.is_gone.get() => gone.as_str(),
                None if is_seen && !self.sees_images() => plays.summary.as_str(),
                None => &object.map(|own| self.comes_from(own)).unwrap_or_default(),
            };
            let of_scene = self.scene_told();
            let hint = match self.has_text.get() {
                Some(What::Source) => "Asset configuration (.cfg)",
                Some(What::Changes) => "Blender changes",
                Some(What::Kit) if self.texts.is_table() => {
                    "Shared regional files, most used first · \
                     Double-click a file to preview it"
                }
                Some(What::Users) if self.texts.is_table() => "Double-click a building to open it",
                Some(_) if self.texts.is_table() => "Double-click a file to preview it",
                Some(_) => "Asset dependencies and source archives",
                None if picture.is_some() => "",
                None if self.sees_images() => "Click an image to see it in full size",
                None if is_seen && !picked.says.is_empty() => picked.says.as_str(),
                None if is_seen && self.is_scene() => of_scene.as_str(),
                None if is_seen => {
                    "Drag: turn · Right-drag: move · Wheel: zoom · Click a part to inspect it"
                }
                None => "",
            };
            let notes = if is_seen { journal::problems() } else { Vec::new() };
            // That message only leads to the list of what is missing.
            let notes: Vec<_> = notes.into_iter().filter(|own| own != status::LOST).collect();
            high = bars::details(parts, look, (wide, high), (summary, &notes, hint));
        }
        let mut bottom = high;
        if let Some(own) = object {
            let shelf = self.shelf_of(own.which);
            let icon =
                shelf.as_ref().and_then(|shelf| self.icons.give(shelf, &own.lead.icon, bars::ICON));
            let still = self.still.borrow();
            let still = shelf.as_ref().and_then(|source| still.for_asset(source, &own.file));
            let still = still.map(|_| self.images.is_still() && self.sees_pictures());
            let sees_still = still == Some(true);
            let has_images = self.sees_pictures() && !sees_still;
            let is_open = (self.is_listed.get(), self.sees_info(), has_images);
            let text = (self.has_text.get(), !has_model(&own.file));
            let only = self.extract.only_images.get();
            let plays = self.plays.borrow();
            let is_empty = plays.models.is_empty() && plays.parts.is_empty();
            let no_model = own.is_shown && has_model(&own.file) && is_empty;
            // Neither a model nor an effect: nothing is there in 3D.
            let in_3d = (!no_model || !plays.signs.effects.is_empty()).then_some(no_model);
            drop(plays);
            let alone = self.images.path().filter(|_| has_images);
            let picture = alone.as_ref().map(|file| title::readable(file, own.which));
            let name = picture.as_deref().unwrap_or(&own.lead.name);
            let name = (name, alone.as_deref().unwrap_or(&own.file), icon);
            let of = if sees_still {
                None
            } else if self.sees_pictures() {
                let choice = self.images.choice().filter(|_| alone.is_none());
                choice.map(|own| (Kind::Button, own, Some(Does::ImageKinds)))
            } else {
                self.part_or_owner(own).filter(|_| self.has_text.get().is_none())
            };
            let (at, seen) = ((wide, top), (in_3d, still));
            let history = self.trails.borrow().can(own.which);
            top = bars::object(parts, look, at, name, (is_open, only), (text, seen), (of, history));
            let saves = parts.iter_mut().rev();
            let saves = saves.filter(|own| own.does == Some(Does::Extract(Act::Object)));
            for own in saves.take(1) {
                let to = self.output_folder();
                let to = to.map_or("a folder you choose".into(), |own| own.display().to_string());
                let what = "Save this object with its models and textures in";
                own.hint = Some(format!("{what}\n{to}").into());
            }
            if own.is_shown && !self.sees_images() {
                let plays = self.plays.borrow();
                bottom = bars::player(parts, look, (wide, high), &self.playing(&plays));
                bottom = self.building.lay(parts, look, (wide, bottom));
                bottom = self.laying.lay(parts, look, (wide, bottom));
            }
        }
        let mut free = Rect { left: 0, top, right: wide, bottom };
        if self.is_listed.get() {
            let across = list_width(wide);
            // As high as the window: the bar under the picture is only as wide as the picture.
            self.lay_list(parts, places, Rect { right: across, ..free });
            free.left = across + 1;
        }
        if self.has_info.get()
            && let Some(own) = object
            && let Some(about) = About::width(letters, free.right - free.left)
            && let Some(shelf) = self.shelf_of(own.which)
        {
            places.about = Rect { left: free.right - about - 1, ..free };
            self.asks_about(own);
            self.about.lay(parts, look, places.about, &shelf.game);
            free.right = places.about.left;
        }
        if has_no_answer {
            self.lay_no_answer(&mut pages::Page { parts, letters, theme }, free);
            return Vec::new();
        }
        if let Some(own) = object
            && let Some(what) = self.has_text.get()
        {
            return self.lay_text(parts, places, own, what, free);
        }
        if self.listen.is_open() {
            self.listen.lay(parts, look, free);
            return Vec::new();
        }
        let of_object = object.filter(|_| self.has_images.get());
        if of_object.is_some() || self.has_thumbs.get() {
            places.images = free;
            if !self.has_thumbs.get()
                && let Some(own) = of_object
                && let Some(shelf) = self.shelf_of(own.which)
            {
                self.images.follows(shelf, &own.file, &self.asks_images);
            }
            // The first of all: what is scrolled out of its room is under the bars.
            let mut cards = Vec::new();
            self.images.lay(&mut cards, look, free, self.back_of_picture(object));
            parts.splice(0..0, cards);
            return Vec::new();
        }
        if object.is_some_and(|own| own.is_shown) {
            let mut entries = Vec::new();
            if self.now.get().has_parts {
                let across = Outline::width(letters).min((free.right - free.left) / 2);
                places.outline = Rect { left: free.right - across, ..free };
                let picked = self.picked.borrow();
                let plays = self.plays.borrow();
                self.outline.follows(&plays.parts, &plays.markers, &plays.stands);
                self.outline.sees_markers(self.now.get().wishes.markers);
                self.outline.sees(picked.chosen);
                entries = self.outline.lay(parts, look, places.outline, &picked);
                // Only when it changed, or what the user marked in it would be lost.
                let facts = self.outline.told();
                if self.entries.text(Field::Facts) != facts {
                    self.entries.set(Field::Facts, &facts);
                }
                free.right = places.outline.left;
            }
            let now = self.now.get();
            if now.is_exploded && now.wishes.tree {
                let across = tree::Tree::width(letters).min((free.right - free.left) / 2);
                places.tree = Rect { left: free.right - across, ..free };
                self.tree.lay(parts, look, places.tree);
                free.right = places.tree.left;
            }
            places.picture = free;
            return entries;
        }
        places.picture = free;
        let mut page = pages::Page { parts, letters, theme };
        if let Some(own) = object {
            let title = if own.why.is_empty() {
                format!("Opening {}…", own.lead.name)
            } else if nothing::is_animation(&own.why) {
                "Animation clip".into()
            } else {
                format!("No 3D preview for {}", own.lead.name)
            };
            let clip = self.clip_on.borrow();
            let leads = clip.as_ref().filter(|_| !own.why.is_empty()).map(|on| {
                let name = on.0.rsplit('/').next().unwrap_or_default();
                (Kind::Accent, format!("Play on {name}"), Does::OpenOwner)
            });
            if own.why.is_empty() {
                page.waits(free, &title, self.step.borrow().as_ref());
            } else {
                page.start(free, (&title, &own.why), leads.as_slice(), &[]);
            }
            return Vec::new();
        }
        if self.installs.borrow().is_empty() {
            let detail = "Select the Anno 117 or Anno 1800 folder that contains \"maindata\".\n\
                          In Steam, right-click the game and choose Manage > Browse local files.\n\
                          In Ubisoft Connect, select the game and choose Properties > Open folder.";
            let choose = (Kind::Accent, "Choose game folder…".into(), Does::GameFolder);
            page.start(free, ("No game found", detail), &[choose], &[]);
            return Vec::new();
        }
        let is_listed = self.is_listed.get();
        let detail = if is_listed {
            "Select a building, ship or prop in the asset list to preview it in 3D."
        } else {
            "Browse assets to preview buildings, ships and props in 3D."
        };
        let shelf = self.shelf();
        let size = letters.scaled(pages::TILE_ICON);
        let (which, picture) = (self.which.get(), pages::TILE.map(|own| letters.scaled(own)));
        let tiles = |all: &[Marked], does: fn(usize) -> Does| {
            let own = all.iter().take(TILES).enumerate().map(|(number, (file, name))| {
                let view = which.and_then(|own| self.views.last(own, file, picture));
                let icon = view.or_else(|| {
                    let shelf = shelf.as_ref()?;
                    self.icons.give(shelf, &leads::of(shelf, file).icon, size)
                });
                (name.clone(), icon, does(number))
            });
            own.collect::<Vec<_>>()
        };
        let (starred, recent) = (self.starred(), self.recent());
        let title = match starred.len().saturating_sub(TILES) {
            0 => "Favorites".into(),
            more => format!("Favorites · {more} more with Ctrl+K"),
        };
        let mut rows = vec![
            (title, tiles(&starred, Does::Favorite)),
            ("Recent".into(), tiles(&recent, Does::Recent)),
        ];
        rows.retain(|own| !own.1.is_empty());
        let browse = [(Kind::Accent, "Browse assets".into(), Does::List)];
        let browse = if is_listed { &[][..] } else { &browse[..] };
        page.start(free, (TITLE, detail), browse, &rows);
        Vec::new()
    }

    /// Whether the panel Info is wanted and has room beside the list and the picture.
    fn sees_info(&self) -> bool {
        let Rect { left, right, .. } = self.inside();
        let wide = right - left;
        let listed = if self.is_listed.get() { list_width(wide) + 1 } else { 0 };
        self.has_info.get() && About::width(&self.letters.borrow(), wide - listed).is_some()
    }

    fn lay_list(&self, parts: &mut Vec<Part>, places: &mut Places, whole: Rect) {
        let (letters, theme) = (&*self.letters.borrow(), self.theme());
        parts.push(Part::new(whole, Kind::Fill(theme.panel), "", None));
        let rule = Rect { left: whole.right, right: whole.right + 1, ..whole };
        parts.push(Part::new(rule, Kind::Fill(theme.line), "", None));
        let (left, right, high) = (whole.left + 8, whole.right - 8, letters.high);
        let mut line = bars::Line { parts, letters, left, right, top: whole.top + 7 };
        let source = outside::source(self.outside.borrow().as_ref(), self.which.get())
            .or_else(|| self.shelf().and_then(|own| outside::mounted(&own)));
        let pending = self.outside_request.pending(self.which.get());
        if let Some((title, path)) = pending.as_ref().or(source.as_ref()) {
            source_row(&mut line, title, path, theme.text);
            line.top += high + 4;
            line.right = right;
        }
        let shut = line.letters(2, 22);
        line.end_wide(Kind::Button, "×", Some(Does::List), shut);
        if let Some(own) = line.parts.last_mut() {
            // Its own words, as in the Python window (drawer_close_button).
            own.hint = Some("Close asset list (Ctrl+B or Esc in empty search).".into());
        }
        // A search is answered before the list of everything is made.
        let is_there = self.shelf().is_some_and(|own| self.list_ready(&own) || self.is_empty.get());
        let is_unread = self.which.get().is_some_and(|own| self.unread.borrow().contains(&own));
        let says = if self.is_built.get() && self.list.is_empty() {
            let (built, which) = (self.built.borrow(), self.which.get());
            let own = built.iter().find(|own| Some(own.0) == which);
            build_menu::waits(which, own.map(|own| &own.1)).into()
        } else if is_there || !self.list.is_empty() {
            let count = self.list.counted();
            if source.is_none() || self.is_built.get() {
                count
            } else if self.include_game.get() {
                format!("Game and mod · {count}")
            } else {
                format!("Mod only · {count}")
            }
        } else if is_unread {
            "Unable to read game files".into()
        } else {
            let far = self.far.get().filter(|own| Some(own.0) == self.which.get());
            far.map_or_else(
                || "Reading game files…".into(),
                |(_, done, all)| format!("Reading game files ({done} of {all})…"),
            )
        };
        let label = Kind::Label(Font::Usual, theme.soft, Side::Left);
        if source.is_some() {
            line.put_wide(label, &says, None, line.right - line.left - 4);
        } else {
            line.put(label, &says, None);
        }
        line.top += high + 6;
        (line.left, line.right) = (left, right);
        if !self.asked().is_empty() {
            line.end_wide(Kind::Button, "×", Some(Does::ClearSearch), shut);
            line.right -= 4;
        }
        let field = Rect { left, top: line.top, right: line.right, bottom: line.top + high };
        line.parts.push(Part::new(field, Kind::Field, "", None));
        let up = (high - letters.line) / 2;
        let (top, bottom) = (field.top + up, field.bottom - up);
        places.search = Rect { left: left + 7, right: field.right - 7, top, bottom };
        line.top += high + 5;
        (line.left, line.right) = (left, right);
        let is_built = self.is_built.get();
        if source.is_some() {
            let include = self.include_game.get();
            let modes = [("Mod only", false), ("Game and mod", true)];
            let modes = modes.map(|(text, all)| {
                (text, Does::Outside(outside::Act::IncludeGame(all)), !is_built && include == all)
            });
            line.segments(&modes, theme.line);
            line.top += high + 5;
            (line.left, line.right) = (left, right);
        }
        let assets = if source.is_some() { "Assets" } else { "All assets" };
        let ways = [(assets, false), ("Build menu", true)];
        let ways = ways.map(|(own, to)| (own, Does::Builds(to), is_built == to));
        line.segments(&ways, theme.line);
        line.top += high + 5;
        (line.left, line.right) = (left, right);
        let choice = line.letters(16, 35);
        if is_built {
            let is_rows = self.built_rows.get();
            let looks = [("Icons", false), ("List", true)];
            let wide = looks.map(|own| line.width(Kind::Segment(false), own.0) + 1);
            let choice = right - left - wide.iter().sum::<i32>() - 7;
            line.put_wide(Kind::Choice, &self.region_named(), Some(Does::Regions), choice);
            line.left += 6;
            let looks = looks.map(|(own, to)| (own, Does::BuildsIcons(!to), is_rows == to));
            line.segments(&looks, theme.line);
            line.top += high + 5;
            line.left = left;
            let builds = Some(Does::Building(building::Act::Shown));
            line.put(Kind::Check(self.building.is_on()), building::NAME, builds);
            line.top += high;
            // What answers to a search is a list: its rows say why each of them is there.
            if is_rows || !self.asked().trim().is_empty() {
                return self.lay_rows(line, places, whole);
            }
            return self.lay_icons(line, places, whole);
        }
        line.put_wide(
            Kind::Choice,
            self.filters.kind().map_or("Custom", |own| KINDS[own].0),
            Some(Does::Kinds),
            choice,
        );
        let has_filters = self.has_filters.get();
        let title = match self.filters.in_force().count() {
            0 => "Filters".into(),
            many => format!("Filters ({many})"),
        };
        line.end(Kind::Check(has_filters), &title, Some(Does::Filters));
        line.top += high;
        if has_filters {
            line.top += 6;
            let aside = NAMES.map(|own| letters.wide(own, Font::Usual)).into_iter().max();
            let aside = left + aside.unwrap_or(0) + 7;
            for (number, name) in NAMES.into_iter().enumerate() {
                line.left = left;
                line.put(Kind::Label(Font::Usual, theme.soft, Side::Left), name, None);
                let field = Rect { left: aside, top: line.top, right, bottom: line.top + high };
                let (kind, does, free) = match number {
                    TYPES => (Kind::Field, None, 7),
                    _ => (Kind::Choice, Some(Does::Choices(number)), 25),
                };
                line.parts.push(Part::new(field, kind, "", does));
                let (top, bottom) = (field.top + up, field.bottom - up);
                let own = Rect { left: aside + 7, right: right - free, top, bottom };
                places.fields[number] = own;
                line.top += high + 4;
            }
            line.left = left;
            let hides = Kind::Check(self.filters.hides_low.get());
            line.put(hides, "Hide low-detail copies", Some(Does::HideLow));
            line.top += high;
            line.left = left;
            line.put(Kind::Check(self.list.paths.get()), "File paths", Some(Does::Paths));
            line.left += 12;
            line.put(Kind::Check(!self.list.flat.get()), "Sections", Some(Does::Sections));
            line.top += high + 6;
            (line.left, line.right) = (left, right);
            line.put(Kind::Button, "Thumbnails", Some(Does::Thumbnails));
            line.end(Kind::Button, "Clear filters", Some(Does::ClearFilters));
            line.top += high;
        } else {
            for own in self.filters.in_force() {
                line.top += 4;
                line.left = left;
                line.put(Kind::Button, &self.filters.tag(own), Some(Does::EndFilter(own)));
                // The button shortens a long folder: its hint has all of it.
                if let Some(part) = line.parts.pop() {
                    let (name, value) = (filters::NAMES[own], self.filters.value(own));
                    let hint = format!("{name}: {value}. Click to show everything again.");
                    line.parts.push(part.hinted(hint));
                }
                line.top += high;
            }
        }
        self.lay_rows(line, places, whole);
    }

    /// The build menu as icons, from the *line* on.
    fn lay_icons(&self, mut line: bars::Line, places: &mut Places, whole: Rect) {
        let (letters, theme, shelf) = (line.letters, self.theme(), self.shelf());
        let (left, right, high) = (whole.left + 8, whole.right - 8, letters.high);
        let foot = whole.bottom - 7 - high;
        let room = Rect { left, top: line.top + 8, right, bottom: foot - 6 };
        places.icons = room;
        let sizes = build_bar::Sizes {
            wide: right - left - letters.scaled(6),
            tile: letters.scaled(ICON_TILE),
            gap: letters.scaled(4),
            line: letters.line,
            button: high,
        };
        let menu = self.list.menu();
        let all = menu.as_deref().unwrap_or_default();
        let measures = |own: &str| line.width(Kind::Segment(false), own);
        let text = |own: &str| letters.wide(own, Font::Usual);
        let counted = self.counted(all);
        let (pieces, long) =
            build_bar::lay(all, self.list.stands(), sizes, &counted, [&measures, &text]);
        let seen = room.bottom - room.top;
        let down = self.built_down.get().clamp(0, (long - seen).max(0));
        self.built_down.set(down);
        for own in pieces {
            let Rect { left: x, top, right: to, bottom } = own.place;
            let up = room.top - down;
            let mut place =
                Rect { left: left + x, top: top + up, right: left + to, bottom: bottom + up };
            if own.is == build_bar::Is::Line {
                // Of a long line that part which is seen.
                (place.top, place.bottom) =
                    (place.top.max(room.top), place.bottom.min(room.bottom));
                if place.top < place.bottom {
                    line.parts.push(Part::new(place, Kind::Fill(theme.soft), "", None));
                }
                continue;
            }
            if place.top < room.top || place.bottom > room.bottom {
                continue;
            }
            if matches!(own.is, build_bar::Is::Many(_)) {
                line.parts.push(Part::new(place, Kind::Fill(theme.panel), "", None));
            }
            line.parts.push(match own.is {
                build_bar::Is::Way(at, is_open) => {
                    let name = all[at].name.as_str();
                    Part::new(place, Kind::Segment(is_open), name, Some(Does::Built(at)))
                }
                build_bar::Is::Icon(at, is_open) => {
                    let own = &all[at];
                    let size = place.right - place.left - letters.scaled(6);
                    let does = Some(Does::Built(at));
                    let icon = shelf.as_ref().and_then(|of| self.icons.give(of, &own.icon, size));
                    let part = Part::new(place, Kind::Pick(is_open), own.name.as_str(), does);
                    let more = counted.many.iter().find(|own| own.0 == at);
                    let more = more.map_or("", |own| own.2.as_str());
                    Part { icon, ..part.hinted(own.hint(at) + more) }
                }
                build_bar::Is::Name(own) => {
                    let kind = Kind::Label(Font::Usual, theme.text, Side::Left);
                    let mut part = Part::new(place, kind, own, None);
                    part.fits(letters);
                    part
                }
                build_bar::Is::Note => {
                    let kind = Kind::Label(Font::Usual, theme.soft, Side::Left);
                    let mut part = Part::new(place, kind, counted.note.as_str(), None);
                    part.fits(letters);
                    if counted.hint.is_empty() { part } else { part.hinted(counted.hint.as_str()) }
                }
                build_bar::Is::Switch(number) => {
                    let own = &counted.switches[number];
                    let does = Some(Does::Adds(own.adds));
                    let part = Part::new(place, Kind::Check(own.is_on), own.name, does);
                    part.hinted(own.hint.as_str())
                }
                build_bar::Is::Many(number) => {
                    let text = counted.many[number].1.as_str();
                    let kind = Kind::Label(Font::Usual, theme.text, Side::Middle);
                    Part::new(place, kind, text, None)
                }
                build_bar::Is::Shows => {
                    let does = counted.shows.map(Does::ShowsChain);
                    let hint = "As many of each building as the numbers say, with their fields and \
                                modules, in the order of the goods. It becomes the scene; Ctrl+Z \
                                brings back the one before. A long chain takes some seconds.";
                    Part::new(place, Kind::Button, build_bar::SHOWS, does).hinted(hint)
                }
                build_bar::Is::Line => continue,
            });
        }
        if long > seen {
            let thumb = (seen * seen / long).max(30).min(seen);
            let top = room.top + (seen - thumb) * down / (long - seen);
            let place = Rect { left: right - 3, top, right, bottom: top + thumb };
            line.parts.push(Part::new(place, Kind::Fill(theme.line), "", None));
        }
        drop(menu);
        line.top = foot;
        line.left = left;
        self.lay_extract(&mut line);
    }

    /// The rows of the list and what is under them, from the *line* on.
    fn lay_rows(&self, mut line: bars::Line, places: &mut Places, whole: Rect) {
        let letters = line.letters;
        let (left, right, high) = (whole.left + 8, whole.right - 8, letters.high);
        let bar = letters.scaled(96) / 10 + 1;
        let foot = whole.bottom - 7 - high;
        let list = Rect { left, top: line.top + 6, right: right - bar, bottom: foot - 6 };
        places.list = list;
        places.bar = Rect { left: right - bar, right, ..list };
        // Fewer rows, or more room for them: no gap below the last one.
        self.list.scroll(0, &inner(list, 1), letters.line);
        line.top = foot;
        line.left = left;
        self.lay_extract(&mut line);
    }

    fn lay_extract(&self, line: &mut bars::Line) {
        let many = self.list.picked().len();
        let title = match many {
            0 | 1 => "Extract selected".into(),
            _ => format!("Extract selected ({})", thousands(many)),
        };
        let does = if many > 0 { Does::Extract(Act::Selected) } else { Does::NotNow };
        line.put(Kind::Button, &title, Some(does));
    }

    fn draws(&self, device: Pointer, inside: Rect) {
        let (theme, letters) = (self.theme(), &*self.letters.borrow());
        let brush = Brush { device, theme, letters };
        brush.fill(inside, theme.back);
        let near = self.near.get();
        let places = self.places.get();
        for (number, part) in self.parts.borrow().iter().enumerate() {
            brush.draw(part, near == Some(number));
            // A label or a bar can have a picture as well.
            if let (Some(icon), Kind::Fill(_)) = (&part.icon, part.kind) {
                icon.draw(device, part.place);
            }
        }
        if places.images.right > 0 {
            self.images.draw(&brush);
        }
        self.ring.draw(&brush, &self.parts.borrow());
        if places.list.right > places.list.left {
            self.list.draw(&brush, places.list, &self.icons, self.shelf().as_ref());
            if let Some(thumb) = self.list.thumb(places.bar, letters.line) {
                let color = if self.held.get().is_some() { theme.accent } else { theme.line };
                brush.fill(Rect { left: thumb.left + 1, ..thumb }, color);
            }
        }
        if places.text.right > 0 {
            self.texts.draw(&brush, places.text);
        }
        if places.table.right > 0 {
            self.texts.table.draw(&brush, places.table);
        }
        if self.before.get().is_none() {
            self.jobs.draw(&brush);
        }
    }

    /// The game of the last time, or another one that is there.
    fn opens_any(&self) {
        let last = self.kept.borrow().get(GAME).map(String::from);
        let mut games = [Which::Anno1800, Which::Anno117];
        games.sort_by_key(|&own| last.as_deref() != Some(is(own)));
        match games.into_iter().find(|&own| self.has(own)) {
            Some(which) => self.opens(which),
            None => self.say("Neither Anno 1800 nor Anno 117 was found".into()),
        }
    }

    /// The user says where a game is.
    fn takes_folder(&self) {
        let title = "Game folder (the folder that contains maindata)";
        loop {
            let from = self.which.get().and_then(|which| {
                self.installs.borrow().iter().find(|own| own.0 == which).map(|own| own.1.clone())
            });
            let window = self.window.get();
            let Some(mut own) = dialog::folder(window, title, &from.unwrap_or_default()) else {
                return;
            };
            if own.file_name().is_some_and(|own| own.eq_ignore_ascii_case("maindata")) {
                own.pop();
            }
            if let Some((which, own)) = installs::near(&own) {
                return self.takes_game(which, own);
            }
            if own.join("maindata").is_dir() {
                let text =
                    format!("{}\n\nIt was not recognised: {}", own.display(), installs::why(&own));
                let (letters, theme) = (self.own_letters(), self.theme());
                let games = [Which::Anno117, Which::Anno1800];
                let buttons = [is(games[0]), is(games[1]), "Cancel"];
                let says = ("Which game is this?", text.as_str());
                let chosen = ask::ask(window, (theme, &letters), says, &buttons);
                if let Some(&which) = chosen.and_then(|own| games.get(own)) {
                    installs::says(&own, which);
                    self.takes_game(which, own);
                }
                return;
            }
            let text = format!(
                "{}\n\nA game folder has a folder named \"maindata\" in it.",
                own.display()
            );
            let (letters, theme) = (self.own_letters(), self.theme());
            let says = ("This is not a game folder", text.as_str());
            let buttons = ["Choose another…", "Cancel"];
            if ask::ask(window, (theme, &letters), says, &buttons) != Some(0) {
                return;
            }
        }
    }

    /// That game is in this folder from now on.
    fn takes_game(&self, which: Which, folder: PathBuf) {
        let is_known = self
            .installs
            .borrow()
            .iter()
            .find(|own| own.0 == which)
            .is_some_and(|own| own.1 == folder);
        if !is_known {
            self.outside_request.next();
            if let Some(old) = self.folder_of(which) {
                self.leave_folder(which, &old);
            }
            self.keeps(&format!("{FOLDER_OF}{}", is(which)), &folder.display().to_string());
            let mut installs = self.installs.borrow_mut();
            // It goes where the one was that was read until now; that one stays in the list.
            let at = installs.iter().position(|own| own.0 == which).unwrap_or(installs.len());
            let known = installs.iter().position(|own| installs::is_same(&own.1, &folder));
            match known {
                Some(own) => installs.swap(at, own),
                None => installs.insert(at, (which, folder)),
            }
            drop(installs);
            self.trails.borrow_mut().forget(which);
            self.forgets_game(which);
        }
        self.opens(which);
    }

    fn can_close_asset(&self) -> bool {
        self.object.borrow().is_some()
            && !self.is_scene()
            && !self.building.is_on()
            && !self.laying.is_on()
            && !self.has_outside(self.which.get())
            && self.is_edited().is_none()
            && self.saved_scene().is_none()
    }

    fn leave_asset(&self) {
        self.stop_list_pull();
        self.wants.cancel();
        self.asks_no_more();
        self.ends_area("");
        self.leaves_plot();
        let window = self.window.get();
        for timer in [VISITED, LOOKED, TIME, SETTLED] {
            KillTimer(window, timer);
        }
        self.drawn.take();
        self.is_owed.set(false);
        self.rounds.set(false);
        self.object.take();
        self.step.take();
        self.plays.take();
        self.from_table.take();
        self.has_text.set(None);
        self.has_images.set(false);
        self.has_thumbs.set(false);
        self.still.take();
        self.about.forgets();
        self.images.forgets();
        self.texts.forgets();
        self.listen.closes();
        self.sounds.shows(None);
    }

    /// Nothing that was read of that game counts any more.
    fn forgets_game(&self, which: Which) {
        let preview = self.outside.borrow().as_ref().is_some_and(|own| own.which == which);
        self.trails.borrow_mut().change_source(which, preview);
        if self.which.get() == Some(which) {
            self.leaves_building();
            self.leave_asset();
        }
        self.shelves.borrow_mut().retain(|own| own.which() != which);
        self.built.borrow_mut().retain(|own| own.0 != which);
        self.chains.borrow_mut().retain(|own| own.0 != which);
    }

    fn reads_anew(&self, which: Which) {
        self.forgets_game(which);
        self.include_game.set(false);
        self.is_built.set(false);
        self.filters.clear();
        self.show_filters();
        labels(self.search.get(), "");
        self.unread.borrow_mut().retain(|own| *own != which);
        self.opens(which);
    }

    /// Where that game is.
    fn folder_of(&self, which: Which) -> Option<PathBuf> {
        self.installs.borrow().iter().find(|own| own.0 == which).map(|own| own.1.clone())
    }

    /// The list is that of this game from now on; it is read the first time.
    fn opens(&self, which: Which) {
        if !self.has(which) {
            return self.say(format!("{} was not found on this PC", is(which)));
        }
        if self.which.get() != Some(which) {
            if self.can_close_asset()
                && let Some(current) = self.object.borrow().as_ref()
            {
                self.trails.borrow_mut().leaving(current.which, &current.file);
            }
            self.include_game.set(false);
            self.outside_request.next();
            self.leaves_building();
            self.leave_asset();
        }
        let before = self.which.replace(Some(which));
        if before != Some(which) {
            self.send_grid();
            self.extract_follows(before, which);
        }
        self.keeps(GAME, is(which));
        self.has_thumbs.set(false);
        self.lists();
        self.graphics_changed();
        if let Some(shelf) = self.shelf_of(which) {
            self.say(self.damaged(which));
            return self.resume_asset(&shelf);
        }
        if self.reads.borrow().contains(&which) {
            return self.say(self.damaged(which));
        }
        self.reads.borrow_mut().push(which);
        self.say(format!("{READS} {} …", is(which)));
        let folder =
            self.installs.borrow().iter().find(|own| own.0 == which).map(|own| own.1.clone());
        let (reporter, folder) = (self.reporter.clone(), folder.unwrap_or_default());
        let preview = self.preview(which);
        let worker = self.outside_request.read(which);
        let scoped = preview.is_some() || !mods::wanted(&folder).is_empty();
        let mod_limits = self.filters.limits();
        let limits = self.filters.limits();
        thread::spawn(move || {
            let hears = reporter.clone();
            let told = |done: usize, all: usize| {
                if !worker.cancelled() {
                    hears.tell(News::Reads(worker.clone(), done, all));
                }
            };
            let mut steps = match preview.as_ref() {
                Some(p) => p.steps.worker("shelf"),
                None if scoped => crate::opening_times::ModSteps::start("standalone"),
                None => Default::default(),
            };
            let shelf = Shelf::read_told(&folder, &told, true, &mut steps).map(|mut shelf| {
                if !worker.cancelled() && (scoped || !shelf.game.mods().is_empty()) {
                    shelf.mod_list = Some(crate::shelf::ModList::read(&shelf.game, &mut steps));
                }
                Arc::new(shelf)
            });
            if worker.cancelled() {
                return;
            }
            let own = shelf.as_ref().ok().cloned();
            let opened = crate::opening_times::many();
            let opening = own.as_ref().and_then(|own| {
                let changed = own.mod_list.as_ref()?.touched.as_deref().unwrap_or_default();
                let first = preview?.read(&own.game, changed);
                steps.mark("selection", || {
                    format!("model={} whole={}", first.opens.is_some(), first.many)
                });
                Some(first)
            });
            reporter.tell(News::Shelf(worker.clone(), shelf, opening));
            if let Some(own) = own {
                if worker.cancelled() {
                    return;
                }
                if let Some(list) = &own.mod_list {
                    let (_, rows) = list.ready.get_or_init(|| {
                        let all = leads::all_in(&own, "", &mod_limits, &list.scope);
                        (mod_limits, Arc::new(all))
                    });
                    steps.mark("list", || format!("rows={}", rows.len()));
                    reporter.tell(News::Listed(worker.clone()));
                }
                if worker.cancelled() {
                    return;
                }
                if !own.game.mods().is_empty() {
                    let found = mods::reached(&own.game);
                    steps.mark("references", || {
                        format!(
                            "own={} game_files={} absent={}",
                            found.own,
                            found.games,
                            found.nowhere.len()
                        )
                    });
                    reporter.tell(News::Reached(own.clone(), found));
                }
                if worker.cancelled() {
                    return;
                }
                own.whole.get_or_init(|| {
                    let all = leads::all(&own, "", &limits);
                    (limits, Arc::new(all))
                });
                if worker.cancelled() {
                    return;
                }
                reporter.tell(News::Listed(worker));
                crate::ahead::begins(&own, caches::folder(), opened);
                // Nobody waits for this one.
                own.owners.get_or_init(|| owner::Owners::kept(&own.game));
                speeds::reads(&own);
                own.sound_name(""); // so that the first search does not wait for their list
            }
        });
    }

    /// A base shelf can finish loading while another game is selected. Check both
    /// arrivals and cached shelves, and only consume the parked selection once.
    fn resume_asset(&self, shelf: &Shelf) {
        if shelf.mod_list.is_some() || self.object.borrow().is_some() {
            return;
        }
        let file = self
            .trails
            .borrow_mut()
            .resume(shelf.which(), |file| shelf.game.has(&file.to_lowercase()));
        self.opens_marked(file.map(|file| (file, String::new())).as_ref());
    }

    /// What the user has to know of the archives of a game that cannot be read. Empty: all can be, or
    /// it is not read yet.
    fn damaged(&self, which: Which) -> String {
        let Some(shelf) = self.shelf_of(which) else { return String::new() };
        let all = shelf.game.unread();
        let first = all.first().map(|own| own.told()).unwrap_or_default();
        if all.len() < 2 { first } else { format!("{} archives are damaged. {first}", all.len()) }
    }

    /// The files of the games are read anew, as they are on the disk now.
    fn reads_again(&self) {
        let Some(which) = self.which.get() else { return };
        if self.reads.borrow().is_empty() {
            self.outside_request.next();
            self.leaves_building();
            self.shelves.borrow_mut().clear();
            self.built.borrow_mut().clear();
            self.chains.borrow_mut().clear();
            self.opens(which);
        }
    }

    fn shelf_of(&self, which: Which) -> Option<Arc<Shelf>> {
        self.shelves.borrow().iter().find(|own| own.which() == which).cloned()
    }

    fn shelf(&self) -> Option<Arc<Shelf>> {
        self.which.get().and_then(|which| self.shelf_of(which))
    }

    /// What stands in the search.
    fn asked(&self) -> String {
        text_of(self.search.get())
    }

    /// What the region is called whose build menu is listed.
    fn region_named(&self) -> String {
        let name = self.with_region(|_, own| own.name.clone());
        name.unwrap_or_else(|| "Region".into())
    }

    /// The region that is chosen of the game that is open, once its menu is read, and its number.
    fn with_region<T>(
        &self,
        does: impl FnOnce(&anno_files::build_menu::Menu, &anno_files::build_menu::Region) -> T,
    ) -> Option<T> {
        let which = self.which.get()?;
        let built = self.built.borrow();
        let own = built.iter().find(|own| own.0 == which)?.1.as_ref()?.as_ref().ok()?;
        let at = self.region.get()[usize::from(which == Which::Anno117)];
        Some(does(own, own.regions.get(at)?))
    }

    /// Have the build menu of the open game read, once.
    fn reads_menu(&self) {
        let Some(shelf) = self.shelf() else { return };
        let which = shelf.which();
        let is_known = self.built.borrow().iter().any(|own| own.0 == which);
        if !is_known {
            self.built.borrow_mut().push((which, None));
            build_menu::reads(shelf, self.reporter.clone());
        }
    }

    /// Where what a player builds stands in the build menu. None: it is being read.
    fn menu_places(&self) -> Option<HashMap<i64, usize>> {
        self.reads_menu();
        let built = self.built.borrow();
        let own = built.iter().find(|own| Some(own.0) == self.which.get());
        let Some(own) = own else { return Some(HashMap::new()) };
        let read = own.1.as_ref()?.as_ref();
        Some(read.map(|own| build_menu::places(own)).unwrap_or_default())
    }

    /// Fill the list with the build menu, or have it read.
    fn lists_menu(&self) {
        let (asked, begins) = (self.asked(), Instant::now());
        self.built_down.set(0);
        self.is_empty.set(false);
        self.meant.take();
        self.reads_menu();
        let rows = self.with_region(|_, own| build_menu::answers(build_menu::rows(own), &asked));
        let is_read = rows.is_some();
        let rows = rows.unwrap_or_default();
        if is_read {
            journal::tells(&format!("build menu: {} rows in {:.0?}", rows.len(), begins.elapsed()));
        }
        self.is_empty.set(is_read && rows.is_empty());
        self.list.takes_menu(rows, !asked.trim().is_empty());
        self.lay_out();
    }

    fn mod_list<'a>(&self, shelf: &'a Shelf) -> Option<&'a crate::shelf::ModList> {
        shelf.mod_list.as_ref().filter(|_| !self.include_game.get())
    }

    fn list_ready(&self, shelf: &Shelf) -> bool {
        match self.mod_list(shelf) {
            Some(list) => list.ready.get().is_some(),
            None => shelf.whole.get().is_some(),
        }
    }

    fn asset_list(&self, shelf: &Shelf, asked: &str, limits: &leads::Limits) -> Arc<Vec<Lead>> {
        let Some(list) = self.mod_list(shelf) else {
            return leads::answers(shelf, asked, limits);
        };
        if let Some((old, found)) = list.ready.get()
            && asked.trim().is_empty()
            && old == limits
        {
            return found.clone();
        }
        Arc::new(leads::all_in(shelf, asked, limits, &list.scope))
    }

    /// Fill the list with what answers to the search.
    fn lists(&self) {
        if self.is_built.get() {
            return self.lists_menu();
        }
        let (asked, begins) = (self.asked(), Instant::now());
        let shelf = self.shelf();
        let example = shelf.as_ref().and_then(|own| filters::example(own.game.archive_names()));
        self.entries.hints(Field::Archives, &example.unwrap_or_default());
        let is_ready = |own: &Arc<Shelf>| self.list_ready(own) || !asked.trim().is_empty();
        if !shelf.as_ref().is_some_and(is_ready) {
            // It comes from the thread that has read the game.
            self.is_empty.set(false);
            self.list.takes(Arc::default(), false);
            return self.lay_out();
        }
        let limits = self.filters.limits();
        let leads = shelf.map_or_else(Arc::default, |own| self.asset_list(&own, &asked, &limits));
        journal::tells(&format!("list: {} assets in {:.0?}", leads.len(), begins.elapsed()));
        self.meant.replace(if leads.is_empty() { self.guesses(&asked) } else { Vec::new() });
        self.is_empty.set(leads.is_empty());
        self.list.takes(leads, !asked.is_empty());
        self.lay_out();
    }

    /// The things whose names are nearly what is asked for.
    fn guesses(&self, asked: &str) -> Vec<Marked> {
        let Some(shelf) = self.shelf().filter(|_| !asked.trim().is_empty()) else {
            return Vec::new();
        };
        let things = || shelf.catalogue.things.iter().filter(|own| !own.files.is_empty());
        if let Some(list) = self.mod_list(&shelf) {
            let available: Vec<_> = things().filter_map(|item| list.scope.lead(item)).collect();
            let names = near::near(asked, available.iter().map(|own| own.name.as_str()));
            return names
                .into_iter()
                .filter_map(|name| {
                    let row = available.iter().find(|own| own.name == name)?;
                    Some((row.files.first()?.clone(), row.name.clone()))
                })
                .collect();
        }
        let names = near::near(asked, things().map(|own| own.name.as_str()));
        let of = |name: &str| things().find(|own| own.name == name);
        let own = names.into_iter().filter_map(of);
        own.map(|own| (own.files[0].clone(), own.name.clone())).collect()
    }

    /// The list is open and nothing is in it: say so in the place of the object, and what helps.
    fn has_no_answer(&self) -> bool {
        self.is_empty.get() && self.is_listed.get() && self.shelf().is_some()
    }

    fn lay_no_answer(&self, page: &mut pages::Page, free: Rect) {
        let asked = elided(self.asked().trim());
        let title = match asked.as_str() {
            "" => "Nothing found".into(),
            own => format!("Nothing found for “{own}”"),
        };
        let meant = self.meant.borrow();
        if self.is_built.get() {
            let detail = format!("It is not in the build menu of {}.", self.region_named());
            let button = (Kind::Accent, "Search assets".into(), Does::Builds(false));
            page.start(free, (&title, &detail), &[button], &[]);
            return;
        }
        let is_limited = !asked.is_empty() && !self.filters.value(TYPES).is_empty();
        let scoped = self.shelf().is_some_and(|own| self.mod_list(&own).is_some());
        let (detail, buttons) = if !meant.is_empty() {
            let own = meant.iter().enumerate();
            let own = own.map(|(at, own)| (Kind::Button, own.1.clone(), Does::Meant(at)));
            ("Did you mean:", own.collect())
        } else if is_limited && let Some(all) = KINDS.iter().position(|own| own.1.is_empty()) {
            let button = (Kind::Accent, "Search all file types".into(), Does::OfKind(all));
            ("Only some file types were searched.", vec![button])
        } else if scoped {
            let all = (
                Kind::Accent,
                "Include base game".into(),
                Does::Outside(outside::Act::IncludeGame(true)),
            );
            let clear = (Kind::Button, "Clear filters".into(), Does::ClearFilters);
            ("No mod assets match this view. Some mods only change settings.", vec![clear, all])
        } else {
            let button = (Kind::Accent, "Show all assets".into(), Does::ShowAllAssets);
            ("Try part of the name, or show all assets again.", vec![button])
        };
        page.start(free, (&title, detail), &buttons, &[]);
    }

    /// Go into the search, and open the list for it.
    fn looks_for(&self) {
        self.page.set(Page::Assets);
        self.list_hidden.set(false);
        self.is_listed.set(true);
        self.reads_menu(); // the search opens what stands in it first
        self.lay_out();
        SetFocus(self.search.get());
        marks_letters(self.search.get(), 0, -1);
    }

    /// The object as it stands now, for its tile on the start page.
    fn keeps_view(&self) {
        let object = self.object.borrow();
        let Some(own) = object.as_ref().filter(|own| own.is_shown) else { return };
        // The tile shows the object as the game has it.
        if self.has_outside(Some(own.which)) {
            return;
        }
        if let Some(to) = views::file(own.which, &own.file) {
            self.tell.send(Told::Keeps(to)).unwrap_or_default();
        }
    }

    /// The first answer to what the user searches for, unless it is seen already.
    fn opens_first(&self) {
        if !self.is_listed.get() {
            return;
        }
        if self.list.is_many() && !self.asked().trim().is_empty() {
            // As the Python window says it, so nobody waits for a picture that does not come.
            return self.say("Many matches: type more of the name, or select one.".into());
        }
        // Closed sections answer with none.
        let Some(places) = self.menu_places() else {
            return self.is_owed.set(true); // it opens when the menu is read (`hears_menu`)
        };
        self.is_owed.set(false);
        let Some(own) = self.list.chooses_first(&self.asked(), &places) else { return };
        self.list.sees_chosen(&inner(self.places.get().list, 1), self.letters.borrow().line);
        let which = self.shelf().map(|own| own.which());
        let is_it = |seen: &Object| seen.file == own.file && Some(seen.which) == which;
        if self.object.borrow().as_ref().is_some_and(is_it) {
            return self.redraw();
        }
        self.shows(Some(own));
    }

    /// Show that; it is read in another thread.
    fn shows(&self, own: Option<Chosen>) {
        self.is_owed.set(false); // what a search still owes may not take the place of this
        if own.as_ref().is_some_and(|own| self.takes_in_hand(own)) {
            return self.lay_out();
        }
        if own.is_none() && self.lays_street() {
            return self.lay_out();
        }
        self.asks_no_more(); // nor a chain
        if own.is_none() {
            if let Some(why) = self.list.why_not() {
                self.say(why);
            }
            return self.lay_out(); // a title was chosen: the button says how many files that is
        }
        self.redraw();
        let (Some(Chosen { mut lead, file }), Some(shelf)) = (own, self.shelf()) else { return };
        self.is_empty.set(false);
        self.from_table.take(); // `opens_used` says it anew
        // Opened from elsewhere: what is marked in the list, and Extract selected with it, may not
        // stay with the one before.
        if self.list.marks(&file) {
            let place = inner(self.places.get().list, 1);
            self.list.sees_chosen(&place, self.letters.borrow().line);
        }
        self.ends_area(&file);
        self.wants.cancel();
        self.step.take();
        self.has_images.set(false);
        self.has_thumbs.set(false);
        let which = shelf.which();
        if lead.section == leads::OTHERS {
            lead.name = leads::called(&shelf, &file);
        } else if lead.section.is_empty() {
            // A row of the build menu knows its name and its picture, and not all of its files.
            let Lead { name, icon, guid, .. } = lead;
            lead = Lead { name, icon, guid, ..leads::of(&shelf, &file) };
        }
        self.trails.borrow_mut().opens(which, &file);
        rings(self.window.get(), VISITED, trail::COUNTS_AFTER_MS);
        // The title, the menus and Extract are about it too.
        let is_no_model = |file: &str, why: &str| {
            let (lead, file, why) = (lead.clone(), file.to_owned(), why.to_owned());
            self.object.replace(Some(Object { which, lead, file, is_shown: false, why }));
        };
        if listen::is_sound(&file) {
            self.has_thumbs.set(true);
            self.has_text.set(None);
            is_no_model(&file, "It is a sound");
            self.listen.opens(shelf, &file, self.reporter.clone());
            return self.lay_out();
        }
        self.listen.closes();
        if images::is_picture(&file) {
            self.has_thumbs.set(true);
            self.has_text.set(None);
            is_no_model(&file, "It is an image");
            let asks = &self.asks_images;
            self.images.lists(shelf.clone(), std::slice::from_ref(&file), asks);
            self.images.opens_only(shelf, file, asks);
            return self.lay_out();
        }
        if !has_model(&file) {
            self.has_text.set(Some(What::Source));
            self.object.replace(Some(Object {
                which,
                lead,
                file,
                is_shown: false,
                why: String::new(),
            }));
            return self.lay_out();
        }
        self.has_text.set(None);
        let is_shown =
            self.object.borrow().as_ref().is_some_and(|own| own.is_shown && own.file == file);
        self.has_thumbs.set(false);
        self.has_images.set(false);
        self.say(format!("Opening {}…", lead.name));
        self.drawn.take();
        self.step.take(); // that of the one before
        let own = Object { which, lead, file: file.clone(), is_shown, why: String::new() };
        self.object.replace(Some(own));
        self.lay_out();
        journal::begins(&file);
        // The thread that reads them is there as long as this window.
        let before = self.picked_for.borrow().get(&(is(which), file.to_lowercase())).copied();
        let _ = self.wants.send(Wanted {
            shelf,
            file,
            picks: None,
            before,
            starts: self.starts.take(),
            stands: Vec::new(),
            floor: scenes::Floor::default(),
            fresh: Vec::new(),
            carts: None,
            is_wider: false,
            with: farms::With::of(&self.now.get().wishes),
        });
        self.plays.take(); // those of the one before
    }

    fn hears(&self) {
        while let Ok(news) = self.news.try_recv() {
            if !matches!(news, News::Timed(Timed::Line(_))) {
                self.toured.hears();
            }
            match news {
                News::Says(what) => self.say(what),
                News::LatestVersion(result) => self.shows_update(result),
                News::Facts(shelf, _, _)
                | News::Images(shelf, _, _)
                | News::Text(shelf, _, _, _)
                    if !self.shelf().is_some_and(|active| Arc::ptr_eq(&shelf, &active)) =>
                {
                    continue;
                }
                News::Facts(_, file, told) => {
                    self.about.hears(&file, *told);
                    self.lay_out();
                }
                News::Farm(file, own, ground) => {
                    let mut farm = self.farm.borrow_mut();
                    if farm.0 == file {
                        (farm.1, farm.2) = (own, ground);
                    }
                }
                News::Site(file, own) => self.hears_site(&file, own),
                News::Building(own) => self.hears_building(*own),
                News::Hand(own) => self.hears_hand(own),
                News::Timed(Timed::Plot(own)) => match *own {
                    in_hand::Shown::Modules(own) => self.hears_plot(own),
                    in_hand::Shown::Town(own) => self.hears_town(own),
                },
                News::BuildMenu(shelf, own) => self.hears_menu(&shelf, own),
                News::Chains(shelf, own) => self.hears_chains(&shelf, own),
                News::ChainStands(own) => self.hears_chain(own),
                News::Images(_, file, found) => {
                    self.images.hears(&file, *found);
                    self.lay_out();
                }
                News::Text(_, file, what, own) => {
                    self.entries.set(Field::InText, "");
                    self.texts.hears(file, what, *own, (self.theme(), &self.letters.borrow()));
                    self.lay_out();
                }
                News::Redraws => {
                    self.lay_out();
                    self.graphics_changed();
                }
                News::Job(own) => self.hears_job(own),
                News::Sounds(own) => self.sounds.hears(own),
                News::File(file, own) => {
                    self.listen.hears(&file, own);
                    self.lay_out();
                }
                News::Step(request, _, _) | News::Shown(request, _, _)
                    if request.strong_count() == 0 =>
                {
                    continue;
                }
                News::Step(_, own, share) => {
                    self.step.replace(Some((own, share)));
                    if self.object.borrow().as_ref().is_some_and(|own| !own.is_shown) {
                        self.lay_out();
                    }
                }
                News::Shown(_, file, read) => {
                    if !self.object.borrow().as_ref().is_some_and(|own| own.file == file) {
                        continue;
                    }
                    self.step.take();
                    let mut has_lost = false;
                    let read = read.map(|prepared| {
                        let PreparedModel { model, mut plays, moves, streets } = *prepared;
                        // Validate the selection before either the renderer or the UI sees it.
                        if self.now.get().wishes.grid == Some(Look::Slanted) {
                            self.send_grid();
                        }
                        let _ = self.tell.send(Told::Shows(model));
                        if let Some(laid) = streets {
                            let drawn = in_hand::Plots::Town(town::Order::Drawn(laid));
                            let _ = self.tell.send(Told::Plots(drawn));
                        }
                        self.moves.set(moves);
                        has_lost = !plays.is_same && plays.lost > 0;
                        // While the slider is pulled the hand knows better.
                        if plays.is_same && matches!(self.slides.get(), Some((Does::Ground, _))) {
                            plays.picks.ground = self.plays.borrow().picks.ground;
                        }
                        self.measures.take(); // those of the one before
                        if !plays.is_same {
                            crate::speed::counts_anew();
                            self.entries.set(Field::Parts, "");
                            let window = self.window.get();
                            rings(window, LOOKED, LOOKED_AFTER_MS);
                            // Another object begins whole, as in the picture.
                            self.sliced.take();
                            let mut now = self.now.get();
                            now.is_sliced = false;
                            self.now.set(now);
                        }
                        self.plays.replace(plays);
                    });
                    self.shown(&file, read);
                    if has_lost {
                        self.says_when_drawn(status::LOST.into());
                    }
                    self.arranged();
                    self.lay_out();
                }
                News::Judged(which, own) => self.hears_judged(which, *own),
                News::Measures(own) => {
                    self.measures.replace(Some(own));
                    self.is_drawn();
                    self.lay_out();
                }
                News::Picked(own) => self.hears_picked(own),
                News::Timed(Timed::About(own)) => self.hears_about(own),
                News::Timed(Timed::Gone(own)) => {
                    self.is_gone.set(own);
                    self.lay_out();
                }
                News::Timed(Timed::Tree(own)) => {
                    self.tree.hears(own);
                    self.lay_out();
                }
                News::Piece(own) => {
                    self.piece.replace(Some(own));
                    self.lay_out();
                }
                News::Small(file, own) => {
                    self.smalls.hears(file, own);
                    self.lay_out();
                }
                News::Timed(Timed::Line(line)) => {
                    self.times.says(&line);
                    self.lay_notes();
                }
                News::Timed(Timed::Looks(what)) => self.flashes(&what),
                News::Timed(Timed::Pulled(stand, way)) => self.pulls(stand, way),
                News::Timed(Timed::Found(report)) => {
                    self.finds.set(false);
                    let file = journal::over(journal::LIMIT, &report);
                    let said = match &file {
                        Ok(file) => format!("Report saved: {}", file.display()),
                        Err(why) => format!("The report cannot be written: {why}"),
                    };
                    self.flashes("");
                    let look = (self.theme(), self.own_letters());
                    let file = (file.as_deref().ok(), false);
                    let shown = paper::show(self.window.get(), look, (LIMIT, &report), file);
                    self.say(shown.err().unwrap_or(said));
                }
                News::Timed(Timed::Watched(line, report)) => {
                    let mut now = self.now.get();
                    now.watches = false;
                    self.now.set(now);
                    self.flashes(&match journal::over(journal::SLOW, &report) {
                        Ok(file) => format!("{line} Report: {}", file.display()),
                        Err(why) => format!("{line} The report cannot be written: {why}"),
                    });
                }
                News::Opened(own) => {
                    // While the slider is pulled the hand knows better.
                    if !matches!(self.slides.get(), Some((Does::Explode, _))) {
                        self.opened.set(own);
                        self.lay_out();
                    }
                }
                News::Listed(worker) => {
                    if !worker.cancelled()
                        && self.which.get() == Some(worker.0)
                        && self.asked().trim().is_empty()
                    {
                        self.lists();
                    }
                }
                // As `index_progress` in app/anno_asset_browser.py: only between the first and
                // the last. The game that is not shown is read without a word.
                News::Reads(worker, done, all)
                    if !worker.cancelled() && self.which.get() == Some(worker.0) =>
                {
                    let which = worker.0;
                    self.far.set((0 < done && done < all).then_some((which, done, all)));
                    if self.far.get().is_some() {
                        self.say(format!("{READS} {}: {done} of {all} …", is(which)));
                        self.lay_out();
                    }
                }
                News::Reads(..) => {}
                News::Reached(shelf, own) => self.hears_reached(&shelf, own),
                News::Outside(before, request, own) => self.hears_chosen(before, request, own),
                News::Shelf(worker, read, opening) => {
                    if worker.cancelled() {
                        continue;
                    }
                    let which = worker.0;
                    if self.far.get().is_some_and(|own| own.0 == which) {
                        self.far.take();
                    }
                    self.reads.borrow_mut().retain(|own| *own != which);
                    self.unread.borrow_mut().retain(|own| *own != which);
                    match read {
                        Ok(shelf) => {
                            self.renames(&shelf);
                            self.forgets_menus();
                            self.sounds.tell(sounds::Order::Anew(shelf.game.folder.clone()));
                            self.shelves.borrow_mut().push(shelf.clone());
                            // The list of the other game stays as it is.
                            if self.which.get() == Some(which) {
                                if shelf.mod_list.is_some() {
                                    self.include_game.set(false);
                                    self.is_built.set(false);
                                    self.is_listed.set(!self.list_hidden.get());
                                    if self.show_preview(which) {
                                        self.page.set(Page::Assets);
                                    }
                                }
                                self.lists();
                                self.graphics_changed();
                                let damaged = self.damaged(which);
                                if !damaged.is_empty() || self.says.borrow().starts_with(READS) {
                                    self.say(damaged);
                                }
                                if let Some(opening) = opening {
                                    self.opens_outside(&shelf, opening);
                                } else {
                                    self.resume_asset(&shelf);
                                }
                            } else if opening.is_some() {
                                let _ = self.cache_outside(&shelf);
                            }
                        }
                        // As the Python window: a box with the reason, and the list says so.
                        Err(why) if self.drops_outside(which, &why) => {}
                        Err(why) => {
                            self.unread.borrow_mut().push(which);
                            self.say(format!("{} cannot be read: {why}", is(which)));
                            self.lay_out();
                            let text = format!("{}\n\n{why}", is(which));
                            self.tells("The game files could not be read", &text);
                        }
                    }
                }
            }
        }
    }

    /// Another part is chosen, or none; some are hidden, or not any more.
    fn hears_picked(&self, own: Picked) {
        let asks = own.asks;
        let before = self.picked.replace(own);
        let picked = self.picked.borrow().clone();
        if picked.says != before.says && !self.now.get().has_details {
            self.say(picked.says.clone());
        }
        self.lay_out();
        if let Some([x, y]) = asks {
            let mut at = Point { x, y };
            ClientToScreen(self.picture.get(), &mut at);
            let under = Under { x: at.x, y: at.y, above: at.y, least: 0 };
            self.asks_at(&menus::part(&picked, self.now.get().has_parts), under);
        }
    }

    fn level_lines(&self) -> Vec<Line> {
        let plays = self.plays.borrow();
        let picked = plays.picks.level;
        if plays.levels.len() < 2 {
            return Vec::new();
        }
        let line = |level: Option<u8>| {
            let text = level.map_or("Best".into(), |own| format!("LOD {own}"));
            Line::choice(text, picked == level, Does::Level(level))
        };
        std::iter::once(None).chain(plays.levels.iter().copied().map(Some)).map(line).collect()
    }

    /// Beside the name: which model is on show alone, or the object of a lone one.
    fn part_or_owner(&self, own: &Object) -> Option<(Kind, String, Option<Does>)> {
        let last = |own: &str| own.rsplit('/').next().unwrap_or(own).to_string();
        let plays = self.plays.borrow();
        if let Some(model) = plays.picks.model.and_then(|own| plays.models.get(own)) {
            return Some((Kind::Choice, last(model), Some(Does::Models)));
        }
        let owner = self.owner.borrow();
        if let Some((_, cfg)) = owner.as_ref().filter(|had| had.0 == own.file) {
            let text = format!("Complete Package ({})", last(cfg));
            return Some((Kind::Accent, text, Some(Does::OpenOwner)));
        }
        let is_alone = own.is_shown && own.file.to_lowercase().ends_with(".rdm");
        let soft = Kind::Label(Font::Usual, self.theme().soft, Side::Left);
        is_alone.then(|| (soft, bars::ALONE.into(), None))
    }

    /// A model of the object on show is seen alone, and the object stays open, as with "Show one
    /// model"; whether *file* is one.
    fn shows_alone(&self, file: &str) -> bool {
        let (is_shown, is_read) = self.object.borrow().as_ref().map_or((false, false), |own| {
            (own.is_shown, !own.is_shown && own.why.is_empty() && has_model(&own.file))
        });
        if is_read && file.to_lowercase().ends_with(".rdm") {
            // Else the file would come in place of the object that one is waiting for.
            self.say("The object is still being loaded: try again when it is on show".into());
            return true;
        }
        let all = if is_shown { models_of(&self.plays.borrow().models, file) } else { Vec::new() };
        let Some(&first) = all.first() else { return false };
        self.does(Does::Model);
        if all.len() == 1 {
            self.does(Does::OneModel(Some(first)));
            return true;
        }
        // Several look different and share that mesh: the file does not say which one is meant.
        let is_one = |own: &(usize, Line)| own.0.checked_sub(1).is_some_and(|at| all.contains(&at));
        let lines = self.model_lines().into_iter().enumerate().filter(is_one);
        self.asks(Does::LookMenu, &lines.map(|own| own.1).collect::<Vec<_>>());
        true
    }

    /// Whether what is on show has nothing that could be opened or cut: effects, no model.
    fn has_only_effects(&self) -> bool {
        self.object.borrow().as_ref().is_some_and(|own| own.is_shown)
            && self.plays.borrow().parts.iter().all(|own| own.triangles() == 0)
    }

    fn scene_told(&self) -> String {
        let triangles = self.plays.borrow().parts.iter().map(titles::Group::triangles).sum();
        scene_told(self.stands().len(), triangles)
    }

    /// "Show one model": the whole object, and each of its models.
    fn model_lines(&self) -> Vec<Line> {
        let plays = self.plays.borrow();
        let picked = plays.picks.model;
        if plays.models.len() < 2 {
            return Vec::new();
        }
        let whole = format!("Whole object ({} models)", plays.models.len());
        let mut lines = vec![Line::choice(whole, picked.is_none(), Does::OneModel(None))];
        lines.extend((0..plays.models.len()).map(|number| {
            let name = model_title(&plays.models, &plays.differ, number);
            Line::choice(name, picked == Some(number), Does::OneModel(Some(number)))
        }));
        lines
    }

    fn playing<'a>(&self, plays: &'a Plays) -> bars::Playing<'a> {
        let now = self.now.get();
        let opened = now.is_exploded.then_some(self.opened.get());
        let sliced = now.is_sliced.then_some(self.sliced.get());
        let (rests, pace) = (self.rests.get(), now.wishes.pace);
        bars::Playing {
            rests,
            moves: self.plays_anything(),
            opened,
            sliced,
            has_ground: self.now.get().has_ground,
            plays,
            pace,
            is_edited: self.is_edited(),
            is_scene: self.is_scene(),
        }
    }

    /// Whether there is something to play and to stop (`_add_play_button` in app/mesh_viewer.py):
    /// the object moves, pieces of the open model hang in the air, or the clouds of Anno 1800 drift
    /// in the game's own light; and what was stopped can go on again. The light is not asked whether
    /// its clouds have a drift (`_has_cloud_drift` does), because each has one: all light documents of
    /// Anno 1800 with `<CloudShadowParams>` give them a speed (y) of 0.9 to 2.0, read on 2026-12-27.
    /// Only a light whose clouds cannot be read (the journal says so) still shows the button.
    fn plays_anything(&self) -> bool {
        let now = self.now.get();
        let clouds = self.which.get() == Some(Which::Anno1800) && now.wishes.time().is_some();
        self.moves.get() || self.rests.get() || now.is_exploded || clouds
    }

    /// The time line as the picture is now; only that is drawn anew.
    fn shows_time(&self) {
        let plays = self.plays.borrow();
        let Some(own) = &plays.loops else { return };
        let (share, text) = (own.share(clock::shown()), self.playing(&plays).time(own));
        for part in self.parts.borrow_mut().iter_mut() {
            let place = part.place;
            let is_other = match (part.does, part.kind) {
                (Some(Does::Goto), Kind::Position(before)) => {
                    part.kind = Kind::Position(share);
                    let long = (place.right - place.left) as f32;
                    ((share * long) as i32) != ((before * long) as i32)
                }
                (Some(Does::Time), _) if part.text != text => {
                    part.text.clone_from(&text);
                    true
                }
                _ => false,
            };
            if is_other {
                draws_anew(self.window.get(), Some(&place), false);
            }
        }
    }

    /// The line of a sound file as it is now.
    fn shows_heard(&self) {
        if !self.listen.goes_on() {
            KillTimer(self.window.get(), LISTEN);
            return self.lay_out(); // its button is another one
        }
        let (share, text) = self.listen.stands();
        for part in self.parts.borrow_mut().iter_mut() {
            match part.does {
                Some(Does::Heard) => part.kind = Kind::Position(share),
                Some(Does::HeardTime) => part.text.clone_from(&text),
                _ => continue,
            }
            draws_anew(self.window.get(), Some(&part.place), false);
        }
    }

    /// What moves stands still at that second.
    fn goes_to(&self, second: f64) {
        let Some(own) = self.plays.borrow().loops else { return };
        let second = if second < 0.0 { own.at(second) } else { second };
        let _ = self.tell.send(Told::Goes(second)); // the picture is gone only when all closes
        if !self.rests.replace(true) {
            self.sounds.tell(Order::Rests(true));
            self.lay_out();
        }
    }

    /// The picture hears it, and the bar shows the same.
    fn slices(&self, own: Slices) {
        let mut tool = self.sliced.get();
        tool.takes(own, [0.0; 3], || [0.0; 3]); // where it is only the picture has to know
        self.sliced.set(tool);
        let mut now = self.now.get();
        now.is_sliced = tool.is_on;
        self.now.set(now);
        let _ = self.tell.send(Told::Slices(own));
        self.lay_out();
    }

    /// The knob of the slider *does* is pulled to *x*.
    fn slides_to(&self, does: Does, x: i32) {
        let place =
            self.parts.borrow().iter().find(|own| own.does == Some(does)).map(|own| own.place);
        let Some(place) = place else { return };
        let (left, right) = (place.left + part::KNOB, place.right - part::KNOB);
        let share = ((x - left) as f32 / (right - left).max(1) as f32).clamp(0.0, 1.0);
        if does == Does::Explode {
            let amount = f64::from(share);
            self.opened.set(Opened { amount, ..self.opened.get() });
            let _ = self.tell.send(Told::Opens(Opens::To(amount)));
            return self.lay_out();
        }
        if does == Does::Heard {
            self.listen.goes_to(f64::from(share));
            return self.lay_out();
        }
        if does == Does::Ground {
            let reach = self.plays.borrow().ground;
            return reach.map_or((), |own| self.grounds(own.tenths(f64::from(share))));
        }
        if does == Does::Slice {
            return self.slices(Slices::To(f64::from(share)));
        }
        let own = self.plays.borrow().loops;
        if let Some(own) = own.filter(|_| does == Does::Goto) {
            self.goes_to(own.second(share));
        }
    }

    /// The ground lies so many tenths of a metre above the height of the object.
    fn grounds(&self, tenths: i32) {
        let picks = Picks { ground: tenths, ..self.plays.borrow().picks };
        if self.plays.borrow().picks != picks {
            self.plays.borrow_mut().picks = picks;
            self.picks(picks);
            self.lay_out();
        }
    }

    /// Let the object on show play what the user picked.
    fn picks(&self, picks: Picks) {
        self.reads_as(picks, false);
    }

    /// The object on show is read again, to play that; *is_wider*: other things stand beside it now.
    fn reads_as(&self, picks: Picks, is_wider: bool) {
        let object = self.object.borrow().clone();
        let Some(own) = object.filter(|own| own.is_shown) else { return };
        if let Some(shelf) = self.shelf_of(own.which) {
            // The thread that reads them is there as long as this window.
            let kept = remembered(picks);
            let whose = (is(own.which), own.file.to_lowercase());
            self.picked_for.borrow_mut().insert(whose, kept);
            let (file, picks) = (own.file, Some(picks));
            let stands =
                if file == SCENE { self.stands() } else { self.plays.borrow().stands.to_vec() };
            let carts = self.scenes.carts().filter(|_| file == SCENE);
            let floor = if file == SCENE { self.floor() } else { scenes::Floor::default() };
            let with = farms::With::of(&self.now.get().wishes);
            let with = if file == SCENE { self.scenes.with(with) } else { with };
            let fresh = self.scenes.fresh(shelf.which());
            let _ = self.wants.send(Wanted {
                shelf,
                file,
                picks,
                before: None,
                starts: None,
                stands,
                floor,
                fresh,
                carts,
                is_wider,
                with,
            });
        }
    }

    /// That file was read.
    fn shown(&self, file: &str, read: Result<(), String>) {
        let own = {
            let mut object = self.object.borrow_mut();
            let Some(own) = object.as_mut().filter(|own| own.file == file) else { return };
            own.is_shown = read.is_ok(); // else the one before would stand under its name
            own.why = read.clone().err().unwrap_or_default();
            own.clone()
        };
        self.gives_sounds(own.which, read.is_ok());
        let clip = own.file.ends_with(".rdm") && nothing::is_animation(&own.why);
        let shelf = self.shelf_of(own.which).filter(|_| clip);
        let on = shelf.and_then(|shelf| motions::plays_on(&shelf.game, &own.file));
        self.clip_on.replace(on);
        let shelf = self.shelf_of(own.which).filter(|_| own.file.to_lowercase().ends_with(".rdm"));
        let cfg = shelf.and_then(|shelf| owner::of(&shelf, &own.file));
        self.owner.replace(cfg.map(|cfg| (own.file.clone(), cfg)));
        match read {
            Ok(()) => {
                if !self.plays.borrow().is_same {
                    self.leaves_plot();
                    self.rests.set(false);
                    self.asks_farm(&own);
                } else if self.rests.get() {
                    self.sounds.tell(Order::Rests(true)); // it holds their new ones too
                }
                self.sees_building(!self.plays.borrow().is_same);
                self.judges();
                self.finds.set(false);
                let mut now = self.now.get();
                now.watches = false;
                self.now.set(now);
                let has_time = self.plays.borrow().loops.is_some();
                let window = self.window.get();
                if has_time {
                    rings(window, TIME, TIME_MS);
                } else {
                    KillTimer(window, TIME);
                }
                journal::notes(&format!("{} is shown", own.file));
                self.rides_round();
                if self.is_scene() {
                    self.says_when_drawn(self.scene_told());
                } else {
                    let from = self.plays.borrow().from.clone();
                    self.says_when_drawn(from); // the user would ask why a lone model looks so
                }
            }
            Err(why) => {
                self.rounds.set(false);
                self.say(format!("{} cannot be shown: {why}", own.lead.name));
                self.lay_out();
            }
        }
    }

    /// The sounds of what is in the picture now.
    fn gives_sounds(&self, which: Which, is_shown: bool) {
        let own = Arc::clone(&self.plays.borrow().sounds);
        let own = Some(own).filter(|own| is_shown && !own.is_empty());
        let installs = self.installs.borrow();
        let folder = installs.iter().find(|own| own.0 == which).map(|own| own.1.clone());
        let region = self.plays.borrow().region.clone();
        self.sounds.shows(folder.zip(own).map(|(folder, asked)| Heard { folder, asked, region }));
    }

    /// The objects of the game that are kept under *what*, as the settings have them.
    fn marked(&self, what: &str) -> (String, String) {
        let name = format!("{what} {}", self.which.get().map_or("", is));
        let own = self.kept.borrow().get(&name).unwrap_or_default().into();
        (name, own)
    }

    fn starred(&self) -> Vec<Marked> {
        self.called_now(marked::listed(&self.marked(STARRED).1))
    }

    /// The object on show is called as that *shelf* calls it, which may be in another language than before.
    fn renames(&self, shelf: &Shelf) {
        let mut object = self.object.borrow_mut();
        let Some(own) = object.as_mut().filter(|own| own.which == shelf.which()) else { return };
        self.about.forgets();
        let lead = leads::of(shelf, &own.file);
        if lead.section != leads::OTHERS {
            own.lead = lead;
        }
    }

    /// *all*, called as the list calls them now.
    fn called_now(&self, mut all: Vec<Marked>) -> Vec<Marked> {
        let Some(shelf) = self.shelf() else { return all };
        for (file, name) in &mut all {
            if shelf.name_of(file).is_some() {
                *name = leads::of(&shelf, file).name;
            }
        }
        all
    }

    /// What was looked at last. A favorite is listed there already.
    fn recent(&self) -> Vec<Marked> {
        let (starred, mut all) =
            (self.starred(), self.called_now(marked::listed(&self.marked(RECENT).1)));
        all.retain(|own| !marked::holds(&starred, &own.0));
        all
    }

    /// Only what was looked at for a while, not all that one passes by in the list.
    fn remembers(&self) {
        let object = self.object.borrow().clone();
        let is_kept =
            |own: &Object| own.is_shown && own.file != SCENE && own.file.ends_with(".cfg");
        let Some(own) = object.filter(is_kept) else { return };
        if self.has_outside(Some(own.which)) {
            return; // the next start does not have it
        }
        let (name, before) = self.marked(RECENT);
        self.keeps(&name, &marked::looked_at(&before, &own.file, &own.lead.name));
    }

    fn stars(&self) {
        let own = self.object.borrow().clone();
        let Some(own) = own else {
            return self.say("Open an asset and press Ctrl+D to add it to favorites".into());
        };
        if own.file == SCENE {
            return self.say("A scene is kept with Scene > Save…".into());
        }
        if is_saved(&own.file) {
            return self.say("Open it again with Open Blender project…".into());
        }
        if self.has_outside(Some(own.which)) {
            return self
                .say("Close the mod preview before adding a game asset to favorites".into());
        }
        if !own.file.ends_with(".cfg") {
            return self.say("Only an object with a .cfg can be a favorite".into());
        }
        let (name, before) = self.marked(STARRED);
        let (all, is_one) = marked::starred(&before, &own.file, &own.lead.name);
        self.keeps(&name, &all);
        let how = if is_one { "is now" } else { "is no longer" };
        self.say(format!("{} {how} a favorite", own.lead.name));
    }

    fn hears_menu(
        &self,
        shelf: &Arc<Shelf>,
        own: Result<Arc<anno_files::build_menu::Menu>, String>,
    ) {
        let which = shelf.which();
        // The game was read anew meanwhile: another answer is on its way.
        if !self.shelf_of(which).is_some_and(|own| Arc::ptr_eq(&own, shelf)) {
            return;
        }
        if let Err(why) = &own {
            self.say(format!("The build menu could not be read: {why}"));
        }
        if let Some(of) = self.built.borrow_mut().iter_mut().find(|own| own.0 == which) {
            of.1 = Some(own);
        }
        if self.is_built.get() && self.which.get() == Some(which) {
            self.lists();
        }
        if self.is_owed.replace(false) {
            self.opens_first();
        }
    }

    fn hears_chains(
        &self,
        shelf: &Arc<Shelf>,
        own: Result<Arc<anno_files::whole_chain::Chains>, String>,
    ) {
        let which = shelf.which();
        if !self.shelf_of(which).is_some_and(|own| Arc::ptr_eq(&own, shelf)) {
            return;
        }
        if let Some(of) = self.chains.borrow_mut().iter_mut().find(|own| own.0 == which) {
            of.1 = Some(own);
        }
        if self.is_built.get() && self.which.get() == Some(which) {
            self.lay_out();
        }
    }

    /// What is said of the chain whose graph is seen; the first one has them read.
    fn counted(&self, all: &[build_menu::Branch]) -> chain::Counted {
        let row = build_bar::chain(all, self.list.stands());
        let (Some(row), Some(shelf)) = (row, self.shelf()) else {
            return chain::Counted::default();
        };
        let which = shelf.which();
        if !self.chains.borrow().iter().any(|own| own.0 == which) {
            self.chains.borrow_mut().push((which, None));
            chain::reads(shelf, self.reporter.clone());
        }
        let chains = self.chains.borrow();
        let known = chains.iter().find(|own| own.0 == which).and_then(|own| own.1.as_ref());
        chain::counted((all, row), which, known, self.added.get())
    }

    /// Open the list at that *file*, whatever was searched or left out before.
    fn finds_in_list(&self, file: &str) {
        self.is_built.set(false);
        self.list_hidden.set(false);
        self.is_listed.set(true);
        self.filters.lets_in(file);
        self.show_filters();
        let name = file.rsplit('/').next().unwrap_or(file);
        labels(self.search.get(), name);
        self.lists();
        let stands = || {
            let place = inner(self.places.get().list, 1);
            self.list.stands_at(file, &place, self.letters.borrow().line)
        };
        let mut is_there = stands();
        if !is_there {
            self.filters.hides_low.set(false);
            self.lists();
            is_there = stands();
        }
        if !is_there {
            self.say(format!("{name} is not in the list"));
        }
        self.lay_out();
    }

    fn opens_marked(&self, own: Option<&Marked>) {
        if let (Some((file, _)), Some(shelf)) = (own, self.shelf()) {
            let lead = leads::of(&shelf, file);
            self.shows(Some(Chosen { lead, file: file.clone() }));
        }
    }

    /// Open a menu under the part that does *does*; what the user takes is done.
    /// That part of the main menu alone, under its button.
    fn opens_menu(&self, title: &str) {
        let found = menus::main(self.now()).into_iter().find_map(|own| match own {
            Line::Inside(name, lines) if name == title => Some(lines),
            _ => None,
        });
        self.asks(Does::Menu, &found.unwrap_or_default());
    }

    /// Whether the picture is that of an object, also of one that is still read.
    fn has_view(&self) -> bool {
        self.page.get() == Page::Assets
            && self.has_text.get().is_none()
            && self.object.borrow().is_some()
    }

    /// Whether a model can be seen.
    fn sees_model(&self) -> bool {
        self.page.get() == Page::Assets
            && self.has_text.get().is_none()
            && self.object.borrow().as_ref().is_some_and(|own| own.is_shown)
    }

    fn asks(&self, does: Does, lines: &[Line]) {
        let part = self.parts.borrow().iter().find(|own| own.does == Some(does)).cloned();
        let Some(part) = part else { return };
        let mut at = Point { x: part.place.left, y: part.place.bottom };
        let least = if part.kind == Kind::Choice { part.place.right - part.place.left } else { 0 };
        let window = self.window.get();
        ClientToScreen(window, &mut at);
        let above = at.y - (part.place.bottom - part.place.top);
        self.asks_at(lines, Under { x: at.x, y: at.y, above, least });
    }

    /// For a menu or a hint: the window can be drawn, or get others, while that is open.
    /// A panel came to a screen with another scale (*long*: where Windows wants it), or the text
    /// was made larger: new letters for it and its fields. It has to be laid out after that.
    fn letters_anew(
        &self,
        window: Pointer,
        long: isize,
        (keep, fields): (&RefCell<Option<Letters>>, &[Pointer]),
    ) {
        let dpi = GetDpiForWindow(window) as i32;
        let own = Letters::new(dpi, self.now.get().is_larger);
        let font = own.font(Font::Usual) as usize;
        let before = keep.replace(Some(own));
        for &field in fields {
            gives_font(field, font as Pointer);
        }
        drop(before); // not before its font is out of use
        // SAFETY: *long* is what a SCALE_CHANGED that is still being answered brought, the address
        // of a RECT, or 0.
        if let Some(&Rect { left, top, .. }) = unsafe { (long as *const Rect).as_ref() } {
            let how = NO_ACTIVATE_NO_ORDER | 1; // SWP_NOSIZE
            SetWindowPos(window, null_mut(), left, top, 0, 0, how);
        }
    }

    fn own_letters(&self) -> Letters {
        let dpi = GetDpiForWindow(self.window.get()) as i32;
        Letters::new(dpi, self.now.get().is_larger)
    }

    fn asks_at(&self, lines: &[Line], under: Under) {
        if tour::is_on() {
            return self.tells_menu(lines);
        }
        let letters = self.own_letters();
        let taken = popup::ask(self.window.get(), lines, self.theme(), &letters, under);
        if let Some(does) = taken {
            self.does(does);
        }
    }

    fn does(&self, does: Does) {
        let turn = |own: &Cell<bool>| {
            own.set(!own.get());
            self.lay_out();
        };
        let tells = |told| {
            let _ = self.tell.send(told); // the picture is gone only when all closes
        };
        let mut now = self.now();
        match does {
            Does::Menu => self.asks(does, &menus::main(now)),
            Does::Open(page) => {
                self.stays_on_page();
                self.page.set(page);
                self.lay_out();
            }
            Does::Games => {
                let installs = self.installs.borrow();
                let now = installs.iter().position(|own| Some(own.0) == self.which.get());
                let names = called(&installs).into_iter().enumerate();
                let line = |(at, own)| Line::choice(own, now == Some(at), Does::Game(at));
                let mut lines: Vec<Line> = names.map(line).collect();
                drop(installs);
                if let Some(shelf) = self.shelf() {
                    lines.push(Line::Rule);
                    lines.push(match crate::language::choices(&shelf.game) {
                        Some((names, kept)) => {
                            let is = |own: &String| kept.as_ref() == Some(own);
                            let of = |(at, own): (usize, &String)| {
                                Line::choice(own.as_str(), is(own), Does::Language(Some(at)))
                            };
                            let usual = Line::choice(
                                crate::language::usual(shelf.game.which),
                                kept.is_none(),
                                Does::Language(None),
                            );
                            let all =
                                std::iter::once(usual).chain(names.iter().enumerate().map(of));
                            Line::Inside("Language of the names".into(), all.collect())
                        }
                        None => {
                            let why =
                                "Language of the names: English (those of the game were not found)";
                            Line::new(why, "", Does::NotNow)
                        }
                    });
                }
                self.asks(does, &lines);
            }
            Does::Game(at) => {
                let own = self.installs.borrow().get(at).cloned();
                own.into_iter().for_each(|(which, folder)| self.takes_game(which, folder));
            }
            Does::Language(own) => {
                let all = self.shelf().and_then(|own| crate::language::choices(&own.game));
                let name = all.zip(own).and_then(|(all, at)| all.0.get(at).cloned());
                if let Some(which) = self.which.get() {
                    self.keeps(crate::language::name(which), &name.unwrap_or_default());
                    // Only this game is read anew, also while the other one is on its way.
                    self.leaves_building();
                    self.shelves.borrow_mut().retain(|own| own.which() != which);
                    self.built.borrow_mut().retain(|own| own.0 != which);
                    self.chains.borrow_mut().retain(|own| own.0 != which);
                    self.opens(which);
                }
            }
            Does::List if self.is_listed.get() && self.page.get() == Page::Assets => {
                self.list_hidden.set(true);
                turn(&self.is_listed);
            }
            Does::List => self.looks_for(),
            Does::ClearSearch => {
                labels(self.search.get(), "");
                self.lists();
                SetFocus(self.search.get());
            }
            Does::Find => self.finds(),
            Does::Kinds => {
                let there = self.shelf().map_or_else(Vec::new, |own| leads::kinds(&own));
                let line = |(at, own): (usize, &(&str, _))| {
                    Line::choice(own.0, Some(at) == self.filters.kind(), Does::OfKind(at))
                };
                let all = KINDS.iter().enumerate().filter(|own| there.contains(&own.0));
                self.asks(does, &all.map(line).collect::<Vec<_>>());
            }
            Does::Builds(to) => {
                self.is_built.set(to);
                self.lists();
            }
            Does::BuildsIcons(to) => {
                self.built_rows.set(!to);
                let place = inner(self.places.get().list, 1);
                self.list.sees_chosen(&place, self.letters.borrow().line);
                self.lay_out();
            }
            Does::Built(at) => {
                let chosen = self.list.goes_in(at);
                if chosen.is_none() && self.lays_street() {
                    return self.lay_out();
                }
                if chosen.is_none()
                    && let Some(why) = self.list.why_not()
                {
                    self.say(why);
                }
                if chosen.is_none() || self.is_on_show(chosen.as_ref()) {
                    return self.lay_out();
                }
                self.shows(chosen);
            }
            Does::Adds(own) => {
                self.added.set(own.turns(self.added.get()));
                self.lay_out();
            }
            Does::ShowsChain(own) => self.asks_for_chain(own),
            Does::Regions => {
                let at = self.which.get().map(|own| usize::from(own == Which::Anno117));
                let shown = at.map(|own| self.region.get()[own]);
                let lines = self.with_region(|own, _| {
                    let all = own.regions.iter().enumerate();
                    let line = |(at, own): (usize, &anno_files::build_menu::Region)| {
                        Line::choice(own.name.as_str(), Some(at) == shown, Does::Region(at))
                    };
                    all.map(line).collect::<Vec<_>>()
                });
                if let Some(lines) = lines {
                    self.asks(does, &lines);
                }
            }
            Does::Region(to) => {
                if let Some(which) = self.which.get() {
                    let mut own = self.region.get();
                    own[usize::from(which == Which::Anno117)] = to;
                    self.region.set(own);
                }
                self.lists();
            }
            Does::OfKind(kind) => {
                self.filters_by(TYPES, &KINDS[kind].1.join(","));
            }
            Does::Filters => turn(&self.has_filters),
            Does::Paths => turn(&self.list.paths),
            Does::Sections => {
                self.list.flat.set(!self.list.flat.get());
                self.list.lay();
                let place = inner(self.places.get().list, 1);
                self.list.sees_chosen(&place, self.letters.borrow().line);
                self.lay_out();
            }
            Does::HideLow => {
                self.filters.hides_low.set(!self.filters.hides_low.get());
                self.lists();
            }
            Does::ClearFilters | Does::ShowAllAssets => {
                self.filters.clear();
                self.show_filters();
                if does == Does::ShowAllAssets {
                    self.is_built.set(false);
                    self.does(Does::ClearSearch);
                } else {
                    self.lists();
                }
            }
            Does::Choices(field) => {
                self.offers(field);
                let shown = self.filters.shown(field);
                let line = |(at, own): (usize, &String)| {
                    Line::choice(own.as_str(), *own == shown, Does::Choice(field, at))
                };
                let lines: Vec<Line> =
                    self.filters.choices.borrow().iter().enumerate().map(line).collect();
                self.asks(does, &lines);
            }
            Does::Choice(field, number) => {
                let own = self.filters.choices.borrow().get(number).cloned();
                self.filters_by(field, &own.unwrap_or_default());
            }
            Does::EndFilter(field) => self.filters_by(field, ""),
            Does::Meant(number) => {
                let own = self.meant.borrow().get(number).cloned();
                self.does(Does::ClearSearch);
                self.opens_marked(own.as_ref());
            }
            Does::Recent(number) => self.opens_marked(self.recent().get(number)),
            Does::Favorite(number) => self.opens_marked(self.starred().get(number)),
            Does::ClearRecent => {
                self.keeps(&self.marked(RECENT).0, "");
                self.lay_out();
                self.say("Recent assets cleared. Favorites kept.".into());
            }
            Does::Star => self.stars(),
            Does::Scene(own) => self.does_scene(own),
            Does::Arrange(own) => self.does_arrange(own),
            Does::Plot(own) => self.does_plot(own),
            Does::Building(own) => self.does_building(own),
            Does::Outside(own) => self.does_outside(own),
            Does::LightSettings => self.sets_light(),
            Does::Lighting(own) => self.does_light(own),
            Does::GraphicsSettings => self.sets_graphics(),
            Does::Graphics(own) => self.does_graphics(own),
            Does::Info => {
                // Asked for without room it stays asked for, as in Python (toggle_about).
                self.has_info.set(!self.sees_info());
                self.keeps(INFO, if self.has_info.get() { "on" } else { "off" });
                self.lay_out();
                let has_object = self.object.borrow().is_some();
                if self.has_info.get() && !self.sees_info() && has_object {
                    self.say("Make the window wider to see Info".into());
                }
            }
            Does::More => {
                let (saves, rare) = (self.picture_lines(), self.sounds.rare());
                let lines = menus::more(now, saves, self.model_lines(), rare);
                self.asks(does, &lines);
            }
            Does::CloseAsset => {
                if now.can_close_asset
                    && let Some(which) = self.which.get()
                {
                    self.trails.borrow_mut().close(which);
                    self.leave_asset();
                    self.list.marks("");
                    self.page.set(Page::Assets);
                    self.is_listed.set(true);
                    self.list_hidden.set(false);
                    tells(Told::Skips);
                    tells(Told::Rests(true));
                    self.say(String::new());
                    self.lay_out();
                }
            }
            Does::Neighbour(is_next) => {
                let Some(which) = self.which.get() else { return };
                let file = self.trails.borrow_mut().goes(which, is_next);
                self.opens_marked(file.map(|file| (file, String::new())).as_ref());
            }
            Does::CopyName | Does::CopyPath => {
                let own = self.object.borrow().clone();
                if let Some(own) = own {
                    let is_name = does == Does::CopyName;
                    self.copies(if is_name { &own.lead.name } else { &own.file });
                }
            }
            Does::CopyArchive | Does::OnlyFolder | Does::TakesFolder => {
                let own = self.object.borrow().as_ref().map(|own| own.file.to_lowercase());
                let Some(file) = own else { return };
                let folder = file.rsplit_once('/').map_or("", |own| own.0);
                match does {
                    Does::OnlyFolder => self.filters_by(FOLDER, folder),
                    Does::TakesFolder => {
                        self.entries.set(Field::Folders, &format!("{folder}/"));
                        self.does(Does::Extract(Act::Own));
                    }
                    _ => {
                        let shelf = self.shelf();
                        let own = shelf.as_ref().and_then(|own| own.game.archive_of(&file));
                        own.into_iter().for_each(|own| self.copies(own));
                    }
                }
            }
            Does::Copies(number) => {
                let own = self.about.copied(number);
                own.into_iter().for_each(|own| self.copies(&own));
            }
            Does::Goes(list, number) => {
                let to = self.about.leads_to(list, number);
                if let (Some(file), Some(shelf)) = (to, self.shelf()) {
                    self.shows(Some(Chosen { lead: leads::of(&shelf, &file), file }));
                }
            }
            Does::MoreLinks(list) => {
                self.about.shows_whole(list);
                self.lay_out();
            }
            Does::Still => self.shows_still(),
            Does::Images => {
                // From one of the list back to all of them, else to those of the object.
                self.has_text.set(None);
                if !(self.images.leaves() && self.has_thumbs.get()) {
                    self.has_thumbs.set(false);
                    self.has_images.set(true);
                }
                self.lay_out();
            }
            Does::Opens(what) => match journal::place(what) {
                Some(own) => self.opens_folder(&own),
                None if what == journal::Log::Problems => {
                    self.say("No problems logged yet".into());
                }
                None => self.say("Open an asset to create a log".into()),
            },
            Does::FullReport => {
                self.texts.is_report.set(true);
                self.entries.set(Field::InText, "");
                self.lay_out();
            }
            Does::Compares => self.swaps(),
            Does::Text(what) => {
                self.goes_to_edited(what);
                self.texts.is_report.set(false);
                self.from_table.take();
                let is_there = self.object.borrow().is_some();
                self.has_text.set(is_there.then_some(what));
                self.lay_out();
            }
            Does::Table => {
                let Some((what, own)) = self.from_table.take() else { return };
                if self.object.borrow().as_ref().is_none_or(|now| now.file != own.file) {
                    self.shows(Some(own));
                }
                self.does(Does::Text(what));
            }
            Does::Deep => {
                now.deep = !now.deep;
                self.now.set(now);
                if matches!(self.has_text.get(), Some(What::Needs { .. })) {
                    self.has_text.set(Some(What::Needs { deep: now.deep }));
                }
                self.lay_out();
            }
            Does::Details => {
                now.has_details = !now.has_details;
                self.now.set(now);
                self.keeps(DETAILS, if now.has_details { "on" } else { "off" });
                self.lay_out();
            }
            Does::Finds(is_next) => {
                self.texts.steps(is_next);
                self.lay_out();
            }
            Does::CopyMarked => self.copies(&self.texts.marked()),
            Does::CopyText => self.copies(&self.texts.text()),
            Does::CopyLink => self.texts.link().into_iter().for_each(|own| self.copies(&own)),
            Does::TurnsSection => {
                self.list.turns_section();
                self.lay_out();
            }
            Does::OpenOwner => {
                let file = self.object.borrow().as_ref().map(|own| own.file.clone());
                let clip = self.clip_on.take();
                if let (Some(file), Some(shelf)) = (file, self.shelf())
                    && let Some((file, starts)) =
                        clip.or_else(|| owner::of(&shelf, &file).map(|own| (own, None)))
                {
                    self.starts.set(starts);
                    self.shows(Some(Chosen { lead: leads::of(&shelf, &file), file }));
                }
            }
            Does::OpenLink => {
                if let (Some(file), Some(shelf)) = (self.texts.link(), self.shelf()) {
                    self.shows(Some(Chosen { lead: leads::of(&shelf, &file), file }));
                }
            }
            Does::Model if self.has_text.get().is_some() && self.has_only_text() => {}
            Does::Model => {
                self.has_text.set(None);
                self.has_images.set(false);
                self.has_thumbs.set(false);
                self.lay_out();
            }
            Does::Thumbnails => {
                if let Some(shelf) = self.shelf() {
                    self.has_text.set(None);
                    self.has_thumbs.set(true);
                    self.listen.closes();
                    self.images.lists(shelf, &self.list.files(), &self.asks_images);
                }
                self.lay_out();
            }
            Does::Image(number) => {
                let which = self.object.borrow().as_ref().map(|own| own.which);
                let which = if self.has_thumbs.get() { self.which.get() } else { which };
                if let Some(shelf) = which.and_then(|own| self.shelf_of(own)) {
                    self.images.opens(number, shelf, &self.asks_images);
                }
                self.lay_out();
            }
            Does::Zoom(act) => {
                self.images.zoom().does(act);
                self.lay_out();
            }
            Does::InList => self.images.path().iter().for_each(|own| self.finds_in_list(own)),
            Does::ImageKinds => {
                let (kinds, own) = (self.images.kinds(), self.images.role());
                let roles = std::iter::once("").chain(kinds.iter().map(|own| own.0));
                let line = |role: &'static str| {
                    let text = Images::label(role, &kinds);
                    let text = text.split(" of ").next().unwrap_or_default();
                    Line::choice(text, role == own, Does::OfImages(role))
                };
                self.asks(does, &roles.map(line).collect::<Vec<_>>());
            }
            Does::OfImages(role) => {
                self.images.chooses(role);
                self.lay_out();
            }
            Does::Play => {
                self.rests.set(!self.rests.get());
                tells(Told::Rests(self.rests.get()));
                self.sounds.tell(Order::Rests(self.rests.get()));
                self.lay_out();
            }
            Does::Frame(is_next) => {
                if self.object.borrow().as_ref().is_some_and(|own| own.is_shown)
                    && !self.sees_images()
                    && self.plays.borrow().loops.is_some()
                {
                    self.rests.set(true);
                    self.sounds.tell(Order::Rests(true));
                    tells(Told::Frames(if is_next { 1 } else { -1 }));
                    self.lay_out();
                }
            }
            Does::Sequences => {
                let plays = self.plays.borrow().clone();
                let line = |own: &Choice| {
                    let is_shown = plays.picks.sequence == Some(own.id);
                    Line::choice(own.text.as_str(), is_shown, Does::Sequence(Some(own.id)))
                };
                let is_usual = plays.picks.sequence.is_none();
                let usual = Line::choice(bars::GAME_DEFAULT, is_usual, Does::Sequence(None));
                let all = std::iter::once(usual).chain(plays.sequences.iter().map(line));
                self.asks(does, &all.collect::<Vec<_>>());
            }
            Does::States => {
                let plays = self.plays.borrow().clone();
                let is_ruin = plays.picks.is_ruin;
                let line = |own: &Choice| {
                    let (is_on, does) = match own.id {
                        bars::RUIN => (is_ruin, Does::Ruin),
                        id => (!is_ruin && id == plays.state, Does::State(id)),
                    };
                    Line::choice(own.text.as_str(), is_on, does)
                };
                let mut lines: Vec<_> = bars::looks(&plays).iter().map(line).collect();
                if !plays.has_ruin {
                    lines.push(Line::new(bars::AS_RUIN, "no ruin in the game", Does::NotNow));
                }
                self.asks(does, &lines);
            }
            Does::Models => self.asks(does, &self.model_lines()),
            Does::Ships => {
                let plays = self.plays.borrow().clone();
                let shown = plays.picks.ship.or(plays.ships.first().map(|own| own.id));
                let line = |own: &Choice| {
                    Line::choice(own.text.as_str(), shown == Some(own.id), Does::Ship(own.id))
                };
                self.asks(does, &plays.ships.iter().map(line).collect::<Vec<_>>());
            }
            Does::Ship(ship) => {
                let picks = self.plays.borrow().picks;
                self.picks(Picks { ship: Some(ship), ..picks });
            }
            Does::Goto | Does::Time => {}
            Does::Sequence(sequence) => {
                let picks = self.plays.borrow().picks;
                self.picks(Picks { sequence, before: Some(picks.sequence), ..picks });
            }
            Does::Level(level) => {
                let picks = self.plays.borrow().picks;
                self.picks(Picks { level, ..picks });
            }
            Does::OneModel(model) => {
                let picks = self.plays.borrow().picks;
                self.picks(Picks { model, ..picks });
            }
            Does::State(state) => {
                let picks = self.plays.borrow().picks;
                // One without people has no states: then this is the way back from the ruin.
                let state = if self.plays.borrow().states.is_empty() { None } else { Some(state) };
                self.picks(Picks { state, is_ruin: false, ..picks });
            }
            Does::Ruin => {
                let picks = self.plays.borrow().picks;
                self.picks(Picks { is_ruin: true, ..picks });
            }
            Does::NotNow => {}
            Does::Part(own) => tells(Told::Part(own)),
            Does::Counts => {
                now.counts = !now.counts;
                self.now.set(now);
                tells(Told::Counts(now.counts));
            }
            Does::Watches if self.finds.get() => self.flashes(ONE_AT_A_TIME),
            Does::Watches => {
                now.watches = !now.watches;
                self.now.set(now);
                tells(Told::Watches(now.watches));
                if now.watches {
                    self.flashes(WATCHES);
                }
            }
            Does::FindsLimit if now.watches => self.flashes(ONE_AT_A_TIME),
            Does::FindsLimit => {
                self.finds.set(true);
                tells(Told::FindsLimit);
            }
            Does::Parts => {
                let mut now = self.now.get();
                now.has_parts = !now.has_parts;
                self.now.set(now);
                self.outline.has_keys.set(false);
                self.lay_out();
            }
            Does::Tree(own) => self.does_tree(own),
            Does::Row(row) => {
                if let Some(Some(own)) = self.outline.marker(row) {
                    self.shows_markers(true);
                    tells(Told::Marks(Some(own)));
                }
                if let Some(own) = self.outline.chooses(row) {
                    tells(Told::Chooses(own));
                }
                self.lay_out();
            }
            Does::Eye(row) if self.outline.marker(row) == Some(None) => {
                self.shows_markers(!now.wishes.markers);
            }
            Does::Eye(row) => {
                let own = self.outline.eye(row, &self.picked.borrow().hidden);
                own.into_iter().for_each(|own| tells(Told::Hides(own)));
            }
            Does::OnlyRow => {
                let own = self.outline.alone(&self.picked.borrow().hidden);
                own.into_iter().for_each(|own| tells(Told::Hides(own)));
            }
            Does::OpensRow(row) => {
                self.outline.turns(row, None);
                self.lay_out();
            }
            Does::SortParts(by_triangles) => {
                self.outline.sorts(by_triangles);
                self.lay_out();
            }
            Does::MoreFacts => {
                turn(&self.outline.has_all);
                self.lay_out();
            }
            Does::ClearParts => self.entries.set(Field::Parts, ""),
            Does::ResetCamera => tells(Told::Does(Event::Key(crate::picture::HOME))),
            // The day stops at the hour that it has come to.
            Does::Sees(Sees::Runs(false))
                if let Some(time) = clock::time(self.game_shown(), &now.wishes) =>
            {
                self.does(Does::Sees(Sees::Game(time)));
            }
            Does::Sees(Sees::Area(on)) if self.is_scene() && self.scenes.area().is_some() => {
                self.scenes.sets_area(on);
                let picks = self.plays.borrow().picks;
                self.reads_as(picks, !self.laying.is_on());
            }
            Does::Sees(own) => {
                if own == Sees::Runs(true) {
                    clock::begins(self.game_shown(), &now.wishes);
                }
                now.wishes.take(own);
                now.last_grid = now.wishes.grid.or(now.last_grid);
                self.now.set(now);
                if matches!(own, Sees::Grid(_)) {
                    self.send_grid();
                } else {
                    tells(Told::Sees(own));
                }
                match own {
                    Sees::Grid(look) => {
                        let name = LOOKS.iter().find(|own| own.1 == look);
                        name.into_iter().for_each(|own| self.keeps(GRID, own.0));
                    }
                    Sees::Plot(own) => self.keeps(PLOT, if own { "on" } else { "off" }),
                    Sees::Land(own) => {
                        HAS_LAND.store(own, Relaxed);
                        self.keeps(LAND, if own { "on" } else { "off" });
                        if !self.refreshes_shore() {
                            self.reads_as(self.plays.borrow().picks, true);
                        }
                    }
                    Sees::Modules(_) | Sees::Area(_) | Sees::Laid(_) => {
                        self.area_for.take(); // the user's own choice stays
                        self.stands_anew();
                    }
                    Sees::Judges(_) => self.judges(),
                    Sees::Surprise(own) => self.keeps(SURPRISE, if own { "on" } else { "off" }),
                    _ => {}
                }
                self.explains(own);
                self.light_changed();
            }
            Does::CopyPicture => {
                let is_shown = self.object.borrow().as_ref().is_some_and(|own| own.is_shown);
                if self.sees_pictures() {
                    if let Some((pixels, size)) = self.images.copied() {
                        let owner = self.window.get() as isize;
                        self.say(saved::to_clipboard(&pixels, size, owner));
                    }
                } else if is_shown && !self.sees_images() {
                    tells(Told::Copies(self.window.get() as isize));
                }
            }
            Does::FindGames => {
                let found = installed(&self.kept.borrow());
                *self.installs.borrow_mut() = found;
                self.opens_any();
            }
            Does::GameFolder => self.takes_folder(),
            Does::SavePicture => {
                let own = self.object.borrow().as_ref().filter(|own| own.is_shown).map(|own| {
                    let name = own.file.rsplit_once('/').map_or(own.file.as_str(), |own| own.1);
                    name.rsplit_once('.').map_or(name, |own| own.0).to_string()
                });
                own.into_iter().for_each(|own| tells(Told::Saves(own)));
            }
            // Their keys do nothing while no object is open: the menu has both grey then.
            Does::Exploded | Does::Slicing if !self.sees_model() => {}
            // Off it goes at any time, as when one comes from an object that had a model.
            Does::Exploded if !now.is_exploded && self.has_only_effects() => {}
            Does::Slicing if !now.is_sliced && self.has_only_effects() => {}
            Does::Exploded => {
                now.is_exploded = !now.is_exploded;
                self.now.set(now);
                tells(Told::Opens(Opens::View(now.is_exploded)));
                self.lay_out();
            }
            Does::Explode | Does::Slice | Does::Ground => {}
            Does::LevelGround => self.grounds(0),
            Does::OtherIsland => {
                crate::land::switch_island();
                self.reads_as(self.plays.borrow().picks, !self.laying.is_on());
            }
            Does::HasGround => {
                now.has_ground = !now.has_ground;
                self.now.set(now);
                self.lay_out();
            }
            Does::Slicing => self.slices(Slices::Shown(!now.is_sliced)),
            Does::FlipSlice => self.slices(Slices::Flip),
            Does::SlicesWith => {
                let own = self.sliced.get().with;
                let line = |it: With| Line::choice(it.name(), it == own, Does::SliceWith(it));
                self.asks(does, &With::all().map(line).collect::<Vec<_>>());
            }
            Does::SliceWith(own) => {
                self.slices(Slices::With(own));
                if own.is_hole() {
                    self.flashes(slice_tool::HOW_TO_PLACE);
                }
            }
            Does::Together => tells(Told::Opens(Opens::Together)),
            Does::Directions => {
                let own = self.opened.get().direction;
                let line = |(it, name): (Direction, &str)| {
                    Line::choice(name, it == own, Does::Direction(it))
                };
                self.asks(does, &Direction::ALL.map(line));
            }
            Does::Direction(own) => tells(Told::Opens(Opens::Toward(own))),
            Does::Turntable => {
                tells(Told::Opens(Opens::Turntable(!self.opened.get().turns)));
            }
            Does::Shows => self.asks(does, &menus::shows(now)),
            Does::Show(name) => tells(Told::Plays(name)),
            Does::Shot(number) => tells(Told::Films(number)),
            Does::LookMenu => self.asks(does, &self.view_lines(now)),
            Does::NoriaPreview(pick) => {
                let picks = {
                    let mut plays = self.plays.borrow_mut();
                    let groups = preview_groups(self.object.borrow().as_ref(), &plays);
                    let current = plays.picks.preview;
                    let Some(next) = preview_choice(groups, pick, current) else { return };
                    if next == current {
                        return;
                    }
                    // A second choice can arrive before the first reload finishes.
                    plays.picks.preview = next;
                    plays.picks
                };
                self.picks(picks);
            }
            Does::LightMenu => self.asks(does, &menus::light(now, self.plays.borrow().at_night)),
            Does::SoundMenu => self.asks(does, &self.sounds.lines()),
            Does::Sounds => self.sounds.turns(),
            Does::Volume(own) => self.sounds.takes_level(own),
            Does::Once(own) => self.sounds.once(own),
            Does::Listen => {
                self.listen.turns();
                rings(self.window.get(), LISTEN, TIME_MS);
                self.lay_out();
            }
            Does::Heard | Does::HeardTime => {}
            Does::Wait(way) => {
                now.waits = way;
                self.now.set(now);
                tells(Told::Waits(now.waits));
                self.keeps(V_SYNC, way.word());
                self.graphics_changed();
            }
            Does::FullScreen => self.fills_screen(),
            Does::Theme(number) => {
                now.theme = number;
                self.now.set(now);
                self.paint_frame();
                self.keeps(THEME, THEMES[number].name);
                self.lay_out();
            }
            Does::Larger => {
                now.is_larger = !now.is_larger;
                self.now.set(now);
                self.keeps(LARGER, if now.is_larger { "on" } else { "off" });
                self.scale();
            }
            Does::ResetWindow => {
                ShowWindow(self.window.get(), 9); // SW_RESTORE
                let scaled = |own: i32| own * GetDpiForWindow(self.window.get()) as i32 / USUAL_DPI;
                let (across, down) = (scaled(WIDE), scaled(HIGH));
                SetWindowPos(self.window.get(), null_mut(), 40, 40, across, down, 0x4);
                placed::puts(self.window.get(), ""); // in the middle, and no larger than the screen
            }
            Does::Keys => self.shows_shortcuts(),
            Does::About => self.tells(
                TITLE,
                concat!(
                    "Version ",
                    env!("CARGO_PKG_VERSION"),
                    "\n\nAn unofficial fan tool. It reads the archives of Anno 117 and 1800 in the \
                     order the game loads them and never writes to them.\n\nWhat each version \
                     brought: Help > What's new."
                ),
            ),
            Does::Changes => {
                let look = (self.theme(), self.own_letters());
                let shown =
                    paper::show(self.window.get(), look, (WHATS_NEW, &changes()), (None, false));
                shown.err().into_iter().for_each(|why| self.say(why));
            }
            Does::CheckForUpdates => self.checks_for_updates(),
            Does::Web(page) => self.opens_folder(Path::new(page)),
            Does::Quit => self.closes(),
            Does::ExtractWhat(number) => {
                self.extract.what.set(number);
                self.lay_out();
            }
            Does::Extract(act) => self.acts(act),
            Does::MoreOptions => {
                turn(&self.more_options);
                self.keeps(MORE_OPTIONS, if self.more_options.get() { "on" } else { "off" });
            }
            Does::MoreTools => {
                turn(&self.more_tools);
                self.keeps(MORE_TOOLS, if self.more_tools.get() { "on" } else { "off" });
            }
        }
    }

    /// The object is a file that has neither a model nor pictures.
    fn has_only_text(&self) -> bool {
        self.object.borrow().as_ref().is_some_and(|own| !has_model(&own.file))
    }

    fn tells(&self, title: &str, text: &str) {
        if tour::instead("a box", &format!("{title} | {text}")) {
            return;
        }
        // The program's own box, in its colours, not the light one of Windows.
        self.chooses(title, text, &["Close"]);
    }

    fn copies(&self, text: &str) {
        if !saved::text_to_clipboard(self.window.get(), text) {
            return self.say("Another program has the clipboard".into());
        }
        self.say(match text.lines().count() {
            0 | 1 => format!("Copied: {text}"),
            many => {
                let first = text.lines().next().unwrap_or_default();
                format!("Copied: {first} and {} more", list::thousands(many - 1))
            }
        });
    }

    /// The picture fills the whole screen, or does not any more.
    fn fills_screen(&self) {
        let window = self.window.get();
        let is_seen = self.object.borrow().as_ref().is_some_and(|own| own.is_shown);
        // Out of it one always comes.
        if self.before.get().is_none() && !is_seen {
            return self.say("Open a 3D model first".into());
        }
        let (style, place) = if let Some(before) = self.before.take() {
            before
        } else {
            let mut place = Rect::default();
            GetWindowRect(window, &mut place);
            self.before.set(Some((GetWindowLongPtrW(window, STYLE), place)));
            (POPUP as isize, screen_of(window).whole)
        };
        let Rect { left, top, right, bottom } = place;
        // SAFETY: GWL_STYLE is a number, not the address of what answers.
        unsafe {
            SetWindowLongPtrW(window, STYLE, style);
            let (across, down) = (right - left, bottom - top);
            SetWindowPos(window, null_mut(), left, top, across, down, FRAME_CHANGED);
            let is_full = self.before.get().is_some();
            self.bar_rests.turns(is_full);
            if is_full {
                rings(window, REST, rests::CHECK_MS);
            } else {
                KillTimer(window, REST);
            }
        }
        self.lay_out();
    }

    /// A key while the window itself has them, and not the picture or a field; whether it was one
    /// for the list or the picture. What is on show has them as in the Python program, which gave
    /// it the keyboard as soon as it was there; but the user can walk on through the list.
    fn moves_or_turns(&self, key: usize) -> bool {
        let is_first = self.is_walking.get() || !self.sees_model();
        if is_first && self.moves(key) {
            return true;
        }
        if matches!(key, LEFT | RIGHT) {
            self.does(Does::Frame(key == RIGHT));
            return true;
        }
        self.turns_picture(key as u32) || !is_first && self.moves(key)
    }

    /// Give the picture a key that turns its camera; whether it is one.
    fn turns_picture(&self, key: u32) -> bool {
        let own = key & !OPPOSITE;
        let is_one = self.sees_model() && (Camera::knows(own) || matches!(own, HOME | HOME_KEY));
        if is_one {
            let _ = self.tell.send(Told::Does(Event::Key(key)));
        }
        is_one
    }

    /// A key for the list; whether it was one.
    fn moves(&self, key: usize) -> bool {
        let by = [(0x26, -1), (0x28, 1)].into_iter().find(|own| own.0 == key); // up, down
        if let Some((_, by)) = by.filter(|_| GetKeyState(SHIFT) < 0) {
            let (list, line) = (self.places.get().list, self.letters.borrow().line);
            if list.right > list.left && self.list.extends(by, &inner(list, 1), line) {
                self.lay_out();
                return true;
            }
        }
        let places = self.places.get();
        if places.list.right <= places.list.left || self.list.is_empty() {
            return false;
        }
        let line = self.letters.borrow().line;
        let (is_one, chosen) = self.list.key(key, &inner(places.list, 1), line);
        if is_one {
            self.is_walking.set(self.is_walking.get() || key != ENTER);
            let is_seen = self.is_on_show(chosen.as_ref());
            self.shows(chosen.filter(|_| !is_seen));
        }
        is_one
    }

    /// Say it over the picture for some seconds.
    fn flashes(&self, what: &str) {
        if !what.is_empty() {
            tour::instead("says over the picture", what);
        }
        self.note.says(what);
        self.lay_notes();
        let window = self.window.get();
        if what.is_empty() {
            KillTimer(window, NOTE);
        } else {
            rings(window, NOTE, NOTE_MS);
        }
    }

    fn lay_notes(&self) {
        let has_object = self.object.borrow().as_ref().is_some_and(|own| own.is_shown);
        let place = if has_object { self.places.get().picture } else { Rect::default() };
        for own in [&self.note, &self.times] {
            own.lay((self.theme(), self.own_letters()), place);
        }
    }

    /// The boxes of the .ifo, from the list of parts.
    fn shows_markers(&self, own: bool) {
        let (mut now, own) = (self.now.get(), Sees::Markers(own));
        now.wishes.take(own);
        self.now.set(now);
        let _ = self.tell.send(Told::Sees(own));
        self.lay_out();
    }

    /// Whether it has joints, and boxes or outlines of an .ifo.
    /// Whether that names the ground which it takes; and whether its ground can move.
    fn has_lines(&self) -> [bool; 4] {
        let plays = self.plays.borrow();
        let builds = anno_files::markers::BUILDS;
        let has_plot = plays.markers.outlines.iter().any(|own| own.0 == builds);
        let has_markers = !plays.markers.counts().is_empty();
        [plays.joints > 0, has_markers, has_plot, plays.ground.is_some()]
    }

    /// Some switches change little that is seen at once: say what to look for (viewer_menu.py).
    /// The building on show gets what stands beside it, or stands alone again.
    fn stands_anew(&self) {
        let (now, picks) = (self.now(), self.plays.borrow().picks);
        let is_of_use = now.farm.why_not().is_none() || now.ground.why_not().is_none();
        if is_of_use || now.is_laid || self.laying.is_on() {
            self.reads_as(picks, !self.laying.is_on());
        }
    }

    fn explains(&self, own: Sees) {
        let joints = self.plays.borrow().joints;
        match own {
            Sees::Sides(true) => self.flashes(SIDES),
            Sees::Inside(false) => self.flashes(FRONTS),
            Sees::Bones(true) => {
                let end = if joints == 1 { "" } else { "s" };
                self.flashes(&format!("In orange: {} bone{end}", thousands(joints)));
            }
            Sees::Markers(true) => {
                self.flashes(&ifo_lines::told(&self.plays.borrow().markers));
            }
            Sees::Signs(true) => self.flashes(&self.plays.borrow().signs.told()),
            Sees::Judges(None) => self.flashes(""),
            Sees::Sides(_)
            | Sees::Inside(_)
            | Sees::Bones(_)
            | Sees::Markers(_)
            | Sees::Signs(_) => {
                self.flashes("");
            }
            _ => {}
        }
    }

    /// What the user does with the parts tree.
    fn does_tree(&self, own: tree::Act) {
        let tells = |own| self.tell.send(Told::Opens(own)).unwrap_or_default();
        match own {
            tree::Act::Shows => {
                self.tree.has_keys.set(false);
                self.does(Does::Sees(Sees::Tree(!self.now.get().wishes.tree)));
                self.lay_out();
            }
            tree::Act::Row(row) => {
                let own = self.tree.key(row).filter(|_| self.tree.at() != Some(row));
                own.into_iter().for_each(|own| self.tell.send(Told::Row(own)).unwrap_or_default());
            }
            tree::Act::Alone(row) => {
                self.tree.key(row).into_iter().for_each(|own| tells(Opens::Place(own)));
            }
            tree::Act::Eye(row) => {
                let own = self.tree.key(row).zip(self.tree.is_hidden(row));
                own.into_iter().for_each(|(own, is)| tells(Opens::Hides(own, !is)));
            }
            tree::Act::Opens(row) => {
                self.tree.turns(row, None);
                self.lay_out();
            }
        }
    }

    /// A key while the parts tree has them; whether it was one for it.
    fn keys_of_tree(&self, key: usize) -> bool {
        let at = self.tree.at();
        let does = match key {
            DOWN | UP => self.tree.next(key == DOWN).map(tree::Act::Row),
            LEFT | RIGHT => {
                if at.is_some_and(|at| self.tree.turns(at, Some(key == RIGHT))) {
                    self.lay_out();
                } else if let Some(row) =
                    at.filter(|_| key == LEFT).and_then(|at| self.tree.holder(at))
                {
                    // Of one that is shut it goes to the one that holds it, as Tk's lists do.
                    self.does_tree(tree::Act::Row(row));
                }
                return true;
            }
            ENTER => at.map(tree::Act::Alone),
            SPACE => at.map(tree::Act::Eye),
            _ => return false,
        };
        does.into_iter().for_each(|own| self.does_tree(own));
        true
    }

    /// A key while the list of parts has them; whether it was one for it.
    fn keys_of_parts(&self, key: usize) -> bool {
        let at = self.outline.at();
        let does = match key {
            DOWN | UP => self.outline.next(key == DOWN).map(Does::Row),
            LEFT | RIGHT => {
                let is_turned = at.is_some_and(|at| self.outline.turns(at, Some(key == RIGHT)));
                if is_turned {
                    self.lay_out();
                }
                return true;
            }
            SPACE => at.map(Does::Eye),
            _ if key == usize::from(b'H') => {
                let own = self.outline.hides(&self.picked.borrow().hidden);
                let Some(own) = own else { return false };
                let _ = self.tell.send(Told::Hides(own));
                return true;
            }
            _ => return false,
        };
        does.into_iter().for_each(|own| self.does(own));
        true
    }

    fn part_at(&self, x: i32, y: i32) -> Option<usize> {
        self.part_where(x, y, |own| own.does.is_some())
    }

    /// The uppermost part there for which *is_one* holds.
    fn part_where(&self, x: i32, y: i32, is_one: impl Fn(&Part) -> bool) -> Option<usize> {
        let parts = self.parts.borrow();
        let is_in = holds(&self.places.get().images, x, y);
        parts.iter().rposition(|own| {
            let is_hidden = matches!(own.does, Some(Does::Image(_))) && !is_in;
            is_one(own) && !is_hidden && holds(&own.place, x, y)
        })
    }

    /// The picture frames what the row of the parts tree under the mouse stands for.
    fn points_row(&self, near: Option<usize>) {
        let row = near.and_then(|own| match self.parts.borrow().get(own)?.does {
            Some(Does::Tree(tree::Act::Row(row))) => self.tree.key(row),
            _ => None,
        });
        if self.under_row.replace(row) != row {
            self.tell.send(Told::Under(row)).unwrap_or_default();
        }
    }

    /// Over the time line stands the time that a click there goes to.
    fn points(&self, x: i32, y: i32) {
        let is_held = self.slides.get().is_some_and(|own| own.0 == Does::Goto);
        let line = self.parts.borrow().iter().find(|own| own.does == Some(Does::Goto)).cloned();
        let place = line.map(|own| own.place).filter(|own| is_held || holds(own, x, y));
        let own = place.zip(self.plays.borrow().loops);
        let Some((place, own)) = own else {
            if !self.pointed.is_empty() {
                self.pointed.says("");
                self.pointed.stands_over((self.theme(), self.own_letters()), 0, Rect::default());
            }
            return;
        };
        let (left, right) = (place.left + part::KNOB, place.right - part::KNOB);
        let x = x.clamp(left, right.max(left));
        let share = (x - left) as f32 / (right - left).max(1) as f32;
        self.pointed.says(&clock::written(own.second(share), own.length));
        self.pointed.stands_over((self.theme(), self.own_letters()), x, place);
    }

    /// A key while the frame stands round a part; whether it was for that.
    fn keys_of_ring(&self, key: usize) -> bool {
        let part = self.ring.part(&self.parts.borrow());
        let Some(part) = part.map(|at| self.parts.borrow()[at].clone()) else { return false };
        let Part { place, kind, does: Some(does), .. } = part else { return false };
        if let (Does::Image(number), Kind::Card) = (does, kind)
            && let Some(to) = self.images.moved(number, key)
        {
            self.images.sees(to);
            self.ring.stands_at(Does::Image(to));
            self.lay_out();
            return true;
        }
        match (key, ring::share(kind)) {
            (ESCAPE, _) => {
                let handled = self.ring.consumes_escape();
                self.redraw();
                return handled;
            }
            (SPACE | ENTER, None) => {
                if matches!(does, Does::Image(_)) {
                    self.ring.hides();
                    self.does(does); // its middle may be out of sight
                    return true;
                }
                let (x, y) = ((place.left + place.right) / 2, (place.top + place.bottom) / 2);
                self.presses(x, y, false);
                self.releases(x, y);
            }
            (_, Some(_)) if does == Does::Goto => {
                let Some(own) = self.plays.borrow().loops else { return false };
                let to = ring::step(key, own.at(clock::shown()), own.length);
                let Some(to) = to else { return false };
                let is_running = !self.rests.get();
                self.goes_to(own.second((to / own.length) as f32));
                if is_running {
                    self.does(Does::Play);
                }
            }
            (_, Some(share)) => {
                let Some(to) = ring::step(key, f64::from(share), 1.0) else { return false };
                let across = f64::from(place.right - place.left - 2 * part::KNOB);
                self.slides_to(does, place.left + part::KNOB + (to * across).round() as i32);
            }
            _ => return false,
        }
        true
    }

    /// The mouse is there.
    fn nears(&self, x: i32, y: i32) {
        let window = self.window.get();
        if let Some(below) = self.held.get() {
            let (bar, line) = (self.places.get().bar, self.letters.borrow().line);
            if let Some(thumb) = self.list.thumb(bar, line) {
                let free = (bar.bottom - bar.top) - (thumb.bottom - thumb.top);
                let share = (y - below - bar.top) as f32 / free.max(1) as f32;
                self.list.scroll_to(share, &bar, line);
            }
            return self.redraw();
        }
        if let Some((own, _)) = self.slides.get() {
            self.points(x, y);
            return self.slides_to(own, x);
        }
        if self.images.zoom().drags(x, y) {
            return self.redraw();
        }
        if self.texts.table.drags(y, &self.places.get().table, &self.letters.borrow()) {
            return self.redraw();
        }
        self.points(x, y);
        let near = self.part_at(x, y);
        let was_field = !self.near_field.replace(null_mut()).is_null();
        let hinted = self.part_where(x, y, |own| own.does.is_some() || own.hint.is_some());
        let has_moved = self.near.replace(near) != near;
        // One that put itself away after the mouse had been on it: the next rest brings it again.
        let is_gone = self.hint.borrow().as_ref().is_some_and(|own| !own.is_seen());
        if self.hinted.replace(hinted) != hinted || has_moved || was_field || is_gone {
            self.points_row(near);
            self.hides_hint();
            let is_next = self
                .hint_gone
                .get()
                .is_some_and(|own| own.elapsed().as_millis() < hint::NEXT_WITHIN_MS);
            let wait = if is_next { 1 } else { hint::RESTS_MS };
            rings(window, HINT, wait);
            self.redraw();
        }
        let size = size_of::<Track>() as u32;
        let mut track = Track { size, flags: 2, window, time: 0 }; // TME_LEAVE
        TrackMouseEvent(&mut track);
    }

    /// The mouse is over that window inside this one.
    fn nears_field(&self, window: Pointer) {
        if self.near_field.replace(window) != window {
            self.hides_hint();
            if !self.hint_of_field().is_empty() {
                rings(self.window.get(), HINT, hint::RESTS_MS);
            }
        }
    }

    fn hint_of_field(&self) -> &'static str {
        let own = self.near_field.get();
        match self.fields.get().iter().position(|&field| field == own) {
            _ if own.is_null() => "",
            None if own == self.search.get() => hint::SEARCH,
            None => "",
            Some(TYPES) => hint::TYPES,
            Some(field) => hint::about(Does::Choices(field)),
        }
    }

    /// Whether one was there.
    fn hides_hint(&self) -> bool {
        KillTimer(self.window.get(), HINT);
        let was_there = self.hint.take().is_some();
        if was_there {
            self.hint_gone.set(Some(Instant::now()));
        }
        was_there
    }

    /// What the pointer looks like there; None: as usual.
    fn pointer_at(&self, x: i32, y: i32) -> Option<usize> {
        if self.images.zoom_at(x, y).is_some() {
            return Some(ALL_WAYS);
        }
        let parts = self.parts.borrow();
        let own = parts.get(self.part_at(x, y)?)?;
        let is_link = matches!(own.kind, Kind::Link(..) | Kind::Card | Kind::Tile | Kind::Pick(_))
            || own.does == Some(Does::Goto)
            || matches!((own.kind, own.does), (Kind::Label(..), Some(Does::Text(_))));
        is_link.then_some(HAND)
    }

    /// Where that window stands inside this one.
    fn place_of(&self, own: Pointer) -> Rect {
        let mut place = Rect::default();
        let mut corner = Point { x: 0, y: 0 };
        GetWindowRect(own, &mut place);
        ClientToScreen(self.window.get(), &mut corner);
        Rect {
            left: place.left - corner.x,
            top: place.top - corner.y,
            right: place.right - corner.x,
            bottom: place.bottom - corner.y,
        }
    }

    /// The mouse has rested on a part.
    fn shows_hint(&self) {
        let window = self.window.get();
        KillTimer(window, HINT);
        let part = self.hinted.get().and_then(|own| self.parts.borrow().get(own).cloned());
        let (place, text) = match (part, self.near_field.get()) {
            (Some(Part { place, hint: Some(own), .. }), _) => (place, own.to_string()),
            (Some(Part { place, does: Some(Does::Time), .. }), _) => (place, self.clip_told()),
            (Some(Part { place, does: Some(does), .. }), _) => (place, hint::about(does).into()),
            (_, own) if !own.is_null() => (self.place_of(own), self.hint_of_field().into()),
            _ => return,
        };
        if text.is_empty() || self.hint.borrow().as_ref().is_some_and(|own| own.is_seen()) {
            return;
        }
        let of = hint::on_screen(window, place);
        let hint = Hint::show(window, &text, self.theme(), self.own_letters(), of);
        self.hint.replace(Some(hint));
    }

    /// Which picture of the clip is shown, and what plays.
    fn clip_told(&self) -> String {
        let plays = self.plays.borrow();
        let Some(own) = &plays.loops else { return String::new() };
        let name = plays.sequences.iter().find(|own| Some(own.id) == plays.picks.sequence);
        let name = name.map_or("", |own| own.text.as_str());
        let told = clock::told(own, clock::shown(), plays.tracks, name);
        // How the sequence runs, as Python says it there.
        told + &plays.timing.as_ref().map(bars::timed).unwrap_or_default()
    }

    /// A chain can show its working trees alongside its built-in fields.
    fn view_of(&self, mut now: menus::Now) -> menus::Now {
        if self.is_scene()
            && let Some(on) = self.scenes.area()
        {
            now.wishes.area = on;
        }
        now
    }

    fn view_lines(&self, now: menus::Now) -> Vec<Line> {
        let mut lines = menus::view(
            self.view_of(now),
            self.level_lines(),
            &self.picked.borrow(),
            self.has_lines(),
        );
        let plays = self.plays.borrow();
        let groups = preview_groups(self.object.borrow().as_ref(), &plays);
        if let Some(preview) = menus::noria_preview(groups, plays.picks.preview) {
            lines.extend([Line::Rule, preview]);
        }
        lines
    }

    /// Ctrl+K: any object of the game and any command of the menus.
    /// The menus as they are now, with what they are called.
    fn menus(&self) -> Vec<(&'static str, Vec<Line>)> {
        let now = self.now();
        let mut all = vec![("Menu", menus::main(now))];
        if self.object.borrow().is_some() {
            all.push(("Shows", menus::shows(now)));
            all.push(("Lighting", menus::light(now, self.plays.borrow().at_night)));
            all.push(("View", self.view_lines(now)));
            let (saves, rare) = (self.picture_lines(), self.sounds.rare());
            let more = menus::more(now, saves, self.model_lines(), rare);
            all.push(("Asset", more));
        }
        all
    }

    fn finds(&self) {
        if tour::instead("the box that finds anything", "is not opened") {
            return;
        }
        let shelf = self.shelf();
        let of = |(file, name): Marked, place: &str| {
            let icon = shelf.as_ref().map(|own| leads::of(own, &file).icon).unwrap_or_default();
            Entry { name, place: place.into(), key: "", runs: Runs::Opens(file), icon }
        };
        let (mut commands, mut viewing) = (Vec::new(), Vec::new());
        for (place, all) in self.menus() {
            let is_seen = matches!(place, "Shows" | "Lighting" | "View");
            let to = if is_seen { &mut viewing } else { &mut commands };
            to.extend(find::of_menu(all, place));
        }
        let mut first: Vec<Entry> = Vec::new();
        if !self.has_outside(self.which.get()) || self.include_game.get() {
            first.extend(self.starred().into_iter().map(|own| of(own, "Favorite")));
            first.extend(self.recent().into_iter().take(5).map(|own| of(own, "Recent")));
        }
        first.extend(viewing.iter().take(3).chain(&commands).cloned());
        let mut all = shelf.as_ref().map_or(Vec::new(), |own| match self.mod_list(own) {
            Some(list) => leads::named_in(own, &list.scope),
            None => leads::named(own),
        });
        all.extend(viewing.into_iter().chain(commands));
        let icon = |icon: &str| self.icons.give(shelf.as_ref()?, icon, find::ICON);
        let look = (self.theme(), &self.own_letters());
        match find::ask(self.window.get(), (&all, &first), look, &icon, find::FOOT) {
            Some(Runs::Does(does)) => self.does(does),
            Some(Runs::Opens(file)) => self.opens_marked(Some(&(file, String::new()))),
            None => {}
        }
    }

    fn presses(&self, x: i32, y: i32, is_twice: bool) {
        self.stop_list_pull();
        self.hides_hint();
        self.pressed.take(); // one that was let go in another window
        self.is_walking.set(false);
        SetFocus(self.window.get());
        let (places, line) = (self.places.get(), self.letters.borrow().line);
        if holds(&places.list, x, y) {
            let is_held = |key: i32| GetKeyState(key) < 0;
            let place = inner(places.list, 1);
            if !is_twice && (is_held(SHIFT) || is_held(CONTROL)) {
                let left = self.list.adds(y, &place, line, is_held(SHIFT));
                if left.is_none() || self.is_on_show(left.as_ref()) {
                    return self.lay_out();
                }
                return self.shows(left);
            }
            let sign = self.letters.borrow().wide("▸ ", Font::Usual);
            if self.list.turns_at(Point { x, y }, &place, line, sign, is_twice) {
                return self.lay_out();
            }
            let chosen = self.list.press(y, &place, line, is_twice);
            if chosen.is_none() {
                if self.lays_street() {
                    return self.lay_out();
                }
                if let Some(why) = self.list.why_not() {
                    self.say(why);
                }
                // A title turned and other rows may be under the mouse now, or none is there: a
                // pull from here would choose what nobody meant.
                return self.lay_out();
            }
            let window = self.window.get();
            let tolerance =
                GetSystemMetricsForDpi(SM_CYDRAG, GetDpiForWindow(window)).unsigned_abs();
            self.pulls_list.set(list::Pull::Pressed { y, tolerance });
            SetCapture(window);
            if self.is_on_show(chosen.as_ref()) {
                return self.lay_out(); // it would only be read again
            }
            return self.shows(chosen);
        }
        if holds(&places.bar, x, y)
            && let Some(thumb) = self.list.thumb(places.bar, line)
        {
            if y < thumb.top || y >= thumb.bottom {
                let by = ((places.bar.bottom - places.bar.top) / (line + 1)) as isize;
                let place = inner(places.list, 1);
                self.list.scroll(if y < thumb.top { -by } else { by }, &place, line);
            } else {
                self.held.set(Some(y - thumb.top));
                SetCapture(self.window.get());
            }
            return self.redraw();
        }
        self.outline.has_keys.set(holds(&places.outline, x, y));
        self.tree.has_keys.set(holds(&places.tree, x, y));
        self.texts.table.has_keys.set(false);
        if holds(&places.table, x, y) {
            let is_held = |key: i32| GetKeyState(key) < 0;
            let held = [is_held(SHIFT), is_held(CONTROL)];
            let file = {
                let letters = self.letters.borrow();
                self.texts.table.presses((x, y), &places.table, &letters, is_twice, held)
            };
            if self.texts.table.is_held() {
                SetCapture(self.window.get());
            }
            return self.opens_used(file);
        }
        if holds(&places.images, x, y)
            && let Some(own) = self.images.zoom_at(x, y)
        {
            if is_twice {
                own.does(zoom::Act::Fit);
                return self.lay_out();
            }
            own.takes(x, y);
            SetCapture(self.window.get());
            return;
        }
        let part = self.part_at(x, y);
        let does = part.and_then(|own| self.parts.borrow()[own].does);
        if let Some(Does::Tree(tree::Act::Row(row))) = does.filter(|_| is_twice) {
            return self.does_tree(tree::Act::Alone(row));
        }
        if let Some(Does::Row(row)) = does.filter(|_| is_twice) {
            return self.does(Does::OpensRow(row));
        }
        if let Some(own @ (Does::Goto | Does::Explode | Does::Heard | Does::Slice | Does::Ground)) =
            does
        {
            self.slides.set(Some((own, own == Does::Goto && !self.rests.get())));
            SetCapture(self.window.get());
            return self.slides_to(own, x);
        }
        match does {
            // A menu opens as soon as the button is down.
            Some(
                own @ (Does::Menu
                | Does::Games
                | Does::Kinds
                | Does::Regions
                | Does::Choices(_)
                | Does::More
                | Does::ImageKinds
                | Does::Extract(Act::Asks(_))
                | Does::Shows
                | Does::Sequences
                | Does::States
                | Does::Ships
                | Does::Models
                | Does::Directions
                | Does::SlicesWith
                | Does::LookMenu
                | Does::LightMenu
                | Does::SoundMenu),
            ) => self.does(own),
            // Not the part's number: the window may be laid anew before the button goes up.
            _ => self.pressed.set(does),
        }
    }

    /// That is seen already, or on its way: as a model, whole.
    fn is_on_show(&self, chosen: Option<&Chosen>) -> bool {
        let object = self.object.borrow();
        let Some((chosen, own)) = chosen.zip(object.as_ref()) else { return false };
        own.file == chosen.file
            && self.shelf().is_some_and(|shelf| shelf.which() == own.which)
            && own.why.is_empty()
            && !self.sees_images()
            && self.plays.borrow().picks.model.is_none()
    }

    fn stop_list_pull(&self) {
        if self.pulls_list.take() != list::Pull::Idle {
            let window = self.window.get();
            KillTimer(window, PULLS);
            if GetCapture() == window {
                ReleaseCapture();
            }
        }
    }

    fn releases(&self, x: i32, y: i32) {
        self.stop_list_pull();
        let is_let_go = self.images.zoom().is_let_go() || self.texts.table.is_let_go();
        if self.held.take().is_some() || is_let_go {
            ReleaseCapture();
            return self.redraw();
        }
        if let Some((_, goes_on)) = self.slides.take() {
            self.points(-1, -1);
            ReleaseCapture();
            if goes_on {
                self.does(Does::Play);
            }
            return self.redraw();
        }
        let pressed = self.pressed.take();
        let there = self.part_at(x, y).and_then(|own| self.parts.borrow()[own].does);
        pressed.filter(|_| pressed == there).into_iter().for_each(|own| self.does(own));
    }

    fn shows_one_of(&self, files: &[String]) -> bool {
        self.object.borrow().as_ref().is_some_and(|own| files.contains(&own.file))
    }

    /// The right button: what can be done with the object under it in the list.
    fn asks_object(&self, x: i32, y: i32) {
        let places = self.places.get();
        let near = self.part_at(x, y).and_then(|own| self.parts.borrow().get(own)?.does);
        let icon = match near {
            Some(Does::Built(own)) => Some(own),
            _ if holds(&places.list, x, y) => None,
            _ => return,
        };
        let line = self.letters.borrow().line;
        let mut at = Point { x, y };
        ClientToScreen(self.window.get(), &mut at);
        let under = Under { x: at.x, y: at.y, above: at.y, least: 0 };
        // A click on one of several leaves them chosen, on a title too (`_show_list_menu`).
        if let Some(icon) = icon {
            let chosen = self.list.goes_in(icon);
            if chosen.is_none() {
                return self.lay_out();
            }
            if !self.is_on_show(chosen.as_ref()) {
                self.shows(chosen);
            }
        } else if !self.list.has_several_at(y, &inner(places.list, 1), line) {
            if let Some(is_shut) = self.list.section_at(y, &inner(places.list, 1), line) {
                self.lay_out();
                return self.asks_at(&menus::section(is_shut), under);
            }
            let chosen = self.list.press(y, &inner(places.list, 1), line, false);
            if chosen.is_none() {
                return self.redraw();
            }
            if !self.is_on_show(chosen.as_ref()) {
                self.shows(chosen);
            }
        } else if !self.shows_one_of(&self.list.several()) {
            // The menu is about the object that is seen: that has to be one of them.
            self.shows(self.list.goes_to(y, &inner(places.list, 1), line));
        }
        let file = self.object.borrow().as_ref().map(|own| own.file.to_lowercase());
        let file = file.unwrap_or_default();
        let shelf = self.shelf();
        let archive = shelf.as_ref().and_then(|own| own.game.archive_of(&file));
        let owner = shelf.as_ref().and_then(|own| owner::of(own, &file));
        let of = (archive, owner.as_deref());
        self.asks_at(&menus::object(self.now(), self.scene_lines(), &file, of), under);
    }

    fn closes(&self) {
        if !self.may_close() {
            return;
        }
        // Closed from the taskbar while it is put away it tells nothing about its size.
        if self.before.get().is_none() && IsIconic(self.window.get()) == 0 {
            let is_zoomed = IsZoomed(self.window.get()) != 0;
            self.keeps(NOT_ZOOMED, if is_zoomed { "off" } else { "on" });
            if !is_zoomed {
                self.keeps(PLACE, &placed::written(self.window.get()));
            }
        }
        // The picture ends first, and with it the program.
        let _ = self.tell.send(Told::Does(Event::Close));
    }
}

/// Without its middle when it is long: its start and its end tell more.
fn elided(text: &str) -> String {
    let own: Vec<char> = text.chars().collect();
    if own.len() <= LONGEST_ASKED {
        return text.into();
    }
    let end = (LONGEST_ASKED - 1) / 2;
    let start: String = own[..LONGEST_ASKED - 1 - end].iter().collect();
    let end: String = own[own.len() - end..].iter().collect();
    format!("{}…{}", start.trim_end(), end.trim_start())
}

/// # Safety
/// Only Windows calls it, with its messages for a window that keeps a `State` or nothing.
unsafe extern "system" fn answers(window: Pointer, kind: u32, word: usize, long: isize) -> isize {
    // SAFETY: `Desk` has the state in a box, and the address is taken back before that goes; it is
    // changed through its own cells only. What Windows sent goes back to it as it came.
    let Some(state) = (unsafe { state_of::<State>(window) }) else {
        // SAFETY: the message goes on to Windows as it came.
        return unsafe { DefWindowProcW(window, kind, word, long) };
    };
    let (x, y) = (i32::from(long as u16 as i16), i32::from((long >> 16) as u16 as i16));
    match kind {
        SIZE if word == 1 => {} // SIZE_MINIMIZED: nothing to lay out
        SIZE => state.lay_out(),
        PAINT => paints(window, |device, inside| state.draws(device, inside)),
        PAINT_BACKGROUND => return 1,
        LIMITS => {
            // Of the five points of MINMAXINFO the fourth: no smaller, or the bars do not fit.
            // They grow with the letters of the screen.
            let dpi = GetDpiForWindow(window) as i32;
            let least = bars::least_size(&screen_of(window).free, dpi);
            // SAFETY: with LIMITS Windows gives the address of a MINMAXINFO, five points, to be
            // written.
            unsafe { (long as *mut [i32; 2]).add(3).write_unaligned(least) };
        }
        COMMAND if word >> 16 & 0xFFFF == TEXT_CHANGED && long as Pointer == state.search.get() => {
            state.lists();
            rings(window, SETTLED, SETTLES_AFTER_MS);
        }
        COMMAND
            if word >> 16 & 0xFFFF == TEXT_CHANGED
                && state.entries.of(long as Pointer) == Some(Field::InText) =>
        {
            let wanted = state.entries.text(Field::InText);
            if state.texts.is_table() {
                state.texts.table.narrows(&wanted);
            } else {
                state.texts.finds(&wanted, state.theme());
            }
            state.lay_out();
        }
        COMMAND
            if word >> 16 & 0xFFFF == TEXT_CHANGED
                && state.entries.of(long as Pointer) == Some(Field::Parts) =>
        {
            state.outline.asks(state.entries.text(Field::Parts));
            state.lay_out();
        }
        // While the user writes, the line for a terminal goes with it.
        COMMAND
            if word >> 16 & 0xFFFF == TEXT_CHANGED
                && state.page.get() == Page::Extract
                && state.more_options.get()
                && GetFocus() == long as Pointer =>
        {
            state.lay_out();
        }
        // It scrolled or was drawn: the numbers of its lines go with it.
        COMMAND if !state.texts.window().is_null() && long as Pointer == state.texts.window() => {
            let letters = state.letters.borrow();
            state.texts.redraws(window, state.places.get().text, &letters);
        }
        NOTIFY => {
            // SAFETY: it is a NOTIFY, and what it brought lives until it is answered.
            if let Some(own) = unsafe { rich::told(long, state.texts.window()) } {
                return isize::from(state.hears_text(own));
            }
        }
        LINK if word == 0 => state.does(Does::OpenLink),
        LINK => {
            let has_marked = !state.texts.marked().is_empty();
            let lines = menus::text(state.texts.link().as_deref(), has_marked);
            state.asks_at(&lines, Under { x, y, above: y, least: 0 });
        }
        WM_CAPTURECHANGED | WM_CANCELMODE if state.pulls_list.get() != list::Pull::Idle => {
            state.stop_list_pull();
            // SAFETY: Windows still handles cancellation of menus and other native controls.
            return unsafe { DefWindowProcW(window, kind, word, long) };
        }
        MOUSE_MOVE if state.pulls_list.get() != list::Pull::Idle => {
            let pull = state.pulls_list.get();
            match pull.moved(y, word & 1 != 0) {
                list::Pull::Idle => {
                    state.stop_list_pull();
                    return 0;
                }
                list::Pull::Pressed { .. } => return 0,
                list::Pull::Dragging if pull != list::Pull::Dragging => {
                    state.pulls_list.set(list::Pull::Dragging);
                    rings(window, PULLS, PULLS_MS);
                }
                list::Pull::Dragging => {}
            }
            let (list, line) = (state.places.get().list, state.letters.borrow().line);
            if (list.top..list.bottom).contains(&y) && state.list.drags(y, &inner(list, 1), line) {
                state.lay_out();
            }
        }
        // The button was let go where this window did not hear of it.
        MOUSE_MOVE
            if word & 1 == 0
                && (state.held.get().is_some()
                    || state.slides.get().is_some()
                    || state.images.zoom().is_held()
                    || state.texts.table.is_held()) =>
        {
            state.releases(-1, -1);
        }
        MOUSE_MOVE => state.nears(x, y),
        SET_CURSOR if word as Pointer == window && long & 0xFFFF == 1 => {
            let mut at = Point::default();
            GetCursorPos(&mut at);
            ScreenToClient(window, &mut at);
            let own = state.pointer_at(at.x, at.y).unwrap_or(ARROW);
            SetCursor(LoadCursorW(null_mut(), own));
            return 1;
        }
        // The mouse went onto the hint: that stays, with what it is about (app/tooltip.py).
        MOUSE_LEFT if state.hint.borrow().as_ref().is_some_and(|own| own.keeps()) => {}
        MOUSE_LEFT => {
            state.points(-1, -1);
            state.hides_hint();
            state.hinted.set(None);
            if state.near.take().is_some() {
                state.points_row(None);
                state.redraw();
            }
        }
        LEFT_DOWN | DOUBLE_CLICK => {
            state.ring.hides();
            state.presses(x, y, kind == DOUBLE_CLICK);
        }
        LEFT_UP => state.releases(x, y),
        RIGHT_UP => state.asks_object(x, y),
        WHEEL => {
            let notches = state.wheel.turns(word);
            if notches == 0 {
                return 0; // a fine wheel or a touchpad: not a whole line yet
            }
            let line = state.letters.borrow().line;
            let is_across = word & 4 != 0; // with Shift
            let (places, mut at) = (state.places.get(), Point { x, y });
            ScreenToClient(window, &mut at);
            if let page @ (Page::Tools | Page::Extract) = state.page.get() {
                let own = if page == Page::Tools { &state.tools_down } else { &state.extract_down };
                own.set((own.get() - notches as i32 * line).max(0));
                state.lay_out();
            } else if holds(&places.table, at.x, at.y) {
                let letters = state.letters.borrow();
                state.texts.table.scrolls(-notches, &places.table, &letters);
                state.redraw();
            } else if holds(&places.tree, at.x, at.y) {
                state.tree.scroll(-notches);
                state.lay_out();
            } else if holds(&places.outline, at.x, at.y) {
                if state.outline.turns_wheel(at.x, at.y, -notches) {
                    state.entries.scrolls(Field::Facts, -notches);
                }
                state.lay_out();
            } else if holds(&places.about, at.x, at.y) {
                state.about.scroll(-notches as i32 * line);
                state.lay_out();
            } else if holds(&places.images, at.x, at.y)
                && let Some(own) = state.images.zoom_at(at.x, at.y)
            {
                own.turns_wheel(at.x, at.y, notches);
                state.lay_out();
            } else if holds(&places.images, at.x, at.y) {
                state.images.scroll(-notches as i32 * line);
                state.lay_out();
            } else if holds(&places.icons, at.x, at.y) {
                state.built_down.set(state.built_down.get() - notches as i32 * 3 * line);
                state.lay_out();
            } else if is_across && holds(&places.list, at.x, at.y) {
                state.list.scroll_across(-notches as i32 * line);
                state.redraw();
            } else if holds(&places.list, at.x, at.y) || holds(&places.bar, at.x, at.y) {
                state.list.scroll(-notches, &inner(places.list, 1), line);
                state.redraw();
            } // else over the picture: it zooms, and Windows hands the wheel on to here
        }
        ACTIVATE if word != 0 => {
            state.jobs.taskbar.is_seen(window);
            // SAFETY: the message goes on to Windows as it came.
            return unsafe { DefWindowProcW(window, kind, word, long) };
        }
        TIMER if word == HINT => state.shows_hint(),
        TIMER if word == PULLS => {
            // KillTimer does not remove a tick already in the message queue.
            let pull = state.pulls_list.get();
            if !pull.scrolls(GetCapture() == window, GetKeyState(VK_LBUTTON) < 0) {
                if pull == list::Pull::Dragging {
                    state.stop_list_pull();
                }
                return 0;
            }
            let (list, line) = (state.places.get().list, state.letters.borrow().line);
            let mut at = Point::default();
            if GetCursorPos(&mut at) != 0
                && ScreenToClient(window, &mut at) != 0
                && !(list.top..list.bottom).contains(&at.y)
                && state.list.drags(at.y, &inner(list, 1), line)
            {
                state.lay_out();
            }
        }
        TIMER if word == TIME => state.shows_time(),
        TIMER if word == LISTEN => state.shows_heard(),
        TIMER if word == NOTE => state.flashes(""),
        TIMER if word == SAYS => state.say(String::new()),
        TIMER if word == WAITS => state.watches_job(),
        TIMER if word == toured::TOUR => state.tours(),
        TIMER if word == VISITED => {
            KillTimer(window, VISITED);
            if let Some(which) = state.which.get() {
                state.trails.borrow_mut().counts(which);
            }
        }
        TIMER if word == plot::PAUSE => state.pauses_plot(true),
        TIMER if word == building::PAUSE => state.pauses_building(false),
        TIMER if word == LOOKED => {
            KillTimer(window, LOOKED);
            state.keeps_view();
            state.remembers();
        }
        TIMER if word == SETTLED => {
            KillTimer(window, SETTLED);
            // While one builds, what was found goes into the hand by a click or Enter only.
            if !state.building.is_on() {
                state.opens_first();
            }
        }
        TIMER if word == REST => {
            if state.bar_rests.looks(state.picture.get()) {
                state.lay_out();
            }
        }
        card::PRESSED => match state.card.takes(word) {
            Some(Press::Copies(own)) => state.copies(&own),
            Some(Press::Folds(section)) => {
                state.lay_out();
                state.keeps(CARD_SECTIONS, &state.card.opened());
                if state.card.is_too_low_for(section) {
                    state.flashes(&format!("Increase the window height to open {section}."));
                }
            }
            Some(Press::Enlarges(number)) => state.enlarges(number),
            Some(Press::Nowhere) => state.lists_nowhere(),
            Some(Press::Style) => state.compares_style(),
            None => {}
        },
        NEWS => state.hears(),
        FULL_SCREEN => state.fills_screen(),
        CLOSE => state.closes(),
        EDIT_COLORS | FIELD_COLORS => {
            SetTextColor(word as Pointer, state.theme().text);
            SetBkColor(word as Pointer, state.theme().field);
            return state.field.get() as isize;
        }
        SCALE_CHANGED => {
            if let Some(&Rect { left, top, right, bottom }) =
                // SAFETY: SCALE_CHANGED brings the address of a RECT that lives until it is answered.
                unsafe { (long as *const Rect).as_ref() }
            {
                let (across, down) = (right - left, bottom - top);
                let how = NO_ACTIVATE_NO_ORDER;
                SetWindowPos(window, null_mut(), left, top, across, down, how);
            }
            state.scale();
        }
        // SAFETY: the message goes on to Windows as it came.
        _ => return unsafe { DefWindowProcW(window, kind, word, long) },
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placement_keeps_its_own_grid_until_both_tools_leave() {
        for game in [Which::Anno117, Which::Anno1800] {
            let visible =
                |build, lay| State::visible_grid(Some(game), Some(Look::Slanted), build, lay);
            assert_eq!(visible(true, false), None);
            assert_eq!(visible(false, true), None);
            assert_eq!(visible(true, true), None);
            let grid = if game == Which::Anno117 { Look::Slanted } else { Look::Game };
            assert_eq!(visible(false, false), Some(grid));
        }
    }

    #[test]
    fn noria_preview_is_local_to_the_shown_117_asset() {
        let mut own = Object {
            which: Which::Anno117,
            lead: Lead::default(),
            file: "test.CFG".into(),
            is_shown: true,
            why: String::new(),
        };
        let mut plays = Plays::default();
        assert!(preview_groups(Some(&own), &plays).is_empty());
        // Disjoint synthetic masks. The viewer receives the real options from the model.
        plays.preview = vec![
            PreviewGroup {
                name: "Wheel motion".into(),
                choices: vec![(1, "Positive rotation".into()), (2, "Negative rotation".into())],
            },
            PreviewGroup {
                name: "Channel".into(),
                choices: vec![(4, "Left".into()), (8, "Right".into())],
            },
        ];
        let groups = preview_groups(Some(&own), &plays);
        let choose = |index, bit, mask| preview_choice(groups, Some((index, bit)), mask);
        let wheel = choose(0, 1, 0).unwrap();
        let both = choose(1, 4, wheel).unwrap();
        assert_eq!(both, 5);
        let Some(Line::Inside(title, lines)) = menus::noria_preview(groups, both) else {
            panic!("expected a preview menu");
        };
        assert_eq!(title, "Noria preview");
        let marked: Vec<_> = lines
            .iter()
            .filter_map(|line| match line {
                Line::Does { text, mark, .. } if !mark.is_empty() => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(marked, ["Wheel motion: Positive rotation", "Channel: Left"]);
        assert!(matches!(lines.last(), Some(Line::Does { does: Does::NoriaPreview(None), .. })));
        assert_eq!(choose(0, 2, both), Some(6));
        assert_eq!(choose(1, 0, both), Some(1));
        assert_eq!(choose(1, 1, both), None);
        assert_eq!(choose(2, 2, both), None);
        assert_eq!(preview_choice(groups, None, both), Some(0));
        let saved = remembered(Picks { preview: both, level: Some(1), ..Picks::default() });
        assert_eq!((saved.preview, saved.level), (0, Some(1)));
        assert!(preview_groups(None, &plays).is_empty());
        plays.picks.is_ruin = true;
        assert!(preview_groups(Some(&own), &plays).is_empty());
        plays.picks.is_ruin = false;
        own.file = SCENE.into();
        assert!(preview_groups(Some(&own), &plays).is_empty());
        own.file = "test.cfg".into();
        own.is_shown = false;
        assert!(preview_groups(Some(&own), &plays).is_empty());
        own.is_shown = true;
        own.which = Which::Anno1800;
        let other = preview_groups(Some(&own), &plays);
        assert!(menus::noria_preview(other, both).is_none());
        assert_eq!(preview_choice(other, Some((0, 1)), both), None);
    }

    #[test]
    fn blender_stills_belong_to_one_asset_on_one_mounted_shelf() {
        for (which, other) in [(Which::Anno117, Which::Anno1800), (Which::Anno1800, Which::Anno117)]
        {
            let (source, replacement, switched) =
                (Arc::new(which), Arc::new(which), Arc::new(other));
            let mut still = Still::default();
            still.request(&source, "a.cfg");
            assert!(still.for_asset(&source, "a.cfg").is_none());
            assert!(!still.finish(&replacement, "a.cfg", "mod.png".into()));
            assert!(!still.finish(&switched, "a.cfg", "other.png".into()));
            assert!(!still.finish(&source, "b.cfg", "b.png".into()));
            assert!(still.finish(&source, "A.cfg", "a.png".into()));
            assert!(!still.finish(&source, "a.cfg", "duplicate.png".into()));
            assert!(still.for_asset(&source, "b.cfg").is_none());
            assert!(still.for_asset(&replacement, "a.cfg").is_none());
            assert!(still.for_asset(&switched, "a.cfg").is_none());
            assert_eq!(still.for_asset(&source, "a.cfg"), Some(&PathBuf::from("a.png")));
            assert_eq!(Arc::strong_count(&source), 1);
        }
    }

    #[test]
    fn closing_and_rendering_the_same_path_again_rejects_the_previous_job() {
        for which in [Which::Anno117, Which::Anno1800] {
            let shelf = Arc::new(which);
            let (news, replies) = mpsc::channel();
            let jobs = Jobs::default();
            let begin = || {
                jobs.starts("render", None, Reporter { news: news.clone(), desk: 0 }, |_| {
                    Ok(job::End::default())
                });
                let News::Job(Word::Ended(number, _)) = replies.recv().unwrap() else { panic!() };
                number
            };
            let mut still = Still::default();
            still.request(&shelf, "a.cfg");
            let first = begin();
            std::mem::take(&mut still);
            assert!(!still.finish(&shelf, "a.cfg", "old.png".into()));
            jobs.ends_now();
            still.request(&shelf, "a.cfg");
            let second = begin();
            assert!(!jobs.is_now(first));
            assert!(jobs.is_now(second));
            assert!(still.finish(&shelf, "a.cfg", "new.png".into()));
            jobs.ended(&Ok(job::End::default()));
            still.request(&shelf, "a.cfg");
            let failed = begin();
            assert!(jobs.is_now(failed));
            jobs.ended(&Err("render failed".into()));
            assert!(!jobs.runs());
            assert_eq!(still.for_asset(&shelf, "a.cfg"), Some(&PathBuf::from("new.png")));
            still.request(&shelf, "a.cfg");
            let retry = begin();
            assert!(jobs.is_now(retry));
            assert!(still.finish(&shelf, "a.cfg", "retry.png".into()));
            jobs.ends_now();
        }
    }

    #[test]
    fn a_late_model_cannot_replace_the_selection_after_close_or_back() {
        let (sender, pending) = mpsc::channel();
        let requests = ModelRequests::new(sender);
        for game in [Which::Anno117, Which::Anno1800] {
            for file in ["a.cfg", "b.cfg", "a.cfg"] {
                assert!(requests.send((game, file)));
            }
            let [(a, _), (b, _), (back, _)] = [(); 3].map(|_| pending.recv().unwrap());
            assert_eq!(a.strong_count(), 0);
            assert_eq!(b.strong_count(), 0);
            assert_eq!(back.strong_count(), 1);
            requests.cancel();
            assert_eq!(back.strong_count(), 0);
        }
    }

    #[test]
    fn long_sources_leave_the_return_button_clear_at_the_narrowest_width() {
        let right = list_width(1060) - 8;
        let title = format!("Source · {}", "very long folder ".repeat(10));
        let path = format!("mods/{title}");
        for dpi in [96, 144] {
            for larger in [false, true] {
                let letters = Letters::new(dpi, larger);
                let mut parts = Vec::new();
                let mut row =
                    bars::Line { parts: &mut parts, letters: &letters, left: 8, right, top: 0 };
                source_row(&mut row, &title, &path, 0);
                parts.iter_mut().for_each(|own| own.fits(&letters));
                let [back, source] = &parts[..] else { panic!("missing source row") };
                assert_eq!(back.does, Some(Does::Outside(outside::Act::Back)));
                assert_eq!(back.place.right, right);
                assert!(source.place.right < back.place.left);
                assert!(source.text.starts_with("Source"));
                assert!(source.text.ends_with('…'));
                assert_eq!(source.hint.as_deref(), Some(path.as_str()));
            }
        }
    }

    #[test]
    fn random_shows_require_a_saved_opt_in_for_every_launch_mode() {
        let mut kept = Kept::default();
        assert!(!random_shows(&kept));
        for (choice, expected) in [("on", true), ("off", false), ("unknown", false)] {
            kept.set(SURPRISE, choice).unwrap();
            assert_eq!(random_shows(&kept), expected);
        }
    }
}
