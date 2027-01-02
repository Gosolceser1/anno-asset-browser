//! The model on the card, and the light that it is seen in.
use std::cell::Cell;
use std::cell::OnceCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::ffi::c_void;
use std::ops::Range;
use std::sync::Arc;

use anno_cloth::strips::Look;
use anno_crowd::hologram::Scan;
use anno_effects::pushed::Stander;
use anno_effects::ruins::Ruins;
use anno_effects::shape::{Pose, Way};
use anno_effects::small::Lights;
use anno_files::daylight::Hour;
use anno_files::dirt_117::Dirt;
use anno_files::environment::{Cube, Skies};
use anno_files::ghost_noise::GhostNoise;
use anno_files::lamp_light::Shining as LampShining;
use anno_files::mirror_rules::{MirrorRules, Size};
use anno_files::particle_shadow::ParticleShadow;
use anno_files::shadow::ShadowRules;
use anno_files::smooth_shine::SmoothShine;
use anno_files::style_marks::{self, JudgedBy};
use anno_files::water::Waters;
use anno_files::whole_object_117;
use anno_render::bits::{Bits, BitsPass};
use anno_render::collapse::{self, Collapse};
use anno_render::contact_shade::ContactShade;
use anno_render::corner_shade::CornerShade;
use anno_render::cutouts::{NUMBERS, Openings};
use anno_render::finish::Finish;
use anno_render::gl::{Gl, TEXTURE_2D, TEXTURE0};
use anno_render::lamp_shadows_117;
use anno_render::lava::Rivers;
use anno_render::light::{Light, settings, side_of};
use anno_render::lines::Lines;
use anno_render::looks::{self, Looks, Shared};
use anno_render::matrix::{Point, back, times};
use anno_render::mirror::Mirror;
use anno_render::planned::Planned;
use anno_render::probes::{Probes, Surroundings};
use anno_render::renderer::Reflects;
use anno_render::renderer::{Frame, HALF, Marks, Renderer, Spot, Tells, Verdict, tells, wires};
use anno_render::ripples::Ripples;
use anno_render::scene::{Block, Corners, Material, Settings, Stream, Value};
use anno_render::sky_cubes::SkyCubes;
use anno_render::sky_mix::SkyMix;
use anno_render::smooth_shine;
use anno_render::sun::Shining;
use anno_render::sun_box;
use anno_render::sun_parts::{Camera, Cut};
use anno_render::textures::Textures;
use anno_render::usual;
use anno_render::waves::Waves;
use anno_sound::happens::What;

use crate::burn::bits::{self, Bit};
use crate::burn::loose::{self, Loose};
use crate::burn::points::Solid;
use crate::camera::Matrix;
use crate::card::address;
use crate::carried::{Moved, ground_pose};
use crate::daylight::{Day, Timed};
use crate::early_pictures::Leaving;
use crate::figure::orders::OnCard;
use anno_render::trail::Trail;

use crate::cloth::{Blasts, Cloths, Laid};
use crate::cloudy::Cloudy;
use crate::figure::hook::Hook;
use crate::hanging_sheets;
use crate::ifo_lines::Colored;
use crate::lamplight::Lamplight;
use crate::limit::Without;
use crate::living::{self, Living};
use crate::model::{COLORED, COLORED_EACH, Model, is_mirrored};
use crate::models_117::Look as Away;
use crate::moves::Moves;
use crate::noises::{By, Moment};
use crate::opening_times;
use crate::pieces::Pieces;
use crate::places::{self, Table};
use crate::planned::{Held, Plans};
use crate::slicing::{self, Shape};
use crate::smoke::{Around, Smoke};
use crate::stills::Stills;
use crate::style_view::verdict;
use crate::sun_goes::SunGoes;
use crate::swaying::{Blowing, Gale};
use crate::tiny::Tiny;
use crate::turns;
use crate::wishes::{Time, Wishes};
use anno_files::turning::View;
use anno_files::wind::Wind;
use anno_render::particles::{Particles, Stands, waves};
use anno_render::studio::Studio;
use anno_render::sun_shadow::SunShadow;

/// The attributes with the fifth to sixteenth bone of a corner, as in scene_skinned.vert.
pub const MORE_BONES: [(u32, u8); 6] = [(10, 4), (11, 4), (12, 4), (13, 4), (14, 4), (15, 4)];
// The sun of a studio has shadows with narrow edges (app/gl_viewer.py, render): how soft they are,
// in pixels of the map, and how often it is asked.
const STUDIO_SOFTNESS: f32 = 2.2;
const STUDIO_SAMPLES: i32 = 12;

const BONES: [f32; 3] = [1.0, 0.62, 0.18]; // orange, as in the Python viewer
/// What the end of a name says of a light.
const NIGHT: &str = "night";

/// The light that the user wants, from that *of the game* or from a studio.
fn seen_in(of_game: Option<&Light>, wishes: &Wishes) -> Result<Light, String> {
    match (wishes.studio(of_game.is_some()), of_game) {
        // The camera does not matter as long as the light stays with the world.
        (Some(studio), _) => Ok(studio.light(&[0.0; 16])),
        (None, Some(own)) => Ok(own.clone()),
        (None, None) => Err("there is no light".into()),
    }
}

pub struct Shown {
    /// `Model::dither`.
    pattern: Option<[f32; 2]>,
    /// How far the eye stands from what it looks at.
    pub eye: f64,
    pub light: Light,
    /// How the dirt on what is damaged looks (Anno 117).
    dirt: Option<(Dirt, u32)>,
    /// `SurfaceRules::windows`.
    windows: Option<[Option<[f64; 3]>; 2]>,
    /// The light of the game with its sun where it stands, while the user lets that go with the camera.
    unbound: Option<Light>,
    /// Whether that sun holds where it is, for a show or a film, and the second of the picture.
    pub holds_sun: (bool, f64),
    sun_goes: SunGoes,
    /// The projection that the scene is drawn with when it is not quite that of the camera.
    pub shifted: Option<Matrix>,
    /// That of the camera itself, when *shifted* is there.
    pub straight: Option<Matrix>,
    /// The studio that makes the light; None: the game.
    pub studio: Option<Studio>,
    /// Whether its own lamps shine.
    has_lamps: bool,
    smoke: Option<Smoke>,
    /// The bones of the picture, for the smoke that goes with one.
    posed: Vec<[f32; 16]>,
    /// And all of the last one.
    stood: OnceCell<Vec<[f32; 16]>>,
    /// What the card poses the bones with (Anno 117); None: the processor does.
    on_card: Option<OnCard>,
    /// The materials that the user hides, and those that are there only at some hours.
    hidden: BTreeSet<usize>,
    slices: Vec<Vec<i64>>,
    hour: Hour,
    /// What only simpler meshes are covered with is hidden with all of these, which the finest one
    /// shows.
    only_simpler: HashMap<usize, Vec<usize>>,
    /// Its edges are drawn, and not its faces.
    wires: bool,
    /// What colours tell instead of light.
    tells: Tells,
    /// The picture of colours of each material.
    pictures: Vec<Option<String>>,
    /// What the style check found of these pictures, once it was asked.
    judged: Option<Arc<style_marks::Marks>>,
    judges: Option<JudgedBy>,
    lines: Lines,
    /// How the sun of the game casts shadows; None: it casts none.
    shadow: Option<(ShadowRules, Cut)>,
    /// The lowest and the highest corner of the whole.
    room: [[f64; 3]; 2],
    renderer: Renderer,
    /// The small waves of Anno 1800, if it has water with them.
    waves: Option<Waves>,
    /// Those of Anno 117.
    ripples: Option<Ripples>,
    lava: Option<Rivers>,
    /// It has water, lava, or a picture or a sheet that moves by the clock alone.
    flows: bool,
    /// How a show moves the ground that it flows on.
    lava_pose: Option<Matrix>,
    /// The sky that shines back, by the time of its day.
    skies: Vec<(Time, SkyCubes)>,
    /// The sky of Anno 1800, blended for the hour, and which one is wanted.
    mix: Option<SkyMix>,
    mixed: Option<Skies>,
    /// The time that it is; None: another light than the game's.
    time: Option<Time>,
    mirror: Option<Mirror>,
    /// How a bent surface limits its gloss.
    gloss_exponent: Option<f64>,
    shine: Option<SmoothShine>,
    /// The clock by which people and the shadows of lamps come and go (`ticks`).
    clock: f64,
    is_117: bool,
    /// The picture has the game's x the other way round.
    is_mirrored: bool,
    tiny: Option<Tiny>,
    /// How many dots the last picture had.
    dots: f64,
    /// To compare (--still effects): those that are too small are drawn too.
    keeps_effects: bool,
    /// Particles do not get fewer from far away. For checks.
    keeps_particles: bool,
    /// The holes in the ground, their picture on the card, and what closes them.
    holes: Option<(Openings, u32)>,
    fillings: Vec<(Range<usize>, u8)>,
    gated_holes: Vec<(u8, usize)>,
    closing: Option<crate::fading::Closing>,
    /// What of `wear` its models show as dirt.
    stains: Option<anno_files::hurt::Stains>,
    /// Of each hole how much the distance and its state leave open; one that is not here is whole.
    open_holes: HashMap<u8, [f32; 2]>,
    stills: Option<Stills>,
    /// Where the camera stands, and whether every part is wanted as fine and whole as it is.
    seen_from: Option<(Point, f64, bool)>,
    /// How much of the whole object is not there from so far away; 1: nothing of it is drawn
    /// (`is_gone`).
    object_gone: f32,
    /// How many materials there are.
    looks: usize,
    moves: Moves,
    /// The small things on the pieces: the number of the first, and the piece of each.
    things: (u32, Vec<u32>),
    /// The first corner of each block, and how far its middle is from its place now.
    away: HashMap<u32, Way>,
    begins: Vec<u32>,
    /// What moves for itself.
    living: Option<Living>,
    /// Its flags, sails and ropes.
    cloths: Option<Cloths>,
    /// What drifts through the light of the sun.
    cloudy: Option<Cloudy>,
    /// The wind of its plants; None: nothing sways.
    blowing: Option<Blowing>,
    on_smoke: Option<ParticleShadow>,
    /// The soft darkening around it and the light that its walls throw back.
    probes: Option<Probes>,
    /// How much of it a show has broken (`Show::wear`).
    pub wear: f64,
    /// What a show adds to the wind.
    pub gale: Option<Gale>,
    /// How fast its time runs, 1 for as always: slow motion, or what the user chose.
    pub pace: f64,
    /// The blasts of a show that are on their way, in the space of the view (`Show::blasts`),
    /// the size of the model, and -1 where the game's x is the other way round.
    pub blasts: (Vec<[f64; 4]>, f64, f64),
    /// The same with the shaking of the ground, which only its plants feel (`Show::sways`).
    pub sways: Vec<[f64; 4]>,
    /// What banners feel of them (`Show::flaps`).
    pub flaps: Vec<[f64; 4]>,
    lamps: Option<Lamplight>,
    /// The second at which what moves for itself was asked last.
    lived: f64,
    /// Where those of an audience are.
    places: Option<Table>,
    /// What cuts it open, and how the edge of a burning hole shines (`burn::edge::glow`).
    cut: Option<Shape>,
    pub glow: [f64; 4],
    /// What else burns away with it now.
    loose: Vec<Loose>,
    /// The bits that fall off it, once there were some.
    bits: Option<(BitsPass, Bits)>,
    /// The hologram that it is now.
    pub scan: Option<Scan>,
    /// How torn the cloth is, 0 to 1: darker and with holes, as the cloth.fx of each game draws it.
    pub cloth_damage: f64,
    /// Which of its burnt holes are open.
    burning: Option<crate::burns::Rule>,
    /// The game's own looks of what is planned.
    plans: Plans,
    /// The materials that have no lines there.
    unlined: Vec<bool>,
    /// What is left out for a moment, to see what it costs.
    pub without: Option<Without>,
    /// How much brighter than usual the last picture was shown, as the eye adapts.
    pub bright: f64,
    /// By what a colour without light is divided in it (`Finish::direct`).
    pub unlit: f64,
}

