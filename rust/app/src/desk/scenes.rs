//! Several objects side by side: "Compare assets…" and the menu "Scene" of the Python window
//! (app/anno_asset_browser.py from `_scene_entries` to `open_scene`).
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use anno_effects::chain_ride::Ride;
use anno_files::cfg::Place;
use anno_files::facts::{self, Facts, Link};
use anno_files::game::Which;
use anno_files::helps::Added;
use anno_files::markers::Markers;
use anno_files::people::Actor;
use anno_files::scene::{self, Extent, Kept, SCENE, SUFFIX, Stand};
use anno_files::whole_chain::Chains;

use super::beside::BESIDE;
use super::does::Does;
use super::find::{self, Entry, Runs};
use super::leads::{self, Lead};
use super::popup::Line;
use super::streets::Laid;
use super::trees::Planted;
use super::{News, Object, State, Wanted, is, journal};
use crate::chain_scene::Whole;
use crate::dialog;
use crate::shelf::Shelf;

const STEPS: usize = 50; // that can be undone
const NAMED: usize = 12; // of those that are missing
const KIND: &str = "Scene";
/// How `chain_scene` begins what it says of something that is missing.
const LACKS: &str = "NOT DRAWN: ";
/// How `beside` begins what it says when the kind of a building was guessed.
pub(super) const GUESSED: &str = "GUESSED: ";
/// The step that opens a file, for "Undo".
const LOADS: &str = "Load scene";
const EMPTY: &str = "Empty scene. Choose Asset > Compare assets… to add two assets.";

/// What a scene is changed by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// Put another object beside the one on show.
    Compare,
    /// Put the object on show into it, or one that the user names.
    Add,
    Join,
    /// The panel with their places.
    Arrange,
    Show,
    Save,
    Load,
    Clear,
    Undo,
}

/// The objects of a scene, all of one game, and the streets between them.
type Scene = (Which, Vec<Stand>, Floor, Vec<Option<f64>>);
/// The streets and the trees between them.
pub type Floor = (Laid, Planted, Option<anno_files::scene::Joins>);

/// What was there before a change.
struct Before {
    /// What the change was.
    what: String,
    scene: Scene,
    /// That scene was a chain, with its carts.
    chain: Option<Chain>,
    carts: Option<Arc<Carts>>,
}

#[derive(Default)]
pub struct Scenes {
    now: RefCell<Option<Scene>>,
    revision: Cell<u64>,
    /// What was there before each change, and what that change was.
    before: RefCell<Vec<Before>>,
    /// What the .ifo files say that were read for it: one of Anno 117 has 102 MB.
    read: RefCell<HashMap<(&'static str, String), Rc<Markers>>>,
    /// The number of the last question where a chain stands.
    asked: Cell<u32>,
    /// The chain that it is, and what of that is not shown.
    chain: RefCell<Option<Chain>>,
    /// What drives between the buildings of that chain.
    carts: RefCell<Option<Arc<Carts>>>,
    /// The chain that was asked for last.
    waits: RefCell<Option<Waits>>,
}

/// A chain that is being laid out.
struct Waits<T = Shelf> {
    /// Of the question.
    number: u32,
    shelf: std::sync::Weak<T>,
    revision: u64,
    land: bool,
    /// Its last building, and what helps there.
    chain: (i64, Added),
    /// It is that of a file, where these stand and lie.
    loaded: Option<(Vec<Stand>, Floor)>,
}

impl<T> Waits<T> {
    fn current(&self, number: u32, shelf: &Arc<T>, revision: u64) -> bool {
        self.number == number
            && self.revision == revision
            && self.shelf.ptr_eq(&Arc::downgrade(shelf))
    }

    fn accepts(&self, number: u32, shelf: &Arc<T>, scenes: &Scenes, land: bool) -> bool {
        number == scenes.asked.get()
            && self.current(number, shelf, scenes.revision())
            && (self.loaded.is_some() || self.land == land)
    }
}

impl Scenes {
    fn next_question(&self) -> u32 {
        self.waits.take();
        let number = self.asked.get().wrapping_add(1);
        self.asked.set(number);
        number
    }

    fn shore_request<T>(
        &self,
        waiting: Option<&Waits<T>>,
        which: Which,
        shelf: &Arc<T>,
        land: bool,
        showing_scene: bool,
    ) -> Option<(i64, Added)> {
        if which != Which::Anno1800 {
            return None;
        }
        // Never regenerate the old scene over a newer chain request or a file load.
        if let Some(w) = waiting.filter(|w| w.number == self.asked.get()) {
            return (w.loaded.is_none()
                && w.land != land
                && w.current(self.asked.get(), shelf, self.revision()))
            .then_some(w.chain);
        }
        // The layout belongs to this scene as soon as it is accepted, even
        // before the first frame has been drawn.
        if !showing_scene || !self.carts().is_some_and(|c| c.automatic) {
            return None;
        }
        self.chain().filter(|c| c.shore)?.asked
    }
}

/// The carts of a chain, and the ride of the camera with them.
pub(super) struct Carts {
    pub automatic: bool,
    pub goes: Vec<(Actor, Place)>,
    pub tour: Option<Ride>,
}

/// A chain of the build menu that is the scene, as long as nothing of it is changed.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Chain {
    shore: bool,
    storage: Option<String>,
    /// Scene-only switch. Keep the user's single-object field selection intact.
    area: Option<bool>,
    name: String,
    lacks: Vec<String>,
    /// The kind of the building in its middle, when nothing of the game says it.
    guess: Option<String>,
    /// Its last building, and what helps there. None: it is no chain, but a building with its
    /// neighbors.
    asked: Option<(i64, Added)>,
}

impl Chain {
    /// *said*: what `chain_scene` tells of it.
    fn of(name: String, said: &[String]) -> Self {
        // Before it may stand which building of the chain lacks it.
        let lacks = said.iter().filter_map(|own| own.split_once(LACKS));
        let lacks = lacks.map(|(whose, what)| format!("{}{what}", whose.trim_start()));
        let mut all: Vec<String> = Vec::new();
        for own in lacks {
            if !all.contains(&own) {
                all.push(own);
            }
        }
        let guess = said.iter().find_map(|own| own.strip_prefix(GUESSED)).map(str::to_owned);
        let storage =
            said.iter().find_map(|s| s.strip_prefix("Warehouse access: ").map(String::from));
        let shore = said.iter().any(|s| s == crate::chain_scene::NEEDS_SHORE);
        Self { name, lacks: all, guess, asked: None, area: None, storage, shore }
    }
}

/// How a game is called in a file.
pub(super) fn short(which: Which) -> &'static str {
    match which {
        Which::Anno1800 => "1800",
        Which::Anno117 => "117",
    }
}

impl Scenes {
    /// An undo can restore exactly the previous layout. It still supersedes pending clicks.
    fn replace(&self, scene: Option<Scene>) {
        self.now.replace(scene);
        self.supersedes_clicks();
    }

