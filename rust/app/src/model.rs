//! A mesh of a game on its way from the archives to the card.
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use anno_crowd::cutting::people::Cutout;
use anno_crowd::cutting::split::Run;
use anno_files::cfg::Place;
use anno_files::destroyed_1800::Destroyed;
use anno_files::game::{Game, Which};
use anno_files::gate::Gate;
use anno_files::ground::{Follow, Stands};
use anno_files::hurt::Stains;
use anno_files::lava_117::Lava;
use anno_files::layers::{RippleKind, Ripples, Rooms};
use anno_files::level_materials::Covers;
use anno_files::markers::{self, Markers};
use anno_files::material::{Alpha, Dye, Material, Thin};
use anno_files::mesh_levels::LEVELS;
use anno_files::mirror_rules::{self, MirrorRules};
use anno_files::model_number;
use anno_files::parts::{Around, Kind, Part, Parts, Wish, together, whole};
use anno_files::probes::Standing;
use anno_files::rdm::{self, Mesh};
use anno_files::samples::Samples;
use anno_files::scene::{self, SCENE, Stand};
use anno_files::sequence::Play;
use anno_files::shakes_117::Shakes;
use anno_files::stone_text::stone_text;
use anno_files::surface::Mapping;
use anno_files::surface_rules::SurfaceRules;
use anno_files::surface_shader::SurfaceShader;
use anno_files::taa_117::TimeRules;
use anno_files::tone::Tone;
use anno_files::unshipped;
use anno_files::water::Waters;
use anno_files::water_shader::WaterShader;
use anno_render::ground::{self, Outline};
use anno_render::matrix::{back, cross, dot, moved, times, unit};
use anno_render::over_time;
use anno_render::scene::Block;
use anno_render::unpacked::Pixels;
use anno_render::wind_text::WindText;
use anno_render::{layered, looks};

use crate::burns::{Burning, Burns};
use crate::cast::Opening;
use crate::cloth::Woven;
use crate::cloth::woven::Loom;
use crate::daylight::Day;
use crate::desk::thousands;
use crate::dice::Dice;
use crate::dusty::Stuff;
use crate::dyes::Dyes;
use crate::early_pictures::{self, Files};
use crate::explosions::Files as Explosion;
use crate::fading::Closing;
use crate::figure::hook::Hook;
use crate::figure::{Figure, Reads};
use crate::hanging_sheets::sheets;
use crate::holes;
use crate::lamplight::Lamplight;
use crate::living::Living;
use crate::nothing::{self, ONLY_MOVES};
use crate::opening_times::{self, Times};
use crate::plays::{Picks, Plays, Reach, Timing, heard_in_scene};
use crate::smoke::Smoke;
use crate::steps::{self, Step};
use crate::stills::{self, Cut, Stills, Tinted};
use crate::surround::Surround;
use crate::swaying::{Planted, Swaying};
use crate::thrown::Thrown;
use crate::tiny::{Goes, Tiny};
use crate::titles;

const PLAIN: [f64; 3] = [0.75, 0.73, 0.70]; // of a mesh without a .cfg
const PAVING: &str = "decal_terrain.fx"; // the effect of what lies on the ground
pub const EACH: usize = 8; // numbers of a corner: place, texture place, normal
#[rustfmt::skip]
pub(crate) const UNMOVED: [f64; 16] =
    [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

/// What the renderer takes, and the lowest and highest corner of it all.
pub struct Model {
    /// How long each step of opening it took so far.
    pub times: Times,
    /// Its file in the archives; "": it is none of the games'.
    pub path: String,
    pub numbers: Vec<f32>,
    /// How many numbers a corner has: EACH, or with bones figure::EACH.
    pub each: usize,
    /// Where each corner is when what moves for itself begins; empty: as the numbers say.
    pub rest: Vec<f32>,
    /// Where the outermost of what moves comes later (`swept`): only the camera asks.
    pub swept: Vec<[f32; 3]>,
    /// Further bones of each corner (`figure::MORE`); empty: none has any.
    pub more: Vec<f32>,
    /// What moves for itself.
    pub living: Option<Living>,
    /// What the user can let it play.
    pub plays: Plays,
    pub first_like: Vec<u32>,
    pub blocks: Vec<Block>,
    /// What of the triangles the object file places together; none: all of them.
    pub runs: Vec<Run>,
    /// Seen from above, where the game cuts the ground away for an arena or a cellar (x, z).
    pub holes: Vec<Cutout>,
    /// Of each of them the number of the part that has it (`Tiny::adds_hole`); 0: it is always open.
    pub hole_numbers: Vec<u8>,
    /// The blocks of ground that close the hole with that number.
    pub fillings: Vec<(Range<usize>, u8)>,
    /// The holes that are open only while a part is shown, by the number of the hole and that of the part.
    pub gated_holes: Vec<(u8, usize)>,
    /// How they close with their part; None: NOT FOUND and told.
    pub closing: Option<Closing>,
    /// What dirt a show leaves on it; None: Anno 1800, or NOT FOUND and told.
    pub stains: Option<Stains>,
    /// What is dyed with the colour of an owner; None: nothing, or it was NOT FOUND.
    pub owner: Option<[f64; 3]>,
    /// The pattern of the holes (`fading::pattern`) in what is only partly seen (`Thin`).
    pub dither: Option<[f32; 2]>,
    /// The parts of its .cfg, and which of them each placement of a run is.
    pub entries: Vec<Placed>,
    pub drawn: Vec<usize>,
    pub which: Option<Which>,
    /// Where its game is installed.
    pub folder: Option<PathBuf>,
    /// The ground that it takes, for the grid.
    pub plot: Vec<Outline>,
    /// The ground that it works on, for the grid; empty: none, or nobody asked for it (`areas`).
    pub area: ground::Area,
    /// The light that it stands in; None: that of a studio.
    pub day: Option<Day>,
    /// Its lamps; None: it has none.
    pub lamps: Option<Lamplight>,
    /// What of it is left out from far away; None: nothing, or it was NOT FOUND.
    pub tiny: Option<Tiny>,
    /// The simpler meshes of what stands still.
    pub stills: Option<Stills>,
    /// Its smoke, steam and fire; None: it has none.
    pub smoke: Option<Smoke>,
    /// It is only effects, and some of them play only in another sequence.
    pub waits: bool,
    /// Its flags, sails and ropes; None: none that moves.
    pub cloths: Option<Woven>,
    /// How its plants move in the wind.
    pub swaying: Swaying,
    /// Until the pictures are read: the look of plants that a map colours, and their corners with
    /// where these stand on the island.
    pub tinted: Vec<Tinted>,
    /// How its game shakes the picture; only Anno 117 does.
    pub shakes: Option<Shakes>,
    /// Anno 117: what a projectile shows where it hits the object, by its number (`struck_117`).
    pub struck: HashMap<i64, Vec<String>>,
    /// Its .cfg, and what goes off in Anno 1800 when it is destroyed.
    pub destroyed: Option<(String, Destroyed)>,
    /// For the first show that has one.
    pub explosion: Option<Explosion>,
    /// How its game throws the pieces of what breaks.
    pub thrown: Thrown,
    /// How its game shows it when it is planned and built.
    pub planned: Option<crate::planned::Own>,
    /// What the files say of the side to which it looks.
    pub faces: crate::front::Told,
    /// Where its broken pieces fly: `Figure::flown`.
    pub flown: Vec<[f64; 3]>,
    /// What the dust of its game is made of.
    pub dust: Option<Stuff>,
    /// Of each material.
    pub looks: Vec<Material>,
    /// Which of them only simpler meshes have, and those of the finest mesh of the same part.
    pub only_simpler: HashMap<usize, Range<usize>>,
    /// The model file that each is on; "": a square on the ground.
    pub files: Vec<String>,
    /// Which object of a scene each is on.
    pub objects: Vec<usize>,
    /// The parts of the day in which it is there (`Hour::shows`); fewer than materials: the others
    /// always are, or what moves them knows (`Figure::hour`).
    pub slices: Vec<Vec<i64>>,
    /// The bytes of the shipped textures that they name.
    pub pictures: HashMap<String, Vec<u8>>,
    /// What all water of its game shares, if it has any.
    pub waters: Waters,
    /// How relief, sharp textures and bent surfaces are drawn in its game.
    pub rules: SurfaceRules,
    /// Anno 117: what all rooms behind windows share.
    pub rooms: Option<Rooms>,
    /// The shader of Anno 1800's rocks, if there is one among them.
    pub rocks: Option<String>,
    /// How the wind of its game moves corners.
    pub winds: Option<WindText>,
    /// The numbers of the game's own water shader.
    pub water_shader: Option<WaterShader>,
    /// And of those for what covers a model.
    pub surface_shader: Option<SurfaceShader>,
    /// The holes that damage burns into it.
    pub burning: Option<Burning>,
    /// The soft darkening around it; None: it has none.
    pub surround: Option<Surround>,
    /// The files it is made of, for that.
    pub standing: Vec<Standing>,
    /// What `COLORED` reads of every corner; empty: no material asks for it.
    pub colors: Vec<f32>,
    /// How that finds what it mirrors.
    pub mirror: Option<MirrorRules>,
    /// The samples of a pixel by the Anti-Aliasing that was chosen; None: as many as the card can.
    pub samples: Option<Samples>,
    /// Edges that are smoothed over several pictures instead, as Anno 117 does at its lowest level.
    pub over_time: Option<over_time::Needs>,
    /// The lava rivers around it, and what draws them.
    pub lava: Option<(Lava, anno_render::lava::Texts)>,
    pub low: [f64; 3],
    pub high: [f64; 3],
    /// How deep what keeps its height reaches below the object, for `Reach::of`.
    pub depth: f64,
}

/// Which entry of which .cfg places a part.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub cfg: String,
    pub kind: Kind,
    pub entry: usize,
    /// The PROPCONTAINER that a prop stands in; None: a FILE names it.
    pub container: Option<usize>,
    /// A sail that makes its own wind (`Sheet::blows_itself`).
    pub blows_itself: bool,
}

const NO_MODEL: &str = "Particle effects without a model";

/// The material of what has none: of one colour.
pub fn plain(color: [f64; 3]) -> Material {
    Material { color, opacity: 1.0, ..Material::default() }
}

