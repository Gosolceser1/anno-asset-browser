//! A building that is taken away in the build mode, while all others stay. OURS, APPROXIMATE:
//! both games have a look of their own for it (job 213: GhostCollapse in ghost.fx). It gives way
//! under its own weight while cracks run over it, breaks, comes down from the bottom to the top and
//! is gone in the ground; its paving goes last, with what of it was under the ground.
use std::collections::BTreeSet;

use crate::breaks::{Breaks, Broken, Whole};
use crate::cells::by_chance;
use crate::chunks::{Shards, When};
use crate::dust::around;
use crate::ruins::{Chunk, InChunks, Ruins};
use crate::scene::smooth;
use crate::shape::{Block, HOME, Pose, STILL, Spin, Way, about, minus};
use crate::stone::Stone;

/// Seconds in which it gives way, and how much of its height it sinks then.
const GIVES: f64 = 0.24;
const SINKS: f64 = 0.05;
/// A fall takes that long, and longer by the root of its height: what is large looks slow.
const FALLS: f64 = 0.4;
const BY_HEIGHT: f64 = 0.12;
/// What is at the top begins to fall when so much of that is over: any more, and it hangs in the air
/// over what broke away under it.
const LATER: f64 = 0.08;
/// Radians that a chunk tips at the most, and how far it drifts outwards, of its height.
const TIPS: f64 = 0.7;
const DRIFTS: f64 = 0.10;
/// Seconds in which the paving goes, and what is left of anything.
const GOES: f64 = 0.3;
/// It hits the ground hardest when so much of the fall is over.
const LANDS: f64 = 0.8;
/// Radians: a turn that nobody sees. Without one a small thing turns with its piece.
const UNSEEN: f64 = 1e-9;

/// A small thing: its number, the piece that it goes with, and its box.
#[derive(Clone, Copy, Debug)]
pub struct Small {
    pub number: usize,
    pub host: usize,
    pub block: Block,
    pub is_somebody: bool,
}

/// What of a scene goes.
pub struct Taken<'a> {
    /// Of all pieces of the scene.
    pub blocks: &'a [Block],
    /// Those of the building.
    pub pieces: &'a [usize],
    pub ground: &'a BTreeSet<usize>,
    /// Somebody, and cloth: they do not break.
    pub spared: &'a BTreeSet<usize>,
    /// All small things of the building, and those of others that are on its pieces.
    pub own: &'a [Small],
    pub others: &'a [Small],
    /// How high the ground is there.
    pub level: f64,
    /// `breaks::Whole`, of the scene.
    pub triangles: usize,
    pub storeys: usize,
}

/// OURS: what is lower than this share of the building lies still and goes last, as its paving.
const LOW: f64 = 0.1;

struct Falls {
    piece: usize,
    block: Block,
    /// The boxes of its chunks; None: it stays whole.
    chunks: Vec<Block>,
}

pub struct Razed {
    began: f64,
    level: f64,
    /// Of the building, without its ground.
    room: Block,
    falls: Vec<Falls>,
    paving: Vec<usize>,
    own: Vec<Small>,
    others: Vec<Small>,
}

/// No ruins yet.
pub fn nothing() -> Ruins {
    Ruins::new(Breaks { pieces: Vec::new(), shards: Shards::new(1.0, std::iter::empty()) })
}

