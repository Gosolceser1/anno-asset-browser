//! One cloth on its object: what blows on it, and its steps. What a step of the solver does is in `solver`; here is
//! what the games give it: gravity, the wind of the session or its own, and less of both in long pictures
//! (0x141d86930 in Anno1800.exe, 0x1425322c0 in the analysed Anno117.exe).
use anno_files::cfg::{Place as Stands, rotated};
use anno_files::cloth::{Gust, Kind, Rules, Shape, Sheet as Says};
use anno_files::game::Which;

use crate::mesh::Sheet;
use crate::solver::{Carry, Cloth, Collider, Form, Mesh, Place, Point, Step, add, cross, dot, times};

/// The viewer's: how much of its speed a cloth feels as wind, and the most metres a second that a blow changes that
/// in one step.
const TRAILS: f64 = 1.0;
const JERK: f64 = 2.5;
/// The viewer's: which share of the way to its flat shape a cloth goes in a step when it has landed.
const SETTLES: f64 = 0.06;

/// What a cloth feels on a piece that a show moves, in the space of the game and turned back with the piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Felt {
    /// Of the air of a blast, as strong as a wind.
    pub push: Point,
    pub speed: Point,
    pub down: Point,
    /// It lies on the ground, which carries it and takes the wind from it.
    pub lies: bool,
}

pub struct Moving {
    /// The same cloth on each level, the coarsest first. The finest is also what is shown.
    levels: Vec<Cloth>,
    /// Of each: how often its edges are pulled in a step, and how many it has.
    passes: Vec<(u32, usize)>,
    /// The level that is stepped.
    level: usize,
    /// `Sheet::halves`.
    halves: Vec<[u32; 2]>,
    rules: Rules,
    gravity: f64,
    wind: f64,
    /// Which way it blows by itself, if it does.
    own_way: Option<Point>,
    /// Where it is, for the wave of the wind.
    origin: Point,
    /// From the world into the space of its particles, by columns; None: they are in the world.
    back: Option<[Point; 3]>,
    seconds: f64,
    speed: Point,
    /// How damaged its object is, if that tears it.
    damage: Option<u8>,
    /// How often it began anew.
    pub resets: usize,
}

fn columns(own: &Stands) -> [Point; 3] {
    let axis = |at: usize| {
        let mut one = [0.0; 3];
        one[at] = own.scale[at];
        rotated(own.rotation, one)
    };
    [axis(0), axis(1), axis(2)]
}

fn gust(own: &Gust, first: f64, second: f64) -> f64 {
    first.powf(own.power) * second.powf(own.beat_power)
}

fn length(own: Point) -> f64 {
    dot(own, own).sqrt()
}

/// *shape*, which a cloth that stands at *place* hangs on, where that puts it. *margin*: how far off the cloth stays.
fn collider(shape: &Shape, place: &Stands, margin: f64, clear: f64) -> Collider {
    let size = place.scale[0].abs();
    let mut own = *place;
    own.then(Stands { position: shape.at, rotation: shape.turn, scale: [shape.scale; 3] });
    let (at, scale) = (own.position, shape.scale * size);
    let turned = |way: Point| rotated(own.rotation, way);
    let margin = margin * size;
    let (form, radius, clear) = match shape.kind {
        Kind::Plane => {
            let up = turned([0.0, 1.0, 0.0]);
            (Form::Plane { up, height: dot(up, at) }, 0.0, clear * size)
        }
        Kind::Sphere => (Form::Sphere { centre: at }, scale + margin, clear),
        Kind::Cylinder { length, radius } => {
            let half = turned([0.0, 0.5 * length * scale, 0.0]);
            let way = times(half, 2.0);
            let start = add(at, times(half, -1.0));
            (Form::Cylinder { start, way, whole: dot(way, way) }, radius * scale + margin, clear)
        }
        Kind::Box(reaches) => {
            let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(turned);
            (Form::Box { centre: at, axes, reaches: reaches.map(|own| own * scale) }, margin, clear)
        }
    };
    Collider { form, radius, clear }
}

