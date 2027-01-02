//! What a building does when it comes down for real: its pieces and their chunks hit each other,
//! push, tip over, break where they are hit and pile up, instead of each going its own way:
//! app/collisions.py.
//!
//! The show itself says what stands how until when, and with what push it goes; from then on it is
//! up to rigid_bodies.rs, which works it all out at the start. Where something hits hard comes
//! from there as well, so dust, sound, the shaking of the picture and the wind are at the real
//! hits. Without such a graphics card all is as before.
use std::collections::BTreeSet;

use crate::apart::Apart;
use crate::breaks::{Breaks, largest_first};
use crate::cells::Cells;
use crate::chunks::turned;
use crate::falling::{Contact, Landing};
use crate::film::{Film, Leaves};
use crate::leaving::Core;
use crate::outlying::Outlying;
use crate::rigid_bodies::{Body, FRAMES, Job, KEYS, MOST, Recording};
use crate::scene::{PULL, smooth};
use crate::shape::{Block, Pose, STILL, Turn, UNTURNED, Way, about, axis_angle, minus, plus, then};
use crate::sinks;
use crate::slabs::{LOOSE, Slab, flat, slab};
use crate::stone::Stone;

const LOOKS: f64 = 0.02; // seconds after it goes: how far it is then gives its speed
const TIPS: f64 = 0.55; // radians a second that a wall leans out as it gives way
const MIDDLE: f64 = 0.05; // of the size from the middle: what is nearer does not lean
const BURSTS: f64 = 0.10; // sizes a second: how fast the chunks of what is blown up go apart
const SOLID: f64 = 0.02; // of the model's size: the thinnest wall that is reckoned with
const LITTLE: f64 = 0.03; // half the longest side of what goes through a heap down to the ground
const LIGHTEST: f64 = 0.03; // of the heaviest one's mass, or the heavy would crush the light
const HARD: f64 = 0.22; // sizes a second: a softer hit is none,
const FULL: f64 = 0.95; // and this is the hardest
const SINCE: f64 = 0.35; // seconds between two hits of one piece,
const HITS: usize = 2; // and so many at the most
const STEEP: f64 = 0.8; // 1 is upright: a slab that ends steeper looks wrong,
const WIDE: f64 = 0.03; // if it is at least so wide, in sizes
const LOW: f64 = 0.06; // sizes over the ground: what hits higher up hits other pieces: these
const INSIDE: f64 = 0.3; // lie on each other so many seconds,
const WITHIN: f64 = 0.3; // and raise so little dust
const BLENDS: f64 = 0.2; // seconds in which it takes over
const SETTLES: f64 = 3.4; // seconds from the last that falls until all of it lies still
const LONGEST: f64 = 16.0; // seconds that are worked out at the most,
const BEFORE: f64 = 1.0; // from so long before the first piece falls
const DEEPEST: f64 = 0.05; // sizes: so far a small thing sinks into the rubble at the most
const KNOWN: usize = 12; // points on the walls for each chunk: with fewer they tell nothing of it
const ROOM: f64 = 0.12; // of a chunk's side: so far around its points it reaches
const NOTHING: f64 = 0.04; // of its side: a chunk with nothing in it, which holds up nobody
const BOXES: usize = 12; // around a piece that stays where it is, at the most
const BESIDE: f64 = 1.6; // times as wide: the neighbours of a chunk come down with it

/// A piece with its bodies: itself, or its chunks.
struct Part {
    piece: usize,
    first: usize,
    blocks: Vec<Block>,
    /// The middle about which each is drawn turned.
    homes: Vec<Way>,
    /// The second from which on it is on its own, None: it stays.
    falls: Option<f64>,
    /// The small things that it is, which stand far from the *piece*; empty: the piece itself.
    things: Vec<usize>,
}

/// A body that may lie wrong in the end, for whoever looks after it.
pub struct Suspect {
    pub name: String,
    /// Its middle, as `lies` writes it, and half its longest side.
    pub at: Way,
    pub half: f64,
}

pub struct Collisions {
    parts: Vec<Part>,
    /// The way through each body that is flat, and how wide that is.
    slabs: Vec<Option<Slab>>,
    /// The second of the show with which the film begins: rocks from a mountain are long on their way.
    begins: f64,
    /// The size of the scene, and where its middle is on the ground.
    size: f64,
    zero: Way,
    /// Of what is seen of the pieces: the body it goes with, and how far it is from its middle.
    seen: Vec<(usize, Way)>,
    /// How much lower the small things that stand far from each part end than their boxes do.
    lower: Vec<f64>,
}

