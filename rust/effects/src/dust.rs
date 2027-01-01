//! When dust comes while a building is taken apart or put together, how much of it, and from
//! where: app/floor_dust.py. One collapse is one push of dust, not one for each piece; what falls
//! after that only feeds it. All of this is the viewer's own.
//!
//! Not here: the smoke of guns.
use std::collections::HashMap;

use crate::billows::{Billow, CLEARS};
use crate::falling::Landing;
use crate::marks::{self, Marks};
use crate::raised::{self, Chance, Flying, Goes, Hit, Kind, Like, Trails, raised};
use crate::shape::{Block, Way, length};
use crate::small::{LIGHT, Thrown, thrown};

// Of the model's diagonal:
const TOUCHES: f64 = 0.002; // nearer than this to its place, something stands on it
const OFF: f64 = 0.035; // further than this it has left; between the two nothing changes
const LARGE: f64 = 0.12; // what is smaller lands without dust
const ARRIVED: f64 = 0.02; // nearer to its place than that, a piece stands
const FOOT: f64 = 0.3; // so large is what counts for the building's foot,
const RISES: f64 = 0.05; // and so high it rises

const MOST: usize = 24; // things that raise dust, the largest
const TOGETHER: usize = 80; // clouds at once of the pieces,
const WAVES: usize = 72; // and along the foot of the building
const TREMBLES: f64 = 0.3; // out of a crack while the ground shakes: the same
const LEAVES: f64 = 0.3; // where a piece leaves: a share of the hardest hit's clouds
const ROLLS: f64 = 0.5; // from so hard a hit on dust rolls out along the whole foot,
const ROLLS_LOW: f64 = 0.5; // if it is not higher than so much of the building;
const ROLLS_APART: f64 = 1.6; // seconds between two times that a house shakes
const OUTSIDE: f64 = 0.95; // of half its width: there the clouds at the foot begin
const PUSHES: f64 = 0.6; // of the hardest hit: only from there on one pushes,
const CALMS: f64 = 3.0; // and not again within so many seconds
const WIDE: f64 = 0.45; // of the building: under a piece as wide the air is pressed out
const FLOOR: f64 = 0.5; // where a floor of the opened model lands, a share of the hardest hit's,
const POPS: f64 = 0.6; // and where it bursts in the air
const SHUT: f64 = 0.4; // how hard a floor that falls shut shakes the house
const HOME: f64 = 0.15; // how hard the house shakes when all comes home again
const DOWN: f64 = 0.8; // of the way to the ground: so far below a joint its dust comes out
const SINKS: f64 = 2.5; // of its size a cloud sinks at most in its time
const RISEN: f64 = 0.3; // of a hit's hardness: what comes up out of the ground slams nothing
const PRESSED: f64 = 0.55; // of the piece's height: up to there air is pressed out of it
const OVER: f64 = 0.85; // of its size: so high over the ground stands a cloud's middle,
const HANGS: f64 = 2.0; // from so many sizes up on it hangs where the dust comes out,
const UP_THERE: f64 = 0.5; // or from so much of the building's height;
const ROOFS: f64 = 0.35; // of that height: larger is no cloud up there, nor than what it comes from,
const CALMER: f64 = 0.7; // and so much less it climbs
const SINKING: f64 = 0.2; // seconds that dust takes to follow what falls away under it

// What breaks must be seen: dust before it is thinner, by so much at the most, fully so from
// this share of the building's half width before its middle on; low dust hides little.
const VEIL: f64 = 0.6;
const BEFORE: f64 = 0.7;
const LOW: f64 = 0.35;
const BANK: f64 = 0.3;

/// Something that moves in one: its pieces, and its block at home.
#[derive(Clone, Debug)]
pub struct Body {
    pub pieces: Vec<usize>,
    pub block: Block,
}

/// The building, and what the show does with it.
pub struct Scenery {
    /// All pieces at home.
    pub blocks: Vec<Block>,
    pub whole: Block,
    pub ground: f64,
    /// What raises dust, the largest first (`bodies`).
    pub bodies: Vec<Body>,
    /// Whether a body breaks away by itself, or its show says what it hits.
    pub breaks: Vec<bool>,
    /// The hardest hit of the show (`Landing::hard`).
    pub strongest: f64,
    /// Taken apart, or put together.
    pub apart: bool,
    /// The two courses that dust goes by, `Impact` and `Collapse`.
    pub likes: [Like; 2],
}

