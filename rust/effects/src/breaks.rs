//! Which pieces of a model break in a show, and into what: app/shards.py, Shards.
use std::collections::BTreeSet;

use crate::apart::Apart;
use crate::cells::Cells;
use crate::chunks::{Shards, When};
use crate::dust::around;
use crate::shape::{Block, Way};
use crate::stone::Stone;
use crate::together::Together;

const LARGE: f64 = 0.13; // of the model's diagonal: what is smaller stays whole
const MOST_PIECES: usize = 26; // break, the largest
const LEAST_CHUNKS: usize = 3; // of one piece: with fewer it would be cut, not broken
const DRAWN: f64 = 6e6; // triangles a picture may have for it

/// What of a model counts for that.
pub struct Whole<'a> {
    /// Of each piece and storey.
    pub blocks: &'a [Block],
    pub triangles: usize,
    /// Into how many storeys the tallest of its pieces is cut, 1 without any.
    pub storeys: usize,
    /// Those that stay whole: somebody, and cloth.
    pub spared: &'a BTreeSet<usize>,
    /// How large the motions of the show are.
    pub size: f64,
}

/// A piece that breaks.
pub struct Broken {
    pub piece: usize,
    pub cells: Cells,
    pub when: When,
    /// The seconds in which cracks run over it, until it breaks.
    pub cracks: Option<[f64; 2]>,
}

pub struct Breaks {
    /// The largest first.
    pub pieces: Vec<Broken>,
    /// Where their chunks are, but for those that hit something in the film.
    pub shards: Shards,
}

const ALIKE: f64 = 1e9; // so finely sizes differ: of two that are the same but for how they stand
// the last digit would choose

/// *numbers*, the piece with the largest of the *blocks* first, of equal ones the first.
pub fn largest_first(blocks: &[Block], mut numbers: Vec<usize>) -> Vec<usize> {
    let size = |piece: usize| (blocks[piece].diagonal() * ALIKE).round();
    numbers.sort_by(|&a, &b| size(b).total_cmp(&size(a)));
    numbers
}

impl Breaks {
    /// *stays*: whether a piece is part of the ground; *when* it breaks, None: it does not.
    pub fn new(
        whole: &Whole,
        stone: &Stone,
        stays: impl Fn(usize) -> bool,
        when: impl Fn(usize) -> Option<When>,
    ) -> Self {
        let drawn = DRAWN / whole.triangles.max(1) as f64 / whole.storeys.max(1) as f64;
        let (most, blocks) = (stone.chunks.min(drawn as usize), whole.blocks);
        let mut pieces = Vec::new();
        if let Some(all) = around(blocks).filter(|_| most >= LEAST_CHUNKS) {
            let least = LARGE * all.diagonal();
            let breaks = |&piece: &usize| {
                blocks[piece].diagonal() > least && !whole.spared.contains(&piece) && !stays(piece)
            };
            for piece in largest_first(blocks, (0..blocks.len()).filter(breaks).collect()) {
                if pieces.len() == MOST_PIECES {
                    break;
                }
                if let Some(when) = when(piece) {
                    let cells = Cells::of(&blocks[piece], most, piece as u32, stone.slim);
                    pieces.push(Broken { piece, cells, when, cracks: None });
                }
            }
        }
        let own = pieces.iter().map(|own| (blocks[own.piece], &own.cells, own.when));
        Self { shards: Shards::new(whole.size, own), pieces }
    }

    /// Of a show that takes it apart.
    pub fn of_apart(show: &Apart, whole: &Whole, stone: &Stone) -> Self {
        let when = |piece| show.breaks(piece).map(When::from);
        let mut own = Self::new(whole, stone, |piece| show.site.uncut.contains(&piece), when);
        own.pieces.iter_mut().for_each(|own| own.cracks = show.cracks(own.piece));
        // Take the same poses as the viewer uses, including the parents of attached pieces.
        // Sample once while preparing the show, never from the preceding playback frame.
        let mut poses = Vec::new();
        for (number, piece) in own.pieces.iter().enumerate() {
            let Some(lands) = piece.when.lands else { continue };
            let dt = lands.at.min(1.0 / crate::rigid_bodies::FRAMES as f64);
            if dt <= 0.0 {
                continue;
            }
            let [before, hit] = [lands.at - dt, lands.at].map(|at| {
                show.flight.at(at, 0.0, &mut poses);
                crate::ruins::row(&poses[piece.piece])
            });
            own.shards.release(number, before, hit, dt, stone.rubs);
        }
        own
    }

    /// Of a show that puts it together: the chunks close up as a piece arrives.
    pub fn of_together(show: &Together, whole: &Whole, stone: &Stone) -> Self {
        let when = |piece| show.closes(piece).map(When::closes);
        let stays = |piece: usize| show.rise.pieces.get(piece).is_some_and(|own| own.uncut);
        Self::new(whole, stone, stays, when)
    }

    pub fn cells(&self, piece: usize) -> Option<&Cells> {
        self.pieces.iter().find(|own| own.piece == piece).map(|own| &own.cells)
    }

    /// The chunk that something with its middle at *point* on that *piece* goes with, None when
    /// the piece stays whole.
    pub fn chunk_at(&self, piece: usize, point: Way) -> Option<usize> {
        self.cells(piece).map(|own| own.nearest(point))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(low: Way, high: Way) -> Block {
        Block { low, high }
    }

    #[test]
    fn only_what_is_large_and_no_ground_breaks() {
        let blocks = [
            block([0.0; 3], [10.0, 0.1, 10.0]),
            block([0.0; 3], [8.0, 4.0, 0.2]),
            block([0.0; 3], [0.1; 3]),
            block([0.0; 3], [8.0, 5.0, 0.2]),
        ];
        let spared = BTreeSet::new();
        let whole =
            Whole { blocks: &blocks, triangles: 100, storeys: 1, spared: &spared, size: 10.0 };
        let when = |_| Some(When::closes(1.0));
        let found = Breaks::new(&whole, &crate::stone::PLAIN, |piece| piece == 0, when);
        assert_eq!(found.pieces.iter().map(|own| own.piece).collect::<Vec<_>>(), [3, 1]);
        assert!(found.chunk_at(0, [0.0; 3]).is_none() && found.chunk_at(1, [0.0; 3]).is_some());
        let large = Whole { triangles: 3_000_000, ..whole };
        let found = Breaks::new(&large, &crate::stone::PLAIN, |_| false, when);
        assert!(found.pieces.is_empty());
    }
}