/// All parts of a .cfg that stands at that *place*, while it plays the sequence that it starts with.
fn gathered(name: &str, opening: &Opening, place: Place, game: &Game) -> Parts {
    let dice = Dice::of(name);
    let random = &|| dice.roll();
    let ruin = crate::as_ruin::of(name, opening.picks, game, random);
    let play = Play {
        sequence: opening.picks.sequence.or(opening.starts),
        preferred: opening.names.preferred(),
        placed: ruin.as_ref().map_or(0, |own| own.raised),
        flags: opening.flags,
        turns: opening.turns,
        ..Play::default()
    };
    let wish = Wish { play, variant: 0, ground: opening.picks.height(), random };
    let mounts = ruin.as_ref().map(|own| own.mounts(&opening.mounts, game));
    let around = Around {
        people: opening.people.as_deref().filter(|_| ruin.is_none()),
        mounts: mounts.as_deref().unwrap_or(&opening.mounts),
        state: opening.picks.state,
        place,
        ..Around::default()
    };
    whole(ruin.as_ref().map_or(name, |own| &own.file), &around, &wish, game)
}

fn told_still(why: &&str) {
    crate::journal::tells(&format!("NOT FOUND: {why}: they stand still"));
}

/// What of the parts moves on joints or turns by itself.
fn moving(
    name: &str,
    found: &Parts,
    reads: &mut Reads,
    making: &mut Making,
    loom: Option<&Loom>,
) -> Figure {
    let can_turn = reads.game.turning().inspect_err(told_still).is_ok();
    let mut mesh = |name: &str| making.mesh(name).ok();
    let cloth = |name: &str| loom?.mesh(name);
    let theirs: HashSet<usize> = found.people.iter().flat_map(|own| own.parts.clone()).collect();
    let own = Figure::of_parts(reads, name, found, &mut mesh, &cloth, |number, mesh| {
        let part = &found.all[number];
        let is_somebody = theirs.contains(&number);
        let flies = crate::flying::may(part);
        mesh.is_skinned
            || flies
            || !part.hung.is_empty()
            || is_somebody
            || !part.places.is_empty()
            || waits(part)
            || can_turn && !part.turns.is_empty()
    });
    // What cannot be read at all is told where the rest is.
    let told = own.left_out.iter().filter(|own| own.contains(" hangs on "));
    told.for_each(|own| crate::journal::tells(own));
    own
}

/// Damage burns holes into the parts of that *figure* too.
fn burns_what_moves(figure: &mut Figure, found: &Parts, making: &mut Making) {
    let burns = |own: &Material| making.game.shaders().burns(&own.effect);
    for (number, blocks) in &figure.blocks_of {
        let part = &found.all[*number];
        if part.kind != Kind::Model || !part.materials.iter().any(burns) {
            continue;
        }
        let row = making.burns.adds(making.game, part, None);
        for block in figure.blocks[blocks.clone()].iter().filter(|_| row.is_some()) {
            let own = &mut figure.looks[block.material];
            own.burnt = row.filter(|_| burns(own));
        }
    }
}

/// What the steady colour of a part does to its surfaces; what is not found is told.
pub fn tone_of(part: &Part, game: &Game) -> Tone {
    Tone::of(part, game).unwrap_or_else(|why| {
        crate::journal::tells(&format!("NOT FOUND: {why}"));
        Tone::default()
    })
}

/// Whether it comes and goes with the states of its object, or slowly with the time of the day.
/// What the day takes away at once is only left out with its material.
fn waits(part: &Part) -> bool {
    let is_slow = |own: &Gate| own.slice.is_some_and(|own| own.seconds > 0.0);
    part.gates.iter().any(|own| !own.clocks.is_empty() || is_slow(own))
}

/// Whether a surface moves of itself: water, plants in the wind and textures that run.
fn runs(own: &Material) -> bool {
    let layers = &own.layers;
    own.sway.is_some()
        || layers.scroll.is_some()
        || layers.water.is_some()
        || layers.planet.is_some()
        || layers.clouds.is_some()
        || matches!(&layers.ripples, Some(Ripples { kind: RippleKind::Cloth { .. }, .. }))
}

/// Whether that part of an object moves on joints.
fn moves(found: &Parts, number: usize, making: &mut Making) -> bool {
    let part = &found.all[number];
    !part.hung.is_empty()
        || !part.places.is_empty()
        || waits(part)
        || !part.turns.is_empty()
        || making.mesh(&part.mesh).is_ok_and(|mesh| mesh.is_skinned)
}

/// A list of materials, the parts of the day, the windows that are lit and the number, and where its model stands
/// if that matters.
type LooksOf =
    (*const Vec<Material>, Vec<i64>, (Option<u8>, u32), (PlaceOf, Option<u32>, Option<u32>));
/// Where it stands, how wide it is by its depth, and for a soft border its half size and turn.
type PlaceOf = (Option<[u64; 3]>, u64, Option<([u64; 2], bool)>);

/// What a model is made of while it is read.
struct Making<'a> {
    game: &'a Game,
    meshes: HashMap<String, Result<Rc<rdm::Model>, String>>,
    /// The simpler ones, by the finest, whether it is a cloth and what covers them: many parts have
    /// the same.
    simpler: HashMap<(String, bool, Option<[Vec<Option<u32>>; LEVELS]>), Option<stills::Read>>,
    /// Where the looks of a list of materials begin: parts share them.
    looks: HashMap<(LooksOf, ([u64; 4], bool)), usize>,
    /// How many numbers a model can get (`model_number`); None: not found, and told.
    numbers: Option<u32>,
    /// Which of its windows are lit at night.
    windows: Option<u8>,
    /// The random number of what is added now.
    lot: u32,
    /// Its number, for the colours that it wears of a palette.
    number: u32,
    dyes: Dyes,
    /// The parts of the day in which it is there what is added now.
    slices: Vec<i64>,
    /// The colour of the part that is made now.
    tone: Tone,
    /// Which object of a scene is added now, and which of its parts.
    object: usize,
    part: usize,
    stands: Stands,
    /// What covers the simpler meshes of the part that is made now.
    covers: Option<Rc<Covers>>,
    /// What damage burns holes into, and the number of that part in it.
    burns: Burns,
    burnt: Option<u32>,
}

impl<'a> Making<'a> {
    fn new(game: &'a Game) -> Self {
        Self {
            game,
            meshes: HashMap::new(),
            simpler: HashMap::new(),
            looks: HashMap::new(),
            slices: Vec::new(),
            tone: Tone::default(),
            object: 0,
            part: 0,
            stands: Stands::default(),
            covers: None,
            burns: Burns::default(),
            burnt: None,
            numbers: None,
            windows: None,
            lot: 0,
            number: 0,
            dyes: Dyes::default(),
        }
    }

    fn mesh(&mut self, name: &str) -> Result<Rc<rdm::Model>, String> {
        let read = || {
            let bytes = self.game.bytes(name)?;
            let own = rdm::read(&bytes, false).map_err(|problem| match problem {
                rdm::Problem::AnimationOnly => format!("{name}: {ONLY_MOVES}"),
                rdm::Problem::Broken(why) => format!(
                    "{name} holds no mesh that can be read ({} B, an empty or damaged .rdm): {why}",
                    bytes.len()
                ),
            })?;
            Ok(Rc::new(own))
        };
        self.meshes.entry(name.to_owned()).or_insert_with(read).clone()
    }
}

impl Model {
    /// Whether anything of it moves, so that there is something to play and to stop: the rule of
    /// `is_moving` in app/mesh_viewer.py. A lamp that moves hangs on joints, and those have a
    /// time. The clouds that drift over it belong to the light and are not asked for here.
    pub fn has_motion(&self) -> bool {
        self.plays.loops.is_some()
            || self.smoke.is_some()
            || self.lava.is_some()
            || self.cloths.is_some()
            || self.looks.iter().any(runs)
    }

    /// Lamps, smoke and fire on joints go with what those move. *numbers*: of each triangle what it is of.
    pub fn carries(&mut self, numbers: &[u32]) {
        let Some(living) = &self.living else { return };
        let own = living.carriers(living.lamps(), self, numbers);
        let effects = living.carriers(living.effects(), self, numbers);
        let bones = living.bones(0.0);
        let place_of = |own: &Hook| living.where_is(own, 0.0, &bones);
        if let Some(lamps) = &mut self.lamps {
            lamps.carried_by(own);
            lamps.settles(place_of);
        }
        if let Some(smoke) = &mut self.smoke {
            smoke.carried_by(effects);
            smoke.settles(place_of);
        }
    }

    /// The entry that places the runs of that placement: first what stands still, then what
    /// moves on joints (`Living::join`).
    pub fn placed(&self, placement: u32) -> Option<&Placed> {
        self.entries.get(*self.drawn.get(placement as usize)?)
    }

    /// The .rdm or .cfg *name* of the *game*, in the light of a studio.
    /// *opening*: what it plays at first and who is at it.
    pub fn of(game: &Game, name: &str, opening: &Opening) -> Result<Self, String> {
        Self::made(game, name, opening, &[])
    }

    /// These objects of the *game*, each as it appears of itself and where it stands. What all of
    /// them play together cannot be chosen.
    pub fn of_scene(game: &Game, all: &[(Stand, Opening)], picks: Picks) -> Result<Self, String> {
        opening_times::starts();
        let picks = Picks { level: picks.level, ..Picks::default() };
        let mut own = Self::made(game, SCENE, &Opening { picks, ..Opening::default() }, all)?;
        (own.plays.sequences, own.plays.models) = Default::default();
        own.plays.stands = Arc::new(all.iter().map(|own| own.0.clone()).collect());
        Ok(own)
    }

