//! The ragged chunks of a wall or a roof that breaks: a grid of a few cells over its box, with a
//! seed in each that chance has moved. A point belongs to the nearest seed: app/shards.py. The
//! card draws a broken piece once for each chunk and leaves out what is not of it (`other_chunk`
//! in rust/render/shaders/scene.frag, which has JITTER and `by_chance` as well).
use crate::shape::{Block, Way};

const JITTER: f64 = 0.34; // of a cell: so far a seed is off its middle
const THINNEST: f64 = 1e-6;

/// The grid of a broken piece: its *low* corner, the *step* and the *count* of the cells to x, y
/// and z, and the *seed* of its chances.
#[derive(Clone, Debug, PartialEq)]
pub struct Cells {
    pub low: Way,
    pub step: Way,
    pub count: [usize; 3],
    pub seed: u32,
    /// The place of each chunk's own seed, in cells.
    seeds: Vec<Way>,
}

/// 0 to 1, the same as on the graphics card.
pub fn by_chance(seed: u32, chunk: usize, axis: u32) -> f64 {
    let n = seed
        .wrapping_mul(1973)
        .wrapping_add((chunk as u32).wrapping_mul(9277))
        .wrapping_add(axis * 26699 + 1);
    let n = (n << 13) ^ n;
    let square = n.wrapping_mul(n).wrapping_mul(15731).wrapping_add(789_221);
    let n = n.wrapping_mul(square).wrapping_add(1_376_312_589);
    f64::from((n >> 8) & 0xffff) / 65535.0
}

/// The first of the three that is the largest.
fn largest(values: Way) -> usize {
    (1..3).fold(0, |best, axis| if values[axis] > values[best] { axis } else { best })
}

impl Cells {
    /// Those into which *block* breaks, *most* at most: the longest side is divided first.
    /// *slim*: how many times as long as wide they are, along its longest side.
    pub fn of(block: &Block, most: usize, seed: u32, slim: f64) -> Self {
        let sides: Way =
            std::array::from_fn(|axis| (block.high[axis] - block.low[axis]).max(THINNEST));
        let mut long = sides;
        long[largest(sides)] /= slim;
        let mut count = [1; 3];
        loop {
            let axis = largest(std::array::from_fn(|axis| long[axis] / count[axis] as f64));
            let mut more = count;
            more[axis] += 1;
            if more.iter().product::<usize>() > most {
                break;
            }
            count = more;
        }
        let step = std::array::from_fn(|axis| sides[axis] / count[axis] as f64);
        Self::new(block.low, step, count, seed)
    }

    pub fn new(low: Way, step: Way, count: [usize; 3], seed: u32) -> Self {
        let mut own = Self { low, step, count, seed, seeds: Vec::new() };
        own.seeds = (0..own.many()).map(|chunk| own.place(chunk)).collect();
        own
    }

    /// How many chunks.
    pub fn many(&self) -> usize {
        self.count.iter().product()
    }

    /// The place in the grid of that *chunk*.
    pub fn corner(&self, chunk: usize) -> [usize; 3] {
        let [wide, high, _] = self.count;
        [chunk % wide, chunk / wide % high, chunk / (wide * high)]
    }

    pub fn block(&self, chunk: usize) -> Block {
        let corner = self.corner(chunk);
        let low =
            std::array::from_fn(|axis| self.low[axis] + self.step[axis] * corner[axis] as f64);
        Block { low, high: std::array::from_fn(|axis| low[axis] + self.step[axis]) }
    }

    fn place(&self, chunk: usize) -> Way {
        let corner = self.corner(chunk);
        std::array::from_fn(|axis| {
            let off = (2.0 * by_chance(self.seed, chunk, axis as u32) - 1.0) * JITTER;
            corner[axis] as f64 + 0.5 + if self.count[axis] > 1 { off } else { 0.0 }
        })
    }

    /// The chunk that *point* belongs to, but for the ragged edge.
    pub fn nearest(&self, point: Way) -> usize {
        self.of_place(self.place_of(point))
    }

    /// The chunk that *point* is drawn with, with the ragged edge that `other_chunk` gives it.
    pub fn drawn(&self, point: Way) -> usize {
        let at = self.place_of(point);
        let p = at.map(|own| 9.0 * own);
        self.of_place(std::array::from_fn(|axis| {
            let (next, last) = (p[(axis + 1) % 3], p[(axis + 2) % 3]);
            let wide = 0.075 * (1.7 * next + 2.0 * (1.1 * last).sin()).sin();
            at[axis] + wide + 0.03 * (6.1 * last + 4.3 * next).sin()
        }))
    }

    /// In cells from the low corner.
    fn place_of(&self, point: Way) -> Way {
        std::array::from_fn(|axis| (point[axis] - self.low[axis]) / self.step[axis])
    }

    fn of_place(&self, at: Way) -> usize {
        let far = |seed: &Way| at.iter().zip(seed).map(|(a, b)| (a - b) * (a - b)).sum::<f64>();
        let mut best = (0, f64::INFINITY);
        for (chunk, seed) in self.seeds.iter().enumerate() {
            let own = far(seed);
            if own < best.1 {
                best = (chunk, own);
            }
        }
        best.0
    }

    /// The row that tells the card where the cells are, and how far cracks run over them: 0 to 1.
    pub fn row(&self, cracked: f64) -> [f32; 8] {
        let ([x, y, z], [a, b, c]) = (self.low, self.step);
        let [wide, high, deep] = self.count;
        let cracked = (255.0 * cracked.clamp(0.0, 1.0)).round();
        let count = (wide + 16 * high + 256 * deep) as f64 + 4096.0 * cracked;
        [x, y, z, f64::from(self.seed), a, b, c, count].map(|value| value as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WALL: Block = Block { low: [0.0; 3], high: [8.0, 4.0, 0.2] };

    #[test]
    fn a_wall_breaks_along_its_long_sides_only() {
        let cells = Cells::of(&WALL, 7, 3, 1.0);
        assert_eq!((cells.count, cells.many()), ([3, 2, 1], 6));
        let last = cells.block(5);
        assert!(last.high.iter().zip(WALL.high).all(|(a, b)| (a - b).abs() < 1e-12));
    }

    #[test]
    fn the_middle_of_a_seed_belongs_to_its_chunk() {
        let cells = Cells::of(&WALL, 7, 3, 1.0);
        for chunk in 0..cells.many() {
            let seed = cells.place(chunk);
            let at = std::array::from_fn(|axis| cells.low[axis] + seed[axis] * cells.step[axis]);
            assert_eq!(cells.nearest(at), chunk);
        }
    }
}
