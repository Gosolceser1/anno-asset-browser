//! The codebooks that Wwise takes out of every sound file. The sound engine in the exe of each game has them: 598 packed
//! books one behind the other, and a table of 599 addresses, the start of each and the end of the last. The table is
//! found by that; no address of it is taken for granted.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use anno_files::program::Program;

use crate::bits::{Bits, Stop, broken, width};

const ADDRESSES: usize = 599;
/// No book is as long as this many bytes.
const LONGEST: u64 = 4096;
/// Codes up to this many bits are looked up at once.
const FAST: u32 = 10;

pub struct Book {
    pub dimensions: usize,
    /// *dimensions* numbers for each entry; empty: it has only entries.
    vectors: Vec<f64>,
    /// The only entry that is used, and how many bits it takes.
    single: Option<(u32, u32)>,
    fast_bits: u32,
    /// By the next bits: entry and length; a length of 0: a longer code.
    fast: Vec<(u32, u32)>,
    /// The longer codes: by length and bits.
    slow: HashMap<(u32, u32), u32>,
    slow_lengths: Vec<u32>,
    longest: u32,
}

impl Book {
    /// Of the packed form: the widths of its fields are those of ww2ogg. With it, how many bytes it takes.
    fn read(packed: &[u8]) -> Result<(Self, usize), Stop> {
        let mut from = Bits::new(packed);
        let dimensions = from.size(4)?;
        let entries = from.size(14)?;
        let mut lengths = vec![0; entries];
        if from.is_set()? {
            let (mut at, mut length) = (0, from.read(5)? + 1);
            while at < entries {
                let count = from.size(width(entries - at))?;
                let Some(own) = lengths.get_mut(at..at + count) else {
                    return broken("a codebook with too many entries");
                };
                own.fill(length);
                at += count;
                length += 1;
            }
        } else {
            let wide = from.read(3)?;
            let is_sparse = from.is_set()?;
            if !(1..=5).contains(&wide) {
                return broken("a codebook with lengths of no known width");
            }
            for length in &mut lengths {
                if !is_sparse || from.is_set()? {
                    *length = from.read(wide)? + 1;
                }
            }
        }
        let vectors =
            if from.is_set()? { vectors(&mut from, entries, dimensions)? } else { vec![] };
        // The table sizes each as its bits / 8 + 1 bytes.
        let size = from.place() / 8 + 1;
        Ok((Self::of(dimensions, &lengths, vectors)?, size))
    }

    fn of(dimensions: usize, lengths: &[u32], vectors: Vec<f64>) -> Result<Self, Stop> {
        let mut used = lengths.iter().enumerate().filter(|own| *own.1 > 0);
        let single = match (used.next(), used.next()) {
            (Some((entry, &length)), None) => Some((entry as u32, length)),
            _ => None,
        };
        let longest = lengths.iter().copied().max().unwrap_or(0);
        let fast_bits = longest.min(FAST);
        let mut own = Self {
            dimensions,
            vectors,
            single,
            fast_bits,
            fast: vec![(0, 0); 1 << fast_bits],
            slow: HashMap::new(),
            slow_lengths: Vec::new(),
            longest,
        };
        let Some(codes) = codes(lengths) else {
            return if single.is_some() {
                Ok(own)
            } else {
                broken("a codebook with too many codes")
            };
        };
        for (entry, code, length) in codes {
            let code = code.reverse_bits() >> (32 - length);
            if length <= fast_bits {
                let same = (code as usize..1 << fast_bits).step_by(1 << length);
                same.for_each(|at| own.fast[at] = (entry, length));
            } else {
                own.slow.insert((length, code), entry);
                own.slow_lengths.push(length);
            }
        }
        own.slow_lengths.sort_unstable();
        own.slow_lengths.dedup();
        Ok(own)
    }

    pub fn entry(&self, from: &mut Bits) -> Result<usize, Stop> {
        if let Some((entry, length)) = self.single {
            from.read(length)?;
            return Ok(entry as usize);
        }
        let (entry, length) = self.fast[from.peek(self.fast_bits) as usize];
        if length > 0 {
            from.read(length)?;
            return Ok(entry as usize);
        }
        for &length in &self.slow_lengths {
            if let Some(&entry) = self.slow.get(&(length, from.peek(length))) {
                from.read(length)?;
                return Ok(entry as usize);
            }
        }
        if from.left() < self.longest as usize { Err(Stop::End) } else { broken("no such code") }
    }

    pub fn vector(&self, from: &mut Bits) -> Result<&[f64], Stop> {
        let at = self.entry(from)? * self.dimensions;
        match self.vectors.get(at..at + self.dimensions) {
            Some(own) if !own.is_empty() => Ok(own),
            _ => broken("a codebook without the numbers that are asked for"),
        }
    }
}

