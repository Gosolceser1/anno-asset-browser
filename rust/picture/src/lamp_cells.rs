//! Which lamps reach which cell of the room around them: the twin of app/lamp_grid.py (Grid).
use anno_bridge::{guarded, read, write};

const SPARE: f64 = 0.01; // of a cell

struct Room<'a> {
    low: [f64; 3],
    scale: [f64; 3], // cells a metre
    counts: &'a [usize; 3],
}

/// Where a lamp is, and how far it reaches.
type Lamp = [f64; 4];

impl Room<'_> {
    /// The first and the last cell within *reach* along *axis*.
    fn span(&self, axis: usize, lamp: &Lamp, reach: f64) -> (usize, usize) {
        let middle = (lamp[axis] - self.low[axis]) * self.scale[axis];
        let half = reach * self.scale[axis] + SPARE;
        let last = self.counts[axis] as i64 - 1;
        let cell = |at: f64| (at as i64).min(last).max(0) as usize;
        (cell(middle - half), cell(middle + half))
    }

    /// Each cell within *reach* along *axis*, with the square of how far the lamp is from it.
    fn along(&self, axis: usize, lamp: &Lamp, reach: f64) -> impl Iterator<Item = (usize, f64)> {
        let (first, last) = self.span(axis, lamp, reach);
        let (low, scale, at) = (self.low[axis], self.scale[axis], lamp[axis]);
        (first..=last).map(move |cell| {
            let start = low + cell as f64 / scale;
            let away = (start - at).max(at - start - 1.0 / scale).max(0.0);
            (cell, (away * away).min(reach * reach))
        })
    }

    /// The cells that *lamp* reaches, some that follow each other at a time.
    fn reached(&self, lamp: &Lamp, mut each: impl FnMut(std::ops::RangeInclusive<usize>)) {
        let square = lamp[3] * lamp[3];
        for (z, away_z) in self.along(2, lamp, lamp[3]) {
            for (y, away_y) in self.along(1, lamp, (square - away_z).sqrt()) {
                let left = (square - away_z - away_y).max(0.0).sqrt();
                let row = self.counts[0] * (y + self.counts[1] * z);
                let (first, last) = self.span(0, lamp, left);
                each(row + first..=row + last);
            }
        }
    }
}

/// The lamps of all cells, one cell's after another's, and for each cell its first place in
/// there and how many it has. None if they are more than *most*: then *many* says how many.
fn lists(
    room: &Room,
    lamps: &[Lamp],
    most: usize,
    many: &mut usize,
) -> Option<(Vec<u32>, Vec<u32>)> {
    let mut counts = vec![0u32; room.counts.iter().product()];
    for lamp in lamps {
        room.reached(lamp, |cells| counts[cells].iter_mut().for_each(|count| *count += 1));
    }
    *many = counts.iter().map(|&count| count as usize).sum();
    if *many > most {
        return None;
    }
    let mut next = 0;
    let mut places: Vec<u32> = Vec::with_capacity(counts.len());
    for count in &counts {
        places.push(next);
        next += count;
    }
    let cells = places.iter().zip(&counts).map(|(first, count)| first << 16 | count).collect();
    let mut listed = vec![0; *many];
    for (number, lamp) in (0..).zip(lamps) {
        room.reached(lamp, |cells| {
            for place in &mut places[cells] {
                listed[*place as usize] = number;
                *place += 1;
            }
        });
    }
    Some((cells, listed))
}

/// The two blocks that the shader reads: *cells* (first place << 16 | how many) and *listed*
/// (two numbers of *slots* in each). *lamps*: four numbers each; *frame*: the lowest corner of
/// the room, then its cells a metre; *counts*: its cells along each side; *most*: so many fit
/// in *listed*. *many* gets how many there are: more than *most*, and nothing was written.
///
/// # Safety
/// *lamps* has 4 numbers and *slots* 1 for each of *number* lamps, *frame* 6, *counts* 3;
/// *cells* has room for each cell, *listed* for half of *most*, which is even.
#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn anno_picture_lamp_cells(
    lamps: *const Lamp,
    slots: *const u32,
    number: usize,
    frame: *const f64,
    counts: *const usize,
    most: usize,
    cells: *mut u32,
    listed: *mut u32,
    many: *mut usize,
) -> i32 {
    guarded(|| {
        let (lamps, slots) = unsafe { (read(lamps, number)?, read(slots, number)?) };
        let &[x, y, z, wide, high, deep] = unsafe { read(frame, 6) }? else { return None };
        let counts: &[usize; 3] = unsafe { read(counts, 3) }?.try_into().ok()?;
        let room = Room { low: [x, y, z], scale: [wide, high, deep], counts };
        let many = unsafe { write(many, 1) }?.first_mut()?;
        let out = unsafe { write(cells, counts.iter().product()) }?;
        let Some((found, own)) = lists(&room, lamps, most, many) else { return Some(()) };
        out.copy_from_slice(&found);
        for (pair, two) in unsafe { write(listed, most / 2) }?.iter_mut().zip(own.chunks(2)) {
            let slot = |place: usize| two.get(place).map_or(0, |&lamp| slots[lamp as usize]);
            *pair = slot(0) | slot(1) << 16;
        }
        Some(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_cell_lists_the_lamps_that_reach_it() {
        let room = Room { low: [0.0; 3], scale: [1.0; 3], counts: &[4, 1, 1] };
        let (lamps, mut many) = ([[0.5, 0.5, 0.5, 0.4], [2.0, 0.5, 0.5, 0.5]], 0);
        let (cells, listed) = lists(&room, &lamps, 9, &mut many).unwrap();
        assert_eq!((many, listed), (3, vec![0, 1, 1]));
        assert_eq!(cells, [1, 1 << 16 | 1, 2 << 16 | 1, 3 << 16]);
        assert!(lists(&room, &lamps, 2, &mut many).is_none());
    }
}