/// --as-from <metres>: so many times farther than that *place* the object is taken to be.
fn farther(place: Point) -> f64 {
    let from = crate::told("--as-from").next().and_then(|own| own.parse::<f64>().ok());
    from.map_or(1.0, |own| own / crate::simpler::length(place).max(1e-9))
}

/// The way of the wind, how strong it is, and the most that it can be.
pub type Blows = ([f64; 2], f64, f64);

impl Shown {
    /// Whether is drawn too what no part of the sun's map shows, and what no picture does.
    #[cfg(test)]
    pub fn draws_all(&mut self, [casts, seen]: [bool; 2]) {
        (self.renderer.sorts_nothing, self.renderer.draws_beside) = (casts, seen);
        self.renderer.moved(); // the maps are made anew
    }

    /// What of the sun's map is drawn, to see where its time goes.
    #[cfg(test)]
    pub fn sun_costs(&mut self, own: anno_render::sun_sort::Costs) {
        self.renderer.sun_costs = own;
        self.renderer.moved();
    }

    #[cfg(test)]
    pub fn told_of_wind(&self) -> Vec<String> {
        let gl = self.renderer.gl();
        let blowing = self.blowing.as_ref().map(|own| own.settings(gl));
        let cloudy = self.cloudy.as_ref().map(|own| own.settings(gl));
        let all = blowing.into_iter().chain(cloudy).flatten();
        let all = all.filter(|own| ["u_wind", "u_wind_way", "u_cloud_moved"].contains(&&*own.0));
        all.map(|(name, own)| format!("{name} {own:?}")).collect()
    }

    /// Let the card get ready for the objects of this game, while none is shown (`ahead`).
    pub fn prepares(
        &self,
        which: anno_files::game::Which,
        lamps: Option<&lamp_shadows_117::Texts>,
        burnt: Option<&str>,
        collapse: Option<&collapse::Texts>,
    ) {
        self.renderer.prepares(lamps, burnt, collapse);
        // Smoke and fire: who needs them tells why there are none.
        let _ = Particles::new(self.renderer.gl(), which);
    }

    /// What draws a building that is taken away as its game does, with the noise it reads (`collapse`).
    pub fn has_collapse(&mut self, own: collapse::Texts, noise: &GhostNoise) -> Result<(), String> {
        self.renderer.has_collapse(own, noise)
    }

    /// These fall in the pictures that follow, until the next call; false: `has_collapse` was not called or failed.
    /// The small things on their pieces (chimneys, window frames) go with them.
    pub fn collapses(&mut self, all: &[Collapse]) -> bool {
        let whole = |own: &Collapse| Collapse {
            pieces: with_things(&own.pieces, &self.things),
            ..own.clone()
        };
        let all: Vec<Collapse> = all.iter().map(whole).collect();
        self.renderer.collapses(&all)
    }

    /// The same for exactly these: whoever moves the small things says of each whether it falls too.
    pub fn falls_alone(&mut self, all: &[Collapse]) -> bool {
        self.renderer.collapses(all)
    }

    #[cfg(test)]
    pub fn has_lava(&self) -> bool {
        self.lava.is_some()
    }

    #[cfg(test)]
    pub fn tries_all(&self) -> (usize, Vec<String>) {
        self.renderer.tries_all()
    }

    /// One of these after the other, a picture for each; false: none is left.
    pub fn finishes(&self) -> bool {
        self.renderer.finishes()
    }

