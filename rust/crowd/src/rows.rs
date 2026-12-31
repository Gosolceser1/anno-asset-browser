//! The rows of the texture from which the card knows where each piece is, how faded and how far
//! turned (`_texels` in app/gl_exploded.py), for all drawings of one picture at once.
use crate::lists::{List, Way};
use crate::turning::Turn;
use anno_bridge::{read, write};

const ROW: usize = 8;

/// One drawing of a piece: in the *story*-th one it shows *number*, itself or a story of it, or
/// the *chunk* of that, between two heights.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Drawing {
    pub story: u32,
    pub piece: u32,
    pub number: u32,
    pub chunk: u32,
    pub low: f64,
    pub high: f64,
}

pub const WHOLE: u32 = u32::MAX;

/// A small thing that stands on a chunk.
#[repr(C)]
pub struct Rider {
    pub number: u32,
    pub chunk: u32,
}

#[repr(C)]
pub struct Told {
    offsets: List<[f64; 3]>,
    faded: List<f64>,
    hosts: List<u32>,
    /// What is turned, and by what: axis, angle, pivot.
    turned: List<u32>,
    turns: List<Turn>,
    uncut: List<u32>,
    drawings: List<Drawing>,
    /// Way, quaternion and pivot.
    chunks: List<[f64; 10]>,
    /// Of each broken piece the row of its cells, and how many chunks it has.
    grids: List<[f64; 8]>,
    parts: List<u32>,
    /// What moves small things besides their piece, and how far they are gone.
    moved: List<Way>,
    riders: List<Rider>,
    alone: List<u32>,
    gone: List<u32>,
    /// Stands for the ends of what is not cut.
    far: f64,
    /// Stands for the row of what is not turned but has a minus.
    uncut_row: f64,
    /// How many numbers of chunks go into one float with a row.
    cells: f64,
}

pub struct Shown<'a> {
    pub offsets: &'a [[f64; 3]],
    pub faded: &'a [f64],
    pub hosts: &'a [u32],
    pub turned: &'a [u32],
    pub turns: &'a [Turn],
    pub uncut: &'a [u32],
    pub drawings: &'a [Drawing],
    pub chunks: &'a [[f64; 10]],
    pub grids: &'a [[f64; 8]],
    pub parts: &'a [u32],
    pub moved: &'a [Way],
    pub riders: &'a [Rider],
    pub alone: &'a [u32],
    pub gone: &'a [u32],
    pub far: f64,
    pub uncut_row: f64,
    pub cells: f64,
}

/// The lists that *told* names.
///
/// # Safety
/// All pointers are as long as they say and stay unchanged as long as the lists are used.
pub unsafe fn shown<'a>(told: &Told) -> Option<Shown<'a>> {
    // SAFETY: the caller promises that every list of *told* is as long as it says and stays
    // unchanged as long as the slices ('a) are used.
    unsafe {
        Some(Shown {
            offsets: told.offsets.read()?,
            faded: told.faded.read()?,
            hosts: told.hosts.read()?,
            turned: told.turned.read()?,
            turns: told.turns.read()?,
            uncut: told.uncut.read()?,
            drawings: told.drawings.read()?,
            chunks: told.chunks.read()?,
            grids: told.grids.read()?,
            parts: told.parts.read()?,
            moved: told.moved.read()?,
            riders: told.riders.read()?,
            alone: told.alone.read()?,
            gone: told.gone.read()?,
            far: told.far,
            uncut_row: told.uncut_row,
            cells: told.cells,
        })
    }
}

/// The *count* textures at *stories*, each *length* floats.
///
/// # Safety
/// As for `write`, and no two of them share memory.
pub unsafe fn textures<'a>(
    stories: *const *mut f32,
    count: usize,
    length: usize,
) -> Option<Vec<&'a mut [f32]>> {
    // SAFETY: the caller promises that *count* pointers stand at *stories*, that each of them has
    // *length* floats, and that no two share memory, so no float is lent out twice.
    unsafe { read(stories, count) }?.iter().map(|&at| unsafe { write(at, length) }).collect()
}

