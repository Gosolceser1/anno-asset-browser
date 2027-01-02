//! A game that is open: all that is in it, and its models in the light where they belong.
//! What the list shows of it: desk/leads.rs.
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use anno_files::brush::{self, Tree};
use anno_files::build_grid;
use anno_files::catalogue::{Catalogue, Thing};
use anno_files::cfg::Place;
use anno_files::clock::Clock;
use anno_files::extract::{self, Named, named_by};
use anno_files::field_hands::FieldHands;
use anno_files::footprints;
use anno_files::free_area::FreeAreas;
use anno_files::game::{Game, Which};
use anno_files::hunters::Hunters;
use anno_files::layouts::Layouts;
use anno_files::modules::Owners as Modules;
use anno_files::mounts::Mount;
use anno_files::neighbours::{Kit, Near, neighbours};
use anno_files::options_menu::Menu;
use anno_files::people::Actor;
use anno_files::placement::Placement;
use anno_files::plans::Rules;
use anno_files::quality;
use anno_files::regions::{Regions, Why};
use anno_files::scene::Stand;
use anno_files::woodcutters::Woodcutters;
use anno_files::work_area::{Areas, Tile};
use anno_sound::names::Names;

use crate::areas;
use crate::card_facts::CardFacts;
use crate::cast;
use crate::daylight::Day;
use crate::desk::leads::{Lead, Limits, Scope};
use crate::desk::owner::Owners;
use crate::explosions::Files;
use crate::field_workers;
use crate::front::Told;
use crate::graphics::Graphics;
use crate::grove::Life;
use crate::laid_grid;
use crate::laid_ground;
use crate::land::{self, Coming, Laid, Rim, Whose};
use crate::model::{Model, is_mirrored};
use crate::on_ground::{self, Stood};
use crate::opening_times;
use crate::painted_trees::{self, Trees};
use crate::planned;
use crate::plays::Picks;
use crate::project;
use crate::splashes::Splashes;
use crate::streets::{self, Streets, Tiles};
use crate::thrown::Thrown;
use crate::window::say;

/// What a light was read for: its document, the part of the day and the levels of the settings.
type Asked = (String, Option<f64>, Vec<(String, usize)>);

/// What is around an object, and not of its asset.
#[derive(Default)]
pub struct Beside {
    pub mounts: Vec<Mount>,
    /// Which of these are trees that fall and grow, by their numbers.
    pub lives: Vec<(usize, Life)>,
    /// Who goes out from it.
    pub goes: Vec<(Actor, Place)>,
    /// What it stands on, of the ground of its region.
    pub land: Option<Coming>,
}

/// Only the window needs this view. The full game remains available for model resolution.
pub struct ModList {
    pub scope: Scope,
    pub touched: Result<Vec<anno_files::touched::Touched>, String>,
    pub ready: OnceLock<(Limits, Arc<Vec<Lead>>)>,
}

impl ModList {
    pub(crate) fn read(game: &Game, steps: &mut crate::opening_times::ModSteps) -> Self {
        let touched = anno_files::touched::touched(game);
        steps.mark("changes", || {
            format!("ok={} touched={}", touched.is_ok(), touched.as_ref().map_or(0, Vec::len))
        });
        if let Err(why) = &touched {
            say(&format!("Cannot list changed assets: {why}"));
        }
        let scope = Scope::read(game, touched.as_deref().unwrap_or_default());
        steps.mark("scope", || format!("mods={}", game.mods().len()));
        Self { scope, touched, ready: OnceLock::new() }
    }
}