    /// *day*: None: its game has no light. `seen` has to follow. Has to be called in the thread in which a Card is,
    /// and goes before that.
    pub fn new(
        mut model: Model,
        pieces: &Pieces,
        mut day: Option<&mut Day>,
    ) -> Result<Self, String> {
        let find = |name: &str| address(name).map_or(std::ptr::null(), |own| own.cast::<c_void>());
        // SAFETY: the context stays current in this thread as long as there is a Card.
        let mut renderer = unsafe { Renderer::new(&find) }?;
        opening_times::took("the renderer");
        let sharp = model.rules.sharpness.map(|own| own as f32);
        let mut looks = Looks::new(renderer.gl(), sharp).ok_or("no texture")?;
        looks.owner = model.owner;
        let lineless = model.planned.as_ref().map(|own| own.rules.edges.without.clone());
        let lineless = lineless.unwrap_or_default();
        let has_none = |own: Option<u32>| own.is_some_and(|own| lineless.contains(&own));
        let has_layers = model.looks.iter().any(|own| own.layers.splat.is_some());
        let unlined = model.looks.iter().map(|own| has_none(own.shader)).collect();
        // --still simpler: the finest mesh of all that stands still.
        // --still afar: lamps are not dimmer and particles not fewer from far away.
        // --still small: also what the game leaves out from far away.
        // --still thin: shadows of small parts of Anno 1800 are whole until they go.
        // --still holes: those in the ground of Anno 1800 do not close.
        // --still people: everybody is there, however far away the camera is.
        // --still undepth: the light without the depth before it.
        // --still twice: the depth of Anno 117 is drawn once for the corners and once for the light.
        // --still velocity: how far things of Anno 117 moved has a pass of its own.
        // --still haze: no effect bends what is behind it.
        // --still shimmer: the air over the hot ground of Anno 117 is calm.
        // --still backs: faces that look away from the sun cast a shadow too.
        // --still ground: pictures on the ground come after the models and are pulled before them.
        // --still pull: what lies on something else is pulled toward the camera by a hair, not by the metres of the game.
        // --still halfway: all that fades by the hour is half there.
        // --still half: what is half there in Anno 1800 is whole.
        // --still casts: shadows go by the alpha of the materials, not by the rules of the games.
        // --still torn, half-torn: cloth as on an object without a hit point left, or with half of them.
        // --still [cloth] [plants] [clouds]: without that, to measure what it costs; alone: without all.
        let has_word = std::env::args().any(|word| word == "--still");
        let first = crate::told("--still").next();
        let is_alone = has_word && first.is_none_or(|word| word.starts_with("--"));
        let is_still = |what: &str| is_alone || crate::stays(what);
        if let Some(lamps) = model.lamps.as_mut().filter(|_| is_still("afar")) {
            lamps.afar = None;
        }
        if let Some(smoke) = model.smoke.as_mut().filter(|_| is_still("haze")) {
            smoke.bends_nothing();
        }
        // The wind of plants binds the same picture, but only where something sways and in its game's light.
        let dirt = model.rules.dirt.take().and_then(|own| {
            let noise = Textures::new(renderer.gl(), None).shipped(renderer.gl(), &own.noise);
            if noise.is_none() {
                crate::journal::tells("NOT DRAWN: dirt of damage: its noise is in no known form");
            }
            Some((own, noise?))
        });
        let clouds = day.as_mut().filter(|_| !is_still("clouds")).and_then(|own| own.clouds.take());
        let sways = model.swaying.is_there() && !is_still("plants");
        let breeze = day.as_mut().filter(|own| sways && own.wind.is_some());
        let breeze = breeze.and_then(|own| own.breeze.take());
        let mut swaying = std::mem::take(&mut model.swaying);
        swaying.ends(model.numbers.len() / model.each, &pieces.again);
        let blowing = breeze.and_then(|own| {
            let own = Blowing::new(renderer.gl(), &own.0, own.1);
            if own.is_none() {
                crate::journal::tells(
                    "NOT MOVED: plants: a picture of the wind is in no known form",
                );
            }
            own
        });
        let cloudy = clouds.and_then(|own| {
            let own = Cloudy::new(renderer.gl(), own);
            if own.is_none() {
                crate::journal::tells("NOT DRAWN: clouds: their picture is in no known form");
            }
            own
        });
        opening_times::took("wind of plants, clouds");
        let skies = day.as_mut().map(|own| own.skies()).unwrap_or_default();
        let skies: Vec<_> =
            skies.iter().map(|(time, own)| (*time, SkyCubes::new(renderer.gl(), own))).collect();
        opening_times::took("skies that shine back");
        let mix = day.as_mut().and_then(|own| own.pictures()).and_then(|own| {
            let gl = renderer.gl();
            let pictures = own.map(|own| own.as_ref().map(|own| SkyCubes::new(gl, own)));
            let made = SkyMix::new(gl, pictures);
            made.map_err(|why| crate::journal::tells(&format!("NOT DRAWN: the sky: {why}"))).ok()
        });
        // Anno 117 has no such pictures: its skies on the way from hour to hour come one after the other.
        let mix = mix.or_else(|| {
            let (_, own) = skies.first().filter(|_| skies.len() > 1)?;
            let made = SkyMix::between(renderer.gl(), own);
            made.map_err(|why| crate::journal::tells(&format!("NOT DRAWN: the sky: {why}"))).ok()
        });
        let on_smoke = day.as_ref().and_then(|own| own.on_smoke);
        let on_smoke = on_smoke.filter(|_| !is_still("smoke"));
        let (shadow, shade, ripples) = day.map_or((None, None, None), |day| {
            (day.shadow.take(), day.corners.take(), day.ripples.take())
        });
        let is_wet = |own: &&Block| {
            model.looks.get(own.material).is_some_and(|own| own.layers.water.is_some())
        };
        let wet = model.blocks.iter().filter(is_wet).count();
        let waves = model.waters.waves.as_ref().filter(|_| wet > 0).and_then(|(name, clock)| {
            let made = match model.pictures.get(name) {
                Some(file) => Waves::new(renderer.gl(), file, *clock),
                None => Err(format!("the small waves of the water: {name}")),
            };
            made.map_err(|why| crate::journal::tells(&format!("NOT FOUND: {why}"))).ok()
        });
        let ripples = ripples.filter(|_| wet > 0 && model.waters.is_117).and_then(|rules| {
            let made =
                Ripples::new(renderer.gl(), &rules, model.rules.sharpness.map(|own| own as f32));
            made.map_err(|why| crate::journal::tells(&format!("NOT DRAWN: {why}"))).ok()
        });
        let lava = model.lava.and_then(|(own, texts)| {
            let made = Rivers::new(renderer.gl(), own, &texts);
            made.map_err(|why| crate::journal::tells(&format!("no flowing lava: {why}"))).ok()
        });
        let runs = |own: &Block| {
            let look = model.looks.get(own.material);
            look.is_some_and(|own| own.layers.scroll.is_some() || own.layers.ripples.is_some())
        };
        let flows = wet > 0 || lava.is_some() || model.blocks.iter().any(runs);
        let waters = Waters { moves: waves.is_some() || ripples.is_some(), ..model.waters.clone() };
        if wet > 0 {
            let is_still = if waters.moves { "" } else { "; NOT DRAWN: their small waves" };
            crate::journal::tells(&format!("{wet} pieces of water{is_still}"));
        }
        let shared = Shared {
            waters: &waters,
            rules: &model.rules,
            rooms: model.rooms.as_ref(),
            has_stone: model.rocks.is_some(),
        };
        opening_times::took("waves");
        let pictures = model.looks.iter().map(|own| own.diffuse.clone()).collect();
        let mut files = Leaving::new(std::mem::take(&mut model.pictures), &model.looks);
        let mut materials = Vec::with_capacity(model.looks.len());
        for own in &model.looks {
            materials.push(looks.material(renderer.gl(), own, &shared, |name| files.get(name)));
            files.made(own);
        }
        drop(files);
        opening_times::took("textures onto the card");
        let mut holes = None;
        if !model.fillings.is_empty() {
            let open = Openings::default();
            let card = looks.textures.picture(renderer.gl(), NUMBERS as u32, 1, &open.pixels);
            for (own, number) in &model.fillings {
                let own = model.blocks[own.clone()].iter().map(|own| own.material);
                own.zip(card.into_iter().cycle())
                    .for_each(|(own, card)| Openings::fills(&mut materials[own], *number, card));
            }
            holes = card.map(|card| (open, card));
        }
        if let Some((rules, _)) = &shadow {
            for (material, own) in materials.iter_mut().zip(&model.looks) {
                material.caster.push = looks::push(own, rules);
            }
        }
        if is_still("casts") {
            materials.iter_mut().for_each(Material::casts_by_alpha);
        }
        if let Some(shade) = &shade {
            for (material, own) in materials.iter_mut().zip(&shade.parts) {
                material.corner = *own;
            }
        }
        let probes = model.surround.take().filter(|_| !is_still("probes")).map(|own| {
            for (material, takes) in materials.iter_mut().zip(&own.uses) {
                let takes = Value::Ints(1, vec![*takes]);
                material.settings.push(("u_probe_use".to_owned(), takes));
            }
            let middle = std::array::from_fn(|axis| (model.low[axis] + model.high[axis]) / 2.0);
            Probes::new(renderer.gl(), Surroundings { middle, ..own.around })
        });
        for name in &looks.left_out {
            crate::journal::tells(&format!("NOT DRAWN: the texture {name}"));
        }
        let count = materials.len();
        let mirror = model.mirror.clone().filter(|_| wet > 0).and_then(|rules| {
            let made = Mirror::new(renderer.gl(), rules);
            made.map_err(|why| crate::journal::tells(&format!("the water has no mirror: {why}")))
                .ok()
        });
        let split = &pieces.split;
        let numbers = model.living.as_ref().map(|own| {
            own.numbers(&model.runs, (&split.numbers, &split.copies)) // of an audience
        });
        let mut numbers = numbers.unwrap_or_default();
        let table = model.living.as_ref().map(Living::places).unwrap_or_default();
        let dyed = places::Dyed::new(table, &mut model.blocks, &mut numbers, &model.looks);
        let copies = places::copies(&numbers);
        let places = (!table.is_empty()).then(|| Table::new(renderer.gl(), &dyed));
        opening_times::took("who wears what");
        let mut colors = std::mem::take(&mut model.colors);
        let each = if model.living.is_some() { crate::figure::EACH } else { crate::model::EACH };
        if !colors.is_empty() {
            colors.resize(model.numbers.len() / each * COLORED_EACH, 0.0);
        }
        let mut more = vec![pieces.stream()];
        if blowing.is_some() {
            swaying.takes(&colors);
            more.extend(swaying.stream()); // with those colours, which go into the same attributes
        } else if !colors.is_empty() {
            more.push(Stream { numbers: &colors, attributes: &COLORED });
        }
        if !model.more.is_empty() {
            more.push(Stream { numbers: &model.more, attributes: &MORE_BONES });
        }
        let corners = Corners {
            skinned: model.living.is_some(),
            numbers: &model.numbers,
            first_like: &model.first_like,
            more: &more,
            copies: &copies,
        };
        opening_times::took("streams");
        let has_corners = |own: &&Block| !own.corners.is_empty();
        let finest = model.blocks.iter().filter(has_corners).map(|own| own.material);
        let finest: HashSet<usize> = finest.collect();
        let finest = |own: Range<usize>| own.filter(|own| finest.contains(own)).collect();
        let only_simpler = model.only_simpler.drain().map(|own| (own.0, finest(own.1))).collect();
        let begins = model.blocks.iter().map(|own| own.corners.start).collect();
        let own = |own: &Block| own.copies.as_ref().map(|own| own.start as usize..own.end as usize);
        let own = |block: &Block| {
            (block.corners.clone(), own(block).map_or(&[][..], |own| &numbers[own]))
        };
        let blocks = model.blocks.iter().filter(has_corners).map(own);
        let moves = turns::beside(|| Moves::new(split, blocks));
        let hosts = split.things.iter().map(|own| own.piece as u32).collect();
        let things = (split.boxes.len() as u32, hosts);
        renderer.shades = shade.as_ref().map(|own| own.which);
        renderer.stone_text = model.rocks;
        renderer.wind_text = model.winds;
        renderer.water_shader = model.water_shader;
        renderer.surface_shader = model.surface_shader;
        let burning = model.burning.and_then(|own| own.on_card(&mut renderer));
        renderer.depth_first = !is_still("undepth");
        renderer.one_depth = !is_still("twice");
        renderer.moves_early = !crate::stays("velocity");
        renderer.ground_first = !crate::stays("ground");
        renderer.by_metres = !crate::stays("pull");
        renderer.reaches_all = is_still("reach");
        renderer.over_time = model.over_time.is_some();
        renderer.sorts_nothing = is_still("sorts");
        renderer.draws_beside = is_still("beside");
        renderer.knows_places = !is_still("places");
        renderer.casts_backs = is_still("backs");
        renderer.marks_cells = is_still("cells");
        renderer.lamp_texts = model.lamps.as_ref().and_then(Lamplight::shadow_texts);
        if let Some(own) = &mut model.living {
            let of = (&model.first_like[..], &model.blocks[..]);
            renderer.simpler = turns::beside(|| own.simpler(of, &more));
        }
        opening_times::took("simpler meshes of people");
        let mut stills = model.stills.filter(|own| own.is_there() && !is_still("simpler"));
        if let Some(own) = &mut stills {
            let of = (&model.first_like[..], &model.blocks[..]);
            own.joins(&mut renderer.simpler, of, &more, model.each);
        }
        opening_times::took("simpler meshes of still parts");
        renderer.begins(&corners, model.blocks, materials)?;
        opening_times::took("corners onto the card");
        while !renderer.is_built() && turns::waits() {}
        opening_times::took("waiting for shaders");
        renderer.ends()?;
        renderer.has_skin(model.rules.skin.clone());
        opening_times::took("what is drawn together");
        renderer.live(dyed.places());
        if let Some(own) = shade {
            let mut made = CornerShade::new(own.which, own.numbers, own.sources);
            let contact = own.contact.filter(|_| !is_still("contact"));
            made.contact = contact.map(|(rules, source)| ContactShade::new(rules, source));
            renderer.corners(made)?;
            let has_walls =
                |own: &MirrorRules| matches!(own.size, Size::Anno117 { walls: true, .. });
            if let Some(rules) = model.mirror.clone().filter(has_walls) {
                let made = Mirror::new(renderer.gl(), rules);
                let told = |why| crate::journal::tells(&format!("the walls have no mirror: {why}"));
                renderer.walls_mirror = made.map_err(told).ok();
            }
        }
        opening_times::took("shade in the corners");
        let laid = Laid {
            each: model.each,
            numbers: &model.numbers,
            still: crate::living::STILL,
            again: &pieces.again,
        };
        let side = if model.which.is_some_and(is_mirrored) { -1.0 } else { 1.0 };
        let cloths = model.cloths.filter(|_| !is_still("cloth"));
        let cloths = cloths.and_then(|own| Cloths::new(own, &laid, side));
        let (mut living, lamps) = (model.living, model.lamps);
        if let Some(own) = &mut living {
            own.all_stay = is_still("people");
        }
        // Only that game does it so; Anno 1800 has no such shader.
        let is_117 = model.which == Some(anno_files::game::Which::Anno117);
        // Off by itself: it won nothing on the Hippodrome, and `Reach` has to know where the joints are.
        let on_card =
            living.as_ref().filter(|_| is_117 && std::env::args().any(|own| own == "--poses"));
        let on_card = on_card.and_then(Living::on_card).filter(|own| {
            // SAFETY: the context is that of `Renderer::new`.
            let made = unsafe { renderer.poses_itself(&find, &own.frames.keys, &own.joints) };
            let tells = |why: &String| {
                crate::journal::tells(&format!("the processor poses the joints: {why}"))
            };
            made.inspect_err(tells).is_ok()
        });
        let mut tiny = model
            .tiny
            .filter(|own| (own.is_there() || model.smoke.is_some()) && !is_still("small"));
        if let Some(own) = &mut tiny {
            own.stays_open = is_still("holes");
        }
        if let Some(own) = tiny.as_mut().filter(|_| is_still("thin")) {
            own.dither = None;
        }
        let mut own = Self {
            pattern: model.dither,
            shifted: None,
            straight: None,
            light: seen_in(None, &Wishes::default())?,
            unbound: None,
            holds_sun: (false, 0.0),
            sun_goes: SunGoes::default(),
            studio: None,
            has_lamps: true,
            smoke: model.smoke,
            posed: Vec::new(),
            stood: OnceCell::new(),
            on_card,
            hidden: BTreeSet::new(),
            slices: model.slices,
            hour: Hour::plain(false),
            only_simpler,
            wires: false,
            tells: Tells::Nothing,
            pictures,
            judged: model.marks.take(),
            judges: None,
            lines: Lines::default(),
            shadow,
            room: [model.low, model.high],
            living,
            cloths,
            cloudy,
            blowing,
            on_smoke,
            eye: 1.0,
            probes,
            gale: None,
            pace: 1.0,
            blasts: (Vec::new(), 1.0, 1.0),
            sways: Vec::new(),
            wear: 0.0,
            burning,
            flaps: Vec::new(),
            lamps,
            lived: living::FIRST,
            cut: None,
            scan: None,
            cloth_damage: if crate::stays("torn") {
                1.0
            } else {
                f64::from(u8::from(crate::stays("half-torn"))) / 2.0
            },
            plans: Plans::new(model.planned, is_117, has_layers),
            unlined,
            glow: [0.0; 4],
            loose: Vec::new(),
            bits: None,
            without: None,
            bright: 1.0,
            unlit: 1.0,
            renderer,
            places,
            waves,
            ripples,
            lava,
            flows,
            lava_pose: None,
            skies,
            mix,
            mixed: None,
            time: None,
            mirror,
            dirt,
            windows: model.rules.windows,
            gloss_exponent: model.rules.gloss_exponent,
            shine: model.rules.shine.clone(),
            clock: 0.0,
            is_117,
            is_mirrored: side < 0.0,
            stills,
            seen_from: None,
            object_gone: 0.0,
            tiny,
            dots: 0.0,
            keeps_effects: is_still("effects"),
            keeps_particles: is_still("afar"),
            holes,
            fillings: model.fillings,
            gated_holes: model.gated_holes,
            closing: model.closing,
            stains: model.stains,
            open_holes: HashMap::new(),
            looks: count,
            moves,
            things,
            away: HashMap::new(),
            begins,
        };
        own.leaves_out();
        match &own.living {
            Some(living) => living.tells_homes(),
            None => crate::heard::has_at_home(Default::default()),
        }
        own.live(living::FIRST);
        Ok(own)
    }

