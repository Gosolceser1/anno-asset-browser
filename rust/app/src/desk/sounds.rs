//! The menu "Sound": the sounds that an object makes in its game, played with the picture (app/viewer_sound.py).
//!
//! What goes on while it is there has one player, and what comes with a sequence another, which follows the second of
//! the picture. Some go by the region and the time of day: when that is another, they are read again and start anew. The
//! games change them while they play; here the clock only jumps, by the menu, so that is a choice of the viewer.
//! They are off until the user turns them on. A thread of their own reads and plays them.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use anno_files::clock::Period;
use anno_sound::around::Around;
use anno_sound::cues::{Clock, CueFeed};
use anno_sound::ear::Stands;
use anno_sound::happens::{Happens, Told as Shot, What, Whose};
use anno_sound::library::{Asked, Event, Library, Set};
use anno_sound::mixer::Mixer;
use anno_sound::player::Player;
use anno_sound::slowed::Runs;

use super::Reporter;
use super::does::Does;
use super::popup::Line;
use crate::sounding::{Flying, lasting, shots};
use crate::{heard, journal, tour};

/// Decibels, from the quietest to the loudest. The viewer's choice.
const LEVELS: [f64; 8] = [-12.0, -6.0, 0.0, 6.0, 12.0, 24.0, 36.0, 48.0];
const USUAL: usize = 2;
const NOTE_LETTERS: usize = 60;
const TICK: Duration = Duration::from_millis(50); // how often the picture is looked at
/// The airship of a show is silent when it was not told for so long.
const LEFT: Duration = Duration::from_millis(300);
/// The output of a show is given back so long after its last sound.
const QUIET: Duration = Duration::from_secs(20);
const TRIED: Duration = Duration::from_millis(1500); // until then an output that fails has told it

/// The line under More > Inspect.
const RARE: &str = "Sounds of what does not happen here";

/// The lists that are heard when one does it: in the build mode (`acts`), at the end of a plan,
/// and where a building comes down. The names of Anno 1800, then those of Anno 117.
const DONE: [&str; 25] = [
    "constructionsounds/buildfailed",
    "constructionsounds/buildmovestart",
    "constructionsounds/buildmovesuccess",
    "constructionsounds/buildmoveend",
    "constructionstreetsounds/buildaddwaypoint",
    "constructionstreetsounds/buildcancelwaypoint",
    "selectionsounds",
    "constructionsounds/bld_buildfail",
    "constructionsounds/bld_movestart",
    "constructionsounds/bld_rotate",
    "constructionsounds/bld_cancel",
    "constructionstreetsounds/bld_streetwaypointadd",
    "obj_select",
    "constructionsounds/buildsuccessful",
    "constructionsounds/buildupgrade",
    "destroysounds",
    "buildingruined",
    "constructionsounds/bld_build",
    "constructionsounds/bld_upgrade",
    "obj_destroyorkill",
    "obj_selfdestroy",
    "obj_ruinedowned",
    "obj_ruinedbycombat",
    "buildingrepaired",
    "obj_repaired",
];
/// What belongs to an event that this program does not have: another player builds, a house is ill.
/// And what `acts::Act::what` has no proof for: such a list goes to `DONE` when it does.
const EVENTS: [&str; 5] = [
    "constructionsounds/",
    "constructionstreetsounds/",
    "multiplayerbuildingsounds/",
    "incidentsounds/",
    "obj_",
];

/// Where the line stands that plays such a list once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Heads {
    /// Nowhere: one hears it by doing it.
    Nowhere,
    /// In the menu Sound.
    Stays,
    Rare,
}

impl Heads {
    fn of(list: &str) -> Self {
        let list = list.to_lowercase();
        match &list[..] {
            own if DONE.contains(&own) => Self::Nowhere,
            own if EVENTS.iter().any(|event| own.starts_with(event)) => Self::Rare,
            _ => Self::Stays,
        }
    }
}