impl Razed {
    /// It begins at the second *began*; how it breaks is put into *ruins*. None: there is nothing.
    pub fn new(taken: &Taken, stone: &Stone, began: f64, ruins: &mut Ruins) -> Option<Self> {
        let up = |own: usize| taken.blocks[own].high[1] - taken.level;
        let is_ground = |own: &usize| taken.ground.contains(own);
        let above = taken.pieces.iter().filter(|own| !is_ground(own));
        let highest = above.map(|&own| up(own)).fold(0.0, f64::max);
        // A step in the paving makes no wall of it: it would sink out of sight at once.
        let (paving, high): (Vec<_>, Vec<_>) = taken
            .pieces
            .iter()
            .copied()
            .partition(|own| is_ground(own) || up(*own) < LOW * highest);
        let blocks: Vec<Block> = high.iter().map(|&own| taken.blocks[own]).collect();
        let small: Vec<Block> = taken.own.iter().map(|own| own.block).collect();
        let paved: Vec<Block> = paving.iter().map(|&own| taken.blocks[own]).collect();
        let room = around(&blocks).or_else(|| around(&small)).or_else(|| around(&paved))?;
        let spared = (0..high.len()).filter(|&own| taken.spared.contains(&high[own])).collect();
        let whole = Whole {
            blocks: &blocks,
            triangles: taken.triangles,
            storeys: taken.storeys,
            spared: &spared,
            size: room.diagonal(),
        };
        let found = Breaks::new(&whole, stone, |_| false, |_| Some(When::default()));
        let mut falls: Vec<Falls> = high
            .iter()
            .zip(&blocks)
            .map(|(&piece, &block)| Falls { piece, block, chunks: Vec::new() })
            .collect();
        for own in found.pieces {
            let chunks = (0..own.cells.many()).map(|chunk| own.cells.block(chunk)).collect();
            falls[own.piece].chunks = chunks;
            ruins.breaks.pieces.push(Broken { piece: high[own.piece], ..own });
        }
        let (own, others) = (taken.own.to_vec(), taken.others.to_vec());
        Some(Self { began, level: taken.level, room, falls, paving, own, others })
    }

    fn high(&self) -> f64 {
        (self.room.high[1] - self.level).max(0.0)
    }

    /// Seconds that something takes from the top to the ground.
    fn takes(&self) -> f64 {
        FALLS + BY_HEIGHT * self.high().sqrt()
    }

    /// The second at which the most of it hits the ground.
    pub fn lands(&self) -> f64 {
        self.began + GIVES + LANDS * self.takes()
    }

    /// The second at which it breaks.
    pub fn breaks(&self) -> f64 {
        self.began + GIVES
    }

    /// The second at which nothing is left of it.
    pub fn ends(&self) -> f64 {
        self.began + GIVES + (1.0 + LATER) * self.takes() + GOES
    }

    pub fn room(&self) -> Block {
        self.room
    }

    /// How far it has given way, so many seconds after it began.
    fn sunk(&self, gone: f64) -> f64 {
        let share = (gone / GIVES).clamp(0.0, 1.0);
        SINKS * self.high() * share * share
    }

    /// Where a *block* of it is that falls by itself; *chance*: which one it is.
    fn fallen(&self, block: &Block, gone: f64, chance: (u32, usize)) -> Pose {
        let (takes, high) = (self.takes(), self.high().max(1e-6));
        let ([x, y, z], [cx, _, cz]) = (block.middle(), self.room.middle());
        let up = ((y - self.level) / high).clamp(0.0, 1.0);
        let since = (gone - GIVES - LATER * takes * up).max(0.0) / takes;
        // All of it is under the ground then, however it has turned.
        let deep = (block.high[1] - self.level).max(0.0) + 0.5 * block.diagonal();
        let down = ((high + 0.5 * block.diagonal()) * since * since).min(deep);
        let by = |axis| 2.0 * by_chance(chance.0, chance.1, axis) - 1.0;
        let (mut out, far) = ([x - cx, z - cz], (x - cx).hypot(z - cz));
        out = if far > 1e-3 { out.map(|own| own / far) } else { [by(0), by(1)] };
        let (share, tips) = (since.min(1.0), TIPS * (0.6 + 0.4 * by(2)));
        let drift = DRIFTS * (y - self.level).max(0.0) * share;
        let way = [out[0] * drift, -self.sunk(gone) - down, out[1] * drift];
        let angle = tips * share * share;
        let spin = Spin { axis: [out[1], 0.0, -out[0]], pivot: block.middle() };
        Pose { way, angle, faded: 0.0, spin: (angle != 0.0).then_some(spin) }
    }

