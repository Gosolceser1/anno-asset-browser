//! All sounds of a game that is open, and those of one object.
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use anno_files::cfg::Node;
use anno_files::game::{Game, Which};
use anno_files::program::Program;
use anno_files::sequence::{Play, Script, Sequence, Sequences};

use crate::around::{Around, Situation};
use crate::bank::{Bank, Source};
use crate::books;
use crate::chance::Engine;
use crate::clip::Clip;
use crate::cues::{self, Acting, Cue};
use crate::curves::Values;
use crate::ear::{Ears, Hearing, Stands, View};
use crate::happens::{What, Whose};
use crate::media::Sound;
use crate::mixer::Makes;
use crate::rules::{Playing, Rules, Shows};
use crate::rules_117;
use crate::rules_1800;
use crate::timeline::{Owner, Timeline};
use crate::tree::{self, Item, Playback, Rule};

/// Decoded sounds that are kept. The viewer's choice: a building of many layers plays about 85 in two minutes.
const KEPT: usize = 128;

type Clips = Vec<((u32, u8), Clip)>;

pub struct Library {
    game: Arc<Game>,
    rules: Box<dyn Rules>,
    engine: Option<Arc<Engine>>,
    /// None: how a sound follows the camera was not found.
    hearing: Option<Arc<Hearing>>,
    /// The numbers of the values that do.
    live: Vec<u32>,
    books: OnceLock<Option<books::Library>>,
    /// The one that was used last at the end.
    clips: Mutex<Clips>,
    /// What went wrong and was not told yet.
    problems: Mutex<Vec<String>>,
}

/// A sound asset that can be played.
#[derive(Clone)]
pub struct Event {
    pub name: String,
    pub is_looped: bool,
    pub voices: usize,
    playback: Arc<Playback>,
    banks: Arc<Vec<Arc<Bank>>>,
}

/// Somebody at an object.
#[derive(Clone, Debug)]
pub struct Somebody {
    pub cfg: String,
    /// What they play one after the other.
    pub script: Script,
    /// Their number, for the clock.
    pub who: usize,
}

/// So many objects of a scene are heard. A choice of the viewer, no rule of the games.
const OF_SCENE: usize = 4;

/// What of an object is on show.
#[derive(Clone, Debug, Default)]
pub struct Asked {
    pub cfg: String,
    /// Where it stands in the picture.
    pub place: [f64; 3],
    /// The files of its own moving parts, without those of people.
    pub files: Vec<String>,
    /// What the object plays.
    pub play: Play,
    pub people: Vec<Somebody>,
}

/// The sounds of an object.
#[derive(Default)]
pub struct Set {
    /// What plays from the start.
    pub ambient: Vec<Timeline>,
    /// Each with whether it sounds until it is stopped.
    pub cues: Vec<(Cue, bool)>,
    pub events: HashMap<(i64, String), Makes>,
    /// The names of the sounds, and the list of each; "": a sequence begins it.
    pub names: Vec<(String, String)>,
    pub values: Values,
    pub notes: Vec<String>,
    /// The lists that wait for something to happen.
    pub extras: Vec<String>,
}

impl Set {
    /// Play *other* with it. What waits for something to happen is that of a single object.
    fn takes(&mut self, other: Self) {
        self.ambient.extend(other.ambient);
        self.cues.extend(other.cues);
        self.events.extend(other.events);
        self.names.extend(other.names);
        self.notes.extend(other.notes);
    }

    pub fn is_empty(&self) -> bool {
        let plays = |own: &(Cue, bool)| self.events.contains_key(&(own.0.guid, own.0.cfg.clone()));
        self.ambient.is_empty() && !self.cues.iter().any(plays)
    }
}

fn has_chance(all: &[Item]) -> bool {
    all.iter().any(Item::draws)
}

impl Library {
    pub fn open(folder: &Path) -> Result<Self, String> {
        let game = Arc::new(Game::open(folder)?);
        let rules: Box<dyn Rules> = match game.which {
            Which::Anno1800 => Box::new(rules_1800::Sounds::read(game.clone())?),
            Which::Anno117 => Box::new(rules_117::Sounds::read(&game)?),
        };
        let engine = rules.numbers().map(|own| Arc::new(Engine::new(own)));
        let hearing = rules.hearing().map(Arc::new);
        let live = hearing.as_ref().map_or(vec![], |own| own.numbers());
        let problems = Mutex::new(rules.notes());
        let (books, clips) = (OnceLock::new(), Mutex::default());
        Ok(Self { game, rules, engine, hearing, live, books, clips, problems })
    }

    /// The camera of the picture is there now.
    pub fn looks(&self, view: View) {
        self.hearing.iter().for_each(|own| own.looks(view));
    }

