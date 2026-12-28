//! What an object plays when it appears, and who is at it: anno_files::people, read when the first
//! object is looked at that has a .fc.
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use anno_files::catalogue::Catalogue;
use anno_files::cfg::Node;
use anno_files::game::{Game, Which};
use anno_files::mounts::{Mount, Mounts};
use anno_files::people::People;
use anno_files::sequence::Sequences;

use crate::plays::{Choice, Names, Picks};
use crate::window::say;

thread_local! {
    /// The people of each game, for the thread that opens the objects: People cannot go from one to
    /// another. None: not readable, and told.
    static READ: RefCell<HashMap<PathBuf, Option<Rc<People>>>> = RefCell::default();
    /// What the assets of each game put on their objects: guns, parts of ships, an audience.
    static MOUNTS: RefCell<HashMap<PathBuf, Option<Rc<Mounts>>>> = RefCell::default();
}

/// What the asset of *file* puts on it, and the ships that are built on that hull. *ship*: which
/// of them it is.
fn mounted(file: &str, ship: Option<i64>, game: &Game) -> (Vec<Mount>, Vec<i64>) {
    let known = MOUNTS.with_borrow(|read| read.get(&game.folder).cloned());
    let own = known.unwrap_or_else(|| {
        let own = Mounts::read(game);
        let tells = |why| say(&format!("NOT FOUND: what is mounted on objects: {why}"));
        let own = own.map_err(tells).ok().map(Rc::new);
        MOUNTS.with_borrow_mut(|read| read.insert(game.folder.clone(), own.clone()));
        own
    });
    let Some(mounts) = own else { return Default::default() };
    let ships = mounts.ships.of(file).to_vec();
    let own = mounts.on(file, ship.filter(|own| ships.contains(own)), game);
    own.notes.iter().for_each(|note| say(&format!("NOT DRAWN: {note}")));
    own.told.iter().for_each(|note| say(&format!("On this object: {note}")));
    (own.all, ships)
}

/// What the box of ships has to choose from; nothing for a single one.
pub fn choices(ships: &[i64], catalogue: &Catalogue) -> Vec<Choice> {
    let named = |&id: &i64| {
        let own = catalogue.things.iter().find(|own| own.guids.contains(&id));
        let name = own.map_or("Ship", |own| &own.name);
        Choice { id, text: format!("{name} ({id})") }
    };
    if ships.len() < 2 { Vec::new() } else { ships.iter().map(named).collect() }
}

fn people(game: &Game) -> Option<Rc<People>> {
    if let Some(own) = READ.with_borrow(|read| read.get(&game.folder).cloned()) {
        return own;
    }
    // The games take the clock as well.
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let own = People::read(game, now.as_secs() as u32);
    let own = own.map_err(|why| say(&format!("NOT FOUND: the people: {why}"))).ok().map(Rc::new);
    READ.with_borrow_mut(|read| read.insert(game.folder.clone(), own.clone()));
    own
}

/// What this thread opens next has the same people in every run, and not those of the clock: for
/// a file that is compared later with what became of it.
pub fn draws_the_same(game: &Game) {
    if let Some(own) = people(game) {
        own.begin_again(1);
    }
}

/// An object as it appears.
#[derive(Default)]
pub struct Opening {
    /// The assets that show its file.
    pub assets: Vec<i64>,
    /// The sequence that it plays: what its .fc orders the object itself, or what its asset names
    /// (Anno 1800). None: the .cfg's own.
    pub starts: Option<i64>,
    /// None: it has no .fc.
    pub people: Option<Rc<People>>,
    /// What its asset puts on it.
    pub mounts: Vec<Mount>,
    /// The ships that share this hull, to choose from.
    pub ships: Vec<Choice>,
    /// How far its game lets the ground under it fall away and rise; None: not known.
    pub limits: [Option<f64>; 2],
    /// What the user picked in place of that.
    pub picks: Picks,
    /// What the player bar calls the sequences.
    pub names: Names,
}

/// How the .cfg *file* appears.
pub fn opening(file: &str, game: &Game, catalogue: &Catalogue) -> Opening {
    picked(file, game, catalogue, Picks::default())
}

/// How it appears after the user picked something in the player bar.
pub fn picked(file: &str, game: &Game, catalogue: &Catalogue, picks: Picks) -> Opening {
    let file = file.to_lowercase();
    let Ok(bytes) = game.bytes(&game.loaded_cfg(&file)) else { return Opening::default() };
    let root = Node::read(&String::from_utf8_lossy(&bytes));
    let sequences = Sequences::read(&root);
    let has = |id: i64| sequences.all.iter().any(|own| own.id == id);
    // The .fc of a copy is beside the file that it was made from.
    let beside = |own: &str| own.strip_suffix(".cfg").map(|own| format!("{own}.fc"));
    let source = file.strip_prefix("shared/").map(|own| format!("data/{own}"));
    let mut documents = [Some(file.clone()), source].into_iter().flatten();
    let has_people = documents.any(|own| beside(&own).is_some_and(|own| game.has(&own)));
    let people = if has_people { people(game) } else { None };
    let ordered = people.as_ref().and_then(|own| own.orders(&file, picks.state, game, has));
    let ruined = crate::as_ruin::starts(picks, game, catalogue).filter(|&id| has(id));
    let starts = ruined.or(ordered).or_else(|| catalogue.starts(&file).filter(|&id| has(id)));
    let (mounts, ships) = mounted(&file, picks.ship, game);
    let ships = choices(&ships, catalogue);
    let limits = match game.which {
        Which::Anno1800 => [None; 2], // NOT PRESENT in 1800: SteepnessMaxHeightDiff
        // It stands on the highest ground below it (`Catalogue::falls`), so none is higher.
        Which::Anno117 => [catalogue.falls(&file), Some(0.0)],
    };
    let names = Names::read(game, &catalogue.sequences, catalogue.opens(&file));
    let assets = catalogue.assets_of(&file).to_vec();
    Opening { assets, starts, people, mounts, ships, limits, picks, names }
}