    /// All is faded but for that small thing; None: as the pieces are.
    pub fn shows_only(&mut self, thing: Option<usize>) {
        self.moves.only = thing.map(|own| own as u32).into_iter().collect();
    }

    /// The pieces have those *poses*, the *ruins* say which are in chunks; under the height *floor* what has moved is not drawn.
    pub fn take(
        &mut self,
        pieces: &Pieces,
        poses: &[Pose],
        ruins: Option<&Ruins>,
        thrown: &[(usize, Pose)],
        floor: Option<f64>,
    ) -> Result<(), String> {
        let moved = pieces.moved(|piece| poses.get(piece).map_or([0.0; 3], |pose| pose.way));
        self.away = self.begins.iter().copied().zip(moved).collect();
        let is_home = ruins.is_none() && self.away.values().all(|way| *way == [0.0; 3]);
        self.renderer.ground_first = is_home && !crate::stays("ground");
        if let Some(lamps) = &mut self.lamps {
            lamps.goes(&pieces.split, &Moved { poses, thrown, ruins, floor });
        }
        if let Some(smoke) = &mut self.smoke {
            smoke.goes(&pieces.split, &Moved { poses, thrown, ruins, floor });
        }
        if let Some(cloths) = &mut self.cloths {
            cloths.goes(&pieces.split, &Moved { poses, thrown, ruins, floor });
        }
        self.lava_pose = self.lava.as_ref().and_then(|_| ground_pose(&pieces.split, poses));
        self.moves.take(self.renderer.gl(), &pieces.split, poses, ruins, thrown, floor)?;
        self.renderer.apart(self.moves.rounds());
        Ok(())
    }

    /// The colour of windows by night; black where it was not found, and that was told.
    fn window_color(&self, is_electric: bool) -> [f32; 3] {
        let [plain, electric] = self.windows.unwrap_or_default();
        let own = electric.filter(|_| is_electric).or(plain);
        own.unwrap_or_default().map(|own| own as f32)
    }

    /// The light goes to another hour from what is seen now (Anno 117).
    pub fn sky_begins(&mut self) {
        let own = self.skies.iter().find(|own| Some(own.0) == self.time).map(|own| &own.1);
        if let Some(mix) = &mut self.mix
            && (self.mixed.is_some() || own.is_some())
        {
            mix.begins(self.renderer.gl(), own.filter(|_| self.mixed.is_none()));
        }
    }

    /// A sky on that way, for one of the two places.
    pub fn sky_comes(&mut self, (place, own): (usize, Cube)) {
        if let Some(mix) = &mut self.mix {
            mix.takes(self.renderer.gl(), place, &own);
        }
    }

    /// Be seen as the user wants it. *timed*: the light of its game at the time that is wanted;
    /// None: it was not read.
    pub fn seen(&mut self, wishes: &Wishes, timed: Option<&Timed>) -> Result<(), String> {
        self.light = seen_in(timed.map(|own| &own.light), wishes)?;
        self.light.windows = self.window_color(wishes.electric);
        let is_bound = !wishes.fixed_sun && self.light.game.is_some();
        self.unbound = is_bound.then(|| self.light.clone());
        self.studio = wishes.studio(timed.is_some());
        self.time = timed.map(|own| own.time).filter(|_| self.light.game.is_some());
        self.mixed = timed.and_then(|own| own.skies).filter(|_| self.light.game.is_some());
        if let (Some(mix), Some(skies)) = (&mut self.mix, self.mixed) {
            mix.at(self.renderer.gl(), skies);
            if mix.shown(skies).is_none() {
                crate::journal::tells(&format!("NOT DRAWN: the sky of this hour: {skies:?}"));
            }
        }
        self.has_lamps = wishes.lamps();
        // A studio, or a time that was not read, is night when it is called so (night_in in
        // app/studio_lighting.py).
        let is_called = |own: &str| own.to_lowercase().ends_with(NIGHT);
        let hour = match (wishes.time(), timed) {
            (Some(_), Some(own)) => own.hour,
            (Some(time), None) => Hour::plain(is_called(time.name())),
            (None, _) => Hour::plain(wishes.world().is_some_and(is_called)),
        };
        crate::heard::is_at(hour.period);
        if hour != self.hour {
            self.hour = hour;
            self.leaves_out();
            if let Some(living) = &mut self.living {
                living.takes(hour);
            }
            let now = self.lived;
            let bones = self.living.as_ref().map(|own| own.bones(now)).unwrap_or_default();
            self.lights(&bones);
        }
        self.wires = wishes.wireframe;
        self.tells = match wishes.judges {
            Some(_) => Tells::Verdicts,
            None if wishes.sides => Tells::Sides,
            None => Tells::Nothing,
        };
        self.judges = wishes.judges;
        self.shows_verdicts();
        self.renderer.shows_inside = wishes.inside || wishes.sides;
        self.renderer.moved(); // another sun
        Ok(())
    }

    /// What the style check found of its pictures, for `Sees::Judges`.
    pub fn is_judged(&mut self, own: Arc<style_marks::Marks>) {
        self.judged = Some(own);
        self.shows_verdicts();
    }

    fn shows_verdicts(&mut self) {
        let of = |by: JudgedBy| {
            let one = |own: &Option<String>| match (&self.judged, own) {
                (Some(all), Some(name)) => verdict(all.of(name, by)),
                _ => Verdict::None,
            };
            self.pictures.iter().map(one).collect()
        };
        let all = self.judges.map(of).unwrap_or_default();
        self.renderer.judges(all);
    }

    /// Whether its sun is still on the way to the camera at *now*.
    pub fn sun_glides(&self, holds: bool, now: f64) -> bool {
        self.unbound.is_some() && self.sun_goes.glides(holds, now)
    }

    /// Turn what looks at the *wind*, the sun or the user's clock. *side*: -1.0: the picture has the
    /// game's x the other way round. OPEN: what looks at the camera, signs over the map only.
    pub fn aims(&mut self, wind: Option<[f64; 2]>, side: f64) {
        let Some(living) = &mut self.living else { return };
        let [x, y, z] = self.light.sun.map(f64::from);
        let light = Some([-side * x, -y, -z]);
        living.sees(View { wind, light, camera: None, clock: Some(crate::saved::hands()) });
    }

    /// Leave out those materials.
    pub fn hides(&mut self, hidden: &BTreeSet<usize>) {
        self.hidden.clone_from(hidden);
        self.leaves_out();
    }

    /// Cut it open so.
    pub fn cuts(&mut self, cut: Option<Shape>) {
        if cut == self.cut {
            return;
        }
        self.cut = cut;
        self.renderer.cuts = matches!(cut, Some(Shape::Plane(_)));
        self.renderer.moved(); // its shadow is cut too
    }

    /// Begin the look of the game with that *name*, of what stands between those corners; how long
    /// it takes.
    pub fn plans(&mut self, name: &str, now: f64, ends: [[f64; 3]; 2]) -> Option<f64> {
        let (living, renderer, lived) = (&self.living, &self.renderer, self.lived);
        let solid = || Solid {
            walls: renderer.walls(),
            bones: living.as_ref().map(|own| own.bones(lived)).unwrap_or_default(),
            ways: None,
        };
        self.plans.begin(name, now, ends, solid, self.unlined.clone())
    }

    /// It is the building that one holds, between those corners when it is at home. None: the look of
    /// its plan is not known.
    pub fn holds(&mut self, own: Held, ends: [[f64; 3]; 2]) -> Option<()> {
        let (living, renderer, lived) = (&self.living, &self.renderer, self.lived);
        let solid = || Solid {
            walls: renderer.walls(),
            bones: living.as_ref().map(|own| own.bones(lived)).unwrap_or_default(),
            ways: None,
        };
        self.plans.holds(own, ends, solid, self.unlined.clone())
    }

    /// `Plans::builds_for`.
    pub fn builds_for(&self) -> f64 {
        self.plans.builds_for()
    }

    /// What of it is heard, and what of that comes now (`noises::tells`).
    pub fn plans_need(&self) -> Vec<(By, What)> {
        self.plans.needs()
    }

    pub fn sounds_planned(&mut self, now: f64) -> Vec<(Moment, f64)> {
        self.plans.sounds(now)
    }

    /// By what a colour without light is multiplied: GetUnshadedExposureFactor of Anno 117.
    pub fn unshaded(&self) -> f64 {
        if self.is_117 { 1.0 / self.unlit.max(f64::MIN_POSITIVE) } else { 1.0 }
    }

    /// Go on with it; whether it plays.
    pub fn goes_on_planned(&mut self, now: f64) -> bool {
        let (plays, differs) = self.plans.step(self.renderer.gl(), now, self.lived);
        if differs {
            self.renderer.moved(); // its shadow is another
            self.tints();
        }
        plays
    }

    /// Until its lines are found: a check does not play on meanwhile.
    pub fn waits_for_plan(&mut self) {
        self.plans.waits(self.renderer.gl());
    }

    pub fn is_planned(&self) -> bool {
        self.plans.plays()
    }

    pub fn ends_plan(&mut self) {
        if self.plans.now().is_some() {
            self.renderer.moved();
        }
        self.plans.ends();
        self.tints();
    }

    /// The lamps are as its game has them on what is planned.
    fn tints(&mut self) {
        let tint = self.plans.tint();
        if self.lamps.as_mut().is_some_and(|own| own.tinted(tint)) {
            let now = self.lived;
            let bones = self.living.as_ref().map(|own| own.bones(now)).unwrap_or_default();
            self.lights(&bones);
        }
    }

    fn burns(&self) -> bool {
        self.cut.is_some_and(|own| own.burn().is_some())
    }

    /// Whether there is a line where the cut meets the walls, for `draw_cut`.
    pub fn has_line(&self) -> bool {
        self.cut.is_some() && self.scan.is_none() && !self.burns() && !self.is_gone()
    }

    /// So much of what the hole leaves in the air has burned.
    pub fn burns_too(&mut self, loose: Vec<Loose>) {
        if loose != self.loose {
            self.loose = loose;
            self.renderer.moved(); // its shadow goes too
        }
    }

    /// Those fall off the hole from now on.
    pub fn sheds(&mut self, all: &[Bit]) -> Result<(), String> {
        let gl = self.renderer.gl();
        let pass = match self.bits.take() {
            Some((pass, _)) => pass,
            None => BitsPass::new(gl)?,
        };
        let own = bits::drawn(all);
        pass.takes(gl, &own);
        self.bits = Some((pass, own));
        Ok(())
    }

    /// Draw them as they are *seconds* after the hole with that *radius* was lit.
    pub fn draw_bits(&mut self, projection: &Matrix, view: &Matrix, seconds: f64, radius: f64) {
        let settings = self.settings(projection, view);
        let Some((pass, own)) = &mut self.bits else { return };
        let (falls, renderer) = (bits::GRAVITY * radius, &self.renderer);
        let of = (seconds, falls, self.light.sun);
        pass.draw(renderer.gl(), &settings, own, of, |at| renderer.material(at));
    }

    /// What of it is solid as it stands at that second; *ways*: how far its pieces went.
    pub fn solid(&self, seconds: f64, ways: Option<Vec<Way>>) -> Solid {
        let bones = self.living.as_ref().map(|own| own.bones(seconds)).unwrap_or_default();
        Solid { walls: self.renderer.walls(), bones, ways }
    }

