//! Which corners of a mesh are the same, so that the card works each of them out once.
use std::num::NonZero;
use std::ops::Range;
use std::thread;

use anno_bridge::{guarded, read, write};

/// Corners are compared with those of their own section alone: whole triangles, and few enough
/// that the table stays in the processor's own memory. Python relies on it (gl_corners.py).
pub const SECTION: usize = 3 << 14;
/// Places in the table: more than twice as many as corners in a section.
const PLACES: usize = 1 << 17;
const EMPTY: u32 = u32::MAX;
/// An odd number without pattern (FxHash's): it spreads the bits of what it multiplies.
const SPREAD: u64 = 0x517c_c1b7_2722_0a95;

/// Numbers of each corner, one corner after the other: *size* bytes each.
#[derive(Clone, Copy)]
pub struct Stream<'a> {
    pub data: &'a [u8],
    pub size: usize,
}

impl Stream<'_> {
    fn row(&self, corner: usize) -> &[u8] {
        &self.data[corner * self.size..(corner + 1) * self.size]
    }
}

fn mixed(streams: &[Stream], corner: usize) -> usize {
    let mut hash = 0u64;
    for stream in streams {
        let (words, rest) = stream.row(corner).as_chunks::<8>();
        for &word in words {
            hash = (hash.rotate_left(5) ^ u64::from_le_bytes(word)).wrapping_mul(SPREAD);
        }
        for &byte in rest {
            hash = (hash.rotate_left(5) ^ u64::from(byte)).wrapping_mul(SPREAD);
        }
    }
    (hash >> (64 - PLACES.trailing_zeros())) as usize
}

/// For each of the *corners* the first one of them with the same bytes in all *streams*.
fn section(streams: &[Stream], corners: Range<usize>, out: &mut [u32], table: &mut [u32]) {
    table.fill(EMPTY);
    for (corner, first) in corners.zip(out) {
        let mut place = mixed(streams, corner);
        *first = loop {
            let known = table[place];
            if known == EMPTY {
                table[place] = corner as u32;
                break corner as u32;
            }
            if streams.iter().all(|own| own.row(known as usize) == own.row(corner)) {
                break known;
            }
            place = (place + 1) % PLACES;
        };
    }
}

/// The same for all corners, each section for itself. None: a stream has other corners.
pub fn first_corners(streams: &[Stream], out: &mut [u32]) -> Option<()> {
    let fits = |own: &Stream| out.len().checked_mul(own.size) == Some(own.data.len());
    if streams.is_empty() || !streams.iter().all(fits) || u32::try_from(out.len()).is_err() {
        return None;
    }
    // Half of the processor: the picture goes on beside this.
    let workers = thread::available_parallelism().map_or(1, NonZero::get).div_ceil(2);
    let share = out.len().div_ceil(SECTION).div_ceil(workers).max(1) * SECTION;
    thread::scope(|scope| {
        for (number, part) in out.chunks_mut(share).enumerate() {
            scope.spawn(move || {
                let mut table = vec![EMPTY; PLACES];
                let mut start = number * share;
                for own in part.chunks_mut(SECTION) {
                    section(streams, start..start + own.len(), own, &mut table);
                    start += own.len();
                }
            });
        }
    });
    Some(())
}

/// For each of *count* corners the first one of its section that is the same in all *streams*:
/// *sizes* are the bytes of a corner in each.
///
/// # Safety
/// Every stream has *count* times its size in bytes, *out* room for *count* numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_first_corners(
    count: usize,
    streams: *const *const u8,
    sizes: *const usize,
    many: usize,
    out: *mut u32,
) -> i32 {
    guarded(|| {
        let (starts, sizes) = unsafe { (read(streams, many)?, read(sizes, many)?) };
        let mut found = Vec::with_capacity(many);
        for (&start, &size) in starts.iter().zip(sizes) {
            found.push(Stream { data: unsafe { read(start, count.checked_mul(size)?)? }, size });
        }
        first_corners(&found, unsafe { write(out, count)? })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(streams: &[Stream], count: usize) -> Vec<u32> {
        let mut out = vec![7; count];
        first_corners(streams, &mut out).unwrap();
        out
    }

    #[test]
    fn a_corner_is_the_first_one_like_it() {
        let data = [1, 1, 2, 2, 1, 1, 3, 3, 2, 2];
        assert_eq!(found(&[Stream { data: &data, size: 2 }], 5), [0, 1, 0, 3, 1]);
    }

    #[test]
    fn it_has_to_be_the_same_in_every_stream() {
        let (one, other) = ([1, 1, 1], [5, 6, 5]);
        let streams = [Stream { data: &one, size: 1 }, Stream { data: &other, size: 1 }];
        assert_eq!(found(&streams, 3), [0, 1, 0]);
    }

    #[test]
    fn no_corner_points_out_of_its_section() {
        let count = 5 * SECTION + 6;
        let data = vec![9u8; count];
        let out = found(&[Stream { data: &data, size: 1 }], count);
        assert!(
            out.iter().enumerate().all(|(at, &first)| { first as usize == at / SECTION * SECTION })
        );
    }

    #[test]
    fn many_different_ones_all_find_a_place() {
        let data: Vec<u8> = (0..SECTION as u32).flat_map(u32::to_le_bytes).collect();
        let out = found(&[Stream { data: &data, size: 4 }], SECTION);
        assert!(out.iter().enumerate().all(|(at, &first)| first as usize == at));
    }

    #[test]
    fn streams_of_other_lengths_are_refused() {
        assert!(first_corners(&[Stream { data: &[1, 2, 3], size: 2 }], &mut [0; 2]).is_none());
        assert!(first_corners(&[], &mut [0; 2]).is_none());
    }
}
