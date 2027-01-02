//! "Build on one ground": the building that is chosen in the build menu or in the list goes into
//! the hand, over the tiles of the game; the picture holds it (`town`), and what stands there is
//! the scene, so that it is saved, undone and arranged as one.
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use anno_files::field_looks::Built;
use anno_files::footprints::Rules;
use anno_files::game::Which;
use anno_files::modules;
use anno_files::placement::Placement;
use anno_files::plot::{Piece, eighths};
use anno_files::scene::{self, Stand};
use anno_files::shared_ground::Stands;
use anno_files::whole_building::Spots;
use anno_files::whole_chain::Chains;

use super::bars::Line as Row;
use super::does::Does;
use super::homes::Home;
use super::in_hand::{Plot, Plots};
use super::list::Chosen;
use super::look::{Font, Letters, Theme};
use super::part::{Kind as Shape, Part, Side};
use super::scenes::Floor;
use super::street_way::Kinds;
use super::streets::Hold;
use super::town::{Held, Order, Shown, Starts, Thing, Town};
use super::trees::{self, Woods};
use super::whole;
use super::{News, State, leads, output, piece, streets};
use crate::Told;
use crate::journal;
use crate::plays::Picks;
use crate::shelf::Shelf;
use crate::system::{KillTimer, Rect, rings};
use crate::wishes::Sees;

pub const PAUSE: usize = 94; // the timer
const PAUSE_MS: u32 = 700; // clicking on: the scene is made once for all of it

pub const NAME: &str = "Build on one ground";
const CHOOSE: &str = "Choose a building in the list: it hangs on the mouse · C copies, M moves \
                      the one under the mouse · Shift+drag chooses several · A click on a building \
                      tells about it";
const HOW: &str = "Click builds · Shift+drag builds many · Right-click removes from this scene · \
                   C copies, M moves";

const STREET: &str = "Click begins it, click again lays it, Shift+click sets a point on its way \
                      · Right-click goes back, or takes a tile away";
/// Until job 256 is built (`streets_117`): its pieces lie straight across a corner.
const NOTCHES: &str = "The bends of streets are not closed yet in Anno 117: they show notches";

const MOVES: &str = "Click puts it down there · Right-click leaves it where it was";
const GROUP: &str = "Click builds all that have room there · Right-click puts them away";

const TREES: &str = "Click plants one, Shift+drag plants a round wood · Right-click takes one away";
/// Its own tool for it plants nothing (`trees`).
const TREES_117: &str = "Trees are planted by hand here only: Anno 117 lets no player do it";

/// `TerrainType` of Anno 1800 (one name) and `TerrainType2` of Anno 117 (one or more, of which
/// 0x142a78c40 makes bits), as words: "water including coast", "coast or normal land".
fn grounds(own: &[String]) -> String {
    let own = own.iter().map(|own| whole::apart(&own.replace('_', " ")).to_lowercase());
    own.collect::<Vec<_>>().join(" or ")
}

fn how(needs: &str) -> String {
    match needs {
        "" => HOW.into(),
        own => format!("{HOW} · In the game it stands on {own}: not checked here"),
    }
}

/// What the user does with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// Begin, and end.
    Shown,
    Done,
    /// The next look, or with -1 the one before.
    Looks(i32),
    /// By steps of the game.
    Turns(i32),
    /// The one under the mouse goes into the hand: another like it, or that one.
    Copies,
    Moves,
    /// The one that is moved stays where it was.
    Drops,
    /// Trees go into the hand.
    Plants,
}

/// The rules of a game, and what was read of its buildings; read once, never on the window's
/// thread.
pub struct Book {
    rules: Rules,
    /// None: not readable, and the log says so.
    spots: Option<Spots>,
    placement: Placement,
    starts: Starts,
    pieces: Mutex<HashMap<(i64, String), Arc<Piece>>>,
    /// By the file of the building. None: it has no modules, or the log says what is not found.
    homes: Mutex<HashMap<String, Option<Arc<Home>>>>,
    /// Once a street is asked for.
    streets: OnceLock<Result<Arc<Kinds>, String>>,
    /// The same of the trees.
    trees: OnceLock<Result<Woods, String>>,
    /// What each building makes, once a card asks for it. None: not readable, and the log says so.
    chains: OnceLock<Option<Chains>>,
}

impl Book {
    fn read(shelf: &Shelf) -> Result<Self, String> {
        let fails = |why: &String| journal::tells(&format!("NOT FOUND: the spots: {why}"));
        let (rules, spots) = std::thread::scope(|all| {
            let spots = all.spawn(|| Spots::read(&shelf.game).inspect_err(fails).ok());
            (Rules::read(&shelf.game), spots.join().ok().flatten())
        });
        let (rules, placement) = (rules?, Placement::read(&shelf.game)?);
        let starts = Starts::read(&shelf.game);
        Ok(Self {
            rules,
            spots,
            placement,
            starts,
            pieces: Mutex::default(),
            homes: Mutex::default(),
            streets: OnceLock::new(),
            trees: OnceLock::new(),
            chains: OnceLock::new(),
        })
    }

    /// Where the game lets the building stand, in the words of its data. "": not said.
    fn needs(&self, guid: i64) -> String {
        if let Some(own) = self.spots.as_ref().and_then(|own| own.stands.get(&guid)) {
            return whole::spot(own);
        }
        grounds(self.rules.of(guid).map_or(&[], |own| &own.grounds))
    }

    /// Of that file, as a look of the building *guid*. None: it names no ground.
    fn piece(&self, shelf: &Shelf, guid: i64, cfg: &str) -> Option<Arc<Piece>> {
        let key = (guid, cfg.to_owned());
        let known = || self.pieces.lock().unwrap_or_else(PoisonError::into_inner);
        let own = known().get(&key).cloned();
        let own = own.unwrap_or_else(|| {
            let own = Arc::new(Piece::read(cfg, guid, &self.rules, &shelf.game));
            known().insert(key, own.clone());
            own
        });
        own.has_ground().then_some(own)
    }

    /// The buildings among *there* that have modules, each file once.
    fn homes(&self, shelf: &Shelf, there: &[Stand]) -> Result<Vec<Arc<Home>>, String> {
        let owners = shelf.modules()?;
        let files: BTreeSet<_> = there.iter().map(|own| own.cfg.as_str()).collect();
        let read = |cfg: &str| {
            let owner = owners.of(cfg)?;
            let fails = |why: &String| journal::tells(&format!("{cfg}: its modules: {why}"));
            let by = (&self.rules, &self.placement);
            Home::read(&shelf.game, owner, cfg, by).inspect_err(fails).ok().map(Arc::new)
        };
        let known = || self.homes.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(files
            .into_iter()
            .filter_map(|cfg| {
                let own = known().get(cfg).cloned();
                own.unwrap_or_else(|| {
                    let own = read(cfg);
                    known().insert(cfg.to_owned(), own.clone());
                    own
                })
            })
            .collect())
    }

    /// The building that was chosen, and those that the key for the next look goes on to. *there*:
    /// what stands on the ground.
    fn things(
        &self,
        shelf: &Shelf,
        own: &Chosen,
        there: &[Stand],
    ) -> Result<Vec<Arc<Thing>>, String> {
        let read = |guid| modules::pieces(&shelf.game, guid);
        let named = own.lead.guid.map_or(Ok(Vec::new()), read)?;
        let is_of = named.first().is_some_and(|its| its.looks.contains(&own.file));
        // As in on_ground::work, resolve the actual look. More than one asset can name
        // the same file with a different radius, and the scene stores only that file.
        let areas = if shelf.which() == Which::Anno1800 {
            let fails = |why: &&str| journal::tells(&format!("NOT FOUND: the work areas: {why}"));
            shelf.areas().inspect_err(fails).ok()
        } else {
            None
        };
        let radius = |file: &String| areas?.of(file).map(|area| area.radius);
        if !is_of {
            // A file that no building names as its look: it stands there by itself.
            let piece = self.piece(shelf, 0, &own.file);
            let piece =
                piece.ok_or("its file names no ground, as with streets; Add to scene takes it")?;
            let thing = Thing {
                guid: 0,
                work_radii: vec![radius(&own.file)],
                name: own.lead.name.clone(),
                looks: vec![Some((own.file.clone(), piece))],
                needs: String::new(),
                built: Built::default(),
                asked: None,
                homes: Vec::new(),
            };
            return Ok(vec![Arc::new(thing)]);
        }
        let mut all = Vec::new();
        let homes = self.homes(shelf, there)?;
        for (at, its) in named.into_iter().enumerate() {
            let look = |cfg: &String| {
                let piece = its.files.contains(cfg).then(|| self.piece(shelf, its.guid, cfg));
                Some((cfg.clone(), piece.flatten()?))
            };
            let looks: Vec<_> = its.looks.iter().map(look).collect();
            let may = |own: &(String, Arc<Piece>)| own.1.may_stand() != [false; 2];
            if !looks.iter().flatten().any(may) {
                if at == 0 {
                    return Err("none of its looks names a ground that it may stand on".into());
                }
                continue;
            }
            // Only one that is not the first of the list was taken for its look.
            let place = its.looks.iter().position(|look| *look == own.file);
            let asked = place.filter(|look| at == 0 && *look > 0);
            let things = shelf.catalogue.things.iter();
            let name = things.clone().find(|one| one.guids.contains(&its.guid));
            let name =
                if at == 0 { &own.lead.name } else { name.map_or(&its.name, |own| &own.name) };
            all.push(Arc::new(Thing {
                guid: its.guid,
                work_radii: its.looks.iter().map(radius).collect(),
                name: name.clone(),
                looks,
                needs: self.needs(its.guid),
                built: its.built.clone(),
                asked,
                homes: homes.iter().filter(|own| own.has(its.guid)).cloned().collect(),
            }));
        }
        Ok(all)
    }