/// One level of the cloth *sheet* (`Moving::of`).
fn cloth(sheet: &Sheet, says: &Says, stands: &Stands, rules: &Rules) -> Option<Cloth> {
    let in_world = rules.which == Which::Anno1800;
    // The lengths are those of the .rdm however large it stands there: the pass 0x141cf0d80 takes them from
    // what all cloths of that file share.
    let squares = sheet.squares();
    let longest = squares.iter().copied().fold(0.0, f64::max).sqrt();
    let [most, growth] = rules.margin;
    let margin = (rules.half * longest).min(most / growth.powi(sheet.level as i32 - 1));
    let place = if in_world { *stands } else { Stands::default() };
    let shapes = says.shapes.iter().map(|own| collider(own, &place, margin, rules.clear));
    Cloth::of(Mesh {
        colliders: shapes.collect(),
        vertices: sheet.particle.len() as f64,
        half: rules.half,
        slack: rules.slack,
        squares,
        faces: sheet.faces(),
        rest: if in_world { sheet.rest.iter().map(|&own| at(stands, own)).collect() } else { sheet.rest.clone() },
        edges: sheet.edges.clone(),
        pinned: sheet.pinned.clone(),
        tears: sheet.tears.clone(),
        anchors: sheet.anchors.clone(),
        paths: sheet.paths.clone(),
    })
}

impl Moving {
    /// The cloth *sheet* of a CLOTH that *says* so and stands at *stands*: Anno 1800 has its particles in the world
    /// (`placed`), Anno 117 in the cloth's own space. *is_shared*: other pieces show it too, so it is not turned
    /// (0x1425308ed). None: it cannot move.
    pub fn of(sheet: &Sheet, says: &Says, stands: &Stands, rules: &Rules, is_shared: bool) -> Option<Self> {
        let in_world = rules.which == Which::Anno1800;
        let turned = if is_shared { Stands::default() } else { *stands };
        let [a, b, c] = columns(&turned);
        let size = dot(a, cross(b, c));
        if size == 0.0 {
            return None;
        }
        let along = [says.direction.cos(), 0.0, says.direction.sin()];
        let way = add(add(times(a, along[0]), times(b, along[1])), times(c, along[2]));
        let all = || sheet.coarser.iter().chain([sheet]);
        let levels: Vec<Cloth> = all().map(|own| cloth(own, says, stands, rules)).collect::<Option<_>>()?;
        Some(Self {
            level: levels.len() - 1,
            levels,
            passes: all().map(|own| (rules.passes(own.level), own.edges.len())).collect(),
            halves: sheet.halves(),
            rules: *rules,
            gravity: says.gravity,
            wind: says.wind,
            own_way: says.blows_itself.then_some(way),
            origin: stands.position,
            back: (!in_world).then(|| [cross(b, c), cross(c, a), cross(a, b)].map(|own| times(own, 1.0 / size))),
            seconds: 0.0,
            speed: [0.0; 3],
            damage: says.tears.then_some(0),
            resets: 0,
        })
    }

    /// Go on by *seconds* in that *wind*, in the space of the game (x and z, as long as it is strong). *felt*: None:
    /// its piece stands still.
    pub fn step(&mut self, seconds: f64, wind: [f64; 2], felt: Option<&Felt>) {
        let seconds = seconds.clamp(0.0, self.rules.longest);
        if seconds == 0.0 {
            return;
        }
        self.seconds += seconds;
        let residual = self.levels[self.level].residual;
        if !residual.is_finite() || residual > self.rules.reset {
            self.resets += 1;
            self.levels[self.level].reset();
        }
        let (mut fall, mut blows) = self.forces(seconds, wind);
        if felt.is_some() || self.speed != [0.0; 3] {
            self.rides(&mut fall, &mut blows, felt);
        }
        let step = Step {
            fall: times(self.inside(fall), seconds),
            wind: self.inside(blows),
            seconds,
            weight: self.rules.ease.powf(self.rules.ease_rate * seconds),
            passes: self.passes[self.level].0,
        };
        if let (Some(damage), Some(rule)) = (self.damage, &self.rules.tears) {
            self.levels[self.level].torn(damage, rule);
        }
        self.levels[self.level].step(&step);
        if felt.is_some_and(|own| own.lies) {
            self.levels[self.level].settles(SETTLES);
        }
        self.fills();
    }

    /// Its object has that much *damage* now.
    pub fn damaged(&mut self, damage: u8) {
        self.damage = self.damage.map(|_| damage);
    }