    /// Smooth the edges of the finished scene with the pictures before it; *camera*: without shift.
    pub fn settles(
        &mut self,
        finish: &mut Finish,
        camera: &(Matrix, Matrix),
    ) -> Result<(), String> {
        let Some(more) = self.renderer.more() else { return Ok(()) };
        let goes_on = self.renderer.has_moved();
        let moved = finish.moved(self.renderer.gl(), camera, goes_on)?;
        let Some((ways, depth)) = moved else { return Ok(()) };
        let drawn = self.shifted.unwrap_or(camera.0);
        let settings = self.settings(&drawn, &camera.1);
        let frame = Frame { settings: &settings, scrolled: self.lived };
        if !self.is_gone() {
            self.renderer.movement(&frame, &ways, (depth, &drawn))?;
        }
        finish.settle(self.renderer.gl(), &more, camera)
    }

    /// Whether the card can work without drawing.
    pub fn can_settle(&self) -> bool {
        self.renderer.more().is_some()
    }

    /// Draw the line where the cut meets the walls, over the finished colours.
    pub fn draw_cut(&mut self, projection: &Matrix, view: &Matrix) -> Result<(), String> {
        if !self.has_line() {
            return Ok(());
        }
        let settings = self.settings(projection, view);
        let frame = Frame { settings: &settings, scrolled: self.lived };
        self.renderer.draw_cut(&frame).map(|_| ())
    }

    /// The place on the whole model that is at that *spot* of the picture: through a hole it
    /// would be the far wall.
    pub fn place_uncut(
        &mut self,
        marks: &mut Marks,
        (projection, view): (&Matrix, &Matrix),
        spot: Spot,
    ) -> Result<Option<[f64; 3]>, String> {
        let cut = self.cut.take();
        self.renderer.cuts = false;
        let settings = self.settings(projection, view);
        let frame = Frame { settings: &settings, scrolled: self.lived };
        let found = marks.place(&mut self.renderer, &frame, spot, [projection, view]);
        self.renderer.cuts = matches!(cut, Some(Shape::Plane(_)));
        self.cut = cut;
        found
    }

    /// Leave that out from now on, to see what it costs.
    pub fn goes_without(&mut self, own: Option<Without>) {
        let is_other = |one| one == Some(Without::People);
        let changes = is_other(own) != is_other(self.without);
        self.without = own;
        if changes {
            self.leaves_out();
        }
    }

    pub fn has_people(&self) -> bool {
        self.living.as_ref().is_some_and(|own| !own.worn.is_empty())
    }

    /// Draw only what is to be seen and there at this hour.
    fn leaves_out(&mut self) {
        let Self { hidden, slices, hour, .. } = &*self;
        let is_there = |own: usize| {
            slices.get(own).is_none_or(|own| own.iter().all(|&slice| hour.shows(slice)))
        };
        let people = self.living.as_ref().filter(|_| self.without == Some(Without::People));
        let is_left = |own| people.is_some_and(|people| people.worn.contains(&own));
        let is_hidden = |own: usize| {
            let finest = self.only_simpler.get(&own);
            let all = finest
                .is_some_and(|all| !all.is_empty() && all.iter().all(|own| hidden.contains(own)));
            all || hidden.contains(&own)
        };
        let is_out = |own| is_hidden(own) || !is_there(own) || is_left(own);
        let out: Vec<bool> = (0..self.looks).map(is_out).collect();
        self.renderer.hide(|own| out[own]);
    }

    /// When a picture of it begins (`Figure::opens_at`).
    pub fn opens_at(&self) -> f64 {
        self.living.as_ref().map_or(living::FIRST, |own| own.opens_at())
    }

    /// What to tell the user about those who are at home now.
    pub fn at_home(&self) -> Option<String> {
        self.living.as_ref()?.at_home()
    }

    /// The material at that *spot* of the picture that such a camera sees.
    pub fn pick(
        &mut self,
        marks: &mut Marks,
        (projection, view): (&Matrix, &Matrix),
        spot: Spot,
    ) -> Result<Option<usize>, String> {
        if self.is_gone() {
            return Ok(None);
        }
        let settings = self.settings(projection, view);
        marks.pick(&mut self.renderer, &Frame { settings: &settings, scrolled: self.lived }, spot)
    }

    /// The place in the world that is seen at that *spot*; None: it is beside the model.
    pub fn place(
        &mut self,
        marks: &mut Marks,
        (projection, view): (&Matrix, &Matrix),
        spot: Spot,
    ) -> Result<Option<[f64; 3]>, String> {
        if self.is_gone() {
            return Ok(None);
        }
        let settings = self.settings(projection, view);
        let frame = Frame { settings: &settings, scrolled: self.lived };
        marks.place(&mut self.renderer, &frame, spot, [projection, view])
    }

    /// Draw the line around those *materials*, of those *pieces* alone, over the finished picture.
    pub fn surround(
        &mut self,
        marks: &mut Marks,
        (projection, view): (&Matrix, &Matrix),
        size: [i32; 2],
        materials: &[usize],
        pieces: Option<&[usize]>,
    ) -> Result<(), String> {
        if self.is_gone() {
            return Ok(());
        }
        let settings = self.settings(projection, view);
        let frame = Frame { settings: &settings, scrolled: self.lived };
        marks.surround(&mut self.renderer, &frame, size, materials, pieces)
    }

    /// Where its bones are at the second *now* of `live`; empty: it has none.
    pub fn stand(&self, now: f64) -> Vec<[f32; 16]> {
        self.living.as_ref().map_or_else(Vec::new, |own| own.bones(now))
    }

    /// Draw its bones over the finished picture, where they are at the second *now* of `live`.
    pub fn bones(&mut self, camera: (&Matrix, &Matrix), now: f64) -> Result<(), String> {
        let Some(own) = &self.living else { return Ok(()) };
        self.lines.draw(self.renderer.gl(), camera, &own.lines(now), BONES, None)
    }

    /// Draw those lines over the finished picture.
    pub fn lines(&mut self, camera: (&Matrix, &Matrix), own: &[Colored]) -> Result<(), String> {
        let gl = self.renderer.gl();
        own.iter().try_for_each(|(color, ends)| self.lines.draw(gl, camera, ends, *color, None))
    }

    /// The same, but what of the scene is in front hides them; *depth*: its texture.
    pub fn lines_behind(
        &mut self,
        camera: (&Matrix, &Matrix),
        own: &[Colored],
        depth: u32,
    ) -> Result<(), String> {
        let gl = self.renderer.gl();
        let mut draw = |(color, ends): &Colored| {
            if ends.is_empty() {
                return Ok(());
            }
            self.lines.draw(gl, camera, ends, *color, Some(depth))
        };
        own.iter().try_for_each(&mut draw)
    }

    /// Whether something moves for itself.
    pub fn lives(&self) -> bool {
        self.living.is_some()
            || self.cloths.is_some()
            || self.cloudy.is_some()
            || self.blowing.is_some()
            || self.smoke.is_some()
            || self.flows
            || self.lamps.as_ref().is_some_and(Lamplight::changes)
    }

    /// Its smoke and fire go to the card.
    pub fn brings(&mut self, to: &mut Option<Particles>, which: Option<anno_files::game::Which>) {
        let (Some(smoke), Some(which)) = (&mut self.smoke, which) else { return };
        let gl = self.renderer.gl();
        if to.is_none() {
            let tells = |why: &String| crate::journal::tells(&format!("no smoke: {why}"));
            *to = Particles::new(gl, which).inspect_err(tells).ok();
        }
        if let Some(to) = to {
            smoke.add(gl, to);
        }
    }

    /// Its smoke and fire in this picture, and how soon that thins out before the walls.
    /// *rises*: `Around::rises`.
    pub fn smoke(
        &mut self,
        rises: Option<(f64, f64)>,
        wind: Option<&mut Wind>,
    ) -> (Vec<Stands>, Option<[f64; 2]>) {
        let Some(smoke) = &mut self.smoke else { return (Vec::new(), None) };
        if self.scan.is_some() || self.plans.ghost().is_some() {
            return (Vec::new(), smoke.soft()); // none before its chimney is there
        }
        let wind = wind.map(|own| {
            let blows = own.at(self.lived);
            let (way, strong) = self.gale.map_or(blows, |gale| gale.over(blows));
            (way, strong, own.rules.limit)
        });
        let around =
            Around { wind, now: self.lived, hour: &self.hour, cut: self.cut.as_ref(), rises };
        let (living, now) = (self.living.as_ref(), self.lived);
        if let Some(living) = living.filter(|_| self.posed.is_empty() && smoke.moves()) {
            self.posed = living.bones(now);
        }
        let posed = &self.posed;
        let place_of = |own: &Hook| living?.where_is(own, now, posed);
        let mut stands = smoke.now(&around, place_of);
        if self.keeps_particles {
            stands.iter_mut().for_each(|own| own.afar = None);
        }
        (stands, smoke.soft())
    }

    /// The second that explosions go by, the hour and the wind that they stand in.
    pub fn burns_in(&self, wind: Option<&mut Wind>) -> (f64, &Hour, Option<Blows>) {
        let wind = wind.map(|own| {
            let (way, strong) = own.at(self.lived);
            (way, strong, own.rules.limit)
        });
        (self.lived, &self.hour, wind)
    }

    /// The ways of the smoke that stays behind, for `Particles::follow`.
    pub fn trails(&self) -> &[Trail] {
        self.smoke.as_ref().map_or(&[], Smoke::trails)
    }

    /// Who can be thrown over, and where they are at the second *now* of `live`.
    pub fn standers(&self, now: f64) -> Vec<Stander> {
        self.living.as_ref().map(|own| own.standers(now)).unwrap_or_default()
    }

    /// Nobody walks on in the air: hold who flies at the second *now* of `live`, and those who
    /// have come to where the floor is gone, *stops*.
    pub fn hold(
        &mut self,
        now: f64,
        poses: &[Pose],
        thrown: &[(usize, Pose)],
        ruins: Option<&Ruins>,
        stops: &[usize],
    ) {
        if let Some(living) = &mut self.living {
            let broken =
                |piece| ruins.is_some_and(|own| own.now.iter().any(|own| own.piece == piece));
            living.hold(now, poses, thrown, broken, stops);
        }
    }

    /// What moves for itself is where it is so many *seconds* after it began.
    pub fn live(&mut self, seconds: f64) {
        self.lived = seconds;
        if let Some(living) = &mut self.living {
            living.comes(self.clock, seconds);
        }
        self.gates_holes();
        self.stood = OnceCell::new();
        if let Some((living, card)) = self.living.as_ref().zip(self.on_card.as_ref()) {
            let (orders, bones) = living.orders(card, seconds);
            self.renderer.pose_by(&orders, living.count());
            self.lights(&bones);
            self.cloths.iter_mut().for_each(|own| own.stand(&bones));
            return;
        }
        let mut bones = self.living.as_ref().map(|own| own.bones(seconds)).unwrap_or_default();
        self.lights(&bones);
        self.cloths.iter_mut().for_each(|own| own.stand(&bones));
        if let Some(living) = &self.living {
            // `v_opacity` of the shaders; no other matrix that is made of these has it.
            let faded = living.faded(seconds);
            for (of, gone) in &faded {
                bones[of.clone()].iter_mut().for_each(|own| own[3] = *gone);
            }
            // `v_colored`; these too are in no other matrix.
            let colored = living.colored();
            for (of, [one, two]) in &colored {
                bones[of.clone()].iter_mut().for_each(|own| (own[7], own[11]) = (*one, *two));
            }
            self.renderer.pose(&bones);
            for (of, _) in &colored {
                bones[of.clone()].iter_mut().for_each(|own| (own[7], own[11]) = (0.0, 0.0));
            }
            for (of, _) in &faded {
                bones[of.clone()].iter_mut().for_each(|own| own[3] = 0.0);
            }
        }
        self.stood = OnceCell::from(bones);
    }