    /// What stands there, to go into the hand as it is.
    fn stood(
        &self,
        shelf: &Shelf,
        stand: &Stand,
        there: &[Stand],
    ) -> Result<Vec<Arc<Thing>>, String> {
        let (mut lead, file) = (leads::of(shelf, &stand.cfg), stand.cfg.clone());
        if let Some(own) = self.module(shelf, stand, there)? {
            let called = shelf.catalogue.things.iter().find(|one| one.guids.contains(&own));
            lead.name = called.map_or(lead.name, |own| own.name.clone());
            lead.guid = Some(own);
        }
        let name = lead.name.clone();
        let fails = |why| format!("{name} cannot be taken up: {why}");
        let mut all = self.things(shelf, &Chosen { lead, file }, there).map_err(fails)?;
        let has_look = |own: &Arc<Thing>| own.looks.iter().flatten().any(|own| own.0 == stand.cfg);
        if !all.first().is_some_and(has_look) {
            return Err(fails("its file names no ground".into()));
        }
        // The user chose it for all that it is, not for its look.
        if let Some(own) = all.first_mut().and_then(Arc::get_mut) {
            own.asked = None;
        }
        Ok(all)
    }

    /// Which module of its building it is. An ornament can have the same file, as with the wings
    /// of the palace: that one belongs to no building.
    fn module(&self, shelf: &Shelf, stand: &Stand, there: &[Stand]) -> Result<Option<i64>, String> {
        if stand.farm == 0 {
            return Ok(None);
        }
        let its: Vec<_> = there.iter().filter(|own| own.farm == stand.farm).cloned().collect();
        let homes = self.homes(shelf, &its)?;
        Ok(homes.iter().find_map(|own| own.module(&stand.cfg)))
    }

    /// None: that is no street.
    fn street(&self, shelf: &Shelf, guid: i64, name: &str) -> Result<Option<Hold>, String> {
        let read = || Kinds::read(&shelf.game).map(Arc::new);
        let kinds = self.streets.get_or_init(read).clone()?;
        let kind = kinds.of(guid).cloned();
        Ok(kind.map(|kind| Hold { kind, kinds, name: name.into() }))
    }

    /// What *own* brings, one of *all*, with the streets *laid*.
    fn output(&self, shelf: &Shelf, all: &[Stand], laid: &Floor, own: &Stand) -> output::Output {
        let works = self.chains(shelf).and_then(|all| all.works.get(&self.built(shelf, &own.cfg)));
        self.ground(shelf, all, laid, own).with(works)
    }

    fn chains(&self, shelf: &Shelf) -> Option<&Chains> {
        let fails =
            |why: &String| journal::tells(&format!("NOT FOUND: what buildings make: {why}"));
        let read = || Chains::read(&shelf.game).inspect_err(fails).ok();
        self.chains.get_or_init(read).as_ref()
    }

    /// The asset of that file that a player builds, 0: none. A scene keeps only the file, and
    /// several can have it: the hut of the lumberjack in Anno 1800 is also one of a quest, which
    /// needs far less ground. The one that makes goods in the build menu comes first.
    fn built(&self, shelf: &Shelf, cfg: &str) -> i64 {
        let lead = leads::of(shelf, cfg).guid;
        let things = shelf.catalogue.things.iter();
        let all = things.filter(|own| own.files.iter().any(|own| own == cfg));
        let mut all = lead.into_iter().chain(all.flat_map(|own| own.guids.iter().copied()));
        let works = self.chains(shelf).map(|own| &own.works);
        let makes = |own: &i64| {
            let own = works.and_then(|all| all.get(own));
            own.is_some_and(|own| own.seconds.is_some())
        };
        all.find(makes).or(lead).unwrap_or(0)
    }

    /// The same of the free ground around it alone.
    fn ground(&self, shelf: &Shelf, all: &[Stand], laid: &Floor, own: &Stand) -> output::Output {
        let fails = |why: &&str| journal::tells(&format!("NOT FOUND: the work areas: {why}"));
        let Some(areas) = shelf.areas().inspect_err(fails).ok() else {
            return output::Output::default();
        };
        let mut known = Vec::new();
        for own in all {
            let guid = self.built(shelf, &own.cfg);
            known.extend(self.piece(shelf, guid, &own.cfg).map(|piece| (own, guid, piece)));
        }
        let there: Vec<_> = known.iter().map(|own| (own.0, Some(&*own.2))).collect();
        let off = scene::offset(&there, &self.placement);
        let stands = known.iter().map(|(own, guid, piece)| Stands {
            guid: *guid,
            cfg: &own.cfg,
            piece,
            place: own.on_map(off),
            eighths: eighths(own.turn.to_radians() as f32),
        });
        let stands: Vec<_> = stands.collect();
        let Some(at) = known.iter().position(|one| one.0 == own) else {
            return output::Output::default();
        };
        let streets: HashSet<_> =
            streets::tiles(&laid.0, off).into_keys().map(|own| own.map(i64::from)).collect();
        output::of(areas, &self.placement, &stands, &streets, at)
    }

    /// All kinds of trees of the game, and which of them the asset *guid* is, or that has that
    /// file; without both the first.
    fn trees(&self, shelf: &Shelf, asked: Option<(i64, &str)>) -> Result<(Woods, usize), String> {
        let all = self.trees.get_or_init(|| trees::read(&shelf.game)).clone()?;
        let Some((guid, file)) = asked else { return Ok((all, 0)) };
        let is_it = |own: &trees::Hold| own.guid == guid;
        let has = |own: &trees::Hold| own.looks.iter().any(|own| own == file);
        let at = all.iter().position(is_it).or_else(|| all.iter().position(has));
        let why = "the game's own tool does not plant it";
        at.map(|at| (all, at)).ok_or_else(|| why.into())
    }

    fn town(&self, shelf: &Shelf, all: Vec<Stand>, laid: &Floor) -> Town {
        let piece = |own: Stand| {
            let guid = leads::of(shelf, &own.cfg).guid.unwrap_or(0);
            let piece = self.piece(shelf, guid, &own.cfg);
            (own, piece)
        };
        let all = all.into_iter().map(piece).collect();
        Town::new(shelf.which(), (self.placement, self.starts), all, laid)
    }
}

fn no_ground(name: &str) -> String {
    format!("{name}: put a building down first, the ground is laid out by it")
}

/// What a thread read.
pub enum Read {
    /// With the file of the first look, when nothing stands there yet: it is the first then.
    Holds(Vec<Arc<Thing>>, Option<String>),
    /// Picked up from the ground, with where it stood; whether it is moved.
    Stood(Vec<Arc<Thing>>, Stand, bool),
    Ground(Box<Town>),
    /// What the building brings that was clicked.
    Output(output::Output),
    Street(Hold),
    Trees(Woods, usize),
}

pub struct Answer {
    what: usize,
    number: u32,
    shelf: Arc<Shelf>,
    read: Result<(Read, Arc<Book>), String>,
}

fn same_source<T>(source: &std::sync::Weak<T>, shelf: &Arc<T>) -> bool {
    source.ptr_eq(&Arc::downgrade(shelf))
}

pub(super) struct HandModel {
    cfg: String,
    session: Arc<()>,
    model: Result<Box<crate::model::Model>, String>,
    retire: bool,
}

/// The desk sends one job at a time. Dropping the only sender ends the reader after
/// the current job and releases its thread-local people, mounts and unit data.
fn reader(mut read: impl FnMut(String) + Send + 'static) -> Result<Sender<String>, String> {
    let (send, jobs) = channel();
    std::thread::Builder::new()
        .spawn(move || {
            for cfg in jobs {
                read(cfg);
            }
        })
        .map_err(|why| format!("Could not start the preview reader: {why}"))?;
    Ok(send)
}

/// A failed preview waits for an explicit choice, even when the mouse keeps moving.
#[derive(Default)]
struct HandReads {
    shelf: std::sync::Weak<Shelf>,
    session: Arc<()>,
    worker: Option<Sender<String>>,
    busy: Option<String>,
    next: Option<String>,
    failed: HashSet<String>,
}