    /// What was saved in Blender: *pieces* where they stand, whose groups name their *looks*.
    pub fn of_saved(
        game: &Game,
        name: &str,
        pieces: &[([f64; 16], Mesh)],
        looks: Vec<Material>,
        pictures: HashMap<String, Vec<u8>>,
    ) -> Result<Self, String> {
        let mut making = Making::new(game);
        let mut found = Self::none(game, name);
        let looks = Rc::new(looks);
        for (place, mesh) in pieces {
            // It stands as it is seen; `add` turns it round once more.
            let mut place = *place;
            if is_mirrored(game.which) {
                (0..4).for_each(|column| place[4 * column] *= -1.0);
            }
            let own = rdm::Model {
                meshes: vec![mesh.clone()],
                materials: Vec::new(),
                skeleton: Vec::new(),
                is_skinned: false,
            };
            found.add((name, &own), &looks, &place, &mut making);
        }
        found.pictures = pictures;
        found.ends(name)
    }

    /// Nothing yet of that *name*.
    fn none(game: &Game, name: &str) -> Self {
        Self {
            times: opening_times::of(name),
            path: name.into(),
            numbers: Vec::new(),
            each: EACH,
            rest: Vec::new(),
            swept: Vec::new(),
            more: Vec::new(),
            living: None,
            plays: Plays::default(),
            first_like: Vec::new(),
            holes: Vec::new(),
            hole_numbers: Vec::new(),
            fillings: Vec::new(),
            gated_holes: Vec::new(),
            closing: None,
            stains: None,
            owner: None,
            dither: None,
            blocks: Vec::new(),
            runs: Vec::new(),
            entries: Vec::new(),
            drawn: Vec::new(),
            which: Some(game.which),
            folder: Some(game.folder.clone()),
            plot: Vec::new(),
            area: ground::Area::default(),
            day: None,
            lamps: None,
            tiny: None,
            stills: None,
            smoke: None,
            waits: false,
            faces: Default::default(),
            cloths: None,
            swaying: Swaying::default(),
            tinted: Vec::new(),
            shakes: None,
            struck: HashMap::new(),
            destroyed: None,
            explosion: None,
            thrown: Thrown::default(),
            planned: None,
            flown: Vec::new(),
            dust: Stuff::new(game, name)
                .map_err(|why| crate::window::say(&format!("no dust: {why}")))
                .ok(),
            looks: Vec::new(),
            only_simpler: HashMap::new(),
            files: Vec::new(),
            objects: Vec::new(),
            slices: Vec::new(),
            pictures: HashMap::new(),
            waters: Waters::default(),
            rules: SurfaceRules::default(),
            rooms: None,
            rocks: None,
            winds: None,
            water_shader: None,
            surface_shader: None,
            burning: None,
            surround: None,
            standing: Vec::new(),
            colors: Vec::new(),
            mirror: None,
            samples: None,
            over_time: None,
            lava: None,
            low: [f64::INFINITY; 3],
            high: [f64::NEG_INFINITY; 3],
            depth: 0.0,
        }
    }

    fn made(
        game: &Game,
        name: &str,
        opening: &Opening,
        scene: &[(Stand, Opening)],
    ) -> Result<Self, String> {
        opening_times::took("before the parts");
        steps::goes(Step::Finds, 0, 0);
        let mut making = Making::new(game);
        let mut found = Self::none(game, name);
        let mut early = Files::new();
        making.numbers = model_number::count(game)
            .map_err(|why| {
                crate::window::say(&format!("NOT FOUND, no window is lit at night: {why}"))
            })
            .ok();
        if name.to_lowercase().ends_with(".cfg") {
            let parts = match scene {
                [] => gathered(name, opening, Place::default(), game),
                all => together(
                    all.iter().map(|(at, own)| gathered(&at.cfg, own, at.place(), game)).collect(),
                ),
            };
            let own = parts.all.iter().flat_map(|own| own.materials.iter());
            let more = parts.all.iter().flat_map(|own| &own.covers).flat_map(|own| &own.more);
            let named = early_pictures::named(own.chain(more));
            opening_times::took("finding the parts");
            let puts = || found.add_parts((name, opening), parts, &mut making, scene);
            early = early_pictures::beside(game, &named, puts).1;
            let side = if is_mirrored(game.which) { -1.0 } else { 1.0 };
            let own = match scene {
                [] => Markers::read(name, game),
                all => scene::markers(
                    &all.iter()
                        .map(|own| (own.0.clone(), Markers::read(&own.0.cfg, game)))
                        .collect::<Vec<_>>(),
                ),
            };
            let turned = |own: &Outline| own.iter().map(|&[x, z]| [side * x, z]).collect();
            let builds = own.of_kind(markers::BUILDS).map(turned);
            found.plot = ground::plot(&builds.collect::<Vec<_>>());
            found.plays.markers = Arc::new(own);
        } else {
            let mesh = making.mesh(name).map_err(|why| nothing::of_mesh(game, name, why))?;
            let own = anno_files::lone::dressed(name, &mesh, game);
            if let Some(own) = &own {
                crate::journal::tells(&own.from);
                found.plays.from.clone_from(&own.from);
            }
            let materials = Rc::new(own.map_or(Vec::new(), |own| own.materials));
            found.add((name, &mesh), &materials, &UNMOVED, &mut making);
        }
        opening_times::took("rest of the parts");
        found.is_effect(name, game);
        steps::goes(Step::Reads, 0, 0);
        found.read_pictures(game, early);
        opening_times::took("pictures");
        if !found.standing.is_empty() {
            let ground = opening.picks.height();
            found.surround = Surround::read(game, &found.standing, &found.looks, ground);
        }
        found.tints();
        opening_times::took("surround, tints");
        let cut = found.holes.len();
        found.ends(name).map_err(|why| {
            // A favorite or a recent object can name what an update of the game took away.
            if scene.is_empty() && game.bytes(name).is_err() {
                return format!("{name}: it is not in the installed game");
            }
            nothing::why(game, name).or_else(|| nothing::only_cuts(cut)).unwrap_or(why)
        })
    }

    /// How far the explosion of a mine or a shell reaches, which is much larger than its model: only
    /// for a file of the game's effects, a house is not seen from further off for its smoke. What
    /// the sequence shows, as far as the box goes that the .cfg states (`Extent`, not `MeshExtent`).
    fn goes_off(&self, name: &str, game: &Game) -> Option<[[f64; 3]; 2]> {
        let smoke = self.smoke.as_ref().filter(|_| nothing::is_of_effects(name))?;
        let [low, high] = smoke.reach()?;
        let [least, most] = nothing::own_box(game, name).unwrap_or([low, high]);
        let own = |axis: usize| [low[axis].max(least[axis]), high[axis].min(most[axis])];
        let ends = [0, 1, 2].map(own);
        let is_box = ends.iter().all(|own| own[0] < own[1]);
        is_box.then(|| [0, 1].map(|end| ends.map(|own| own[end])))
    }

    /// Without a model, but with particles: a triangle without a face reaches as far as they do,
    /// so that the camera finds them, and what plays once is repeated (app/effect_only.py).
    fn is_effect(&mut self, name: &str, game: &Game) {
        if !self.first_like.is_empty() {
            self.waits = false;
            if let Some([low, high]) = self.goes_off(name, game) {
                let at = |corner: usize, axis: usize| [low, high][corner >> axis & 1][axis] as f32;
                self.swept.extend((0..8).map(|own| [0, 1, 2].map(|axis| at(own, axis))));
            }
            return;
        }
        // A river of lava has told how far it reaches.
        let flows = self.lava.is_some().then_some([self.low, self.high]);
        let (seen, again) = match &mut self.smoke {
            Some(smoke) => {
                let own = || smoke.reach().or_else(|| nothing::own_box(game, name));
                (flows.or_else(own), smoke.repeats(0.0))
            }
            None if self.waits => (flows.or_else(|| nothing::own_box(game, name)), 0.0),
            None => (flows, 0.0),
        };
        let Some([low, high]) = seen else { return };
        let corner = |own: [f64; 3]| own.map(|at| at as f32);
        let mesh = Mesh {
            positions: vec![corner(low), corner(high), corner(low)],
            normals: vec![[0.0, 1.0, 0.0]; 3],
            indices: vec![0, 1, 2],
            groups: vec![rdm::Group { material: 0, first: 0, count: 3 }],
            ..Mesh::default()
        };
        let material = self.looks.len();
        self.looks.push(plain([0.0; 3]));
        self.add_mesh((&mesh, &[]), &UNMOVED, false, |_| Some(material));
        if self.each != EACH {
            // What hangs on bones is there without a corner: these stand still beside it.
            Living::widens(self);
        }
        self.plays.summary = NO_MODEL.into();
        if self.smoke.is_none() && self.waits {
            self.plays.summary += " · its effects play in another sequence: pick one";
        }
        if again > 0.0 {
            self.plays.summary +=
                &format!(" · plays once in the game; repeated here every {again:.1} s");
        }
    }

    /// All of it is there: what can be told of the whole.
    fn ends(mut self, name: &str) -> Result<Self, String> {
        if self.first_like.is_empty() {
            return Err(format!("{name}: no triangles"));
        }
        self.sums_up();
        let own = self.looks.iter().enumerate();
        let finest = own.filter(|own| !self.only_simpler.contains_key(&own.0)).map(|own| own.1);
        if let Some(own) = unshipped::told(name, finest) {
            crate::journal::tells(&format!("NOT FOUND: {own}"));
        }
        let mut triangles = vec![0; self.looks.len()];
        for own in &self.blocks {
            triangles[own.material] += own.corners.len() / 3;
        }
        if self.plays.summary.starts_with(NO_MODEL) {
            triangles.fill(0); // its one triangle is there for the camera alone
        }
        self.plays.parts =
            Arc::new(titles::groups(&self.looks, (&self.files, &self.objects), &triangles));
        Ok(self)
    }

    /// How large it is, before what was placed.
    fn sums_up(&mut self) {
        if self.plays.summary.starts_with(NO_MODEL) {
            return;
        }
        let is_there = |own: &String| self.pictures.contains_key(&own.to_lowercase());
        let has_picture = |own: &Material| own.diffuse.as_ref().is_some_and(is_there);
        let looks =
            self.looks.iter().enumerate().filter(|own| !self.only_simpler.contains_key(&own.0));
        let textured = looks.filter(|own| has_picture(own.1)).count();
        let triangles = thousands(self.first_like.len() / 3);
        let own = format!("{triangles} triangles · {textured} textured materials");
        let placed = std::mem::take(&mut self.plays.summary);
        self.plays.summary = if placed.is_empty() { own } else { format!("{own}  |  {placed}") };
    }