/// A game that is open, and all that is in it.
pub struct Shelf {
    pub game: Arc<Game>,
    pub catalogue: Catalogue,
    /// Where each thing belongs. None: not readable, and told.
    regions: Option<Regions>,
    /// Its times of day. None: not readable, and told.
    clock: Option<Clock>,
    /// Whose the meshes are, once that has been read.
    pub owners: OnceLock<Owners>,
    /// Which files the objects name, once the list has asked for it.
    named: OnceLock<Named>,
    /// The list without a search, and its limits, once that has been made.
    pub whole: OnceLock<(Limits, Arc<Vec<Lead>>)>,
    pub mod_list: Option<ModList>,
    /// What the makers called the sound files, once one of them is asked for.
    sounds: OnceLock<Names>,
    thrown: OnceLock<Thrown>,
    /// Which buildings have modules, once an object was opened.
    modules: OnceLock<Result<Modules, String>>,
    /// Where they stand beside their building, each source once it is asked for: `farms::layouts`.
    pub layouts: Layouts,
    /// The ground that buildings work on, once one of them is asked for.
    areas: OnceLock<Result<Areas, String>>,
    field_hands: OnceLock<Result<FieldHands, String>>,
    /// The ground of the regions that was painted last, for what is opened next.
    lands: land::Pieces,
    /// Where buildings may stand, once one is opened on its ground.
    sites: OnceLock<Result<footprints::Rules, String>>,
    spots: OnceLock<Result<anno_files::whole_building::Spots, String>>,
    kit: OnceLock<Kit>,
    /// What says how buildings may stand.
    standing: OnceLock<Result<(footprints::Rules, Placement), String>>,
    woodcutters: OnceLock<Result<Woodcutters, String>>,
    hunters: OnceLock<Result<Hunters, String>>,
    streets: OnceLock<Result<Streets, String>>,
    /// The trees that can be painted, once a scene has some.
    paintable: OnceLock<Result<Vec<Tree>, String>>,
    free_areas: OnceLock<Result<FreeAreas, String>>,
    /// The graphics settings, as the game has them and as they were changed here.
    pub graphics: Mutex<Graphics>,
    /// The options menus of the game, once they have been read.
    pub menus: OnceLock<Result<Vec<Menu>, String>>,
    /// How the game draws what is planned.
    plans: OnceLock<Result<Arc<Rules>, String>>,
    /// The grid that it lays while one builds.
    grids: OnceLock<Result<Arc<build_grid::Rules>, String>>,
    /// The light of the object that was opened last: mostly that of the next one too.
    light: Mutex<Option<(Asked, Day)>>,
}

/// So many numbers of an object are told in a line.
const MOST_GUIDS: usize = 6;

/// Which files the objects of the *catalogue* name.
fn named_in(catalogue: &Catalogue, said: extract::Said) -> Named {
    let looks: Vec<&[String]> = catalogue.things.iter().map(|own| &own.files[..]).collect();
    named_by(said, &looks, &catalogue.others)
}

impl Shelf {
    pub fn read(folder: &std::path::Path) -> Result<Self, String> {
        Self::made(Game::anew_told(folder, &|_, _| ())?, false)
    }

    /// The same for the window; *told* hears how many of the game's archives are read, of how many
    /// (`Game::anew_told`). Which files the objects name is read beside the rest: the list asks
    /// `whose` at once.
    pub(crate) fn read_told(
        folder: &Path,
        told: &anno_files::archive::Told,
        listed: bool,
        steps: &mut crate::opening_times::ModSteps,
    ) -> Result<Self, String> {
        let game = Game::anew_told(folder, told).inspect_err(|_| steps.failed("mount"))?;
        steps.game(game.which);
        steps.mark("mount", || {
            format!("mods={} archives={}", game.mods().len(), game.archives().len())
        });
        let shelf = Self::made(game, listed).inspect_err(|_| steps.failed("catalogue"))?;
        steps.mark("catalogue", || {
            format!(
                "things={} others={}",
                shelf.catalogue.things.len(),
                shelf.catalogue.others.len()
            )
        });
        Ok(shelf)
    }

    fn made(game: Arc<Game>, is_listed: bool) -> Result<Self, String> {
        game.unread().iter().for_each(|own| say(&own.told()));
        let graphics = Graphics::read(&game);
        crate::language::counts(&game, graphics.saved());
        let (catalogue, regions, said) = std::thread::scope(|own| {
            let said = is_listed.then(|| own.spawn(|| extract::said(&game)));
            let regions = own.spawn(|| Regions::open(&game));
            // The first object would have to wait for them.
            own.spawn(|| _ = game.shaders());
            let catalogue = Catalogue::read(&game);
            let regions = regions.join().unwrap_or_else(|_| Err("stopped with an error".into()));
            (catalogue, regions, said.and_then(|own| own.join().ok()))
        });
        let regions = regions.map_err(|why| say(&format!("NOT FOUND: the regions: {why}")));
        let (regions, clock) = regions.ok().unzip();
        let clock = clock.flatten();
        if clock.is_none() {
            say("NOT FOUND: the clock of the game, so there is no dawn, dusk and night");
        }
        let (owners, whole, sounds, thrown, modules, menus, plans, light) = Default::default();
        let graphics = Mutex::new(graphics);
        // With a damaged archive the reason is that one, and not the file that is not found.
        let catalogue = catalogue.map_err(|why| {
            let damaged = game.unread().iter().map(|own| format!("\n{}", own.why));
            why + &damaged.collect::<String>()
        })?;
        let named = said.map(|own| named_in(&catalogue, own));
        let named = named.map_or_else(OnceLock::new, OnceLock::from);
        catalogue.names_told.iter().chain(&catalogue.scenarios_told).for_each(|own| say(own));
        Ok(Self {
            catalogue,
            regions,
            clock,
            game,
            owners,
            named,
            whole,
            mod_list: None,
            sounds,
            thrown,
            modules,
            layouts: Layouts::default(),
            areas: OnceLock::new(),
            field_hands: OnceLock::new(),
            lands: Default::default(),
            sites: OnceLock::new(),
            spots: OnceLock::new(),
            kit: OnceLock::new(),
            standing: OnceLock::new(),
            woodcutters: OnceLock::new(),
            hunters: OnceLock::new(),
            streets: OnceLock::new(),
            paintable: OnceLock::new(),
            free_areas: OnceLock::new(),
            graphics,
            menus,
            plans,
            grids: OnceLock::new(),
            light,
        })
    }