impl HandReads {
    fn begin(&mut self, cfg: &str) -> Option<Arc<()>> {
        self.next = None;
        if self.failed.contains(cfg) {
            return None;
        }
        if let Some(own) = &self.busy {
            self.next = (own != cfg).then(|| cfg.to_owned());
            return None;
        }
        self.busy = Some(cfg.to_owned());
        Some(self.session.clone())
    }

    fn finish(&mut self, cfg: &str, session: &Arc<()>, failed: bool) -> bool {
        if !Arc::ptr_eq(session, &self.session) || self.busy.as_deref() != Some(cfg) {
            return false;
        }
        self.busy = None;
        if failed {
            self.failed.insert(cfg.to_owned());
            self.worker = None;
        }
        true
    }

    fn send(&mut self, cfg: &str, reporter: super::Reporter) -> Result<(), String> {
        if self.worker.is_none() {
            let shelf = self.shelf.clone();
            let session = self.session.clone();
            self.worker = Some(reader(move |cfg| {
                let Some(shelf) = shelf.upgrade() else {
                    reporter.tell(News::Hand(HandModel {
                        cfg,
                        session: session.clone(),
                        model: Err("The preview source was closed".into()),
                        retire: true,
                    }));
                    return;
                };
                let clock = std::time::Instant::now();
                // A panicking reader is retired before the next request.
                let load = || shelf.model(&cfg, Picks::default()).map(Box::new);
                let model = std::panic::catch_unwind(std::panic::AssertUnwindSafe(load))
                    .unwrap_or_else(|_| Err("The preview reader stopped unexpectedly".into()));
                if model.is_ok() {
                    journal::notes(&format!(
                        "for the mouse: {cfg} read in {} ms",
                        clock.elapsed().as_millis()
                    ));
                }
                let session = session.clone();
                let retire = model.is_ok() && crate::cast::failed_preview_read(&shelf.game);
                reporter.tell(News::Hand(HandModel { cfg, session, model, retire }));
            })?);
        }
        self.worker
            .as_ref()
            .ok_or("No preview reader")?
            .send(cfg.to_owned())
            .map_err(|_| "The preview reader has stopped".into())
    }
}

/// What the window knows of it.
#[derive(Default)]
pub struct Building {
    /// The game in which it is on.
    on: Cell<Option<Which>>,
    book: RefCell<Option<(std::sync::Weak<Shelf>, Arc<Book>)>>,
    /// Completed clicks that the desk received but has not committed to the scene yet.
    pending: Cell<bool>,
    /// The scene these clicks edit. A load or undo can replace it before the timer fires.
    revision: Cell<u64>,
    /// The numbers of the last questions, for a building and for the ground.
    asked: [Cell<u32>; 3],
    /// Read, but the picture of the scene is not there yet.
    waits: RefCell<Option<Box<Town>>>,
    is_coming: Cell<bool>,
    /// The picture has the ground.
    is_there: Cell<bool>,
    /// What was put into the hand last.
    things: RefCell<Vec<Arc<Thing>>>,
    /// The same, when that was a street.
    street: RefCell<Option<Hold>>,
    trees: RefCell<Option<(Woods, usize)>>,
    /// What stands there, as the picture has it.
    stands: RefCell<Vec<Stand>>,
    laid: RefCell<Floor>,
    held: RefCell<Option<Held>>,
    /// The building that the card tells about.
    pub(super) clicked: RefCell<Option<Stand>>,
    /// What it brings, as far as that was counted.
    output: RefCell<output::Output>,
    says: RefCell<String>,
    reads: RefCell<HandReads>,
}

impl Building {
    fn accepts(&self, which: Which, what: usize, number: u32) -> bool {
        self.on.get() == Some(which) && self.asked[what].get() == number
    }

    fn invalidate(&self) {
        self.on.set(None);
        self.pending.set(false);
        for asked in &self.asked {
            asked.set(asked.get().wrapping_add(1));
        }
    }

    fn take_clicks(&self, which: Option<Which>, revision: u64) -> bool {
        self.pending.replace(false)
            && self.is_on()
            && self.on.get() == which
            && self.revision.get() == revision
    }

    pub fn is_on(&self) -> bool {
        self.on.get().is_some()
    }

    /// Its row over the bar of the player; where that begins.
    pub fn lay(
        &self,
        parts: &mut Vec<Part>,
        (letters, theme): (&Letters, &Theme),
        (wide, bottom): (i32, i32),
    ) -> i32 {
        if !self.is_on() {
            return bottom;
        }
        let top = bottom - letters.high - 9;
        let place = Rect { left: 0, top, right: wide, bottom };
        parts.push(Part::new(place, Shape::Fill(theme.bar), "", None));
        let edge = Rect { bottom: top + 1, ..place };
        parts.push(Part::new(edge, Shape::Fill(theme.line), "", None));
        let mut line = Row { parts, letters, left: 8, right: wide - 8, top: top + 5 };
        let does = |own| Some(Does::Building(own));
        line.end(Shape::Button, "Done", does(Act::Done));
        let held = self.held.borrow();
        if held.is_none() && self.is_there.get() {
            line.end(Shape::Button, "Plant trees", does(Act::Plants));
        }
        if held.as_ref().is_some_and(|own| own.is_moved) {
            line.end(Shape::Button, "Leave it", does(Act::Drops));
        }
        if let Some(own) = held.as_ref() {
            if !own.is_moved {
                let text = if own.is_group { "Put them away" } else { "Put it away" };
                line.end(Shape::Button, text, does(Act::Drops));
            }
            if !own.is_street && !own.is_trees {
                line.end(Shape::Button, "Turn (R)", does(Act::Turns(1)));
            }
            if own.is_picked {
                let text = match own.looks {
                    1 => "Next one (V)".into(),
                    many if own.is_trees => format!("Kind {} of {many} (V)", own.look + 1),
                    many => format!("Look {} of {many} (V)", own.look + 1),
                };
                line.end(Shape::Button, &text, does(Act::Looks(1)));
            }
            let room = letters.wide(&own.name, Font::Usual) + 12;
            let name = Shape::Label(Font::Usual, theme.text, Side::Left);
            line.put_wide(name, &own.name, None, room);
        }
        let says = self.says.borrow();
        let (text, color) = match (says.as_str(), held.as_ref()) {
            ("", Some(own)) if own.is_moved => (MOVES.into(), theme.soft),
            ("", Some(own)) if own.is_group => (GROUP.into(), theme.soft),
            ("", Some(own)) if own.is_street => (STREET.into(), theme.soft),
            ("", Some(own)) if own.is_trees => (TREES.into(), theme.soft),
            ("", Some(own)) => (how(&own.needs), theme.soft),
            ("", None) => (CHOOSE.into(), theme.soft),
            (own, _) => (own.to_owned(), theme.text),
        };
        let room = line.right - line.left - 8;
        line.put_wide(Shape::Label(Font::Usual, color, Side::Left), &text, None, room);
        top
    }
}

impl State {
    pub(super) fn does_building(&self, own: Act) {
        if matches!(own, Act::Looks(_)) {
            self.retry_hand();
        }
        match own {
            Act::Shown if !self.building.is_on() => self.begins_building(),
            Act::Shown | Act::Done => self.ends_building(),
            Act::Looks(by) => self.tells_building(Plots::Town(Order::Looks(by))),
            Act::Turns(by) => self.tells_building(Plots::Town(Order::Turns(by))),
            Act::Copies => self.tells_building(Plots::Town(Order::Picks { moves: false })),
            Act::Moves => self.tells_building(Plots::Town(Order::Picks { moves: true })),
            Act::Drops => self.tells_building(Plots::Town(Order::Drops)),
            Act::Plants => self.plants(None),
        }
    }

    /// Whether something is in the hand: Esc puts that away before it ends building.
    pub(super) fn is_holding(&self) -> bool {
        self.building.held.borrow().is_some()
    }

    fn takes_up(&self, stand: Stand, moves: bool) {
        let Some(shelf) = self.shelf() else { return };
        let there = self.stands();
        self.reads_building(0, shelf, move |shelf, book| {
            book.stood(shelf, &stand, &there).map(|all| Read::Stood(all, stand, moves))
        });
    }

    fn tells_building(&self, own: Plots) {
        let _ = self.tell.send(Told::Plots(own)); // the picture is gone only when all closes
    }

    /// The scene is the ground; without one the open building is the first on it.
    fn begins_building(&self) {
        let Some(which) = self.which.get() else { return };
        self.ends_plot();
        self.building.on.set(Some(which));
        if self.stands().is_empty() {
            let own = self.object.borrow().clone();
            let own = own.filter(|own| own.which == which && own.file.ends_with(".cfg"));
            if let Some(own) = own.filter(|own| own.is_shown && !self.is_scene()) {
                return self.first_building(own.file);
            }
            self.say(CHOOSE.into());
            return self.lay_out();
        }
        self.building.is_coming.set(!self.is_scene());
        if self.building.is_coming.get() {
            self.shows_scene(false);
        }
        self.asks_ground();
        self.lay_out();
    }