    /// All cores read them, each once. What cannot be read is told when it is wanted.
    fn read_pictures(&mut self, game: &Game, early: Files) {
        let told = |why| crate::journal::tells(&format!("NOT FOUND: {why}"));
        self.samples = Samples::chosen(game).map_err(told).ok().flatten();
        if TimeRules::is_chosen(game.which) {
            let needs = TimeRules::read(game)
                .and_then(|own| over_time::sources(game, &own).map(|texts| (own, texts)));
            let why = |why| {
                let instead = "the card smooths the edges";
                crate::journal::tells(&format!("NOT FOUND, {instead}: {why}"));
            };
            self.over_time = needs.map_err(why).ok();
        }
        self.rules = SurfaceRules::read(game);
        for own in &self.rules.missing {
            crate::journal::tells(&format!("NOT FOUND: {own}"));
        }
        let told = |why| crate::journal::tells(&format!("NOT FOUND, no water is drawn: {why}"));
        self.water_shader = WaterShader::read(game).map_err(told).ok();
        let covers = SurfaceShader::read(game);
        for own in &covers.missing {
            crate::journal::tells(&format!("NOT FOUND, what needs it does nothing: {own}"));
        }
        self.surface_shader = Some(covers);
        let told = |why| {
            crate::journal::tells(&format!("NOT FOUND, no wind moves anything: {why}"));
            WindText::still()
        };
        self.winds = (!crate::stays("wind")).then(|| WindText::read(game).unwrap_or_else(told));
        if self.looks.iter().any(|own| own.layers.room.is_some()) {
            // The exe names what the artists worked on, as the .cfg do.
            self.rooms = game.shaders().rooms.clone().and_then(|own| {
                let wall = game.pick(&own.wall);
                if wall.is_none() {
                    let what = "NOT FOUND, no rooms behind windows";
                    crate::journal::tells(&format!("{what}: {}", own.wall));
                }
                Some(Rooms { wall: wall?, ..own })
            });
        }
        if self.looks.iter().any(|own| own.stone.is_some()) {
            let told =
                |why| crate::journal::tells(&format!("NOT FOUND, the rocks stay plain: {why}"));
            self.rocks = stone_text(game).map_err(told).ok();
        }
        let water = || self.looks.iter().filter_map(|own| own.layers.water.as_ref());
        if water().next().is_some() {
            self.waters = Waters::read(game);
            for own in &self.waters.missing {
                crate::journal::tells(&format!("NOT FOUND: {own}"));
            }
        }
        // In Anno 117 polished walls mirror as well.
        if water().next().is_some() || game.which == Which::Anno117 {
            let told = |why| crate::journal::tells(&format!("NOT FOUND, no mirror: {why}"));
            let is_on = mirror_rules::is_on(game);
            self.mirror = is_on.then(|| MirrorRules::read(game).map_err(told).ok()).flatten();
        }
        let shared = &self.waters;
        let shared = [&shared.foam, &shared.noise].into_iter().flatten();
        let shared = shared.chain(shared_waves(&self.waters));
        if self.looks.iter().any(|own| matches!(own.dye, Dye::Owner { .. })) {
            let told =
                |why| crate::journal::tells(&format!("NOT FOUND, no colour of an owner: {why}"));
            self.owner = game.owner_color().map_err(told).ok();
        }
        if self.looks.iter().any(|own| own.zeros != anno_files::zeros::Zeros::default()) {
            if let Err(why) = anno_files::zeros::picture(game) {
                crate::journal::tells(&format!("NOT FOUND, its parts are not drawn: {why}"));
                let lacks = |own: &&mut Material| own.zeros != anno_files::zeros::Zeros::default();
                self.looks.iter_mut().filter(lacks).for_each(|own| own.alpha = Alpha::Cut);
            }
        }
        if self.looks.iter().any(|own| own.thin != Thin::Whole) {
            let pattern = crate::fading::pattern(game);
            self.dither = pattern.map_err(|why| crate::journal::tells(&why)).ok();
        }
        opening_times::took("rules for the surface");
        let [masks, own] = early_pictures::named(self.looks.iter());
        let wall = self.rooms.iter().map(|own| &own.wall);
        let wanted = shared.chain(wall).map(|name| name.to_lowercase()).chain(own);
        let wanted: HashSet<String> = wanted.collect();
        let mut files = early_pictures::files(wanted.union(&masks), game);
        let late = game.named(files.keys().filter(|name| !early.contains_key(*name)));
        let late = late.into_iter().filter_map(|(file, bytes)| Some((file, bytes.ok()?)));
        for (file, bytes) in early_pictures::cut(game, early.into_iter().chain(late).collect()) {
            // Only a file with several names is copied: those of the Hippodrome are 1.3 GB.
            let Some(mut names) = files.remove(&file) else { continue };
            let Some(last) = names.pop() else { continue };
            self.pictures.extend(names.into_iter().map(|own| (own, bytes.clone())));
            self.pictures.insert(last, bytes);
        }
    }

    /// The lava rivers of a volcano or a River asset of Anno 117.
    fn add_lava(&mut self, opening: &Opening, game: &Game) {
        if game.which != Which::Anno117 || opening.assets.is_empty() {
            return;
        }
        let sequence = opening.picks.sequence.or(opening.starts);
        let read = || {
            let Some(lava) = Lava::of(game, &opening.assets, sequence)? else { return Ok(None) };
            let texts = anno_render::lava::Texts::read(game, &lava.numbers)?;
            Ok::<_, String>(Some((lava, texts)))
        };
        let own = read().inspect_err(|why| {
            crate::journal::tells(&format!("NOT FOUND, no flowing lava: {why}"));
        });
        self.lava = own.ok().flatten();
        if let Some((lava, _)) = &self.lava {
            crate::journal::tells(&lava.told);
            if self.numbers.is_empty() {
                [self.low, self.high] = lava.bounds();
            }
        }
    }