    /// What a mixer needs so that its sounds follow the camera.
    pub fn ears(&self) -> Ears {
        let mut own = Ears::new(self.hearing.clone(), self.rules.filters());
        (own.sides, own.cones) = (self.rules.sides(), self.rules.cones());
        own
    }

    pub fn rules(&self) -> &dyn Rules {
        &*self.rules
    }

    /// How much louder its sounds are heard, in decibels.
    pub fn gain(&self) -> f64 {
        self.rules.gain()
    }

    /// What went wrong since the last call.
    pub fn problems(&self) -> Vec<String> {
        std::mem::take(&mut self.problems.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn tells(&self, why: String) {
        let mut all = self.problems.lock().unwrap_or_else(PoisonError::into_inner);
        if !all.contains(&why) {
            all.push(why);
        }
    }

    fn books(&self) -> Result<&books::Library, String> {
        let find = || books::Library::find(&Program::open(&self.game.exe()).ok()?);
        self.books.get_or_init(find).as_ref().ok_or("NOT FOUND: the codebooks in the exe".into())
    }

    /// Any sound file of the game.
    pub fn sound(&self, file: &[u8]) -> Result<Sound, String> {
        Sound::read(file, self.books()?)
    }

    fn read(&self, own: &Source, banks: &[Arc<Bank>]) -> Result<Clip, String> {
        let decode = |file: &[u8]| self.sound(file).map(|own| Clip::of(&own));
        if own.stream == 0
            && let Some(file) = banks.iter().rev().find_map(|bank| bank.media(own.media))
        {
            return decode(file);
        }
        let file = self.rules.file(own).ok_or("it is not in its bank")?;
        decode(&self.game.bytes(&file)?)
    }

    fn clip(&self, own: &Source, banks: &[Arc<Bank>]) -> Option<Clip> {
        if let Some(seconds) = own.silence {
            return Some(Clip::silence(seconds));
        }
        let key = (own.media, own.stream);
        let kept = || self.clips.lock().unwrap_or_else(PoisonError::into_inner);
        let mut all = kept();
        if let Some(at) = all.iter().position(|own| own.0 == key) {
            let own = all.remove(at);
            all.push(own.clone());
            return Some(own.1);
        }
        drop(all); // others can go on while this one is decoded
        let read = self.read(own, banks);
        let clip =
            read.map_err(|why| self.tells(format!("the sound {}: {why}", own.media))).ok()?;
        let mut all = kept();
        all.push((key, clip.clone()));
        if all.len() > KEPT {
            all.remove(0);
        }
        Some(clip)
    }

    /// What the game tells the sounds of an object with those *values* there and then.
    fn told(&self, values: &Values, around: &Around) -> Situation {
        let mut own = Situation { values: values.clone(), ..Situation::default() };
        self.rules.known().into_iter().for_each(|known| known.tells(around, &mut own));
        own
    }

    /// The sound asset *guid* on an object of which the game tells that.
    pub fn event(&self, guid: i64, told: &Situation, notes: &mut Vec<String>) -> Option<Event> {
        let Some(own) = self.rules.index().audio.get(&guid) else {
            notes.push(format!("{guid} is no sound"));
            return None;
        };
        let name = &own.name;
        let banks = self.rules.banks(own.event);
        let banks = banks.map_err(|why| notes.push(format!("{name}: {why}"))).ok()?;
        let all: Vec<&Bank> = banks.iter().map(|own| &**own).collect();
        let Some(unsaid) = self.rules.unsaid() else {
            notes.push(format!("{name}: what the banks leave open is NOT FOUND in the exe, not played"));
            return None;
        };
        let rule = Rule { live: &self.live, falls_back: self.rules.falls_back(), unsaid };
        let playback = tree::playback(&all, own.event, told, rule);
        notes.extend(playback.notes.iter().map(|own| format!("{name}: {own}")));
        let items: Vec<Item> = playback.items.iter().map(|own| own.1.clone()).collect();
        if self.engine.is_none() && has_chance(&items) {
            notes.push(format!("{name}: how it is picked is NOT FOUND in the exe, not played"));
            return None;
        }
        Some(Event {
            name: name.clone(),
            is_looped: own.is_looped,
            voices: items.iter().map(|own| own.voices().len()).sum(),
            playback: Arc::new(playback),
            banks: Arc::new(banks),
        })
    }

    /// The sounds of an asset for something that happens, ready to be played in time.
    pub fn happens(&self, whose: &Whose, what: What, around: &Around) -> Vec<Event> {
        let (index, list) = (self.rules.index(), self.rules.happens(what));
        let has = |guid: &i64| !index.sounds(*guid, list).is_empty();
        let own = match whose {
            Whose::Asset(guid) => Some(*guid),
            Whose::File(cfg) => index.assets_of(&cfg.to_lowercase()).iter().copied().find(has),
        };
        let Some(own) = own else { return Vec::new() };
        let told = self.told(&self.rules.values(own, what), around);
        let mut notes = Vec::new();
        let events = index.sounds(own, list).into_iter().filter_map(|guid| self.event(guid, &told, &mut notes));
        let events: Vec<Event> = events.collect();
        notes.into_iter().for_each(|own| self.tells(own));
        events.iter().for_each(|own| self.warm(own));
        events
    }

    /// What begins that event on the object *owner* at *place*.
    pub fn makes(self: &Arc<Self>, own: &Event, owner: &str, place: impl Into<Stands>) -> Makes {
        let (library, banks) = (self.clone(), own.banks.clone());
        let clips: crate::timeline::Clips = Arc::new(move |own| library.clip(&own.source, &banks));
        let owner = Owner { name: owner.to_owned(), place: place.into(), hearing: self.hearing.clone() };
        let (playback, engine) = (own.playback.clone(), self.engine.clone());
        Arc::new(move |start| {
            Timeline::new(&playback, start, engine.clone(), clips.clone(), owner.clone())
        })
    }

    /// Decode what a sequence is going to begin, as it has to come in time.
    fn warm(&self, own: &Event) {
        for item in &own.playback.items {
            for voice in item.1.voices().into_iter().take(KEPT / 8) {
                self.clip(&voice.source, &own.banks);
            }
        }
    }

    fn sequences(&self, cfg: &str) -> Option<Sequences> {
        let raw = self.game.bytes(cfg).ok()?;
        Some(Sequences::read(&Node::read(&String::from_utf8_lossy(&raw))))
    }

    fn acting(&self, own: &Somebody) -> Acting {
        let sequences = self.sequences(&own.cfg).map_or(Vec::new(), |own| own.all);
        Acting { cfg: own.cfg.clone(), sequences, script: own.script.clone(), who: own.who }
    }

    /// What an object shows that plays *play*, and its sequence.
    pub fn shows(&self, cfg: &str, play: &Play) -> (Shows, Option<Sequence>) {
        let Some(own) = self.sequences(cfg) else { return Default::default() };
        let plays = own.playing(play).and_then(|own| own.sequence);
        let shows =
            Shows { sequence: own.hands(play), owned: own.all.iter().map(|own| own.id).collect() };
        (shows, own.all.into_iter().find(|own| Some(own.id) == plays))
    }

    pub fn playing(&self, cfg: &str, shows: &Shows) -> Playing {
        self.rules.playing(&cfg.to_lowercase(), shows)
    }

    /// The sounds in some lists of an object, each with the list.
    fn of_lists(
        &self,
        cfg: &str,
        lists: &[&str],
        told: &Situation,
        set: &mut Set,
    ) -> Vec<(i64, Event)> {
        let index = self.rules.index();
        let mut found = Vec::new();
        for list in lists {
            for guid in index.sounds_of(&cfg.to_lowercase(), list) {
                let Some(own) = self.event(guid, told, &mut set.notes) else { continue };
                set.names.push((own.name.clone(), index.spelled(list)));
                found.push((guid, own));
            }
        }
        found
    }

    /// Of a scene its first objects, each as it sounds alone. *around*: where and when that is.
    pub fn sets(self: &Arc<Self>, asked: &[Asked], around: &Around) -> Set {
        if let [own] = asked {
            return self.set(own, around);
        }
        let mut all = Set::default();
        asked.iter().take(OF_SCENE).for_each(|own| all.takes(self.set(own, around)));
        let silent = asked.iter().skip(OF_SCENE);
        let told = |own: &Asked| {
            format!("{}: silent (a scene plays the first {OF_SCENE} assets)", own.cfg)
        };
        all.notes.extend(silent.map(told));
        all
    }

    pub fn set(self: &Arc<Self>, asked: &Asked, around: &Around) -> Set {
        let mut set = Set::default();
        let (cfg, place) = (&asked.cfg[..], asked.place);
        let (shows, sequence) = self.shows(cfg, &asked.play);
        let playing = self.playing(cfg, &shows);
        let told = self.told(&playing.values, around);
        let loops = self.of_lists(cfg, &playing.loops, &told, &mut set);
        let once = self.of_lists(cfg, &playing.once, &told, &mut set);
        set.ambient = loops.iter().map(|own| self.makes(&own.1, cfg, place)(0.0)).collect();
        let which = self.game.which;
        let mut cues = sequence.as_ref().map_or(vec![], |own| cues::of_sequence(cfg, own, which));
        for file in &asked.files {
            let Some(own) = self.sequences(file) else { continue };
            let plays = match shows.sequence {
                Some(handed) => own.handed(handed, &asked.play),
                None => own.playing(&Play { sequence: None, ..asked.play.clone() }),
            };
            let plays = plays.and_then(|own| own.sequence);
            let plays = own.all.iter().find(|own| Some(own.id) == plays);
            cues.extend(plays.into_iter().flat_map(|own| cues::of_sequence(file, own, which)));
        }
        cues.extend(asked.people.iter().flat_map(|own| cues::of_script(&self.acting(own), which)));
        let begins = |own: &(i64, Event)| Cue::of(cfg, sequence.as_ref(), own.0, 0.0, false);
        cues.extend(once.iter().map(begins));
        let mut events: HashMap<i64, Option<Event>> =
            once.into_iter().map(|(guid, own)| (guid, Some(own))).collect();
        for cue in &cues {
            let own = events.entry(cue.guid).or_insert_with(|| {
                let own = self.event(cue.guid, &told, &mut set.notes)?;
                set.names.push((own.name.clone(), String::new()));
                Some(own)
            });
            let Some(own) = own else { continue };
            let key = (cue.guid, cue.cfg.clone());
            set.events.entry(key).or_insert_with(|| self.makes(own, &cue.cfg, place));
        }
        events.values().flatten().for_each(|own| self.warm(own));
        let is_looped = |cue: &Cue| {
            events.get(&cue.guid).is_some_and(|own| own.as_ref().is_some_and(|own| own.is_looped))
        };
        let is_looped = |cue: Cue| {
            let own = cue.is_looped || is_looped(&cue);
            (cue, own)
        };
        set.cues = cues.into_iter().map(is_looped).collect();
        let played: HashSet<&str> = self.rules.lists().iter().copied().collect();
        let index = self.rules.index();
        let extras = index.lists_of(&cfg.to_lowercase()).into_iter();
        let extras = extras.filter(|own| !played.contains(&own[..]));
        set.extras = extras.map(|own| index.spelled(&own)).collect();
        set.values = playing.values;
        set
    }

    /// The sounds of one of `Set::extras` of that object, once.
    pub fn extra(self: &Arc<Self>, asked: &Asked, list: &str, around: &Around) -> Vec<Timeline> {
        let cfg = &asked.cfg[..];
        let values = self.playing(cfg, &self.shows(cfg, &asked.play).0).values;
        let told = self.told(&values, around);
        let mut set = Set::default();
        let list = list.to_lowercase();
        let found = self.of_lists(cfg, &[&list], &told, &mut set);
        set.notes.into_iter().for_each(|own| self.tells(own));
        found.iter().map(|own| self.makes(&own.1, "", asked.place)(0.0)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curves::{self, Drives};
    use anno_files::clock::{Part, Period};

    /// The middle of each part of the day.
    fn periods() -> [Period; 4] {
        [(Part::Sunrise, 0.5), (Part::Day, 1.0), (Part::Sunset, 0.5), (Part::Night, 0.0)]
            .map(|(part, daylight)| Period { part, progress: 0.5, daylight })
    }

    /// So many metres high the camera is while an object is heard.
    const HEIGHTS: [f64; 7] = [3.0, 10.0, 20.0, 35.0, 60.0, 100.0, 200.0];

    /// It looks at what is at 0 from there: so many metres high, so many away on the ground.
    fn view(high: f64, away: f64) -> View {
        let long = high.hypot(away);
        View { place: [0.0, high, away], ahead: [0.0, -high / long, -away / long] }
    }

    /// ANNO_GAMES: folders of games, `;` between them. The sounds that objects have from the start and that the values
    /// make silent, at rest and at work, and those at work that no camera hears.
    /// What the weapons and buildings of both games have.
    #[test]
    #[ignore = "reads the installed games"]
    fn what_shows_have_to_play() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Library::open(Path::new(folder)).unwrap();
            let is_old = own.game.which == Which::Anno1800;
            let asks: &[(Whose, What)] = &if is_old {
                let file = |own: &str| Whose::File(own.into());
                let bomb = "data/graphics/effects/military/projectiles/projectile_bomb_01.cfg";
                let ship =
                    "data/dlc11/graphics/vehicle/airships/airship_agile_medium/airship_agile_medium_attack.cfg";
                vec![
                    (Whose::Asset(101955), What::Launch),
                    (Whose::Asset(101955), What::Impact),
                    (file(bomb), What::Launch),
                    (file(bomb), What::Impact),
                    (file(bomb), What::Volley),
                    (file(ship), What::Moves),
                ]
            } else {
                vec![
                    (Whose::Asset(26295), What::Launch),
                    (Whose::Asset(26295), What::Impact),
                    (Whose::Asset(149382), What::Launch),
                    (Whose::Asset(149382), What::Impact),
                ]
            };
            for (whose, what) in asks {
                let found = own.happens(whose, *what, &Around::default());
                let names: Vec<_> = found.iter().map(|own| (&own.name, own.is_looped, own.voices)).collect();
                eprintln!("{what:?} of {whose:?}: {names:?}");
                assert!(!names.is_empty() || *what == What::Launch);
            }
            // How many of the objects have a sound for a ruin.
            let index = own.rules().index();
            let all: Vec<&String> = index.shown.keys().filter(|own| own.contains("/buildings/")).collect();
            let list = own.rules().happens(What::Ruined);
            let has = all.iter().filter(|own| !index.sounds_of(own, list).is_empty()).count();
            eprintln!("{list}: {has} of {} buildings; problems {:?}", all.len(), own.problems());
        }
    }

    /// ANNO_GAMES as above. A ship of Anno 1800 that flies tells its speed, and no part of its hum is silent.
    #[test]
    #[ignore = "reads the installed games"]
    fn a_ship_that_flies_tells_its_speed() {
        let folders = std::env::var("ANNO_GAMES").unwrap();
        let own = Library::open(Path::new(folders.split(';').next().unwrap())).unwrap();
        assert!(own.game.which == Which::Anno1800);
        let ship = "data/dlc11/graphics/vehicle/airships/airship_agile_medium/airship_agile_medium_attack.cfg";
        let guid = own.rules().index().assets_of(ship)[0];
        let told = own.rules().values(guid, What::Moves);
        assert!(told.len() == 1 && told.values().all(|speed| *speed > 0.0), "{told:?}");
        assert!(own.rules().values(guid, What::Launch).is_empty());
        let found = own.happens(&Whose::File(ship.into()), What::Moves, &Around::default());
        let voices: Vec<_> = found.iter().map(|own| (&own.name, own.voices)).collect();
        println!("SHIP {guid}: {told:?} {voices:?}, problems {:?}", own.problems());
        assert!(!own.problems().iter().any(|own| own.contains("plays nothing")));
    }

    /// ANNO_GAMES as above. The numbers of the sides stand in the exe, and only Anno 1800 has them so far.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn the_sides_are_in_the_exe() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Library::open(Path::new(folder)).unwrap();
            let wanted = (own.game.which == Which::Anno1800).then(crate::side::tests::numbers);
            let found = own.rules().sides();
            assert_eq!(found.is_some(), wanted.is_some(), "{folder}: {:?}", own.problems());
            let far = found.zip(wanted).map(|(own, wanted)| own.furthest(&wanted));
            assert!(far.is_none_or(|own| own < 1e-6), "{folder}: {found:?}");
        }
    }