    /// For --times: the simpler meshes of what stands still, and how many have which level.
    pub fn levels(&self) -> Option<String> {
        let own = self.stills.as_ref()?;
        Some(format!(
            "{}, by level {:?}; the renderer takes them: {}",
            own.said,
            own.taken(),
            self.renderer.has_simpler()
        ))
    }

    /// How much of the whole object is seen from where the camera stands.
    pub fn there(&self) -> f32 {
        1.0 - self.object_gone
    }

    /// From so far away the games do not ask for a single part of it, whether it moves or not:
    /// the object does not get into the list of what is drawn (Anno 1800: 0x141d130fc).
    pub fn is_gone(&self) -> bool {
        self.there() <= 0.0
    }

    /// Leave out what is too small for the camera there (`Tiny`); *all*: nothing now.
    /// --as-from <metres>: as if it stood so far away, to see from near what happens there.
    pub fn leaves_small(&mut self, [x, y, z]: Point, angle: f64, all: bool) {
        self.seen_from = Some(([x, y, z], angle, all));
        if let Some(living) = &mut self.living {
            living.sees_all(all);
        }
        let far = farther([x, y, z]);
        if let Some(smoke) = self.smoke.as_mut() {
            let flags = self.tiny.as_ref().map_or(0, |own| own.flags);
            let all = all || self.keeps_effects || !smoke.thins_with(flags);
            smoke.sees([x, y, z].map(|own| own * far), angle, all);
        }
        let Some(tiny) = &mut self.tiny else { return };
        let place = [if self.is_mirrored { -x } else { x }, y, z].map(|own| own * far);
        if let Some(living) = &self.living {
            tiny.grown = living.grown();
            let whose = |part| {
                let (away, grown) = living.seen_so(part, self.lived)?;
                Some((away * far * far, grown))
            };
            tiny.follows(self.lived, |part| living.stands(part, self.lived), whose);
        }
        // The models themselves go at 0 (`drops_models`).
        let share = tiny.whole((place, angle), all);
        let has_changed = share.is_some();
        if let Some(share) = share {
            self.object_gone = 1.0 - share;
        }
        // Its shadow gets the same holes (model_footer.fxh), in the steps that a model has.
        let gone = 1.0 - whole_object_117::kept(((1.0 - self.object_gone) * 255.0).round() as u8);
        if has_changed {
            (0..self.renderer.blocks()).for_each(|own| self.renderer.thins_shadow(own, gone));
        }
        tiny.looked_at((place, angle), all, |block, seen| {
            self.renderer.leaves_out(block, seen.is_out);
            self.renderer.thins(block, seen.gone);
            self.renderer.thins_shadow(block, seen.shadow_gone.max(gone));
        });
        if let Some(smoke) = self.smoke.as_mut().filter(|_| !self.keeps_effects) {
            smoke.thins(tiny.of_whole(all), tiny.of_effects((place, angle), all));
        }
        let mut changed = Vec::new();
        tiny.holes((place, angle), all, |number, open| changed.push((number, open)));
        changed.into_iter().for_each(|(number, open)| self.opens_hole(number, 0, open));
    }

    /// Of the hole with that *number* its distance (0) or its state (1) leaves so much open.
    fn opens_hole(&mut self, number: u8, by: usize, open: f32) {
        let Some((holes, card)) = &mut self.holes else { return };
        let own = self.open_holes.entry(number).or_insert([1.0; 2]);
        own[by] = open;
        let open = own[0].min(own[1]);
        holes.opens(self.renderer.gl(), *card, number, open);
        for (own, _) in self.fillings.iter().filter(|own| own.1 == number) {
            own.clone().for_each(|own| self.renderer.leaves_out(own, open == 1.0));
        }
    }

    /// The holes of the parts that wait for a state open and close with them.
    fn gates_holes(&mut self) {
        let Some((living, closing)) = self.living.as_ref().zip(self.closing) else { return };
        let now = |&(number, part): &(u8, usize)| {
            let open = closing.at(living.shown_of(part)? as f32);
            // The first time all of them are told: their fillings are there until then.
            let was = self.open_holes.get(&number).map(|own| own[1]);
            (was != Some(open)).then_some((number, open))
        };
        let changed: Vec<_> = self.gated_holes.iter().filter_map(now).collect();
        changed.into_iter().for_each(|(number, open)| self.opens_hole(number, 1, open));
    }

    /// The camera stands there, with that angle from top to bottom: people are as large as the game
    /// draws them from there, from the next `live` on.
    pub fn looked_at(&mut self, place: Point, angle: f64) {
        if let Some(living) = &mut self.living {
            living.looked_at(place, angle);
        }
        let [x, y, z] = place;
        let place = [if self.is_mirrored { -x } else { x }, y, z];
        if let Some(blowing) = &mut self.blowing {
            blowing.looked_at(place, angle);
        }
        if let Some(cloths) = &mut self.cloths {
            cloths.seen_from(place, angle);
        }
        if let Some(living) = &self.living {
            self.moves.grows(self.renderer.gl(), living.grown());
        }
    }

    /// The bones as `live` has set them last.
    pub fn stood(&self) -> &[[f32; 16]] {
        self.stood.get_or_init(|| self.stand(self.lived))
    }

    /// For --poses: how far the matrices of the card are from those of the processor at the second *now*, turn and
    /// place apart. None: the card does not pose.
    pub fn poses_differ(&mut self, now: f64) -> Option<String> {
        self.on_card.as_ref()?;
        self.live(now);
        let (card, own) = (self.renderer.posed(), self.stand(now));
        let (mut turn, mut place) = ((0f32, 0), (0f32, 0));
        for (bone, (a, b)) in card.iter().zip(&own).enumerate() {
            for at in (0..16).filter(|at| at % 4 != 3) {
                let most = if at < 12 { &mut turn } else { &mut place };
                let far = (a[at] - b[at]).abs();
                if far > most.0 || far.is_nan() {
                    *most = (if far.is_nan() { f32::INFINITY } else { far }, bone);
                }
            }
        }
        let seen = own.iter().filter(|own| own[..3] != [0.0; 3]).count();
        Some(format!(
            "at {now:.2} s {} and {} bones, {seen} seen: turn {:.6} (bone {}), place {:.6} m (bone {})",
            card.len(),
            own.len(),
            turn.0,
            turn.1,
            place.0,
            place.1
        ))
    }

    /// Whether it has flags, sails or ropes that move.
    pub fn has_cloth(&self) -> bool {
        self.cloths.is_some()
    }

    /// Its cloth and the clouds go on to the second of `live`, in the *wind* of the game and the *air* that a
    /// show pushes away.
    pub fn swings(&mut self, mut wind: Option<&mut Wind>, air: Option<Blasts>) {
        if let (Some(ripples), Some(wind)) = (&mut self.ripples, &mut wind) {
            ripples.blows(wind.at(self.lived).0);
        }
        if let (Some(cloudy), Some(wind)) = (&mut self.cloudy, &mut wind) {
            cloudy.step(wind, self.lived);
        }
        if let (Some(blowing), Some(wind)) = (&mut self.blowing, &mut wind) {
            blowing.step(wind, self.lived, self.gale);
            self.renderer.blows();
        }
        if let Some(own) = &self.burning {
            // For a test: `--still torn` has no hit point left, `half-torn` half of them.
            let gone = if crate::stays("torn") {
                1.0
            } else if crate::stays("half-torn") {
                0.5
            } else {
                self.wear
            };
            self.renderer.burns(own.open(gone));
        }
        if self.without == Some(Without::Cloth) {
            return;
        }
        let Some(cloths) = &mut self.cloths else { return };
        let gale = self.gale;
        let blows = wind.map_or([0.0; 2], |own| {
            let blows = own.at(self.lived);
            let ([x, z], strong) = gale.map_or(blows, |gale| gale.over(blows));
            [x * strong, z * strong]
        });
        (cloths.wear, cloths.pace) = (self.wear, self.pace);
        if !crate::stays("torn") && !crate::stays("half-torn") {
            self.cloth_damage = cloths.looks_torn();
        }
        cloths.step(&mut self.renderer, self.lived, blows, air);
    }

    /// Its ropes face that camera, in a picture so many pixels *high*.
    fn turns_ropes(&mut self, projection: &Matrix, view: &Matrix, high: f64) {
        let (Some(cloths), Some(own)) = (&mut self.cloths, back(view)) else { return };
        let look = Look { eye: [own[12], own[13], own[14]], half: 1.0 / projection[5], high };
        cloths.looked_at(&mut self.renderer, look);
    }

    pub fn has_lamp_shadows(&self) -> bool {
        self.has_lamps && self.lamps.as_ref().is_some_and(|own| own.shadow_texts().is_some())
    }

    /// Whether light of its lamps is in the air now.
    pub fn glows(&self) -> bool {
        self.has_lamps && self.lamps.as_ref().is_some_and(Lamplight::has_glows)
    }

    /// Draw that; *depth*: a copy of the depth of the scene that is bound.
    pub fn draw_air(&mut self, projection: &Matrix, view: &Matrix, height: i32, depth: u32) {
        let is_seen = self.has_lamps && !self.is_gone();
        if let Some(lamps) = self.lamps.as_mut().filter(|_| is_seen) {
            lamps.draw_air(self.renderer.gl(), (projection, view), height, depth);
        }
    }

