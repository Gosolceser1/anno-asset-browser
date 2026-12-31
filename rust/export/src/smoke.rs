//! Smoke, steam, fire and sparks for Blender, in the extras of the file. An .rdp of the games is no rule for a simulation: it
//! holds the whole way of each particle, a row for each frame of its life. Those rows go into the file as they are, and
//! `tools/blender-scripts/blender_smoke.py` works out from the time alone where each particle is, as the vertex shader does
//! (`rust/render/shaders/particles.vert`; the shipped ones: `fx/particle.fx` of Anno 1800, `fx/particle_bindless.fx` of Anno 117).
//!
//! Water that falls, sparks and tall flames are lines (`anno_files::stream_rules`): each particle is a ribbon back along its way.
//!
//! NOT in the file, and told: trails, which need the places where their owner was, what only bends the picture behind it, waves on water.
use std::collections::HashMap;

use anno_files::effect_pictures::{self, Pictures as Shown};
use anno_files::effect_run::{Ends, Run};
use anno_files::emitter::{Emitter, Look};
use anno_files::game::{Game, Which};
use anno_files::json::Json;
use anno_files::particle_rules::ParticleRules;
use anno_files::rdp::{Material, Rdp};
use anno_files::stream_rules::{MARCHING, StreamRules};
use anno_files::trail_rules::TRAIL;

use crate::glb::{Glb, object};
use crate::pictures::{Pictures, Wanted};

/// Two moments that are this near to each other are one, as in `effect_run`.
const SAME: f64 = 1e-6;

/// A file, and the pictures that its entry names.
type Asked = (String, Option<[u32; 3]>, Option<String>);

pub struct Smoke {
    rules: ParticleRules,
    /// Read when the first line asks for them. Inside None: NOT FOUND.
    lines: Option<Option<StreamRules>>,
    /// Of each file, with the pictures that its entry names: its number in `all`. None: nothing of it can be shown.
    known: HashMap<Asked, Option<usize>>,
    all: Vec<Json>,
    /// Seconds of one run, whether it begins again, and its frames.
    runs: Vec<(f64, bool, f64)>,
    /// What is not in the file.
    pub problems: Vec<String>,
}

impl Smoke {
    pub fn new(game: &Game) -> Self {
        let mut problems = Vec::new();
        let rules = ParticleRules::read(game, &mut problems);
        problems.iter_mut().for_each(|own| *own = format!("NOT FOUND, of smoke: {own}"));
        Self {
            rules,
            lines: None,
            known: HashMap::new(),
            all: Vec::new(),
            runs: Vec::new(),
            problems,
        }
    }

    /// What the node of *own* says; empty: nothing of it can be shown.
    pub fn of(
        &mut self,
        own: &Emitter,
        game: &Game,
        pictures: &mut Pictures,
        glb: &mut Glb,
    ) -> Vec<Json> {
        let key = (own.file.clone(), own.look.pictures, own.look.sheet.clone());
        let number = match self.known.get(&key) {
            Some(&number) => number,
            None => {
                let number = self.brings(own, game, pictures, glb);
                self.known.insert(key, number);
                number
            }
        };
        let Some(number) = number else { return Vec::new() };
        let (each, is_looped, frames) = self.runs[number];
        let wind = self.rules.wind.unwrap_or(0.0);
        let look = &own.look;
        let step = self.rules.out_of_step.filter(|_| is_looped).map_or(0.0, |[steps, share]| {
            (own.entry as f64).rem_euclid(steps) * share * each * look.speed
        });
        let is_night = own
            .gates
            .iter()
            .any(|own| own.slice.as_ref().is_some_and(|own| (0..=2).contains(&own.number)));
        if own.gates.iter().any(|own| own.need != 0) {
            self.problems.push(format!("{}: when it comes and goes", own.file));
        }
        let one = |on: [f64; 2], round: f64, ends: Ends| {
            let (stays, goes_on) = match ends {
                Ends::Gone => (false, false),
                Ends::Off { keeps_time, .. } => (true, keeps_time && is_looped),
            };
            object([
                ("effect", number.into()),
                ("tint", look.tint.iter().copied().collect()),
                ("glow", look.glow.into()),
                ("period", (each * look.speed).into()),
                ("speed", look.speed.into()),
                ("later", step.into()),
                // Metres for each frame of its life, by the square of its age and the strength of the wind.
                ("wind", (each * 1000.0 / frames * look.speed * look.wind * wind).into()),
                // Seconds of the object: when it is switched on and off, and after how many it all begins again.
                ("from", on[0].into()),
                ("to", if on[1].is_finite() { on[1].into() } else { false.into() }), // false: never
                ("round", round.into()),
                ("stays", stays.into()),
                ("goesOn", goes_on.into()),
                // It is not born at once where the object opens: it has been there for long.
                ("isFull", (look.is_bound || on[0] <= SAME).into()),
                ("isNight", is_night.into()),
            ])
        };
        match &own.run {
            Run::Own => {
                vec![one([0.0, f64::INFINITY], 0.0, Ends::Off { keeps_time: true, fades: None })]
            }
            Run::Windows { clock, windows, ends } => {
                let is_round = clock.is_looped && clock.length > 0.0;
                let round = if is_round { clock.length / clock.speed } else { 0.0 };
                let on = windows.iter().filter(|own| own.end > own.start).map(|own| {
                    let stays = !is_round && own.end >= clock.length;
                    // On from the first moment to the last of each round: it is never off.
                    let is_always = is_round && own.start <= SAME && own.end >= clock.length;
                    let end =
                        if stays || is_always { f64::INFINITY } else { own.end / clock.speed };
                    ([own.start / clock.speed, end], is_always && is_looped)
                });
                on.map(|(on, is_always)| match is_always && matches!(ends, Ends::Off { .. }) {
                    true => one(on, 0.0, *ends),
                    false => one(on, round, *ends),
                })
                .collect()
            }
        }
    }

