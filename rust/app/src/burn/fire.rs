//! The fire on the edge of the burning hole: the fire incident of the open game, with the effect
//! files that its incident lists, and grown and shrunk by the damage that goes from 0 to 255 and
//! back. Where it burns, how much of it there is, how small it is drawn and how fast it comes and
//! goes are the viewer's: the games burn no holes. The twin of app/burn_fire.py.
use std::f64::consts::TAU;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use anno_effects::shape::Way;
use anno_files::emitter::{Growth, fires};
use anno_files::game::{Game, Which};
use anno_files::hurt::Hurt;
use anno_files::incident_fire::IncidentFire;
use anno_files::out_of_step::OutOfStep;
use anno_files::rdp::Rdp;
use anno_render::gl::Gl;
use anno_render::matrix::times;
use anno_render::particles::{Particles, Stands};

use super::bits::{Bit, broken, landed};
use super::edge;
use super::hole::{Hole, distance};
use super::loose::{self, Loose, gone_at, left_hanging};
use super::points::{Kind, Solid, Spread, Triangle, places};
use crate::shipped::{Shipped, placed};

/// A cfg, and the only effect of it that is wanted.
type Source = (String, Option<&'static str>);

/// The sparks and the hot air of the hole, which no fire incident has. That we show them, and which, is the
/// viewer's: the sparks of the burning ship of 1800 and of the small fire of 117, the air over a steelworks of 1800
/// and over the fires of 117.
const MORE_1800: [(&str, &str); 2] = [
    ("data/graphics/campaign/vehicle/pyro_ship_02/pyro_ship_02.cfg", "ship_smoke_sparks_01"),
    ("data/graphics/buildings/production/heavy_04/heavy_04.cfg", "heat_fire_large_01_loop"),
];
const MORE_117: [(&str, &str); 2] = [
    ("data/base/graphics/library/effects/fire/fire_small_01.cfg", "sparks_small_01"),
    (
        "data/base/graphics/library/effects/fire/heat_distortion_mid_01.cfg",
        "heat_distortion_mid_01",
    ),
];

/// The files of each kind, in the order of `Of`.
fn sources(game: &Game) -> Result<[Vec<Source>; 5], String> {
    let own = IncidentFire::read(game)?;
    let more = match game.which {
        Which::Anno1800 => MORE_1800,
        Which::Anno117 => MORE_117,
    };
    let [sparks, haze] = more.map(|(cfg, only)| vec![(cfg.to_owned(), Some(only))]);
    // One that only calls other files, like the fourth smoke of 117, has nothing of its own to burn.
    let whole = |files: Vec<String>| {
        let burns = files.into_iter().filter(|own| !fires(own, None, game).is_empty());
        burns.map(|own| (own, None)).collect()
    };
    Ok([whole(own.wall), whole(own.roof), whole(own.smoke), sparks, haze])
}

/// What burns, in the order of `sources`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Of {
    Wall,
    Roof,
    Smoke,
    Sparks,
    Haze,
}

/// How the flames of a game stand on the edge. Of the hole's radius:
struct Look {
    /// At most, fully grown; never larger than in the game.
    tall: f64,
    /// From each other.
    apart: f64,
    most: usize,
    /// Of the largest flame; most are small, a few are large.
    smallest: f64,
    /// How far up, of its height, and how large: the same fire one above the other. An 1800 flame
    /// is a round cloud: beside a small edge it would be a ball in the air. Empty: as its file
    /// has it.
    tongue: &'static [(f64, f64)],
    /// A wall's fire is turned so that its x looks out of the house, as its fire spots are.
    faces_out: bool,
}

fn look(which: Which) -> Look {
    match which {
        Which::Anno1800 => Look {
            tall: 0.42,
            apart: 0.09,
            most: 110,
            smallest: 0.5,
            tongue: &[(0.0, 0.8), (0.5, 0.6), (0.9, 0.38)],
            faces_out: false,
        },
        Which::Anno117 => {
            Look { tall: 0.60, apart: 0.12, most: 80, smallest: 0.3, tongue: &[], faces_out: true }
        }
    }
}

