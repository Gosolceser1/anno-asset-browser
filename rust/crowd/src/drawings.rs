//! What the drawings of a model in pieces show: a piece that is cut into stories is drawn once for
//! each, and one that is broken once for each of its chunks (`entries` in app/shards.py).
use crate::cutting::room::middle;
use crate::cutting::split::Split;
use crate::cutting::things::Thing;
use crate::rows::{Drawing, Rider, WHOLE};

/// How many numbers of chunks go into one float with the row of their cells (Shown::cells).
pub const CELLS: f64 = 16.0;

/// A piece or story that is in chunks, and how many. Their poses follow each other in the list
/// of all chunks (Shown::chunks), one piece after the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InChunks {
    pub number: usize,
    pub count: usize,
}

/// The place of the first chunk of each that is *broken*.
fn firsts(broken: &[InChunks]) -> impl Iterator<Item = (InChunks, usize)> {
    broken.iter().scan(0, |next, &own| {
        let first = *next;
        *next += own.count;
        Some((own, first))
    })
}

/// The pieces that a *piece* is cut into, itself where it is not cut, and the ends of each; *far*
/// stands for the ends of what is not cut.
fn stories(split: &Split, piece: usize, far: f64) -> Vec<(usize, f64, f64)> {
    let Some(own) = split.stories.get(&piece) else { return vec![(piece, -far, far)] };
    let low = [-far].into_iter().chain(own.cuts.iter().copied());
    let high = own.cuts.iter().copied().chain([far]);
    own.pieces.iter().zip(low.zip(high)).map(|(&number, (low, high))| (number, low, high)).collect()
}

/// All drawings of all pieces of the *split*.
pub fn drawings(split: &Split, broken: &[InChunks], far: f64) -> Vec<Drawing> {
    let apart: Vec<(InChunks, usize)> = firsts(broken).collect();
    let mut found = Vec::new();
    for piece in 0..split.boxes.len() {
        let mut story = 0;
        for (number, low, high) in stories(split, piece, far) {
            let own = apart.iter().find(|own| own.0.number == number);
            let chunks = own.map_or(vec![WHOLE], |(own, first)| {
                (*first..first + own.count).map(|chunk| chunk as u32).collect()
            });
            for chunk in chunks {
                let (piece, number) = (piece as u32, number as u32);
                found.push(Drawing { story, piece, number, chunk, low, high });
                story += 1;
            }
        }
    }
    found
}

/// How often the *split* has to be drawn at the most; *chunks*: into how many a piece breaks, 1
/// for one that stays whole.
pub fn most(split: &Split, chunks: impl Fn(usize) -> usize) -> usize {
    let own = |piece| stories(split, piece, 0.0).iter().map(|own| chunks(own.0)).sum();
    (0..split.boxes.len()).map(own).max().unwrap_or(1)
}

/// The small things on what is *broken* now; *on*: the chunk that what stands there
/// goes with, by the number of its piece.
pub fn riders(
    split: &Split,
    broken: &[InChunks],
    on: impl Fn(usize, [f64; 3]) -> Option<usize>,
) -> Vec<Rider> {
    let apart: Vec<(InChunks, usize)> = firsts(broken).collect();
    let things = split.things.iter().zip(split.boxes.len()..);
    let own = |(thing, number): (&Thing, usize)| {
        let (own, first) = apart.iter().find(|own| own.0.number == thing.piece)?;
        let chunk = on(thing.piece, middle(&thing.base)).filter(|&chunk| chunk < own.count)?;
        Some(Rider { number: number as u32, chunk: (first + chunk) as u32 })
    };
    things.filter_map(own).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cutting::split::Stories;
    use std::collections::{BTreeMap, BTreeSet};

    /// Two pieces, the first cut at 3 into itself and number 2.
    fn split() -> Split {
        let thing = |piece| Thing {
            room: [0.0; 6],
            triangles: Vec::new(),
            piece,
            like: None,
            base: [0.0; 6],
        };
        Split {
            piece_of: Vec::new(),
            numbers: Vec::new(),
            parts: Vec::new(),
            boxes: vec![[0.0; 6]; 3],
            spots: Vec::new(),
            stories: BTreeMap::from([(0, Stories { cuts: vec![3.0], pieces: vec![0, 2] })]),
            plants: Vec::new(),
            things: vec![thing(1), thing(2)],
            ground: vec![false; 3],
            people: BTreeSet::new(),
            copies: Vec::new(),
        }
    }

    #[test]
    fn a_story_in_chunks_is_drawn_once_for_each() {
        let (split, broken) = (split(), [InChunks { number: 2, count: 3 }]);
        let found = drawings(&split, &broken, 9.0);
        let first: Vec<_> = found.iter().filter(|own| own.piece == 0).collect();
        let told: Vec<_> = first.iter().map(|own| (own.story, own.number, own.chunk)).collect();
        assert_eq!(told, [(0, 0, WHOLE), (1, 2, 0), (2, 2, 1), (3, 2, 2)]);
        assert_eq!((first[0].low, first[0].high, first[3].low), (-9.0, 3.0, 3.0));
        assert_eq!(most(&split, |number| if number == 2 { 3 } else { 1 }), 4);
        let riders = riders(&split, &broken, |_, _| Some(1));
        assert_eq!((riders.len(), riders[0].number, riders[0].chunk), (1, 4, 1));
    }
}