/// The object in the picture.
#[derive(Clone)]
pub struct Heard {
    /// Of its game.
    pub folder: PathBuf,
    pub asked: Arc<Vec<Asked>>,
    /// As `Plays::region`.
    pub region: Option<String>,
}

pub enum Order {
    /// None: none that has sounds.
    Object(Option<Heard>),
    Sounds(bool),
    Level(usize),
    Rests(bool),
    /// Something else is where the picture would be.
    Hidden(bool),
    /// Play that list once.
    Once(String),
    /// The game in that folder was read anew: perhaps with voices of another language.
    Anew(PathBuf),
}

/// What the menu shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Told {
    Status(String),
    /// The lists that no sequence plays.
    Extras(Vec<String>),
    /// The level that suits the game.
    Suits(usize),
}

pub struct Sounds {
    is_on: Cell<bool>,
    level: Cell<usize>,
    status: RefCell<String>,
    extras: RefCell<Vec<String>>,
    is_hidden: Cell<bool>,
    orders: Sender<Order>,
}

fn factor(level: usize) -> f64 {
    10_f64.powf(LEVELS[level] / 20.0)
}

fn level_name(level: usize) -> String {
    let end = match level {
        0 => " (quietest)",
        own if own + 1 == LEVELS.len() => " (loudest)",
        _ => "",
    };
    format!("{}{end}", level + 1)
}

fn shortened(text: &str) -> String {
    if text.chars().count() <= NOTE_LETTERS {
        return text.into();
    }
    let own: String = text.chars().take(NOTE_LETTERS - 1).collect();
    format!("{}…", own.trim_end_matches([' ', ',']))
}

impl Sounds {
    pub fn new(orders: Sender<Order>) -> Self {
        Self {
            is_on: Cell::new(false),
            level: Cell::new(USUAL),
            status: RefCell::new("Looking for sounds…".into()),
            extras: RefCell::default(),
            is_hidden: Cell::new(false),
            orders,
        }
    }

    pub fn tell(&self, own: Order) {
        // The thread is there as long as the window.
        let _ = self.orders.send(own);
    }

    pub fn hears(&self, own: Told) {
        match own {
            Told::Status(own) => _ = self.status.replace(own),
            Told::Extras(own) => _ = self.extras.replace(own),
            Told::Suits(own) => self.level.set(own),
        }
    }

    /// Another object is in the picture.
    pub fn shows(&self, own: Option<Heard>) {
        self.extras.take();
        self.status.replace(match &own {
            Some(_) => "They load when you turn them on".into(),
            None => "No sounds".into(),
        });
        self.tell(Order::Object(own));
    }

    pub fn hides(&self, own: bool) {
        if self.is_hidden.replace(own) != own {
            self.tell(Order::Hidden(own));
        }
    }

    pub fn turns(&self) {
        self.is_on.set(!self.is_on.get());
        self.tell(Order::Sounds(self.is_on.get()));
    }

    pub fn takes_level(&self, level: usize) {
        self.level.set(level);
        self.tell(Order::Level(level));
    }

    pub fn once(&self, number: usize) {
        let own = self.extras.borrow().get(number).cloned();
        own.into_iter().for_each(|own| self.tell(Order::Once(own)));
    }

    pub fn lines(&self) -> Vec<Line> {
        let level = |own| Line::choice(level_name(own), own == self.level.get(), Does::Volume(own));
        let mut lines = vec![
            Line::switch("Play sounds", "", self.is_on.get(), Does::Sounds),
            Line::Inside("Volume".into(), (0..LEVELS.len()).map(level).collect()),
        ];
        let extras = self.once_lines(Heads::Stays);
        if !extras.is_empty() {
            lines.push(Line::Inside("Play once".into(), extras));
        }
        lines.push(Line::Rule);
        lines.push(Line::new(shortened(&self.status.borrow()), "", Does::NotNow));
        lines
    }