    /// The looks of the object that names this file and in whose folder it lies: of a thing, or
    /// the .cfg of one that the data of the game does not name. None: there is none.
    pub fn whose(&self, file: &str) -> Option<&[String]> {
        let Catalogue { things, others, .. } = &self.catalogue;
        let read = || named_in(&self.catalogue, extract::said(&self.game));
        let named = self.named.get_or_init(read);
        let own = named.owner(file)?;
        Some(match own.checked_sub(things.len()) {
            None => &things[own].files,
            Some(own) => std::slice::from_ref(&others[own]),
        })
    }

    /// What the game's own list calls the sound file *file* (.wem). None: nothing there names it,
    /// and it keeps its number. The first question takes about a fifth of a second.
    pub fn sound_name(&self, file: &str) -> Option<&str> {
        let own = self.sounds.get_or_init(|| {
            let own = Names::read(&self.game).unwrap_or_else(|why| {
                say(&format!("NOT FOUND: the names of the sound files: {why}"));
                Names::default()
            });
            let all = self.game.names().filter(|own| own.ends_with(".wem"));
            let (named, nameless): (Vec<_>, Vec<_>) = all.partition(|file| own.of(file).is_some());
            let (named, nameless) = (named.len(), nameless.len());
            say(&format!("sound files: {named} with a name, {nameless} keep their number"));
            own
        });
        own.of(file)
    }

    /// What the list calls the object with that *file*, in the language that is shown now; a sound
    /// file as its makers did.
    pub fn name_of(&self, file: &str) -> Option<&str> {
        if file.ends_with(".wem") {
            return self.sound_name(file);
        }
        let has = |own: &&Thing| own.files.iter().any(|own| own.eq_ignore_ascii_case(file));
        self.catalogue.things.iter().find(has).map(|own| own.name.as_str())
    }

    /// The objects that the search of the list finds by *text*, by the names on the screen, with their files: lines
    /// for a reader, no more than *most* objects. None: it finds none.
    pub fn called(&self, text: &str, most: usize) -> Option<Vec<String>> {
        let own = self.catalogue.search(text).things;
        if own.is_empty() {
            return None;
        }
        let mut lines = vec![format!("{} object(s) called or described so in the list", own.len())];
        if own.len() > most {
            lines.push(format!("  showing the first {most}"));
        }
        lines.push(String::new());
        for one in own.into_iter().take(most) {
            let guids: Vec<String> =
                one.guids.iter().take(MOST_GUIDS).map(i64::to_string).collect();
            let more = if one.guids.len() > MOST_GUIDS { " ..." } else { "" };
            lines.push(format!("  {}  ({}; GUID {}{more})", one.name, one.group, guids.join(", ")));
            lines.extend(one.files.iter().map(|own| format!("    {own}")));
        }
        lines.push(String::new());
        Some(lines)
    }

    /// With its archives in another order, as long as nobody else has the game.
    pub fn arranged(
        self,
        sorts: impl FnOnce(&mut Game) -> Result<(), String>,
    ) -> Result<Self, String> {
        let mut game = Arc::into_inner(self.game).ok_or("somebody else has the game open")?;
        sorts(&mut game)?;
        Ok(Self { game: Arc::new(game), ..self })
    }

    /// The .rdm or .cfg *file*, in the light of the region that it belongs to.
    /// *picks*: what the user picked for it in the player bar.
    /// What stands for a ground of Anno 117 is shown as an area of it (`laid_ground`).
    pub fn model(&self, file: &str, picks: Picks) -> Result<Model, String> {
        if let Some(ground) = self.catalogue.ground(file) {
            let laid = laid_ground::of(&self.game, ground);
            let own = laid.and_then(|(stands, lacks)| {
                lacks.iter().for_each(|own| crate::journal::tells(&format!("NOT DRAWN: {own}")));
                self.scene(&stands, picks)
            });
            match own {
                Ok(model) => return Ok(model),
                // Better a single piece than nothing.
                Err(why) => crate::journal::tells(&format!("NOT DRAWN: {file} as an area: {why}")),
            }
        }
        self.model_with(file, picks, Beside::default())
    }

