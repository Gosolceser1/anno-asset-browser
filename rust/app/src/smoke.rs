//! Smoke, steam, fire and water of an object: the PARTICLE entries of its .cfg files, each while
//! the sequence that plays has it on. The twin of `frame_draws` in app/particle_playback.py.
use std::collections::HashMap;

use anno_crowd::cutting::split::Split;
use anno_effects::chunks::turned;
use anno_effects::shape::length;
use anno_effects::small::Lamps;
use anno_files::bend_rules::BendRules;
use anno_files::daylight::Hour;
use anno_files::effect_afar::{self, EffectAfar};
use anno_files::effect_run::Habits;
use anno_files::effect_size::EffectSize;
use anno_files::emitter::{Emitter, Run};
use anno_files::game::{Game, Which};
use anno_files::gate::{self, Running};
use anno_files::particle_rules::ParticleRules;
use anno_files::parts::Parts;
use anno_files::rdp::Tick;
use anno_files::sequence::Script;
use anno_files::stream_rules::{MARCHING, StreamRules};
use anno_files::trail_rules::{TRAIL, TrailRules, Turn};
use anno_render::gl::Gl;
use anno_render::matrix::Matrix;
use anno_render::particles::{How, Particles, Stands};
use anno_render::trail::Trail;

use crate::carried::{Carried, Moved, Now as Gone};
use crate::figure::hook::{Hook, Where};
use crate::model::is_mirrored;
use crate::shipped::Shipped;
use crate::slicing::Shape;
use crate::unit_scale;

/// Of an object without a model: moments of a run at which an effect is looked for, and so many
/// states of its particles tell how large it is.
const MOMENTS: u32 = 16;
const MOST_STATES: usize = 400;
/// Where one looks for the moment at which an effect is to be seen: so many moments, so many of them in a second.
const BEGINS: u32 = 75;
const STEPS_EACH: f64 = 30.0;

struct One {
    emitter: Emitter,
    /// Its number in `Smoke::kinds`.
    kind: usize,
    gates: Vec<Running>,
    /// Where it stands in the view; with a hook only at first.
    matrix: Matrix,
    /// Its place in `Parts::effects`.
    number: usize,
    hook: Option<Hook>,
    /// When somebody has it with them; None: it is nobody's.
    with: Option<Script>,
    /// The hook was asked once: `matrix` is where it was then.
    is_placed: bool,
    /// Its number in `Smoke::trails`; None: its particles go with it.
    left: Option<usize>,
    /// How large it counts when the game leaves out what is small; None: NOT FOUND.
    size: Option<f64>,
    /// How much of it is seen from where the camera is.
    near: f64,
}

/// Read with the object, before there is a card.
pub struct Smoke {
    kinds: Vec<Shipped>,
    /// Their numbers on the card; None: that kind cannot be drawn.
    numbers: Vec<Option<usize>>,
    all: Vec<One>,
    rules: ParticleRules,
    /// -1: the view has left and right the other way round than the game.
    side: f64,
    /// None: none of them is one, or it was NOT FOUND.
    streams: Option<StreamRules>,
    lines: Option<TrailRules>,
    trails: Vec<Trail>,
    bends: Option<BendRules>,
    /// What each stands on; made when the pieces move first.
    stands: Option<Carried>,
    /// The piece or small thing that carries each of `Parts::effects`; None, or none: the nearest.
    carriers: Vec<Option<usize>>,
    /// Where they went with their pieces; empty: all are at home.
    gone: Vec<Gone>,
    /// After so many seconds those that play once begin again; 0: they do not.
    again: f64,
    /// Anno 1800: what plays once begins when whoever has it comes into sight (Job 191). Not proven for Anno 117.
    waits: bool,
    /// How they thin out from far away, with the numbers of `unit_scale::camera`; None: they do not.
    afar: Option<(EffectAfar, [f64; 2])>,
    /// Where the camera stands in the view, and its `unit_scale::scale`; None: all of them are wanted whole.
    eye: Option<([f64; 3], f64)>,
}

/// From the space of the game into that of the view, by its *side*.
fn mirrored(mut own: Matrix, side: f64) -> Matrix {
    (0..4).for_each(|column| own[4 * column] *= side);
    own
}

/// How far a particle reaches to each side: a picture by half of its longest side, a line by its own width.
fn half_of(line: i64, tick: &Tick) -> f64 {
    match line {
        0 => 0.5 * tick.scale.map(f64::abs).into_iter().fold(0.0, f64::max),
        _ => tick.scale[0].abs(),
    }
}