    /// It is the first on the ground: that has its light, its region and its tiles.
    fn first_building(&self, cfg: String) {
        let stand = Stand { cfg, ..Stand::default() };
        self.building.is_coming.set(true);
        self.changes_scene(vec![stand], Floor::default(), NAME);
        self.asks_ground();
    }

    /// What was chosen in the list goes into the hand; whether it does.
    pub(super) fn takes_in_hand(&self, own: &Chosen) -> bool {
        let is_on = self.building.on.get().is_some_and(|own| self.which.get() == Some(own));
        if is_on && own.file.ends_with(".prp") {
            // To open it alone would take what was built out of the view.
            self.plants(Some((
                own.lead.guid.unwrap_or(0),
                own.file.clone(),
                own.lead.name.clone(),
            )));
            return true;
        }
        if !is_on || !own.file.ends_with(".cfg") {
            return false;
        }
        let Some(shelf) = self.shelf() else { return false };
        let (own, there) = (own.clone(), self.stands());
        let is_first = there.is_empty();
        self.say(format!("Taking {} in hand…", own.lead.name));
        self.reads_building(0, shelf, move |shelf, book| {
            let name = &own.lead.name;
            // A street of Anno 117 names a file too: that of one single tile.
            let street = own.lead.guid.map(|guid| book.street(shelf, guid, name));
            if let Some(Ok(Some(street))) = street {
                return if is_first { Err(no_ground(name)) } else { Ok(Read::Street(street)) };
            }
            let things = book.things(shelf, &own, &there);
            let things = things.map_err(|why| format!("{name} cannot be built here: {why}"))?;
            Ok(Read::Holds(things, is_first.then(|| own.file.clone())))
        });
        true
    }

    /// A row of the build menu without a file was chosen: a street goes into the hand. Whether
    /// that was tried.
    pub(super) fn lays_street(&self) -> bool {
        let Some((guid, name)) = self.list.pulled() else { return false };
        let is_on = self.building.on.get().is_some_and(|own| self.which.get() == Some(own));
        let Some(shelf) = self.shelf().filter(|_| is_on) else { return false };
        if self.stands().is_empty() {
            self.say(no_ground(&name));
            return true;
        }
        self.say(format!("Taking {name} in hand…"));
        self.reads_building(0, shelf, move |shelf, book| {
            let own = book.street(shelf, guid, &name)?;
            own.map(Read::Street).ok_or(format!("{name} cannot be built here yet"))
        });
        true
    }

    /// Trees go into the hand: the asset or the file that was chosen, or the first of the game.
    fn plants(&self, own: Option<(i64, String, String)>) {
        let Some(shelf) = self.shelf().filter(|_| self.building.is_on()) else { return };
        let name = own.as_ref().map_or("Trees", |own| &own.2).to_owned();
        if self.stands().is_empty() {
            return self.say(no_ground(&name));
        }
        self.say(format!("Taking {name} in hand…"));
        self.reads_building(0, shelf, move |shelf, book| {
            let asked = own.as_ref().map(|own| (own.0, own.1.as_str()));
            let fails = |why| format!("{name} cannot be planted here: {why}");
            book.trees(shelf, asked).map(|(all, at)| Read::Trees(all, at)).map_err(fails)
        });
    }

    /// What stands in the scene is read, each with its ground.
    pub(super) fn asks_ground(&self) {
        let (Some(shelf), all) = (self.shelf(), self.stands()) else { return };
        let laid = self.floor();
        self.building.revision.set(self.scenes.revision());
        self.building.pending.set(false);
        self.building.laid.replace(laid.clone());
        self.building.is_there.set(false);
        self.building.waits.take();
        self.building.stands.replace(all.clone());
        self.reads_building(1, shelf, move |shelf, book| {
            Ok(Read::Ground(Box::new(book.town(shelf, all, &laid))))
        });
    }

    fn reads_building(
        &self,
        what: usize,
        shelf: Arc<Shelf>,
        read: impl FnOnce(&Shelf, &Book) -> Result<Read, String> + Send + 'static,
    ) {
        let asked = &self.building.asked[what];
        asked.set(asked.get().wrapping_add(1));
        let (number, reporter) = (asked.get(), self.reporter.clone());
        let known = self.building.book.borrow().clone();
        let known = known.filter(|own| same_source(&own.0, &shelf)).map(|own| own.1);
        std::thread::spawn(move || {
            let book = known.map_or_else(|| Book::read(&shelf).map(Arc::new), Ok);
            let read = book.and_then(|book| Ok((read(&shelf, &book)?, book)));
            reporter.tell(News::Building(Box::new(Answer { what, number, shelf, read })));
        });
    }

    pub(super) fn hears_building(&self, Answer { what, number, shelf, read }: Answer) {
        let own = &self.building;
        if !own.accepts(shelf.which(), what, number)
            || !self.shelf().is_some_and(|now| Arc::ptr_eq(&now, &shelf))
        {
            return;
        }
        let (read, book) = match read {
            Ok(own) => own,
            Err(why) => return self.say(why),
        };
        own.book.replace(Some((Arc::downgrade(&shelf), book)));
        match read {
            Read::Street(hold) => {
                self.say(if hold.kinds.by_steps { NOTCHES.into() } else { String::new() });
                own.things.take();
                own.trees.take();
                own.street.replace(Some(hold));
                if own.is_there.get() {
                    self.holds_building();
                }
            }
            Read::Trees(all, at) => {
                let is_ours = shelf.which() == Which::Anno117;
                self.say(if is_ours { TREES_117.into() } else { String::new() });
                own.things.take();
                own.street.take();
                own.trees.replace(Some((all, at)));
                if own.is_there.get() {
                    self.holds_building();
                }
            }
            Read::Holds(things, first) => {
                self.retry_hand();
                self.say(String::new());
                own.street.take();
                own.trees.take();
                own.things.replace(things);
                if let Some(file) = first.filter(|_| self.stands().is_empty()) {
                    self.first_building(file);
                } else if own.is_there.get() {
                    self.holds_building();
                }
            }
            Read::Stood(things, stand, moves) => {
                self.retry_hand();
                self.say(String::new());
                own.street.take();
                own.trees.take();
                own.things.replace(things.clone());
                if own.is_there.get() {
                    let brings = Order::Brings { things, stand, moves };
                    self.tells_building(Plots::Town(brings));
                }
            }
            Read::Output(counted) => {
                own.output.replace(counted);
                self.lay_out();
            }
            Read::Ground(mut town) => {
                town.generation = number;
                own.waits.replace(Some(town));
                self.lays_ground();
            }
        }
    }

    fn holds_building(&self) {
        let things = self.building.things.borrow().clone();
        if !things.is_empty() {
            self.tells_building(Plots::Town(Order::Holds(things)));
        } else if let Some(own) = self.building.street.borrow().clone() {
            self.tells_building(Plots::Town(Order::Street(own)));
        } else if let Some((all, at)) = self.building.trees.borrow().clone() {
            self.tells_building(Plots::Town(Order::Trees(all, at)));
        }
    }

    /// The ground was read, or the picture of the scene is there: with both it begins.
    fn lays_ground(&self) {
        let own = &self.building;
        if own.is_coming.get() {
            return;
        }
        let Some(town) = own.waits.take() else { return };
        self.tells_building(Plots::Shown(Some(Box::new(Plot::Town(town)))));
        // Only in the picture: the user's own choice would lie across the grid of the game.
        let _ = self.tell.send(Told::Sees(Sees::Grid(None)));
        own.is_there.set(true);
        self.holds_building();
        self.lay_out();
    }

    /// The scene is shown. *is_new*: it was another object before.
    pub(super) fn sees_building(&self, is_new: bool) {
        let own = &self.building;
        if !own.is_on() || !self.is_scene() {
            return;
        }
        own.is_coming.set(false);
        if own.revision.get() != self.scenes.revision() {
            return self.asks_ground();
        }
        if own.pending.get() {
            return;
        }
        let is_other = *own.stands.borrow() != self.stands() || *own.laid.borrow() != self.floor();
        if is_other || is_new && own.is_there.get() {
            return self.asks_ground(); // undone, loaded or arranged meanwhile
        }
        self.lays_ground();
    }

    /// The mode is over; what was built stays, as the scene.
    pub(super) fn ends_building(&self) {
        self.closes_building(false);
    }

    /// Save the old game's last clicks before changing the shelf, without reopening its scene.
    pub(super) fn leaves_building(&self) {
        self.closes_building(true);
        self.building.book.take();
    }