fn float(raw: u32) -> f64 {
    let value = f64::from(raw & 0x1f_ffff) * 2_f64.powi((raw >> 21 & 0x3ff) as i32 - 788);
    if raw >> 31 == 1 { -value } else { value }
}

/// The largest number whose power *dimensions* is not above *entries*.
fn root(entries: usize, dimensions: usize) -> usize {
    let fits = |own: usize| own.checked_pow(dimensions as u32).is_some_and(|all| all <= entries);
    (1..=entries).take_while(|&own| dimensions > 0 && fits(own)).last().unwrap_or(0)
}

fn vectors(from: &mut Bits, entries: usize, dimensions: usize) -> Result<Vec<f64>, Stop> {
    let (least, step) = (float(from.read(32)?), float(from.read(32)?));
    let bits = from.read(4)? + 1;
    let adds_up = from.is_set()?;
    let count = root(entries, dimensions);
    let steps: Vec<f64> =
        (0..count).map(|_| from.read(bits).map(f64::from)).collect::<Result<_, _>>()?;
    let mut all = Vec::with_capacity(entries * dimensions);
    for entry in 0..entries {
        let (mut last, mut rest) = (0.0, entry);
        for _ in 0..dimensions {
            let value = steps[rest % count] * step + least + last;
            if adds_up {
                last = value;
            }
            all.push(value);
            rest /= count;
        }
    }
    Ok(all)
}

/// Entry, code and length, as the Vorbis specification gives the codes out (3.2.1). None: there are not enough.
fn codes(lengths: &[u32]) -> Option<Vec<(u32, u32, u32)>> {
    let mut free = [0_u32; 33];
    let mut all = Vec::new();
    for (entry, &length) in lengths.iter().enumerate().filter(|own| *own.1 > 0) {
        if all.is_empty() {
            (1..=length).for_each(|depth| free[depth as usize] = 1 << (32 - depth));
            all.push((entry as u32, 0, length));
            continue;
        }
        let depth = (1..=length).rev().find(|&depth| free[depth as usize] != 0)?;
        let value = std::mem::take(&mut free[depth as usize]);
        all.push((entry as u32, value >> (32 - length), length));
        (depth + 1..=length).for_each(|at| free[at as usize] = value + (1 << (32 - at)));
    }
    Some(all)
}

/// All books of a game, each unpacked when it is first used.
pub struct Library {
    packed: Vec<Vec<u8>>,
    read: Mutex<HashMap<usize, Arc<Book>>>,
}

impl Library {
    pub fn find(program: &Program) -> Option<Self> {
        let packed = program.rising(ADDRESSES, LONGEST, |own| {
            let piece = |two: &[u64]| {
                let size = (two[1] - two[0]) as usize;
                let own = program.read(two[0], size).filter(|own| own.len() == size)?;
                Book::read(&own).is_ok_and(|read| read.1 == size).then_some(own)
            };
            own.windows(2).map(piece).collect::<Option<Vec<_>>>()
        })?;
        Some(Self { packed, read: Mutex::default() })
    }

    pub fn len(&self) -> usize {
        self.packed.len()
    }

    pub fn is_empty(&self) -> bool {
        self.packed.is_empty()
    }

    pub fn get(&self, number: usize) -> Result<Arc<Book>, Stop> {
        let mut read = self.read.lock().unwrap_or_else(|own| own.into_inner());
        if let Some(own) = read.get(&number) {
            return Ok(own.clone());
        }
        let Some(packed) = self.packed.get(number) else {
            return broken("a codebook that the game does not have");
        };
        let own = Arc::new(Book::read(packed)?.0);
        read.insert(number, own.clone());
        Ok(own)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_given_out_as_the_specification_shows() {
        // The example of 3.2.1.
        let own = codes(&[2, 4, 4, 4, 4, 2, 3, 3]).unwrap();
        let codes: Vec<u32> = own.iter().map(|own| own.1).collect();
        assert_eq!(codes, [0b00, 0b0100, 0b0101, 0b0110, 0b0111, 0b10, 0b110, 0b111]);
        assert!(super::codes(&[1, 1, 1]).is_none());
    }

    #[test]
    fn roots_and_floats() {
        assert_eq!([root(81, 4), root(80, 4), root(7, 1), root(0, 2)], [3, 2, 7, 0]);
        assert_eq!([float(788 << 21 | 3), float(1 << 31 | 789 << 21 | 1)], [3.0, -2.0]);
    }
}