const SMOKE_TALL: f64 = 2.6;
const SPARKS_TALL: f64 = 0.75;
const HAZE_TALL: f64 = 1.6;
const APART_INSIDE: f64 = 0.15;
const MOST_INSIDE: usize = 160;
const SPARKS_EVERY: usize = 12; // a flame with sparks
const HAZE_EVERY: usize = 7; // a flame with hot air above it
/// The games move the picture behind hot air by a share of the screen, however small it is drawn.
/// For a hole that is far too much: of its strength
const HAZE_BENDS: f64 = 0.25;
const SMOKE_EVERY: usize = 8; // a flame on the upper edge with smoke
const LATER: f64 = 0.6; // of a lick more for what burns away last, till the edge burns
pub const LICK: f64 = 1.3; // seconds a flame lasts where the edge only passes
const GROWING: f64 = 0.5; // until a flame has its size
const FULL: f64 = 0.4; // after the hole is open, until the flames begin to die down
pub const DYING: f64 = 1.1; // until the last one is out
const MOMENTS: u32 = 8; // at which an effect is measured
const LOUD: f64 = 1.5; // the share of all flames that burns, so many times, is how loud it is

/// An effect of a file.
struct Part {
    shipped: Shipped,
    growth: Option<Growth>,
    /// Where its file has it.
    matrix: [f64; 16],
    /// For `particles::Stands`.
    number: usize,
}

/// What one file burns, and by what it is made smaller for a hole of radius 1.
struct Blaze {
    parts: Vec<Part>,
    fit: f64,
}

struct Flame {
    place: Way,
    of: Of,
    /// Which of its kind's.
    number: usize,
    /// Of its kind's.
    size: f64,
    turn: f64,
    /// Seconds after the hole was lit, and when it is out.
    lit: f64,
    ends: f64,
}

/// A little chance: the same in every run.
pub struct Chance(u64);

impl Chance {
    pub fn new() -> Self {
        Self(0x9E37_79B9_7F4A_7C15)
    }

    /// 0 to 1.
    pub fn random(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1_u64 << 53) as f64
    }

    pub fn within(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.random()
    }
}

/// How tall what *effect* shows is.
fn height(effect: &Rdp) -> f64 {
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    for moment in 0..MOMENTS {
        let seconds = effect.duration() * f64::from(moment) / f64::from(MOMENTS);
        for own in effect.live(seconds).iter().filter(|own| own.tick.color[3] > 0.1) {
            let half = 0.5 * own.tick.scale[1];
            low = low.min(own.tick.place[1] - half);
            high = high.max(own.tick.place[1] + half);
        }
    }
    (high - low).max(0.0)
}

fn blaze((cfg, only): &Source, tall: f64, game: &Game) -> Result<Blaze, String> {
    let mut parts = Vec::new();
    for own in fires(cfg, *only, game) {
        let (growth, matrix) = (own.growth, own.emitter.place.matrix());
        let (shipped, _) = Shipped::of(own.emitter, game)?;
        parts.push(Part { shipped, growth, matrix, number: 0 });
    }
    // Its first effect counts, the flames, not the smoke that goes with them.
    let first = parts.first().ok_or_else(|| format!("NOT FOUND: the effects of {cfg}"))?;
    let most = first.growth.map_or(1.0, |own| own.scales[0].max(own.scales[1]));
    let high = height(&first.shipped.effect) * first.shipped.scale * most;
    if high <= 0.0 {
        return Err(format!("{cfg}: nothing of it can be seen"));
    }
    Ok(Blaze { fit: tall / high, parts })
}

/// What the fire of a game is made of.
pub struct Fuel {
    which: Which,
    hurt: Hurt,
    steps: OutOfStep,
    of: [Vec<Blaze>; 5],
}

impl Fuel {
    /// What is missing is told and does not burn.
    fn read(folder: &std::path::Path) -> Result<Self, String> {
        let game = Game::shared(folder)?;
        let own = look(game.which);
        let sources = sources(&game)?;
        let tall = [own.tall, own.tall, SMOKE_TALL, SPARKS_TALL, HAZE_TALL];
        let read = |at: usize| {
            let one = |own: &Source| {
                blaze(own, tall[at], &game)
                    .map_err(|why| crate::journal::tells(&format!("the burning hole: {why}")))
                    .ok()
            };
            sources[at].iter().filter_map(one).collect()
        };
        let (hurt, steps) = (Hurt::read(&game)?, OutOfStep::read(&game)?);
        Ok(Self { which: game.which, hurt, steps, of: std::array::from_fn(read) })
    }

