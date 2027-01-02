//! What an object plays when it appears, and who is at it: anno_files::people, read when the first
//! object is looked at that has a .fc.
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use anno_files::catalogue::Catalogue;
use anno_files::cfg::{Node, Place};
use anno_files::game::{Game, Which};
use anno_files::mounts::{Mount, Mounts};
use anno_files::people::{Actor, People, Timeline, Unit, UnitWays};
use anno_files::program::Program;
use anno_files::sequence::{Play, Sequences, Turns};

use crate::grove::Life;
use crate::plays::{Choice, Names, Picks};
use crate::window::say;

thread_local! {
    /// The people of each game, for the thread that opens the objects: People cannot go from one to
    /// another. None: not readable, and told.
    static READ: RefCell<HashMap<PathBuf, Option<Rc<People>>>> = RefCell::default();
    /// What the assets of each game put on their objects: guns, parts of ships, an audience.
    static MOUNTS: RefCell<HashMap<PathBuf, Option<Rc<Mounts>>>> = RefCell::default();
    /// How the carts and people of each game go on their ways.
    static UNITS: RefCell<HashMap<PathBuf, Option<Rc<UnitWays>>>> = RefCell::default();
}

/// A new preview worker can retry a failed read. Never share these caches across threads.
pub(crate) fn failed_preview_read(game: &Game) -> bool {
    READ.with_borrow(|own| matches!(own.get(&game.folder), Some(None)))
        || MOUNTS.with_borrow(|own| matches!(own.get(&game.folder), Some(None)))
        || UNITS.with_borrow(|own| matches!(own.get(&game.folder), Some(None)))
}

/// An asset, and its name where assets.xml says it.
type Named = (i64, Option<String>);

/// What an object can be: the number of an asset, and its name for one that the list of objects
/// has not: a troop has no file of its own.
pub trait Asset {
    fn asset(&self) -> (i64, Option<&str>);
}

impl Asset for i64 {
    fn asset(&self) -> (i64, Option<&str>) {
        (*self, None)
    }
}

impl Asset for Named {
    fn asset(&self) -> (i64, Option<&str>) {
        (self.0, self.1.as_deref())
    }
}

/// What the assets of the game put on objects, read once. None: not readable, and told.
pub fn mounts(game: &Game) -> Option<Rc<Mounts>> {
    let known = MOUNTS.with_borrow(|read| read.get(&game.folder).cloned());
    known.unwrap_or_else(|| {
        let own = Mounts::read(game);
        let tells = |why| say(&format!("NOT FOUND: what is mounted on objects: {why}"));
        let own = own.map_err(tells).ok().map(Rc::new);
        MOUNTS.with_borrow_mut(|read| read.insert(game.folder.clone(), own.clone()));
        own
    })
}

/// How carts and people on their ways go in the game, read once. None: not readable, and told.
pub fn units(game: &Game) -> Option<Rc<UnitWays>> {
    let known = UNITS.with_borrow(|read| read.get(&game.folder).cloned());
    known.unwrap_or_else(|| {
        let tells = |why| say(&format!("NOT DRAWN: who goes between the buildings: {why}"));
        let own = UnitWays::read(game).map_err(tells).ok().map(Rc::new);
        UNITS.with_borrow_mut(|read| read.insert(game.folder.clone(), own.clone()));
        own
    })
}

/// All that a *unit* does, each way in it as its game goes it. None: not known how, and told.
pub fn smoothed(game: &Game, unit: Option<Unit>, told: Timeline) -> Option<Timeline> {
    let Some(unit) = unit else {
        say("NOT DRAWN: one between the buildings: it is of a kind whose ways are not known");
        return None;
    };
    Some(units(game)?.smooths(unit, told))
}

/// `smoothed` for whom something else waits, a tree or an animal: each way takes as long as told.
pub fn fitted(game: &Game, unit: Option<Unit>, told: Timeline) -> Option<Timeline> {
    let Some(unit) = unit else {
        say("NOT DRAWN: one between the buildings: it is of a kind whose ways are not known");
        return None;
    };
    Some(units(game)?.fits(unit, told))
}