    fn supersedes_clicks(&self) {
        self.revision.set(self.revision.get().wrapping_add(1));
    }

    pub(super) fn revision(&self) -> u64 {
        self.revision.get()
    }

    pub(super) fn area(&self) -> Option<bool> {
        self.chain.borrow().as_ref()?.area
    }

    pub(super) fn sets_area(&self, on: bool) {
        if let Some(chain) = self.chain.borrow_mut().as_mut() {
            chain.area = Some(on);
        }
    }

    pub(super) fn with(&self, otherwise: super::farms::With) -> super::farms::With {
        use super::farms::With;
        match self.area() {
            Some(true) => With::Area,
            Some(false) => With::Nothing,
            None => otherwise,
        }
    }

    pub(super) fn chain(&self) -> Option<Chain> {
        self.chain.borrow().clone()
    }

    /// None: the scene is no chain, or not any more.
    pub(super) fn carts(&self) -> Option<Arc<Carts>> {
        self.carts.borrow().clone()
    }

    /// Something of the scene is another one: it is no chain any more.
    fn ends_chain(&self) {
        self.chain.take();
        self.carts.take();
    }

    fn loaded_chain(&self, mut chain: Chain, own: Whole, reconstructed: bool) {
        if reconstructed && chain.storage.is_some() {
            chain.storage = Some("Reach unknown. Streets were reconstructed.".into());
        }
        self.chain.replace(Some(chain));
        let carts = Carts { automatic: false, goes: own.goes, tour: own.tour };
        self.carts.replace(Some(Arc::new(carts)));
    }

    /// Those of that game.
    fn stands(&self, which: Which) -> Vec<Stand> {
        let now = self.now.borrow();
        now.as_ref().filter(|own| own.0 == which).map_or(Vec::new(), |own| own.1.clone())
    }

    /// The streets and trees of that game.
    fn floor(&self, which: Which) -> Floor {
        let now = self.now.borrow();
        let own = now.as_ref().filter(|own| own.0 == which);
        own.map_or_else(Floor::default, |own| own.2.clone())
    }

    /// Which sites started on bare ground in Build, in the same order as the stands.
    pub(super) fn fresh(&self, which: Which) -> Vec<Option<f64>> {
        let now = self.now.borrow();
        now.as_ref().filter(|own| own.0 == which).map_or(Vec::new(), |own| own.3.clone())
    }

    /// It is so from now on; *what* names the change. Where nothing is another one there is
    /// nothing to undo.
    fn takes(&self, which: Which, all: Vec<Stand>, what: &str) {
        self.edits(which, all, self.floor(which), what, None);
    }

    /// A complete scene from a file or chain has no history of local placements.
    fn takes_all(&self, which: Which, all: Vec<Stand>, laid: Floor, what: &str) {
        let fresh = vec![None; all.len()];
        self.records(which, all, laid, what, fresh);
    }

    /// Build adds new sites. A turn, street or paint edit leaves an existing site in place.
    fn edits(&self, which: Which, all: Vec<Stand>, laid: Floor, what: &str, builds: Option<f64>) {
        let old = self.now.borrow();
        let previous = old.as_ref().filter(|own| own.0 == which);
        let mut fresh = vec![builds.filter(|_| which == Which::Anno1800); all.len()];
        if let Some((Which::Anno1800, before, _, was)) = previous {
            // Pulling and editing coordinates preserve rows even when two huts exchange places.
            // Build can append a moved group at the end. Reserve the unchanged sites first.
            if builds.is_none()
                && before.len() <= all.len()
                && before.iter().zip(&all).all(|(a, b)| a.cfg == b.cfg)
            {
                fresh[..was.len()].copy_from_slice(was);
            } else {
                let mut used = vec![false; before.len()];
                let mut moved = Vec::new();
                for (at, stand) in all.iter().enumerate() {
                    let same = |(i, one): (usize, &Stand)| {
                        !used[i] && one.cfg == stand.cfg && one.x == stand.x && one.z == stand.z
                    };
                    if let Some(i) = before.iter().enumerate().position(same) {
                        used[i] = true;
                        fresh[at] = was[i];
                    } else {
                        moved.push(at);
                    }
                }
                for at in moved {
                    let same = |(i, one): (usize, &Stand)| !used[i] && one.cfg == all[at].cfg;
                    if let Some(i) = before.iter().enumerate().position(same) {
                        used[i] = true;
                        fresh[at] = was[i];
                    }
                }
            }
        }
        drop(old);
        self.records(which, all, laid, what, fresh);
    }

    fn records(
        &self,
        which: Which,
        all: Vec<Stand>,
        laid: Floor,
        what: &str,
        fresh: Vec<Option<f64>>,
    ) {
        let (old, lay) = (self.stands(which), self.floor(which));
        let was = self.fresh(which);
        let is_same = old == all && fresh == was;
        // A load replaces the scene's identity even when every stand and
        // street is identical. Keep the old chain in the undo snapshot.
        let replaces_chain = which == Which::Anno1800
            && what == LOADS
            && (self.chain.borrow().is_some() || self.carts.borrow().is_some());
        if is_same && lay == laid && !replaces_chain {
            // An explicit reload wins over a pending click, but adds no empty undo step.
            if what == LOADS {
                self.supersedes_clicks();
            }
            return;
        }
        let mut before = self.before.borrow_mut();
        let roads_changed = which == Which::Anno1800 && (lay.0 != laid.0 || lay.2 != laid.2);
        let (chain, carts) = (self.chain(), self.carts());
        before.push(Before { what: what.into(), scene: (which, old, lay, was), chain, carts });
        let extra = before.len().saturating_sub(STEPS);
        before.drain(..extra);
        self.replace((!all.is_empty()).then_some((which, all, laid, fresh)));
        if !is_same || roads_changed || replaces_chain {
            self.ends_chain();
        } else if which == Which::Anno1800
            && let Some(chain) = self.chain.borrow_mut().as_mut()
        {
            // The user edited trees. Never replace that floor
            // with a fresh automatic layout on a ground toggle.
            chain.shore = false;
        }
    }

    /// The change that would be undone in that game.
    fn last(&self, which: Which) -> Option<String> {
        let before = self.before.borrow();
        before.last().filter(|own| own.scene.0 == which).map(|own| own.what.clone())
    }

    /// What its .ifo says, read once.
    pub(super) fn markers(&self, shelf: &Shelf, cfg: &str) -> Rc<Markers> {
        let key = (short(shelf.which()), cfg.to_owned());
        let mut read = self.read.borrow_mut();
        read.entry(key).or_insert_with(|| Rc::new(Markers::read(cfg, &shelf.game))).clone()
    }