    /// The effect of that entry goes into the file.
    fn brings(
        &mut self,
        own: &Emitter,
        game: &Game,
        pictures: &mut Pictures,
        glb: &mut Glb,
    ) -> Option<usize> {
        let read = || Rdp::read(&game.bytes(&own.file)?, game.effect_units()?);
        let mut effect = match read() {
            Ok(effect) => effect,
            Err(why) => {
                self.problems.push(format!("{}: {why}", own.file));
                return None;
            }
        };
        if let Some(sheet) = &own.look.sheet {
            effect.texture_path.clone_from(sheet);
        }
        let shown = effect_pictures::pictures(&effect, game).materials;
        let mut parts = Vec::new();
        for (number, (material, shown)) in effect.materials.iter().zip(shown).enumerate() {
            let why = match (material.line_type, material.draws_colour(), &shown) {
                (MARCHING, true, Some(_))
                    if self.lines.get_or_insert_with(|| StreamRules::read(game)).is_none() =>
                {
                    "NOT FOUND, how the game draws a line"
                }
                (0 | MARCHING, true, Some(shown)) => {
                    match self.part(
                        &effect,
                        number,
                        (material, shown),
                        &own.look,
                        (game, pictures, glb),
                    ) {
                        Some(Ok(part)) => {
                            parts.push(part);
                            continue;
                        }
                        Some(Err(why)) => why,
                        None => continue, // no particle has that material
                    }
                }
                (0 | MARCHING, true, None) => "its picture is not there",
                (0, false, _) if material.bends_scene() => "it only bends the picture behind it",
                (_, false, _) => "it goes into the water",
                (TRAIL, ..) => "a trail, which is only there behind something that moves",
                _ => "a kind of line that is not known",
            };
            self.problems.push(format!("{}: {why}", own.file));
        }
        if parts.is_empty() {
            return None;
        }
        let rows = effect.texels();
        let ticks = glb.floats(&rows, None, false);
        let name = own.file.rsplit('/').next().unwrap_or(&own.file);
        self.all.push(object([
            ("name", name.into()),
            ("frames", effect.frame_count.into()),
            ("isLooped", effect.looped.into()),
            ("isLit", effect.lighting.into()),
            // A row of 16 for each frame of each life: x y z 0, the turn x y z w, the size x y z, its material, red green blue alpha.
            ("ticks", ticks.into()),
            ("parts", Json::List(parts)),
        ]));
        self.runs.push((effect.duration(), effect.looped, effect.frame_count.max(1) as f64));
        Some(self.all.len() - 1)
    }