/// How things stand in one picture.
pub struct Moment<'a> {
    /// How far each piece is from its place, and how much of it has faded, 0 to 1.
    pub ways: &'a [Way],
    pub faded: &'a [f64],
    /// What hit since the last picture, with the number of its body, in the order of the bodies.
    pub hits: &'a [(usize, Landing)],
    /// The share of the way home that is over.
    pub home: f64,
}

/// What a floor does while the user opens or closes the model, and before a show begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Falls {
    Leaves,
    Shut,
    Bursts,
    /// The ground under it shakes: dust comes out of a crack at `under`.
    Trembles,
}

/// A floor that does it: the number of its body, and how far what it stood on, or for one that
/// bursts it itself, is from its place; for one that trembles, where the crack is from the middle
/// of its foot.
#[derive(Clone, Copy, Debug)]
pub struct Floor {
    pub body: usize,
    pub falls: Falls,
    pub under: Way,
}

/// A cloud, and what it belongs to.
#[derive(Clone, Debug)]
pub struct Puff {
    pub billow: Billow,
    /// The body whose dust colour it has, and whose fall it goes down with.
    pub body: usize,
    /// How high over its place that was; None: it stays where it is.
    carried: Option<f64>,
    wave: bool,
    /// When it was last asked for, and how far it has sunk.
    sunk: Option<(f64, f64)>,
}

/// The *groups* of pieces that move in one and are large enough to raise dust.
pub fn bodies(blocks: &[Block], groups: &[Vec<usize>], diagonal: f64) -> Vec<Body> {
    let mut found: Vec<Body> = groups
        .iter()
        .filter_map(|own| {
            let block = around(own.iter().filter_map(|&piece| blocks.get(piece)))?;
            Some(Body { pieces: own.clone(), block })
        })
        .filter(|own| own.block.diagonal() >= LARGE * diagonal)
        .collect();
    found.sort_by(|a, b| b.block.diagonal().total_cmp(&a.block.diagonal()));
    found.truncate(MOST);
    found
}

/// The block round all of them; None: there are none.
pub fn around<'a>(blocks: impl IntoIterator<Item = &'a Block>) -> Option<Block> {
    blocks.into_iter().copied().reduce(|a, b| Block {
        low: std::array::from_fn(|axis| a.low[axis].min(b.low[axis])),
        high: std::array::from_fn(|axis| a.high[axis].max(b.high[axis])),
    })
}

fn halves(block: &Block) -> [f64; 2] {
    [0, 2].map(|axis| 0.5 * (block.high[axis] - block.low[axis]))
}

/// The middle on the ground, and half the width and depth, of all large ones among the *blocks*
/// that rise from the *ground*.
fn foot<'a>(
    blocks: impl IntoIterator<Item = &'a Block>,
    diagonal: f64,
    ground: f64,
) -> Option<(Way, [f64; 2])> {
    let block = around(blocks.into_iter().filter(|own| {
        own.diagonal() >= FOOT * diagonal
            && own.high[1] - own.low[1].max(ground) >= RISES * diagonal
    }))?;
    let [x, _, z] = block.middle();
    Some(([x, ground, z], halves(&block)))
}

/// The dust of one show.
pub struct Dust {
    landed: Vec<f64>,
    /// What came down since the last picture and where, with the number of its body.
    pub hits: Vec<(usize, Landing)>,
    /// The bodies that broke loose since then.
    pub left: Vec<usize>,
    pub puffs: Vec<Puff>,
    pub thrown: Vec<Thrown>,
    pub marks: Marks,
    clock: f64,
    trails: Trails,
    /// Whether each body has left its place.
    off: Vec<bool>,
    /// How high over its place each body was on its way there.
    came: HashMap<usize, f64>,
    pushed: f64,
    rolled: f64,
}

impl Default for Dust {
    fn default() -> Self {
        Self {
            puffs: Vec::new(),
            thrown: Vec::new(),
            marks: Marks::default(),
            landed: Vec::new(),
            hits: Vec::new(),
            left: Vec::new(),
            clock: 0.0,
            trails: Trails::default(),
            off: Vec::new(),
            came: HashMap::new(),
            pushed: f64::NEG_INFINITY,
            rolled: f64::NEG_INFINITY,
        }
    }
}

