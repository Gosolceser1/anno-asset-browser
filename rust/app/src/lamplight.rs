//! The lamps of an object and when they shine: from the LIGHT entries of its .cfg files to what the
//! shader takes.
//!
//! At dusk they come slowly: `gate::Running`.
use anno_files::cfg::rotated;
use anno_files::daylight::Hour;
use anno_files::game::{Game, Which};
use anno_files::gate::{self, Running};
use anno_files::lamp_afar::Afar;
use anno_files::lamp_light::{self, Now, Rules};
use anno_files::lamp_shadow_117::{self, ShadowRules};
use anno_files::lamps::Lamp;
use anno_files::parts::Parts;
use anno_files::sequence::Script;
use anno_files::volume_rules::VolumeRules;
use anno_render::gl::Gl;
use anno_render::lamp_shadows_117::{self, Shadows};
use anno_render::lamps::{Lamp as Lit, Lamps};
use anno_render::renderer::{Frame, Renderer};
use anno_render::scene::Settings;
use anno_render::volumes::{Glow, Texts, Volumes};

use crate::carried::{Carried, Moved, Now as Gone};
use crate::figure::hook::{Hook, Where};
use crate::model::is_mirrored;
use crate::unit_scale;
use anno_crowd::cutting::split::Split;
use anno_effects::chunks;
use anno_effects::shape::{minus, plus};
use anno_effects::small::{self, Lights};

type Matrix = [f64; 16]; // column by column

/// A lamp, and what it goes with.
struct One {
    lamp: Lamp,
    gates: Vec<Running>,
    /// Its place in `Parts::lamps`.
    number: usize,
    hook: Option<Hook>,
    /// When somebody has it with them; None: it is nobody's.
    with: Option<Script>,
    /// Where it was first, in the space of the view: there it belongs to a piece.
    rest: [f64; 3],
}

/// What draws the light that lamps leave in the air.
struct Air {
    rules: VolumeRules,
    texts: Texts,
    /// Its pictures by their names, None: not there.
    pictures: Vec<(String, Option<Vec<u8>>)>,
    card: Option<Volumes>,
}

impl Air {
    /// None: none of the *lamps* leaves any, or it was told what was not found.
    fn of(lamps: &[One], game: &Game) -> Option<Self> {
        let leaves = |own: &&One| leaves_light(&own.lamp);
        if !lamps.iter().any(|own| leaves(&own)) {
            return None;
        }
        let read = || Ok::<_, String>((VolumeRules::read(game)?, Texts::read(game)?));
        let told = |why: &String| {
            crate::journal::tells(&format!("NOT FOUND, no lamp glows in the air: {why}"));
        };
        let (rules, texts) = read().inspect_err(told).ok()?;
        let own = lamps.iter().filter(leaves).filter_map(|own| own.lamp.volume_picture.clone());
        let mut names: Vec<String> = own.filter(|own| !own.is_empty()).collect();
        if lamps.iter().any(|own| own.lamp.has_flare) {
            names.extend(rules.flares.as_ref().map(|own| own.picture.clone()));
        }
        names.sort_unstable();
        names.dedup();
        let shipped = |name: String| {
            let path = name.replace('\\', "/").to_lowercase();
            let path = path.rsplit_once('.').map_or(&path[..], |own| own.0);
            let bytes = game.bytes(&format!("{path}_0.dds")).ok();
            (name, bytes)
        };
        let pictures = names.into_iter().map(shipped).collect();
        Some(Self { rules, texts, pictures, card: None })
    }
}

fn leaves_light(own: &Lamp) -> bool {
    own.volume > 0.0 || own.has_flare
}