/// The place and the turn of each body of the *part* in that *pose* of its piece, in sizes.
fn stands(part: &Part, pose: &Pose, size: f64, zero: Way) -> Vec<(Way, Turn)> {
    let spin = pose.spin.filter(|_| pose.angle != 0.0);
    let turn = spin.map_or(UNTURNED, |spin| about(spin.axis, pose.angle));
    let own = |block: &Block| {
        let home = block.middle();
        let mut at = plus(home, pose.way);
        if let Some(spin) = spin {
            at = plus(at, spin.shift(pose.angle, home));
        }
        (std::array::from_fn(|axis| (at[axis] - zero[axis]) / size), turn)
    };
    part.blocks.iter().map(own).collect()
}

/// By how much *later* is turned against *turn*, the shorter way: an axis as long as the angle.
pub(crate) fn turned_by(turn: Turn, later: Turn) -> Way {
    let mut between = then([-turn[0], -turn[1], -turn[2], turn[3]], later);
    if between[3] < 0.0 {
        between = between.map(|value| -value);
    }
    let (axis, angle) = axis_angle(between);
    axis.map(|own| own * angle)
}

/// The Pose of a *piece* alone at that second of the show, with the Spin it is about.
fn pose_of(show: &Apart, piece: usize, seconds: f64) -> Pose {
    match show.flight.pieces[piece].way.map(|way| &show.flight.ways[way]) {
        Some(way) => {
            let pose = way.at(seconds);
            Pose { spin: pose.spin.or(way.core().spin), ..pose }
        }
        None => crate::shape::HOME,
    }
}

/// -1 to 1, always the same for that chunk.
fn chance(number: usize, chunk: usize, axis: usize) -> f64 {
    let [number, chunk, axis] = [number, chunk, axis].map(|own| own as f64);
    2.0 * ((number * 0.754877666 + chunk * 0.569840291 + axis * 0.381966011) % 1.0) - 1.0
}

/// The bodies beside a *chunk* of a piece whose first one is the body *first*, and a bit for each
/// it holds to; *cracked*: the share of those that hold no more.
fn beside(cells: &Cells, chunk: usize, first: usize, cracked: f64) -> ([i32; 6], i32) {
    let ([wide, high, _], at) = (cells.count, cells.corner(chunk));
    let (mut found, mut bonds) = ([-1; 6], 0);
    for (side, own) in found.iter_mut().enumerate() {
        let (axis, mut other) = (side % 3, at);
        let next = if side < 3 { at[axis].checked_sub(1) } else { Some(at[axis] + 1) };
        let Some(next) = next.filter(|&next| next < cells.count[axis]) else { continue };
        other[axis] = next;
        let number = other[0] + wide * (other[1] + high * other[2]);
        *own = (first + number) as i32;
        if 0.5 + 0.5 * chance(cells.seed as usize, chunk.min(number), axis) >= cracked {
            bonds |= 1 << side;
        }
    }
    (found, bonds)
}

/// The box of what is really in each chunk of a piece with those *points* on its walls: the box of
/// a round roof is half air, and nothing may come to lie on that.
pub fn filled(cells: &Cells, points: &[Way]) -> Vec<Block> {
    let mut found: Vec<Block> = (0..cells.many()).map(|chunk| cells.block(chunk)).collect();
    if points.len() < KNOWN * found.len() {
        return found;
    }
    let mut around: Vec<Option<Block>> = vec![None; found.len()];
    for &point in points {
        let own = around[cells.drawn(point)].get_or_insert(Block { low: point, high: point });
        for axis in 0..3 {
            own.low[axis] = own.low[axis].min(point[axis]);
            own.high[axis] = own.high[axis].max(point[axis]);
        }
    }
    for (block, around) in found.iter_mut().zip(around) {
        let middle = block.middle();
        for axis in 0..3 {
            let (low, high) = (block.low[axis], block.high[axis]);
            let side = high - low;
            let ends = around
                .map_or([middle[axis] - NOTHING * side, middle[axis] + NOTHING * side], |own| {
                    [own.low[axis] - ROOM * side, own.high[axis] + ROOM * side]
                });
            let ends = ends.map(|end| end.clamp(low, high));
            // A chunk may hold points that lie outside its square: then it is as it was.
            if ends[0] < ends[1] {
                (block.low[axis], block.high[axis]) = (ends[0], ends[1]);
            }
        }
    }
    found
}

/// Whether each chunk of a piece with those *points* on its walls has nothing to be seen in it:
/// what went with it would come to rest on air.
pub fn bare(cells: &Cells, points: &[Way]) -> Vec<bool> {
    let mut found = vec![points.len() >= KNOWN * cells.many(); cells.many()];
    points.iter().for_each(|&point| found[cells.drawn(point)] = false);
    found
}