    fn closes_building(&self, switching: bool) {
        if self.building.is_on() {
            self.pauses_building(switching);
            self.building.invalidate();
            self.forget_hand();
            self.building.is_there.set(false);
            self.building.is_coming.set(false);
            self.building.waits.take();
            self.building.things.take();
            self.building.street.take();
            self.building.trees.take();
            self.building.held.take();
            self.building.clicked.take();
            self.building.says.take();
            self.tells_building(Plots::Shown(None));
            let _ = self.tell.send(Told::Sees(Sees::Grid(self.now.get().wishes.grid)));
            self.lay_out();
        }
    }

    pub(super) fn hears_town(&self, own: Shown) {
        let its = &self.building;
        if !its.is_there.get()
            || its.revision.get() != self.scenes.revision()
            || !its.accepts(own.which, 1, own.generation)
        {
            return;
        }
        if own.is_dropped {
            its.things.take();
            its.street.take();
            its.trees.take();
        }
        if let Some((stand, moves)) = own.picks {
            self.takes_up(stand, moves);
        }
        self.reads_hand(own.wants);
        its.says.replace(own.says);
        if let Some(own) = own.clicked {
            its.clicked.replace(own);
            its.output.take();
            self.counts_output();
        }
        if own.held.is_some() {
            its.clicked.take();
        }
        if let (Some(held), Some(trees)) = (&own.held, its.trees.borrow_mut().as_mut()) {
            trees.1 = held.look; // that kind stays when the ground is read anew
        }
        its.held.replace(own.held);
        // The scene with a row comes when the row is laid: it is set down in the one before.
        let is_other = *its.stands.borrow() != own.stands || *its.laid.borrow() != own.floor;
        if !own.is_pulled && is_other {
            its.stands.replace(own.stands);
            its.laid.replace(own.floor);
            its.pending.set(true);
            rings(self.window.get(), PAUSE, PAUSE_MS);
            self.counts_output();
        }
        self.lay_out();
    }

    /// The card of the building that was clicked, as long as it stands.
    pub(super) fn card_of_building(&self) -> Option<piece::Shown> {
        let own = self.building.clicked.borrow().clone()?;
        let shelf = self.shelf()?;
        let name = leads::of(&shelf, &own.cfg).name;
        let output = self.building.output.borrow();
        output::card(&name, &self.building.stands.borrow(), &own, &output)
    }

    /// Count what the clicked building brings, with what stands around it now.
    fn counts_output(&self) {
        let own = self.building.clicked.borrow().clone();
        let (Some(own), Some(shelf)) = (own, self.shelf()) else { return };
        let all = self.building.stands.borrow().clone();
        let laid = self.building.laid.borrow().clone();
        self.reads_building(2, shelf, move |shelf, book| {
            Ok(Read::Output(book.output(shelf, &all, &laid, &own)))
        });
    }

    pub(super) fn retry_hand(&self) {
        self.building.reads.borrow_mut().failed.clear();
    }

    pub(super) fn forget_hand(&self) {
        self.building.reads.take();
    }

    /// Read the model of that file for the mouse; until it is there the frame shows where it goes.
    pub(super) fn reads_hand(&self, cfg: Option<String>) {
        let Some(cfg) = cfg else {
            self.building.reads.borrow_mut().next = None;
            return;
        };
        let Some(shelf) = self.shelf() else { return };
        let mut reads = self.building.reads.borrow_mut();
        let source = Arc::downgrade(&shelf);
        if !reads.shelf.ptr_eq(&source) {
            *reads = HandReads { shelf: source, ..HandReads::default() };
        }
        let Some(session) = reads.begin(&cfg) else { return };
        if let Err(why) = reads.send(&cfg, self.reporter.clone()) {
            reads.finish(&cfg, &session, true);
            journal::tells(&format!("NOT DRAWN in the hand: {cfg}: {why}"));
        }
    }

    pub(super) fn hears_hand(&self, HandModel { cfg, session, model, retire }: HandModel) {
        let mut reads = self.building.reads.borrow_mut();
        if !reads.finish(&cfg, &session, model.is_err()) {
            return;
        }
        if !self.shelf().is_some_and(|own| reads.shelf.ptr_eq(&Arc::downgrade(&own))) {
            *reads = HandReads::default();
            return;
        }
        if retire {
            reads.worker = None;
        }
        let next = reads.next.take();
        drop(reads);
        match model {
            // The picture checks Carried::next again, including any waiting placements.
            Ok(model) => self.tells_building(Plots::Hand(cfg, model)),
            Err(why) => journal::tells(&format!("NOT DRAWN in the hand: {cfg}: {why}")),
        }
        if next.is_some() {
            self.reads_hand(next);
        }
    }

    /// The clicks paused, or it ends: the scene is made anew with what was built.
    pub(super) fn pauses_building(&self, switching: bool) {
        KillTimer(self.window.get(), PAUSE);
        if !self.building.take_clicks(self.which.get(), self.scenes.revision()) {
            return;
        }
        let all = self.building.stands.borrow().clone();
        let laid = self.building.laid.borrow().clone();
        let on = |own: &Floor| own.0.len() + own.1.len();
        let was = self.floor();
        let (many, before) = (all.len() + on(&laid), self.stands().len() + on(&was));
        let what = match many.cmp(&before) {
            std::cmp::Ordering::Less => "Take away",
            std::cmp::Ordering::Equal => "Move",
            _ => "Build",
        };
        if switching {
            self.records_build(all, laid, what);
        } else {
            self.changes_scene(all, laid, what);
            self.building.revision.set(self.scenes.revision());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::list::Chosen;
    use super::*;
    use crate::desk::acts::Act;

    #[test]
    fn a_switch_flushes_completed_clicks_once_and_rejects_late_replies() {
        for (from, to) in [(Which::Anno1800, Which::Anno117), (Which::Anno117, Which::Anno1800)] {
            let build = Building::default();
            build.on.set(Some(from));
            let ground = build.asked[1].get();
            assert!(build.accepts(from, 1, ground));
            build.pending.set(true);
            assert!(build.take_clicks(Some(from), 0));
            build.invalidate();
            assert!(!build.take_clicks(Some(to), 0));
            build.on.set(Some(to));
            assert!(!build.accepts(from, 1, ground));
            build.pending.set(true);
            assert!(!build.take_clicks(Some(from), 0));
            build.invalidate();
            build.on.set(Some(from));
            for kind in 0..3 {
                assert!(!build.accepts(from, kind, 0));
                assert!(build.accepts(from, kind, build.asked[kind].get()));
            }
            build.pending.set(true);
            assert!(!build.take_clicks(Some(from), 1));
            build.revision.set(1);
            build.pending.set(true);
            assert!(build.take_clicks(Some(from), 1));
            assert!(!build.take_clicks(Some(from), 1));
        }
    }

    #[test]
    fn a_reloaded_game_has_a_different_source_even_when_the_game_is_the_same() {
        for which in [Which::Anno1800, Which::Anno117] {
            let shelf = Arc::new(which);
            let cached = Arc::downgrade(&shelf);
            assert!(same_source(&cached, &shelf.clone()));
            assert!(!same_source(&cached, &Arc::new(which)));
        }
    }

    #[test]
    fn only_the_latest_waiting_preview_runs_after_the_current_read() {
        let mut reads = HandReads::default();
        let first = reads.begin("a").unwrap();
        for cfg in ["b", "c", "a"] {
            assert!(reads.begin(cfg).is_none());
        }
        assert!(reads.next.is_none());
        assert!(reads.begin("b").is_none());
        assert!(reads.begin("c").is_none());
        assert!(reads.finish("a", &first, false));
        assert_eq!(reads.next.as_deref(), Some("c"));
        assert!(reads.begin("c").is_some());
        assert!(reads.next.is_none());
    }

    #[test]
    fn the_reader_reuses_its_thread_and_releases_it_when_the_session_ends() {
        use std::time::Duration;
        let (tell, told) = channel();
        let read = reader(move |cfg| {
            tell.send((cfg, std::thread::current().id())).unwrap();
        })
        .unwrap();
        let mut reads = HandReads { worker: Some(read), ..HandReads::default() };
        let worker = reads.worker.as_ref().unwrap();
        worker.send("a".into()).unwrap();
        worker.send("b".into()).unwrap();
        let (one, first) = told.recv().unwrap();
        let (two, second) = told.recv().unwrap();
        assert_eq!((one.as_str(), two.as_str()), ("a", "b"));
        assert_eq!(first, second);
        let job = reads.begin("house").unwrap();
        assert!(reads.finish("house", &job, true));
        assert!(reads.worker.is_none());
        assert_eq!(
            told.recv_timeout(Duration::from_secs(5)),
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected)
        );
    }

    #[test]
    fn a_failed_hand_waits_for_a_choice_and_old_answers_cannot_finish_new_reads() {
        let mut reads = HandReads::default();
        let first = reads.begin("house").unwrap();
        assert!(reads.begin("house").is_none());
        assert!(reads.finish("house", &first, true));
        assert!(reads.busy.is_none());
        assert!(reads.begin("house").is_none());
        reads.failed.clear();
        let retry = reads.begin("house").unwrap();
        assert!(reads.finish("house", &retry, false));
        let old = reads.begin("house").unwrap();
        reads = HandReads::default();
        let new = reads.begin("house").unwrap();
        assert!(!reads.finish("house", &old, true));
        assert!(reads.begin("house").is_none());
        assert!(reads.finish("house", &new, false));
        assert!(reads.begin("house").is_some());
    }

    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn work_grid_follows_the_snapped_hut_in_1800() {
        use anno_files::build_grid::Around;
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let book = Book::read(&shelf).unwrap();
            let areas = shelf.areas().unwrap();
            let area = areas
                .all
                .iter()
                .find(|area| match shelf.which() {
                    Which::Anno1800 => area.guid == 1010266,
                    Which::Anno117 => {
                        area.cuts && area.files.iter().any(|cfg| shelf.is_for_land(cfg))
                    }
                })
                .unwrap();
            let cfg = area.files.iter().find(|cfg| shelf.is_for_land(cfg)).unwrap();
            let stand = Stand { cfg: cfg.clone(), x: -3.0, z: 7.0, ..Stand::default() };
            let things = book.stood(&shelf, &stand, &[]).unwrap();
            println!("{}: held GUID {}, work GUID {}", cfg, things[0].guid, area.guid);
            let mut town = book.town(&shelf, vec![stand], &Default::default());
            let before = town.grid(-1.0).unwrap();
            assert_eq!(before.around, Around::Building);
            town.does(Order::Holds(things));
            town.goes(Some([40.1, 0.1]));
            let first = town.grid(-1.0).unwrap_or_else(|| before.clone());
            println!("{:?} {} {:?} {:?}", shelf.which(), area.guid, first.around, first.middle);
            assert_eq!(first.taken, before.taken);
            assert!(town.grid(-1.0).is_none());
            town.goes(Some([50.1, -4.9]));
            let next = town.grid(-1.0);
            if shelf.which() == Which::Anno117 {
                assert_eq!(first, before);
                assert!(next.is_none());
                continue;
            }
            assert_eq!(first.around, Around::Area(area.radius));
            let next = next.unwrap();
            assert_eq!(next.middle, [first.middle[0] - 10.0, first.middle[1] - 5.0]);
            assert_eq!(next.taken, before.taken);
            town.does(Order::Turns(1));
            let turned = town.grid(-1.0).unwrap_or(next);
            assert_eq!(turned.around, first.around);
            town.does(Order::Drops);
            assert_eq!(town.grid(-1.0).unwrap(), before);
        }
    }