/// Read with the object, before there is a card.
pub struct Lamplight {
    rules: Rules,
    cells: [usize; 3],
    lamps: Vec<One>,
    /// What each of them stands on; made when the pieces move first.
    stands: Option<Carried>,
    /// The piece or small thing that the joint of each of `Parts::lamps` moves.
    carriers: Vec<Option<usize>>,
    /// Where they went with their pieces; empty: all are at home.
    gone: Vec<Gone>,
    /// What a show does with them.
    shown: Option<Lights>,
    kind: small::Lamps,
    /// What its game colours the lamps with while it is planned; None: none shines (`Plans::tint`).
    tint: Option<[f64; 4]>,
    /// 1, or -1 where the view shows the x of the game mirrored.
    side: f64,
    card: Option<Lamps>,
    air: Option<Air>,
    /// What of it is in the air now.
    glows: Vec<Glow>,
    /// What shines now, with its place in `lamps`.
    /// Those that shine now, by their numbers.
    lit: Vec<(usize, Lit)>,
    /// Those that cast a shadow, where they would be if they did not sway.
    casting: Vec<(usize, lamp_light::Shining)>,
    /// How they are dimmed from far away, with the numbers of `unit_scale::camera`. None: never.
    pub afar: Option<(Afar, [f64; 2])>,
    /// Where the camera stands and how wide it looks.
    seen: Option<([f64; 3], f64)>,
    /// Only Anno 117 has them.
    shadows: Option<(lamp_shadows_117::Texts, Shadows)>,
}

/// What the scene shader of that *game* gets where lamps cast shadows; None: they do not there, or it was not found.
pub fn shadow_texts(game: &Game) -> Option<lamp_shadows_117::Texts> {
    let casts = game.which == Which::Anno117 && lamp_shadow_117::are_on(game) != Some(false);
    casts.then(|| ShadowRules::read(game).ok())?.map(|own| lamp_shadows_117::Texts::new(&own))
}

impl Lamplight {
    /// Where each of them was first, in the space of the view.
    pub fn places(&self) -> Vec<[f64; 3]> {
        self.lamps.iter().map(|own| own.rest).collect()
    }

    /// None: nothing of it lights surfaces, or it was told what was not found.
    pub fn of(found: &Parts, game: &Game) -> Option<Self> {
        let lit = found
            .lamps
            .iter()
            .enumerate()
            .filter(|own| own.1.lights_surfaces || leaves_light(own.1));
        let (lamps, others): (Vec<_>, Vec<_>) = lit.partition(|own| Rules::knows(own.1));
        let with = |number: usize| {
            found.people.iter().find_map(|own| {
                let runs = own.lamps.iter().find(|own| own.0 == number)?.1.clone();
                Some(Script { runs, ..own.script.clone() })
            })
        };
        let side = if is_mirrored(game.which) { -1.0 } else { 1.0 };
        let one = |(number, lamp): (usize, &Lamp)| One {
            lamp: lamp.clone(),
            gates: Vec::new(),
            number,
            hook: None,
            with: with(number),
            rest: [side * lamp.place.position[0], lamp.place.position[1], lamp.place.position[2]],
        };
        if !others.is_empty() {
            let many = others.len();
            crate::journal::tells(&format!("NOT DRAWN: {many} lamps that shine with an area"));
        }
        if lamps.is_empty() {
            return None;
        }
        let told = |why: &str| crate::journal::tells(&format!("NOT FOUND, no lamp shines: {why}"));
        let rules = Rules::read(game).inspect_err(|why| told(why)).ok()?;
        let cells = lamp_light::cells(game);
        if cells.is_none() {
            told("the cells of functions_light.fxh");
        }
        let lamps: Vec<One> = lamps.into_iter().map(one).collect();
        let afar = Afar::read(game).and_then(|own| Ok((own, unit_scale::camera(game)?)));
        let afar = afar
            .inspect_err(|why| crate::journal::tells(&format!("NOT FOUND, far lamps stay: {why}")))
            .ok();
        let (stands, gone, glows) = (None, Vec::new(), Vec::new());
        let carriers = Vec::new();
        let air = Air::of(&lamps, game);
        let casts = game.which == Which::Anno117 && lamps.iter().any(|own| own.lamp.casts_shadows);
        let casts = casts && lamp_shadow_117::are_on(game) != Some(false);
        let shadows = casts.then(|| ShadowRules::read(game)).and_then(|own| {
            let told = |why: &String| {
                crate::journal::tells(&format!("NOT FOUND, no lamp casts a shadow: {why}"));
            };
            own.inspect_err(told).ok()
        });
        let shadows = shadows.map(|own| (lamp_shadows_117::Texts::new(&own), Shadows::new(own)));
        let (cells, lit) = (cells?, Vec::new());
        Some(Self {
            rules,
            afar,
            seen: None,
            cells,
            lamps,
            side,
            stands,
            carriers,
            gone,
            shown: None,
            kind: match game.which {
                Which::Anno1800 => small::Lamps::Electric,
                Which::Anno117 => small::Lamps::Flames,
            },
            tint: Some([1.0; 4]),
            card: None,
            air,
            glows,
            lit,
            casting: Vec::new(),
            shadows,
        })
    }