impl Dust {
    /// How hard each of the bodies hit that came down since the last picture.
    pub fn landed(&self) -> &[f64] {
        &self.landed
    }

    pub fn clock(&self) -> f64 {
        self.clock
    }

    /// Whether the body with that *number* comes up out of the ground.
    pub fn rises(&self, number: usize) -> bool {
        self.came.get(&number).is_some_and(|&high| high < 0.0)
    }

    /// Go on by *seconds* of the show, slowed down as it is. *lasts*: the seconds of the effect
    /// of thrown up earth; *has*: whether the game has a picture of that mark.
    pub fn step(
        &mut self,
        scene: &Scenery,
        now: &Moment,
        seconds: f64,
        lasts: f64,
        has: impl Fn(marks::Kind) -> bool,
        chance: Chance,
    ) {
        self.landed.clear();
        self.hits.clear();
        self.left.clear();
        self.clock += seconds;
        let clock = self.clock;
        self.puffs.retain(|own| !over(&own.billow, clock));
        self.thrown.retain(|own| clock - own.starts < lasts);
        let diagonal = scene.whole.diagonal();
        let away = |body: &Body| length(now.ways[body.pieces[0]]) / diagonal;
        if self.off.len() != scene.bodies.len() {
            self.off = scene.bodies.iter().map(|body| away(body) > OFF).collect();
        }
        for (number, hit) in now.hits {
            self.hit(scene, now, *number, *hit, &has, chance);
        }
        if scene.apart {
            self.shed(scene, now, seconds, chance);
        }
        for (number, body) in scene.bodies.iter().enumerate() {
            let was = self.off[number];
            self.off[number] = away(body) > if was { TOUCHES } else { OFF };
            if self.off[number] && !was && scene.breaks[number] && seen(now, body) {
                self.left.push(number);
                self.leaves(scene, now, number, chance);
            }
        }
        if !scene.apart {
            for (number, body) in scene.bodies.iter().enumerate() {
                let way = now.ways[body.pieces[0]];
                if length(way) > ARRIVED * diagonal {
                    self.came.insert(number, way[1]);
                }
            }
        }
    }

    /// Go on by *seconds* while the user opens and closes the model, with what its *floors* do.
    pub fn opens(
        &mut self,
        scene: &Scenery,
        now: &Moment,
        floors: &[Floor],
        seconds: f64,
        chance: Chance,
    ) {
        self.clock += seconds;
        let clock = self.clock;
        self.puffs.retain(|own| !over(&own.billow, clock));
        for &Floor { body, falls, under } in floors {
            let block = &scene.bodies[body].block;
            let [x, y, z] = block.middle();
            let (kind, high, hard) = match falls {
                Falls::Leaves => (&raised::BREAKS, block.low[1], LEAVES),
                Falls::Shut => (&raised::LANDS, block.low[1], FLOOR),
                Falls::Bursts => (&raised::LANDS, y, POPS),
                Falls::Trembles => (&raised::BURSTS, block.low[1], TREMBLES),
            };
            // Out of one point, or all around its foot.
            let half = if falls == Falls::Trembles { [0.0; 2] } else { halves(block) };
            let place = [x + under[0], high + under[1], z + under[2]];
            let hit = Hit { place, half, hard, tall: 0.0, mound: 0.0 };
            self.raise(scene, now, body, kind, hit, false, chance);
            if falls == Falls::Shut {
                self.shakes(scene, now, body, SHUT, chance);
            }
        }
    }

    /// Something else begins: all the dust in the air goes, softly.
    pub fn end(&mut self) {
        let clock = self.clock;
        self.puffs.retain(|own| own.billow.starts <= clock);
        for own in &mut self.puffs {
            own.billow.goes = own.billow.goes.min(clock);
        }
        self.marks.end(clock);
    }

    /// Wisps down the walls where a body breaks away.
    fn leaves(&mut self, scene: &Scenery, now: &Moment, number: usize, chance: Chance) {
        let block = &scene.bodies[number].block;
        let [x, _, z] = block.middle();
        let hit = Hit {
            place: [x, block.low[1], z],
            half: halves(block),
            hard: LEAVES,
            tall: 0.0,
            mound: 0.0,
        };
        self.raise(scene, now, number, &raised::BREAKS, hit, true, chance);
    }