    /// The parts *found* of the .cfg with that *name*. What is left out is told.
    fn add_parts(
        &mut self,
        (name, opening): (&str, &Opening),
        mut found: Parts,
        making: &mut Making,
        scene: &[(Stand, Opening)],
    ) {
        let (mut on_joints, mut drawn) = (0, 0);
        let mut shown = unshipped::Drawn::default();
        let mut reads = Reads::new(making.game)
            .map_err(|why| crate::window::say(&format!("nothing moves for itself: {why}")))
            .ok();
        if let Some(reads) = &mut reads {
            let mut moves = |part: usize| moves(&found, part, making);
            self.plays = Plays::of((name, opening), &found, &mut moves, reads);
            if !scene.is_empty() {
                let objects: Vec<_> = scene.iter().map(|own| (&own.0, &own.1)).collect();
                self.plays.sounds = Arc::new(heard_in_scene(&objects, &found, &mut moves));
            }
        }
        opening_times::took("sequences and sounds");
        if let Some(own) = opening.picks.model.and_then(|own| self.plays.models.get(own)) {
            crate::plays::only(own, name, &mut found);
        }
        // After the list of models, whose names stay those of the .cfg.
        self.plays.ships.clone_from(&opening.ships);
        self.plays.are_troops = opening.are_troops;
        self.plays.levels = crate::plays::takes_level(opening.picks.level, &mut found, making.game);
        self.standing = std::mem::take(&mut found.standing);
        self.lamps = Lamplight::of(&found, making.game);
        self.smoke = Smoke::of(&found, making.game);
        self.waits = found.waiting > 0;
        let game = making.game;
        let root = reads.as_mut().filter(|_| scene.is_empty()).and_then(|own| own.root(name).ok());
        let stands = scene
            .iter()
            .map(|own| Some((reads.as_mut()?.root(&own.0.cfg).ok()?, own.0.place().matrix())));
        let mut roots: Vec<_> = stands.collect();
        if scene.is_empty() {
            roots.push(root.clone().map(|own| (own, UNMOVED)));
        }
        self.stills = Stills::read(game, &roots);
        self.closing = Closing::read(game).inspect_err(|why| crate::journal::tells(why)).ok();
        let stains = Stains::read(game).inspect_err(|why| crate::journal::tells(why));
        self.stains = stains.ok().flatten();
        self.tiny = root.and_then(|own| Tiny::read(game, &own.0, self.closing));
        opening_times::took("lamps, smoke, rules of the levels");
        let mut loom = Loom::new(game, &found, &mut |name| making.mesh(name).ok());
        opening_times::took("cloth");
        self.add_lava(opening, making.game);
        let mut figure =
            reads.as_mut().map(|reads| moving(name, &found, reads, making, loom.as_ref()));
        if let Some(figure) = &mut figure {
            burns_what_moves(figure, &found, making);
            self.puts_on_ground(figure, &found, making);
        }
        opening_times::took("what moves");
        let taken = |number: usize| figure.as_ref().is_some_and(|own| own.taken[number]);
        // First all holes: a decal of the ground may come before the pool that is in it.
        // The hole of what waits for a state is there while that part is drawn (technique CutOut): Anno 117 0x1424b4110
        // asks 0x142325120 for every pass, Anno 1800 0x141ed5410 draws its models with the mask 40h.
        let stays = |own: &(usize, &Part)| !taken(own.0) || waits(own.1) && own.1.turns.is_empty();
        for (at, part) in found.all.iter().enumerate().filter(stays) {
            let cuts = part.materials.iter().any(|own| own.cuts_ground);
            if cuts
                && part.hung.is_empty()
                && let Ok(own) = making.mesh(&part.mesh)
            {
                let (matrix, mirrored) = (part.place.matrix(), is_mirrored(making.game.which));
                own.meshes
                    .iter()
                    .for_each(|own| self.cuts(own, &part.materials, &matrix, mirrored));
                let number = self.tiny.as_mut().map_or(0, |tiny| tiny.adds_hole(part, &own));
                let number = self.gates_hole(number, taken(at).then_some(at));
                self.hole_numbers.resize(self.holes.len(), number);
            }
        }
        self.sorts_holes();
        opening_times::took("holes");
        for (number, part) in found.all.iter().enumerate() {
            steps::goes(Step::Prepares, number, found.all.len());
            making.slices.clone_from(&part.time_slices);
            making.tone = tone_of(part, making.game);
            (making.object, making.part) = (part.object, number);
            making.stands = Stands::of(part, making.game);
            making.covers.clone_from(&part.covers);
            // Its own number, whatever is drawn before it.
            let lot = Dice::of(&format!("{name} {number}")).roll();
            making.lot = lot;
            making.windows = making.numbers.map(|all| model_number::windows(lot, all));
            making.number = making.numbers.map_or(0, |all| lot % all.max(1));
            let before = drawn;
            if taken(number) {
                drawn += 1;
            } else if !part.hung.is_empty() {
                on_joints += 1; // a decal: it would stand in a wrong place
            } else if part.kind == Kind::Decal {
                let (matrix, mut square) = (part.place.matrix(), flat_square());
                let side = if is_mirrored(making.game.which) { -1.0 } else { 1.0 };
                let is_ground = part.materials.first().is_some_and(|own| own.origin.is_ground);
                let left = is_ground.then(|| holes::left_of(&matrix, side, &self.holes));
                if let Some(left) = left.flatten() {
                    square.meshes = vec![flat(&left)];
                }
                let first = self.blocks.len();
                self.add(("", &square), &part.materials, &matrix, making);
                if let Some(tiny) = &mut self.tiny {
                    let blocks = first..self.blocks.len();
                    let fades = vec![false; blocks.len()]; // it has no shadow
                    tiny.add(blocks, (game, part), &square, fades, Goes::Not);
                }
                if is_ground {
                    self.fills(part, (&matrix, side), making);
                }
                drawn += 1;
            } else {
                let cloth = loom.as_mut().filter(|_| part.kind == Kind::Cloth);
                let woven = cloth.as_ref().and_then(|own| own.mesh(&part.mesh));
                match woven.map_or_else(|| making.mesh(&part.mesh), Ok) {
                    Ok(mesh) => {
                        if let Some(loom) = cloth {
                            let first = (self.numbers.len() / EACH) as u32;
                            loom.hangs(number, part, first, &hanging(part, game.which));
                        }
                        let side = if is_mirrored(making.game.which) { -1.0 } else { 1.0 };
                        making.burnt = (part.kind == Kind::Model)
                            .then(|| making.burns.adds(game, part, Some(side)))
                            .flatten();
                        let first = self.blocks.len();
                        let worn = self.add(
                            (&part.mesh, &mesh),
                            &part.materials,
                            &part.place.matrix(),
                            making,
                        );
                        self.has_simpler(first..self.blocks.len(), (part, &mesh), worn, making);
                        making.burnt = None;
                        if let Some(tiny) = &mut self.tiny {
                            let looks = &self.looks;
                            let effect = |own: &Block| looks[own.material].effect.as_str();
                            let fades = |own| tiny.has_fading_shadow(game, effect(own));
                            let fades = self.blocks[first..].iter().map(fades);
                            let fades = fades.collect();
                            let blocks = first..self.blocks.len();
                            tiny.add(blocks, (game, part), &mesh, fades, Goes::Not);
                        }
                        drawn += 1;
                    }
                    Err(problem) => crate::journal::tells(&format!("NOT DRAWN: {problem}")),
                }
            }
            if drawn > before && unshipped::Drawn::lacks(&part.materials) {
                let mesh = making.mesh(&part.mesh).ok();
                shown.adds(&part.materials, mesh.as_ref().map(|own| own.meshes.as_slice()));
            } else {
                shown.whole += drawn - before;
            }
        }
        self.burning = std::mem::take(&mut making.burns).done(game);
        opening_times::took("still parts and their simpler meshes");
        if scene.is_empty() {
            self.plays.ground = Reach::of(self.depth, opening.limits);
        }
        // What moves on joints is numbered behind what stands still.
        let moving = figure.iter().flat_map(|own| own.taken.iter().enumerate());
        self.drawn.extend(moving.filter(|own| *own.1).map(|own| own.0));
        self.entries = found
            .all
            .iter()
            .map(|own| Placed {
                cfg: own.cfg.clone(),
                kind: own.kind,
                entry: own.entry,
                container: own.container,
                blows_itself: own.sheet.as_ref().is_some_and(|own| own.blows_itself),
            })
            .collect();
        let mut figure = figure;
        self.flown = figure.as_ref().map(Figure::flown).unwrap_or_default();
        if let Some(own) = figure.as_mut().filter(|own| own.flies() > 0.0) {
            // Its dust flies again with it.
            let takes = own.flies();
            own.flies_again(self.smoke.as_mut().map_or(takes, |smoke| smoke.repeats(takes)));
        }
        self.plays.loops = self.plays.whole(figure.as_ref().and_then(Figure::loops));
        let sequence = self.plays.picks.sequence.or(self.plays.usual);
        let timing = figure.as_ref().and_then(Figure::timing);
        self.plays.timing =
            timing.map(|(speed, scale, is_looped)| Timing { sequence, speed, scale, is_looped });
        self.plays.joints = figure.as_ref().map_or(0, Figure::joints);
        self.plays.tracks = figure.as_ref().map_or(0, Figure::tracks);
        steps::goes(Step::Joins, 0, 0);
        let first = (self.numbers.len() / EACH) as u32; // of the figure
        let hung = figure.as_ref().map(|own| own.cloths.clone()).unwrap_or_default();
        let plants = figure.as_ref().map(|own| own.plants.clone()).unwrap_or_default();
        let logos = figure.as_mut().map(|own| std::mem::take(&mut own.logos)).unwrap_or_default();
        let looks = self.looks.len();
        let small = figure.as_mut().map(|own| std::mem::take(&mut own.blocks_of));
        let first_block = self.blocks.len();
        opening_times::took("-");
        self.living = figure.and_then(|own| Living::join(self, own));
        opening_times::took("joining what moves");
        let has_figure = self.living.is_some();
        for (at, places) in logos.iter().filter(|_| has_figure) {
            self.shows_logos((first + at) as usize, places);
        }
        for (number, at, look) in plants.into_iter().filter(|_| has_figure) {
            self.plants_that_move(
                name,
                (number, &found.all[number]),
                (looks + look, first + at),
                making,
            );
        }
        if let Some(small) = small.filter(|_| has_figure && !crate::stays("moving")) {
            let own = (&found, small, first_block);
            self.leaves_small(own, &mut reads, making, loom.as_ref());
        }
        opening_times::took("how small what moves is");
        if let Some(loom) = &mut loom {
            for (number, at) in hung {
                // Its corners are in its own space there, and the bones bring them to their place.
                loom.hangs(number, &found.all[number], first + at, &UNMOVED);
            }
        }
        self.cloths = loom.and_then(Loom::ends);
        if let Some(lamps) = &mut self.lamps {
            lamps.hangs(self.living.as_ref().map_or(&[], Living::lamps));
        }
        if let Some(smoke) = &mut self.smoke {
            smoke.hangs(self.living.as_ref().map_or(&[], Living::effects));
        }
        let heads = self.living.as_ref().map_or(0, Living::heads);
        if heads > 0 {
            crate::journal::tells(&format!("{heads} people, each at their place"));
        }
        let (all, missing) = (found.all.len(), found.missing.len());
        let not_drawn = found.not_drawn.len();
        let is_whole = shown.whole == all && missing + not_drawn == 0;
        let how = if is_whole { "Complete package" } else { "PARTIAL" };
        self.plays.lost = missing;
        self.plays.summary = format!("{how} · {drawn}/{all} placed");
        if missing > 0 {
            self.plays.summary += &format!(" · {missing} missing");
        }
        if not_drawn > 0 {
            self.plays.summary += &format!(" · {not_drawn} not drawn");
        }
        let lacks = shown.told();
        if let Some(own) = &lacks {
            self.plays.summary += &format!(" · {own}");
        }
        found.missing.iter().for_each(|own| crate::journal::tells(&format!("NOT FOUND: {own}")));
        found.not_drawn.iter().for_each(|own| crate::journal::tells(&format!("NOT DRAWN: {own}")));
        crate::journal::tells(&format!(
            "{} of {} parts drawn{}; {on_joints} hang on joints, {} belong to a time of \
             the day; {} more wait for a state that is not raised",
            shown.whole,
            found.all.len(),
            lacks.map(|own| format!(", {own}")).unwrap_or_default(),
            found.all.iter().filter(|own| !own.time_slices.is_empty()).count(),
            found.hidden
        ));
    }

    /// What moves is left out by its size too. *small*: the blocks of each part of the list *found* that moves, counted
    /// from the block *first* on.
    fn leaves_small(
        &mut self,
        (found, small, first): (&Parts, Vec<(usize, Range<usize>)>, usize),
        reads: &mut Option<Reads>,
        making: &mut Making,
        loom: Option<&Loom>,
    ) {
        let Some(tiny) = &mut self.tiny else { return };
        let mut whose = HashMap::new();
        for person in &found.people {
            let root = person.actor.cfg.as_ref().and_then(|cfg| reads.as_mut()?.root(cfg).ok());
            let is_excused = root.is_some_and(|own| tiny.is_excused(&own.0));
            whose.extend(person.parts.clone().map(|number| (number, is_excused)));
        }
        let square = Rc::new(flat_square());
        for (number, blocks) in small {
            let part = &found.all[number];
            let mesh = match part.kind {
                Kind::Decal => Some(square.clone()),
                Kind::Cloth => loom.and_then(|own| own.mesh(&part.mesh)),
                _ => None,
            };
            let Some(mesh) = mesh.or_else(|| making.mesh(&part.mesh).ok()) else { continue };
            let goes = match whose.get(&number) {
                Some(&is_excused) => Goes::With { number, is_excused },
                None if part.hung.is_empty() && part.turns.is_empty() => Goes::Not,
                None => Goes::Along(number),
            };
            let blocks = first + blocks.start..first + blocks.end;
            let effect = |own: &Block| self.looks[own.material].effect.as_str();
            let fades = |own| tiny.has_fading_shadow(making.game, effect(own));
            let fades = self.blocks[blocks.clone()].iter().map(fades).collect();
            tiny.add(blocks, (making.game, part), &mesh, fades, goes);
        }
    }