    /// The extent of *head* and of its modules among *all*. A piece of a drawn field has no ground, and
    /// is not as wide as a building without one.
    fn whole(&self, shelf: &Shelf, all: &[Stand], head: &Stand) -> Extent {
        let its = all.iter().filter(|own| own.farm == head.farm && head.farm > 0).skip(1);
        let one = |own: &Stand| scene::extent(&self.markers(shelf, &own.cfg), own.turn);
        let has = |own: &&Stand| !self.markers(shelf, &own.cfg).outlines.is_empty();
        let its = its.filter(has).map(|own| (own, one(own)));
        let all: Vec<_> = [(head, one(head))].into_iter().chain(its).collect();
        scene::whole(&all)
    }
}

/// The one name that an object has in a scene: Anno 117 ships most of its .cfg files twice, and
/// the Python window kept the scene with the name of the copy.
fn named(which: Which, file: &str, has: impl Fn(&str) -> bool) -> String {
    let source = file.strip_prefix("shared/").filter(|_| which == Which::Anno117);
    let source = source.map(|rest| format!("data/{rest}")).filter(|own| has(own));
    source.unwrap_or_else(|| file.to_owned())
}

pub(super) fn objects(many: usize) -> String {
    format!("{many} object{}", if many == 1 { "" } else { "s" })
}

/// Each name once, with how many there are; a click opens the first of them.
fn once(all: impl Iterator<Item = Link>) -> Vec<Link> {
    let mut found: Vec<(Link, usize)> = Vec::new();
    for own in all {
        match found.iter_mut().find(|one| one.0.name == own.name) {
            Some(one) => one.1 += 1,
            None => found.push((own, 1)),
        }
    }
    let told = |(own, many): (Link, usize)| match many {
        1 => own,
        _ => Link { name: format!("{} × {many}", own.name), ..own },
    };
    found.into_iter().map(told).collect()
}

/// What the panel Info says of a scene: its objects, each a click away.
pub(super) fn about(shelf: &Shelf, stands: &[Stand], chain: Option<&Chain>) -> Facts {
    let one = |own: &Stand| Link { name: leads::of(shelf, &own.cfg).name, cfg: own.cfg.clone() };
    let mut lines = vec![facts::Line { label: "Holds", text: objects(stands.len()), copies: None }];
    if let Some(text) = chain.and_then(|c| c.storage.clone()) {
        lines.push(facts::Line { label: "Warehouses", text, copies: None });
    }
    let lacks = chain.into_iter().flat_map(|own| &own.lacks);
    lines.extend(lacks.map(|own| facts::Line {
        label: "Not shown",
        text: own.clone(),
        copies: None,
    }));
    let guess = chain.and_then(|own| own.guess.clone());
    lines.extend(guess.map(|text| facts::Line { label: "Kind guessed", text, copies: None }));
    Facts {
        name: chain.map_or(KIND, |own| &own.name).into(),
        lines,
        links: vec![("Objects", once(stands.iter().map(one)))],
        ..Facts::default()
    }
}

/// Automatic roads join implicitly. A saved explicit edge set or other
/// tiles need new routes. Legacy files reconstruct streets from the chain.
fn matches_streets(which: Which, saved: &Laid, explicit: bool, generated: &Laid) -> bool {
    which != Which::Anno1800 || (!explicit && (saved.is_empty() || saved == generated))
}

impl State {
    pub(super) fn stands(&self) -> Vec<Stand> {
        self.which.get().map_or(Vec::new(), |which| self.scenes.stands(which))
    }

    pub(super) fn laid(&self) -> Laid {
        self.floor().0
    }

    pub(super) fn floor(&self) -> Floor {
        self.which.get().map_or_else(Floor::default, |which| self.scenes.floor(which))
    }

    pub(super) fn is_scene(&self) -> bool {
        self.object.borrow().as_ref().is_some_and(|own| own.file == SCENE)
    }

    /// The renderer publishes this clock after pause, speed changes and seeking.
    fn scene_time(&self) -> f64 {
        if self.is_scene() { crate::clock::shown() } else { 0.0 }
    }

    /// What Ctrl+Z would undo; None: nothing.
    pub(super) fn undoes(&self) -> Option<String> {
        self.scenes.last(self.which.get()?)
    }

    /// The menu "Scene", for the list.
    pub(super) fn scene_lines(&self) -> Vec<Line> {
        let line = |text: &str, key, own| Line::new(text, key, Does::Scene(own));
        let many = self.stands().len();
        let mut lines = Vec::new();
        if many > 0 {
            lines.push(line("Show scene", "", Act::Show));
            lines.push(line("Arrange scene…", "", Act::Arrange));
            lines.push(line("Save scene…", "", Act::Save));
        }
        lines.push(line("Load scene…", "", Act::Load));
        if many > 0 {
            lines.push(line("Clear scene", "", Act::Clear));
        }
        if let Some(what) = self.undoes() {
            lines.push(Line::Rule);
            lines.push(line(&format!("Undo: {what}"), "Ctrl+Z", Act::Undo));
        }
        lines.push(Line::Rule);
        let does = Does::Building(super::building::Act::Shown);
        lines.push(Line::switch(super::building::NAME, "", self.building.is_on(), does));
        if self.building.is_on() && many > 0 {
            let does = Does::Building(super::building::Act::Plants);
            lines.push(Line::new("Plant trees", "", does));
        }
        let title = if many > 0 { format!("{KIND} ({many})") } else { KIND.into() };
        let own = self.object.borrow().as_ref().is_some_and(|own| own.file.ends_with(".cfg"));
        let adds = (own && !self.is_scene()).then(|| line("Add to scene", "", Act::Add));
        adds.into_iter().chain([Line::Inside(title, lines)]).collect()
    }

    pub(super) fn does_scene(&self, act: Act) {
        let shown = self.object.borrow().as_ref().map(|own| own.file.clone());
        match act {
            Act::Compare => self.compares(shown),
            Act::Add => shown.into_iter().for_each(|own| self.joins(&own, None)),
            Act::Join => self.compares(None),
            Act::Arrange => self.arranges(),
            Act::Show => self.shows_scene(false),
            Act::Save => self.saves_scene(),
            Act::Load => self.loads_scene(),
            Act::Clear => {
                if let Some(which) = self.which.get() {
                    self.ends_building();
                    self.scenes.takes(which, Vec::new(), "Clear scene");
                    self.arranges_anew();
                    self.say("Scene cleared · Ctrl+Z brings it back".into());
                }
            }
            Act::Undo => self.undoes_scene(),
        }
    }

    /// What each of these heads stands on, as it is turned, with its modules.
    pub(super) fn extents(&self, all: &[Stand]) -> Vec<Extent> {
        let Some(shelf) = self.shelf() else { return Vec::new() };
        let all = scene::with_farms(all, &self.stands());
        let heads = scene::heads(&all);
        heads.iter().map(|own| self.scenes.whole(&shelf, &all, own)).collect()
    }

