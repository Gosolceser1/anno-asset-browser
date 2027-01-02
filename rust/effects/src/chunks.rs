//! Where the chunks of the walls and roofs that break are: the moving part of app/shards.py.
use std::f64::consts::TAU;

use crate::apart::Break;
use crate::cells::{Cells, by_chance};
use crate::scene::{PULL, smooth};
use crate::shape::{Block, STILL, Spin, Turn, UNTURNED, Way, about, length, minus, plus, then};
use crate::told::Numbers;

const APART: f64 = 0.16; // of its diagonal: how far the chunks go from each other in the air,
const OPENS: f64 = 0.55; // in so many seconds, more and more slowly
const TURNED: f64 = 0.55; // radians that they turn meanwhile
const CLOSES: f64 = 0.8; // seconds in which they come together in an assembly
const SPREADS: f64 = 0.2; // of its diagonal: how far they slide apart on the ground,
const SLIDES: f64 = 0.3; // in so many seconds,
const HOPS: f64 = 0.1; // and so fast they jump up, in sizes of the scene a second
const TIPS: f64 = 0.55; // seconds in which one that lies already tips over
const LEVELS: f64 = 0.25; // seconds until it no longer goes into the ground
const STANDS: f64 = 0.22; // radians that it does not lie quite flat

/// Where a piece is: its way, how faded, the angle, the axis and the pivot of its turn.
pub type Row = [f64; 11];

/// Its piece hits the ground: when, how hard and at what height, and how it is turned then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lands {
    pub at: f64,
    pub hard: f64,
    pub height: f64,
    /// None: not known, then it goes on turning with its piece.
    pub turn: Option<Turn>,
}

/// When a piece comes apart in the air, None for not; when it lands; when its chunks have closed
/// up, in an assembly.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct When {
    pub opens: Option<f64>,
    pub lands: Option<Lands>,
    pub closed: Option<f64>,
}

impl From<Break> for When {
    fn from(own: Break) -> Self {
        let lands = own.lands.map(|at| Lands {
            at,
            hard: own.hard,
            height: own.height,
            turn: Some(own.turn),
        });
        Self { opens: own.opens, lands, closed: None }
    }
}

impl When {
    pub fn closes(at: f64) -> Self {
        Self { closed: Some(at), ..Self::default() }
    }

    /// The second from which on it is in chunks, or up to which when it `closed`.
    pub fn opens_at(&self) -> Option<f64> {
        let lands = self.lands.map(|own| own.at);
        self.opens.into_iter().chain(lands).reduce(f64::min)
    }
}

/// A piece that breaks: its box and its chunks.
struct Broken {
    block: Block,
    seed: u32,
    chunks: Vec<Block>,
    when: When,
    falls: Vec<DropPath>,
}

/// All pieces of a show that break, in a scene so large (*size*).
pub struct Shards {
    size: f64,
    pieces: Vec<Broken>,
}

/// *way* after that *turn*.
pub fn turned(way: Way, turn: Turn) -> Way {
    let ([x, y, z, w], [a, b, c]) = (turn, way);
    let (p, q, r) = (2.0 * (y * c - z * b), 2.0 * (z * a - x * c), 2.0 * (x * b - y * a));
    [a + w * p + y * r - z * q, b + w * q + z * p - x * r, c + w * r + x * q - y * p]
}

fn or_one(long: f64) -> f64 {
    if long == 0.0 { 1.0 } else { long }
}

impl Broken {
    fn new(block: Block, cells: &Cells, when: When) -> Self {
        let chunks = (0..cells.many()).map(|chunk| cells.block(chunk)).collect();
        Self { block, seed: cells.seed, chunks, when, falls: Vec::new() }
    }

    fn told(numbers: &mut Numbers) -> Option<Self> {
        let block = Block { low: numbers.some()?, high: numbers.some()? };
        let (step, [seed]): (Way, _) = (numbers.some()?, numbers.some()?);
        let count = [numbers.count()?, numbers.count()?, numbers.count()?];
        count[0].checked_mul(count[1])?.checked_mul(count[2])?;
        let known = |value: f64| (!value.is_nan()).then_some(value);
        let [opens, lands, hard, height, closed] = numbers.some()?;
        let lands = known(lands).map(|at| Lands { at, hard, height, turn: None });
        let when = When { opens: known(opens), lands, closed: known(closed) };
        Some(Self::new(block, &Cells::new(block.low, step, count, seed as u32), when))
    }