    /// Note what of a *mesh* with those *materials* cuts the ground away.
    fn cuts(&mut self, mesh: &Mesh, materials: &[Material], matrix: &[f64; 16], mirrored: bool) {
        let is_hole = |slot: u32| materials.get(slot as usize).is_some_and(|own| own.cuts_ground);
        for group in mesh.groups.iter().filter(|own| is_hole(own.material)) {
            let (first, count) = (group.first as usize, group.count as usize);
            let own = mesh.indices.get(first..first + count).unwrap_or_default();
            let place = |number: u32| {
                let [x, y, z] = mesh.positions[number as usize].map(f64::from);
                let [x, _, z, _] = moved(matrix, [x, y, z]);
                [if mirrored { -x } else { x }, z]
            };
            self.holes.extend(own.as_chunks::<3>().0.iter().map(|own| own.map(place)));
        }
    }

    /// The number of a hole that is there only while that *part* is shown; *number*: the one that it has, 0 for none.
    fn gates_hole(&mut self, number: u8, part: Option<usize>) -> u8 {
        let Some(part) = part else { return number };
        // Those of `Tiny` count up from 1, these down from the last.
        let free = u8::MAX - self.gated_holes.len().min(usize::from(u8::MAX - 1)) as u8;
        let own = if number > 0 { number } else { free };
        self.gated_holes.push((own, part));
        own
    }