    /// Those of its particles that have one material. None: there are none.
    fn part(
        &self,
        effect: &Rdp,
        number: usize,
        (own, shown): (&Material, &Shown),
        look: &Look,
        (game, pictures, glb): (&Game, &mut Pictures, &mut Glb),
    ) -> Option<Result<Json, &'static str>> {
        let all = effect.particles.iter().enumerate().filter(|own| own.1.material == number);
        // Start, life, span, first row, then how late it is and its number.
        let (lives, others): (Vec<[f32; 4]>, Vec<[f32; 2]>) = all
            .map(|(at, own)| {
                let lives = [own.starts, own.life, own.span, own.first_tick].map(|own| own as f32);
                (lives, [own.late as f32, at as f32])
            })
            .unzip();
        if lives.is_empty() {
            return None;
        }
        // Anno 117 colours a grey picture by a strip of colours, by its red as it is stored.
        let mut said = Vec::new();
        for (name, file) in [("ramp", &shown.albedo_ramp), ("glowRamp", &shown.emissive_ramp)] {
            let Some(file) = file else { continue };
            let Some(own) = pictures.of(&Wanted::Plain { file: file.clone() }, glb) else {
                return Some(Err("its strip of colours cannot be read"));
            };
            said.push((name.to_owned(), own.into()));
        }
        let Some(texture) = pictures.of(&Wanted::Plain { file: shown.color.clone() }, glb) else {
            return Some(Err("its picture cannot be read"));
        };
        let Some([across, down]) = pictures.size(&shown.color) else {
            return Some(Err("its picture cannot be read"));
        };
        // Without a word in the cfg: square pictures in one row.
        let grid = look.pictures.map(|own| own.map(f64::from)).unwrap_or_else(|| {
            let count = (across / down).floor().max(1.0);
            [count, 1.0, count]
        });
        let plays = !own.movie_tex_path.is_empty() && own.movie_fps >= 0.0 && grid[2] > 0.0;
        let line = self.lines.flatten().filter(|_| own.line_type == MARCHING);
        // A line shows its part of the picture without the edge, and with a film the whole of it.
        let crop = match (line, own.movie_fps == -1.0) {
            (None, _) => own.crop,
            (Some(_), true) => {
                let ([left, top, wide, high], x, y) = (own.crop, 1.0 / across, 1.0 / down);
                [left + x, top + y, wide - 2.0 * x, high - 2.0 * y]
            }
            (Some(_), false) => [0.0, 0.0, 1.0, 1.0],
        };
        if let Some(rules) = line {
            said.push((
                "line".into(),
                object([
                    ("pieces", f64::from(rules.pieces).into()),
                    // How long a piece is, as a share of the run of the effect.
                    ("step", (own.line_length * rules.step).into()),
                    ("tiling", own.line_tiling.into()),
                    ("brightest", rules.brightest.into()),
                ]),
            ));
        }
        let film = match plays && line.is_none() {
            false => "still",
            true if own.movie_fps > 0.0 => "rounds",
            true => "life",
        };
        let is_117 = game.which == Which::Anno117;
        let faces = match own.view_aligned {
            0 => "turns",
            2 if is_117 => "upright",
            _ => "camera",
        };
        let shares = self.rules.shares.as_ref().map_or(1.0, |own| own.ambient + own.diffuse);
        said.extend(
            [
                ("texture", texture.into()),
                ("lives", glb.floats(&lives, None, false).into()),
                ("others", glb.floats(&others, None, false).into()),
                ("adds", own.additive.into()),
                ("faces", faces.into()),
                ("film", film.into()),
                ("grid", grid.into_iter().collect()),
                ("fps", own.movie_fps.max(0.0).into()),
                ("crop", crop.into_iter().collect()),
                ("offset", own.center_offset.into_iter().collect()),
                ("boost", own.boost().into()),
                ("light", shares.into()),
                ("fadesAtEdge", (!(is_117 && own.disable_view_angle_fade)).into()),
                // After its own turn and before its size in Anno 117, before both in Anno 1800.
                ("offsetFirst", (!is_117).into()),
            ]
            .map(|(name, own): (&str, Json)| (name.to_owned(), own)),
        );
        Some(Ok(Json::Object(said)))
    }

    /// What the file says of all of them. None: there is nothing.
    pub fn told(&mut self) -> Option<Json> {
        let all = std::mem::take(&mut self.all);
        let least = self.rules.least_alpha.unwrap_or(0.0);
        (!all.is_empty())
            .then(|| object([("leastAlpha", least.into()), ("effects", Json::List(all))]))
    }
}