    /// Put where all of it is at the second *now* into *poses* and *ruins*, which have nothing of
    /// it yet.
    pub fn at(&self, now: f64, poses: &mut [Pose], ruins: &mut Ruins) {
        let (gone, is_over) = ((now - self.began).max(0.0), now >= self.ends());
        // A small thing is never less faded than its piece.
        let carries = |piece: usize| self.others.iter().any(|own| own.host == piece);
        for (number, own) in self.falls.iter().enumerate() {
            if is_over && !carries(own.piece) {
                poses[own.piece] = Pose { faded: 1.0, ..HOME };
            } else if own.chunks.is_empty() {
                poses[own.piece] = self.fallen(&own.block, gone, (own.piece as u32, number));
            } else {
                let of = |(chunk, block): (usize, &Block)| -> Chunk {
                    let pose = self.fallen(block, gone, (own.piece as u32, chunk));
                    let spin = pose.spin.unwrap_or(Spin { axis: [0.0, 1.0, 0.0], pivot: STILL });
                    let ([x, y, z], [a, b, c, d]) = (pose.way, about(spin.axis, pose.angle));
                    let [e, f, g] = block.middle();
                    [x, y, z, a, b, c, d, e, f, g]
                };
                let chunks = own.chunks.iter().enumerate().map(of).collect();
                let cracked = if gone < GIVES { smooth(gone / GIVES).max(0.005) } else { 0.0 };
                ruins.now.push(InChunks { piece: own.piece, chunks, cracked });
            }
        }
        let paved = ((now - self.ends() + GOES) / GOES).clamp(0.0, 1.0);
        for &piece in self.paving.iter().filter(|&&own| !carries(own)) {
            poses[piece] = Pose { faded: paved, ..HOME };
        }
        let falling = self.falls.iter().map(|own| own.piece);
        let all = falling.chain(self.paving.iter().copied());
        ruins.leaves.extend(all.map(|own| (own as u32, paved)));
        // Nobody leaves the feet behind.
        let faded = |own: &Small| if own.is_somebody { 1.0 } else { paved };
        ruins.leaves.extend(self.own.iter().map(|own| (own.number as u32, faded(own))));
        let falls = |piece: usize| self.falls.iter().any(|own| own.piece == piece);
        for own in &self.own {
            let pose = if own.is_somebody {
                // They are away before it breaks.
                let faded = (gone / GIVES).min(1.0);
                Pose { way: [0.0, -self.sunk(gone), 0.0], faded, ..HOME }
            } else if falls(own.host) {
                continue; // it goes with its piece or chunk
            } else {
                let faded = f64::from(is_over);
                Pose { faded, ..self.fallen(&own.block, gone, (own.number as u32, 0)) }
            };
            ruins.beside.push((own.number, beside(pose, poses[own.host].way)));
        }
        // What is of a neighbour stays where it is.
        let others = self.others.iter();
        ruins.beside.extend(others.map(|own| (own.number, beside(HOME, poses[own.host].way))));
    }
}