    /// Each building of the build menu's list in turn: it goes into the hand beside itself.
    #[test]
    fn the_bar_says_where_the_game_lets_it_stand() {
        let own = |all: &[&str]| all.iter().map(|own| own.to_string()).collect::<Vec<_>>();
        assert_eq!(grounds(&own(&["Water_Including_Coast"])), "water including coast");
        assert_eq!(grounds(&own(&["Coast", "NormalLand"])), "coast or normal land");
        assert_eq!(how(&grounds(&[])), HOW);
        assert!(HOW.contains("Right-click removes from this scene"));
        assert!(how("coast").ends_with("it stands on coast: not checked here"));
    }

    /// Each kind of tree: one by a click, a round wood by a pull with its price, none on the
    /// building or the street, all gone where a building comes, and the same after the file.
    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn trees_are_planted_and_give_way() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let book = Book::read(&shelf).unwrap();
            let mut files = shelf.catalogue.things.iter().flat_map(|own| &own.files);
            let house = files.find(|own| shelf.modules().unwrap().of(own).is_some()).unwrap();
            let there = vec![Stand { cfg: house.clone(), ..Stand::default() }];
            let laid = ([([-122, 2], 7)].into(), Default::default(), None);
            let (woods, _) = book.trees(&shelf, None).unwrap();
            println!("{:?}: {} kinds", shelf.which(), woods.len());
            for (at, kind) in woods.iter().enumerate() {
                let mut town = book.town(&shelf, there.clone(), &laid);
                town.does(Order::Trees(woods.clone(), at));
                let click = |town: &mut Town, from: [f64; 2], to: [f64; 2]| {
                    town.goes(Some(from));
                    town.lays_on(true);
                    town.lays();
                    town.goes(Some(to));
                    let says = town.news().map_or_else(String::new, |own| own.says);
                    town.lays_on(false);
                    (says, town.news().unwrap().floor.1)
                };
                // A click without a pull: the picture says nothing of the button.
                for (many, x) in [(1, 60.5), (2, -90.5)] {
                    town.goes(Some([x, 0.5]));
                    assert!(town.lays());
                    let news = town.news().unwrap();
                    assert_eq!(news.floor.1.len(), many, "{}", kind.name);
                    assert_eq!(news.says, "", "the one just planted is not refused");
                }
                assert_eq!(town.takes(false).len(), 0);
                assert_eq!(town.news().unwrap().floor.1.len(), 1);
                assert_eq!(click(&mut town, [30.5, 0.5], [30.5, 0.5]).1.len(), 1, "on the street");
                assert_eq!(click(&mut town, [0.5, 0.5], [0.5, 0.5]).1.len(), 1, "in the house");
                let (says, wood) = click(&mut town, [70.5, -10.5], [90.5, 9.5]);
                // A circle 21 tiles wide has 346 of them.
                let share = (wood.len() - 1) as f64 / 346.0 * 100.0;
                println!("  {}: {} %, {says}, {share:.0} of 100", kind.name, kind.percent);
                assert!((share - kind.percent.min(100.0)).abs() < 9.0, "{share}");
                assert!(wood.values().all(|own| *own == kind.guid));
                assert!(says.starts_with(&format!("{} trees", wood.len() - 1)), "{says}");
                // As the file has it, on the same tiles.
                let mut again =
                    book.town(&shelf, there.clone(), &(laid.0.clone(), wood.clone(), None));
                again.does(Order::Drops);
                assert_eq!(again.news().unwrap().floor.1, wood);
                // A building in the middle of the wood takes its place.
                let stand = Stand { x: 0.0, ..there[0].clone() };
                let things = book.stood(&shelf, &stand, &[]).unwrap();
                town.does(Order::Brings { things, stand, moves: false });
                town.goes(Some([80.1, 0.1]));
                assert!(town.lays());
                town.lays_on(false);
                let less = town.news().unwrap().floor.1;
                assert!(less.len() < wood.len(), "{} of {}", less.len(), wood.len());
                // One is taken away.
                town.does(Order::Drops);
                town.goes(Some([60.5, 0.5]));
                assert!(town.takes(false).is_empty());
                assert_eq!(town.news().unwrap().floor.1.len(), less.len() - 1);
            }
        }
    }

    /// Each building that works on free ground: alone it has all that it needs or says how much not,
    /// and with four of its kind on its circle less, or as much where there is ground to spare.
    /// One that works on none says nothing.
    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn a_neighbor_takes_ground_away() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let book = Book::read(&shelf).unwrap();
            let areas = shelf.areas().unwrap();
            let (mut known, mut less, mut other) = (0, 0, 0);
            for file in shelf.catalogue.things.iter().filter_map(|own| own.files.first()) {
                let own = Stand { cfg: file.clone(), ..Stand::default() };
                let beside = [[6.0, 0.0], [-6.0, 0.0], [0.0, 6.0], [0.0, -6.0]];
                let beside = beside.map(|[x, z]| Stand { x, z, ..own.clone() });
                let all: Vec<_> = [own.clone()].into_iter().chain(beside).collect();
                let of = |all: &[Stand]| book.output(&shelf, all, &Default::default(), &own);
                let alone = of(std::slice::from_ref(&own));
                let Some(percent) = alone.percent else {
                    if areas.number(file).is_none() && other < 20 {
                        assert_eq!(of(&all).percent, None);
                        other += 1;
                    }
                    continue;
                };
                let five = of(&all);
                println!("  {file}: {percent:.1} % alone, {:?}, {five:?}", alone.makes);
                assert!(five.percent.unwrap() <= percent && percent <= 100.0, "{file}");
                (known, less) = (known + 1, less + usize::from(five.percent < alone.percent));
            }
            println!("{:?}: {known} work on free ground, {less} lose some", shelf.which());
            assert!(known > 0 && less > 0);
        }
    }

    /// Shift+drag over the ground with an empty hand.
    fn frames(town: &mut Town, from: [f64; 2], to: [f64; 2]) -> Shown {
        town.goes(Some(from));
        town.lays_on(true);
        town.lays();
        town.goes(Some(to));
        town.lays_on(false);
        town.news().unwrap()
    }

    /// One building stands there, over the middle: with another it is framed, and both are copied,
    /// moved, turned and taken away.
    fn frames_and_moves(book: &Book, shelf: &Shelf, town: &mut Town) {
        let stand = town.news().map_or_else(|| town.all_stands(), |own| own.stands).remove(0);
        let things = book.stood(shelf, &stand, &[]).unwrap();
        town.does(Order::Brings { things, stand, moves: false });
        town.goes(Some([40.1, 0.1]));
        assert!(town.lays());
        town.does(Order::Drops);
        assert!(frames(town, [-90.5, -90.5], [-85.5, -85.5]).says.starts_with("Nothing stands"));
        let own = frames(town, [-0.4, -0.4], [40.4, 0.4]);
        assert!(own.says.starts_with("Chosen: 2 ") && own.stands.len() == 2 && !own.is_pulled);
        // A copy of both, far away, stands as they stand to each other.
        town.does(Order::Picks { moves: false });
        town.goes(Some([20.1, 100.1]));
        let held = town.news().unwrap().held.unwrap();
        assert_eq!(
            (held.name.as_str(), held.is_group, held.is_moved),
            ("2 buildings", true, false)
        );
        assert!(town.lays());
        let four = town.news().unwrap().stands;
        assert_eq!(four.len(), 4);
        let way = |a: &Stand, b: &Stand| [b.x - a.x, b.z - a.z];
        assert_eq!(way(&four[0], &four[1]), way(&four[2], &four[3]));
        assert_eq!([four[2].turn, four[3].turn], [four[0].turn, four[1].turn]);
        assert!(!town.lays(), "there is no room twice");
        // A quarter further round.
        town.goes(Some([120.1, 100.1]));
        town.does(Order::Turns(if shelf.which() == Which::Anno1800 { 1 } else { 2 }));
        assert!(town.lays());
        let six = town.news().unwrap().stands;
        let [[x, z], [a, b]] = [way(&six[0], &six[1]), way(&six[4], &six[5])];
        // On the map x goes the other way round.
        assert!((a - z).abs() < 1e-9 && (b + x).abs() < 1e-9, "{x} {z} to {a} {b}");
        assert_eq!((six[4].turn - six[0].turn).rem_euclid(360.0), 90.0);
        assert!(town.takes(false).is_empty() && town.is_empty_hand());
        // The first two go together, over a place that is partly their own.
        town.news();
        frames(town, [-0.4, -0.4], [40.4, 0.4]);
        town.does(Order::Picks { moves: true });
        town.goes(Some([20.6, 3.1]));
        let own = town.news().unwrap();
        assert!(own.held.is_some_and(|own| own.is_moved) && own.says.is_empty(), "{}", own.says);
        assert!(town.lays() && town.is_empty_hand());
        let own = town.news().unwrap();
        assert!(own.is_dropped && own.stands.len() == 6 && own.stands[2..] == six[2..]);
        assert_eq!(way(&own.stands[0], &own.stands[1]), way(&six[0], &six[1]));
        assert_ne!(own.stands[0], six[0]);
        // The first copy is taken away.
        frames(town, [-0.4, 60.4], [60.4, 130.4]);
        town.goes(Some([-own.stands[2].x, own.stands[2].z]));
        assert_eq!(town.takes(false).len(), 2);
        assert_eq!(town.news().unwrap().stands.len(), 4);
    }

    /// A module in hand has to lie at its building, and belongs to it then.
    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn a_module_goes_to_its_building() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let (book, mut many) = (Book::read(&shelf).unwrap(), 0);
            let owners = shelf.modules().unwrap();
            for house in shelf.catalogue.things.iter().flat_map(|own| &own.files) {
                let Some(owner) = owners.of(house).filter(|_| many < 12) else { continue };
                // Another one like it, far away.
                let there =
                    [0.0, 300.0].map(|z| Stand { cfg: house.clone(), z, ..Stand::default() });
                let there = there.to_vec();
                let first = |own: &&modules::Module| own.folder.is_none() && !own.files.is_empty();
                let Some(module) = owner.modules.iter().find(first) else { continue };
                let stand = Stand { cfg: module.files[0].clone(), ..Stand::default() };
                let Ok(things) = book.stood(&shelf, &stand, &there) else { continue };
                if things[0].homes.is_empty() {
                    continue;
                }
                let mut town = book.town(&shelf, there, &Floor::default());
                town.does(Order::Holds(things));
                town.goes(Some([400.1, 0.1]));
                let own = town.news().unwrap();
                let is_far = own.says.contains("building");
                assert!(is_far && !town.lays(), "{house}: {}", own.says);
                // From the building outwards until it may lie there.
                let steps = (0..60).map(|own| [f64::from(own) * 0.5 + 0.1, 0.1]);
                let is_laid = steps.into_iter().any(|at| {
                    town.goes(Some(at));
                    town.lays()
                });
                assert!(is_laid, "{house}: {} has no place", module.name);
                let all = town.news().unwrap().stands;
                let farms: Vec<_> = all.iter().map(|own| own.farm).collect();
                assert_eq!(farms, [1, 0, 1], "{house}");
                moves_onto_the_other(&mut town, &all, shelf.which());
                println!("  {} at {}", module.name, owner.name);
                many += 1;
            }
            assert!(many > 5, "{many}");
        }
    }

    /// A building and its module are moved so that the building lies on *all*[1], another like it:
    /// it has no room, and its module has.
    fn moves_onto_the_other(town: &mut Town, all: &[Stand], which: Which) {
        town.does(Order::Drops);
        let places = [&all[0], &all[2]].map(|own| [-own.x, own.z]);
        let end = |axis: usize| {
            let own = places.map(|own| own[axis]);
            [own[0].min(own[1]), own[0].max(own[1])]
        };
        let ([low, high], [near, far]) = (end(0), end(1));
        frames(town, [low - 0.6, near - 0.6], [high + 0.6, far + 0.6]);
        town.does(Order::Picks { moves: true });
        town.goes(Some([0.5 * (low + high), 0.5 * (near + far) + 300.0]));
        let own = town.news().unwrap();
        assert!(own.held.is_some_and(|own| own.name == "2 buildings"));
        assert!(!town.lays(), "it asks first");
        assert!(town.news().unwrap().says.starts_with("1 of 2 cannot"));
        let is_laid = town.lays();
        let now = town.news().map_or_else(|| town.all_stands(), |own| own.stands);
        if which == Which::Anno117 {
            return assert!(!is_laid && now == all, "there all must have a place");
        }
        let module = Stand { z: all[2].z + 300.0, farm: 0, ..all[2].clone() };
        assert!(is_laid && now == [all[1].clone(), module], "{now:?}");
    }

    /// A frame that has only a street in it takes that away and no building.
    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn a_street_alone_is_framed_and_goes() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let book = Book::read(&shelf).unwrap();
            let mut files = shelf.catalogue.things.iter().flat_map(|own| &own.files);
            let house = files.find(|own| shelf.modules().unwrap().of(own).is_some()).unwrap();
            let there = vec![Stand { cfg: house.clone(), ..Stand::default() }];
            // On the map one lies at 30, 0 and one at 0, 200.
            let laid = ([([-122, 2], 7), ([-2, 802], 7)].into(), Default::default(), None);
            let mut town = book.town(&shelf, there.clone(), &laid);
            let town = &mut town;
            frames(town, [29.6, -0.6], [31.6, 0.9]);
            town.goes(Some([30.5, 0.5]));
            assert!(town.takes(false).is_empty());
            let own = town.news().unwrap();
            assert_eq!((own.stands.len(), own.floor.0.len()), (1, 1));
        }
    }

    /// The palace has sides that no wing may touch: somewhere around it one may lie. A wing that
    /// belongs to it is taken up as a wing, the ornament with the same file as that.
    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn a_wing_goes_to_the_palace() {
        let folders = std::env::var("ANNO_GAMES").unwrap();
        let folder = folders.split(';').next().unwrap();
        let shelf = Shelf::read(folder.as_ref()).unwrap();
        assert_eq!(shelf.which(), Which::Anno1800);
        let book = Book::read(&shelf).unwrap();
        let owners = shelf.modules().unwrap();
        let files = || shelf.catalogue.things.iter().flat_map(|own| &own.files);
        let house = files().find(|own| own.ends_with("/palace_main_building.cfg")).unwrap();
        let owner = owners.of(house).unwrap();
        for module in owner.modules.iter().filter(|own| !own.looks.is_empty()) {
            let there = vec![Stand { cfg: house.clone(), farm: 1, ..Stand::default() }];
            let alone = Stand { cfg: module.looks[0].clone(), ..Stand::default() };
            if let Ok(own) = book.stood(&shelf, &alone, &there) {
                println!("WING {}: by itself it is {}", module.name, own[0].guid);
            }
            let stand = Stand { farm: 1, ..alone };
            let things = book.stood(&shelf, &stand, &there).unwrap();
            assert_eq!((things[0].guid, things[0].homes.len()), (module.guid, 1));
            let mut town = book.town(&shelf, there, &Floor::default());
            town.does(Order::Holds(things));
            let mut now = String::new();
            let mut says = std::collections::BTreeMap::<String, (usize, [i32; 2])>::new();
            for _ in 0..4 {
                for at in (0..81 * 81).map(|own| [own % 81 - 40, own / 81 - 40]) {
                    town.goes(Some(at.map(|own| f64::from(own) * 0.5 + 0.1)));
                    if let Some(own) = town.news() {
                        now = own.says;
                    }
                    says.entry(now.clone()).or_insert((0, at)).0 += 1;
                }
                town.does(Order::Turns(1));
            }
            println!("WING {}: {says:?}", module.name);
            assert!(says.len() > 1 && says.contains_key(""), "{}", module.name);
        }
    }

    /// One building stands there, over the middle: another like it, then that one goes elsewhere.
    fn copies_and_moves(book: &Book, shelf: &Shelf, town: &mut Town) {
        town.does(Order::Turns(2));
        town.news();
        let heard =
            |town: &mut Town| -> Vec<Act> { town.heard().into_iter().map(|own| own.act).collect() };
        heard(town);
        let picks = |town: &mut Town, at, moves| {
            town.goes(Some(at));
            town.does(Order::Picks { moves });
            let (stand, is_moved) = town.news().unwrap().picks.unwrap();
            assert_eq!(is_moved, moves);
            let things = book.stood(shelf, &stand, &[]).unwrap();
            town.does(Order::Brings { things, stand: stand.clone(), moves });
            stand
        };
        let first = picks(town, [0.1, 0.1], false);
        town.goes(Some([60.1, 0.1]));
        assert!(town.lays());
        let said = town.news().unwrap();
        assert_eq!(said.stands.len(), 2);
        assert!(said.held.is_some_and(|own| !own.is_moved), "it goes on");
        let is_like = |own: &Stand| (own.cfg.clone(), own.turn);
        assert_eq!(is_like(&said.stands[1]), is_like(&first));
        assert_eq!([first.farm, said.stands[1].farm], [7, 0], "a copy belongs to no farm");
        // The first one goes, and keeps its place in the list.
        assert_eq!(picks(town, [0.1, 0.1], true), first);
        town.goes(Some([0.1, 0.1]));
        let own = town.news().unwrap();
        assert_eq!((own.says.as_str(), own.stands.len()), ("", 2), "not in its own way");
        town.goes(Some([60.1, 0.1]));
        town.does(Order::Drops);
        let own = town.news().unwrap();
        assert!(own.is_dropped && own.held.is_none() && own.stands == said.stands);
        assert_eq!(heard(town), [Act::Copied, Act::MoveBegun, Act::GivenBack, Act::Left]);
        picks(town, [0.1, 0.1], true);
        town.goes(Some([0.1, 60.1]));
        assert!(town.lays());
        let own = town.news().unwrap();
        assert!(own.is_dropped && own.held.is_none() && own.stands[1] == said.stands[1]);
        assert_eq!(is_like(&own.stands[0]), is_like(&first));
        assert_ne!(own.stands[0], first);
        assert_eq!(own.stands[0].farm, first.farm);
        town.goes(Some([-60.1, -60.1]));
        town.does(Order::Picks { moves: true });
        let own = town.news().unwrap();
        assert!(own.picks.is_none() && own.says.starts_with("Nothing stands"));
    }

    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn each_game_builds_on_its_own_tiles() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let clock = std::time::Instant::now();
            let book = Book::read(&shelf).unwrap();
            assert!(match shelf.which() {
                Which::Anno1800 => book.starts.lasts.is_some(),
                Which::Anno117 => book.starts.by_tile.is_some(),
            });
            println!("{:?}: rules read in {:.2} s", shelf.which(), clock.elapsed().as_secs_f64());
            let things = shelf.catalogue.things.iter();
            let is_building = |own: &&anno_files::catalogue::Thing| {
                own.files.first().is_some_and(|own| own.contains("/buildings/production/"))
            };
            let all: Vec<_> = things.filter(is_building).step_by(9).take(20).collect();
            assert!(all.len() > 5);
            let (mut built, mut looks, mut slowest) = (0, 0, 0.0_f64);
            for own in all {
                let file = own.files[0].clone();
                let lead = leads::of(&shelf, &file);
                let clock = std::time::Instant::now();
                let own = match book.things(&shelf, &Chosen { lead, file: file.clone() }, &[]) {
                    Ok(own) => own,
                    Err(why) => {
                        println!("  {}: {why}", own.name);
                        continue;
                    }
                };
                slowest = slowest.max(clock.elapsed().as_secs_f64());
                looks += own[0].looks.len();
                let first = Stand { cfg: file, farm: 7, ..Stand::default() };
                let mut town = book.town(&shelf, vec![first], &Floor::default());
                town.does(Order::Holds(own));
                town.goes(Some([0.1, 0.1]));
                let said = town.news().unwrap();
                if said.says != "Something stands there" {
                    println!("  {:?}: {}", said.held, said.says);
                    continue;
                }
                assert!(!town.lays());
                // Along the row it is refused until it is beside the first one, then it stands.
                let free = (1..80).find(|x| {
                    town.goes(Some([f64::from(*x) + 0.1, 0.1]));
                    town.lays()
                });
                assert!(free.is_some());
                let two = town.news().unwrap().stands;
                assert_eq!(two.len(), 2);
                assert!(town.carried.sets_down().is_empty(), "nothing in the picture yet");
                town.sees(true);
                town.carried.brings(&two[1].cfg);
                assert_eq!(town.carried.sets_down(), two[1..]);
                assert_eq!([two[1].x.rem_euclid(0.5), two[1].z.rem_euclid(0.5)], [0.0; 2]);
                assert!(!town.lays(), "twice at one place");
                assert_eq!(town.heard().last().map(|own| own.act), Some(Act::Refused));
                // It went beside the first one: not all of it is where the mouse was.
                town.goes(Some([0.1 - two[1].x, 0.1 + two[1].z]));
                town.takes(false);
                assert_eq!(town.news().unwrap().stands.len(), 1);
                town.goes(Some([0.1, 0.1]));
                town.takes(false);
                let last = town.news().unwrap();
                assert_eq!(last.stands.len(), 1);
                assert!(last.says.starts_with("The last building"));
                // A row pulled in one move lies edge to edge, and gets shorter again; straight
                // and, where the game allows it, slantwise.
                let turns = if shelf.which() == Which::Anno1800 { 1 } else { 2 };
                for eighth in 0..turns {
                    let to = if eighth == 0 { [110.3, 62.3] } else { [110.3, 110.3] };
                    town.goes(Some([60.3, 60.3]));
                    town.lays_on(true);
                    town.lays();
                    town.goes(Some(to));
                    let row = town.news().unwrap().stands;
                    let far = |own: &[Stand]| [own[1].x - own[0].x, own[1].z - own[0].z];
                    let each: Vec<_> = row[1..].windows(2).map(far).collect();
                    println!("  ROW {} {}: {} {each:?}", row[1].cfg, row[1].turn, row.len());
                    assert!(each.len() > 1, "{} in a row", row.len());
                    let is_same = |own: &[f64; 2]| {
                        (0..2).all(|axis| (own[axis] - each[0][axis]).abs() < 1e-6)
                    };
                    let turned = row[1..].iter().any(|own| own.turn != row[1].turn);
                    assert!(turned || each.iter().all(is_same), "{each:?}");
                    town.goes(Some([60.4, 60.3]));
                    assert_eq!(town.news().unwrap().stands.len(), 2);
                    assert!(town.carried.sets_down().is_empty(), "still pulled");
                    town.lays_on(false);
                    let said = town.news().unwrap();
                    town.carried.brings(&said.stands[1].cfg);
                    assert!(!said.is_pulled && town.carried.sets_down() == said.stands[1..]);
                    town.goes(Some([60.3, 60.3]));
                    town.takes(false);
                    assert_eq!(town.news().unwrap().stands.len(), 1);
                    town.does(Order::Turns(1));
                }
                // A turn all round ends where it began.
                town.goes(Some([60.0, 0.1]));
                let lines = town.lines(-1.0, 0.0);
                let steps = if shelf.which() == Which::Anno1800 { 4 } else { 8 };
                (0..steps).for_each(|_| town.does(Order::Turns(1)));
                let after = town.lines(-1.0, 0.0);
                assert_eq!(lines.len(), after.len());
                copies_and_moves(&book, &shelf, &mut town);
                let mut town = book.town(&shelf, vec![last.stands[0].clone()], &Floor::default());
                frames_and_moves(&book, &shelf, &mut town);
                built += 1;
            }
            println!("  {built} built, {looks} looks, slowest read {slowest:.2} s");
            assert!(built > 5);
        }
    }
}