    /// Dust where a body slams into its place or on the ground.
    fn hit(
        &mut self,
        scene: &Scenery,
        now: &Moment,
        number: usize,
        mut hit: Landing,
        has: impl Fn(marks::Kind) -> bool,
        chance: Chance,
    ) {
        let body = &scene.bodies[number];
        if !seen(now, body) {
            return;
        }
        if now.home > 0.0 {
            self.landed.push(hit.hard);
            self.shakes(scene, now, number, HOME, chance); // all is back: nothing fell down
            return;
        }
        let rises = self.rises(number);
        if rises {
            hit.hard *= RISEN;
        }
        self.landed.push(hit.hard);
        self.hits.push((number, hit));
        let low = low(scene, now, body, &hit);
        if hit.hard >= LIGHT {
            let hard = hit.dusty * hit.hard / scene.strongest.max(hit.hard);
            let kind = if !scene.apart {
                &raised::JOINTS
            } else if low && self.pushes(hard) {
                &raised::LANDS
            } else {
                &raised::FEEDS
            };
            let from = Hit { place: hit.place, half: hit.half, hard, tall: 0.0, mound: 0.0 };
            self.raise(scene, now, number, kind, from, true, chance);
        }
        if !rises {
            self.rolls(scene, now, number, &hit, chance);
        }
        let diagonal = scene.whole.diagonal();
        if low && scene.apart {
            self.marks.hit(&hit, scene.strongest, diagonal, self.clock, chance, has);
        }
        if self.pushed == self.clock {
            let new =
                thrown(&self.thrown, (number, &hit), scene.strongest, diagonal, self.clock, chance);
            self.thrown.extend(new);
        }
    }

    /// Whether a hit so *hard* pushes dust out, or only feeds what the last one has raised.
    fn pushes(&mut self, hard: f64) -> bool {
        let does = hard >= PUSHES && self.clock - self.pushed >= CALMS;
        if does {
            self.pushed = self.clock;
        }
        does
    }

    /// The dust of the whole collapse wells up from under the building, bursts out where what
    /// hit is wide, and a haze hangs over it. What is put together raises none of it.
    fn rolls(
        &mut self,
        scene: &Scenery,
        now: &Moment,
        number: usize,
        hit: &Landing,
        chance: Chance,
    ) {
        if !scene.apart
            || self.pushed != self.clock
            || hit.hard < LIGHT.max(ROLLS * scene.strongest)
        {
            return;
        }
        let hard = hit.dusty * hit.hard / scene.strongest;
        let half = hit.half.map(|own| OUTSIDE * own);
        // It wells up from the ground, also when what hit first did so high up: all at that height
        // it was a flat slab in the air.
        let [x, high, z] = hit.place;
        let bottom = high.min(scene.ground);
        let whole = &scene.whole;
        let mound = whole.high[1] - scene.ground;
        // From under all that comes down, and there as thick as all of that raises. Only where
        // it hit: of a corner that breaks off, and of what has fallen over beside the foot.
        let falls = scene.bodies.iter().zip(&scene.breaks).filter(|own| *own.1);
        let under = foot(falls.map(|own| &own.0.block), whole.diagonal(), scene.ground).filter(
            |(middle, half)| {
                (hit.place[0] - middle[0]).abs() <= half[0]
                    && (hit.place[2] - middle[2]).abs() <= half[1]
            },
        );
        let (place, wide, full) =
            under.map_or(([x, bottom, z], half, hard), |(middle, own)| (middle, own, 1.0));
        let from = Hit { place, half: wide, hard: full, tall: 0.0, mound };
        self.raise(scene, now, number, &raised::ROLLS, from, false, chance);
        let [across, deep] = halves(whole);
        if half[0].max(half[1]) >= WIDE * across.max(deep) {
            let block = &scene.bodies[number].block;
            let tall = PRESSED * (block.high[1] - block.low[1]);
            let from = Hit { place: hit.place, half, hard, tall, mound: 0.0 };
            self.raise(scene, now, number, &raised::BURSTS, from, false, chance);
        }
        let from = Hit { place: [x, bottom, z], half, hard, tall: high - bottom, mound };
        self.raise(scene, now, number, &raised::HANGS, from, false, chance);
    }