/// Boxes around the walls of a piece that stays, with those *points* on them: what falls comes to lie on what is seen
/// of it, and not on a corner of its *block* that is air.
fn outline(block: &Block, points: &[Way], most: usize) -> Vec<Block> {
    let most = most.min(points.len() / KNOWN);
    if most < 2 {
        return vec![*block];
    }
    let cells = Cells::of(block, most, 0, 1.0);
    let mut around: Vec<Option<Block>> = vec![None; cells.many()];
    for point in points {
        let [x, y, z]: [usize; 3] = std::array::from_fn(|axis| {
            let own = (point[axis] - cells.low[axis]) / cells.step[axis];
            (own.max(0.0) as usize).min(cells.count[axis] - 1)
        });
        let chunk = x + cells.count[0] * (y + cells.count[1] * z);
        let own = around[chunk].get_or_insert(Block { low: *point, high: *point });
        for axis in 0..3 {
            own.low[axis] = own.low[axis].min(point[axis]);
            own.high[axis] = own.high[axis].max(point[axis]);
        }
    }
    let own = |own: Block| Block {
        low: std::array::from_fn(|axis| {
            (own.low[axis] - ROOM * cells.step[axis]).max(block.low[axis])
        }),
        high: std::array::from_fn(|axis| {
            (own.high[axis] + ROOM * cells.step[axis]).min(block.high[axis])
        }),
    };
    around.into_iter().flatten().map(own).collect()
}

impl Collisions {
    /// The bodies of the *show* and what the card has to work out, None when nothing of it falls.
    /// *blocks*: of its pieces, *people*: those that are somebody, *breaks*: which of them are in
    /// chunks, *points*: of each those on its walls, *soft*: those that are cloth, *outlying*: what stands far from its piece.
    /// The show stays until all of it lies still.
    pub fn new(
        show: &mut Apart,
        (blocks, points, soft): (&[Block], &[Vec<Way>], &BTreeSet<usize>),
        outlying: &[Outlying],
        people: &BTreeSet<usize>,
        breaks: &Breaks,
        stone: &Stone,
    ) -> Option<(Self, Job)> {
        let pieces = &show.flight.pieces;
        let moves = |piece: &usize| !people.contains(piece) && pieces[*piece].way.is_some();
        let numbers = (0..blocks.len().min(pieces.len())).filter(moves).collect();
        let falls =
            |piece: usize| pieces[piece].way.and_then(|way| show.flight.ways[way].core().lets_go);
        let (mut parts, mut first) = (Vec::new(), 0);
        for piece in largest_first(blocks, numbers) {
            let own = match breaks.cells(piece) {
                Some(cells) => filled(cells, points.get(piece).map_or(&[], Vec::as_slice)),
                None => vec![blocks[piece]],
            };
            let homes = match breaks.cells(piece) {
                Some(cells) => (0..own.len()).map(|at| cells.block(at).middle()).collect(),
                // It may be broader than what is drawn of it (`outlying::carried`).
                None => vec![pieces[piece].block.middle()],
            };
            let many = own.len();
            if first + many <= MOST {
                let (falls, things) = (falls(piece), Vec::new());
                parts.push(Part { piece, first, blocks: own, homes, falls, things });
                first += many;
            }
        }
        for Outlying { host, block, things } in outlying {
            let falls = falls(*host).filter(|_| first < MOST && moves(host));
            if falls.is_some() {
                let (blocks, homes) = (vec![*block], vec![block.middle()]);
                let things = things.clone();
                parts.push(Part { piece: *host, first, blocks, homes, falls, things });
                first += 1;
            }
        }
        let until = parts.iter().filter_map(|own| own.falls).reduce(f64::max)?;
        let first_falls = parts.iter().filter_map(|own| own.falls).fold(until, f64::min);
        let begins = (first_falls - BEFORE).max(0.0).floor();
        // The room that is left goes to what stays, the largest first.
        for part in &mut parts {
            if part.falls.is_none() && breaks.cells(part.piece).is_none() {
                let own = points.get(part.piece).map_or(&[][..], Vec::as_slice);
                part.blocks = outline(&blocks[part.piece], own, BOXES.min(MOST - first + 1));
                part.homes = part.blocks.iter().map(Block::middle).collect();
                first += part.blocks.len() - 1;
            }
        }
        let mut next = 0;
        for part in &mut parts {
            part.first = next;
            next += part.blocks.len();
        }
        let (scene, middle) = (&show.site.scene, show.site.scene.whole.middle());
        let mut own = Self {
            parts,
            slabs: Vec::new(),
            begins,
            size: scene.size,
            zero: [middle[0], scene.ground, middle[2]],
            seen: Vec::new(),
            lower: Vec::new(),
        };
        if !outlying.is_empty() {
            own.seen = own.all_seen(points, breaks);
        }
        let bodies = own.made(show, (blocks, points, soft), breaks, stone);
        own.slabs = bodies.iter().map(|own| own.slab.filter(|slab| slab.wide > 0.0)).collect();
        // What stays can still sink when the last piece is let go: nothing may rest on where it was.
        let ends = |part: &Part| {
            show.flight.pieces[part.piece].way.map(|way| show.flight.ways[way].core().ends)
        };
        let sinks = own.parts.iter().filter(|part| part.falls.is_none()).filter_map(ends);
        let moves = sinks.filter(|own| own.is_finite()).fold(until, f64::max).min(begins + LONGEST);
        show.lies_until((begins + LONGEST).min(moves + SETTLES));
        let job = Job {
            bodies,
            keys: own.keys(show, moves),
            ground: 0.0,
            pull: PULL,
            seconds: LONGEST.min(show.times.last().max(moves) - begins),
            holds: [stone.bends, stone.tears, stone.shatters, stone.rubs],
        };
        Some((own, job))
    }