    /// The shadow of the sun and the clouds, for what the scene shader does not draw.
    pub fn sun_shadow(&self) -> Option<SunShadow<'_>> {
        let (settings, map) = self.renderer.sun_map()?;
        let clouds = self.cloudy.as_ref().filter(|_| self.light.game.is_some());
        Some(SunShadow { map, settings, clouds: clouds.map(Cloudy::for_smoke) })
    }

    /// The same as it falls on smoke.
    pub fn shadow_on_smoke(&self) -> Option<(SunShadow<'_>, ParticleShadow)> {
        let rules = self.on_smoke.filter(|_| self.light.game.is_some())?;
        Some((self.sun_shadow()?, rules))
    }

    /// The lamps that light the smoke of Anno 117, and how large one is itself (`lamp_size`).
    pub fn on_smoke(&self) -> Option<([f64; 2], Vec<LampShining>)> {
        let size = self.smoke.as_ref().and_then(Smoke::lamp_size)?;
        let lamps = self.lamps.as_ref().filter(|_| self.has_lamps)?;
        Some((size, lamps.shining()))
    }

    /// And its lens flares, when the smoke is there.
    pub fn draw_flares(&mut self, projection: &Matrix, view: &Matrix, depth: u32) {
        let is_seen = self.has_lamps && !self.is_gone();
        if let Some(lamps) = self.lamps.as_mut().filter(|_| is_seen) {
            lamps.draw_flares(self.renderer.gl(), (projection, view), depth);
        }
    }

    /// Its lamps are that bright in a show, until all is at home.
    pub fn in_show(&mut self, lights: Lights) {
        if let Some(lamps) = &mut self.lamps {
            lamps.in_show(lights);
        }
    }

    /// Let the lamps shine that do now, with these *bones*.
    fn lights(&mut self, bones: &[[f32; 16]]) {
        self.posed.clear();
        if self.smoke.as_ref().is_some_and(Smoke::moves) {
            self.posed.extend_from_slice(bones);
        }
        if let Some(lamps) = &mut self.lamps {
            let (living, now) = (self.living.as_ref(), self.lived);
            let place_of = |own: &_| living?.where_is(own, now, bones);
            // A hologram has its lamps where it is real already.
            let (cut, scan) = (self.cut.as_ref(), self.scan.as_ref());
            let is_there = |place| {
                cut.is_none_or(|own| own.left(place) >= 0.0)
                    && scan.is_none_or(|own| own.left(place) >= 0.0)
            };
            lamps.take(self.renderer.gl(), now, &self.hour, is_there, place_of);
        }
    }

    /// Whether its light has the game's shade in corners.
    pub fn has_shade(&self) -> bool {
        self.light.game.is_some() && self.without != Some(Without::Corners)
    }

    /// The functions of the card.
    pub fn gl(&self) -> &Gl {
        self.renderer.gl()
    }

    /// Camera and light, for all that is drawn as the model is: into light (`Finish`).
    pub fn lit(&self, projection: &Matrix, view: &Matrix) -> Settings {
        let mut found = settings(projection, view, &self.light, true);
        if let Some(lamps) = self.lamps.as_ref().filter(|_| self.has_lamps) {
            found.extend(lamps.settings());
        }
        // The light of the studio has none.
        if let Some(cloudy) = self.cloudy.as_ref().filter(|_| self.light.game.is_some()) {
            found.extend(cloudy.settings(self.renderer.gl()));
        }
        found
    }

    /// Anno 1800 show models use the same environment light as the building. They
    /// have their own materials and poses, so leave its damage and animation out.
    pub fn lit_beside(&self, projection: &Matrix, view: &Matrix) -> Settings {
        let mut found = self.lit(projection, view);
        if self.light.game.as_ref().map(|own| own.model)
            == Some(anno_render::light::Model::Anno1800)
        {
            self.add_sky(&mut found);
        }
        found
    }

    /// All pieces are at their places.
    pub fn home(&mut self) {
        self.away.clear();
        self.renderer.ground_first = !crate::stays("ground");
        self.lava_pose = None;
        if let Some(lamps) = &mut self.lamps {
            lamps.home();
        }
        if let Some(smoke) = &mut self.smoke {
            smoke.home();
        }
        if let Some(cloths) = &mut self.cloths {
            cloths.home();
        }
        self.moves.home();
        self.renderer.apart(Vec::new());
    }

    /// What `GetDamage` of the shader of its models is, 0 to 1.
    pub fn dirty(&self) -> f64 {
        let half = f64::from(u8::from(crate::stays("half-torn"))) / 2.0;
        let lost = if crate::stays("torn") { 1.0 } else { self.wear.max(half) };
        // Without the picture of its noise there is no dirt.
        self.stains.filter(|_| self.dirt.is_some()).map_or(0.0, |own| own.seen(lost))
    }

    fn add_sky(&self, settings: &mut Settings) {
        let sky = match (&self.mix, self.mixed) {
            (Some(mix), Some(skies)) => mix.shown(skies),
            _ => self.skies.iter().find(|own| Some(own.0) == self.time).map(|own| &own.1),
        };
        if let Some(own) = sky {
            own.bind(self.renderer.gl());
        }
        settings.extend(sky.map_or_else(|| SkyCubes::default().settings(), SkyCubes::settings));
    }

    fn settings(&self, projection: &Matrix, view: &Matrix) -> Settings {
        self.places.iter().for_each(|own| own.bind(self.renderer.gl()));
        let mut settings = self.lit(projection, view);
        settings.extend(self.moves.settings());
        let of_small = || self.tiny.as_ref()?.dither;
        if let Some(own) =
            self.living.as_ref().and_then(Living::dither).or_else(of_small).or(self.pattern)
        {
            settings.push(("u_dither".into(), Value::Floats(2, own.to_vec())));
        }
        settings.push(("u_object_gone".into(), Value::Floats(1, vec![self.object_gone])));
        let is_mixed = self.living.as_ref().is_some_and(Living::mixes)
            || self.tiny.as_ref().is_some_and(|own| own.mixes);
        settings.push((HALF.into(), Value::Ints(1, vec![is_mixed.into()])));
        if let Some(blowing) = &self.blowing {
            settings.extend(blowing.settings(self.renderer.gl()));
        }
        if let Some(own) = &self.probes {
            let is_lit = self.light.game.is_some();
            settings.extend(own.settings(self.renderer.gl(), view, is_lit));
        }
        settings.extend(waves(&self.sways, self.blasts.1, self.blasts.2));
        let (size, side) = (self.blasts.1, self.blasts.2);
        settings.extend(hanging_sheets::settings(&self.flaps, size, side, self.gale));
        self.add_sky(&mut settings);
        // Its lamps, glow and glass follow its own game also in the light of a studio.
        settings.push(("u_anno_mode".into(), Value::Ints(1, vec![self.is_117.into()])));
        let gloss = self.gloss_exponent.unwrap_or(0.0) as f32;
        settings.push(("u_geo_gloss_power".into(), Value::Floats(1, vec![gloss])));
        settings.extend(smooth_shine::settings(self.shine.as_ref()));
        if let Some((own, noise)) = &self.dirt {
            if let Some(unit) = usual::unit("u_wind_noise") {
                let gl = self.renderer.gl();
                gl.glActiveTexture(TEXTURE0 + unit);
                gl.glBindTexture(TEXTURE_2D, *noise);
                gl.glActiveTexture(TEXTURE0);
            }
            settings.extend(dirty(own));
        }
        settings.extend(slicing::settings(self.cut.as_ref()));
        let scan = self.scan.map_or([[0.0; 4]; 3], |own| own.uniforms());
        settings.extend(Planned::settings(self.plans.now(), self.unshaded()));
        let names = ["u_scan", "u_scan_way", "u_scan_look"];
        let each = names.into_iter().zip(scan);
        settings.extend(each.map(|(name, own)| (name.into(), Value::Floats(4, own.to_vec()))));
        // A hologram is as bright in every light: its shader divides by what the picture is
        // brightened with.
        let exposure = self.light.game.as_ref().map_or(1.0, |own| f64::from(own.exposure));
        let burn = self.cut.and_then(|own| own.burn());
        let [ragged, cell, charred] =
            burn.map_or([0.0, 1.0, 0.0], |own| [own.ragged, own.cell, own.charred]);
        let burn = [ragged, cell, charred, exposure * self.bright].map(|own| own as f32).to_vec();
        let glow = self.glow.map(|own| own as f32).to_vec();
        settings.push(("u_glow".into(), Value::Floats(4, glow)));
        let ends = |own: &Loose| {
            let ([a, b, c], [d, e, f]) = (own.low, own.high);
            [a, b, c, own.radius, d, e, f, 0.0].map(|own| own as f32)
        };
        let mut loose: Vec<f32> = self.loose.iter().flat_map(ends).collect();
        loose.resize(8 * loose::MOST, 0.0);
        settings.push(("u_loose".into(), Value::Floats(4, loose)));
        settings.push(("u_burn".into(), Value::Floats(4, burn)));
        let damage = self.cloth_damage as f32;
        settings.push(("u_cloth_damage".into(), Value::Floats(1, vec![damage])));
        settings.push(("u_damage".into(), Value::Floats(1, vec![self.dirty() as f32])));
        settings.extend(wires(self.wires));
        settings.extend(tells(if self.wires { Tells::Nothing } else { self.tells }));
        settings
    }

    /// Let the sun cast the shadows of the next picture, whose *size* is in pixels, and make the
    /// shade in its corners. *beside*: pieces that fly and an airship, which cast their shadow
    /// on it, and whether they moved.
    pub fn shine(
        &mut self,
        projection: &Matrix,
        view: &Matrix,
        size: [i32; 2],
        beside: Vec<(&mut Renderer, bool)>,
        mut step: impl FnMut(&'static str),
    ) -> Result<(), String> {
        if beside.iter().any(|own| own.1) {
            self.renderer.blows();
        }
        let mut beside: Vec<_> = beside.into_iter().map(|own| own.0).collect();
        self.turns_ropes(projection, view, f64::from(size[1]));
        // This light goes with the camera.
        if let Some(studio) = self.studio.filter(|own| !own.world_space) {
            let windows = self.light.windows;
            self.light = Light { windows, ..studio.light(view) };
        }
        // So does the sun of a game, when "Fix Sun Position" is off.
        if let Some(unbound) = &self.unbound {
            let (holds, now) = self.holds_sun;
            let side = self.sun_goes.goes(side_of(view), holds, now);
            if let Some(goes) = unbound.goes_with(view, side) {
                if goes.sun != self.light.sun {
                    self.renderer.blows();
                }
                self.light = goes;
            }
        } else {
            self.sun_goes = SunGoes::default();
        }
        if self.wires || self.tells != Tells::Nothing || back(view).is_none() || self.is_gone() {
            // One picture of a camera that is nowhere shows nothing: it needs no shadow either,
            // and lines have none.
            self.renderer.no_shades();
            return Ok(());
        }
        let settings = self.settings(projection, view);
        self.renderer.no_shades();
        // Both games measure in the depth of their models what the sun's shadow has to show.
        let is_first = self.has_shade() && self.renderer.lays();
        if is_first {
            step("shade in corners");
            self.dots = f64::from(size[0]) * f64::from(size[1]);
            self.drops_models(projection, view);
            self.chooses(projection, view);
            self.shades(projection, view, size)?;
        }
        step("shadow of the sun");
        let settings = if is_first { self.settings(projection, view) } else { settings };
        if self.without != Some(Without::SunShadow) {
            self.shadows(projection, view, size, &settings, &mut beside)?;
        }
        step("shadows of the lamps");
        // Without perspective: as wide as the one with it that stands at the same place.
        let half = if projection[15] == 0.0 {
            projection[5].recip().atan()
        } else {
            crate::camera::FIELD / 2.0
        };
        if let Some((lamps, own)) = self.lamps.as_mut().zip(back(view)) {
            lamps.seen_from(self.renderer.gl(), [own[12], own[13], own[14]], 2.0 * half);
        }
        let casts = self.has_lamps && self.without != Some(Without::LampShadows);
        if let Some(lamps) = self.lamps.as_mut().filter(|_| casts)
            && let Some(own) = back(view)
        {
            let frame = Frame { settings: &settings, scrolled: self.lived };
            let into = anno_render::matrix::times(projection, view);
            lamps.casts(&mut self.renderer, [own[12], own[13], own[14]], &into, &frame);
        }
        if is_first {
            return Ok(());
        }
        step("shade in corners");
        if !self.has_shade() {
            return Ok(()); // the shade in corners belongs to the light of the game
        }
        self.shades(projection, view, size)
    }

    fn shades(&mut self, projection: &Matrix, view: &Matrix, size: [i32; 2]) -> Result<(), String> {
        // It lies on the scene pixel by pixel.
        let straight = projection;
        let projection = &self.shifted.unwrap_or(*projection);
        let settings = self.settings(projection, view);
        let frame = Frame { settings: &settings, scrolled: self.lived };
        self.renderer.eye = self.eye;
        self.renderer.corner([projection, straight], view, size, &frame)
    }

    /// The models of Anno 117 that cover too little of a picture of so many dots.
    fn drops_models(&mut self, projection: &Matrix, view: &Matrix) {
        let (Some(tiny), Some((place, angle, all))) = (&mut self.tiny, self.seen_from) else {
            return;
        };
        let side = if self.is_mirrored { -1.0 } else { 1.0 };
        let farther = farther(place);
        let [x, y, z] = place.map(|own| own * farther);
        let grown = self.living.as_ref().map_or(1.0, Living::grown);
        let (dots, is_whole_seen) = (self.dots, true); // the second is worked out there
        let look = Away { projection, view, side, dots, farther, grown, is_whole_seen };
        let renderer = &mut self.renderer;
        tiny.models(([side * x, y, z], angle), look, all, |block, is_out| {
            renderer.leaves_out(block, is_out)
        });
    }

    /// Choose how simple what stands still is drawn from there. Before the shadow, which has a mesh of its own choice.
    fn chooses(&mut self, projection: &Matrix, view: &Matrix) {
        let (Some(own), Some((place, angle, all))) = (&mut self.stills, self.seen_from) else {
            return;
        };
        let (renderer, side) = (&mut self.renderer, if self.is_mirrored { -1.0 } else { 1.0 });
        let mut has_changed = false;
        own.grown = self.living.as_ref().map_or(1.0, Living::grown);
        let from = (place, angle, side, farther(place));
        own.looks((projection, view), from, all, |block, [level, casts]| {
            renderer.takes(block, level, casts);
            has_changed = true;
        });
        if has_changed {
            renderer.moved(); // its shadow has that mesh too
        }
    }

    fn shadows(
        &mut self,
        projection: &Matrix,
        view: &Matrix,
        size: [i32; 2],
        settings: &Settings,
        beside: &mut [&mut Renderer],
    ) -> Result<(), String> {
        self.dots = f64::from(size[0]) * f64::from(size[1]);
        self.drops_models(projection, view);
        self.chooses(projection, view);
        let Some((rules, cut)) = &self.shadow else { return Ok(()) };
        let numbers = sun_box::ShadowRules {
            bias: rules.bias,
            slope_power: rules.slope_power as f32,
            depth_margin: rules.depth_margin,
        };
        let is_studio = self.light.game.is_none();
        let shining = Shining {
            rules: &numbers,
            sun: self.light.sun.map(f64::from),
            scene: self.room,
            seen: times(projection, view),
            softness: if is_studio { STUDIO_SOFTNESS } else { rules.softness as f32 },
            samples: if is_studio { STUDIO_SAMPLES } else { rules.samples as i32 },
            rows: if is_studio { &[] } else { &rules.rows },
        };
        let camera = Camera { projection: *projection, view: *view, size };
        let frame = Frame { settings, scrolled: self.lived };
        // Only the light of a game has its map in parts.
        if is_studio || !self.renderer.cast_parts(&shining, cut, &camera, &frame, beside)? {
            self.renderer.cast(&shining, &frame)?;
        }
        Ok(())
    }

    /// Where `draw` draws the scene next, if it has one sample a pixel.
    pub fn lays_into(&mut self, own: u32) {
        if !self.is_gone() {
            self.renderer.lays_into(own);
        }
    }

    /// How many samples a pixel the next picture has; None: it is not drawn into one that `lays_into` is told.
    pub fn has_samples(&mut self, own: Option<i32>) {
        self.renderer.has_samples(own.filter(|_| !self.is_gone()));
    }

    /// Whether `lays_into` may be told a picture with all those samples.
    pub fn lies_in_samples(&self) -> bool {
        self.renderer.lies_in_samples()
    }

    /// Where the next picture says how far things moved, and the ways to the screen (`OverTime::takes`).
    pub fn moves_into(&mut self, own: Option<(u32, [Matrix; 2])>) {
        let own = own.filter(|_| !self.is_gone());
        self.renderer.moves_into(own);
    }

    /// Whether it mirrors with rays by chance, which come to rest over several pictures.
    pub fn mirrors_over_time(&self) -> bool {
        self.wants_last() || self.mirror.as_ref().is_some_and(Mirror::is_over_time)
    }

    /// Whether walls mirror the picture before.
    pub fn wants_last(&self) -> bool {
        self.renderer.walls_mirror.is_some()
    }

    pub fn keeps(&mut self, scene: u32) {
        self.renderer.last_scene = scene;
    }

    /// So late is it by the clock of the window, or of the film that is being recorded.
    pub fn ticks(&mut self, now: f64) {
        self.clock = now;
        if let Some(lamps) = &mut self.lamps {
            lamps.ticks(now);
        }
    }

    /// For a single picture: no shadow of a lamp is on its way.
    pub fn shadows_at_once(&mut self, own: bool) {
        if let Some(lamps) = &mut self.lamps {
            lamps.shadows_at_once(own);
        }
    }

    /// The shadow still glides when nothing else moves: another picture is wanted.
    pub fn glides(&self) -> bool {
        self.renderer.sun_moves()
            || self.has_lamps && self.lamps.as_ref().is_some_and(Lamplight::is_behind)
    }

    /// Draw all that is solid, and the pictures that lie on it. What comes back is for
    /// `draw_through`: the games draw everything solid first, also what is not of this model.
    pub fn draw(&mut self, projection: &Matrix, view: &Matrix) -> Result<Rest, String> {
        if self.is_gone() {
            return Ok(Rest(false));
        }
        if let Some(own) = &mut self.living {
            let renderer = &mut self.renderer;
            own.looks((projection, view), self.lived, |block, [level, casts]| {
                renderer.takes(block, level, casts)
            });
        }
        self.chooses(projection, view);
        let settings = self.settings(projection, view);
        let frame = Frame { settings: &settings, scrolled: self.lived };
        if self.wires {
            self.renderer.draw_wires(&frame)?;
            return Ok(Rest(false));
        }
        if let Some(planned) = self.plans.ghost() {
            let (look, keeps) = (planned.look, self.plans.keeps_depth());
            self.renderer.draw_planned(&frame, look, keeps)?;
            self.plans.draw_lines(self.renderer.gl(), &settings);
            return Ok(Rest(false));
        }
        self.renderer.draw_solid(&frame)?;
        self.renderer.draw_collapse(&frame)?;
        if self.scan.is_some() {
            let away = &self.away;
            self.renderer.draw_edges(&frame, view, |block| moved(block, away))?;
        } else if self.burns() {
            self.renderer.draw_char(&frame)?;
        }
        if let Some(own) = &mut self.lava {
            let pose = self.lava_pose.as_ref();
            own.draw(self.renderer.gl(), (projection, view), &settings, pose, self.lived);
        }
        self.renderer.draw_laid(&frame)?;
        Ok(Rest(true))
    }

    /// Draw what is seen through, over all that is solid. *behind*: a copy of the light and one
    /// of the depth of what is drawn so far, for water.
    pub fn draw_through(
        &mut self,
        Rest(is_left): Rest,
        projection: &Matrix,
        view: &Matrix,
        behind: impl FnOnce(&Gl) -> Result<[u32; 2], String>,
    ) -> Result<(), String> {
        if !is_left {
            return Ok(());
        }
        // What was drawn since `draw` has its own pictures where those of this model were.
        let settings = self.settings(projection, view);
        let frame = Frame { settings: &settings, scrolled: self.lived };
        let away = &self.away;
        let (waves, ripples, lived) = (&mut self.waves, &mut self.ripples, self.lived);
        let copied = Cell::new(None);
        let before_water = |gl: &Gl| {
            let unit = usual::unit("u_water_waves").unwrap_or_default();
            if let Some(own) = waves {
                own.lay(gl, lived, unit);
            }
            let mut told = Settings::new();
            if let Some(own) = ripples {
                own.lay(gl, lived, unit);
                told.clone_from(&own.told);
            }
            let into = back(&times(projection, view));
            let found = behind(gl).map_err(|why| crate::journal::tells(&why)).ok().zip(into);
            let whole = |name: &str, on: bool| (name.into(), Value::Ints(1, vec![on.into()]));
            let mut own: Settings = vec![
                ("u_time".into(), Value::Floats(1, vec![lived as f32])),
                whole("u_water_has_scene", found.is_some()),
                whole("u_water_has_depth", found.is_some()),
            ];
            if let Some((textures, into)) = found {
                copied.set(Some(textures));
                let into = into.iter().map(|&own| own as f32).collect();
                own.push(("u_inv_view_proj".into(), Value::Matrices4(into)));
                // The scene lies where the second colours are: no water has those.
                for (name, texture) in ["u_second_diffuse", "u_water_depth"].iter().zip(textures) {
                    let unit = usual::unit(name).unwrap_or_default();
                    gl.glActiveTexture(TEXTURE0 + unit);
                    gl.glBindTexture(anno_render::gl::TEXTURE_2D, texture);
                }
            }
            own.extend(told);
            own
        };
        let mirror = self.mirror.as_mut().map(|mirror| Reflects {
            mirror,
            camera: [projection, view],
            straight: self.straight.as_ref().unwrap_or(projection),
            copied: &copied,
        });
        let middle = |block: &Block| moved(block, away);
        let half = self.living.as_ref().map(|own| own.mixed(lived)).unwrap_or_default();
        self.renderer.draw_half(&frame, view, middle, &half)?;
        self.renderer.draw_through(&frame, view, middle, before_water, mirror)?;
        Ok(())
    }
}