    /// 0 to 1: how far the chunks are from each other in the air, None before that begins.
    fn apart(&self, now: f64) -> Option<f64> {
        if let Some(closed) = self.when.closed {
            return Some(((closed - now) / CLOSES).clamp(0.0, 1.0).powf(1.5));
        }
        self.when
            .opens
            .filter(|&opens| now > opens)
            .map(|opens| 1.0 - ((opens - now) / OPENS).exp())
    }

    /// Where that *chunk* is and how it is turned as a part of its piece; *row*: where that is, as
    /// a flight says it.
    fn held(&self, chunk: usize, row: &Row) -> (Way, Turn) {
        let [a, b, c, _, angle, d, e, f, g, h, i] = *row;
        let home = self.chunks[chunk].middle();
        let at = plus(home, [a, b, c]);
        if angle == 0.0 {
            return (at, UNTURNED);
        }
        let spin = Spin { axis: [d, e, f], pivot: [g, h, i] };
        (plus(at, spin.shift(angle, home)), about(spin.axis, angle))
    }

    /// The way and the turn of that *chunk*.
    fn pose(&self, chunk: usize, now: f64, row: &Row, size: f64) -> [f64; 7] {
        let (part, home) = (&self.chunks[chunk], self.chunks[chunk].middle());
        if let (Some(fall), Some(land)) = (self.falls.get(chunk), self.when.lands)
            && now >= land.at
        {
            let (at, [a, b, c, d]) = fall.at(part, now - land.at);
            let [x, y, z] = minus(at, home);
            return [x, y, z, a, b, c, d];
        }
        let (mut at, mut turn) = self.held(chunk, row);
        let lands = self.when.lands.filter(|lands| now > lands.at);
        // A piece that goes on turning would tip a chunk over that lies already.
        let still = lands.and_then(|lands| Some((lands.at, lands.turn?)));
        turn = still.map_or(turn, |own| own.1);
        let away = turned(minus(home, self.block.middle()), turn);
        if let Some(share) = self.apart(now) {
            let chance: Way = [3, 4, 5].map(|axis| 2.0 * by_chance(self.seed, chunk, axis) - 1.0);
            let long = or_one(length(away));
            let far = APART * self.block.diagonal() * share;
            at = std::array::from_fn(|of| at[of] + far * (away[of] / long + 0.4 * chance[of]));
            let level = or_one(length(chance));
            let share = still.and_then(|own| self.apart(own.0)).unwrap_or(share);
            let turns = TURNED * share * (chance[0] + chance[1]).abs();
            turn = then(turn, about(chance.map(|value| value / level), turns));
        }
        if let Some(lands) = lands {
            (at, turn) = self.down(chunk, now - lands.at, &lands, (at, away, turn), part, size);
        }
        let [x, y, z] = minus(at, home);
        [x, y, z, turn[0], turn[1], turn[2], turn[3]]
    }

    /// Compatibility for the old flat-array caller without sampled impact poses.
    /// Its piece has hit the ground *gone* seconds ago: it is on its own from then on. It was at
    /// that place, so far *away* from the middle, with that turn.
    fn down(
        &self,
        chunk: usize,
        gone: f64,
        lands: &Lands,
        (at, away, turn): (Way, Way, Turn),
        part: &Block,
        size: f64,
    ) -> (Way, Turn) {
        let chance = [6, 7, 8, 9].map(|axis| by_chance(self.seed, chunk, axis));
        let (pull, long, around) = (PULL * size, self.block.diagonal(), TAU * chance[0]);
        let out = [away[0] + 0.2 * long * around.cos(), away[2] + 0.2 * long * around.sin()];
        let level = or_one(out[0].hypot(out[1]));
        let slides = 1.0 - (-gone / SLIDES).exp();
        let far = SPREADS * long * (0.4 + 0.6 * lands.hard) * (0.4 + chance[1]) * slides;
        let up = HOPS * size * lands.hard * (0.3 + chance[2]);
        let high = (at[1] - lands.height).max(0.0);
        let falls = (up + (up * up + 2.0 * pull * high).sqrt()) / pull;
        let tipped = smooth(gone / TIPS.max(1.15 * falls));
        let turn = then(turn, lies_flat(part, turn, chance[3], tipped));
        let mut least = lands.height + part.halves(turn)[1];
        if at[1] < least {
            // It lay deeper before: up on the ground, not at once.
            least = at[1] + (least - at[1]) * smooth(gone / LEVELS);
        }
        let high = least.max(at[1] + (up - 0.5 * pull * gone) * gone);
        ([at[0] + far * out[0] / level, high, at[2] + far * out[1] / level], turn)
    }
}