    /// The whole house shakes: a little dust comes out along its foot, not twice in a moment.
    fn shakes(&mut self, scene: &Scenery, now: &Moment, number: usize, hard: f64, chance: Chance) {
        if self.clock - self.rolled < ROLLS_APART {
            return;
        }
        let standing = standing(scene, now, &scene.bodies[number]);
        let Some((place, half)) = foot(standing, scene.whole.diagonal(), scene.ground) else {
            return;
        };
        self.rolled = self.clock;
        let half = half.map(|own| OUTSIDE * own);
        let from = Hit { place, half, hard, tall: 0.0, mound: 0.0 };
        self.raise(scene, now, number, &raised::LANDS, from, false, chance);
    }

    /// Clouds of that *kind*, as many as there is room for. *goes_down*: with its body.
    #[allow(clippy::too_many_arguments)] // each is one thing that a cloud goes by
    fn raise(
        &mut self,
        scene: &Scenery,
        now: &Moment,
        number: usize,
        kind: &Kind,
        mut hit: Hit,
        goes_down: bool,
        chance: Chance,
    ) {
        hit.hard = hit.hard.min(1.0);
        let wide = hit.half[0].max(hit.half[1]);
        let like = scene.likes[usize::from(kind.like == Goes::Collapse)];
        let found = raised(kind, like, &hit, scene.whole.diagonal(), self.clock, chance);
        let wave = [raised::ROLLS, raised::BURSTS, raised::HANGS].contains(kind);
        let there = self.puffs.iter().filter(|own| own.wave == wave).count();
        let room = if wave { WAVES } else { TOGETHER }.saturating_sub(there);
        let carried = goes_down.then(|| now.ways[scene.bodies[number].pieces[0]][1]);
        for mut billow in found.into_iter().take(room) {
            if *kind == raised::BREAKS && goes_down {
                // Down the walls, or it is a disc in the air.
                let high = (billow.place[1] - scene.ground).max(0.0);
                billow.place[1] -= DOWN * chance().powi(2) * high;
            }
            let high = (billow.place[1] - scene.ground).max(0.0);
            let tall = scene.whole.high[1] - scene.ground;
            let hangs = if wave { 0.0 } else { hanging(high, billow.size, tall) };
            let most = (ROOFS * tall).min(wide);
            billow.size += hangs * (billow.size.min(most) - billow.size);
            billow.climbs *= 1.0 - CALMER * hangs;
            let up = OVER * billow.size * (1.0 - hangs);
            billow.sinks = sunk(high + up, billow.size);
            billow.place[1] += up;
            self.puffs.push(Puff { billow, body: number, carried, wave, sunk: None });
        }
    }

    /// Dust behind the pieces that fly off, so that one sees where it comes from.
    fn shed(&mut self, scene: &Scenery, now: &Moment, seconds: f64, chance: Chance) {
        let flying: Vec<Flying> = scene
            .bodies
            .iter()
            .enumerate()
            .filter(|&(number, body)| scene.breaks[number] && seen(now, body))
            .map(|(number, body)| {
                let way = now.ways[body.pieces[0]];
                let block = Block {
                    low: std::array::from_fn(|axis| body.block.low[axis] + way[axis]),
                    high: std::array::from_fn(|axis| body.block.high[axis] + way[axis]),
                };
                Flying { piece: number, block, seen: now.faded[body.pieces[0]] <= 0.5 }
            })
            .collect();
        let (diagonal, clock) = (scene.whole.diagonal(), self.clock);
        let shed = self.trails.shed(&flying, diagonal, clock, seconds, scene.likes[0], chance);
        let there = self.puffs.iter().filter(|own| !own.wave).count();
        for (body, mut billow) in shed.into_iter().take(TOGETHER.saturating_sub(there)) {
            billow.sinks = sunk(billow.place[1] - scene.ground, billow.size);
            self.puffs.push(Puff { billow, body, carried: None, wave: false, sunk: None });
        }
    }
}