    /// The first second at which something falls: the film has to be there by then.
    pub fn first_falls(&self) -> f64 {
        self.parts.iter().filter_map(|own| own.falls).fold(f64::INFINITY, f64::min)
    }

    /// When that *piece* is on its own, None when it never is.
    pub fn falls(&self, piece: usize) -> Option<f64> {
        self.part(piece)?.falls
    }

    /// The picture of the film at that second of the show.
    fn picture(&self, seconds: f64) -> f64 {
        (seconds - self.begins) * FRAMES as f64
    }

    /// How many bodies there are.
    pub fn bodies(&self) -> usize {
        self.parts.iter().map(|own| own.blocks.len()).sum()
    }

    fn part(&self, piece: usize) -> Option<&Part> {
        self.parts.iter().find(|own| own.piece == piece && own.things.is_empty())
    }

    /// Where all bodies are as long as any still stands or sinks, KEYS times a second.
    fn keys(&self, show: &Apart, until: f64) -> Vec<f32> {
        let mut found = Vec::new();
        for key in 0..((until - self.begins) * KEYS as f64).ceil() as usize + 2 {
            for part in &self.parts {
                let seconds = self.begins + key as f64 / KEYS as f64;
                let pose = pose_of(show, part.piece, seconds);
                for ([x, y, z], turn) in stands(part, &pose, self.size, self.zero) {
                    found.extend([x, y, z, 0.0].into_iter().chain(turn).map(|own| own as f32));
                }
            }
        }
        found
    }

    fn made(
        &self,
        show: &Apart,
        (blocks, points, soft): (&[Block], &[Vec<Way>], &BTreeSet<usize>),
        breaks: &Breaks,
        stone: &Stone,
    ) -> Vec<Body> {
        let side = |own: &Block, axis: usize| own.high[axis] - own.low[axis];
        let volume = |own: &Block| {
            (0..3).map(|axis| side(own, axis).max(SOLID * self.size)).product::<f64>()
        };
        let all = self.parts.iter().flat_map(|part| &part.blocks);
        let most = all.map(volume).fold(0.0, f64::max);
        let mut found = Vec::new();
        for part in &self.parts {
            let is_whole = part.things.is_empty();
            let on = points.get(part.piece).filter(|_| is_whole).map_or(&[][..], Vec::as_slice);
            let is_broader = is_whole
                && breaks.cells(part.piece).is_none()
                && part.falls.is_some()
                && blocks[part.piece] != show.flight.pieces[part.piece].block;
            let whole = if is_broader { flat(&blocks[part.piece]) } else { slab(on) };
            let (piece, cells) = (part.piece, breaks.cells(part.piece).filter(|_| is_whole));
            let way = show.flight.pieces[piece].way.map(|way| &show.flight.ways[way]);
            let shatters = is_whole && way.is_some_and(|way| way.core().shatters);
            let goes = match part.falls {
                Some(_) if !is_whole => vec![(STILL, self.leans(&part.blocks[0]))],
                Some(at) => self.goes(show, part, at, shatters, &blocks[piece]),
                None => vec![(STILL, STILL); part.blocks.len()],
            };
            for (chunk, (block, (mut speed, spin))) in part.blocks.iter().zip(goes).enumerate() {
                let cracked = if shatters { stone.cracked } else { 0.0 };
                let (beside, bonds) =
                    cells.map_or(([-1; 6], 0), |cells| beside(cells, chunk, part.first, cracked));
                if shatters {
                    for (axis, value) in speed.iter_mut().enumerate() {
                        *value += BURSTS * chance(piece, chunk, axis);
                    }
                }
                let half_of = |block: &Block| {
                    std::array::from_fn(|axis| {
                        (0.5 * side(block, axis)).max(0.25 * SOLID * self.size) / self.size
                    })
                };
                let mut half: Way = half_of(block);
                let is_soft = soft.contains(&piece);
                let bonds = if is_soft { 0 } else { bonds };
                let cell = cells.map_or(half, |own| half_of(&own.block(chunk)));
                let off = minus(part.homes[chunk], block.middle()).map(|way| way / self.size);
                let free = part.falls.map(|at| at - self.begins);
                // A chunk that is flat by itself tips when nothing holds it to its wall any more.
                let own = || {
                    let is_in = |own: &&Way| {
                        (0..3).all(|at| own[at] >= block.low[at] && own[at] <= block.high[at])
                    };
                    let own = slab(&on.iter().filter(is_in).copied().collect::<Vec<_>>())?;
                    Some(Slab { wide: -own.wide, ..own })
                };
                // Of what stands beside it only the box is known: the roof of a stall is flat too.
                let own = || if is_whole { own() } else { flat(block) };
                let slab = whole.or_else(own);
                let slab = slab.map(|own| Slab { wide: own.wide / self.size, ..own });
                // The wind had filled it; what lies on the ground is as thin as cloth.
                if let Some(own) = slab.filter(|_| is_soft) {
                    let through = |axis: &usize| own.normal[*axis].abs();
                    let axis = (0..3).max_by(|a, b| through(a).total_cmp(&through(b)));
                    half[axis.unwrap_or(1)] = 0.25 * SOLID;
                }
                // A few leaves or a pot do not stay on what falls with them, only on what stands.
                let is_little = !is_whole && half.iter().all(|own| *own < LITTLE);
                let slab = if is_little { Some(LOOSE) } else { slab };
                let mass = (volume(block) / most).max(LIGHTEST);
                found.push(Body { half, cell, off, mass, free, speed, spin, beside, bonds, slab });
            }
        }
        found
    }