    /// The same with *more* on it and around it than its asset puts there.
    pub fn model_with(&self, file: &str, picks: Picks, more: Beside) -> Result<Model, String> {
        if project::is_saved(file) {
            let mut model = project::model(self, file)?;
            let source = project::Project::of(Path::new(file)).source;
            model.day = self.light(&source, None);
            model.plays.region = self.region(&source);
            if let Some(day) = &mut model.day {
                day.falls_on(&model.looks, &self.game);
            }
            return Ok(model);
        }
        std::thread::scope(|own| {
            opening_times::starts();
            let day = own.spawn(|| self.light(file, picks.sequence));
            own.spawn(|| _ = self.thrown());
            own.spawn(|| _ = self.modules());
            let struck = self.catalogue.struck().by_projectile(file);
            let destroyed = self.catalogue.destroyed(file);
            let destroyed = destroyed.map(|own| (file.to_owned(), own.clone()));
            let object = destroyed.clone();
            let explosion = own.spawn(move || Files::next(&self.game, object.as_ref()));
            let mut opening = cast::picked(file, &self.game, &self.catalogue, picks);
            let before = opening.mounts.len();
            opening.lives = more.lives.iter().map(|own| (before + own.0, own.1)).collect();
            opening.mounts.extend(more.mounts);
            opening.goes = more.goes;
            let land = more.land;
            let is_bare = land.is_none() && picks.on_ground;
            opening.land = land.or_else(|| {
                let (gives, comes) = is_bare.then(std::sync::mpsc::channel)?;
                own.spawn(move || {
                    on_ground::paints(
                        self,
                        Stood { all: &[(file, Place::default())], streets: &[], trees: &[] },
                        Whose::Own,
                        gives,
                    )
                });
                Some(comes)
            });
            opening_times::took("choosing what it plays");
            let model = Model::of(&self.game, file, &opening)?;
            let mut model = self.in_its_moment(file, picks, model);
            if let Some(dust) = model.dust.as_mut().filter(|_| self.catalogue.is_on_water(file)) {
                dust.splashes = Some(Splashes::read(&self.game));
            }
            let ends = [model.low, model.high];
            let mirrored = is_mirrored(self.game.which);
            let about = CardFacts::of(file, &model.plays.markers, ends, mirrored, &self.game);
            model.plays.about = Arc::new(about);
            model.plays.region = self.region(file);
            opening_times::took("facts for the card");
            let mut day = day.join().ok().flatten();
            if let Some(day) = &mut day {
                day.falls_on(&model.looks, &self.game);
            }
            opening_times::took("waiting for the light");
            let thrown = self.thrown().clone();
            opening_times::took("waiting for how buildings break");
            let planned = self.planned(file);
            opening_times::took("the blueprint");
            let explosion = explosion.join().ok().flatten();
            opening_times::took("waiting for the explosion");
            Ok(Model {
                day,
                shakes: self.catalogue.shakes,
                thrown,
                struck,
                destroyed,
                explosion,
                planned,
                grid: self.grid(file),
                faces: Told::of(file, &self.catalogue, &self.game),
                ..model
            })
        })
    }

    /// An explosion alone whose particles wait for a sequence is shown in the first one that has
    /// them. The viewer's choice: in the game the shot that hits starts it.
    fn in_its_moment(&self, file: &str, picks: Picks, model: Model) -> Model {
        let is_quiet = model.smoke.is_none() || model.plays.usual.is_none();
        if picks.sequence.is_some() || !model.waits || !is_quiet {
            return model;
        }
        let usual = model.plays.usual;
        let others = model.plays.sequences.iter().map(|own| own.id).filter(|id| Some(*id) != usual);
        let mut shown = others.filter_map(|id| {
            let picks = Picks { sequence: Some(id), ..picks };
            let opening = cast::picked(file, &self.game, &self.catalogue, picks);
            Model::of(&self.game, file, &opening).ok().filter(|own| own.smoke.is_some())
        });
        shown.next().unwrap_or(model)
    }

    /// How the game shows the object with that *file* when it is planned and built.
    fn planned(&self, file: &str) -> Option<planned::Own> {
        let read = || Rules::read(&self.game).map(Arc::new);
        let rules = self.plans.get_or_init(read).clone();
        let own = rules.and_then(|rules| {
            let (region, lasts) = (self.region(file), self.catalogue.lasts(file));
            let plan = rules.plan(&self.catalogue.plans, region.as_deref(), lasts)?;
            Ok(planned::Own { plan, rules })
        });
        own.map_err(|why| say(&format!("no blueprint, NOT FOUND: {why}"))).ok()
    }