    fn add(&mut self, gl: &Gl, to: &mut Particles) -> Result<(), String> {
        for own in self.of.iter_mut().flatten().flat_map(|own| &mut own.parts) {
            own.number = own.shipped.add(gl, to)?;
        }
        Ok(())
    }
}

/// 0 to 1: how much of *flame* burns *seconds* after the hole was lit.
fn strength(flame: &Flame, seconds: f64) -> f64 {
    if seconds < flame.lit || seconds >= flame.ends {
        return 0.0;
    }
    let lasts = flame.ends - flame.lit;
    let grows = (seconds - flame.lit) / GROWING.min(lasts * 0.4);
    grows.min((flame.ends - seconds) / DYING.min(lasts * 0.6)).min(1.0)
}

/// What is found on a model, one after the other.
enum Found {
    /// The flames, and what falls.
    Edge(Vec<Flame>, Vec<Bit>),
    /// What is left in the air.
    Loose(Vec<Loose>),
}

/// Lays the flames out on the triangles that are *near*. *files*: how many each kind has.
fn laid_out(
    near: &[Triangle],
    hole: &Hole,
    which: Which,
    files: [usize; 5],
) -> (Vec<Flame>, Vec<Bit>) {
    let (own, radius, mut chance) = (look(which), hole.radius, Chance::new());
    let mut edge = Spread::new(own.apart * radius, own.most);
    let mut inside = Spread::new(APART_INSIDE * radius, MOST_INSIDE);
    let (mut found, mut bits, mut above) = (Vec::new(), Vec::new(), 0);
    places(near, hole, |kind, place, looks, triangle| {
        let spread = if kind == Kind::Edge { &mut edge } else { &mut inside };
        let wants_more = kind == Kind::Edge || !spread.is_full();
        if !spread.offer(place) {
            return wants_more;
        }
        let number = spread.many;
        let (lit, ends) = if kind == Kind::Edge {
            let lit = edge::reaches(chance.within(0.66, 0.92));
            (lit, edge::SECONDS + FULL + DYING * chance.within(0.5, 1.0))
        } else {
            // It stands where the edge is: there half its time before and after.
            let wave = edge::ragged(place, hole.burn.cell);
            let size = edge::radius_at(distance(place, hole.centre), wave, &hole.burn);
            let lasts = LICK * chance.within(0.7, 1.3);
            let share = (size / radius).min(1.0);
            let lit = edge::reaches(share) - 0.5 * lasts;
            let starts = lit + 0.5 * lasts;
            bits.extend(broken(place, looks, triangle, radius, starts, &mut chance));
            (lit, lit + lasts * (1.0 + LATER * share.powi(3)))
        };
        let mut lights = |of: Of| {
            let many = files[of as usize];
            if many == 0 {
                return;
            }
            let turn = if of == Of::Wall && own.faces_out {
                (-looks[2]).atan2(looks[0])
            } else {
                chance.within(0.0, TAU)
            };
            let number = ((chance.random() * many as f64) as usize).min(many - 1);
            let size = own.smallest + (1.0 - own.smallest) * chance.random().powi(2);
            found.push(Flame { place, of, number, size, turn, lit, ends });
        };
        // Of a roof or a floor rather than of a wall.
        let is_flat = looks[1].abs() > looks[0].hypot(looks[2]);
        lights(if is_flat { Of::Roof } else { Of::Wall });
        if number % SPARKS_EVERY == 1 {
            lights(Of::Sparks);
        }
        if number % HAZE_EVERY == 3 {
            lights(Of::Haze);
        }
        if kind == Kind::Edge && place[1] > hole.centre[1] {
            // The smoke leaves at the top.
            if above % SMOKE_EVERY == 0 {
                lights(Of::Smoke);
            }
            above += 1;
        }
        true
    });
    (found, bits)
}

/// The fire of the burning hole of one model.
#[derive(Default)]
pub struct Fire {
    coming: Option<Receiver<Result<Fuel, String>>>,
    fuel: Option<Fuel>,
    was_read: bool,
    /// The hole for which the flames are laid out, or are being so, and how far the model was
    /// taken apart then.
    of: Option<(Hole, f64)>,
    /// How far it was in the last picture.
    open: f64,
    laying: Option<Receiver<Found>>,
    flames: Vec<Flame>,
    /// What falls off, and whether it is new.
    pub bits: Vec<Bit>,
    pub has_new_bits: bool,
    /// What else burns away.
    pub loose: Vec<Loose>,
}