    /// The spin of small things that nothing holds any more: they tip outward.
    fn leans(&self, block: &Block) -> Way {
        let [x, _, z] = minus(block.middle(), self.zero);
        let tips = TIPS / x.hypot(z).max(MIDDLE * self.size);
        [tips * z, 0.0, -tips * x]
    }

    /// The speed and the spin with which each body of the *part* goes at the second *at*.
    fn goes(
        &self,
        show: &Apart,
        part: &Part,
        at: f64,
        shatters: bool,
        block: &Block,
    ) -> Vec<(Way, Way)> {
        let middle = block.middle();
        let (x, z) = (middle[0] - self.zero[0], middle[2] - self.zero[2]);
        let out = x.hypot(z);
        let tips = if shatters || out < MIDDLE * self.size { 0.0 } else { TIPS / out };
        let core = show.flight.pieces[part.piece].way.map(|way| show.flight.ways[way].core());
        let is_let_go = |own: &&Core| own.lets_go == Some(at) && own.top == Some(at);
        let lands = core.filter(is_let_go).and_then(|own| own.strikes.last()).map(|own| own.at);
        let mut found = match lands.filter(|own| *own > at) {
            Some(lands) => self.let_go(show, part, [at, lands]),
            None => self.thrown(show, part, at),
        };
        for (_, spin) in &mut found {
            *spin = [spin[0] + tips * z, spin[1], spin[2] - tips * x];
        }
        found
    }

    /// The same as the show moves it right after that second.
    fn thrown(&self, show: &Apart, part: &Part, at: f64) -> Vec<(Way, Way)> {
        let [before, after] = [at, at + LOOKS]
            .map(|at| stands(part, &pose_of(show, part.piece, at), self.size, self.zero));
        let own = |((a, turn), (b, later)): (&(Way, Turn), &(Way, Turn))| {
            let speed = std::array::from_fn(|axis| (b[axis] - a[axis]) / LOOKS);
            (speed, turned_by(*turn, *later).map(|own| own / LOOKS))
        };
        before.iter().zip(&after).map(own).collect()
    }

    /// The same of what is only let go: in the show it starts slowly (`falling::Fall`), and the
    /// bodies hold each other up besides. So each gets what brings it evenly to where the show has
    /// it land; only its weight takes it down.
    fn let_go(&self, show: &Apart, part: &Part, [at, lands]: [f64; 2]) -> Vec<(Way, Way)> {
        let [from, to] = [at, lands].map(|at| pose_of(show, part.piece, at));
        let turn = |own: &Pose| own.spin.map_or(UNTURNED, |spin| about(spin.axis, own.angle));
        let spin = turned_by(turn(&from), turn(&to)).map(|own| own / (lands - at));
        let [x, _, z] = minus(to.way, from.way).map(|own| own / self.size / (lands - at));
        let pivot = to.spin.map_or(self.zero, |own| own.pivot);
        let pivot = minus(plus(pivot, from.way), self.zero).map(|own| own / self.size);
        let own = |(place, _): &(Way, Turn)| {
            let [right, up, deep] = minus(*place, pivot);
            let [p, q, r] = spin;
            ([x + q * deep - r * up, r * right - p * deep, z + p * up - q * right], spin)
        };
        stands(part, &from, self.size, self.zero).iter().map(own).collect()
    }

    /// Where the *points* on the walls of the pieces go with their bodies.
    fn all_seen(&self, points: &[Vec<Way>], breaks: &Breaks) -> Vec<(usize, Way)> {
        let mut found = Vec::new();
        for part in self.parts.iter().filter(|part| part.things.is_empty()) {
            let cells = breaks.cells(part.piece);
            for &point in points.get(part.piece).into_iter().flatten() {
                let chunk = cells.map_or(0, |cells| cells.drawn(point));
                if let Some(block) = part.blocks.get(chunk) {
                    found.push((part.first + chunk, minus(point, block.middle())));
                }
            }
        }
        found
    }