/// The *pose* of a small thing whose piece went that *way*.
fn beside(pose: Pose, way: Way) -> Pose {
    let spin = pose.spin.or(Some(Spin { axis: [0.0, 1.0, 0.0], pivot: STILL }));
    let angle = if pose.angle == 0.0 { UNSEEN } else { pose.angle };
    Pose { way: minus(pose.way, way), angle, spin, ..pose }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn block(low: Way, high: Way) -> Block {
        Block { low, high }
    }

    fn small(number: usize, host: usize, is_somebody: bool) -> Small {
        Small { number, host, block: block([1.0, 0.0, 1.0], [1.2, 0.3, 1.2]), is_somebody }
    }

    /// Paving, a house, a slim mast that stays whole, and the house of a neighbour.
    fn house(at: f64, others: &[Small]) -> (Vec<Pose>, Ruins, Razed) {
        let blocks = [
            block([-3.0, 0.0, -3.0], [3.0, 0.05, 3.0]),
            block([-2.0, 0.0, -2.0], [2.0, 5.0, 2.0]),
            block([2.1, 0.0, 0.0], [2.2, 0.6, 0.1]),
            block([5.0, 0.0, -2.0], [9.0, 5.0, 2.0]),
        ];
        let own = [small(4, 1, true), small(5, 3, false)];
        let taken = Taken {
            blocks: &blocks,
            pieces: &[0, 1, 2],
            ground: &BTreeSet::from([0]),
            spared: &BTreeSet::new(),
            own: &own,
            others,
            level: 0.0,
            triangles: 1000,
            storeys: 1,
        };
        let mut ruins = nothing();
        let razed = Razed::new(&taken, &crate::stone::PLAIN, 10.0, &mut ruins).unwrap();
        let mut poses = vec![HOME; 4];
        razed.at(at, &mut poses, &mut ruins);
        (poses, ruins, razed)
    }

    #[test]
    fn it_gives_way_breaks_and_is_gone() {
        let (poses, ruins, razed) = house(10.1, &[]);
        assert!(ruins.now.len() == 1 && ruins.now[0].piece == 1 && ruins.now[0].cracked > 0.0);
        let under = [(0, 0.0), (1, 0.0), (2, 0.0), (4, 1.0), (5, 0.0)];
        assert_eq!(ruins.leaves, BTreeMap::from(under), "what is under the ground is there still");
        let sunk = ruins.now[0].chunks[0][1];
        assert!(sunk < 0.0 && ruins.now[0].chunks.iter().all(|own| own[1] == sunk), "in one");
        assert!(poses[2].way[1] == sunk && poses[0] == HOME);
        assert!(razed.breaks() < razed.lands() && razed.lands() < razed.ends());
        // In the middle of the fall the lower chunks are ahead of the upper ones.
        let (_, ruins, _) = house(razed.breaks() + 0.3, &[]);
        let own = &ruins.now[0].chunks;
        let ends = |up: bool| {
            let far = |a: &&Chunk, b: &&Chunk| a[8].total_cmp(&b[8]);
            if up { own.iter().max_by(far) } else { own.iter().min_by(far) }.unwrap()
        };
        assert!(ruins.now[0].cracked == 0.0 && ends(false)[1] < ends(true)[1]);
        let (poses, ruins, _) = house(razed.ends(), &[]);
        assert!(ruins.leaves.values().all(|faded| *faded == 1.0), "no foundation of it stays");
        assert!(ruins.now.is_empty() && poses[..3].iter().all(|own| own.faded == 1.0));
        assert_eq!(poses[3], HOME, "the neighbour");
    }

    #[test]
    fn all_of_it_is_in_the_ground_before_it_is_left_out() {
        let ends = house(10.0, &[]).2.ends();
        let (poses, ruins, razed) = house(ends - 1e-6, &[]);
        for (own, fell) in ruins.now[0].chunks.iter().zip(&razed.falls[0].chunks) {
            assert!(own[1] + fell.middle()[1] + 0.5 * fell.diagonal() <= 1e-9, "{own:?}");
        }
        assert!(poses[2].way[1] + 0.6 < 0.0 && poses[0].faded > 0.99);
    }

    #[test]
    fn what_is_of_the_neighbour_stays_and_what_lay_there_goes() {
        let ends = house(10.0, &[]).2.ends();
        // A neighbour's thing that goes with the mast, and one on the paving.
        let (poses, ruins, _) = house(ends, &[small(6, 2, false), small(7, 0, false)]);
        let of = |number| ruins.beside.iter().find(|own| own.0 == number).unwrap().1;
        assert!(poses[2].faded == 0.0 && poses[0].faded == 0.0, "or theirs would go, too");
        let there: Way = std::array::from_fn(|axis| poses[2].way[axis] + of(6).way[axis]);
        assert!(there == STILL && of(6).faded == 0.0 && of(7).way == STILL);
        assert!(of(4).faded == 1.0, "somebody of the house");
        assert!(of(5).faded == 1.0 && of(5).way[1] < -0.3, "its thing beside the neighbour");
    }
}