/// The turn by which its thinnest side comes to lie on the ground, but for a little.
fn lies_flat(part: &Block, turn: Turn, chance: f64, share: f64) -> Turn {
    let sides = minus(part.high, part.low);
    let thinnest = (0..3).fold(0, |best, axis| if sides[axis] < sides[best] { axis } else { best });
    let mut thin = STILL;
    thin[thinnest] = 1.0;
    let mut way = turned(thin, turn);
    if way[1] < 0.0 {
        way = way.map(|value| -value);
    }
    let ([x, y, z], lean) = (way, STANDS * (chance - 0.3));
    let level = x.hypot(z);
    if level < 1e-6 {
        return about([1.0, 0.0, 0.0], lean * share);
    }
    // About the level line that brings that way up.
    about([-z / level, 0.0, x / level], (level.atan2(y) - lean) * share)
}

/// The viewer's CPU fallback. The full rigid-body film takes precedence when available.
/// Sample from release time, so scrubbing has no hidden integration state.
struct DropPath {
    start: Way,
    turn: Turn,
    velocity: Way,
    spin: Way,
    gravity: f64,
    floor: f64,
    rubs: f64,
    hit: f64,
}

impl DropPath {
    fn falling(&self, t: f64) -> (Way, Turn) {
        let mut point = plus(self.start, self.velocity.map(|v| v * t));
        point[1] -= 0.5 * self.gravity * t * t;
        let speed = length(self.spin);
        let turn = if speed > 0.0 {
            then(self.turn, about(self.spin.map(|w| w / speed), speed * t))
        } else {
            self.turn
        };
        (point, turn)
    }

    /// Find the first crossing of the rotating box's lowest point. The centre reaching
    /// the plane bounds the search. Only sampled when the piece breaks, never during playback.
    fn contact(&self, block: &Block) -> f64 {
        let gap = |t| {
            let (at, q) = self.falling(t);
            at[1] - self.floor - block.halves(q)[1]
        };
        if gap(0.0) <= 0.0 {
            return 0.0;
        }
        let v = self.velocity[1];
        let end =
            (v + (v * v + 2.0 * self.gravity * (self.start[1] - self.floor)).sqrt()) / self.gravity;
        let count = (end * crate::rigid_bodies::FRAMES as f64)
            .ceil()
            .clamp(1.0, 16.0 * crate::rigid_bodies::FRAMES as f64) as usize;
        let mut from = 0.0;
        for i in 1..=count {
            let mut to = end * i as f64 / count as f64;
            if gap(to) <= 0.0 {
                for _ in 0..24 {
                    let mid = 0.5 * (from + to);
                    if gap(mid) > 0.0 {
                        from = mid;
                    } else {
                        to = mid;
                    }
                }
                return to;
            }
            from = to;
        }
        end
    }

    fn at(&self, block: &Block, t: f64) -> (Way, Turn) {
        let (mut at, hit) = self.falling(t.min(self.hit));
        if t < self.hit {
            at[1] = at[1].max(self.floor + block.halves(hit)[1]);
            return (at, hit);
        }
        let elapsed = t - self.hit;
        let [x, y, z] = self.velocity;
        let speed = x.hypot(z);
        // Kinetic friction removes horizontal motion without ever reversing it.
        let slide = elapsed.min(speed / (self.gravity * self.rubs));
        let travel = slide * (1.0 - 0.5 * self.gravity * self.rubs * slide / or_one(speed));
        at[0] += x * travel;
        at[2] += z * travel;
        // The same restitution as the viewer's GPU drop. Stop once even the first
        // two small arcs end, no endless low-energy bouncing.
        let mut lift = 0.0;
        let mut up = (self.gravity * self.hit - y).max(0.0);
        let mut left = elapsed;
        for _ in 0..2 {
            up *= 0.2;
            let duration = 2.0 * up / self.gravity;
            if left < duration {
                lift = left * (up - 0.5 * self.gravity * left);
                break;
            }
            left -= duration;
        }
        let fall = (block.diagonal() / self.gravity).sqrt();
        let turn = settle(block, hit, smooth(elapsed / or_one(fall)));
        // Some boxes already overlap at release. Lift only this inherited overlap
        // continuously rather than jumping the chunk to a different height.
        let overlap = (self.floor + block.halves(hit)[1] - at[1]).max(0.0);
        at[1] =
            self.floor + block.halves(turn)[1] + lift - overlap * (1.0 - smooth(elapsed / LEVELS));
        (at, turn)
    }
}