/// What the asset of *file* puts on it, and what it can be: the ships that are built on that hull,
/// or a soldier and his troops. *ship*: which of them it is.
fn mounted(file: &str, ship: Option<i64>, game: &Game) -> (Vec<Mount>, Vec<Named>) {
    let Some(mounts) = mounts(game) else { return Default::default() };
    let ships = mounts.choices(file);
    let own = mounts.on(file, ship.filter(|own| ships.contains(own)), game);
    own.notes.iter().for_each(|note| say(&format!("NOT DRAWN: {note}")));
    own.told.iter().for_each(|note| say(&format!("On this object: {note}")));
    let named = |id: &i64| (*id, mounts.name(*id).map(String::from));
    (own.all, ships.iter().map(named).collect())
}

/// What the box of ships has to choose from; nothing for a single one.
pub fn choices(ships: &[impl Asset], catalogue: &Catalogue) -> Vec<Choice> {
    let named = |own: &_| {
        let (id, name) = Asset::asset(own);
        let own = catalogue.things.iter().find(|own| own.guids.contains(&id));
        let name = own.map_or(name.unwrap_or("Ship"), |own| &own.name);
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
    pub portrait: bool,
    pub preview: Vec<crate::plays::PreviewGroup>,
    /// The assets that show its file.
    pub assets: Vec<i64>,
    /// The sequence that it plays: what its .fc orders the object itself, or what its asset names
    /// (Anno 1800). None: the .cfg's own.
    pub starts: Option<i64>,
    /// Anno 1800: its draw flags in that sequence, or in the one that was picked (`sails_1800`).
    pub flags: u32,
    /// `Play::turns`.
    pub turns: Option<Turns>,
    /// None: it has no .fc.
    pub people: Option<Rc<People>>,
    /// What its asset puts on it.
    pub mounts: Vec<Mount>,
    /// Which of these are trees that fall and grow, by their numbers.
    pub lives: HashMap<usize, Life>,
    /// Who goes out from it, each on a way that begins at its middle.
    pub goes: Vec<(Actor, Place)>,
    /// What it stands on, of the ground of its region.
    pub land: Option<crate::land::Coming>,
    /// The ships that share this hull, to choose from.
    pub ships: Vec<Choice>,
    /// They are troops of a soldier (Anno 117), and no ships.
    pub are_troops: bool,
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
    let are_troops = ships.iter().any(|own| own.1.is_some());
    let ships = choices(&ships, catalogue);
    let limits = match game.which {
        Which::Anno1800 => [None; 2], // NOT PRESENT in 1800: SteepnessMaxHeightDiff
        // It stands on the highest ground below it (`Catalogue::falls`), so none is higher.
        Which::Anno117 => [catalogue.falls(&file), Some(0.0)],
    };
    let names = Names::read(game, &catalogue.sequences, catalogue.opens(&file));
    let assets = catalogue.assets_of(&file).to_vec();
    let walks = catalogue.walks(&file).filter(|_| !picks.is_ruin);
    let flags = |picked: Option<i64>| {
        let Some(own) = walks else { return 0 };
        let sequence = picked.or(starts);
        let play = Play { sequence, preferred: names.preferred(), ..Play::default() };
        let plays = sequences.playing(&play).and_then(|own| own.sequence);
        let read = Program::open(&game.exe()).ok().and_then(|exe| own.flags(plays, &exe));
        read.unwrap_or_else(|| {
            say("NOT FOUND: when a sail blows by itself or is taken in, in the exe");
            0
        })
    };
    let before = picks.before.map(flags);
    let flags = flags(picks.sequence);
    // It is another sequence that asks for other sails than the one before.
    let turns = match game.which {
        Which::Anno1800 => walks
            .filter(|_| before.is_some_and(|own| own != flags))
            .map(|own| Turns::After(own.shortens as f64 / 1000.0)),
        Which::Anno117 => {
            let before = picks.before.map(|own| own.or(starts));
            before.filter(|own| *own != picks.sequence.or(starts)).map(Turns::From)
        }
    };
    let template = catalogue.template_of(&file);
    let preview =
        crate::plays::PreviewGroup::noria(game, &file, template, &root).unwrap_or_else(|why| {
            say(&why);
            Vec::new()
        });
    let mut picks = picks;
    let requested = picks.preview;
    picks.preview = 0;
    for group in &preview {
        let selected = group.choices.iter().filter(|item| item.0 & requested != 0);
        let bits = selected.fold(0, |mask, item| mask | item.0);
        picks.preview = group.select(picks.preview, bits);
    }
    Opening {
        portrait: template == Some("Portrait"),
        preview,
        assets,
        starts,
        flags,
        turns,
        people,
        mounts,
        lives: HashMap::new(),
        goes: Vec::new(),
        land: None,
        ships,
        are_troops,
        limits,
        picks,
        names,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_not_in_the_list_has_the_name_of_its_asset() {
        let own = Catalogue::default();
        let texts = |own: Vec<Choice>| own.into_iter().map(|own| own.text).collect::<Vec<_>>();
        let named = [(7, Some("Troop".to_owned())), (8, None)];
        assert_eq!(texts(choices(&named, &own)), ["Troop (7)", "Ship (8)"]);
        assert_eq!(texts(choices(&[7, 8], &own)), ["Ship (7)", "Ship (8)"]);
        assert!(choices(&named[..1], &own).is_empty());
    }

    /// Anno 117: a soldier alone or in a troop. Anno 1800: only what shares a hull, as before.
    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn a_soldier_can_stand_in_his_troop() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let all = Catalogue::read(&game).unwrap();
            let own = Mounts::read(&game).unwrap();
            let files = || all.things.iter().flat_map(|own| &own.files);
            let more = files().filter(|own_file| own.choices(own_file) != own.ships.of(own_file));
            let more: std::collections::BTreeSet<_> = more.collect();
            println!("{:?}: {} files that can be a troop", game.which, more.len());
            assert_eq!(more.is_empty(), game.which == Which::Anno1800);
            // Ships stay ships, in both games.
            let is_ship = |file: &&String| match game.which {
                Which::Anno1800 => file.contains("/vehicle"),
                Which::Anno117 => own.ships.of(file).len() > 1,
            };
            let ships: Vec<_> = files().filter(is_ship).collect();
            assert!(!ships.is_empty());
            for file in ships.iter().take(20) {
                assert!(!opening(file, &game, &all).are_troops, "{file}");
            }
            println!("{:?}: {} ships and vehicles", game.which, ships.len());
            for file in more {
                let alone = opening(file, &game, &all);
                assert!(alone.are_troops, "{file}");
                let texts: Vec<_> = alone.ships.iter().map(|own| &own.text).collect();
                println!("  {file}: {texts:?}");
                assert!(texts.len() < 2 || texts.iter().all(|own| !own.starts_with("Ship (")));
                let Some(troop) = alone.ships.get(1) else { continue };
                let picks = Picks { ship: Some(troop.id), ..Picks::default() };
                assert!(picked(file, &game, &all, picks).mounts.len() > alone.mounts.len());
            }
        }
    }

    /// The .fc of Anno 1800's firework platform scales its people by 0.5; how much the game's table
    /// of sizes makes that near and far is `unit_scale`.
    #[test]
    #[ignore = "needs the installed Anno 1800: ANNO_1800"]
    fn people_are_as_large_as_their_order_says() {
        use anno_files::parts::{Around, Wish, whole};
        let game = Game::open(std::env::var("ANNO_1800").unwrap().as_ref()).unwrap();
        let all = Catalogue::read(&game).unwrap();
        let cfg =
            "data/jp/graphics/buildings/ornamental/firework_platforms/firework_platform_01.cfg";
        let own = opening(cfg, &game, &all);
        let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: &|| 0 };
        let around = Around { people: own.people.as_deref(), ..Around::default() };
        let found = whole(cfg, &around, &wish, &game);
        assert!(!found.people.is_empty());
        for one in &found.people {
            let scale = one.actor.timeline.place(5.0).scale;
            let part = &found.all[one.parts.start];
            let mesh = anno_files::rdm::read(&game.bytes(&part.mesh).unwrap(), false).unwrap();
            let heights = mesh.meshes.iter().flat_map(|own| &own.positions).map(|own| own[1]);
            let high = heights.fold(f32::MIN, f32::max);
            println!("PEOPLE {:?} {scale:?}, {high:.3} high in {}", one.actor.cfg, part.mesh);
            assert_eq!(scale, [0.5; 3]);
        }
    }
}
