//! Where the pieces of the model are, for the card: a table with a row for each of them, which
//! the shaders read (scene.vert, u_piece_moves). A piece that is cut into stories is drawn once
//! for each, and each time there is another table: app/gl_exploded.py.
use std::collections::BTreeSet;
use std::ops::Range;

use anno_crowd::cutting::room::{Ends, around, diagonal};
use anno_crowd::cutting::split::Split;
use anno_crowd::drawings::{CELLS, InChunks, drawings, riders};
use anno_crowd::lists::Way;
use anno_crowd::rows::{Drawing, Rider, Shown};
use anno_crowd::turning::Turn;
use anno_effects::ruins::Ruins;
use anno_effects::scene::DEEP;
use anno_effects::shape::Pose;
use anno_render::gl::*;
use anno_render::rounds::Round;
use anno_render::scene::{Settings, Value};
use anno_render::usual;

const IN_ROW: usize = 512; // pieces in a row of the table, as in scene.vert
const NUMBERS: usize = 8; // of a piece
const FAR: f64 = 1.0e30; // the ends of what is not cut
const WALL: f64 = 0.08; // of the model's diagonal: no ground is so thick
const UNTURNED: f64 = 0.25; // stands for the turn of the ground, whose minus says what it is

pub struct Moves {
    /// The small thing that is shown alone.
    pub only: Vec<u32>,
    hosts: Vec<u32>,
    uncut: Vec<u32>,
    /// The small things that go deep into the ground, or are wholly under what they go with.
    deep: Vec<usize>,
    /// What is in chunks, and what follows from that: the drawings and who goes with a chunk.
    broken: Vec<InChunks>,
    drawings: Vec<Drawing>,
    riders: Vec<Rider>,
    /// One for each drawing.
    tables: Vec<Vec<f32>>,
    textures: Vec<u32>,
    /// Those of the picture before, and whether they mean the same rows.
    before: Vec<u32>,
    fits: bool,
    /// The first corner of each block that is drawn, and the numbers of what is in it.
    within: Vec<(u32, BTreeSet<u32>)>,
    /// Of each table the first corners of the blocks that show something with it.
    shows: Vec<Option<Vec<u32>>>,
    /// Whether anything is away from its place.
    on: bool,
    /// Under that height nothing is drawn that has moved.
    floor: Option<[f64; 2]>,
}