impl Puff {
    /// Where it is that would be at *place*: it goes down with what raised it, softly, never up
    /// again when that bounces, and not below the *ground*.
    pub fn lowered(&mut self, place: Way, way: Way, ground: f64, clock: f64) -> Way {
        let Some(carried) = self.carried else { return place };
        let [x, y, z] = place;
        let wanted = y - (y - (carried - way[1]).max(0.0)).max(y.min(ground));
        let (before, mut down) = self.sunk.unwrap_or((clock, 0.0));
        down += (wanted - down).max(0.0) * (1.0 - (-(clock - before).max(0.0) / SINKING).exp());
        self.sunk = Some((clock, down));
        [x, y - down, z]
    }
}

/// 0: a cloud lies on the ground, 1: it hangs where its dust comes out, so *high* up in a building
/// that is so *tall*; it does not lie on the air over a roof.
fn hanging(high: f64, size: f64, tall: f64) -> f64 {
    crate::scene::smooth(high / (HANGS * size).min(UP_THERE * tall).max(1e-6))
}

/// How far a cloud goes down whose middle stands so *high*: at most until it lies on the ground.
fn sunk(high: f64, size: f64) -> f64 {
    (high - OVER * size).clamp(0.0, SINKS * size)
}

/// How thick a cloud of that *size* at *place* may be, 0 to 1, when the camera looks from the
/// side *yaw* at the building.
pub fn clear_view(whole: &Block, ground: f64, place: Way, size: f64, yaw: f64) -> f64 {
    let [wide, deep] = halves(whole);
    let middle = whole.middle();
    let toward = (place[2] - middle[2]) * yaw.cos() + (place[0] - middle[0]) * yaw.sin();
    let before = crate::scene::smooth(toward / (BEFORE * wide.hypot(deep).max(1e-6)));
    let high = (place[1] - OVER * size - ground) / (LOW * (whole.high[1] - ground)).max(1e-6);
    1.0 - VEIL * before * (BANK + (1.0 - BANK) * crate::scene::smooth(high))
}

fn over(billow: &Billow, clock: f64) -> bool {
    clock - billow.starts >= billow.lasts || clock - billow.goes >= CLEARS
}

/// Whether anything of it is still to be seen.
fn seen(now: &Moment, body: &Body) -> bool {
    body.pieces.iter().any(|&piece| now.faded[piece] < 1.0)
}

/// What stands there when *body* lands: while a building is put together, only of that part of
/// it can dust come.
fn standing<'a>(
    scene: &'a Scenery,
    now: &'a Moment,
    body: &'a Body,
) -> impl Iterator<Item = &'a Block> {
    let far = ARRIVED * scene.whole.diagonal();
    scene.blocks.iter().enumerate().filter_map(move |(number, block)| {
        let stands = scene.apart
            || body.pieces.contains(&number)
            || now.faded[number] < 0.5 && length(now.ways[number]) <= far;
        stands.then_some(block)
    })
}

