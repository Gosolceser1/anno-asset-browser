//! Where the pieces of the model are, for the card: a table with a row for each of them, which
//! the shaders read (scene.vert, u_piece_moves). A piece that is cut into stories is drawn once
//! for each, and each time there is another table: app/gl_exploded.py.
use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::Arc;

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
use anno_render::rounds::{Round, Shows};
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
    /// The blocks that are drawn.
    within: Vec<Within>,
    /// Of each table the blocks that show something with it.
    shows: Vec<Option<Arc<[Shows]>>>,
    /// Whether anything is away from its place.
    on: bool,
    /// Under that height nothing is drawn that has moved.
    floor: Option<[f64; 2]>,
    /// What stands in the ground, while there is such a height.
    base: Option<Base>,
    /// The texture of its table, kept for the next time.
    base_texture: u32,
    /// So many times as large as its model the object is drawn (`Figure::whole_size`), as the
    /// textures have it. All else here goes by the model as it was cut.
    size: f64,
    /// How many rows of a table are for numbers, and which are for the cells of chunks.
    rows: (usize, Range<usize>),
    /// The table on its way to the card.
    grown: Vec<f32>,
}

/// What is in one block.
struct Within {
    corners: Range<u32>,
    /// The numbers of its pieces and small things.
    numbers: BTreeSet<u32>,
    /// Its triangles are drawn at several places, each with a number of its own.
    is_copied: bool,
}

/// OURS: so many triangles that show nothing are drawn with those around them, not to have a draw more.
const GAP: u32 = 32;

impl Within {
    /// What of it shows something when only the *pieces* do. *numbers*: of all triangles.
    fn shows(&self, pieces: &BTreeSet<u32>, numbers: &[u32]) -> Option<Shows> {
        if self.numbers.is_disjoint(pieces) {
            return None;
        }
        let first = self.corners.start;
        let mut parts: Vec<Range<u32>> = Vec::new();
        let own = numbers.get(first as usize / 3..self.corners.end as usize / 3);
        let own = own.filter(|_| !self.is_copied).unwrap_or_default();
        for (at, _) in (0..).zip(own).filter(|own| pieces.contains(own.1)) {
            match parts.last_mut() {
                Some(last) if 3 * at <= last.end + 3 * GAP => last.end = 3 * at + 3,
                _ => parts.push(3 * at..3 * at + 3),
            }
        }
        Some(Shows { first, parts })
    }
}

/// The part of the pieces that is under the ground, like the stone base of a house on a slope: it
/// stays there while what stood on it goes. It is drawn once more, at its place, up to that height.
struct Base {
    high: f64,
    table: Vec<f32>,
    /// The blocks that show something of it.
    blocks: Arc<[Shows]>,
}

/// The rows of a table in which only the numbers *stay*, at their places, and only up to *high*.
fn standing(stay: &BTreeSet<u32>, high: f64, rows: usize) -> Vec<f32> {
    let row = |number: usize| {
        // The minus says that it is the ground itself: the height of the cut is no matter to it.
        let own = |low: f64, high: f64| [0.0, 0.0, 0.0, 0.0, low, high, number as f64, -UNTURNED];
        let is_there = number.checked_sub(1).is_some_and(|own| stay.contains(&(own as u32)));
        if is_there { own(-FAR, high) } else { own(FAR, -FAR) }
    };
    (0..rows).flat_map(row).map(|own| own as f32).collect()
}