impl Moves {
    /// *blocks*: the corners of those that are drawn, and the numbers of its copies when it has
    /// some.
    pub fn new<'a>(split: &Split, blocks: impl Iterator<Item = (Range<u32>, &'a [usize])>) -> Self {
        let numbers = |own: &Range<u32>| own.start as usize / 3..own.end as usize / 3;
        // A wall of the foundation, which ends at the ground, is higher than it is thick; and one
        // piece can be several of them.
        let deepest = around(&split.boxes).map_or(f64::INFINITY, |own| WALL * diagonal(&own));
        let is_flat = |own: usize| {
            let [left, low, back, right, high, front] = split.boxes[own];
            high - low <= (right - left).min(front - back).min(deepest)
        };
        let uncut = (0..split.ground.len()).filter(|&own| split.ground[own] && is_flat(own));
        let uncut = uncut.map(|own| own as u32);
        Self {
            only: Vec::new(),
            hosts: split.things.iter().map(|own| own.piece as u32).collect(),
            uncut: uncut.collect(),
            deep: (split.boxes.len()..)
                .zip(&split.things)
                .filter(|(_, own)| is_deep(&own.room, &split.boxes[own.piece], deepest))
                .map(|own| own.0)
                .collect(),
            broken: Vec::new(),
            drawings: drawings(split, &[], FAR),
            riders: Vec::new(),
            tables: Vec::new(),
            textures: Vec::new(),
            before: Vec::new(),
            fits: false,
            within: blocks
                .map(|(own, copies)| {
                    let within = split.numbers[numbers(&own)].iter().copied();
                    (own.start, within.chain(copies.iter().map(|&own| own as u32)).collect())
                })
                .collect(),
            shows: Vec::new(),
            on: false,
            floor: None,
        }
    }

    /// All are at their places.
    pub fn home(&mut self) {
        (self.on, self.floor) = (false, None);
    }

    /// The pieces of the *split* have those *poses*, but for what the *ruins* have in chunks;
    /// *thrown*: the small things that are elsewhere than their piece.
    pub fn take(
        &mut self,
        gl: &Gl,
        split: &Split,
        poses: &[Pose],
        ruins: Option<&Ruins>,
        thrown: &[(usize, Pose)],
        floor: Option<f64>,
    ) -> Result<(), String> {
        let others = self.breaks(split, ruins);
        self.fits = self.on && !others;
        let broken = ruins.map_or(&[][..], |own| &own.now);
        let chunks: Vec<_> = broken.iter().flat_map(|own| &own.chunks).copied().collect();
        let parts: Vec<_> = self.broken.iter().map(|own| own.count as u32).collect();
        let grid = |own: &anno_effects::ruins::InChunks| {
            Some(ruins?.breaks.cells(own.piece)?.row(own.cracked).map(f64::from))
        };
        let grids: Vec<_> = broken.iter().filter_map(grid).collect();
        let (mut turned, mut turns) = (Vec::new(), Vec::new());
        let beside = ruins.map_or(&[][..], |own| &own.beside);
        // Who falls on its own goes with no chunk, and nobody throws it over besides.
        let falls: BTreeSet<u32> = beside.iter().map(|own| own.0 as u32).collect();
        let thrown = thrown.iter().filter(|own| !falls.contains(&(own.0 as u32)));
        let things = thrown.clone().chain(beside).map(|(number, pose)| (*number, pose));
        for (piece, pose) in poses.iter().enumerate().chain(things) {
            if let Some(spin) = pose.spin.filter(|_| pose.angle != 0.0) {
                turned.push(piece as u32);
                turns.push(Turn { axis: spin.axis, angle: pose.angle, pivot: spin.pivot });
            }
        }
        let moved: Vec<_> = thrown
            .chain(beside)
            .map(|&(number, own)| Way { way: own.way, more: own.faded, number: number as u32 })
            .collect();
        let riders = self.riders.iter().filter(|own| !falls.contains(&own.number));
        let riders: Vec<_> =
            riders.map(|&Rider { number, chunk }| Rider { number, chunk }).collect();
        let offsets: Vec<_> = poses.iter().map(|pose| pose.way).collect();
        let faded: Vec<_> = poses.iter().map(|pose| pose.faded).collect();
        let rows =
            poses.len() + self.hosts.len() + 1 + turns.len() + 2 * chunks.len() + grids.len();
        let high = rows.div_ceil(IN_ROW);
        for table in &mut self.tables {
            table.resize(high * IN_ROW * NUMBERS, 0.0);
        }
        let shown = Shown {
            offsets: &offsets,
            faded: &faded,
            hosts: &self.hosts,
            turned: &turned,
            turns: &turns,
            uncut: &self.uncut,
            drawings: &self.drawings,
            chunks: &chunks,
            grids: &grids,
            parts: &parts,
            moved: &moved,
            riders: &riders,
            alone: &self.only,
            gone: &[],
            far: FAR,
            uncut_row: UNTURNED,
            cells: CELLS,
        };
        let mut tables: Vec<&mut [f32]> = self.tables.iter_mut().map(Vec::as_mut_slice).collect();
        shown.write(&mut tables).ok_or("the pieces do not fit into their table")?;
        for &number in &self.deep {
            // The minus says that it is the ground itself.
            if let Some(own) = tables[0].get_mut((number + 2) * NUMBERS - 1) {
                *own = own.abs();
            }
        }
        std::mem::swap(&mut self.textures, &mut self.before);
        for (texture, table) in self.textures.iter_mut().zip(&self.tables) {
            unsafe {
                if *texture == 0 {
                    (gl.glGenTextures)(1, texture);
                }
                bind(gl, *texture);
                (gl.glTexParameteri)(TEXTURE_2D, TEXTURE_MIN_FILTER, NEAREST);
                (gl.glTexParameteri)(TEXTURE_2D, TEXTURE_MAG_FILTER, NEAREST);
                let (wide, high) = (2 * IN_ROW as i32, high as i32);
                let from = table.as_ptr().cast();
                (gl.glTexImage2D)(TEXTURE_2D, 0, RGBA32F, wide, high, 0, RGBA, FLOAT, from);
                (gl.glActiveTexture)(TEXTURE0);
            }
        }
        // So deep under it is the foundation of what stands.
        let deep = around(&split.boxes).as_ref().map_or(0.0, |own| DEEP * diagonal(own));
        (self.on, self.floor) = (true, floor.map(|high| [high, deep]));
        Ok(())
    }

    /// Find out what has to be drawn, when it is not the same as in the last picture; whether it is not.
    fn breaks(&mut self, split: &Split, ruins: Option<&Ruins>) -> bool {
        let now = ruins.map_or(&[][..], |own| &own.now);
        let own = now.iter().map(|own| (own.piece, own.chunks.len()));
        let broken: Vec<_> = own.map(|(number, count)| InChunks { number, count }).collect();
        let others = broken != self.broken || self.tables.is_empty();
        if others {
            self.drawings = drawings(split, &broken, FAR);
            self.riders = riders(split, &broken, |piece, at| ruins?.breaks.chunk_at(piece, at));
            self.broken = broken;
            let most = self.drawings.iter().map(|own| own.story as usize + 1).max();
            self.tables.resize(most.unwrap_or(1), Vec::new());
            // Textures stay for the next time.
            for own in [&mut self.textures, &mut self.before] {
                own.resize(own.len().max(self.tables.len()), 0);
            }
            self.shows = (0..self.tables.len()).map(|story| self.shown(story as u32)).collect();
        }
        others
    }

    /// Which blocks show something with the table *story*: with the first one all that is not cut
    /// or broken, with the others only the pieces that go on there (anno_crowd::rows).
    fn shown(&self, story: u32) -> Option<Vec<u32>> {
        if story == 0 {
            return None;
        }
        let own = self.drawings.iter().filter(|own| own.story == story);
        let pieces: BTreeSet<u32> = own.map(|own| own.piece).collect();
        let shown = self.within.iter().filter(|(_, within)| !within.is_disjoint(&pieces));
        let mut found: Vec<u32> = shown.map(|&(first, _)| first).collect();
        found.sort_unstable();
        Some(found)
    }

    /// What has to be drawn with which table; empty: all is at its place.
    pub fn rounds(&self) -> Vec<Round> {
        let before = if self.fits { &self.before } else { &self.textures };
        let own = self.textures.iter().zip(before).zip(&self.shows).filter(|_| self.on);
        own.map(|((&table, &before), blocks)| Round { table, before, blocks: blocks.clone() })
            .collect()
    }

    /// What the shaders have to know.
    pub fn settings(&self) -> Settings {
        let floor =
            self.floor.map_or([0.0; 4], |[high, deep]| [high as f32, 1.0, deep as f32, 0.0]);
        vec![
            ("u_pieces_apart".into(), Value::Ints(1, vec![i32::from(self.on)])),
            ("u_floor".into(), Value::Floats(4, floor.to_vec())),
        ]
    }
}

/// Whether a small thing in that *room*, on what is in the box *host*, belongs to the foundation:
/// it is higher than *deepest*, or a slab of it that lies wholly under the paving.
fn is_deep(room: &Ends, host: &Ends, deepest: f64) -> bool {
    room[4] - room[1] > deepest || room[4] < host[1].min(0.0)
}

unsafe fn bind(gl: &Gl, texture: u32) {
    let unit = usual::unit("u_piece_moves").unwrap_or_default();
    unsafe {
        (gl.glActiveTexture)(TEXTURE0 + unit);
        (gl.glBindTexture)(TEXTURE_2D, texture);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slab_under_the_paving_goes_with_the_foundation() {
        let paving = [-5.0, 0.0, -5.0, 5.0, 0.1, 5.0];
        let slab = |low: f64| [0.0, low, 6.0, 1.0, low + 0.1, 6.2];
        assert!(is_deep(&slab(-0.5), &paving, 1.0));
        assert!(!is_deep(&slab(0.1), &paving, 1.0) && !is_deep(&slab(-0.05), &paving, 1.0));
        assert!(is_deep(&[0.0, -3.0, 6.0, 1.0, 0.0, 6.2], &paving, 1.0)); // a wall
    }
}