    /// The box of a chunk is higher than most of what is seen of it, so what came to rest on some
    /// of them hangs in the air: so much lower each part ends that is small things.
    fn sinks(&self, film: &Film) -> Vec<f64> {
        let last = film.last() as f64;
        let placed = |body: usize, middle: Way| {
            let (place, turn) = film.pose(body, last);
            plus(self.place_of(place), turned(middle, turn))
        };
        let seen: Vec<Way> = self.seen.iter().map(|&(body, way)| placed(body, way)).collect();
        let of = |part: &Part| {
            if part.things.is_empty() || part.falls.is_none() {
                return 0.0;
            }
            let (place, turn) = film.pose(part.first, last);
            sinks::lower(&part.blocks[0], (self.place_of(place), turn), &seen, self.zero[1])
                .min(DEEPEST * self.size)
        };
        self.parts.iter().map(of).collect()
    }

    /// The *film* is there: from now on it says what hits what in the *show*.
    pub fn ready(&mut self, show: &mut Apart, film: &Film, recording: &Recording) {
        self.lower = self.sinks(film);
        for part in self.parts.iter().filter(|part| part.things.is_empty()) {
            let Some(falls) = part.falls else { continue };
            let strikes = self.strikes(show, film, recording, part, falls);
            if let Some(way) = show.flight.pieces[part.piece].way.filter(|_| !strikes.is_empty()) {
                show.meets(way, &strikes);
            }
        }
    }