/// The seconds that an effect has run which no part of a sequence starts, at its second *now*, when what has it has been
/// seen for *there* seconds. *waits*: it began only then.
fn runs_for(waits: bool, now: f64, there: f64) -> f64 {
    if waits { there } else { now }
}

/// How many times larger that place makes something, along the axis where it is most.
fn largest(own: &Matrix) -> f64 {
    let long = |axis: usize| own[4 * axis..][..3].iter().map(|own| own * own).sum::<f64>().sqrt();
    (0..3).map(long).fold(0.0, f64::max)
}

/// What else decides whether they are seen in a picture.
pub struct Around<'a> {
    pub now: f64,
    pub hour: &'a Hour,
    /// The way of the wind in the game, how strong it is and the strongest that counts.
    pub wind: Option<([f64; 2], f64, f64)>,
    /// What is cut off has no smoke.
    pub cut: Option<&'a Shape>,
    /// The second of a show that puts the building together, and that at which it is over.
    pub rises: Option<(f64, f64)>,
}

impl Smoke {
    /// None: it has none. What cannot be drawn is told.
    pub fn of(found: &Parts, game: &Game) -> Option<Self> {
        if found.effects.is_empty() {
            return None;
        }
        let side = if is_mirrored(game.which) { -1.0 } else { 1.0 };
        let turn = found.effects.iter().any(|own| !own.look.is_bound).then(|| Turn::read(game));
        let turn = turn.flatten();
        let sizes = EffectSize::read(game).inspect_err(|why| crate::journal::tells(why)).ok();
        let mut trails = Vec::new();
        let (mut kinds, mut all, mut lacks) = (Vec::new(), Vec::new(), HashMap::new());
        let mut known = HashMap::new();
        for (number, own) in found.effects.iter().enumerate() {
            let with = found.people.iter().find_map(|own| {
                let runs = own.effects.iter().find(|own| own.0 == number)?.1.clone();
                Some(Script { runs, ..own.script.clone() })
            });
            let key = (own.file.clone(), own.look.pictures, own.look.sheet.clone());
            let kind = *known.entry(key).or_insert_with(|| match Shipped::of(own.clone(), game) {
                Ok((shipped, _)) => {
                    kinds.push(shipped);
                    Some(kinds.len() - 1)
                }
                Err(why) => {
                    *lacks.entry(why).or_insert(0) += 1;
                    None
                }
            });
            let Some(kind) = kind else { continue };
            let left = match turn {
                _ if own.look.is_bound => None,
                None => {
                    *lacks.entry("NOT FOUND, how it turns".to_owned()).or_insert(0) += 1;
                    continue;
                }
                Some(turn) => {
                    let rdp = &kinds[kind].effect;
                    // What has no trail looks as if its owner had always stood there.
                    let always =
                        rdp.invincible || rdp.materials.iter().all(|own| own.line_type != TRAIL);
                    trails.push(Trail::new(turn, rdp.frame_count, always));
                    Some(trails.len() - 1)
                }
            };
            all.push(One {
                emitter: own.clone(),
                kind,
                gates: Vec::new(),
                matrix: mirrored(own.place.matrix(), side),
                number,
                hook: None,
                with,
                is_placed: false,
                left,
                size: sizes.map(|all| all.of(&kinds[kind].effect) * largest(&own.place.matrix())),
                near: 1.0,
            });
        }
        for (why, many) in lacks {
            crate::journal::tells(&format!("NOT DRAWN: {many} effects: {why}"));
        }
        crate::journal::tells(&format!(
            "{} of {} effects are there",
            all.len(),
            found.effects.len()
        ));
        let mut without = Vec::new();
        let rules = ParticleRules::read(game, &mut without);
        let mut materials = kinds.iter().flat_map(|own: &Shipped| &own.effect.materials);
        let needs = (
            materials.clone().any(|own| own.line_type != 0),
            materials.clone().any(|own| own.line_type == TRAIL),
            materials.any(|own| own.bends_scene()),
        );
        let streams = needs.0.then(|| StreamRules::read(game)).flatten();
        let bends = needs.2.then(|| BendRules::read(game)).flatten();
        let lines = needs.1.then(|| TrailRules::read(game)).flatten();
        if needs.1 && lines.is_none() {
            without.push("trails".to_owned());
        }
        if needs.0 && streams.is_none() {
            without.push("streams".to_owned());
        }
        if needs.2 && bends.is_none() {
            without.push("what bends the scene".to_owned());
        }
        without
            .iter()
            .for_each(|own| crate::journal::tells(&format!("NOT FOUND, left out: {own}")));
        let (stands, gone, numbers) = (None, Vec::new(), Vec::new());
        let afar = EffectAfar::read(game).and_then(|own| Ok((own, unit_scale::camera(game)?)));
        let afar = afar.inspect_err(|why| crate::journal::tells(why)).ok();
        (!all.is_empty()).then_some(Self {
            kinds,
            numbers,
            all,
            rules,
            side,
            streams,
            lines,
            trails,
            bends,
            stands,
            carriers: Vec::new(),
            gone,
            again: 0.0,
            waits: game.which == Which::Anno1800,
            afar,
            eye: None,
        })
    }