    /// `Cloth::carries`, for the steps to come.
    pub fn carries(&mut self, all: &[Option<Carry>]) {
        self.levels[self.level].carries(all);
    }

    pub fn level(&self) -> usize {
        self.level
    }

    pub fn finest(&self) -> usize {
        self.levels.len() - 1
    }

    /// What a step on that *level* counts for the limit of all: its edges, as often as they are pulled.
    pub fn costs(&self, level: usize) -> usize {
        let (passes, edges) = self.passes[level.min(self.finest())];
        edges * (i64::from(passes) + self.rules.counts_more) as usize
    }

    /// From the next step on it has that many particles.
    pub fn goes_to(&mut self, level: usize) {
        let (from, to) = (self.level, level.min(self.finest()));
        if from == to {
            return;
        }
        let last = self.finest();
        // The finest has them all.
        let (now, normals) = (self.levels[last].now.clone(), self.levels[last].normals.clone());
        let mut old = std::mem::take(&mut self.levels);
        let (low, high) = old.split_at_mut(from.max(to));
        let (own, other) = if to > from { (&mut high[0], &low[from]) } else { (&mut low[to], &high[0]) };
        own.takes_over(other, &now, &normals);
        self.levels = old;
        self.level = to;
    }

    /// Put the particles that this level does not have halfway between those that it has.
    fn fills(&mut self) {
        let last = self.finest();
        if self.level == last {
            return;
        }
        let (own, finest) = self.levels.split_at_mut(last);
        let (own, finest) = (&own[self.level], &mut finest[0]);
        let count = own.now.len();
        finest.now[..count].copy_from_slice(&own.now);
        finest.normals[..count].copy_from_slice(&own.normals);
        let first = finest.now.len() - self.halves.len();
        for (at, &[a, b]) in self.halves.iter().enumerate().skip(count - first) {
            let (a, b) = (a as usize, b as usize);
            finest.now[first + at] = times(add(finest.now[a], finest.now[b]), 0.5);
            let way = add(finest.normals[a], finest.normals[b]);
            let long = length(way);
            finest.normals[first + at] = if long > 0.0 { times(way, 1.0 / long) } else { way };
        }
    }

    /// Gravity and wind of this step.
    fn forces(&self, seconds: f64, [x, z]: [f64; 2]) -> (Point, Point) {
        let (rules, now) = (&self.rules, self.seconds);
        let (fall, blows) = match self.own_way {
            Some(way) => {
                let (strength, own) = rules.own;
                let own = gust(&own, (own.pace * now).sin(), (own.beat * now).sin());
                ([0.0; 3], times(way, strength * (1.0 + strength * own)))
            }
            None => {
                let own = &rules.blowing;
                let strong = x.hypot(z);
                let [nx, nz] = if strong > 0.0 { [x / strong, z / strong] } else { [0.0; 2] };
                let [ox, _, oz] = self.origin;
                let over_x = (ox / own.wide[0] + own.drift * now).sin().abs();
                let over_z = (oz / own.wide[1] + own.drift * now).cos().abs();
                let first = (nx * ox + nz * oz + own.gust.pace * now).sin().abs();
                let gust = 1.0 + own.share * gust(&own.gust, first, (own.gust.beat * now).sin().abs());
                let all = gust * strong * own.scale;
                ([0.0, -self.gravity, 0.0], [over_x * nx * all, 0.0, over_z * nz * all])
            }
        };
        let [start, span] = rules.fades;
        let share = ((seconds - start) / span).clamp(0.0, 1.0);
        let share = share + (1.0 - share) * rules.faded;
        (times(fall, share), times(blows, share * self.wind))
    }

    /// What it feels on a piece that moves.
    fn rides(&mut self, fall: &mut Point, blows: &mut Point, felt: Option<&Felt>) {
        let speed = felt.map_or([0.0; 3], |own| own.speed);
        let mut jerk = add(self.speed, times(speed, -1.0));
        self.speed = speed;
        let hard = length(jerk);
        if hard > JERK {
            jerk = times(jerk, JERK / hard);
        }
        if let Some(own) = felt {
            if own.lies {
                (*fall, *blows) = ([0.0; 3], [0.0; 3]);
                return;
            }
            *fall = times(own.down, length(*fall));
            let feels = add(own.push, times(own.speed, -TRAILS));
            *blows = add(*blows, times(feels, self.rules.blowing.scale * self.wind));
        }
        *fall = add(*fall, jerk);
    }