    /// The hardest hits of that *part*.
    fn strikes(
        &self,
        show: &Apart,
        film: &Film,
        recording: &Recording,
        part: &Part,
        falls: f64,
    ) -> Vec<Landing> {
        struct Strike<'a> {
            at: f64,
            hard: f64,
            body: usize,
            block: &'a Block,
            low: bool,
            picture: usize,
        }
        let way = show.flight.pieces[part.piece].way.map(|way| &show.flight.ways[way]);
        let weight = way.map_or(0.0, |way| way.core().weight);
        let mut found = Vec::new();
        for (block, body) in part.blocks.iter().zip(part.first..) {
            for (picture, hard) in film.hits(body, HARD) {
                let at = self.begins + picture as f64 / FRAMES as f64;
                let low = self.is_low(film, body, block, at);
                if at > falls + if low { 0.0 } else { INSIDE } {
                    found.push(Strike {
                        at,
                        hard: (hard / FULL).min(1.0),
                        body,
                        block,
                        low,
                        picture,
                    });
                }
            }
        }
        found.sort_by(|a, b| b.hard.total_cmp(&a.hard));
        let mut kept: Vec<Strike<'_>> = Vec::new();
        for own in found {
            if kept.iter().all(|other| (own.at - other.at).abs() > SINCE) {
                kept.push(own);
                if kept.len() == HITS {
                    break;
                }
            }
        }
        kept.sort_by(|a, b| a.at.total_cmp(&b.at));
        let reach = if part.blocks.len() == 1 { 1.0 } else { BESIDE };
        let landing = |Strike { at, hard, body, block, low, picture }| {
            let (place, turn) = film.pose(body, self.picture(at));
            let [wide, high, deep] = block.halves(turn);
            let [x, y, z] = std::array::from_fn(|axis| place[axis] * self.size + self.zero[axis]);
            Landing {
                contact: recording.contact(picture, body).map(|(point, normal)| Contact {
                    point: self.place_of(point),
                    normal,
                    floor: self.zero[1],
                    body,
                }),
                at,
                hard: weight * (0.35 + 0.65 * hard),
                place: [x, self.zero[1].max(y - high), z],
                half: [reach * wide, reach * deep],
                dusty: if low { 1.0 } else { WITHIN },
                way: None,
            }
        };
        kept.into_iter().map(landing).collect()
    }

    /// The place in the scene that `lies` writes as *at*.
    pub fn place_of(&self, at: Way) -> Way {
        std::array::from_fn(|axis| at[axis] * self.size + self.zero[axis])
    }

    /// Where each body lies at the end, a line for each: its piece and chunk, how high
    /// over the ground its lowest corner is, its middle and half its sides, all in sizes of the
    /// scene. For whoever looks why something hangs in the air.
    pub fn lies(&self, film: &Film) -> Vec<String> {
        let mut found = Vec::new();
        for part in &self.parts {
            let falls = part.falls.map_or("stays".into(), |own| format!("falls at {own:.2} s"));
            for (chunk, block) in part.blocks.iter().enumerate() {
                let (place, turn) = film.pose(part.first + chunk, film.last() as f64);
                let high = block.halves(turn).map(|own| own / self.size);
                let half = minus(block.high, block.low).map(|own| 0.5 * own / self.size);
                let three = |own: Way| own.map(|own| format!("{own:.3}")).join(" ");
                // How steep it is, and how wide.
                let steep = match self.slabs.get(part.first + chunk).copied().flatten() {
                    Some(own) => {
                        let [x, _, z] = turned(own.normal, turn);
                        format!(", a slab stands {:.2} wide {:.3}", x.hypot(z), own.wide)
                    }
                    None => String::new(),
                };
                found.push(format!(
                    "piece {}{} chunk {chunk} {falls}: {:.3} over the ground, at {}, half {}, \
                     turn {turn:.2?}{steep}",
                    part.piece,
                    if part.things.is_empty() { "" } else { " beside it" },
                    place[1] - high[1],
                    three(place),
                    three(half),
                ));
                // Its way there, if it is still up in the air.
                if part.falls.is_some() && place[1] - high[1] > LOW {
                    let at =
                        |half: usize| film.pose(part.first + chunk, (half * FRAMES / 2) as f64);
                    let ways = (0..=2 * film.last() / FRAMES).map(|own| three(at(own).0));
                    found.push(format!(
                        "    each half second: {}",
                        ways.collect::<Vec<_>>().join(", ")
                    ));
                }
            }
        }
        found
    }

    /// Which of those that fell end upright or high up, the largest first.
    pub fn suspects(&self, film: &Film) -> Vec<Suspect> {
        let mut found = Vec::new();
        for part in self.parts.iter().filter(|part| part.falls.is_some()) {
            for (chunk, block) in part.blocks.iter().enumerate() {
                let (at, turn) = film.pose(part.first + chunk, film.last() as f64);
                let slab = self.slabs.get(part.first + chunk).copied().flatten();
                let is_steep = slab.is_some_and(|own| {
                    let [x, _, z] = turned(own.normal, turn);
                    x.hypot(z) > STEEP && own.wide > WIDE
                });
                let over = at[1] - block.halves(turn)[1] / self.size;
                if !is_steep && over <= LOW {
                    continue;
                }
                let why = if is_steep { "steep" } else { "high" };
                let beside = if part.things.is_empty() { "" } else { "_beside" };
                let sides = minus(block.high, block.low);
                found.push(Suspect {
                    name: format!("{why}_piece_{}{beside}_chunk_{chunk}", part.piece),
                    at,
                    half: 0.5 * sides.into_iter().fold(0.0, f64::max) / self.size,
                });
            }
        }
        found.sort_by(|one, two| two.half.total_cmp(&one.half));
        found
    }

    /// Whether it hits the ground, or what lies on it, at that second.
    fn is_low(&self, film: &Film, body: usize, block: &Block, at: f64) -> bool {
        let (place, turn) = film.pose(body, self.picture(at));
        place[1] * self.size - block.halves(turn)[1] < LOW * self.size
    }

    /// How far each chunk of a *piece* is from its home and its turn, at that second of the show;
    /// None while it still stands. *pose*: where the show itself has it.
    pub fn poses(
        &self,
        film: &Film,
        piece: usize,
        seconds: f64,
        pose: &Pose,
    ) -> Option<Vec<[f64; 7]>> {
        self.poses_of(self.part(piece)?, film, seconds, pose)
    }

    /// The same of what stands far from its piece: the piece, the small things and their pose.
    /// *poses*: where the show itself has the pieces.
    pub fn beside<'a>(
        &'a self,
        film: &Film,
        seconds: f64,
        poses: &[Pose],
    ) -> Vec<(usize, &'a [usize], Pose)> {
        let parts = self.parts.iter().enumerate().filter(|(_, part)| !part.things.is_empty());
        let own = |(number, part): (usize, &'a Part)| {
            let found = self.poses_of(part, film, seconds, poses.get(part.piece)?)?;
            let &[x, y, z, a, b, c, d] = found.first()?;
            let lower = self.lower.get(number).copied().unwrap_or(0.0);
            let y = y - lower * smooth((seconds - part.falls?) / SETTLES);
            let pose = Pose::turned([x, y, z], [a, b, c, d], part.homes[0]);
            Some((part.piece, part.things.as_slice(), pose))
        };
        parts.filter_map(own).collect()
    }

    fn poses_of(
        &self,
        part: &Part,
        film: &Film,
        seconds: f64,
        pose: &Pose,
    ) -> Option<Vec<[f64; 7]>> {
        let falls = part.falls.filter(|&falls| seconds > falls)?;
        let leaves =
            Leaves::new([falls - self.begins, BLENDS, FRAMES as f64], self.size, self.zero, pose);
        let bodies = part.blocks.iter().zip(&part.homes).zip(part.first..);
        let pose = |((own, home), body): ((&Block, &Way), usize)| {
            let middle = own.middle();
            let [x, y, z, turn @ ..] = leaves.pose(film, body, &middle, seconds - self.begins);
            // The film turns it about the middle of what is in it.
            let arm = minus(*home, middle);
            let [x, y, z] = plus([x, y, z], minus(turned(arm, turn), arm));
            [x, y, z, turn[0], turn[1], turn[2], turn[3]]
        };
        Some(bodies.map(pose).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rocks from a mountain come after 15 seconds: all that they break falls to the end.
    #[test]
    fn what_falls_late_comes_to_rest_too() {
        let blocks = [
            Block { low: [-4.0, 0.0, -3.0], high: [4.0, 3.0, 3.0] },
            Block { low: [-3.9, 3.0, -2.9], high: [3.9, 6.0, 2.9] },
            Block { low: [-1.0, 6.0, -0.8], high: [1.0, 6.5, 0.8] },
        ];
        let (together, none) = ([vec![0], vec![1], vec![2]], BTreeSet::new());
        let whole = Block { low: blocks[0].low, high: [4.0, 6.5, 3.0] };
        let model = crate::groups::Model {
            blocks: &blocks,
            reaches: &blocks,
            whole,
            together: &together,
            ground: &none,
            people: &none,
            size: None,
            toward: [0.0, 1.0],
            points: &[],
        };
        let volcano = Some(crate::eruption::tests::VOLCANO);
        let weapons = crate::apart::Weapons { volcano, ..Default::default() };
        let (name, stone) = (crate::pace::ERUPTS, crate::stone::PLAIN);
        let mut show = Apart::new(name, &model, &crate::manner::PLAIN, weapons, None).unwrap();
        let all = crate::breaks::Whole {
            blocks: &blocks,
            triangles: 100,
            storeys: 1,
            spared: &none,
            size: whole.diagonal(),
        };
        let breaks = Breaks::of_apart(&show, &all, &stone);
        let on: Vec<Vec<Way>> = vec![Vec::new(); blocks.len()];
        let own = Collisions::new(&mut show, (&blocks, &on, &none), &[], &none, &breaks, &stone);
        let (own, job) = own.unwrap();
        let falls = own.parts.iter().filter_map(|own| own.falls).fold(0.0, f64::max);
        assert!(falls > 10.0 && own.begins > 5.0 && own.begins < own.first_falls());
        assert!(own.begins + job.seconds > falls + SETTLES - 0.1, "{falls} {}", job.seconds);
        assert!(show.times.last() > falls + SETTLES - 0.1);
        let free = || job.bodies.iter().filter_map(|own| own.free);
        assert!(free().all(|own| own >= BEFORE && own < job.seconds - 1.0));
        let keys = job.keys_of_each() as f64 / KEYS as f64;
        assert!((falls - own.begins..job.seconds).contains(&keys), "{keys}");
    }

    #[test]
    fn a_chunk_is_as_large_as_what_is_in_it() {
        let cells = Cells::of(&Block { low: [0.0; 3], high: [8.0, 4.0, 0.2] }, 2, 3, 1.0);
        let left: Vec<Way> = (0..40).map(|at| [1.0, 0.05 * f64::from(at), 0.1]).collect();
        let found = filled(&cells, &left);
        assert!(found[0].high[1] < 2.6 && found[0].high[0] < 2.0);
        assert!(found[1].high[1] - found[1].low[1] < 0.4);
        assert_eq!(filled(&cells, &left[..9])[1], cells.block(1));
        assert_eq!(bare(&cells, &left)[..2], [false, true]);
        assert!(!bare(&cells, &left[..9]).contains(&true), "too few to tell");
    }

    #[test]
    fn nothing_lies_on_the_air_beside_what_stays() {
        // A post on a wide foot: over the foot there is nothing beside it.
        let block = Block { low: [0.0; 3], high: [3.0; 3] };
        let mut points = Vec::new();
        for own in 0..400 {
            let [a, b] = [0.754877666, 0.569840291].map(|step| f64::from(own) * step % 1.0);
            points.push([3.0 * a, 0.1, 3.0 * b]);
            points.push([1.4 + 0.2 * a, 3.0 * b, 1.5]);
        }
        let found = outline(&block, &points, BOXES);
        let is_in = |at: Way| {
            found
                .iter()
                .any(|own| (0..3).all(|axis| own.low[axis] < at[axis] && at[axis] < own.high[axis]))
        };
        assert!(found.len() <= BOXES && is_in([1.5, 2.8, 1.5]) && is_in([0.3, 0.1, 2.7]));
        assert!(!is_in([0.3, 2.8, 0.3]) && !is_in([2.7, 2.8, 2.7]));
        assert_eq!(outline(&block, &points[..20], BOXES), [block]);
    }

    #[test]
    fn chunks_hold_to_those_beside_them() {
        let wall = Block { low: [0.0; 3], high: [8.0, 4.0, 0.2] };
        let cells = Cells::of(&wall, 7, 3, 1.0); // 3 by 2
        let (found, bonds) = beside(&cells, 1, 10, 0.0);
        assert_eq!((found, bonds), ([10, -1, -1, 12, 14, -1], 0b11001));
        assert_eq!(beside(&cells, 1, 10, 1.1).1, 0);
    }
}