/// What `Shown::draw` leaves for `Shown::draw_through`: whether something is left.
#[must_use]
pub struct Rest(bool);

/// The middle of a *block* that a show moved *away* from its place, by its first corner.
fn moved(block: &Block, away: &HashMap<u32, Way>) -> [f64; 3] {
    let way = away.get(&block.corners.start).copied().unwrap_or_default();
    std::array::from_fn(|axis| block.middle[axis] + way[axis])
}

/// What `damage_dirt` of scene.frag reads; how much damage there is comes with the building.
fn dirty(own: &Dirt) -> [(String, Value); 3] {
    let floats = |own: &[f64]| own.iter().map(|&part| part as f32).collect();
    let [side, first, second] = own.scales;
    [
        ("u_dirt".into(), Value::Floats(4, floats(&[side, first, second, own.above]))),
        ("u_dirt_grows".into(), Value::Floats(3, floats(&own.grows))),
        ("u_dirt_color".into(), Value::Floats(3, floats(&own.color))),
    ]
}

/// Those *pieces* and the small *things* on them, which have numbers of their own.
fn with_things(pieces: &BTreeSet<u32>, (first, hosts): &(u32, Vec<u32>)) -> BTreeSet<u32> {
    let things = (*first..).zip(hosts).filter(|own| pieces.contains(own.1)).map(|own| own.0);
    pieces.iter().copied().chain(things).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_falls_takes_the_small_things_on_it_along() {
        // Three pieces, 0 to 2; the things 3 to 6 are on 1, 0, 1 and 2.
        let found = with_things(&BTreeSet::from([1, 2]), &(3, vec![1, 0, 1, 2]));
        assert_eq!(found, BTreeSet::from([1, 2, 3, 5, 6]));
    }
}