    /// Repeat what plays once, all in step: each starts again when the longest of them is over,
    /// and after *least* seconds at the earliest, in whole rounds of what starts others again and
    /// again. How long that is; 0: nothing plays once. A choice of the viewer: in the game the
    /// asset that has the effect decides when the next one comes (app/effect_only.py).
    pub fn repeats(&mut self, least: f64) -> f64 {
        let rounds = self.all.iter().filter_map(|own| match &own.emitter.run {
            Run::Windows { clock, .. } if clock.is_looped => Some(clock.length / clock.speed),
            _ => None,
        });
        let round = rounds.filter(|own| own.is_finite()).fold(0.0, f64::max);
        let least = if round > 0.0 { (least / round).ceil() * round } else { least };
        let once = self.all.iter().filter(|own| self.plays_once(own));
        self.again = once.map(|own| self.run_of(own)).fold(least, f64::max);
        self.again
    }

    /// The seconds that the longest of them takes, once.
    pub fn lasts(&self) -> f64 {
        self.all.iter().map(|own| self.run_of(own)).fold(0.0, f64::max)
    }

    fn plays_once(&self, own: &One) -> bool {
        let is_looped = matches!(&own.emitter.run, Run::Windows { clock, .. } if clock.is_looped);
        !is_looped && !self.kinds[own.kind].effect.looped
    }

    /// The seconds that one run takes.
    fn run_of(&self, own: &One) -> f64 {
        let effect = self.kinds[own.kind].effect.duration() * own.emitter.look.speed;
        match &own.emitter.run {
            Run::Own => effect,
            Run::Windows { clock, windows, .. } => windows
                .iter()
                .map(|one| {
                    let is_cut = self.kinds[own.kind].effect.looped && one.end < clock.length;
                    (if is_cut { one.end } else { one.start }) / clock.speed + effect
                })
                .fold(clock.length / clock.speed, f64::max),
        }
    }

    /// The seconds until it is to be seen: from then on it covers at least that *share* of what it
    /// covers at the most at the beginning. Whoever wants it to go off in one moment begins there.
    // CLOSE: each particle counts as a square; what plays pictures says nothing of theirs.
    pub fn begins(&self, share: f64) -> f64 {
        let covers = |at: f64| -> f64 {
            let one = |own: &One| {
                let effect = &self.kinds[own.kind].effect;
                let since = own.emitter.run.since(at)? / own.emitter.look.speed;
                let bends =
                    |at: usize| effect.materials.get(at).is_some_and(|own| own.bends_scene());
                let live = effect.live(since).into_iter().filter(|own| !bends(own.material));
                let covers = live.map(|own| half_of(0, &own.tick).powi(2) * own.tick.color[3]);
                Some(covers.sum::<f64>() * largest(&own.matrix).powi(2))
            };
            self.all.iter().filter_map(one).sum()
        };
        let all: Vec<f64> = (0..BEGINS).map(|step| covers(f64::from(step) / STEPS_EACH)).collect();
        let most = all.iter().copied().fold(0.0, f64::max);
        let first = all.iter().position(|own| most > 0.0 && *own >= share * most);
        first.map_or(0.0, |step| step as f64 / STEPS_EACH)
    }

    /// The box around all that shows by day during a run; None: nothing does.
    // CLOSE: each particle counts as a square of its longest side. A stream is counted along its whole way, where its
    // emitter stands: streams.vert.
    pub fn reach(&self) -> Option<[[f64; 3]; 2]> {
        // What only bends the picture behind it can be kilometres wide (kamikaze_projectile_a of
        // Anno 1800): it counts when there is nothing else.
        self.reach_of(false).or_else(|| self.reach_of(true))
    }