    /// The *hooks* of `Living::lamps`; empty: nothing of it moves. A lamp that hangs on
    /// something that is not there is left out.
    pub fn hangs(&mut self, hooks: &[Option<Hook>]) {
        let before = self.lamps.len();
        self.lamps.retain_mut(|own| {
            own.hook = hooks.get(own.number).cloned().flatten();
            own.hook.is_some() || own.lamp.hung.is_empty()
        });
        let many = before - self.lamps.len();
        if many > 0 {
            crate::journal::tells(&format!("NOT DRAWN: {many} lamps that hang on nothing"));
        }
    }

    /// What `Living::carriers` found for them.
    pub fn carried_by(&mut self, carriers: Vec<Option<usize>>) {
        self.carriers = carriers;
    }

    /// Those on something that moves stand where they are when it begins: from there on they go
    /// with their pieces. *place_of*: `Living::where_is`.
    pub fn settles(&mut self, place_of: impl Fn(&Hook) -> Option<Where>) {
        for own in &mut self.lamps {
            if let Some(Where { matrix, .. }) = own.hook.as_ref().and_then(&place_of) {
                let [x, y, z] = stands(&matrix).0;
                own.rest = [self.side * x, y, z];
            }
        }
    }

    /// Whether they change while nothing else does.
    pub fn changes(&self) -> bool {
        self.lamps.iter().any(|own| own.lamp.graph.len() > 1 || sways(&own.lamp))
    }

    /// The pieces of the *split* have *moved*.
    pub fn goes(&mut self, split: &Split, moved: &Moved) {
        let rest = self.lamps.iter().map(|own| (own.rest, false));
        let stands = self.stands.get_or_insert_with(|| {
            let by = self.lamps.iter().map(|own| self.carriers.get(own.number).copied().flatten());
            Carried::new(split, rest).held(split, by)
        });
        self.gone.clear();
        self.gone.extend(stands.now(moved));
    }

    /// All pieces are at their places.
    pub fn home(&mut self) {
        self.gone.clear();
        self.shown = None;
    }

    /// The *lights* of the building are that bright in a show.
    pub fn in_show(&mut self, lights: Lights) {
        self.shown = Some(lights);
    }

    /// They have that *tint* from the next `take` on (`Plans::tint`); whether it is another.
    pub fn tinted(&mut self, tint: Option<[f64; 4]>) -> bool {
        std::mem::replace(&mut self.tint, tint) != tint
    }