impl Fire {
    /// Go on to *seconds* after it was lit. *hole*: as it is once it is open; None: nothing
    /// burns. *solid*: the model now; *ground*: the height on which it stands; *open*: how far it
    /// is taken apart.
    pub fn step(
        &mut self,
        (hole, seconds, ground, open): (Option<Hole>, f64, f64, f64),
        folder: Option<&PathBuf>,
        (gl, to): (&Gl, Option<&mut Particles>),
        solid: impl FnOnce() -> Solid,
    ) {
        let Some(hole) = hole else {
            (self.of, self.laying) = (None, None);
            self.forget();
            return;
        };
        let (Some(folder), Some(to)) = (folder, to) else { return };
        if !std::mem::replace(&mut self.was_read, true) {
            let (tell, told) = mpsc::channel();
            let folder = folder.clone();
            // When nobody waits for it any more it is not needed.
            thread::spawn(move || tell.send(Fuel::read(&folder)).ok());
            self.coming = Some(told);
        }
        if let Some(came) = self.coming.as_ref().and_then(|own| own.try_recv().ok()) {
            self.coming = None;
            let ready = came.and_then(|mut own| own.add(gl, to).map(|()| own));
            let tells = |why| crate::journal::tells(&format!("no fire at the hole: {why}"));
            self.fuel = ready.map_err(tells).ok();
        }
        let Some(fuel) = &self.fuel else { return };
        let which = fuel.which;
        let files = std::array::from_fn(|at| fuel.of[at].len());
        // While its pieces are on their way the flames wait where they are.
        let is_on_its_way = std::mem::replace(&mut self.open, open) != open;
        let is_same = self.of.is_some_and(|own| own.0 == hole && (is_on_its_way || own.1 == open));
        if !is_same {
            self.of = Some((hole, open));
            self.forget();
            let (tell, told) = mpsc::channel();
            let solid = solid();
            thread::spawn(move || {
                // Wide enough for the flames, for where the bits land and for what hangs.
                let side = loose::REACH * hole.radius;
                let down = side.max(2.0 * (hole.centre[1] - ground) + side);
                let near = solid.near(hole.centre, [side, down, side]);
                let (flames, bits) = laid_out(&near, &hole, which, files);
                let bits = landed(bits, &near, &hole, ground);
                let is_told = tell.send(Found::Edge(flames, bits)).is_ok();
                // Taken apart, everything hangs in the air.
                let is_whole = solid.ways.is_none();
                let found = is_told && is_whole;
                let found = if found { left_hanging(&near, &hole, ground) } else { Vec::new() };
                let _ = tell.send(Found::Loose(found)); // the hole may be gone by now
            });
            self.laying = Some(told);
        }
        if let Some(came) = self.laying.as_ref().and_then(|own| own.try_recv().ok()) {
            match came {
                Found::Edge(flames, bits) => {
                    // What has already burned away by now would appear in the air.
                    let is_later = |own: &Bit| own.starts > seconds;
                    (self.flames, self.has_new_bits) = (flames, true);
                    self.bits = bits.into_iter().filter(is_later).collect();
                }
                Found::Loose(found) => {
                    self.laying = None;
                    self.hangs(found, seconds);
                }
            }
        }
    }

    fn forget(&mut self) {
        self.flames.clear();
        self.bits.clear();
        self.loose.clear();
    }

    /// Light what the hole leaves in the air.
    fn hangs(&mut self, mut found: Vec<Loose>, seconds: f64) {
        // One that is found late burns from now on: it must not vanish at once.
        found.iter_mut().for_each(|own| own.starts = own.starts.max(seconds));
        for flame in &mut self.flames {
            flame.ends = flame.ends.min(gone_at(&found, flame.place) + 0.3 * LICK);
        }
        let Some(fuel) = &self.fuel else { return };
        let (own, mut chance) = (look(fuel.which), Chance::new());
        let many = fuel.of[Of::Roof as usize].len();
        for piece in found.iter().filter(|_| many > 0) {
            for share in [0.2, 0.5, 0.8] {
                let gone = piece.starts + share * loose::LASTS;
                self.flames.push(Flame {
                    place: piece.at(share),
                    of: Of::Roof,
                    number: ((chance.random() * many as f64) as usize).min(many - 1),
                    size: own.smallest + (1.0 - own.smallest) * chance.random().powi(2),
                    turn: chance.within(0.0, TAU),
                    lit: gone - 0.7 * LICK,
                    ends: gone + 0.3 * LICK,
                });
            }
        }
        self.loose = found;
    }