    /// These are the scene from now on: the panel changed it.
    pub(super) fn sets_scene(&self, all: Vec<Stand>) {
        let Some(which) = self.which.get() else { return };
        let is_less = all.len() < self.stands().len();
        let is_empty = all.is_empty();
        let what = if is_less { "Remove from scene" } else { "Arrange scene" };
        self.scenes.takes(which, all, what);
        if is_empty {
            self.say("Scene cleared · Ctrl+Z brings it back".into());
        } else {
            self.shows_scene(false);
        }
    }

    pub(super) fn records_build(&self, all: Vec<Stand>, laid: Floor, what: &str) {
        let Some(which) = self.which.get() else { return };
        let now = self.scene_time();
        self.scenes.edits(which, all, laid, what, Some(now));
    }

    /// The same for what is built on it; *what* names the step to undo.
    pub(super) fn changes_scene(&self, all: Vec<Stand>, laid: Floor, what: &str) {
        if self.which.get().is_none() {
            return;
        }
        let is_same = self.stands() == all && self.floor() == laid;
        self.records_build(all, laid, what);
        if is_same {
            return self.lay_out(); // nothing of the picture is another one
        }
        self.shows_scene(false);
    }

    /// The user pulled that object so far in the picture. A farm goes as one.
    pub(super) fn pulls(&self, stand: usize, way: [f64; 2]) {
        let (Some(which), all) = (self.which.get(), self.stands()) else { return };
        let Some(own) = all.get(stand) else { return };
        let mut heads = scene::heads(&all);
        let is_it = |one: &Stand| if own.farm > 0 { one.farm == own.farm } else { one == own };
        let Some(at) = heads.iter().position(is_it) else { return };
        if let Some(one) = self.on_tiles(&heads, &[heads[at].pulled(way)]).pop() {
            heads[at] = one;
        }
        self.scenes.takes(which, scene::with_farms(&heads, &all), "Move");
        self.shows_scene(false);
    }

    /// Put an object at the right of the others, and before it *beside*, unless that is there.
    fn joins(&self, file: &str, beside: Option<&str>) {
        let Some(shelf) = self.shelf() else { return };
        let mut all = self.stands();
        let own_name = |own: &str| named(shelf.which(), own, |name| shelf.game.has(name));
        let (file, beside) = (own_name(file), beside.map(own_name));
        let first = beside.filter(|own| all.iter().all(|one| one.cfg != *own));
        // What is on show comes with the modules that one sees there.
        let shown = self.object.borrow().as_ref().map(|own| own_name(&own.file));
        let with = super::farms::With::of(&self.now.get().wishes);
        for file in first.iter().chain([&file]) {
            let farm =
                (shown.as_ref() == Some(file)).then(|| super::farms::stands(&shelf, file, with));
            let alone = || vec![Stand { cfg: file.clone(), ..Stand::default() }];
            let mut its = farm.flatten().unwrap_or_else(alone);
            its.iter_mut().for_each(|own| own.farm = 1);
            let wide = self.scenes.whole(&shelf, &its, &its[0]);
            let there = scene::heads(&all);
            let whole = |own: &Stand| self.scenes.whole(&shelf, &all, own);
            let there: Vec<Extent> = there.iter().map(whole).collect();
            all = scene::joined(&all, &there, &its, wide);
        }
        self.scenes.takes(shelf.which(), all, "Add to scene");
        self.shows_scene(true);
    }

    /// The box of Ctrl+K with objects only; the one that is taken stands beside the one on show.
    fn compares(&self, shown: Option<String>) {
        let Some(shelf) = self.shelf() else { return };
        let beside = shown.filter(|own| own != SCENE && own.ends_with(".cfg"));
        let is_object =
            |own: &Entry| matches!(&own.runs, Runs::Opens(own) if own.ends_with(".cfg"));
        let mut all = leads::named(&shelf);
        all.retain(is_object);
        let marked = self.starred().into_iter().map(|own| (own, "Favorite"));
        let marked = marked.chain(self.recent().into_iter().map(|own| (own, "Recent")));
        let first: Vec<Entry> = marked
            .map(|((file, name), place)| {
                let icon = leads::of(&shelf, &file).icon;
                Entry { name, place: place.into(), key: "", runs: Runs::Opens(file), icon }
            })
            .filter(is_object)
            .collect();
        let icon = |icon: &str| self.icons.give(&shelf, icon, find::ICON);
        let look = (self.theme(), &self.own_letters());
        let does =
            if beside.is_some() { "shows it beside this one" } else { "adds it to the scene" };
        let foot = format!("Search assets · ↑ ↓ select · Enter {does} · Esc closes");
        let taken = find::ask(self.window.get(), (&all, &first), look, &icon, &foot);
        if let Some(Runs::Opens(file)) = taken {
            self.joins(&file, beside.as_deref());
        }
    }

    /// Show all of them together. *is_wider*: something came to it.
    pub(super) fn shows_scene(&self, is_wider: bool) {
        self.asks_no_more();
        let (Some(shelf), stands) = (self.shelf(), self.stands()) else { return };
        if stands.is_empty() {
            return self.say(EMPTY.into());
        }
        self.arranges_anew();
        self.ends_area(SCENE);
        let is_shown =
            self.object.borrow().as_ref().is_some_and(|own| own.is_shown) && self.is_scene();
        let is_same = is_shown;
        self.has_text.set(None);
        self.has_images.set(false);
        self.has_thumbs.set(false);
        let name = self.scenes.chain.borrow().as_ref().map_or(KIND.into(), |own| own.name.clone());
        self.say(format!("Opening {name}: {}…", objects(stands.len())));
        let lead = Lead { name, files: vec![SCENE.into()], ..Lead::default() };
        let (which, file, why) = (shelf.which(), SCENE.to_owned(), String::new());
        self.object.replace(Some(Object { which, lead, file: file.clone(), is_shown, why }));
        self.plays.borrow_mut().rails = None;
        self.lay_out();
        journal::begins(&file);
        let picks = is_same.then(|| self.plays.borrow().picks);
        if !is_same {
            self.plays.take(); // those of the one before
        }
        // The thread that reads them is there as long as this window.
        let _ = self.wants.send(Wanted {
            shelf,
            file,
            picks,
            before: None,
            starts: None,
            stands,
            floor: self.floor(),
            fresh: self.scenes.fresh(which),
            carts: self.scenes.carts(),
            is_wider,
            with: self.scenes.with(super::farms::With::of(&self.now.get().wishes)),
        });
    }

    /// What was asked for before may not take the place of what is opened now. The number of the next
    /// question.
    pub(super) fn asks_no_more(&self) -> u32 {
        self.scenes.next_question()
    }

    /// The whole chain *guid* becomes the scene, with as many of each building as it needs.
    pub(super) fn asks_for_chain(&self, guid: i64) {
        let Some(shelf) = self.shelf() else { return };
        let all = self.chains.borrow();
        let known = all.iter().find(|own| own.0 == shelf.which()).and_then(|own| own.1.as_ref());
        let Some(Ok(chains)) = known else { return };
        self.lays_chain(shelf, Some(chains.clone()), (guid, self.added.get()), None);
    }