    /// Let those shine that do at the second *now* of an *hour*. *place_of*: `Living::where_is`; *is_there*: whether
    /// there is anything of the model at that place, or it is cut off or not built yet.
    pub fn take(
        &mut self,
        gl: &Gl,
        now: f64,
        hour: &Hour,
        is_there: impl Fn([f64; 3]) -> bool,
        place_of: impl Fn(&Hook) -> Option<Where>,
    ) {
        let mut lit = std::mem::take(&mut self.lit);
        lit.clear();
        self.glows.clear();
        self.casting.clear();
        let tint = self.tint.unwrap_or_default();
        let shining = if self.tint.is_some() { &mut self.lamps[..] } else { &mut [] };
        for (number, own) in shining.iter_mut().enumerate() {
            let One { lamp, gates, hook, with, rest, .. } = own;
            let (matrix, own_second, seen) = match hook {
                // Whoever has it is not seen now.
                Some(hook) => match place_of(hook) {
                    Some(own) => (Some(own.matrix), own.now, own.share),
                    None => continue,
                },
                None => (None, now, 1.0),
            };
            // What somebody has with them begins with each part of their script.
            let time = match with {
                Some(script) => match script.at(own_second) {
                    Some((_, since)) => since,
                    None => continue,
                },
                None => own_second,
            };
            let shown = gate::through(&lamp.gates, gates, time, time, |own| hour.shows(own));
            let (position, aim, scale) = matrix.map_or_else(
                || {
                    let own = lamp.place;
                    let scale = own.scale.into_iter().map(f64::abs).fold(0.0, f64::max);
                    (own.position, rotated(own.rotation, [0.0, -1.0, 0.0]), scale)
                },
                |own| stands(&own),
            );
            let turned = |[x, y, z]: [f64; 3]| [self.side * x, y, z];
            let swayed = self.rules.swayed(lamp, time);
            let position = turned(position);
            let mut place = std::array::from_fn(|axis| position[axis] + turned(swayed)[axis]);
            let (mut aim, mut share, mut still) = (turned(aim), seen, position);
            if let Some(gone) = self.gone.get(number) {
                // As its piece turns about the place where it stood first.
                let goes = |at| plus(gone.place, chunks::turned(minus(at, *rest), gone.turn));
                (place, still) = (goes(place), goes(still));
                (aim, share) = (chunks::turned(aim, gone.turn), gone.share * seen);
            }
            share *= self.shown.map_or(1.0, |own| own.of(self.kind, number as u32));
            if share <= 0.0 || !is_there(place) {
                continue;
            }
            let now = Now {
                seconds: time,
                place,
                aim,
                color: std::array::from_fn(|axis| shown.color[axis] * tint[axis]),
                scale: shown.scale * scale * share,
            };
            if let Some(air) = self.air.as_ref().filter(|_| leaves_light(lamp))
                && let Some(own) = self.rules.in_air(lamp, &now, air.rules.share)
            {
                let [inner, outer] = lamp.cone;
                let has_flare = lamp.has_flare && lamp.kind == 0;
                self.glows.push(Glow {
                    place,
                    reach: own.reach,
                    color: own.color,
                    flare: has_flare.then_some(own.own),
                    falloff: own.falloff,
                    volume: lamp.volume,
                    is_spot: lamp.kind != 0,
                    aim,
                    angle: outer,
                    delta: 1.0 / (inner.cos() - outer.cos()).max(1e-4),
                    base_offset: lamp.base_offset,
                    picture: lamp.volume_picture.clone(),
                });
            }
            let is_loose = matrix.is_some() || sways(lamp) || number < self.gone.len();
            if let Some(shining) = self.rules.shining(lamp, &now) {
                let tile = self.shadows.as_ref().map_or([0.0; 3], |own| own.1.tile(number));
                lit.push((number, Lit { shining, is_loose, tile }));
            }
            // Anno 117 draws a map from where a lamp stands; it sways only in what shines: 0x1423307a0
            // has one caller, 0x142585109, that sends the lamps to the card. So a torch keeps its map.
            let casting = self.rules.casting(lamp, &Now { place: still, ..now });
            self.casting.extend(casting.map(|own| (number, own)));
        }
        self.lit = lit;
        self.sends(gl);
    }

    fn sends(&mut self, gl: &Gl) {
        let lit = self.lit.iter().filter_map(|own| {
            let share = self.left(&own.1.shining);
            let color = own.1.shining.color.map(|own| own * share);
            let shining = lamp_light::Shining { color, ..own.1.shining };
            (share > 0.0).then_some(Lit { shining, ..own.1 })
        });
        let lit: Vec<Lit> = lit.collect();
        let cells = self.cells;
        let card = self.card.get_or_insert_with(|| Lamps::new(gl, cells));
        card.take(gl, &lit);
        if card.left_out > 0 {
            let many = card.left_out;
            crate::journal::tells(&format!("NOT DRAWN: {many} lamps, too many for the shader"));
        }
    }

    /// What the renderer needs to know of their shadows before it gets the model.
    pub fn shadow_texts(&self) -> Option<lamp_shadows_117::Texts> {
        self.shadows.as_ref().map(|own| own.0.clone())
    }

    /// How much of that lamp the camera sees from where it stands.
    fn left(&self, lamp: &lamp_light::Shining) -> f64 {
        let both = self.afar.as_ref().zip(self.seen);
        both.map_or(1.0, |((own, _), (eye, wide))| own.share(lamp, eye, wide))
    }