    /// ANNO_GAMES as above. Which sounds have a cone, and how much quieter they are for the cameras of `HEIGHTS`, as far
    /// away on the ground as they are high and three times as far.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn what_goes_up_is_quieter_from_beside_it() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Library::open(Path::new(folder)).unwrap();
            let cones = own.rules().cones();
            let far = cones.map(|own| own.furthest(&crate::cone::tests::numbers()));
            let is_1800 = own.game.which == Which::Anno1800;
            assert_eq!(far.map(|own| own < 1e-6), is_1800.then_some(true), "{far:?} {:?}", own.problems());
            let (hearing, index) = (own.hearing.clone().unwrap(), own.rules().index());
            let told = own.told(&Values::new(), &Around::default());
            let mut count: std::collections::BTreeMap<String, (usize, HashSet<i64>, String)> = Default::default();
            let mut all = 0;
            for (&guid, audio) in &index.audio {
                let Some(event) = own.event(guid, &told, &mut Vec::new()) else { continue };
                for voice in event.playback.voices() {
                    all += 1;
                    let Some(cone) = voice.side.cone else { continue };
                    let placing = &voice.side.placing;
                    let name = format!("{cone:?} {:?} by {}", placing.around, placing.by_place);
                    let entry = count.entry(name).or_default();
                    entry.0 += 1;
                    entry.1.insert(guid);
                    entry.2 = audio.name.clone();
                    let Some(numbers) = cones.filter(|_| entry.0 == 1) else { continue };
                    let heard = [1.0, 3.0].map(|far| {
                        HEIGHTS.map(|high| {
                            let way = hearing.ear(&view(high, high * far)).map(|own| -own);
                            let share = numbers.share(&cone, way, [0.0, 1.0, 0.0]);
                            format!("{:.1}", share * cone.outside)
                        })
                    });
                    println!("CONE {cone:?} from {HEIGHTS:?} m: {heard:?} dB");
                }
            }
            println!("SOUNDS {all}, {folder}");
            for (name, (voices, guids, one)) in count {
                println!("GOES {voices} voices, {} sounds, as {one}: {name}", guids.len());
            }
        }
    }

    /// ANNO_GAMES as above. Where the sounds of all objects play.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn where_the_sounds_of_objects_play() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Library::open(Path::new(folder)).unwrap();
            let index = own.rules().index();
            let mut lists: HashMap<i64, HashSet<&str>> = HashMap::new();
            for cfg in index.shown.keys() {
                for list in own.rules().lists() {
                    let found = index.sounds_of(cfg, list);
                    found.into_iter().for_each(|own| {
                        lists.entry(own).or_default().insert(*list);
                    });
                }
            }
            let mut count: std::collections::BTreeMap<String, (usize, HashSet<i64>, String)> = Default::default();
            for (&guid, _) in &lists {
                let own_event = own.event(guid, &own.told(&Values::new(), &Around::default()), &mut Vec::new());
                let Some(event) = own_event else { continue };
                for voice in event.playback.voices() {
                    let side = &voice.side;
                    if let Some(path) = &side.placing.path {
                        let first = path.points.first().map(|own| own.0);
                        let moves = path.points.iter().any(|own| Some(own.0) != first);
                        let spreads = path.spreads.iter().flatten().any(|own| *own != 0.0);
                        // Bit 1: it goes on when its last point is reached (0x144a58a1b).
                        let goes_on = path.points.len() > 2 || path.mode & 2 != 0 && spreads;
                        let is_ours = own.rules().sides().is_some();
                        assert!(!is_ours || !(moves || goes_on), "{guid}: {path:?}");
                        assert!(!is_ours || path.lists.len() == 1, "{guid}: {path:?}");
                    }
                    let path = side.placing.path.as_ref().map(|own| (own.points.clone(), own.mode));
                    let name = format!(
                        "{:?} by {} pan {} fades {} across {} share {:?} width {} focus {} path {}",
                        side.placing.around, side.placing.by_place, side.placing.panning, side.placing.fades,
                        side.across, side.share, side.width.is_some(), side.focus.is_some(),
                        path.map_or("none".into(), |own| format!("{own:?}")[..90.min(format!("{own:?}").len())].to_owned()),
                    );
                    let entry = count.entry(name).or_default();
                    entry.0 += 1;
                    entry.1.insert(guid);
                    entry.2 = index.audio.get(&guid).map_or("", |own| &own.name[..]).to_owned();
                }
            }
            println!("SOUNDS {} of objects, {folder}", lists.len());
            for (name, (voices, guids, one)) in count {
                println!("PLAYS {voices} voices, {} sounds, as {one}: {name}", guids.len());
            }
        }
    }

    #[test]
    #[ignore]
    fn the_sounds_that_are_silent() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Library::open(Path::new(folder)).unwrap();
            // Without the rules nobody works, and all of them rest.
            let lost: Vec<_> = own.problems().into_iter().filter(|own| own.contains("NOT FOUND")).collect();
            assert!(lost.is_empty(), "{folder}: {lost:?}");
            let index = own.rules().index();
            let mut found: HashMap<i64, (usize, Values)> = HashMap::new();
            for cfg in index.shown.keys() {
                let playing = own.playing(cfg, &Shows::default());
                for list in playing.loops {
                    index.sounds_of(cfg, list).into_iter().for_each(|own| {
                        found.entry(own).or_insert((0, playing.values.clone())).0 += 1;
                    });
                }
            }
            let mut all: Vec<_> = found.into_iter().collect();
            all.sort_unstable_by_key(|own| own.0);
            println!("SOUNDS {}", all.len());
            let hearing = own.hearing.clone().unwrap();
            let mut heard = [0; HEIGHTS.len()];
            let mut works_of = Vec::new();
            let own_silence = own.rules().unsaid().unwrap().silent;
            for (guid, (objects, rests)) in all {
                // What is 0 at rest is a percentage.
                let work = |own: (&u32, &f64)| (*own.0, if *own.1 == 0.0 { 100.0 } else { *own.1 });
                let works: Values = rests.iter().map(work).collect();
                let mut notes = Vec::new();
                let [rest, work] = [&rests, &works]
                    .map(|values| own.event(guid, &own.told(values, &Around::default()), &mut notes));
                works_of.push((guid, works));
                let count = |own: &Option<Event>| own.as_ref().map_or(0, |own| own.voices);
                let name = index.audio.get(&guid).map_or("", |own| &own.name[..]);
                let voices = work.as_ref().map_or(vec![], |own| own.playback.voices());
                let hears = HEIGHTS.map(|high| {
                    let values = hearing.values(&view(high, high), [0.0; 3]);
                    voices.iter().any(|own| own.volume + crate::curves::sum(&own.live, Drives::Volume, &values) + crate::curves::sum(&own.live, Drives::Fade, &values) > own_silence / 2.0)
                });
                heard.iter_mut().zip(hears).for_each(|(sum, own)| *sum += usize::from(own));
                let (rest, work) = (count(&rest), count(&work));
                if rest == 0 || work == 0 {
                    println!("SILENT {guid} {name}: {objects} objects, {rest} at rest, {work} at work {notes:?}");
                } else if !hears.contains(&true) {
                    println!("NOWHERE {guid} {name}: {objects} objects, {work} at work {notes:?}");
                    for curve in voices.iter().flat_map(|own| &own.live) {
                        let adds = HEIGHTS.map(|high| {
                            let values = hearing.values(&view(high, high), [0.0; 3]);
                            curves::sum(std::slice::from_ref(curve), curve.drives, &values)
                        });
                        println!("    follows {}: {adds:?} dB", curve.parameter);
                    }
                } else if !hears[..3].contains(&true) {
                    println!("FAR {guid} {name}: {objects} objects, {hears:?}");
                }
            }
            println!("HEARD from {HEIGHTS:?} m: {heard:?}");
            by_place_and_time(&own, &works_of);
        }
    }

    /// How many of those sounds at work are silent in each region and part of the day, and which only there.
    fn by_place_and_time(own: &Library, all: &[(i64, Values)]) {
        let silent = |around: &Around| -> HashSet<i64> {
            let plays = |guid: i64, values: &Values| {
                own.event(guid, &own.told(values, around), &mut Vec::new()).is_some_and(|own| own.voices > 0)
            };
            all.iter().filter(|own| !plays(own.0, &own.1)).map(|own| own.0).collect()
        };
        let always = silent(&Around::default());
        println!("SILENT where nobody tells the place and the time: {}", always.len());
        for region in own.rules().known().unwrap().names() {
            for period in periods() {
                let there = silent(&Around { region: Some(region.clone()), period: Some(period) });
                let mut only: Vec<_> = there.difference(&always).copied().collect();
                only.sort_unstable();
                let more = always.difference(&there).count();
                println!("SILENT {region} {:?}: {}, {more} of the others play, {only:?}", period.part, there.len());
            }
        }
    }

    /// ANNO_GAMES as above. What counts where the banks say nothing stands in the exe of each game.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn what_the_banks_leave_open_is_in_the_exe() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Library::open(Path::new(folder)).unwrap();
            // 127 times what doubling is in decibels, as the exe has it.
            let is_1800 = own.game.which == Which::Anno1800;
            let silent = if is_1800 { -4096.0 } else { -f64::from(127.0 * 6.020_600_3_f32) };
            let wanted = crate::bank::Unsaid { chance: 100.0, loops: 1, silent, share: is_1800.then_some(100.0) };
            assert_eq!(own.rules().unsaid(), Some(wanted), "{folder}: {:?}", own.problems());
        }
    }

    /// ANNO_GAMES as above; ANNO_OBJECTS: so many objects of each, spread over all that sound. What
    /// their filters leave of them so far from the ear: all of it and its high tones, in decibels,
    /// against the same without filters; then the time that both take.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn how_far_sounds_lose_their_high_tones() {
        use crate::filter::tests::{numbers, numbers_117};
        use crate::filter::{Chain, Numbers};
        const SECONDS: usize = 8;
        const BLOCK: usize = 2400;
        const QUIET: f64 = 0.5; // enough room, and still more than the steps of the output
        const FAR: [f64; 3] = [5.0, 50.0, 200.0];
        let count: usize = std::env::var("ANNO_OBJECTS").unwrap().parse().unwrap();
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Arc::new(Library::open(Path::new(folder)).unwrap());
            let found = own.rules().filters().unwrap();
            let wanted = if own.game.which == Which::Anno1800 { numbers() } else { numbers_117() };
            assert_eq!(found, wanted, "{folder}");
            let hearing = own.hearing.clone().unwrap();
            let far = |view: &View| hearing.values(view, [0.0; 3])[&0];
            let views = FAR.map(|wanted| {
                let mut away = wanted;
                for _ in 0..50 {
                    away *= wanted / far(&view(away * 0.6, away * 0.8));
                }
                view(away * 0.6, away * 0.8)
            });
            let mut all: Vec<_> = own.rules().index().shown.keys().cloned().collect();
            all.sort_unstable();
            all.retain(|cfg| {
                let lists = own.playing(cfg, &own.shows(cfg, &Play::default()).0).loops;
                lists.iter().any(|list| !own.rules().index().sounds_of(cfg, list).is_empty())
            });
            let mut took = [0.0; 2];
            for cfg in all.iter().step_by(all.len().div_ceil(count)) {
                let asked = Asked { cfg: cfg.clone(), ..Asked::default() };
                // The levels of all of it and of its tones above about 4 kHz.
                let mut heard = |filters: Option<Numbers>| {
                    own.engine.iter().for_each(|own| own.begins_again());
                    let set = own.set(&asked, &Around::default());
                    let mut ears = own.ears();
                    ears.filters = filters;
                    let mut mixer = crate::mixer::Mixer::new(set.ambient, ears);
                    let begun = std::time::Instant::now();
                    let blocks = SECONDS * crate::clip::RATE as usize / BLOCK;
                    let mut sound = Vec::new();
                    (0..blocks).for_each(|_| sound.extend(mixer.render(BLOCK, QUIET)));
                    took[usize::from(filters.is_some())] += begun.elapsed().as_secs_f64();
                    let mut sound: Vec<_> = sound.iter().map(|own| own.map(f64::from)).collect();
                    let level = |all: &[[f64; 2]]| {
                        let sum: f64 = all.iter().flatten().map(|own| own * own).sum();
                        let middle = (sum / (2 * all.len()) as f64).sqrt();
                        20.0 * (middle / QUIET / f64::from(i16::MAX)).max(1e-6).log10()
                    };
                    let whole = level(&sound);
                    Chain::default().run(&mut sound, &[0.0, 63.5], &found);
                    [whole, level(&sound)]
                };
                let mut told = Vec::new();
                for view in views {
                    own.looks(view);
                    let ([was, high_was], [now, high]) = (heard(None), heard(Some(found)));
                    let more = [now - was, high - high_was];
                    told.push(format!("{was:6.1} {:+6.1}, high {high_was:6.1} {:+6.1}", more[0], more[1]));
                }
                println!("HIGH {} {cfg}", told.join(" | "));
            }
            let sounds = 3 * all.iter().step_by(all.len().div_ceil(count)).count() * SECONDS;
            let [plain, more] = took.map(|own| own * 1000.0 / sounds as f64);
            println!("TIME for each second: {plain:.2} ms, with filters {more:.2} ms");
            println!("PROBLEMS {:?}", own.problems());
        }
    }

    /// ANNO_GAMES as above; ANNO_OBJECTS: so many objects of each, spread over all that sound. How loud they are, in
    /// decibels below what fits, without `Rules::gain`: the loudest moment and the middle, from three places.
    #[test]
    #[ignore]
    fn how_loud_objects_are() {
        const SECONDS: usize = 20;
        const BLOCK: usize = 4800;
        const QUIET: f64 = 0.01; // so that nothing is cut off
        let views = [(5.0, 9.0), (12.0, 21.0), (40.0, 60.0)];
        let count: usize = std::env::var("ANNO_OBJECTS").unwrap().parse().unwrap();
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Arc::new(Library::open(Path::new(folder)).unwrap());
            let mut all: Vec<_> = own.rules().index().shown.keys().cloned().collect();
            all.sort_unstable();
            all.retain(|cfg| {
                let lists = own.playing(cfg, &own.shows(cfg, &Play::default()).0).loops;
                lists.iter().any(|list| !own.rules().index().sounds_of(cfg, list).is_empty())
            });
            println!("OBJECTS {}", all.len());
            for cfg in all.iter().step_by(all.len().div_ceil(count)) {
                let asked = Asked { cfg: cfg.clone(), ..Asked::default() };
                let told = views.map(|(high, away)| {
                    own.looks(view(high, away));
                    let set = own.set(&asked, &Around::default());
                    let loops = set.ambient.len();
                    let mut mixer = crate::mixer::Mixer::new(set.ambient, own.ears());
                    let (mut most, mut sum) = (0.0_f64, 0.0);
                    for _ in 0..SECONDS * crate::clip::RATE as usize / BLOCK {
                        for own in mixer.render(BLOCK, QUIET).into_iter().flatten().map(f64::from) {
                            most = most.max(own.abs());
                            sum += own * own;
                        }
                    }
                    let level = |own: f64| 20.0 * (own / QUIET / f64::from(i16::MAX)).max(1e-6).log10();
                    let middle = (sum / (2 * SECONDS * crate::clip::RATE as usize) as f64).sqrt();
                    format!("{loops}: {:6.1} {:6.1}", level(most), level(middle))
                });
                println!("LOUD {} {cfg}", told.join(" | "));
            }
            println!("PROBLEMS {:?}", own.problems());
        }
    }
}