    /// Only an untouched automatic chain can change layout with its ground.
    pub(super) fn refreshes_shore(&self) -> bool {
        let Some(shelf) = self.shelf() else { return false };
        let showing_scene = !self.building.is_on()
            && self
                .object
                .borrow()
                .as_ref()
                .is_some_and(|o| o.which == shelf.which() && o.file == SCENE);
        let chain = self.scenes.shore_request(
            self.scenes.waits.borrow().as_ref(),
            shelf.which(),
            &shelf,
            super::HAS_LAND.load(std::sync::atomic::Ordering::Relaxed),
            showing_scene,
        );
        let Some(chain) = chain else { return false };
        let chains = self
            .chains
            .borrow()
            .iter()
            .find(|own| own.0 == shelf.which())
            .and_then(|own| own.1.as_ref()?.as_ref().ok())
            .cloned();
        self.lays_chain(shelf, chains, chain, None);
        true
    }

    /// *chains*: None, they are still to be read. *loaded*: where a file has it.
    fn lays_chain(
        &self,
        shelf: Arc<Shelf>,
        chains: Option<Arc<Chains>>,
        chain: (i64, Added),
        loaded: Option<(Vec<Stand>, Floor)>,
    ) {
        self.say("Preparing production chain layout…".into());
        let (number, reporter) = (self.asks_no_more(), self.reporter.clone());
        let saved = loaded.as_ref().map(|(stands, _)| stands.clone());
        let land = super::HAS_LAND.load(std::sync::atomic::Ordering::Relaxed);
        self.scenes.waits.replace(Some(Waits {
            number,
            shelf: Arc::downgrade(&shelf),
            revision: self.scenes.revision(),
            land,
            chain,
            loaded,
        }));
        std::thread::spawn(move || {
            match chains.map_or_else(|| Chains::read(&shelf.game).map(Arc::new), Ok) {
                Ok(chains) => {
                    super::chain::stands((shelf, chains), chain, saved, number, land, reporter)
                }
                Err(why) => {
                    reporter.tell(News::ChainStands((number, shelf, String::new(), Err(why))));
                }
            }
        });
    }

    /// The scene of a file, which says that it is a chain. The carts are in no file: the chain is
    /// laid anew, and they come when it stands as in the file.
    fn hears_loaded_chain(
        &self,
        shelf: &Shelf,
        (chain, (all, (streets, trees, joins))): ((i64, Added), (Vec<Stand>, Floor)),
        (name, read): (String, Result<(Whole, Laid), String>),
    ) {
        let read = read.and_then(|own| {
            if !matches_streets(shelf.which(), &streets, joins.is_some(), &own.1) {
                return Err("Saved streets differ from the generated chain. Cart routes and \
                    warehouse reach cannot be verified."
                    .into());
            }
            let is_same = scene::is_same(&own.0.stands, &all);
            is_same.then_some(own).ok_or_else(|| {
                "This version of the game or of the program lays the chain otherwise.".into()
            })
        });
        // A file of before the streets were kept has none: then the chain has its own.
        let legacy = streets.is_empty();
        let its = read.as_ref().ok().filter(|_| legacy);
        let streets = its.map_or(streets, |own| own.1.clone());
        self.scenes.takes_all(shelf.which(), all, (streets, trees, joins), LOADS);
        match read {
            Ok((own, _)) => {
                let area = crate::areas::chain_area(shelf, &own.stands);
                let its = Chain { asked: Some(chain), area, ..Chain::of(name, &own.said) };
                self.scenes.loaded_chain(its, own, shelf.which() == Which::Anno1800 && legacy);
            }
            Err(why) => {
                journal::tells(&format!("NOT DRAWN: the carts of the chain: {why}"));
                self.tells("The chain is shown without its carts", &why);
            }
        }
        self.rounds.set(false);
        self.shows_scene(true);
    }

    pub(super) fn hears_chain(&self, own: super::chain::Stands) {
        let (number, shelf, name, read) = own;
        if number != self.scenes.asked.get() || self.which.get() != Some(shelf.which()) {
            return; // something else was opened meanwhile
        }
        let asked = self.scenes.waits.take().filter(|own| own.number == number);
        if let Some(wait) = asked.as_ref().filter(|_| shelf.which() == Which::Anno1800) {
            let Some(current) = self.shelf() else { return };
            let land = super::HAS_LAND.load(std::sync::atomic::Ordering::Relaxed);
            if !Arc::ptr_eq(&current, &shelf) || !wait.accepts(number, &current, &self.scenes, land)
            {
                return;
            }
        }
        let chain = asked.as_ref().map(|own| own.chain);
        if let Some((chain, all)) = asked.and_then(|own| Some((own.chain, own.loaded?))) {
            return self.hears_loaded_chain(&shelf, (chain, all), (name, read));
        }
        let (Whole { stands, goes, tour, said }, streets) = match read {
            Ok(own) => own,
            Err(why) if name.ends_with(BESIDE) => {
                return self.say(format!("Its neighbors cannot be shown: {why}"));
            }
            Err(why) => return self.say(format!("The chain cannot be shown: {why}")),
        };
        let is_chain = !name.ends_with(BESIDE);
        let area = is_chain.then(|| crate::areas::chain_area(&shelf, &stands)).flatten();
        self.rounds.set(!is_chain);
        let what = if is_chain { format!("Show the chain {name}") } else { name.clone() };
        self.scenes.takes_all(shelf.which(), stands, (streets, Planted::new(), None), &what);
        let its = Chain { asked: chain, area, ..Chain::of(name, &said) };
        self.scenes.chain.replace(Some(its));
        self.scenes.carts.replace(Some(Arc::new(Carts { automatic: is_chain, goes, tour })));
        self.shows_scene(true);
    }

    /// The scene as it was before its last change.
    fn undoes_scene(&self) {
        let own = self.undoes().and_then(|_| self.scenes.before.borrow_mut().pop());
        let Some(Before { what, scene: (which, all, laid, fresh), chain, carts }) = own else {
            return;
        };
        let is_empty = all.is_empty();
        let is_same = !is_empty && self.stands() == all;
        if is_empty {
            self.ends_building();
        }
        self.scenes.replace((!is_empty).then_some((which, all, laid, fresh)));
        // A street-only edit can end an automatic chain too.
        self.scenes.chain.replace(chain);
        self.scenes.carts.replace(carts);
        if is_same {
            if self.building.is_on() {
                self.asks_ground();
            }
            self.shows_scene(false);
            return self.say(format!("Undone: {what}"));
        }
        if !is_empty {
            self.shows_scene(false);
        } else {
            self.arranges_anew();
        }
        if is_empty && self.is_scene() {
            self.object.take();
            self.plays.take();
            self.lay_out();
        }
        self.say(format!("Undone: {what}"));
    }