    /// Seconds after the hole was lit until nothing burns any more; endless while it is not
    /// known yet what else will.
    pub fn lasts(&self) -> f64 {
        if self.laying.is_some() {
            return f64::INFINITY;
        }
        let ends = self.loose.iter().map(|own| own.starts + loose::LASTS + LICK);
        ends.fold(0.0, f64::max)
    }

    /// Where it burns *seconds* after it was lit, and how loud that is, 0 to 1. None: it does not.
    pub fn heard(&self, seconds: f64) -> Option<(Way, f64)> {
        let hole = self.of?.0;
        let burns = self.flames.iter().filter(|own| matches!(own.of, Of::Wall | Of::Roof));
        let (sum, all) =
            burns.fold((0.0, 0), |(sum, all), own| (sum + strength(own, seconds), all + 1));
        let loud = (LOUD * sum / f64::from(all.max(1))).min(1.0);
        (loud > 0.0).then_some((hole.centre, loud))
    }

    /// Of the open hole.
    pub fn radius(&self) -> Option<f64> {
        self.of.map(|own| own.0.radius)
    }

    /// Whether something is still being read or laid out.
    pub fn waits(&self) -> bool {
        self.coming.is_some() || self.laying.is_some()
    }

    /// What burns *seconds* after the hole was lit; *clock*: how long the flames have played.
    pub fn stands(&self, seconds: f64, clock: f64) -> Vec<Stands> {
        let (Some(fuel), Some((hole, _))) = (&self.fuel, self.of) else { return Vec::new() };
        let own = look(fuel.which);
        let mut found = Vec::new();
        for (number, flame) in self.flames.iter().enumerate() {
            let share = strength(flame, seconds);
            if share <= 0.0 {
                continue;
            }
            let blaze = &fuel.of[flame.of as usize][flame.number];
            let size = (blaze.fit * hole.radius).min(1.0) * flame.size;
            let has_tongue = matches!(flame.of, Of::Wall | Of::Roof) && !own.tongue.is_empty();
            let bends = if flame.of == Of::Haze { HAZE_BENDS } else { 1.0 };
            let mut burns = |part: &Part, place: Way, size: f64, matrix: &[f64; 16], at: usize| {
                let damage = f64::from(fuel.hurt.byte(share));
                let grown = part.growth.map_or(1.0, |own| own.at(damage));
                if grown <= 0.0 {
                    return;
                }
                let mut matrix = times(&placed(place, size, flame.turn, 1.0), matrix);
                matrix[..12].iter_mut().for_each(|own| *own *= grown);
                let look = &part.shipped.look;
                let [red, green, blue, much] = look.tint;
                let effect = &part.shipped.effect;
                let phase = fuel.steps.share(8 * number + at);
                let phase = if effect.looped { phase * effect.duration() } else { 0.0 };
                found.push(Stands {
                    effect: part.number,
                    matrix,
                    tint: [red, green, blue, much * (2.0 * share).min(1.0) * bends],
                    seconds: part.shipped.time(clock) + phase,
                    soft: look.is_soft,
                    afar: look.afar,
                    how: Default::default(),
                });
            };
            if has_tongue {
                let tall = size * own.tall / blaze.fit;
                let [x, y, z] = flame.place;
                let parts = blaze.parts.iter().cycle();
                for (at, (&(up, large), part)) in own.tongue.iter().zip(parts).enumerate() {
                    let mut matrix = part.matrix;
                    [matrix[12], matrix[13], matrix[14]] = [0.0; 3];
                    let place = [x, y + up * share * tall, z];
                    burns(part, place, size * large, &matrix, at);
                }
            } else {
                for (at, part) in blaze.parts.iter().enumerate() {
                    burns(part, flame.place, size, &part.matrix, at);
                }
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flame_grows_burns_and_dies() {
        let own = Flame {
            place: [0.0; 3],
            of: Of::Wall,
            number: 0,
            size: 1.0,
            turn: 0.0,
            lit: 1.0,
            ends: 5.0,
        };
        let seen = [0.9, 1.25, 3.0, 4.45, 5.0].map(|at| strength(&own, at));
        assert_eq!((seen[0], seen[1], seen[2], seen[4]), (0.0, 0.5, 1.0, 0.0));
        assert!((seen[3] - 0.5).abs() < 1e-9);
    }
}