/// Whether *hit* of *body* is so near the ground that dust rolls out from it.
fn low(scene: &Scenery, now: &Moment, body: &Body, hit: &Landing) -> bool {
    let high = around(standing(scene, now, body)).map_or(scene.ground, |own| own.high[1]);
    hit.place[1] <= scene.ground + ROLLS_LOW * (high - scene.ground)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scenery(apart: bool) -> Scenery {
        let whole = Block { low: [-5.0, 0.0, -5.0], high: [5.0, 8.0, 5.0] };
        let like = |number| Like { number, lasts: 3.0, out: 2.0 };
        Scenery {
            blocks: vec![whole],
            whole,
            ground: 0.0,
            bodies: bodies(&[whole], &[vec![0]], whole.diagonal()),
            breaks: vec![apart],
            strongest: 1.0,
            apart,
            likes: [like(0), like(1)],
        }
    }

    #[test]
    fn a_floor_that_shuts_shakes_the_house_but_one_that_leaves_does_not() {
        let (scene, mut dust, mut chance) = (scenery(false), Dust::default(), || 0.5);
        let now = Moment { ways: &[[0.0; 3]], faded: &[0.0], hits: &[], home: 0.0 };
        let floor = |falls| Floor { body: 0, falls, under: [0.0; 3] };
        dust.opens(&scene, &now, &[floor(Falls::Leaves)], 0.1, &mut chance);
        let leaves = dust.puffs.len();
        assert!(leaves > 0 && dust.rolled == f64::NEG_INFINITY);
        dust.opens(&scene, &now, &[floor(Falls::Shut)], 0.1, &mut chance);
        assert!(dust.puffs.len() > leaves && dust.rolled == dust.clock);
        for _ in 0..200 {
            dust.opens(&scene, &now, &[], 0.1, &mut chance);
        }
        assert!(dust.puffs.is_empty());
    }

    /// The waves and the other clouds after two hard hits, one a second after the other.
    fn after_two_hits(apart: bool, home: f64) -> [usize; 2] {
        let (scene, mut dust, mut chance) = (scenery(apart), Dust::default(), || 0.5);
        let hit = Landing {
            at: 0.0,
            hard: 1.0,
            place: [0.0; 3],
            half: [5.0, 5.0],
            dusty: 1.0,
            way: None,
        };
        let mut waves = 0;
        for _time in 0..2 {
            let now = Moment { ways: &[[0.0; 3]], faded: &[0.0], hits: &[(0, hit)], home };
            dust.step(&scene, &now, 1.0, 1.0, |_| true, &mut chance);
            let there = dust.puffs.iter().filter(|own| own.wave).count();
            assert!(waves == 0 || there <= waves, "the second hit only feeds the first one's");
            waves = there;
        }
        [waves, dust.puffs.len() - waves]
    }

    #[test]
    fn one_collapse_is_one_push_and_an_assembly_none() {
        let [waves, others] = after_two_hits(true, 0.0);
        assert!(waves > 0 && others > 0);
        assert_eq!(after_two_hits(false, 0.0)[0], 0);
    }

    #[test]
    fn the_haze_over_a_collapse_is_no_flat_slab() {
        let (scene, mut dust) = (scenery(true), Dust::default());
        let mut turn = 0.0;
        let mut chance = || {
            turn = (turn + 0.618034) % 1.0;
            turn
        };
        let place = [0.0, 6.0, 0.0];
        let hit = Landing { at: 0.0, hard: 1.0, place, half: [5.0, 5.0], dusty: 1.0, way: None };
        let now = Moment { ways: &[[0.0; 3]], faded: &[0.0], hits: &[], home: 0.0 };
        dust.pushed = dust.clock;
        dust.rolls(&scene, &now, 0, &hit, &mut chance);
        let high = |own: &Puff| own.billow.place[1];
        let hangs = dust.puffs.iter().filter(|own| own.wave).map(high);
        let hangs: Vec<f64> = hangs.collect();
        let between = |low: f64, top: f64| hangs.iter().any(|own| (low..top).contains(own));
        assert!((1..5).all(|own| between(f64::from(own), f64::from(own) + 2.0)), "{hangs:?}");
    }

    #[test]
    fn what_comes_home_shakes_the_house_but_marks_nothing() {
        let (scene, mut dust, mut chance) = (scenery(true), Dust::default(), || 0.5);
        let hit = Landing {
            at: 0.0,
            hard: 1.0,
            place: [0.0; 3],
            half: [5.0, 5.0],
            dusty: 1.0,
            way: None,
        };
        let now = Moment { ways: &[[0.0; 3]], faded: &[0.0], hits: &[(0, hit)], home: 0.5 };
        dust.step(&scene, &now, 1.0, 1.0, |_| true, &mut chance);
        assert!(!dust.puffs.is_empty() && dust.thrown.is_empty());
        assert!(dust.marks.now(9.0, 0.0, (&scene.whole, 0.0), [1.0; 3]).is_none());
    }

    #[test]
    fn a_cloud_sinks_to_the_ground_and_not_into_it() {
        let size = 3.0;
        for high in [0.0, 0.5, 1.0, 2.0, 2.5].map(|sizes| sizes * size) {
            let stands = high + OVER * size * (1.0 - hanging(high, size, 40.0));
            let ends = stands - sunk(stands, size);
            assert!((ends - OVER * size).abs() < 1e-9, "{high}: {ends}");
        }
        assert_eq!([0.0, 2.0].map(|sizes| hanging(sizes * size, size, 40.0)), [0.0, 1.0]);
        // The roof of a wide low house, over which the cloud would tower.
        assert_eq!(hanging(1.0, size, 2.0), 1.0);
    }
}