    /// Those that nothing in this program plays, for More > Inspect.
    pub fn rare(&self) -> Line {
        let lines = self.once_lines(Heads::Rare);
        match lines.is_empty() {
            true => Line::new(RARE, "", Does::NotNow),
            false => Line::Inside(RARE.into(), lines),
        }
    }

    fn once_lines(&self, heads: Heads) -> Vec<Line> {
        let extras = self.extras.borrow();
        let own = extras.iter().enumerate().filter(|own| Heads::of(own.1) == heads);
        own.map(|(number, own)| Line::new(own, "", Does::Once(number))).collect()
    }

    pub fn status(&self) -> String {
        self.status.borrow().clone()
    }
}

/// What the shows play. Their sounds are the weapons' own, not the building's.
#[derive(Default)]
struct Shows {
    /// Read already, each once.
    known: HashMap<(Whose, What), Vec<Event>>,
    plays: Option<(Player, Sender<Shot>)>,
    last: Option<Instant>,
    beside: Vec<GoesOn>,
    flying: Flying,
    /// How the time of the show runs.
    runs: Runs,
}

/// What goes on for a while: whose it is, where it is, and when it was told last.
struct GoesOn {
    of: (Option<Whose>, What),
    plays: Player,
    place: Stands,
    when: Instant,
}

/// The thread's side.
struct Band<'a> {
    reporter: &'a Reporter,
    /// The game that was read last.
    library: Option<(PathBuf, Arc<Library>)>,
    object: Option<Heard>,
    is_on: bool,
    rests: bool,
    is_hidden: bool,
    /// None: the user has not chosen one.
    level: Option<usize>,
    suits: usize,
    /// It was read for the object.
    is_read: bool,
    /// For that time of day.
    period: Option<Period>,
    ambience: Option<Player>,
    cues: Option<(Player, Arc<Clock>)>,
    once: Option<Player>,
    shows: Shows,
    /// When to look whether the output works.
    looks: Option<Instant>,
}