/// The *table* for an object that is drawn so many times larger about its middle: each piece goes
/// so much further, about a place so much further out. *rows*: `Moves::rows`.
fn grown(table: &[f32], size: f64, rows: &(usize, Range<usize>), into: &mut Vec<f32>) {
    into.clear();
    into.extend_from_slice(table);
    if size == 1.0 {
        return;
    }
    for (number, row) in into.chunks_exact_mut(NUMBERS).enumerate() {
        // The way and the heights; the way of turning and the place; the low end and the steps.
        let lengths: &[usize] = match number {
            _ if number < rows.0 => &[0, 1, 2, 4, 5],
            _ if rows.1.contains(&number) => &[0, 1, 2, 4, 5, 6],
            _ => &[4, 5, 6],
        };
        for &at in lengths {
            row[at] *= size as f32;
        }
    }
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
                    let within = within.chain(copies.iter().map(|&own| own as u32)).collect();
                    Within { corners: own, numbers: within, is_copied: !copies.is_empty() }
                })
                .collect(),
            shows: Vec::new(),
            on: false,
            floor: None,
            base: None,
            base_texture: 0,
            size: 1.0,
            rows: (0, 0..0),
            grown: Vec::new(),
        }
    }

    /// The object is drawn so many times larger in this picture.
    pub fn grows(&mut self, gl: &Gl, size: f64) {
        if self.on && size != self.size {
            self.size = size;
            self.to_card(gl);
            self.base_to_card(gl);
        }
    }

    fn to_card(&mut self, gl: &Gl) {
        for (texture, table) in self.textures.iter_mut().zip(&self.tables) {
            grown(table, self.size, &self.rows, &mut self.grown);
            brings(gl, texture, &self.grown);
        }
    }

    fn base_to_card(&mut self, gl: &Gl) {
        if let Some(own) = self.base.as_ref().filter(|own| !own.blocks.is_empty()) {
            grown(&own.table, self.size, &(usize::MAX, 0..0), &mut self.grown);
            brings(gl, &mut self.base_texture, &self.grown);
        }
    }

    /// All are at their places.
    pub fn home(&mut self) {
        (self.on, self.floor, self.base) = (false, None, None);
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
        self.rows = (poses.len() + self.hosts.len() + 1, rows - grids.len()..rows);
        self.to_card(gl);
        self.stands(gl, split, floor);
        // So deep under it is the foundation of what stands.
        let deep = around(&split.boxes).as_ref().map_or(0.0, |own| DEEP * diagonal(own));
        (self.on, self.floor) = (true, floor.map(|high| [high, deep]));
        Ok(())
    }

    /// What is under that *floor* stays there, but for the ground itself, which is drawn whole.
    fn stands(&mut self, gl: &Gl, split: &Split, floor: Option<f64>) {
        if self.base.as_ref().map(|own| own.high) == floor {
            return;
        }
        self.base = floor.map(|high| {
            let rooms = split.boxes.iter().chain(split.things.iter().map(|own| &own.room));
            let rooms = (0_u32..).zip(rooms);
            let is_whole = |own: u32| {
                let on = (own as usize).checked_sub(split.boxes.len());
                let host = on.map_or(own, |at| self.hosts[at]);
                self.uncut.contains(&host) && !self.deep.contains(&(own as usize))
            };
            let under = rooms.filter(|(own, room)| room[1] < high && !is_whole(*own));
            let stay: BTreeSet<u32> = under.map(|own| own.0).collect();
            let blocks = self.showing(&stay, &split.numbers);
            let rows = (split.boxes.len() + self.hosts.len() + 1).next_multiple_of(IN_ROW);
            Base { high, table: standing(&stay, high, rows), blocks }
        });
        self.base_to_card(gl);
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
            let shown = |story| self.shown(story as u32, &split.numbers);
            self.shows = (0..self.tables.len()).map(shown).collect();
        }
        others
    }

    /// Which blocks show something with the table *story*: with the first one all that is not cut
    /// or broken, with the others only the pieces that go on there (anno_crowd::rows).
    fn shown(&self, story: u32, numbers: &[u32]) -> Option<Arc<[Shows]>> {
        if story == 0 {
            return None;
        }
        let own = self.drawings.iter().filter(|own| own.story == story);
        let pieces: BTreeSet<u32> = own.map(|own| own.piece).collect();
        Some(self.showing(&pieces, numbers))
    }

    /// The blocks that show something of those *pieces*.
    fn showing(&self, pieces: &BTreeSet<u32>, numbers: &[u32]) -> Arc<[Shows]> {
        let shown = self.within.iter().filter_map(|own| own.shows(pieces, numbers));
        let mut found: Vec<_> = shown.collect();
        found.sort_unstable_by_key(|own| own.first);
        found.into()
    }

    /// What has to be drawn with which table; empty: all is at its place.
    pub fn rounds(&self) -> Vec<Round> {
        let before = if self.fits { &self.before } else { &self.textures };
        let own = self.textures.iter().zip(before).zip(&self.shows).filter(|_| self.on);
        let own =
            own.map(|((&table, &before), blocks)| Round { table, before, blocks: blocks.clone() });
        let base = self.base.iter().filter(|own| self.on && !own.blocks.is_empty());
        let table = self.base_texture;
        own.chain(base.map(|own| Round { table, before: table, blocks: Some(own.blocks.clone()) }))
            .collect()
    }

    /// What the shaders have to know.
    pub fn settings(&self) -> Settings {
        let floor = self.floor.map(|own| own.map(|own| (own * self.size) as f32));
        let floor = floor.map_or([0.0; 4], |[high, deep]| [high, 1.0, deep, 0.0]);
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

/// The *table* into that *texture* of the card, which is made if there is none.
fn brings(gl: &Gl, texture: &mut u32, table: &[f32]) {
    let (wide, high) = (2 * IN_ROW as i32, (table.len() / (IN_ROW * NUMBERS)) as i32);
    unsafe {
        if *texture == 0 {
            (gl.glGenTextures)(1, texture);
        }
        bind(gl, *texture);
        (gl.glTexParameteri)(TEXTURE_2D, TEXTURE_MIN_FILTER, NEAREST);
        (gl.glTexParameteri)(TEXTURE_2D, TEXTURE_MAG_FILTER, NEAREST);
        let from = table.as_ptr().cast();
        (gl.glTexImage2D)(TEXTURE_2D, 0, RGBA32F, wide, high, 0, RGBA, FLOAT, from);
        (gl.glActiveTexture)(TEXTURE0);
    }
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
    fn of_a_block_only_the_triangles_of_what_shows_are_drawn() {
        let numbers: Vec<u32> = [[1; 100], [2; 100], [1; 100]].concat();
        let own = |is_copied| Within { corners: 0..900, numbers: [1, 2].into(), is_copied };
        let shows = |own: Within, piece| own.shows(&[piece].into(), &numbers).map(|own| own.parts);
        assert_eq!(shows(own(false), 2), Some(vec![300..600]));
        assert_eq!(shows(own(false), 1), Some(vec![0..300, 600..900]));
        assert_eq!(shows(own(true), 1), Some(Vec::new())); // all of it
        assert_eq!(shows(own(false), 3), None);
    }

    #[test]
    fn what_stands_in_the_ground_stays_at_its_place_up_to_the_ground() {
        let table = standing(&BTreeSet::from([1]), 0.5, IN_ROW);
        let rows: Vec<&[f32]> = table.chunks(NUMBERS).collect();
        let far = FAR as f32;
        assert_eq!(rows.len(), IN_ROW);
        // The number 1 has the row 2: row 0 is of what belongs to no piece.
        assert_eq!(rows[2], [0.0, 0.0, 0.0, 0.0, -far, 0.5, 2.0, -0.25]);
        let hidden = rows.iter().enumerate().filter(|own| own.0 != 2);
        assert!(hidden.into_iter().all(|(_, row)| row[4] == far && row[5] == -far));
    }

    #[test]
    fn what_is_drawn_larger_turns_about_where_it_is_then() {
        let row = [1.0, 2.0, 3.0, 0.5, -FAR as f32, 4.0, 7.0, 9.0];
        let table: Vec<f32> = [row; 4].concat();
        let mut into = Vec::new();
        grown(&table, 2.0, &(1, 2..3), &mut into);
        let rows: Vec<&[f32]> = into.chunks(NUMBERS).collect();
        assert_eq!(rows[0], [2.0, 4.0, 6.0, 0.5, -2.0 * FAR as f32, 8.0, 7.0, 9.0], "a piece");
        assert_eq!(rows[1], [1.0, 2.0, 3.0, 0.5, -2.0 * FAR as f32, 8.0, 14.0, 9.0], "a turn");
        assert_eq!(rows[2], [2.0, 4.0, 6.0, 0.5, -2.0 * FAR as f32, 8.0, 14.0, 9.0], "cells");
        grown(&table, 1.0, &(1, 2..3), &mut into);
        assert_eq!(into, table);
    }

    #[test]
    fn a_slab_under_the_paving_goes_with_the_foundation() {
        let paving = [-5.0, 0.0, -5.0, 5.0, 0.1, 5.0];
        let slab = |low: f64| [0.0, low, 6.0, 1.0, low + 0.1, 6.2];
        assert!(is_deep(&slab(-0.5), &paving, 1.0));
        assert!(!is_deep(&slab(0.1), &paving, 1.0) && !is_deep(&slab(-0.05), &paving, 1.0));
        assert!(is_deep(&[0.0, -3.0, 6.0, 1.0, 0.0, 6.2], &paving, 1.0)); // a wall
    }
}