    /// The smallest holes first. What two share belongs to the later one: it is open as long as one of them is.
    fn sorts_holes(&mut self) {
        let size = |number: u8| {
            let own = self.tiny.as_ref().map_or(f64::INFINITY, |own| own.hole_size(number));
            // One that a state closes comes before those that stay open.
            let is_gated = self.gated_holes.iter().any(|own| own.0 == number);
            if is_gated { own.min(f64::MAX) } else { own }
        };
        let holes = self.holes.iter().copied().zip(self.hole_numbers.iter().copied());
        let mut all: Vec<(f64, Cutout, u8)> =
            holes.map(|(own, number)| (size(number), own, number)).collect();
        // Those of one hole stay together, also beside another of the same size.
        all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.2.cmp(&b.2)));
        (self.holes, self.hole_numbers) =
            all.into_iter().map(|(_, own, number)| (own, number)).unzip();
    }

    /// Make the pieces of that *part*, ground, that belong into holes which close with the distance. Each has a look of
    /// its own, which knows its hole.
    fn fills(&mut self, part: &Part, (matrix, side): (&[f64; 16], f64), making: &mut Making) {
        let last = self.hole_numbers.iter().copied().max().unwrap_or(0);
        for number in 1..=last {
            let of = |own: &u8| *own == number;
            let Some(first) = self.hole_numbers.iter().position(of) else { continue };
            let end = first + self.hole_numbers[first..].iter().take_while(|own| of(own)).count();
            let inside = holes::inside(matrix, side, &self.holes[first..end], &self.holes[end..]);
            if inside.is_empty() {
                continue;
            }
            let mut square = flat_square();
            square.meshes = vec![flat(&inside)];
            let first = self.blocks.len();
            self.add(("", &square), &Rc::new(part.materials.to_vec()), matrix, making);
            self.fillings.push((first..self.blocks.len(), number));
        }
    }

    /// Put *own* of that *file* there, moved by *matrix*, with the *materials* of its slots. Which
    /// looks are its own: those, and behind them what only its simpler meshes have
    /// (`Covers::more`).
    fn add(
        &mut self,
        (file, own): (&str, &rdm::Model),
        materials: &Rc<Vec<Material>>,
        matrix: &[f64; 16],
        making: &mut Making,
    ) -> Range<usize> {
        let covers = making.covers.clone();
        let more = covers.as_ref().map_or(&[][..], |own| &own.more[..]);
        let used = own.meshes.iter().flat_map(|mesh| &mesh.groups).map(|own| own.material + 1);
        // The games leave out the part of a MODEL that has no material.
        let slots = if covers.is_some() { 0 } else { used.max().unwrap_or(1) as usize };
        let all = || materials.iter().chain(more);
        let first = if materials.len() < slots {
            let first = self.looks.len(); // it has more slots than materials
            self.looks.extend(materials.iter().cloned());
            self.looks.resize_with(first + slots, || plain(PLAIN));
            first
        } else {
            // What has no such windows can share its looks with all others.
            let has_windows = all().any(|own| own.night_glow.is_some());
            let windows = making.windows.filter(|_| has_windows);
            let has_colors = all().any(|own| matches!(own.dye, Dye::Palette { .. }));
            let number = if has_colors { making.number } else { 0 };
            // The mirrored sky of Anno 1800 is on a box that stands around its model.
            let has_box = all().any(|own| own.sky_box.is_some());
            let side = if is_mirrored(making.game.which) { -1.0 } else { 1.0 };
            let at = [side * matrix[12], matrix[13], matrix[14]];
            // How long a decal is by its depth: relief on it needs that.
            let long = |column: usize| length(&matrix[4 * column..][..3]);
            let (wide, deep) = (long(0), long(2));
            let has_relief = |own: &Material| own.layers.relief.is_some();
            let is_flat = file.is_empty() && wide * deep > 0.0;
            let lies = is_flat && materials.iter().any(has_relief);
            let aspect = if lies { wide / deep } else { 1.0 };
            let place = has_box.then(|| at.map(f64::to_bits));
            let has_edge = is_flat && materials.iter().any(|own| own.layers.edge.is_some());
            // vsDecalBase: it lies across the grid when its width runs as far along z as along x.
            let apart = (matrix[2].abs() - matrix[0].abs()).abs();
            let across = self.rules.across.is_some_and(|least| apart < least);
            let stands = has_edge.then_some(([wide, deep], across));
            let size = stands.map(|(half, across)| (half.map(f64::to_bits), across));
            let place = (place, aspect.to_bits(), size);
            // Props have a colour by the number of their object.
            let shades = all().map(|own| own.colors.len()).max().unwrap_or(0);
            let randoms = making.game.shaders().prop_colors.map(|own| own.randoms);
            let randoms = randoms.filter(|_| shades > 0);
            let shade = randoms.map(|all| making.lot % all.max(1) % shades as u32);
            let burnt =
                making.burnt.filter(|_| all().any(|own| making.game.shaders().burns(&own.effect)));
            let place = (place, shade, burnt);
            let key = (Rc::as_ptr(materials), making.slices.clone(), (windows, number), place);
            let key = (key, making.tone.bits());
            *making.looks.entry(key).or_insert_with(|| {
                let first = self.looks.len();
                let finest = first..first + materials.len();
                let only = (finest.end..).take(more.len());
                self.only_simpler.extend(only.map(|own| (own, finest.clone())));
                for own in all() {
                    for problem in &own.missing {
                        crate::journal::tells(&format!(
                            "NOT FOUND: {problem}, a texture of {}",
                            own.name
                        ));
                    }
                    let mut own = Material { night_group: windows, ..own.clone() };
                    if !own.colors.is_empty() {
                        let at = shade.unwrap_or(0) as usize % own.colors.len();
                        own.color = own.colors[at];
                    }
                    let lies = looks::is_decal(&own);
                    making.tone.on(&mut own, lies);
                    if let Some(relief) = &mut own.layers.relief {
                        relief.aspect = aspect;
                    }
                    if let Some(edge) = &mut own.layers.edge {
                        edge.stands = stands;
                    }
                    own.burnt = burnt.filter(|_| making.game.shaders().burns(&own.effect));
                    if let Some([x, y, z, _]) = own.sky_box.as_mut() {
                        (*x, *y, *z) = (at[0] + side * *x, at[1] + *y, at[2] + *z);
                    }
                    self.looks.push(own);
                }
                if has_colors {
                    making.dyes.wear(&mut self.looks[first..], number, making.game);
                }
                first
            })
        };
        self.files.resize(self.looks.len(), file.into());
        self.objects.resize(self.looks.len(), making.object);
        self.slices.resize(self.looks.len(), making.slices.clone());
        let worn = first..first + all().count().max(slots);
        let (begins, before) = (self.first_like.len() as u32 / 3, self.blocks.len());
        self.puts((own, &worn), matrix, making, true);
        let (part, ends) = (self.runs.len() as u32, self.first_like.len() as u32 / 3);
        if ends > begins {
            let own = &self.blocks[before..];
            let look = |block: &Block| &self.looks[block.material];
            let sways = own.iter().filter(|block| look(block).sway.is_some());
            let first = look(&own[0]);
            let paving = first.origin.is_ground || first.effect.ends_with(PAVING);
            self.drawn.push(making.part);
            self.runs.push(Run {
                triangles: begins..ends,
                part,
                placement: part,
                swaying: sways.map(|block| block.corners.len() as u32 / 3).sum(),
                copied: false,
                paving,
            });
        }
        worn
    }

    /// Put the meshes of *own* there, whose groups have the looks *worn* by their numbers. *deep*:
    /// how deep they reach is noted; else only what follows the ground is asked where it stands.
    fn puts(
        &mut self,
        (own, worn): (&rdm::Model, &Range<usize>),
        matrix: &[f64; 16],
        making: &Making,
        deep: bool,
    ) {
        let mirrored = is_mirrored(making.game.which);
        let mine = &self.looks[worn.clone()];
        let follows: Vec<_> = mine.iter().map(|own| own.follow).collect();
        let drawn: Vec<_> = mine.iter().map(looks::is_seen).collect();
        let look =
            |slot: usize| drawn.get(slot).is_some_and(|own| *own).then_some(worn.start + slot);
        let goes =
            |own: &rdm::Group| follows.get(own.material as usize).is_some_and(Option::is_some);
        for mesh in &own.meshes {
            let corner = self.numbers.len() / EACH;
            let asks = deep || mesh.groups.iter().any(goes);
            let stood = if asks { self.stood(mesh, &follows, matrix, making) } else { Vec::new() };
            self.add_mesh((mesh, &stood), matrix, mirrored, look);
            self.sways(mesh, matrix, (worn, corner), mirrored);
        }
    }

    /// Make the simpler meshes of a *part* that stands still, which has those *blocks*, the last
    /// ones, and the looks *worn*.
    fn has_simpler(
        &mut self,
        blocks: Range<usize>,
        (part, finest): (&Part, &rdm::Model),
        worn: Range<usize>,
        making: &mut Making,
    ) {
        let Some(first) = self.blocks[blocks.clone()].first().map(|own| own.corners.start) else {
            return;
        };
        let Some(mut stills) = self.stills.take() else { return };
        let covers = stills::covers(part).map(|own| own.parts.clone());
        let (game, name) = (making.game, (part.mesh.clone(), part.kind == Kind::Cloth, covers));
        let read = making.simpler.entry(name).or_insert_with(|| stills.of(game, part, finest));
        let Some(read) = read.clone() else {
            self.stills = Some(stills);
            return;
        };
        let matrix = part.place.matrix();
        let cuts =
            read.1.iter().map(|(level, own)| (*level, self.cut(own, &worn, &matrix, making)));
        let cuts: Vec<_> = cuts.collect();
        // What only a simpler mesh is covered with is a block without a corner in the finest one.
        for own in cuts.iter().flat_map(|own| &own.1.blocks) {
            if self.blocks[blocks.start..].iter().all(|other| other.material != own.material) {
                self.blocks.push(Block { corners: first..first, ..own.clone() });
            }
        }
        let side = if is_mirrored(making.game.which) { -1.0 } else { 1.0 };
        stills.add(blocks.start..self.blocks.len(), (game, part, side), &read.0, cuts);
        self.stills = Some(stills);
    }

    /// A simpler mesh of what `add` has put there, made in the same way. *worn*: its looks.
    fn cut(
        &mut self,
        own: &rdm::Model,
        worn: &Range<usize>,
        matrix: &[f64; 16],
        making: &Making,
    ) -> Cut {
        let numbers = std::mem::take(&mut self.numbers);
        let first_like = std::mem::take(&mut self.first_like);
        let blocks = std::mem::take(&mut self.blocks);
        let colors = std::mem::take(&mut self.colors);
        let sways = std::mem::take(&mut self.swaying);
        let tinted = std::mem::take(&mut self.tinted);
        // How large it is and how deep it reaches are those of the finest.
        let (low, high, depth) = (self.low, self.high, self.depth);
        self.puts((own, worn), matrix, making, false);
        (self.low, self.high, self.depth) = (low, high, depth);
        Cut {
            numbers: std::mem::replace(&mut self.numbers, numbers),
            first_like: std::mem::replace(&mut self.first_like, first_like),
            blocks: std::mem::replace(&mut self.blocks, blocks),
            colors: std::mem::replace(&mut self.colors, colors),
            sways: std::mem::replace(&mut self.swaying, sways),
            tinted: std::mem::replace(&mut self.tinted, tinted),
        }
    }

    /// The same for a *part* that is in the figure, such as a prop that grows with the distance: the
    /// wind and the colour that `add` gives to those that stand still. *first*: its first look and corner.
    fn plants_that_move(
        &mut self,
        name: &str,
        (number, part): (usize, &Part),
        first: (usize, u32),
        making: &mut Making,
    ) {
        let randoms = making.game.shaders().prop_colors.map_or(1, |own| own.randoms.max(1));
        let lot = Dice::of(&format!("{name} {number}")).roll() % randoms;
        let worn = first.0..first.0 + part.materials.len();
        for look in &mut self.looks[worn.clone()] {
            if let Some(color) = look.colors.get(lot as usize % look.colors.len().max(1)) {
                look.color = *color;
            }
        }
        let Ok(own) = making.mesh(&part.mesh) else { return };
        let mirrored = is_mirrored(making.game.which);
        let mut corner = first.1 as usize;
        for mesh in &own.meshes {
            self.sways(mesh, &part.place.matrix(), (&worn, corner), mirrored);
            corner += mesh.positions.len();
        }
    }

    /// The map over the island that colours plants of Anno 1800 (prop_plant.fx:491-505), which is
    /// as many units wide as it has pixels.
    fn tints(&mut self) {
        let (looks, pictures) = (&self.looks, &self.pictures);
        let mut maps = HashMap::new(); // most plants have the same
        let mut puts = |(look, places): &Tinted, into: &mut Swaying| {
            let Some(own) = &looks[*look].tint else { return };
            let read = || {
                let bytes = pictures.get(&own.map.to_lowercase());
                let map = bytes.and_then(|own| Pixels::read(own, u32::MAX));
                if map.is_none() {
                    crate::journal::tells(&format!("NOT DRAWN: {}, colours of plants", own.map));
                }
                map
            };
            let Some(map) = maps.entry(own.map.to_lowercase()).or_insert_with(read) else { return };
            let [wide, high] = [map.across as f64, map.down as f64];
            for &(corner, [x, z]) in places {
                let seen = map.between(x / wide * own.tiling, 1.0 - z / high * own.tiling);
                let color = [0, 1, 2].map(|at| (1.0 + (seen[at] - 1.0) * own.intensity) as f32);
                into.colors(corner, color, false);
            }
        };
        let all = std::mem::take(&mut self.tinted);
        all.iter().for_each(|own| puts(own, &mut self.swaying));
        if let Some(stills) = &mut self.stills {
            stills.tints(puts);
        }
    }

    /// Note which corners of *mesh* are of a plant, or have ripples of the wind. *worn*: its looks;
    /// *first*: its first corner.
    fn sways(
        &mut self,
        mesh: &Mesh,
        matrix: &[f64; 16],
        (worn, first): (&Range<usize>, usize),
        mirrored: bool,
    ) {
        let side = if mirrored { -1.0 } else { 1.0 };
        let stands = Planted { mesh, matrix, side, first };
        for group in &mesh.groups {
            let Some(at) = worn.clone().nth(group.material as usize) else { continue };
            let look = &self.looks[at];
            let own = mesh.indices.iter().skip(group.first as usize).take(group.count as usize);
            let Some(sway) = &look.sway else {
                if let Some(ripples) = &look.layers.ripples {
                    let sheets = match ripples.kind {
                        RippleKind::Model { mesh_intensity, .. } if mesh_intensity != 0.0 => {
                            let corners: Vec<u32> = own.clone().copied().collect();
                            let rows = upright(matrix).0;
                            let normal = |at: u32| {
                                let own = mesh.normals.get(at as usize).copied();
                                let own = own.unwrap_or_default().map(f64::from);
                                unit(rows.map(|row| dot(row, own)))
                            };
                            sheets(&corners, |at| stands.place(at as usize), normal)
                        }
                        _ => HashMap::new(),
                    };
                    self.swaying.add_ripples(ripples.kind, &stands, own.copied(), &sheets);
                }
                continue;
            };
            self.swaying.add(sway, &stands, own.clone().copied());
            // prop_decal_detail.fx: the colours of its corners, which are stored blue first.
            if let Some(share) = look.object_color {
                for &corner in own.clone() {
                    let Some(&[blue, green, red, _]) = mesh.colors.get(corner as usize) else {
                        continue;
                    };
                    let color = [red, green, blue].map(|own| f32::from(own) / 255.0 * share as f32);
                    self.swaying.colors(first + corner as usize, color, true);
                }
            }
            if look.tint.is_some() && look.effect.ends_with("prop_plant.fx") {
                let places = own.map(|&corner| {
                    let place = mesh.positions[corner as usize].map(f64::from);
                    let [x, _, z, _] = moved(matrix, place);
                    (first + corner as usize, [x, z])
                });
                self.tinted.push((at, places.collect()));
            }
        }
    }

    /// The parts of the *figure* that only turn, grow or come and go lie on the ground like those
    /// that stand still.
    fn puts_on_ground(&mut self, figure: &mut Figure, found: &Parts, making: &mut Making) {
        for (number, first) in std::mem::take(&mut figure.grounded) {
            let part = &found.all[number];
            making.stands = Stands::of(part, making.game);
            let mesh = match part.kind {
                Kind::Decal => Ok(Rc::new(flat_square())),
                _ => making.mesh(&part.mesh),
            };
            let matrix = part.place.matrix();
            let follows: Vec<_> = part.materials.iter().map(|own| own.follow).collect();
            let (Ok(mesh), Some(out)) = (mesh, back(&matrix)) else { continue };
            let mut first = first as usize;
            for mesh in &mesh.meshes {
                let lowered = self.stood(mesh, &follows, &matrix, making);
                for (at, drop) in lowered.into_iter().enumerate().filter(|own| own.1 != 0.0) {
                    // Straight down, in the space of its mesh.
                    let corner = &mut figure.numbers[(first + at) * EACH..][..3];
                    let down = [out[4], out[5], out[6]];
                    corner.iter_mut().zip(down).for_each(|own| *own.0 -= (own.1 * drop) as f32);
                }
                first += mesh.positions.len();
            }
        }
    }

    /// How much lower the ground has each corner of a *mesh*; empty: none of them. Notes how deep
    /// it reaches with what keeps its height. *follows*: how each of its materials follows the
    /// ground.
    fn stood(
        &mut self,
        mesh: &Mesh,
        follows: &[Option<Follow>],
        matrix: &[f64; 16],
        making: &Making,
    ) -> Vec<f64> {
        let (own, which) = (making.stands, making.game.which);
        let height = |at: usize| moved(matrix, mesh.positions[at].map(f64::from))[1];
        let mut lowered = Vec::new();
        for group in &mesh.groups {
            let first = group.first as usize;
            let corners = mesh.indices.get(first..first + group.count as usize);
            let corners = corners.unwrap_or_default().iter().map(|&at| at as usize);
            let follow = follows.get(group.material as usize).copied().flatten();
            // Without colors nothing says how much a corner follows: it keeps its height.
            let follow =
                follow.filter(|own| !mesh.colors.is_empty() || !own.is_weighted && !own.has_pivots);
            let (mut keeps, mut lowest) = (follow.is_none(), 0.0_f64);
            for at in corners {
                let y = height(at);
                lowest = lowest.min(y);
                let Some(follow) = follow else { continue };
                let color = mesh.colors.get(at).copied().unwrap_or([0; 4]);
                let [drop, weight] = own.lowers(follow, color, which, y, matrix[13]);
                keeps |= weight < 1.0;
                if drop != 0.0 {
                    lowered.resize(mesh.positions.len(), 0.0);
                    lowered[at] = drop;
                }
            }
            if keeps && !own.goes_along {
                self.depth = self.depth.max(-lowest);
            }
        }
        lowered
    }

    /// Turn, tile and move the texture places of *mesh*, whose corners begin with *before*, as its
    /// materials say (ApplyUVTransform).
    fn map_places(&mut self, mesh: &Mesh, before: u32, material: impl Fn(usize) -> Option<usize>) {
        let of = |group: &rdm::Group| {
            self.looks.get(material(group.material as usize)?)?.surface.mapping
        };
        let maps: Vec<Option<Mapping>> = mesh.groups.iter().map(of).collect();
        if maps.iter().all(Option::is_none) {
            return;
        }
        let shared = mapped(mesh, &maps, |corner, [u, v]| {
            let own = (before + corner) as usize * EACH + 3;
            self.numbers[own..own + 2].copy_from_slice(&[u, v]);
        });
        if shared > 0 {
            crate::journal::tells(&format!(
                "NOT DRAWN: {shared} corners have two materials that place their textures differently"
            ));
        }
    }

    /// The corners from *first* on have these *places* on the logo of an owner.
    fn shows_logos(&mut self, first: usize, places: &[[f32; 2]]) {
        let end = (first + places.len()) * COLORED_EACH;
        if self.colors.len() < end {
            self.colors.resize(end, 0.0);
        }
        let rows = self.colors[first * COLORED_EACH..].as_chunks_mut::<COLORED_EACH>().0;
        for (row, place) in rows.iter_mut().zip(places) {
            if row[1] == 0.0 {
                *row = colored([u8::MAX; 4]);
            }
            row[2..4].copy_from_slice(place);
        }
    }

    /// *mirrored*: x is turned round, and with it the way in which the corners of a triangle
    /// follow each other. *material*: the number of a slot's look, None: it is not drawn.
    fn add_mesh(
        &mut self,
        (mesh, lowered): (&Mesh, &[f64]),
        matrix: &[f64; 16],
        mirrored: bool,
        material: impl Fn(usize) -> Option<usize>,
    ) {
        let side = if mirrored { -1.0 } else { 1.0 };
        let (normals, turned) = upright(matrix);
        let turns = mirrored != turned;
        let before = (self.numbers.len() / EACH) as u32;
        let asks = |own: usize| self.looks.get(own).is_some_and(layered::asks_for_colors);
        let groups = mesh.groups.iter().filter_map(|own| material(own.material as usize));
        if !mesh.colors.is_empty() && groups.into_iter().any(asks) {
            self.colors.resize(before as usize * COLORED_EACH, 0.0);
            self.colors.extend(mesh.colors.iter().flat_map(|&own| colored(own)));
        }
        let shows = |own: usize| self.looks.get(own).is_some_and(|own| own.logo.is_some());
        let mut groups = mesh.groups.iter().filter_map(|own| material(own.material as usize));
        if groups.any(shows) {
            self.shows_logos(before as usize, &mesh.second_uvs);
        }
        let (mut low, mut high) = (self.low, self.high);
        self.numbers.extend(mesh.positions.iter().enumerate().flat_map(|(at, &corner)| {
            let [x, y, z, _] = moved(matrix, corner.map(f64::from));
            let y = y - lowered.get(at).copied().unwrap_or(0.0);
            let place = [side * x as f32, y as f32, z as f32];
            let normal = mesh.normals.get(at).copied().unwrap_or([0.0; 3]).map(f64::from);
            let [across, up, out] = unit(normals.map(|row| dot(row, normal))).map(|own| own as f32);
            for axis in 0..3 {
                low[axis] = low[axis].min(f64::from(place[axis]));
                high[axis] = high[axis].max(f64::from(place[axis]));
            }
            let [x, y, z] = place;
            let [u, v] = mesh.uvs.get(at).copied().unwrap_or([0.0; 2]);
            [x, y, z, u, v, side * across, up, out]
        }));
        (self.low, self.high) = (low, high);
        self.map_places(mesh, before, &material);
        for group in &mesh.groups {
            let Some(material) = material(group.material as usize) else { continue };
            let begins = self.first_like.len() as u32;
            let (mut low, mut high) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
            let own = mesh.indices.iter().skip(group.first as usize).take(group.count as usize);
            self.first_like.extend(own.map(|&number| before + number));
            for corners in self.first_like[begins as usize..].chunks_exact_mut(3) {
                if turns {
                    corners.swap(1, 2);
                }
            }
            for &number in &self.first_like[begins as usize..] {
                let place = &self.numbers[number as usize * EACH..][..3];
                for axis in 0..3 {
                    low[axis] = low[axis].min(place[axis]);
                    high[axis] = high[axis].max(place[axis]);
                }
            }
            let (low, high) = (low.map(f64::from), high.map(f64::from));
            self.blocks.push(Block {
                material,
                corners: begins..self.first_like.len() as u32,
                copies: None,
                middle: std::array::from_fn(|axis| 0.5 * (low[axis] + high[axis])),
            });
        }
    }
}