    /// The grid that the game lays around the object with that *file* while one builds.
    fn grid(&self, file: &str) -> Option<laid_grid::Own> {
        let read = || build_grid::Rules::read(&self.game).map(Arc::new);
        let rules = self.grids.get_or_init(read).clone();
        let missing = |why| say(&format!("no grid of the game, NOT FOUND: {why}"));
        let rules = rules.map_err(missing).ok()?;
        let (which, said) = (self.game.which, self.catalogue.grid.clone());
        Some(laid_grid::Own { which, rules, said, region: self.region(file) })
    }

    /// Which buildings have modules, and which ones; or why that is not known.
    pub fn modules(&self) -> Result<&Modules, &str> {
        let read = || {
            Modules::read(&self.game)
                .inspect_err(|why| say(&format!("NOT FOUND: the modules of buildings: {why}")))
        };
        self.modules.get_or_init(read).as_ref().map_err(String::as_str)
    }

    /// The ground that buildings of this game work on; read once.
    pub fn areas(&self) -> Result<&Areas, &str> {
        self.areas.get_or_init(|| Areas::read(&self.game)).as_ref().map_err(String::as_str)
    }

    /// Who works on the fields of its farms; read once.
    pub fn field_hands(&self) -> Result<&FieldHands, &str> {
        let own = self.field_hands.get_or_init(|| FieldHands::read(&self.game));
        own.as_ref().map_err(String::as_str)
    }

    /// Who goes out from its buildings to fell trees; read once.
    pub fn woodcutters(&self) -> Result<&Woodcutters, &str> {
        let own = self.woodcutters.get_or_init(|| Woodcutters::read(&self.game));
        own.as_ref().map_err(String::as_str)
    }

    /// Who goes out from its buildings to hunt; read once.
    pub fn hunters(&self) -> Result<&Hunters, &str> {
        self.hunters.get_or_init(|| Hunters::read(&self.game)).as_ref().map_err(String::as_str)
    }

    /// What stands in the free ground of its buildings; read once.
    pub fn free_areas(&self) -> Result<&FreeAreas, &str> {
        let own = self.free_areas.get_or_init(|| FreeAreas::read(&self.game));
        own.as_ref().map_err(String::as_str)
    }

    /// How buildings of this game break; read once.
    fn thrown(&self) -> &Thrown {
        self.thrown.get_or_init(|| Thrown::read(&self.game))
    }

    /// These objects side by side, in the light of the first one. *picks*: only the detail level
    /// is for all of them.
    pub fn scene(&self, stands: &[Stand], picks: Picks) -> Result<Model, String> {
        self.scene_with(stands, &[], picks)
    }

    /// The same with those who *go* between them on a way of their own.
    pub fn scene_with(
        &self,
        stands: &[Stand],
        goes: &[(Actor, Place)],
        picks: Picks,
    ) -> Result<Model, String> {
        self.scene_on(stands, &Tiles::new(), goes, picks)
    }

    /// The same with the *streets* that lie between them.
    pub fn scene_on(
        &self,
        stands: &[Stand],
        streets: &Tiles,
        goes: &[(Actor, Place)],
        picks: Picks,
    ) -> Result<Model, String> {
        self.scene_with_trees(stands, (streets, &Trees::new()), goes, picks)
    }

    /// The same with the *trees* that were painted beside them.
    pub fn scene_with_trees(
        &self,
        stands: &[Stand],
        (streets, trees): (&Tiles, &Trees),
        goes: &[(Actor, Place)],
        picks: Picks,
    ) -> Result<Model, String> {
        self.edited_scene(stands, (streets, trees, None), &[], goes, picks)
    }