/// Lower the centre to the face above its projected centre of mass. In local space
/// a vertical ray through the centre reaches the face maximizing |up[i]| / side[i].
/// Rotating that face toward horizontal cannot increase support height. An upright
/// piece standing squarely on its end therefore stays upright.
fn settle(block: &Block, turn: Turn, share: f64) -> Turn {
    let sides = minus(block.high, block.low);
    let up = turned([0.0, 1.0, 0.0], [-turn[0], -turn[1], -turn[2], turn[3]]);
    let score = |i: usize| up[i].abs() / or_one(sides[i]);
    let axis = (0..3).fold(0, |best, i| if score(i) > score(best) { i } else { best });
    let mut direction = STILL;
    direction[axis] = up[axis].signum();
    let [x, y, z] = turned(direction, turn);
    let norm = x.hypot(z);
    if norm < 1e-12 {
        return turn;
    }
    then(turn, about([-z / norm, 0.0, x / norm], norm.atan2(y) * share))
}

impl Shards {
    pub(crate) fn release(&mut self, number: usize, before: Row, hit: Row, dt: f64, rubs: f64) {
        let own = &mut self.pieces[number];
        let Some(land) = own.when.lands else { return };
        let gravity = PULL * self.size;
        if gravity <= 0.0 || rubs <= 0.0 {
            return;
        }
        own.falls = own
            .chunks
            .iter()
            .enumerate()
            .map(|(chunk, block)| {
                let pose = |now, row| {
                    let [x, y, z, a, b, c, d] = own.pose(chunk, now, row, self.size);
                    (plus(block.middle(), [x, y, z]), [a, b, c, d])
                };
                let (previous, rotation) = pose(land.at - dt, &before);
                let (start, turn) = pose(land.at, &hit);
                let velocity = minus(start, previous).map(|v| v / dt);
                let spin = crate::collisions::turned_by(rotation, turn).map(|w| w / dt);
                let mut path = DropPath {
                    start,
                    turn,
                    velocity,
                    spin,
                    gravity,
                    floor: land.height,
                    rubs,
                    hit: 0.0,
                };
                path.hit = path.contact(block);
                path
            })
            .collect();
    }