/// Read and play what is asked for until the window is gone.
pub fn plays(orders: &Receiver<Order>, reporter: &Reporter) {
    let mut band = Band {
        reporter,
        library: None,
        object: None,
        is_on: false,
        rests: false,
        is_hidden: false,
        level: None,
        suits: USUAL,
        is_read: false,
        period: None,
        ambience: None,
        cues: None,
        once: None,
        shows: Shows::default(),
        looks: None,
    };
    loop {
        let first = if band.is_busy() {
            orders.recv_timeout(TICK)
        } else {
            orders.recv().map_err(|_| RecvTimeoutError::Disconnected)
        };
        match first {
            Ok(first) => {
                band.does(first);
                orders.try_iter().for_each(|own| band.does(own));
                band.reads();
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        band.turns();
        band.follows();
        band.shows();
    }
}

impl Band<'_> {
    fn tells(&self, own: Told) {
        self.reporter.hears_sounds(own);
    }

    fn says(&self, own: impl Into<String>) {
        self.tells(Told::Status(own.into()));
    }

    fn is_busy(&self) -> bool {
        let waits = self.is_on && self.object.is_some(); // for another time of day
        waits || self.ambience.is_some() || self.cues.is_some() || self.once.is_some()
    }

    fn does(&mut self, order: Order) {
        match order {
            Order::Object(own) => {
                (self.ambience, self.cues, self.once) = (None, None, None);
                self.shows = Shows::default(); // the next one can be of the other game
                (self.object, self.is_read, self.looks) = (own, false, None);
                self.rests = false;
            }
            Order::Sounds(own) => {
                self.is_on = own;
                heard::listens(own);
                if !own {
                    // Nobody looks at them while it is off.
                    (self.shows.plays, self.shows.beside) = (None, Vec::new());
                }
            }
            Order::Level(own) => self.level = Some(own),
            Order::Rests(own) => self.rests = own,
            Order::Hidden(own) => self.is_hidden = own,
            Order::Once(list) => self.plays_once(&list),
            Order::Anew(folder) => self.forgets(&folder),
        }
    }

    /// What was read of the game in that *folder* is out of date; what plays of it begins anew.
    fn forgets(&mut self, folder: &PathBuf) {
        if self.library.take_if(|own| own.0 == *folder).is_some() {
            (self.ambience, self.cues, self.once) = (None, None, None);
            (self.shows, self.is_read) = (Shows::default(), false);
        }
    }

    fn plays_once(&mut self, list: &str) {
        let (Some((_, library)), Some(own)) = (&self.library, &self.object) else { return };
        let [asked] = &own.asked[..] else { return };
        let found = library.extra(asked, list, &self.around(own));
        library.problems().iter().for_each(|own| journal::notes(&format!("sound: {own}")));
        if found.is_empty() {
            return self.says(format!("{list}: nothing to play"));
        }
        let own = Player::new(Mixer::new(found, library.ears()), self.volume());
        own.runs(true);
        self.once = Some(own);
    }

    /// The sounds of an asset for that; None: the first one of the building in the picture.
    fn finds(
        &mut self,
        library: &Library,
        own: &Heard,
        whose: Option<Whose>,
        what: What,
    ) -> &[Event] {
        let house = || Whose::File(own.asked.first().map_or(String::new(), |own| own.cfg.clone()));
        let (whose, around) = (whose.unwrap_or_else(house), self.around(own));
        self.shows.known.entry((whose, what)).or_insert_with_key(|(whose, what)| {
            let found = library.happens(whose, *what, &around);
            let names: Vec<&str> = found.iter().map(|own| &own.name[..]).collect();
            journal::notes(&format!("sound: {what:?} of {whose:?}: {}", names.join(", ")));
            found
        })
    }

    /// Play what a show tells.
    fn shows(&mut self) {
        let told = heard::noises();
        let library = self.library.as_ref().map(|own| own.1.clone());
        let (Some(library), Some(own)) = (library, self.object.clone()) else { return };
        let is_heard = self.is_on && !self.rests && !self.is_hidden;
        if let Some((gone, began)) = told.runs {
            self.shows.runs.sets(gone.map(|own| (own, began)));
        }
        let volume = self.volume();
        let has_any = !told.needs.is_empty() || !told.told.is_empty();
        if is_heard && has_any {
            self.shows.last = Some(Instant::now());
            if self.shows.plays.is_none() {
                let (feed, tells) = Happens::new(library.ears(), &self.shows.runs);
                self.shows.plays = Some((Player::new(feed, volume), tells));
            }
        }
        if let Some((_, tells)) = self.shows.plays.as_ref().filter(|_| told.is_over) {
            _ = tells.send(Shot::Over);
        }
        for (whose, what) in told.needs {
            self.finds(&library, &own, whose, what);
        }
        for noise in told.told.into_iter().filter(|_| is_heard) {
            let found = self.finds(&library, &own, noise.whose.clone(), noise.what);
            let found = found.to_vec();
            let shots = shots(&library, &found, &noise, &mut self.shows.flying);
            let Some((_, tells)) = &self.shows.plays else { continue };
            // The player is there as long as its sender.
            shots.into_iter().for_each(|own| _ = tells.send(own));
        }
        self.shows.flying.moves(&told.flying);
        if self.shows.last.is_some_and(|own| own.elapsed() > QUIET) {
            (self.shows.plays, self.shows.last) = (None, None);
        }
        if let Some((own, _)) = &self.shows.plays {
            own.set_volume(volume);
            own.runs(is_heard);
        }
        self.goes_on(told.beside, &library, &own, is_heard);
    }

    /// The airship of a show, its storm or the ground that shakes, as loud as each is told.
    fn goes_on(
        &mut self,
        told: Vec<heard::Beside>,
        library: &Arc<Library>,
        own: &Heard,
        runs: bool,
    ) {
        // It is told with every picture; without one for a while it is over.
        self.shows.beside.retain(|own| own.when.elapsed() <= LEFT);
        for told in told {
            let is_it = |own: &GoesOn| (&own.of.0, own.of.1) == told.of();
            if !self.shows.beside.iter().any(is_it) {
                let place = Stands::from(told.place);
                let found = self.finds(library, own, told.whose.clone(), told.what);
                // Not every object has a sound for it.
                let found = found.to_vec();
                let runs = &self.shows.runs;
                let Some(plays) = lasting(library, &found, &place, runs) else { continue };
                let (of, plays) = ((told.whose.clone(), told.what), Player::new(plays, 0.0));
                self.shows.beside.push(GoesOn { of, plays, place, when: told.when });
            }
            let volume = self.volume() * told.loud;
            if let Some(own) = self.shows.beside.iter_mut().find(|own| is_it(own)) {
                own.place.moves(told.place);
                own.when = told.when;
                own.plays.set_volume(volume);
                own.plays.runs(runs);
            }
        }
    }

    /// Where and when *own* is in the picture.
    fn around(&self, own: &Heard) -> Around {
        Around { region: own.region.clone(), period: self.period }
    }

    /// It has become another time of day: what goes by that is read again.
    fn turns(&mut self) {
        let period = heard::now().and_then(|own| own.period);
        if self.is_read && self.is_on && period != self.period {
            (self.ambience, self.cues, self.is_read) = (None, None, false);
            self.reads();
        }
    }

    fn volume(&self) -> f64 {
        // A tour plays them too, but nobody shall hear it.
        if tour::is_on() { 0.0 } else { factor(self.level.unwrap_or(self.suits)) }
    }

    fn library(&mut self, folder: &PathBuf) -> Result<Arc<Library>, String> {
        if let Some((_, own)) = self.library.as_ref().filter(|own| own.0 == *folder) {
            return Ok(own.clone());
        }
        self.library = None; // the banks of one game are enough
        let own = Arc::new(Library::open(folder)?);
        self.library = Some((folder.clone(), own.clone()));
        Ok(own)
    }

    /// Read what the object plays, once, and only when it is to be heard.
    fn reads(&mut self) {
        let Some(own) = self.object.clone().filter(|_| self.is_on && !self.is_read) else { return };
        self.is_read = true;
        self.period = heard::now().and_then(|own| own.period);
        self.says("Loading sounds…");
        let begins = Instant::now();
        let library = match self.library(&own.folder) {
            Ok(own) => own,
            Err(why) => return self.says(format!("No sound: {why}")),
        };
        let set = library.sets(&own.asked, &self.around(&own));
        let took = begins.elapsed().as_millis();
        let problems = library.problems();
        let notes = set.notes.iter().chain(&problems);
        notes.for_each(|own| journal::notes(&format!("sound: {own}")));
        self.tells(Told::Extras(set.extras.clone()));
        if set.is_empty() {
            let why = set.notes.first().map_or(String::new(), |own| format!(": {own}"));
            return self.says(format!("Nothing to play{why}"));
        }
        let far = |own: &usize| (LEVELS[*own] - library.gain()).abs();
        let suits = (0..LEVELS.len()).min_by(|one, two| far(one).total_cmp(&far(two)));
        self.suits = suits.unwrap_or(USUAL);
        if self.level.is_none() {
            self.tells(Told::Suits(self.suits));
        }
        // Its sounds are to begin as loud as the camera hears them.
        heard::now().and_then(|own| own.view).into_iter().for_each(|own| library.looks(own));
        let names: Vec<&str> = set.names.iter().map(|own| own.0.as_str()).collect();
        let end = if names.len() == 1 { "" } else { "s" };
        let status = format!("{} sound{end}: {}", names.len(), names.join(", "));
        let (loops, cues) = (set.ambient.len(), set.cues.len());
        journal::notes(&format!("{status} ({loops} go on, {cues} cues, {took} ms)"));
        self.begins(set, &library);
        self.says(status);
    }

    fn begins(&mut self, set: Set, library: &Library) {
        let volume = self.volume();
        if !set.ambient.is_empty() {
            let own = Mixer::new(set.ambient, library.ears());
            self.ambience = Some(Player::new(own, volume));
        }
        if !set.cues.is_empty() && !set.events.is_empty() {
            let clock = Arc::new(Clock::default());
            let feed = CueFeed::new(set.cues, set.events, clock.clone(), library.ears());
            self.cues = Some((Player::new(feed, volume), clock));
        }
        self.looks = Some(Instant::now() + TRIED);
    }

    /// Be as loud, and where, as the picture is now.
    fn follows(&mut self) {
        let is_heard = self.is_on && !self.rests && !self.is_hidden;
        let now = heard::now();
        let view = now.as_ref().and_then(|own| own.view);
        if let (Some((_, own)), Some(view)) = (&self.library, view) {
            own.looks(view);
        }
        let share = now.as_ref().map_or(1.0, |own| own.works);
        let volume = self.volume();
        if let Some(own) = &self.ambience {
            own.set_volume(volume * share);
            own.runs(is_heard);
        }
        if let Some((own, clock)) = &self.cues {
            own.set_volume(volume * share);
            if let Some(now) = &now {
                let since = now.when.elapsed().as_secs_f64();
                clock.shows(now.seconds + since * now.pace, now.pace, now.homes.clone());
                clock.hides(now.unseen.clone());
            }
            own.runs(is_heard && now.is_some_and(|own| own.pace > 0.0));
        }
        if self.once.as_ref().is_some_and(Player::is_over) {
            self.once = None;
        }
        if is_heard && self.looks.is_some_and(|own| Instant::now() >= own) {
            self.looks = None;
            let all = self.ambience.iter().chain(self.cues.iter().map(|own| &own.0));
            if let Some(why) = all.map(Player::error).find(|own| !own.is_empty()) {
                self.says(format!("The sound output failed: {why}"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_levels_have_the_names_of_the_menu() {
        assert_eq!([0, 1, 7].map(level_name), ["1 (quietest)", "2", "8 (loudest)"]);
        assert_eq!(factor(USUAL), 1.0);
        assert!((factor(3) - 1.995).abs() < 0.001);
    }

    #[test]
    fn a_sound_of_an_action_is_in_no_menu() {
        let own = Sounds::new(std::sync::mpsc::channel().0);
        assert!(matches!(own.rare(), Line::Does { does: Does::NotNow, .. }));
        let all = [
            "ConstructionSounds/BLD_MoveSuccess",
            "IncidentSounds/InfectedFire",
            "ProductionSounds/UI",
            "ConstructionSounds/BLD_Copy",
            "MultiplayerBuildingSounds/BLD_MP_Destroy",
            "OBJ_Repaired",
            "ConstructionSounds/BLD_Build",
        ];
        own.hears(Told::Extras(all.map(String::from).to_vec()));
        // Each line still plays its own list.
        let plays = |all: &[Line]| -> Vec<usize> {
            let number = |own: &Line| match own {
                Line::Does { does: Does::Once(number), .. } => Some(*number),
                _ => None,
            };
            all.iter().filter_map(number).collect()
        };
        assert_eq!(plays(&own.once_lines(Heads::Stays)), [2]);
        let Line::Inside(_, rare) = own.rare() else { panic!("no line leads to them") };
        assert_eq!(plays(&rare), [0, 1, 3, 4]);
    }

    #[test]
    fn a_long_note_is_cut() {
        assert_eq!(shortened("2 sounds: a, b"), "2 sounds: a, b");
        let long = format!("{}, b, c", "a".repeat(58));
        assert_eq!(shortened(&long), format!("{}…", "a".repeat(58)));
    }
}