    /// The same, retaining which sites started bare in Build across scene refreshes.
    pub fn edited_scene(
        &self,
        stands: &[Stand],
        (streets, trees, joins): (&Tiles, &Trees, Option<&anno_files::scene::Joins>),
        fresh: &[Option<f64>],
        goes: &[(Actor, Place)],
        picks: Picks,
    ) -> Result<Model, String> {
        let tracks = if streets.is_empty() || self.game.which != Which::Anno1800 || picks.is_ruin {
            None
        } else if let Some(Streets::Anno1800(own)) = self.streets() {
            streets::tracks(own, stands, streets, joins, &self.game)
        } else {
            None
        };
        let streets = tracks.as_ref().map_or(streets, |own| &own.tiles);
        let joins = tracks.as_ref().map(|own| &own.joins).or(joins);
        let one = |own: &Stand| {
            let opening = cast::opening(&own.cfg, &self.game, &self.catalogue);
            (own.clone(), opening)
        };
        let mut all: Vec<_> = stands.iter().map(one).collect();
        self.lays_the_ground(&mut all);
        let hands = field_workers::in_scene(self, stands);
        let out = if picks.area {
            areas::in_scene(self, &mut all, streets, fresh, goes)
        } else {
            Vec::new()
        };
        // Nobody works at a ruin.
        let own: &[&[_]] = if picks.is_ruin { &[] } else { &[&hands, &out] };
        let goes = [&[goes], own].concat().concat();
        let grown = self.painted(trees);
        let mut model = std::thread::scope(|own| {
            let grown = &grown;
            let land = picks.on_ground.then(|| {
                let (gives, comes) = std::sync::mpsc::channel();
                own.spawn(move || {
                    on_ground::paints_scene(self, stands, (streets, grown), picks, gives)
                });
                comes
            });
            let laid = self.lays(stands, streets, joins, grown);
            Model::of_scene(&self.game, &all, &goes, picks, land, laid)
        })?;
        model.shakes = self.catalogue.shakes;
        model.thrown = self.thrown().clone();
        model.planned = stands.first().and_then(|own| self.planned(&own.cfg));
        model.grid = stands.first().and_then(|own| self.grid(&own.cfg));
        model.day = stands.first().and_then(|own| self.light(&own.cfg, None));
        model.plays.region = stands.first().and_then(|own| self.region(&own.cfg));
        if !picks.chain_ground
            && let Some(ref tracks) = tracks
            && let Some(Streets::Anno1800(types)) = self.streets()
        {
            model.plays.rails = Some(tracks.status(|i| {
                types.is_train_station(self.catalogue.assets_of(&stands[i].cfg.to_lowercase()))
            }));
        }
        if let Some(day) = &mut model.day {
            day.falls_on(&model.looks, &self.game);
        }
        Ok(model)
    }

    /// The painted *trees* as they stand in the scene; what is not drawn is told.
    fn painted(&self, trees: &Trees) -> Vec<Mount> {
        if trees.is_empty() {
            return Vec::new();
        }
        let read = || {
            brush::trees(&self.game)
                .inspect_err(|why| say(&format!("NOT FOUND, no painted tree: {why}")))
        };
        let Ok(all) = self.paintable.get_or_init(read) else { return Vec::new() };
        let looks = |guid| Some(all.iter().find(|own| own.guid == guid)?.looks.clone());
        let (found, notes) = painted_trees::stand(trees, looks, &self.game);
        notes.iter().for_each(|own| say(&format!("NOT DRAWN: {own}")));
        found
    }

    /// The streets, and the *trees* that stand beside them. None: there are neither.
    fn lays(
        &self,
        stands: &[Stand],
        tiles: &Tiles,
        joins: Option<&anno_files::scene::Joins>,
        trees: &[Mount],
    ) -> Option<streets::Laid> {
        let mut found = self.lays_streets_beside(stands, tiles, joins);
        if !trees.is_empty() {
            found.get_or_insert_default().stands.extend_from_slice(trees);
        }
        found
    }

    /// None: there are none, or it is told why not.
    pub fn lays_streets(&self, tiles: &Tiles) -> Option<streets::Laid> {
        self.lays_streets_beside(&[], tiles, None)
    }

    /// The same street definitions serve the work areas and the picture.
    pub(crate) fn streets(&self) -> Option<&Streets> {
        let read = || {
            Streets::read(&self.game)
                .inspect_err(|why| say(&format!("NOT FOUND, no street: {why}")))
        };
        self.streets.get_or_init(read).as_ref().ok()
    }

    /// The same with what Anno 117 lays between them and the houses that *stand* there.
    fn lays_streets_beside(
        &self,
        stands: &[Stand],
        tiles: &Tiles,
        joins: Option<&anno_files::scene::Joins>,
    ) -> Option<streets::Laid> {
        if tiles.is_empty() {
            return None;
        }
        let own = self.streets()?;
        let is_117 = self.game.which == Which::Anno117;
        let built = if is_117 { on_ground::built(self, stands) } else { Vec::new() };
        let own = own.lay_beside(tiles, joins, &built, &self.game);
        own.notes.iter().for_each(|own| say(&format!("NOT DRAWN: {own}")));
        Some(own)
    }