    fn saves_scene(&self) {
        let (Some(which), stands) = (self.which.get(), self.stands()) else { return };
        if stands.is_empty() {
            return;
        }
        let window = self.window.get();
        let to = super::extract::usual_folder(which).join(format!("scene{SUFFIX}"));
        let Some(to) = dialog::save(window, "Save scene", &to, KIND, &SUFFIX[1..]) else { return };
        if self.shelves_hold(&to) {
            return self.say("Choose a destination outside the game folder.".into());
        }
        let chain = self.scenes.chain().and_then(|own| own.asked);
        let game = short(which).into();
        let (streets, trees, joins) = self.floor();
        let now = self.scene_time();
        let ages = self
            .scenes
            .fresh(which)
            .into_iter()
            .enumerate()
            .filter_map(|(at, start)| Some((at, (now - start?).max(0.0))))
            .collect();
        let own = Kept { game, stands, ages, chain, streets, trees, joins };
        match std::fs::write(&to, own.text()) {
            Ok(()) => self.saved("Scene saved", &to),
            Err(why) => self.tells("The scene was not saved", &format!("{}: {why}", to.display())),
        }
    }

    fn loads_scene(&self) {
        let Some(shelf) = self.shelf() else { return };
        let which = shelf.which();
        let from = super::extract::usual_folder(which);
        let window = self.window.get();
        let Some(file) = dialog::open(window, "Load scene", &from, KIND, &SUFFIX[1..]) else {
            return;
        };
        let read = std::fs::read_to_string(&file);
        let read = read.map_err(|own| format!("{}: {own}", file.display()));
        let Kept { game, stands: mut all, ages, chain, streets, trees, joins } =
            match read.and_then(|own| Kept::read(&own)) {
                Ok(own) => own,
                Err(why) => return self.tells("The scene was not opened", &why),
            };
        if !game.is_empty() && game != short(which) {
            let title = format!("This scene is for Anno {game}");
            let what = "Choose that game at the top right, then load the scene again.";
            return self.tells(&title, what);
        }
        let mut missing: Vec<String> = Vec::new();
        let mut fresh = Vec::new();
        let now = self.scene_time();
        all.retain(|own| {
            let has = shelf.game.has(&own.cfg);
            if !has {
                missing.push(leads::of(&shelf, &own.cfg).name);
            } else {
                let age = ages.get(&(missing.len() + fresh.len()));
                fresh.push(age.filter(|_| which == Which::Anno1800).map(|age| now - age));
            }
            has
        });
        if !missing.is_empty() {
            let more = missing.len().saturating_sub(NAMED);
            missing.truncate(NAMED);
            if more > 0 {
                missing.push(format!("and {more} more"));
            }
            let what = "They are not in this game and were left out:\n";
            self.tells("Some objects are missing", &format!("{what}{}", missing.join("\n")));
        }
        if all.is_empty() {
            return self.say(format!("The scene has no object of {}", is(which)));
        }
        for own in &mut all {
            own.cfg = named(which, &own.cfg, |name| shelf.game.has(name));
        }
        let Some(chain) = chain else {
            self.scenes.records(which, all, (streets, trees, joins), LOADS, fresh);
            return self.shows_scene(true);
        };
        let chains = {
            let known = self.chains.borrow();
            let own = known.iter().find(|own| own.0 == which).and_then(|own| own.1.as_ref());
            own.and_then(|own| own.as_ref().ok()).cloned()
        };
        self.lays_chain(shelf, chains, chain, Some((all, (streets, trees, joins))));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pending(shelf: &Arc<()>, land: bool) -> Waits<()> {
        Waits {
            number: 1,
            shelf: Arc::downgrade(shelf),
            land,
            revision: 0,
            chain: (500506, Added { module: true, power: true, fertilizer: false }),
            loaded: None,
        }
    }

    #[test]
    fn a_ground_switch_renews_the_pending_chain_in_either_reply_order() {
        let game = Which::Anno1800;
        let shelf = Arc::new(());
        for land in [false, true] {
            for order in [[1, 2], [2, 1]] {
                let scenes = Scenes::default();
                let old = pending(&shelf, !land);
                scenes.asked.set(old.number);
                let renew = || scenes.shore_request(Some(&old), game, &shelf, land, true);
                // No scene yet, then a different chain on screen.
                assert_eq!(
                    scenes.shore_request(Some(&old), game, &shelf, land, false),
                    Some(old.chain)
                );
                let first = (500017, Added::default());
                let mut chain = Chain::of("A".into(), &[crate::chain_scene::NEEDS_SHORE.into()]);
                chain.asked = Some(first);
                scenes.chain.replace(Some(chain));
                let carts = Carts { automatic: true, goes: Vec::new(), tour: None };
                scenes.carts.replace(Some(Arc::new(carts)));
                assert_eq!(renew(), Some(old.chain));
                assert!(!old.accepts(1, &shelf, &scenes, land));
                let new = Waits { number: 2, chain: renew().unwrap(), land, ..old };
                scenes.asked.set(new.number);
                let accepted: Vec<_> = order
                    .into_iter()
                    .filter(|&number| new.accepts(number, &shelf, &scenes, land))
                    .collect();
                assert_eq!(accepted, [2]);
                assert!(!new.accepts(2, &Arc::new(()), &scenes, land));
                // Once accepted, a scene is eligible even before its first frame.
                let refresh = |shown| scenes.shore_request::<()>(None, game, &shelf, land, shown);
                assert_eq!(refresh(true), Some(first));
                assert_eq!(refresh(false), None); // Build or a single object
                scenes.ends_chain();
                assert_eq!(refresh(true), None);
            }
        }
    }

    #[test]
    fn ground_does_not_replace_a_saved_chain_another_shelf_or_a_newer_edit() {
        let scenes = Scenes::default();
        let shelf = Arc::new(());
        let mut wait = pending(&shelf, true);
        scenes.asked.set(wait.number);
        let game = Which::Anno1800;
        let renew = |w: &Waits<()>, which, shelf: &Arc<()>| {
            scenes.shore_request(Some(w), which, shelf, false, true)
        };
        assert_eq!(renew(&wait, Which::Anno117, &shelf), None);
        assert_eq!(renew(&wait, game, &Arc::new(())), None);
        wait.loaded = Some((vec![Stand::default()], Floor::default()));
        assert_eq!(renew(&wait, game, &shelf), None);
        assert!(wait.accepts(1, &shelf, &scenes, false));
        wait.loaded = None;
        scenes.takes(game, vec![Stand::default()], "Move");
        assert_eq!(renew(&wait, game, &shelf), None);
        assert!(!wait.accepts(1, &shelf, &scenes, true));
    }

    #[test]
    fn a_switch_back_to_the_cached_shelf_cannot_revive_a_previous_request() {
        let shelf = Arc::new(());
        for loaded in [false, true] {
            let scenes = Scenes::default();
            let mut wait = pending(&shelf, true);
            wait.loaded = loaded.then(|| (vec![Stand::default()], Floor::default()));
            wait.number = scenes.next_question();
            assert!(wait.accepts(wait.number, &shelf, &scenes, true));
            scenes.next_question(); // 1800 to 117
            scenes.next_question(); // back to 1800
            assert!(!wait.accepts(wait.number, &shelf, &scenes, true));
            assert_eq!(
                scenes.shore_request(Some(&wait), Which::Anno1800, &shelf, false, false),
                None
            );
        }
    }

    #[test]
    fn a_saved_layout_ignores_ground_but_not_a_reloaded_shelf_or_undo_to_empty() {
        let scenes = Scenes::default();
        let shelf = Arc::new(());
        let mut wait = pending(&shelf, true);
        scenes.takes(Which::Anno1800, vec![Stand::default()], "Build");
        wait.loaded = Some((vec![Stand::default()], Floor::default()));
        wait.number = scenes.next_question();
        wait.revision = scenes.revision();
        assert!(wait.accepts(wait.number, &shelf, &scenes, false));
        assert!(!wait.accepts(wait.number, &Arc::new(()), &scenes, true));
        scenes.replace(None);
        assert!(!wait.accepts(wait.number, &shelf, &scenes, true));
    }

    #[test]
    fn a_chain_can_show_its_woods_without_changing_the_field_view() {
        use super::super::farms::With;
        let scenes = Scenes::default();
        for current in [With::Nothing, With::Modules, With::Laid, With::Area] {
            assert_eq!(scenes.with(current), current);
            let mut chain = Chain::of("chain".into(), &[]);
            chain.area = Some(true);
            scenes.chain.replace(Some(chain));
            assert_eq!(scenes.with(current), With::Area);
            scenes.sets_area(false);
            assert_eq!(scenes.with(current), With::Nothing);
            scenes.sets_area(true);
            assert_eq!(scenes.with(current), With::Area);
            scenes.ends_chain();
            assert_eq!(scenes.with(current), current);
        }
    }

    #[test]
    fn only_an_explicit_reload_retires_clicks_on_an_unchanged_scene() {
        for game in [Which::Anno1800, Which::Anno117] {
            let scenes = Scenes::default();
            let stands = vec![Stand { cfg: "house.cfg".into(), ..Stand::default() }];
            let floor = (Laid::from([([2, 2], 7)]), Planted::new(), None);
            scenes.takes_all(game, stands.clone(), floor.clone(), LOADS);
            let current = scenes.revision();
            scenes.edits(game, stands.clone(), floor.clone(), "Build", Some(1.));
            assert_eq!(scenes.revision(), current);
            scenes.takes_all(game, stands.clone(), floor.clone(), LOADS);
            assert_ne!(scenes.revision(), current);
            assert_eq!(scenes.before.borrow().len(), 1);
            assert_eq!(scenes.stands(game), stands);
            assert_eq!(scenes.floor(game), floor);
        }
    }

    #[test]
    fn load_and_undo_retire_the_old_build_ground_even_if_the_stands_return() {
        for game in [Which::Anno1800, Which::Anno117] {
            let scenes = Scenes::default();
            let placed = Stand { cfg: "house.cfg".into(), ..Stand::default() };
            let floor = (Laid::from([([2, 2], 7)]), Planted::new(), None);
            scenes.edits(game, vec![placed.clone()], floor.clone(), "Build", Some(1.));
            let built = scenes.revision();
            let loaded = Stand { cfg: "market.cfg".into(), ..Stand::default() };
            scenes.takes_all(game, vec![loaded.clone()], Floor::default(), LOADS);
            assert_eq!(scenes.stands(game), [loaded]);
            let after = scenes.revision();
            assert_ne!(built, after);
            let before = scenes.before.borrow_mut().pop().unwrap();
            scenes.replace(Some(before.scene));
            assert_ne!(scenes.revision(), built);
            assert_ne!(scenes.revision(), after);
            assert_eq!(scenes.stands(game), [placed]);
            assert_eq!(scenes.floor(game), floor);
        }
    }

    #[test]
    fn what_changes_nothing_is_no_step_to_undo() {
        let (own, game) = (Scenes::default(), Which::Anno117);
        let all = vec![Stand { cfg: "data/a.cfg".into(), ..Stand::default() }];
        own.takes(game, all.clone(), "Add to scene");
        own.takes(game, all, "Move");
        assert_eq!(own.last(game).as_deref(), Some("Add to scene"));
        assert_eq!(own.before.borrow().len(), 1);
        assert_eq!(own.last(Which::Anno1800), None);
        // A street between them is one, and goes with the scene.
        let floor = (Laid::from([([2, 2], 7)]), Planted::from([([6, 2], 8)]), None);
        let stands = own.stands(game);
        own.takes_all(game, stands.clone(), floor.clone(), "Build");
        assert_eq!((own.before.borrow().len(), own.floor(game)), (2, floor.clone()));
        own.takes(game, [stands.clone(), stands].concat(), "Add to scene");
        assert_eq!((own.floor(game), own.floor(Which::Anno1800)), (floor, Floor::default()));
    }

    #[test]
    fn pulling_turning_and_copying_a_new_hut_preserve_the_others() {
        let game = Which::Anno1800;
        let scenes = Scenes::default();
        let hut = |x| Stand { cfg: "hut.cfg".into(), x, ..Stand::default() };
        scenes.takes_all(game, vec![hut(0.), hut(40.)], Floor::default(), LOADS);
        scenes.edits(game, vec![hut(0.), hut(20.), hut(40.)], Floor::default(), "Build", Some(51.));
        scenes.takes(game, vec![hut(0.), hut(10.), hut(40.)], "Move");
        assert_eq!(scenes.fresh(game), [None, Some(51.), None]);
        scenes.takes(game, vec![hut(-10.), hut(10.), hut(40.)], "Move");
        assert_eq!(scenes.fresh(game), [None, Some(51.), None]);
        let mut all = scenes.stands(game);
        all[1].turn = 90.;
        all.push(hut(60.));
        scenes.edits(game, all, Floor::default(), "Copy", Some(72.));
        assert_eq!(scenes.fresh(game), [None, Some(51.), None, Some(72.)]);
        let before = scenes.before.borrow_mut().pop().unwrap();
        scenes.now.replace(Some(before.scene));
        assert_eq!(scenes.fresh(game), [None, Some(51.), None]);
        assert_eq!(scenes.stands(game), [hut(-10.), hut(10.), hut(40.)]);
    }

    #[test]
    fn build_keeps_new_sites_separate_from_loaded_woods() {
        for game in [Which::Anno1800, Which::Anno117] {
            let scenes = Scenes::default();
            let old = Stand { cfg: "hut.cfg".into(), ..Stand::default() };
            let new = Stand { x: 10.0, ..old.clone() };
            let first = (game == Which::Anno1800).then_some(51.);
            let floor = Floor::default();
            scenes.takes_all(game, vec![old.clone()], floor.clone(), LOADS);
            scenes.edits(game, vec![old.clone(), new.clone()], floor.clone(), "Build", Some(51.));
            assert_eq!(scenes.fresh(game), [None, first]);
            let more = vec![new, old.clone(), Stand { x: 20.0, ..old }];
            scenes.edits(game, more.clone(), floor.clone(), "Build", Some(51.));
            assert_eq!(scenes.fresh(game), [first, None, first]);
            let painted = (Laid::new(), Planted::from([([6, 2], 8)]), None);
            scenes.edits(game, more.clone(), painted, "Plant", Some(93.));
            assert_eq!(scenes.fresh(game), [first, None, first]);
            scenes.takes_all(game, more, floor, LOADS);
            assert_eq!(scenes.fresh(game), [None; 3]);
            assert_eq!(scenes.before.borrow().last().unwrap().scene.3, [first, None, first]);
        }
    }

    #[test]
    fn painting_and_building_a_road_preserve_the_other_trees_and_the_undo_step() {
        use super::super::{streets::Streets, trees::Trees};

        for game in [Which::Anno1800, Which::Anno117] {
            let scenes = Scenes::default();
            let stands = vec![Stand { cfg: "house.cfg".into(), ..Stand::default() }];
            let planted = Planted::from([([6, 2], 8), ([10, 2], 9)]);
            let before = (Laid::new(), planted.clone(), None);
            scenes.takes_all(game, stands.clone(), before.clone(), "Plant");
            let off = [0.0; 2];
            let road = Laid::from([([6, 2], 7)]);
            let streets = Streets::new(&road, off);
            let mut trees = Trees::new(&scenes.floor(game).1, off);
            trees.leaves(&streets.there().collect());
            scenes.takes_all(game, stands, (streets.laid(off), trees.planted(off), None), "Street");
            assert_eq!(scenes.floor(game), (road, Planted::from([([10, 2], 9)]), None));
            assert_eq!(scenes.before.borrow().last().unwrap().scene.2, before);
        }
    }

    #[test]
    fn a_loaded_scene_can_replace_the_same_automatic_layout() {
        let scenes = Scenes::default();
        let game = Which::Anno1800;
        let stands = vec![Stand::default()];
        let mut floor = (Laid::from([([2, 2], 7)]), Planted::new(), None);
        let said = [crate::chain_scene::NEEDS_SHORE.into(), "Warehouse access: 1/1".into()];
        scenes.takes_all(game, stands.clone(), floor.clone(), "Chain");
        for trees in [false, true] {
            scenes.chain.replace(Some(Chain::of("Automatic".into(), &said)));
            scenes.carts.replace(Some(Arc::new(Carts {
                automatic: true,
                goes: Vec::new(),
                tour: None,
            })));
            if trees {
                floor.1.insert([6, 6], 9);
            }
            let before = scenes.before.borrow().len();
            // Manual and failed loads install no new chain.
            scenes.takes_all(game, stands.clone(), floor.clone(), LOADS);
            assert!(scenes.chain().is_none() && scenes.carts().is_none());
            assert_eq!(scenes.floor(game), floor);
            assert_eq!(scenes.before.borrow().len(), before + 1);
            let undo = scenes.before.borrow();
            assert!(undo[before].chain.as_ref().unwrap().shore);
            assert!(undo[before].carts.as_ref().unwrap().automatic);
        }
        // A successful replacement carries only the loaded chain's data.
        let own = Whole { stands, goes: Vec::new(), tour: None, said: Vec::new() };
        scenes.loaded_chain(Chain::of("Loaded".into(), &said), own, true);
        assert!(!scenes.carts().unwrap().automatic);
        assert!(scenes.chain().unwrap().storage.unwrap().contains("Reach unknown"));
    }

    #[test]
    fn a_saved_street_edit_must_not_reuse_automatic_warehouse_access() {
        let original = Laid::from([([2, 2], 7), ([6, 2], 7)]);
        let changed = Laid::from([([2, 2], 7)]);
        let game = Which::Anno1800;
        assert!(matches_streets(game, &original, false, &original));
        assert!(matches_streets(game, &Laid::new(), false, &original));
        assert!(!matches_streets(game, &changed, false, &original));
        assert!(!matches_streets(game, &original, true, &original));
        assert!(!matches_streets(game, &Laid::new(), true, &original));
        assert!(matches_streets(Which::Anno117, &changed, true, &original));

        let scenes = Scenes::default();
        let stands = vec![Stand::default()];
        scenes.takes_all(game, stands.clone(), (original, Planted::new(), None), "Chain");
        let said = [crate::chain_scene::NEEDS_SHORE.into(), "Warehouse access: 1/1".into()];
        scenes.chain.replace(Some(Chain::of("Chain".into(), &said)));
        scenes.takes_all(game, stands, (changed.clone(), Planted::new(), None), "Road");
        assert!(scenes.chain().is_none());
        assert_eq!(scenes.floor(game).0, changed);
        let old = scenes.before.borrow().last().unwrap().chain.clone().unwrap();
        assert!(old.shore);
        assert_eq!(old.storage.as_deref(), Some("1/1"));
    }

    #[test]
    fn a_chain_has_its_name_until_the_scene_is_changed() {
        let said = ["the chain Wool: 9 objects", "NOT DRAWN: Barn: no file", "2 x Sheep Farm"];
        let said = [&said[..], &["  Sheep Farm: NOT DRAWN: Pasture", "NOT DRAWN: Barn: no file"]];
        let own = Chain::of(
            "Wool".into(),
            &said.concat().iter().map(ToString::to_string).collect::<Vec<_>>(),
        );
        assert_eq!(own.lacks, ["Barn: no file", "Sheep Farm: Pasture"]);
        let (all, game) = (Scenes::default(), Which::Anno1800);
        all.chain.replace(Some(own));
        all.takes(game, vec![Stand { cfg: "data/a.cfg".into(), ..Stand::default() }], "Move");
        assert_eq!(all.chain(), None);
        // The step back knows it.
        let before = all.before.borrow();
        assert_eq!(before[0].chain.as_ref().map(|own| &own.name[..]), Some("Wool"));
    }

    #[test]
    fn what_stands_there_often_is_named_once() {
        let of = |name: &str, cfg: &str| Link { name: name.into(), cfg: cfg.into() };
        let all = [of("Farm", "a"), of("Mill", "b"), of("Farm", "c")];
        let own = once(all.into_iter());
        let own: Vec<_> = own.iter().map(|own| (own.name.as_str(), own.cfg.as_str())).collect();
        assert_eq!(own, [("Farm × 2", "a"), ("Mill", "b")]);
    }

    #[test]
    fn a_copy_has_the_name_of_its_source() {
        let has = |name: &str| name == "data/a.cfg";
        assert_eq!(named(Which::Anno117, "shared/a.cfg", has), "data/a.cfg");
        assert_eq!(named(Which::Anno117, "shared/b.cfg", has), "shared/b.cfg");
        assert_eq!(named(Which::Anno1800, "shared/a.cfg", has), "shared/a.cfg");
    }
}