    fn reach_of(&self, bends: bool) -> Option<[[f64; 3]; 2]> {
        let least = self.rules.least_alpha.unwrap_or(0.0);
        let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for own in &self.all {
            let takes = self.run_of(own);
            let mut moments =
                (0..MOMENTS).map(|step| takes * (f64::from(step) + 0.5) / f64::from(MOMENTS));
            if !moments.any(|at| own.emitter.run.since(at).is_some()) {
                continue;
            }
            let effect = &self.kinds[own.kind].effect;
            let counts = |one: &&anno_files::rdp::Particle| {
                bends || !effect.materials.get(one.material).is_some_and(|own| own.bends_scene())
            };
            let states = effect.particles.iter().filter(counts).flat_map(|one| {
                let line = effect.materials.get(one.material).map_or(0, |own| own.line_type);
                let ticks = effect.ticks.iter().skip(one.first_tick).take(one.life);
                ticks.map(move |tick| (line, tick))
            });
            let is_seen = |own: &(i64, &Tick)| match own.0 {
                0 => own.1.color[3] >= least,
                _ => own.1.color[3] > 0.0,
            };
            let seen = states.filter(is_seen);
            let many = seen.clone().filter(|own| own.0 == 0).count();
            let step = many.div_ceil(MOST_STATES).max(1);
            let turned = &own.matrix;
            let size = length([turned[0], turned[1], turned[2]]);
            let mut number = 0;
            for (line, tick) in seen {
                if line == 0 {
                    number += 1;
                    if (number - 1) % step != 0 {
                        continue;
                    }
                }
                let half = size * half_of(line, tick);
                for axis in 0..3 {
                    let at = match line {
                        0 | MARCHING => {
                            (0..3).map(|own| turned[4 * own + axis] * tick.place[own]).sum()
                        }
                        // A trail does not turn with its owner, and is as long however large that is.
                        _ if axis == 0 => self.side * tick.place[0],
                        _ => tick.place[axis],
                    };
                    let at: f64 = at + turned[12 + axis];
                    (low[axis], high[axis]) = (low[axis].min(at - half), high[axis].max(at + half));
                }
            }
        }
        (low[0] <= high[0]).then_some([low, high])
    }

    /// The *hooks* of `Living::effects`; empty: nothing of it moves. What hangs on something that
    /// is not there is left out.
    pub fn hangs(&mut self, hooks: &[Option<Hook>]) {
        let before = self.all.len();
        self.all.retain_mut(|own| {
            own.hook = hooks.get(own.number).cloned().flatten();
            own.hook.is_some() || own.emitter.hung.is_empty()
        });
        let many = before - self.all.len();
        if many > 0 {
            crate::journal::tells(&format!("NOT DRAWN: {many} effects that hang on nothing"));
        }
    }

    /// The ways of those that leave their particles behind (`How::left`).
    pub fn trails(&self) -> &[Trail] {
        &self.trails
    }

    /// Ways of the same kind for another owner of the same effects, each with the seconds of a run:
    /// something that is there many times.
    pub fn new_trails(&self) -> Vec<(Trail, f64)> {
        let own = self.all.iter().filter_map(|own| Some((own.left?, own.kind)));
        own.map(|(at, kind)| (self.trails[at].clone(), self.kinds[kind].effect.duration()))
            .collect()
    }

    /// Whether some of them go with a bone or with somebody.
    pub fn moves(&self) -> bool {
        self.all.iter().any(|own| own.hook.is_some())
    }

    /// Nothing of them bends what is behind it any more; before `add`.
    pub fn bends_nothing(&mut self) {
        self.bends = None;
    }

    /// Bring them to the card.
    pub fn add(&mut self, gl: &Gl, to: &mut Particles) {
        to.follows(gl, &self.rules);
        if let Err(why) = to.learn(gl, (self.streams, self.lines), self.bends) {
            crate::journal::tells(&format!("no streams, and nothing bends the scene: {why}"));
        }
        let one = |own: &Shipped| {
            let tells =
                |why: &String| crate::journal::tells(&format!("NOT DRAWN: an effect: {why}"));
            own.add(gl, to).inspect_err(tells).ok()
        };
        self.numbers = self.kinds.iter().map(one).collect();
    }

    /// Its pictures by their names, for `Particles::ahead`.
    pub fn files(&self) -> impl Iterator<Item = (&String, &Vec<u8>)> {
        self.kinds.iter().flat_map(Shipped::files)
    }

    /// It is on the card and stays there: its pictures are not kept here too.
    pub fn is_on_card(&mut self) {
        self.kinds.iter_mut().for_each(Shipped::is_on_card);
    }

    /// How large a lamp is itself that lights them, of its reach (Anno 117).
    pub fn lamp_size(&self) -> Option<[f64; 2]> {
        self.rules.lamp_size
    }

    /// How soon they thin out before what is behind them.
    pub fn soft(&self) -> Option<[f64; 2]> {
        self.rules.soft
    }

    /// What `Living::carriers` found for them.
    pub fn carried_by(&mut self, carriers: Vec<Option<usize>>) {
        self.carriers = carriers;
        self.stands = None;
    }