    /// The house of the start page as this game would draw it, in the light of its first building: that is known then.
    pub fn house(&self) -> Model {
        let mut files = self.catalogue.things.iter().flat_map(|own| &own.files);
        let first = files.find(|own| own.contains("/buildings/"));
        Model::house(&self.game, first.and_then(|own| self.light(own, None)))
    }

    /// The quays and fences under objects side by side have one edge around them all.
    fn lays_the_ground(&self, all: &mut [(Stand, cast::Opening)]) {
        if all.len() < 2 {
            return;
        }
        let Some(mounts) = cast::mounts(&self.game) else { return };
        let mut there = Vec::new();
        for (at, own) in all.iter_mut() {
            there.push((at.cfg.as_str(), at.place(), &mut own.mounts));
        }
        let [told, notes] = mounts.side_by_side(&mut there, &self.game);
        told.iter().for_each(|own| say(own));
        notes.iter().for_each(|own| say(&format!("NOT DRAWN: {own}")));
    }

    /// A flat piece of the ground of its region, *under* these tiles around it, with that rim. Err: what was NOT FOUND.
    pub fn land(&self, file: &str, under: (&[Tile], Rim), whose: Whose) -> Result<Laid, String> {
        let regions = self.regions.as_ref().ok_or("the regions")?;
        let (region, _) = self.placed(file).ok_or("its region")?;
        let is_of = |map: &str| regions.choose(&[], map).is_some_and(|own| own.0 == region);
        land::laid(&self.game, &self.lands, region, under, whose, is_of)
    }

    /// Get the grounds of the regions ready that the list has something of, those with the most first, while
    /// *goes_on*.
    pub fn readies_grounds(&self, goes_on: impl Fn() -> bool) {
        let (Some(regions), Some((_, all))) = (&self.regions, self.whole.get()) else { return };
        let mut many = BTreeMap::new();
        for own in all.iter() {
            let (Some(guid), Some(file)) = (own.guid, own.files.first()) else { continue };
            if let Some((region, _)) = regions.choose(&[guid], file) {
                *many.entry(region).or_insert(0) += 1;
            }
        }
        let mut order: Vec<_> = many.into_iter().collect();
        order.sort_by_key(|own| std::cmp::Reverse(own.1));
        for (number, (region, _)) in order.into_iter().enumerate().take_while(|_| goes_on()) {
            let is_of = |map: &str| regions.choose(&[], map).is_some_and(|own| own.0 == region);
            self.lands.gets_ready(&self.game, (number, region), is_of);
        }
    }

    /// A chain knows the building GUID. Other buildings can share its CFG.
    pub(crate) fn grounds_1800(&self, guid: i64) -> Option<&[String]> {
        if self.which() != Which::Anno1800 {
            return None;
        }
        self.site_rules()?.of(guid).map(|rule| rule.grounds.as_slice())
    }

    fn site_rules(&self) -> Option<&footprints::Rules> {
        let read = || {
            footprints::Rules::read(&self.game).inspect_err(|why| say(&format!("NOT FOUND: {why}")))
        };
        self.sites.get_or_init(read).as_ref().ok()
    }

    /// Whether an asset with that *file* is a building that may stand on plain land: `Terrain` and
    /// `Terrain_Including_Beach` in Anno 1800, `NormalLand` in Anno 117. The others there are coast, beach, water, marsh
    /// and embankment.
    pub fn is_for_land(&self, file: &str) -> bool {
        let Some(all) = self.site_rules() else { return false };
        let is_land = |own: &String| match self.game.which {
            Which::Anno1800 => own == "Terrain" || own == "Terrain_Including_Beach",
            Which::Anno117 => own == "NormalLand",
        };
        let named = |own: i64| {
            std::iter::once(own).chain(all.skins.get(&own).into_iter().flatten().copied())
        };
        self.guids(file)
            .into_iter()
            .flat_map(named)
            .filter_map(|own| all.of(own))
            .any(|own| own.grounds.iter().any(is_land))
    }

    /// The region that *file* is shown in, and why there.
    pub(crate) fn placed(&self, file: &str) -> Option<(&str, Why)> {
        self.regions.as_ref()?.choose(&self.guids(file), file)
    }

    /// The same for the sounds, which go by it.
    fn region(&self, file: &str) -> Option<String> {
        self.placed(file).map(|own| own.0.to_owned())
    }

    pub(crate) fn needs_slot(&self, file: &str) -> Result<bool, String> {
        let spots = self.spots.get_or_init(|| anno_files::whole_building::Spots::read(&self.game));
        let spots = spots.as_ref().map_err(Clone::clone)?;
        Ok(self.guids(file).iter().any(|guid| spots.stands.contains_key(guid)))
    }