impl Shown<'_> {
    /// Write the rows into *stories*, one texture for each drawing. None when a number is not
    /// there or a texture is too short.
    pub fn write(&self, stories: &mut [&mut [f32]]) -> Option<()> {
        let (pieces, first) = (self.offsets.len(), self.offsets.len() + self.hosts.len() + 1);
        if self.faded.len() != pieces || self.turned.len() != self.turns.len() {
            return None;
        }
        let rows_of_turns = self.turn_rows(first)?;
        let tail = self.tail(first)?;
        for (story, texels) in stories.iter_mut().enumerate() {
            let (rows, rest) = texels.as_chunks_mut::<ROW>();
            if !rest.is_empty() || rows.len() < first + tail.len() {
                return None;
            }
            let far = self.far as f32;
            for (number, row) in rows[..first].iter_mut().enumerate() {
                // All but the pieces is drawn once.
                let end = if story == 0 && !(1..=pieces).contains(&number) { -far } else { far };
                *row = [0.0, 0.0, 0.0, 0.0, end, -end, number as f32, 0.0];
            }
            rows[first..first + tail.len()].copy_from_slice(&tail);
            rows[first + tail.len()..].fill([0.0; ROW]);
        }
        for own in self.drawings {
            let number = own.number as usize;
            let (way, turn) = if own.chunk == WHOLE {
                (*self.offsets.get(number)?, *rows_of_turns.get(number)?)
            } else {
                let [x, y, z, ..] = *self.chunks.get(own.chunk as usize)?;
                ([x, y, z], self.chunk_row(first, own.chunk) as f64)
            };
            let [x, y, z] = way.map(|value| value as f32);
            let faded = *self.faded.get(number)? as f32;
            let place = (own.piece as usize) < pieces;
            let rows = stories.get_mut(own.story as usize)?.as_chunks_mut::<ROW>().0;
            *rows.get_mut(own.piece as usize + 1).filter(|_| place)? =
                [x, y, z, faded, own.low as f32, own.high as f32, (number + 1) as f32, turn as f32];
        }
        match stories.first_mut() {
            Some(texels) => self.things(texels.as_chunks_mut::<ROW>().0, first, &rows_of_turns),
            None => Some(()),
        }
    }

    fn chunk_row(&self, first: usize, chunk: u32) -> usize {
        first + self.turns.len() + 2 * chunk as usize
    }

    /// The row of the turn of each number, 0 for what is not turned.
    fn turn_rows(&self, first: usize) -> Option<Vec<f64>> {
        let mut rows = vec![0.0; first - 1];
        for (place, &number) in self.turned.iter().enumerate() {
            // Who is not drawn may be turned all the same.
            if let Some(row) = rows.get_mut(number as usize) {
                *row = (first + place) as f64;
            }
        }
        for &number in self.uncut {
            let row = rows.get_mut(number as usize)?;
            *row = if *row == 0.0 { -self.uncut_row } else { -*row };
        }
        Some(rows)
    }

    /// The rows after those of the numbers: the turns, the chunks, their cells.
    fn tail(&self, first: usize) -> Option<Vec<[f32; ROW]>> {
        let count = self.turns.len() + 2 * self.chunks.len() + self.grids.len();
        let mut rows = Vec::with_capacity(count);
        for &Turn { axis: [x, y, z], angle, pivot: [a, b, c] } in self.turns {
            let (half, w) = ((0.5 * angle).sin(), (0.5 * angle).cos());
            rows.push([half * x, half * y, half * z, w, a, b, c, 0.0].map(|value| value as f32));
        }
        let grids = first + self.turns.len() + 2 * self.chunks.len();
        let mut chunks = self.chunks.iter();
        for (place, &parts) in self.parts.iter().enumerate() {
            for chunk in 0..parts {
                let &[_, _, _, x, y, z, w, a, b, c] = chunks.next()?;
                let cell = self.cells * (grids + place) as f64 + chunk as f64;
                rows.push([x, y, z, w, a, b, c, cell].map(|value| value as f32));
                rows.push([x, y, z, w, a, b, c, 0.0].map(|value| value as f32));
            }
        }
        rows.extend(self.grids.iter().map(|grid| grid.map(|value| value as f32)));
        chunks.next().is_none().then_some(rows)
    }

    /// The rows of the small things: with their piece, and what they came off it.
    fn things(&self, rows: &mut [[f32; ROW]], first: usize, turns: &[f64]) -> Option<()> {
        let pieces = self.offsets.len();
        for (row, (&host, number)) in
            rows[pieces + 1..first].iter_mut().zip(self.hosts.iter().zip(pieces..))
        {
            let host = host as usize;
            let [x, y, z] = self.offsets.get(host)?.map(|value| value as f32);
            row[..4].copy_from_slice(&[x, y, z, *self.faded.get(host)? as f32]);
            row[7] = if turns[number] != 0.0 { turns[number] } else { turns[host] } as f32;
        }
        let thing = |number: u32| (number as usize).checked_sub(pieces);
        let is_thing = |number: u32| thing(number).is_some_and(|own| own < self.hosts.len());
        for (list, share) in [(self.alone, 0.0), (self.gone, 1.0)] {
            for &number in list.iter().filter(|&&number| is_thing(number)) {
                rows[number as usize + 1][3] = share;
            }
        }
        for own in self.moved.iter().filter(|own| is_thing(own.number)) {
            let host = self.offsets[self.hosts[thing(own.number)?] as usize];
            let row = &mut rows[own.number as usize + 1];
            for axis in 0..3 {
                row[axis] = (host[axis] + own.way[axis]) as f32;
            }
            row[3] = row[3].max(own.more as f32);
        }
        for own in self.riders {
            let [x, y, z, ..] = self.chunks.get(own.chunk as usize)?.map(|value| value as f32);
            let row = rows[..first].get_mut(own.number as usize + 1)?;
            row[..3].copy_from_slice(&[x, y, z]);
            row[7] = (self.chunk_row(first, own.chunk) + 1) as f32;
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY: Shown = Shown {
        offsets: &[[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]],
        faded: &[0.25, 0.5],
        hosts: &[1],
        turned: &[],
        turns: &[],
        uncut: &[],
        drawings: &[Drawing { story: 0, piece: 1, number: 1, chunk: WHOLE, low: -9.0, high: 9.0 }],
        chunks: &[],
        grids: &[],
        parts: &[],
        moved: &[],
        riders: &[],
        alone: &[],
        gone: &[],
        far: 9.0,
        uncut_row: 0.25,
        cells: 16.0,
    };

    #[test]
    fn a_thing_goes_with_its_piece_and_what_has_no_drawing_is_nowhere() {
        let mut texels = vec![7.0; 5 * ROW];
        EMPTY.write(&mut [&mut texels]).unwrap();
        assert_eq!(texels[..8], [0.0, 0.0, 0.0, 0.0, -9.0, 9.0, 0.0, 0.0]);
        assert_eq!(texels[8..16], [0.0, 0.0, 0.0, 0.0, 9.0, -9.0, 1.0, 0.0]);
        assert_eq!(texels[16..24], [4.0, 5.0, 6.0, 0.5, -9.0, 9.0, 2.0, 0.0]);
        assert_eq!(texels[24..32], [4.0, 5.0, 6.0, 0.5, -9.0, 9.0, 3.0, 0.0]);
        assert_eq!(texels[32..], [0.0; 8]);
    }

    #[test]
    fn what_does_not_fit_is_refused() {
        assert!(EMPTY.write(&mut [&mut [0.0; 3 * ROW]]).is_none());
        assert!(Shown { faded: &[], ..EMPTY }.write(&mut [&mut [0.0; 5 * ROW]]).is_none());
        let far_off = Drawing { piece: 2, ..EMPTY.drawings[0] };
        assert!(
            Shown { drawings: &[far_off], ..EMPTY }.write(&mut [&mut [0.0; 5 * ROW]]).is_none()
        );
        assert!(Shown { hosts: &[2], ..EMPTY }.write(&mut [&mut [0.0; 5 * ROW]]).is_none());
    }
}