    /// Those on something that moves stand where they are when it begins: from there on they go
    /// with their pieces. *place_of*: `Living::where_is`.
    pub fn settles(&mut self, place_of: impl Fn(&Hook) -> Option<Where>) {
        for own in &mut self.all {
            if let Some(Where { matrix, .. }) = own.hook.as_ref().and_then(&place_of) {
                (own.is_placed, own.matrix) = (true, mirrored(matrix, self.side));
            }
        }
    }

    /// The pieces of the *split* have *moved*.
    pub fn goes(&mut self, split: &Split, moved: &Moved) {
        let place = |own: &One| ([own.matrix[12], own.matrix[13], own.matrix[14]], true);
        let all = self.all.iter().map(place);
        let by = self.all.iter().map(|own| self.carriers.get(own.number).copied().flatten());
        let stands = self.stands.get_or_insert_with(|| Carried::new(split, all).held(split, by));
        self.gone.clear();
        self.gone.extend(stands.now(moved));
    }

    /// *seen*: how much is seen of something as large as that. What joints or people carry is not asked for its size,
    /// but it goes with the *whole* object (0x141d130fc of Anno 1800): no flame stays in the air alone.
    pub fn thins(&mut self, whole: f64, seen: impl Fn(f64) -> f64) {
        for own in &mut self.all {
            let is_free = own.hook.is_none() && own.with.is_none();
            own.near = own.size.filter(|_| is_free).map_or(whole, &seen);
        }
    }

    /// Whether they thin out from far away in a file with those `RenderPropertyFlags`.
    pub fn thins_with(&self, flags: u32) -> bool {
        self.afar.is_none_or(|(own, _)| own.holds(flags))
    }

    /// The camera stands at that *place* of the view, with that angle from top to bottom. *all*: they are wanted whole.
    /// That is so in both games while a show plays: ours, so that a shot from far away loses no smoke. The rules of the
    /// games know nothing of shows. The smoke that a show brings along is never asked.
    pub fn sees(&mut self, place: [f64; 3], angle: f64, all: bool) {
        let wide = self.afar.filter(|_| !all).map(|own| unit_scale::scale(own.1, angle));
        self.eye = wide.map(|own| (place, own));
    }

    /// All pieces are at their places.
    pub fn home(&mut self) {
        self.gone.clear();
    }