    /// The assets that show this *file*.
    fn guids(&self, file: &str) -> Vec<i64> {
        let shows = |own: &&Thing| own.files.iter().any(|one| one.eq_ignore_ascii_case(file));
        let things = self.catalogue.things.iter().filter(shows);
        things.flat_map(|own| own.guids.iter().copied()).collect()
    }

    /// The light that *file* is shown in, and the air of its region. Only over land it shimmers,
    /// so not around a ship.
    fn light(&self, file: &str, sequence: Option<i64>) -> Option<Day> {
        let mut day = self.light_alone(file, sequence)?;
        if let Some((regions, (region, _))) = self.regions.as_ref().zip(self.placed(file))
            && !self.guids(file).into_iter().any(|own| regions.swims(own))
        {
            day.shimmers(&self.game, regions.shimmer(region));
        }
        Some(day)
    }

    /// The light that the program was started with, --light <document> [part of the day, 0 to 1],
    /// or that of the region of *file*, as its document has it.
    /// The phase of a volcano that plays the *sequence* brings its own (Anno 117).
    fn light_alone(&self, file: &str, sequence: Option<i64>) -> Option<Day> {
        let mut words = crate::told("--light");
        if let Some(name) = words.next() {
            return self.lit(&name, words.next().and_then(|own| own.parse().ok()));
        }
        let regions = self.regions.as_ref()?;
        if let Some(name) = sequence.and_then(|own| self.phase_light(file, own)) {
            say(&format!("the light {name} of the phase"));
            return self.lit(&name, None);
        }
        let (region, why) = self.placed(file)?;
        let Some(name) = regions.ambient(&self.game, region) else {
            say(&format!("NOT FOUND: the light of the region {region}"));
            return None;
        };
        say(&format!("the light {name} of the region {region} ({why:?})"));
        self.lit(&name, None)
    }

    /// None: its clock was not found, and told.
    pub fn clock(&self) -> Option<&Clock> {
        self.clock.as_ref()
    }

    /// The light of a *file* and the clock of its game, for a test.
    #[cfg(test)]
    pub fn day_and_clock(&self, file: &str) -> Option<(Day, Clock)> {
        Some((self.light_alone(file, None)?, self.clock.clone()?))
    }

    /// The light document *name* at that part of the day; read anew only when it is another one
    /// than for the object before.
    fn lit(&self, name: &str, hour: Option<f64>) -> Option<Day> {
        let asked = (name.to_owned(), hour, quality::taken(self.game.which));
        let mut known = self.light.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, day)) = known.as_ref().filter(|own| own.0 == asked) {
            return Some(day.clone());
        }
        let turning = self.regions.as_ref().and_then(|own| own.turning);
        let day = Day::read(&self.game, name, self.clock.as_ref(), hour, turning)?;
        *known = Some((asked, day.clone()));
        Some(day)
    }

    /// Only that of an object which the phases of the volcanoes belong to.
    fn phase_light(&self, file: &str, sequence: i64) -> Option<String> {
        if !anno_files::phases::belongs(file, &self.game) {
            return None;
        }
        let phase = self.game.phases().ok()?.playing(sequence)?;
        Some(phase.ambient.clone()).filter(|own| !own.is_empty())
    }

    /// The *many* buildings of the game that come nearest to the object *cfg*, of its kind and
    /// region, the nearest first; never one of an open mod. It takes some seconds. Err: why not.
    pub fn neighbours(&self, cfg: &str, many: usize) -> Result<Vec<Near>, String> {
        let regions = self.regions.as_ref().ok_or("the regions of the game are not known")?;
        let of = |own: i64| regions.of(own).into_iter().map(String::from).collect();
        neighbours(&self.game, &self.catalogue, &of, self.modules().ok(), (cfg, many))
    }

    /// How the buildings of this game may stand on its tiles. Read once, which takes a moment.
    pub fn standing(&self) -> Result<&(footprints::Rules, Placement), &str> {
        let read = || Ok((footprints::Rules::read(&self.game)?, Placement::read(&self.game)?));
        self.standing.get_or_init(read).as_ref().map_err(String::as_str)
    }

    /// What the buildings of each region share, and who uses a file. Read once, in some seconds.
    pub fn kit(&self) -> Result<&Kit, String> {
        let regions = self.regions.as_ref().ok_or("the regions of the game are not known")?;
        let of = |own: i64| regions.of(own).into_iter().map(String::from).collect();
        Ok(self.kit.get_or_init(|| Kit::read(&self.game, &self.catalogue, &of)))
    }

    pub fn which(&self) -> Which {
        self.game.which
    }
}