    /// A force in the space of the particles, as strong as before.
    fn inside(&self, own: Point) -> Point {
        let Some(back) = &self.back else { return own };
        let turned = back.map(|row| dot(row, own));
        let long = length(turned);
        if long > 0.0 { times(turned, length(own) / long) } else { own }
    }

    /// `Cloth::show`.
    pub fn show(&mut self, place: &Place, corners: &[u32], stride: usize, data: &mut [f32]) -> Option<()> {
        let last = self.finest();
        self.levels[last].show(Some(place), corners, stride, data)
    }

    /// The middle of each shape that it hangs on, in the space of its particles; None: it is everywhere.
    pub fn hangs_on(&self) -> Vec<Option<Point>> {
        self.levels[self.finest()].hangs_on()
    }

    pub fn normals(&self) -> &[Point] {
        &self.levels[self.finest()].normals
    }

    /// Each particle as it is now.
    pub fn particles(&self) -> &[Point] {
        &self.levels[self.finest()].now
    }
}

/// Where the point *own* of what stands so is.
fn at(stands: &Stands, own: Point) -> Point {
    let [a, b, c] = columns(stands);
    add(add(times(a, own[0]), times(b, own[1])), add(times(c, own[2]), stands.position))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers of the test, not of a game.
    fn rules() -> Rules {
        let gust = Gust { pace: 1.0, power: 2.0, beat: 1.0, beat_power: 2.0 };
        Rules {
            which: Which::Anno117,
            longest: 0.1,
            reset: 0.5,
            slack: 1.2,
            half: 0.5,
            ease: 0.5,
            ease_rate: 30.0,
            blowing: anno_files::cloth::Blowing { drift: 1.0, wide: [5.0; 2], scale: 1.0, gust, share: 0.4 },
            own: (1.0, gust),
            fades: [0.05, -0.01],
            faded: 1.0,
            passes: [1.3, 3.0, 1.0],
            few: [4, 4],
            counts_more: 0,
            edges: [0.5, 1.3],
            finest: 7,
            seldom: 8,
            away: [20.0, 60.0],
            most: 1000,
            margin: [0.25, 1.3],
            clear: 0.0,
            shared: 0,
            tears: Some(anno_files::cloth::Tears { grows: 1.01, adds: 0.001, most: 257 }),
        }
    }

    #[test]
    fn near_cloth_is_fine() {
        let level = |far, scale| rules().level(far, scale);
        assert_eq!([level(5.0, 1.0), level(20.0, 1.0), level(49.0, 1.0)], [7, 7, 3]);
        assert_eq!([level(80.0, 1.0), level(500.0, 1.0), level(80.0, 0.5)], [0, 0, 3]);
    }

    /// How deep the cloth *own* is in a ball of that size there, at most.
    fn deep(own: &Moving, ball: Point, size: f64) -> f64 {
        let far = |at: &Point| length(add(*at, times(ball, -1.0)));
        own.particles().iter().map(|at| size - far(at)).fold(f64::MIN, f64::max)
    }

    #[test]
    fn a_mast_that_falls_against_a_sail_does_not_go_through_it() {
        let positions = [[0.0, 1.0, 0.0], [1.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0; 3]];
        let (pin, free) = ([255; 4], [0; 4]);
        let faces = [[0, 1, 2], [0, 2, 3]];
        let sheet = Sheet::of(&positions, &faces, &[pin, pin, free, free], &rules().limits(), 257);
        let at = [0.5, 0.4, -2.0];
        let shape = Shape { kind: Kind::Sphere, at, turn: [0.0, 0.0, 0.0, 1.0], scale: 0.2 };
        let says = Says { gravity: 9.0, wind: 1.0, shapes: vec![shape], ..Says::default() };
        let mut own = Moving::of(&sheet, &says, &Stands::default(), &rules(), false).unwrap();
        let carry = |far: f64| Some([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, far]]);
        // It comes from behind, a hand's breadth in each step, and stops where the cloth hung.
        for step in 0..60 {
            let far = (0.1 * f64::from(step)).min(2.0);
            own.carries(&[carry(far)]);
            own.step(0.016, [0.0; 2], None);
            assert!(deep(&own, [0.5, 0.4, far - 2.0], 0.2) < 1e-9, "step {step}");
        }
        let pushed = own.particles().iter().map(|at| at[2].abs()).fold(0.0, f64::max);
        assert!(pushed > 0.15, "{pushed}");
        // Where it was at first nothing is left of it, and back there it touches nothing.
        own.carries(&[None]);
        (0..200).for_each(|_| own.step(0.016, [0.0; 2], None));
        let hangs = own.particles().iter().map(|at| at[2].abs()).fold(0.0, f64::max);
        assert!(hangs < 0.5 * pushed, "{hangs} {pushed}");
        assert_eq!(own.resets, 0);
    }

    #[test]
    fn a_landed_sail_goes_flat_around_the_mast() {
        let positions = [[0.0, 1.0, 0.0], [1.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0; 3]];
        let faces = [[0, 1, 2], [0, 2, 3]];
        let colors = [[255; 4], [255; 4], [0; 4], [0; 4]];
        let sheet = Sheet::of(&positions, &faces, &colors, &rules().limits(), 257);
        let kind = Kind::Cylinder { length: 3.0, radius: 0.1 };
        let shape = Shape { kind, at: [0.5, 0.5, 3.0], turn: [0.0, 0.0, 0.0, 1.0], scale: 1.0 };
        let says = Says { gravity: 9.0, wind: 1.0, tears: true, shapes: vec![shape], ..Says::default() };
        let mut own = Moving::of(&sheet, &says, &Stands::default(), &rules(), false).unwrap();
        let carry = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -3.05]];
        let felt = Felt { push: [0.0; 3], speed: [0.0; 3], down: [0.0, 0.0, -1.0], lies: true };
        for _ in 0..200 {
            own.carries(&[Some(carry)]);
            own.step(0.016, [0.0; 2], Some(&felt));
        }
        let near = |at: &Point| (at[0] - 0.5).hypot(at[2] + 0.05);
        let nearest = own.particles().iter().filter(|at| at[1] < 0.99).map(near);
        let nearest = nearest.fold(f64::MAX, f64::min);
        assert!(nearest > 0.1 - 1e-9, "{nearest}");
    }

    #[test]
    fn it_goes_on_from_where_it_is_on_another_level() {
        let positions = [[0.0, 1.0, 0.0], [1.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0; 3]];
        let (pin, free) = ([255; 4], [0; 4]);
        let faces = [[0, 1, 2], [0, 2, 3]];
        let sheet = Sheet::of(&positions, &faces, &[pin, pin, free, free], &rules().limits(), 257);
        let says = Says { gravity: 9.0, wind: 1.0, ..Says::default() };
        let mut own = Moving::of(&sheet, &says, &Stands::default(), &rules(), false).unwrap();
        let blows = |own: &mut Moving| (0..20).for_each(|_| own.step(0.016, [0.5, 3.0], None));
        blows(&mut own);
        let finest = own.particles().to_vec();
        assert_eq!((own.level(), own.finest()), (7, 7));
        own.goes_to(2);
        assert_eq!(own.particles(), finest);
        assert!(own.costs(2) < own.costs(7));
        blows(&mut own);
        // What is between lies on the lines of the coarse one.
        let first = finest.len() - own.halves.len();
        let coarse = own.levels[2].now.len();
        for at in coarse - first..own.halves.len() {
            let [a, b] = own.halves[at].map(|own| own as usize);
            let all = own.particles();
            let middle = times(add(all[a], all[b]), 0.5);
            assert!(length(add(middle, times(all[first + at], -1.0))) < 1e-12);
        }
        let before = own.particles().to_vec();
        assert_ne!(before, finest);
        own.goes_to(5);
        assert_eq!(own.particles(), before);
        own.step(0.016, [0.5, 3.0], None);
        let moved = own.particles().iter().zip(&before);
        let most = moved.map(|(a, b)| length(add(*a, times(*b, -1.0)))).fold(0.0, f64::max);
        assert!(most > 0.0 && most < 0.2 && own.resets == 0, "{most} {}", own.resets);
    }
}