    /// Those that are seen now. *place_of*: `Living::where_is`.
    pub fn now(
        &mut self,
        around: &Around,
        place_of: impl Fn(&Hook) -> Option<Where>,
    ) -> Vec<Stands> {
        let mut found = Vec::new();
        for (number, own) in self.all.iter_mut().enumerate() {
            let Some(&Some(effect)) = self.numbers.get(own.kind) else { continue };
            let (look, rdp) = (&own.emitter.look, &self.kinds[own.kind].effect);
            let is_looped =
                matches!(&own.emitter.run, Run::Windows { clock, .. } if clock.is_looped);
            let begins_again = self.again > 0.0 && !is_looped && !rdp.looped;
            let is_there = |slice: i64| around.hour.shows(slice);
            let (stands, mut now, seen, there) = match &own.hook {
                // Whoever has it is not seen now.
                Some(hook) => match place_of(hook) {
                    Some(own) => (mirrored(own.matrix, self.side), own.now, own.share, own.there),
                    None => continue,
                },
                None if begins_again => {
                    let now = around.now.rem_euclid(self.again);
                    (own.matrix, now, 1.0, now)
                }
                None => (own.matrix, around.now, 1.0, around.now),
            };
            if !own.is_placed {
                (own.is_placed, own.matrix) = (true, stands);
            }
            // One that no part of a sequence starts runs on through all of the script.
            let own_run = matches!(own.emitter.run, Run::Own)
                .then(|| runs_for(self.waits && !rdp.looped, now, there));
            // What somebody has with them begins with each part of their script.
            if let Some(script) = &own.with {
                match script.at(now) {
                    Some((_, since)) => now = since,
                    None => continue,
                }
            }
            let shown = gate::through(&own.emitter.gates, &mut own.gates, now, now, is_there);
            let habits = Habits {
                period: rdp.duration() * look.speed,
                frames: rdp.frame_count,
                is_looped: rdp.looped,
                is_invincible: rdp.invincible,
                is_bound: look.is_bound,
            };
            let Some(run) = own.emitter.run.at(own_run.unwrap_or(now), &habits) else { continue };
            let mut seconds = run.since / look.speed;
            // The game takes a part of the address of the effect; here its number stands in for it.
            if let Some([steps, share]) = self.rules.out_of_step.filter(|_| rdp.looped) {
                let entry = own.emitter.entry as f64;
                seconds += entry.rem_euclid(steps) * share * rdp.duration();
            }
            let mut tint: [f64; 4] = std::array::from_fn(|at| look.tint[at] * shown.color[at]);
            tint[3] *= seen * own.near * run.share;
            if let Some(((afar, _), (eye, wide))) = self.afar.as_ref().zip(self.eye) {
                let away = std::array::from_fn(|axis| eye[axis] - stands[12 + axis]);
                let size = (effect_afar::Size::of(rdp), largest(&stands) * shown.scale);
                tint[3] *= afar.share(away, wide, size, look.thins);
            }
            let rest = [own.matrix[12], own.matrix[13], own.matrix[14]];
            let mut matrix = stands;
            (0..12).for_each(|at| matrix[at] *= shown.scale);
            if let Some(gone) = self.gone.get(number) {
                tint[3] *= gone.share;
                // The viewer's own: what is many times brighter than white would still be bright,
                // and of a loud colour, when little of it is left.
                let boosts = rdp.materials.iter().map(|own| own.boost());
                let bright = boosts.fold(1.0, f64::max) * tint[0].max(tint[1]).max(tint[2]);
                let dimmed = bright.max(1.0).powf(gone.share - 1.0);
                tint[..3].iter_mut().for_each(|own| *own *= dimmed);
                for column in [0, 4, 8] {
                    let own = [matrix[column], matrix[column + 1], matrix[column + 2]];
                    matrix[column..column + 3].copy_from_slice(&turned(own, gone.turn));
                }
                let away = std::array::from_fn(|axis| stands[12 + axis] - rest[axis]);
                let away = turned(away, gone.turn);
                (0..3).for_each(|axis| matrix[12 + axis] = gone.place[axis] + away[axis]);
            }
            if let Some(trail) = own.left.and_then(|at| self.trails.get_mut(at)) {
                let shift = std::array::from_fn(|axis| matrix[12 + axis] - stands[12 + axis]);
                trail.follow(seconds / rdp.duration(), &matrix, shift);
            }
            if let Some((second, calm)) = around.rises {
                // Whatever gives light or smoke begins when the building stands.
                tint[3] *= Lamps::Flames.goes_on(second, calm, number as u32);
            }
            if tint[3] <= 0.0
                || around
                    .cut
                    .is_some_and(|own| own.left([stands[12], stands[13], stands[14]]) < 0.0)
            {
                continue;
            }
            let strong =
                look.has_strong_depth_bias.unwrap_or(false).then_some(self.rules.strong_pull);
            let pull = strong.flatten().or(self.rules.pull).filter(|_| look.has_depth_bias);
            let covers = rdp.materials.iter().any(|own| own.opaque);
            let share = rdp.frame_time * look.speed * look.wind * self.rules.wind.unwrap_or(0.0);
            let blown = |([x, z], strong, most): ([f64; 2], f64, f64)| {
                [self.side * x, z].map(|own| own * share * strong.min(most))
            };
            let how = How {
                speed: look.speed,
                is_blown: true,
                takes_shadow: look.takes_shadows,
                left: own.left,
                wind: around.wind.map_or([0.0; 2], blown),
                pull: pull.unwrap_or(0.0),
                glow: look.glow,
                ignores_exposure: look.ignores_exposure && !rdp.lighting,
                darkens: look.darkens_at_night.unwrap_or(false),
                fade: self.rules.fade,
                marks: run.marks(seconds * look.speed, &habits),
            };
            let soft = look.is_soft && !look.is_early && !covers;
            found.push(Stands { effect, matrix, tint, seconds, soft, afar: look.afar, how });
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::shelf::Shelf;

    /// Somebody comes into sight after 4 s: their smoke that plays once begins with them. Of one who is there from the
    /// beginning, of what is looped, and in Anno 117 nothing is another than before.
    #[test]
    fn what_plays_once_begins_with_whoever_has_it() {
        assert_eq!(runs_for(true, 5.0, 1.0), 1.0);
        assert_eq!(runs_for(true, 5.0, 5.0), 5.0);
        assert_eq!(runs_for(false, 5.0, 1.0), 5.0);
    }

    /// Reads the installed games: an effect whose sequence nothing starts opens with it, and what
    /// bends the picture does not send the camera away.
    #[test]
    #[ignore]
    fn an_explosion_alone_opens_with_its_particles() {
        let steam = Path::new("C:/Program Files (x86)/Steam/steamapps/common");
        let water = "data/dlc01/graphics/library/effects/water/impact_water_big_radial_01.cfg";
        let hits = "data/graphics/effects/military/";
        let of_1800 = [
            ("explosions/impact_brick.cfg", Some(1090), 2),
            ("projectiles/kamikaze_projectile_a.cfg", None, 3),
        ]
        .map(|own| (format!("{hits}{}", own.0), own.1, own.2));
        for (folder, all) in [
            ("Anno 1800", of_1800.to_vec()),
            ("Anno 117 - Pax Romana", vec![(water.to_owned(), Some(0x600_6a01), 5)]),
        ] {
            let shelf = Shelf::read(&steam.join(folder)).unwrap();
            for (file, sequence, many) in all {
                let model = shelf.model(&file, Default::default()).unwrap();
                assert_eq!(model.plays.picks.sequence, sequence, "{file}");
                let smoke = model.smoke.unwrap();
                assert_eq!(smoke.all.len(), many, "{file}");
                let [low, high] = smoke.reach().unwrap();
                assert!(
                    (0..3).all(|axis| high[axis] - low[axis] < 200.0),
                    "{file}: {low:?} {high:?}"
                );
            }
        }
    }

    /// Reads the installed game: effects that hang on joints, without a model.
    #[test]
    #[ignore]
    fn a_target_on_the_ground_can_be_clicked() {
        let steam = Path::new("C:/Program Files (x86)/Steam/steamapps/common");
        let shelf = Shelf::read(&steam.join("Anno 1800")).unwrap();
        let named = |own: &&str| own.contains("_target_decal_01.cfg");
        let files: Vec<_> = shelf.game.names().filter(named).map(str::to_owned).collect();
        assert!(files.len() >= 2);
        for file in files {
            let model = shelf.model(&file, Default::default()).unwrap();
            crate::choice::Choice::new(&model);
            assert_eq!(model.numbers.len() / model.each, model.rest.len() / 3, "{file}");
        }
    }

    /// Prints of the effects in ANNO_PLAYED, in each of their sequences: which entries show, how
    /// long, when most of it is seen, how large it is, and its sounds. A line of it: the folder
    /// of the game, a tab, the .cfg.
    #[test]
    #[ignore]
    fn how_effects_play() {
        use std::collections::BTreeSet;
        use std::sync::Arc;

        use anno_sound::library::Library;

        let list = std::fs::read_to_string(std::env::var("ANNO_PLAYED").unwrap()).unwrap();
        let mut last: Option<(String, Shelf, Arc<Library>)> = None;
        for (folder, file) in list.lines().filter_map(|own| own.split_once('\t')) {
            if last.as_ref().is_none_or(|own| own.0 != folder) {
                let shelf = Shelf::read(Path::new(folder)).unwrap();
                let library = Arc::new(Library::open(Path::new(folder)).unwrap());
                last = Some((folder.into(), shelf, library));
            }
            let Some((_, shelf, library)) = &last else { continue };
            let fires = anno_files::emitter::fires(file, None, &shelf.game);
            println!("FILE\t{file}\t{}", fires.len());
            for own in &fires {
                if let Err(why) = Shipped::of(own.emitter.clone(), &shelf.game) {
                    println!("BROKEN\t{} {why}", own.emitter.file);
                }
            }
            let first = match shelf.model(file, Default::default()) {
                Ok(own) => own,
                Err(why) => {
                    println!("NOTHING\t{why}");
                    continue;
                }
            };
            let mut picks: Vec<_> = first.plays.sequences.iter().map(|own| Some(own.id)).collect();
            if picks.is_empty() {
                picks.push(None);
            }
            let mut shown = BTreeSet::new();
            for sequence in picks {
                let picked = crate::plays::Picks { sequence, ..first.plays.picks };
                let mut model = match shelf.model(file, picked) {
                    Ok(own) => own,
                    Err(why) => {
                        println!("PLAY\t{sequence:?}\tnothing: {why}");
                        continue;
                    }
                };
                let mut sounds = Vec::new();
                for asked in model.plays.sounds.iter() {
                    let set = library.set(asked, &Default::default());
                    sounds.extend(set.names.iter().map(|own| format!("{} ({})", own.0, own.1)));
                    sounds.extend(set.extras.iter().map(|own| format!("waits: {own}")));
                }
                sounds.sort();
                sounds.dedup();
                let of_model = model.plays.summary.clone();
                let Some(smoke) = &mut model.smoke else {
                    println!("PLAY\t{sequence:?}\tno effect: {of_model}\t{}", sounds.join("; "));
                    continue;
                };
                smoke.repeats(0.0);
                let takes = smoke.all.iter().map(|own| smoke.run_of(own)).fold(0.0, f64::max);
                let loops = smoke.all.iter().filter(|own| !smoke.plays_once(own)).count();
                let (mut best, mut names) = ((0.0, 0.0, 0), BTreeSet::new());
                for step in 0..120 {
                    let at = takes * (f64::from(step) + 0.5) / 120.0;
                    let (mut seen, mut many) = (0.0, 0);
                    for own in &smoke.all {
                        let Some(since) = own.emitter.run.since(at) else { continue };
                        let effect = &smoke.kinds[own.kind].effect;
                        let live = effect.live(since / own.emitter.look.speed);
                        let here: f64 = live
                            .iter()
                            .map(|own| {
                                own.tick.color[3] * (own.tick.scale[0] * own.tick.scale[1]).abs()
                            })
                            .sum();
                        if here > 0.0 {
                            names.insert(own.emitter.file.rsplit('/').next().unwrap().to_owned());
                            shown.insert((own.emitter.cfg.clone(), own.emitter.entry));
                        }
                        seen += here * largest(&own.matrix).powi(2);
                        many += live.len();
                    }
                    if seen > best.0 {
                        best = (seen, at, many);
                    }
                }
                let size = smoke.reach().map(|own| {
                    let sides: [f64; 3] = std::array::from_fn(|axis| own[1][axis] - own[0][axis]);
                    format!("{:.1} x {:.1} x {:.1}", sides[0], sides[1], sides[2])
                });
                println!(
                    "PLAY\t{sequence:?}\t{takes:.2} s, {loops} of {} loop, most at {:.2} s ({}), size {}\t{}\t{}",
                    smoke.all.len(),
                    best.1,
                    best.2,
                    size.unwrap_or("none".into()),
                    names.into_iter().collect::<Vec<_>>().join(" "),
                    sounds.join("; "),
                );
            }
            let own = |at: usize| {
                shown
                    .iter()
                    .any(|one| one.0 == fires[at].emitter.cfg && one.1 == fires[at].emitter.entry)
            };
            for at in (0..fires.len()).filter(|&at| !own(at)) {
                println!("NEVER\t{} {}", fires[at].emitter.entry, fires[at].emitter.file);
            }
        }
    }

    /// Prints of the objects in ANNO_HUNG how many effects joints and people carry, how many of
    /// them are seen in the first minute and how many move then. A line of it: the folder of the
    /// game, a tab, the .cfg.
    #[test]
    #[ignore]
    fn what_joints_and_people_carry() {
        let list = std::fs::read_to_string(std::env::var("ANNO_HUNG").unwrap()).unwrap();
        let mut last: Option<(String, Shelf)> = None;
        for (folder, file) in list.lines().filter_map(|own| own.split_once('\t')) {
            if last.as_ref().is_none_or(|own| own.0 != folder) {
                last = Some((folder.into(), Shelf::read(Path::new(folder)).unwrap()));
            }
            let Some((_, shelf)) = &last else { continue };
            println!("{file}");
            let model = match shelf.model(file, Default::default()) {
                Ok(own) => own,
                Err(why) => {
                    println!("  no model: {why}");
                    continue;
                }
            };
            let Some(smoke) = &model.smoke else { continue };
            let living = model.living.as_ref();
            let moments: Vec<_> = (0..60).map(f64::from).collect();
            let bones: Vec<_> = moments
                .iter()
                .map(|at| living.map(|own| own.bones(*at)).unwrap_or_default())
                .collect();
            for (kind, is_hers) in [("person", true), ("joint", false)] {
                let own = smoke.all.iter().filter(|own| {
                    own.with.is_some() == is_hers && (is_hers || !own.emitter.hung.is_empty())
                });
                let (mut all, mut seen, mut moves, mut names) = (0, 0, 0, Vec::new());
                for one in own {
                    let places = moments.iter().zip(&bones).filter_map(|(at, bones)| {
                        let Where { matrix: own, now, .. } =
                            living?.where_is(one.hook.as_ref()?, *at, bones)?;
                        let now = match &one.with {
                            Some(script) => script.at(now)?.1,
                            None => now,
                        };
                        one.emitter.run.since(now)?;
                        Some([own[12], own[13], own[14]])
                    });
                    let places: Vec<[f64; 3]> = places.collect();
                    all += 1;
                    seen += usize::from(!places.is_empty());
                    let far =
                        |own: &[f64; 3]| (0..3).any(|at| (own[at] - places[0][at]).abs() > 1e-3);
                    moves += usize::from(places.iter().any(far));
                    names.push(one.emitter.file.rsplit('/').next().unwrap_or("").to_owned());
                }
                if all > 0 {
                    names.sort_unstable();
                    names.dedup();
                    names.truncate(6);
                    println!(
                        "  {kind}: {all} there, {seen} seen, {moves} moving: {}",
                        names.join(" ")
                    );
                }
            }
        }
    }
}