    /// *pieces*: the box, the cells and the moments of each that breaks.
    pub fn new<'a>(size: f64, pieces: impl Iterator<Item = (Block, &'a Cells, When)>) -> Self {
        let own = |(block, cells, when)| Broken::new(block, cells, when);
        Self { size, pieces: pieces.map(own).collect() }
    }

    pub fn told(data: &[f64]) -> Option<Self> {
        let mut numbers = Numbers::new(data);
        let ([size], many) = (numbers.some()?, numbers.count()?);
        let pieces = (0..many).map(|_| Broken::told(&mut numbers)).collect::<Option<Vec<_>>>()?;
        numbers.is_empty().then_some(Self { size, pieces })
    }

    /// The same for the chunks of the piece *number* as long as they hold together.
    pub fn held(&self, number: usize, row: &Row) -> Vec<[f64; 7]> {
        let own = &self.pieces[number];
        let one = |chunk: usize| {
            let (at, turn) = own.held(chunk, row);
            let [x, y, z] = minus(at, own.chunks[chunk].middle());
            [x, y, z, turn[0], turn[1], turn[2], turn[3]]
        };
        (0..own.chunks.len()).map(one).collect()
    }

    /// The way and the turn of each chunk of all pieces, one after the other, at the second *now*
    /// of the show; *rows*: where each of the pieces is.
    pub fn at(&self, now: f64, rows: &[Row], found: &mut [[f64; 7]]) -> Option<()> {
        let many: usize = self.pieces.iter().map(|piece| piece.chunks.len()).sum();
        if rows.len() != self.pieces.len() || found.len() != many {
            return None;
        }
        let mut found = found.iter_mut();
        for (piece, row) in self.pieces.iter().zip(rows) {
            for (chunk, own) in (0..piece.chunks.len()).zip(&mut found) {
                *own = piece.pose(chunk, now, row, self.size);
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: f64 = f64::NAN;

    #[test]
    fn the_carrier_cannot_drag_the_fallen_chunks_along() {
        let block = Block { low: [0.0; 3], high: [1.0, 3.0, 1.0] };
        let cells = Cells::new(block.low, [1.0; 3], [1, 3, 1], 0);
        let lands = Lands { at: 1.0, hard: 1.0, height: 0.0, turn: Some(UNTURNED) };
        let when = When { lands: Some(lands), ..When::default() };
        for stone in [crate::stone::OF_117, crate::stone::OF_1800] {
            let mut shards = Shards::new(10.0, std::iter::once((block, &cells, when)));
            let dt = 1.0 / crate::rigid_bodies::FRAMES as f64;
            let mut before = [0.0; 11];
            before[0] = -dt;
            before[1] = 2.0 * dt;
            let hit = [0.0; 11];
            shards.release(0, before, hit, dt, stone.rubs);
            let mut later = hit;
            later[0] = 300.0;
            later[1] = -8.0;
            let poses = |t, row| {
                let mut out = [[0.0; 7]; 3];
                shards.at(t, &[row], &mut out).unwrap();
                out
            };
            assert_eq!(poses(1.0, hit), [[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]; 3]);
            let first = poses(1.04, later);
            assert!(first[0][1] > 0.0 && first[2][1] < 0.0);
            let rest = poses(3.0, later);
            for (n, pose) in rest.iter().enumerate() {
                assert!((pose[1] + n as f64).abs() < 1e-8);
                assert!((0.0..1.0).contains(&pose[0]));
            }
            assert!(rest[2][0] > rest[0][0]);
            assert_eq!(rest, poses(10.0, hit));
            assert_eq!(first, poses(1.04, hit));
        }
    }

    #[test]
    fn a_falling_beam_has_continuous_contact_and_keeps_its_support() {
        let block = Block { low: [-0.2, -2.0, -0.1], high: [0.2, 2.0, 0.1] };
        for spin in [STILL, [0.0, 0.0, 1.4], [1.2, 0.4, -2.0]] {
            let mut path = DropPath {
                start: [0.0, 3.0, 0.0],
                turn: UNTURNED,
                velocity: [0.0, -1.0, 0.0],
                spin,
                gravity: 9.5,
                floor: 0.0,
                rubs: 0.5,
                hit: 0.0,
            };
            path.hit = path.contact(&block);
            let (a, p) = path.at(&block, path.hit - 1e-8);
            let (b, q) = path.at(&block, path.hit + 1e-8);
            assert!(length(minus(a, b)) < 1e-6);
            assert!(length(crate::collisions::turned_by(p, q)) < 1e-6);
            let mut support = block.halves(q)[1];
            for i in 0..=500 {
                let (at, turn) = path.at(&block, i as f64 / 100.0);
                let height = block.halves(turn)[1];
                assert!(at[1] >= height - 1e-7);
                if i as f64 / 100.0 > path.hit {
                    assert!(height <= support + 1e-7);
                    support = height;
                }
            }
            let (at, turn) = path.at(&block, 5.0);
            assert_eq!((at, turn), path.at(&block, 30.0));
            assert!((at[1] - block.halves(turn)[1]).abs() < 1e-9);
            if spin == STILL {
                assert_eq!(turn, UNTURNED);
                let speed = 1.0 + path.gravity * path.hit;
                let apex = path.hit + 0.2 * speed / path.gravity;
                let height = path.at(&block, apex).0[1] - at[1];
                assert!((2.0 * path.gravity * height / speed.powi(2) - 0.04).abs() < 1e-7);
            } else {
                assert_ne!(turn, UNTURNED);
            }
        }
    }

    #[test]
    fn the_chunks_of_what_has_arrived_are_all_in_their_places() {
        let mut told = vec![10.0, 1.0, 0.0, 0.0, 0.0, 4.0, 3.0, 1.0, 2.0, 1.5, 1.0, 7.0];
        told.extend([2.0, 2.0, 1.0, NONE, NONE, 0.0, 0.0, 5.0]);
        let shards = Shards::told(&told).unwrap();
        let mut found = [[9.0; 7]; 4];
        shards.at(5.0, &[[0.0; 11]], &mut found).unwrap();
        for own in found {
            assert!(
                own.iter()
                    .zip([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0])
                    .all(|(a, b)| (a - b).abs() < 1e-12)
            );
        }
        shards.at(4.5, &[[0.0; 11]], &mut found).unwrap();
        assert!(found[0][0] != found[1][0]);
    }
}
