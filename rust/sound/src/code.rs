//! Numbers in the instructions of a game's exe. Each place is given by its address in the build that was analysed and by
//! enough of its code to be found in another one; `??` is what may differ, and what is read.
use std::ops::Range;

use anno_files::program::Program;

pub struct Code {
    pub program: Program,
}

/// Some code, where it is, and its bytes.
pub struct Piece {
    at: u64,
    bytes: Vec<u8>,
}

impl Piece {
    /// The four bytes at that place in it.
    pub fn long(&self, at: usize) -> i64 {
        let own = self.bytes.get(at..at + 4).and_then(|own| own.try_into().ok());
        own.map_or(0, |own| i64::from(i32::from_le_bytes(own)))
    }

    pub fn wide(&self, at: usize) -> u64 {
        let own = self.bytes.get(at..at + 8).and_then(|own| own.try_into().ok());
        own.map_or(0, u64::from_le_bytes)
    }

    pub fn byte(&self, at: usize) -> u8 {
        self.bytes.get(at).copied().unwrap_or(0)
    }
}

impl Code {
    pub fn piece(&self, address: u64, pattern: &str) -> Result<Piece, String> {
        let found = self.program.located(address, pattern);
        let (at, bytes) = found.ok_or_else(|| format!("{address:#x}: NOT FOUND in the exe"))?;
        Ok(Piece { at, bytes })
    }

    /// The number whose first byte is that of the first `??`.
    pub fn number(&self, address: u64, pattern: &str) -> Result<i64, String> {
        Ok(self.piece(address, pattern)?.long(open(pattern)))
    }

    /// What stands where an instruction points to that has the first `??`, which end it.
    fn pointed<const N: usize>(&self, address: u64, pattern: &str) -> Result<[u8; N], String> {
        let open = open(pattern);
        self.there(&self.piece(address, pattern)?, open..open + 4)
    }

    /// What stands where an instruction in *piece* points to: with the first four bytes of *end*, which go to its last one.
    fn there<const N: usize>(&self, own: &Piece, end: Range<usize>) -> Result<[u8; N], String> {
        let there = (own.at + end.end as u64).checked_add_signed(own.long(end.start));
        let found = there.and_then(|there| self.program.exactly(there));
        found.ok_or_else(|| format!("{:#x}: no number there", own.at + end.start as u64))
    }

    /// The numbers to which the instructions of *piece* point whose last four bytes begin at those places.
    pub fn floats<const N: usize>(&self, own: &Piece, at: [usize; N]) -> Result<[f32; N], String> {
        let mut all = [0.0; N];
        for (number, at) in all.iter_mut().zip(at) {
            *number = self.float_at(own, at..at + 4)?;
        }
        Ok(all)
    }

    /// The same for one instruction that ends only at the end of *end*.
    pub fn float_at(&self, own: &Piece, end: Range<usize>) -> Result<f32, String> {
        Ok(f32::from_le_bytes(self.there(own, end)?))
    }

    /// Four numbers in a row, to which one instruction points.
    pub fn four(&self, own: &Piece, at: usize) -> Result<[f32; 4], String> {
        let all: [u8; 16] = self.there(own, at..at + 4)?;
        let one = |at: usize| f32::from_le_bytes([all[at], all[at + 1], all[at + 2], all[at + 3]]);
        Ok([one(0), one(4), one(8), one(12)])
    }

    /// The entries *numbers* of a table, four bytes each, to whose first one the instruction with the first `??` points.
    pub fn entries(&self, address: u64, pattern: &str, numbers: &[u8]) -> Result<Vec<u32>, String> {
        let (open, own) = (open(pattern), self.piece(address, pattern)?);
        let table = (own.at + open as u64 + 4).checked_add_signed(own.long(open));
        let one = |&number: &u8| {
            let there = table.and_then(|own| self.program.exactly(own + 4 * u64::from(number)));
            there.map(u32::from_le_bytes).ok_or_else(|| format!("{address:#x}: no table there"))
        };
        numbers.iter().map(one).collect()
    }

    /// A whole number of two bytes.
    pub fn short(&self, address: u64, pattern: &str) -> Result<usize, String> {
        Ok(u16::from_le_bytes(self.pointed(address, pattern)?).into())
    }

    /// A whole number of four bytes.
    pub fn whole(&self, address: u64, pattern: &str) -> Result<usize, String> {
        Ok(u32::from_le_bytes(self.pointed(address, pattern)?) as usize)
    }

    pub fn float(&self, address: u64, pattern: &str) -> Result<f64, String> {
        Ok(f64::from(f32::from_le_bytes(self.pointed(address, pattern)?)))
    }

    pub fn double(&self, address: u64, pattern: &str) -> Result<f64, String> {
        Ok(f64::from_le_bytes(self.pointed(address, pattern)?))
    }
}

/// The place of the first `??` in a pattern without spaces.
fn open(pattern: &str) -> usize {
    pattern.find("??").unwrap_or(0) / 2
}