/// How the space of its own, in which the cloth of a *part* that stands still is stepped, comes into the view.
fn hanging(part: &Part, which: Which) -> [f64; 16] {
    let mut side = UNMOVED;
    if is_mirrored(which) {
        side[0] = -1.0;
    }
    times(&side, &part.place.matrix())
}

/// Tell for every corner of *mesh* where on the texture it is by the map of its group. How many
/// belong to groups with different maps; those keep the first.
pub fn mapped(mesh: &Mesh, maps: &[Option<Mapping>], mut put: impl FnMut(u32, [f32; 2])) -> usize {
    let mut taken: HashMap<u32, usize> = HashMap::new();
    let mut shared = HashSet::new();
    for (number, (group, map)) in mesh.groups.iter().zip(maps).enumerate() {
        let rows = map.map(|own| own.matrix());
        for &corner in mesh.indices.iter().skip(group.first as usize).take(group.count as usize) {
            if let Some(&other) = taken.get(&corner) {
                if maps[other] != *map {
                    shared.insert(corner);
                }
                continue;
            }
            taken.insert(corner, number);
            let (Some([a, b, c, d, u, v]), Some(own)) = (rows, mesh.uvs.get(corner as usize))
            else {
                continue;
            };
            let [x, y] = own.map(f64::from);
            put(corner, [(a * x + b * y + u) as f32, (c * x + d * y + v) as f32]);
        }
    }
    shared.len()
}

/// The attributes of the scene shader that the colours of a corner go into, and how many numbers.
pub const COLORED: [(u32, u8); 2] = [(6, 2), (8, 4)];
pub const COLORED_EACH: usize = 6;

/// 8: the way of the wind of a corner that has only colours (scene.vert, plant_wind).
pub fn colored([red, .., alpha]: [u8; 4]) -> [f32; COLORED_EACH] {
    let [red, alpha] = [red, alpha].map(|own| f32::from(own) / 255.0);
    [1.0, 8.0, 0.0, 0.0, red, alpha]
}

fn length(own: &[f64]) -> f64 {
    own.iter().map(|own| own * own).sum::<f64>().sqrt()
}

/// How a matrix turns the normals: the rows of what they are multiplied by (its cofactors, so
/// that uneven sizes are right too), and whether it turns things inside out.
fn upright(matrix: &[f64; 16]) -> ([[f64; 3]; 3], bool) {
    let [a, b, c] = [0, 1, 2].map(|column| [0, 1, 2].map(|row| matrix[4 * column + row]));
    let columns = [cross(b, c), cross(c, a), cross(a, b)];
    let inside_out = dot(a, columns[0]) < 0.0;
    let side = if inside_out { -1.0 } else { 1.0 };
    ([0, 1, 2].map(|row| columns.map(|own| side * own[row])), inside_out)
}

/// Whether the viewer sees the models of the game from the other side: x is turned round. Each
/// game was checked on its own, with writing that reads backwards without it: "WELCOME" of
/// entrance_03 in Anno 1800 and "Carolus'" of misc/charles/c_sign_01 in Anno 117
/// (package_glb.uses_anno_1800_mesh_mirror).
pub fn is_mirrored(which: Which) -> bool {
    match which {
        Which::Anno1800 | Which::Anno117 => true,
    }
}

/// What is left of the square of a decal: these triangles, turned to the left along x and z.
fn flat(left: &[[[f64; 2]; 3]]) -> Mesh {
    let corners: Vec<[f32; 2]> =
        left.iter().flatten().map(|own| own.map(|own| own as f32)).collect();
    let count = corners.len() as u32;
    let numbers = (0..count / 3).flat_map(|own| [3 * own, 3 * own + 2, 3 * own + 1]);
    Mesh {
        positions: corners.iter().map(|&[x, z]| [x, 0.0, z]).collect(),
        normals: vec![[0.0, 1.0, 0.0]; corners.len()],
        uvs: corners.iter().map(|&[x, z]| [0.5 + 0.5 * x, 0.5 - 0.5 * z]).collect(),
        indices: numbers.collect(),
        groups: vec![rdm::Group { material: 0, first: 0, count }],
        ..Mesh::default()
    }
}

fn shared_waves(own: &Waters) -> Option<&String> {
    own.waves.as_ref().map(|own| &own.0)
}

/// What a decal lies on: from -1 to 1 along x and z, seen from above. Its picture runs with x
/// and against z (`parts::Kind::Decal`).
pub fn flat_square() -> rdm::Model {
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let mesh = Mesh {
        positions: corners.map(|[x, z]| [x, 0.0, z]).to_vec(),
        normals: vec![[0.0, 1.0, 0.0]; 4],
        uvs: corners.map(|[x, z]: [f32; 2]| [0.5 + 0.5 * x, 0.5 - 0.5 * z]).to_vec(),
        indices: vec![0, 2, 1, 0, 3, 2],
        groups: vec![rdm::Group { material: 0, first: 0, count: 6 }],
        ..Mesh::default()
    };
    rdm::Model {
        meshes: vec![mesh],
        materials: Vec::new(),
        skeleton: Vec::new(),
        is_skinned: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_wall_does_not_move_and_a_belt_does() {
        let wall = plain([0.5; 3]);
        assert!(!runs(&wall));
        let mut belt = wall;
        belt.layers.scroll = Some(0.25);
        assert!(runs(&belt));
    }
}