    /// The camera stands at *eye*, and its angle from top to bottom is *angle*.
    pub fn seen_from(&mut self, gl: &Gl, eye: [f64; 3], angle: f64) {
        let shares = |own: &Self| -> Vec<f64> {
            own.lit.iter().map(|(_, lamp)| own.left(&lamp.shining)).collect()
        };
        let before = shares(self);
        let wide = self.afar.as_ref().map(|own| unit_scale::scale(own.1, angle));
        self.seen = wide.map(|wide| (eye, wide));
        if shares(self) != before {
            self.sends(gl);
        }
    }

    /// Let those cast shadows that do, before the picture that *eye* sees and *into* makes.
    pub fn casts(&mut self, renderer: &mut Renderer, eye: [f64; 3], into: &Matrix, frame: &Frame) {
        // Also those that are dimmed away by distance: Anno 117 dims for the card alone. One that is
        // off is not on its list (0x142330a00).
        let Some((_, shadows)) = &mut self.shadows else { return };
        if let Err(why) = renderer.cast_lamps(shadows, &self.casting, eye, into, frame) {
            crate::journal::tells(&format!("NOT DRAWN: the shadows of the lamps: {why}"));
            self.shadows = None;
        }
        for (number, own) in &mut self.lit {
            own.tile = self.shadows.as_ref().map_or([0.0; 3], |own| own.1.tile(*number));
        }
        self.sends(renderer.gl());
    }

    /// Some shadow still shows things where they were: another picture is wanted.
    pub fn is_behind(&self) -> bool {
        self.shadows.as_ref().is_some_and(|own| own.1.behind)
    }

    /// So late is it by the clock by which their shadows come and go.
    pub fn ticks(&mut self, now: f64) {
        if let Some((_, shadows)) = &mut self.shadows {
            shadows.now = now;
        }
    }

    /// For a single picture: their shadows are there or not, none on its way.
    pub fn shadows_at_once(&mut self, own: bool) {
        if let Some((_, shadows)) = &mut self.shadows {
            shadows.at_once = own;
        }
    }

    /// Those that shine in this picture.
    pub fn shining(&self) -> Vec<lamp_light::Shining> {
        self.lit.iter().map(|own| own.1.shining).collect()
    }

    pub fn settings(&self) -> Settings {
        self.card.as_ref().map(Lamps::settings).unwrap_or_default()
    }

    pub fn has_glows(&self) -> bool {
        !self.glows.is_empty()
    }

    /// Add the light in the air to the scene that is bound. *depth*: a copy of its depth.
    pub fn draw_air(&mut self, gl: &Gl, camera: (&Matrix, &Matrix), height: i32, depth: u32) {
        let Some(air) = &mut self.air else { return };
        if air.card.is_none() {
            let Some(mut own) = Volumes::new(gl, air.rules.clone(), air.texts.clone()) else {
                return;
            };
            for (name, file) in &air.pictures {
                own.takes(gl, name, file.as_deref());
            }
            air.card = Some(own);
        }
        let Some(card) = &mut air.card else { return };
        card.draw(gl, camera, height, depth, &self.glows);
        for own in card.missing.drain(..) {
            crate::journal::tells(&format!("NOT FOUND: {own}"));
        }
    }

    /// The same for the lens flares, which come after the smoke.
    pub fn draw_flares(&mut self, gl: &Gl, camera: (&Matrix, &Matrix), depth: u32) {
        let card = self.air.as_mut().and_then(|own| own.card.as_mut());
        if let Some(card) = card.filter(|own| own.has_flares()) {
            card.flares(gl, camera, depth);
        }
    }

    /// How many there are.
    pub fn count(&self) -> usize {
        self.lamps.len()
    }
}

/// Where a matrix puts a lamp, where its -y goes, and how large it makes it.
fn stands(own: &Matrix) -> ([f64; 3], [f64; 3], f64) {
    let column = |at: usize| [own[4 * at], own[4 * at + 1], own[4 * at + 2]];
    let size = |own: [f64; 3]| own.iter().map(|at| at * at).sum::<f64>().sqrt();
    let down = column(1);
    let long = size(down).max(f64::MIN_POSITIVE);
    (column(3), down.map(|at| -at / long), (0..3).map(|at| size(column(at))).fold(0.0, f64::max))
}

fn sways(own: &Lamp) -> bool {
    own.more.is_some_and(|own| own.sway.iter().any(|&far| far != 0.0))
}
