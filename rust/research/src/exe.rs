//! A Windows program file: its sections and functions.
use std::ops::Range;
use std::path::Path;
use std::thread;

use crate::decode::Code;

const EXECUTABLE: u32 = 0x2000_0000; // IMAGE_SCN_MEM_EXECUTE
const WRITABLE: u32 = 0x8000_0000; // IMAGE_SCN_MEM_WRITE
const CHAINED: u8 = 4; // UNW_FLAG_CHAININFO
const LEAF_REACH: u64 = 1 << 16;
const PART: usize = 1 << 22; // bytes that one thread looks through at a time

/// The part of a section that is in the file. Its name says nothing about what is in it
/// (117 has code in ".rdata"); the flags of the header do.
pub struct Section {
    pub name: String,
    pub start: u64,
    pub size: usize,
    pub offset: usize,
    pub is_code: bool,
    pub is_writable: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Unwind {
    start: u64,
    end: u64,
    record: u64,
}

pub struct Exe {
    pub data: Vec<u8>,
    pub base: u64,
    /// Behind the last address that it has when it runs: what only then is filled is not in the file.
    pub end: u64,
    pub sections: Vec<Section>,
    functions: Vec<Unwind>,
}

pub fn number<const N: usize>(data: &[u8], at: usize) -> Option<[u8; N]> {
    data.get(at..at.checked_add(N)?)?.try_into().ok()
}

fn u16_at(data: &[u8], at: usize) -> Option<usize> {
    number(data, at).map(|bytes| usize::from(u16::from_le_bytes(bytes)))
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    number(data, at).map(u32::from_le_bytes)
}

impl Exe {
    pub fn open(path: &Path) -> Result<Self, String> {
        let data = std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
        Self::parse(data).ok_or_else(|| format!("{}: not a 64-bit program file", path.display()))
    }

    pub fn parse(data: Vec<u8>) -> Option<Self> {
        let header = u32_at(&data, 0x3C)? as usize;
        let count = u16_at(&data, header + 6)?;
        let optional = header + 24;
        let table = optional + u16_at(&data, header + 20)?;
        let base = u64::from_le_bytes(number(&data, optional + 24)?);
        let sections = (0..count)
            .map(|index| {
                let at = table + index * 40;
                let flags = u32_at(&data, at + 36)?;
                Some(Section {
                    name: String::from_utf8_lossy(data.get(at..at + 8)?)
                        .trim_end_matches('\0')
                        .into(),
                    start: base + u64::from(u32_at(&data, at + 12)?),
                    size: u32_at(&data, at + 16)? as usize,
                    offset: u32_at(&data, at + 20)? as usize,
                    is_code: flags & EXECUTABLE != 0,
                    is_writable: flags & WRITABLE != 0,
                })
            })
            .collect::<Option<_>>()?;
        let end = base + u64::from(u32_at(&data, optional + 56)?);
        let mut exe = Self { data, base, end, sections, functions: Vec::new() };
        let place = optional + 112 + 3 * 8; // the exception directory
        let first = exe.offset(base + u64::from(u32_at(&exe.data, place)?))?;
        let length = u32_at(&exe.data, place + 4)? as usize;
        exe.functions = exe
            .data
            .get(first..first + length)?
            .as_chunks::<12>()
            .0
            .iter()
            .filter_map(|one| exe.unwind(one))
            .filter(|one| one.start != base)
            .collect();
        exe.functions.sort_unstable();
        Some(exe)
    }

    fn unwind(&self, bytes: &[u8]) -> Option<Unwind> {
        let address = |at| u32_at(bytes, at).map(|value| self.base + u64::from(value));
        Some(Unwind { start: address(0)?, end: address(4)?, record: address(8)? })
    }

    /// A program of nothing but this code, 0x1000 behind its begin.
    pub fn of_code(code: &[u8]) -> Self {
        let mut data = code.to_vec();
        data.extend([0xCC; 16]);
        let section = Section {
            name: ".text".into(),
            start: 0x1_4000_1000,
            size: data.len(),
            offset: 0,
            is_code: true,
            is_writable: false,
        };
        let (base, end) = (0x1_4000_0000, section.start + data.len() as u64);
        Self { data, base, end, sections: vec![section], functions: Vec::new() }
    }

    /// Takes everything for no code that stands behind the first part of the code. How many functions that are.
    pub fn first_code(&mut self) -> usize {
        for own in self.sections.iter_mut().filter(|own| own.is_code).skip(1) {
            own.is_code = false;
        }
        let all = std::mem::take(&mut self.functions);
        let before = all.len();
        self.functions = all.into_iter().filter(|own| self.in_code(own.start)).collect();
        before - self.functions.len()
    }

    pub fn section(&self, address: u64) -> Option<&Section> {
        self.sections.iter().find(|one| (one.start..one.start + one.size as u64).contains(&address))
    }

    /// Where *address* is in the file.
    pub fn offset(&self, address: u64) -> Option<usize> {
        self.section(address).map(|one| one.offset + (address - one.start) as usize)
    }

    pub fn in_code(&self, address: u64) -> bool {
        self.section(address).is_some_and(|one| one.is_code)
    }

    /// The parts of the function around *address*, the one with its start first; none for a
    /// leaf function, which has no unwind entry. A part names the one before it.
    pub fn function(&self, address: u64) -> Vec<(u64, u64)> {
        let index = self.functions.partition_point(|one| one.start <= address);
        let Some(mut part) =
            index.checked_sub(1).map(|index| self.functions[index]).filter(|one| address < one.end)
        else {
            return Vec::new();
        };
        let mut parts = vec![(part.start, part.end)];
        while let Some(before) = self.part_before(part).filter(|_| parts.len() < 64) {
            part = before;
            parts.push((part.start, part.end));
        }
        parts.reverse();
        parts
    }

    fn part_before(&self, part: Unwind) -> Option<Unwind> {
        let at = self.offset(part.record)?;
        if self.data.get(at)? >> 3 & CHAINED == 0 {
            return None;
        }
        let codes = usize::from(*self.data.get(at + 2)?);
        let at = at + 4 + 2 * codes.next_multiple_of(2);
        self.unwind(self.data.get(at..at + 12)?)
    }

    /// Where each function begins that has an entry.
    pub fn starts(&self) -> Vec<u64> {
        let is_first = |one: &&Unwind| self.part_before(**one).is_none();
        self.functions.iter().filter(is_first).map(|one| one.start).collect()
    }

    /// The first and last address of every part of a function that has an entry.
    #[cfg(test)]
    pub fn parts(&self) -> impl Iterator<Item = (u64, u64)> + '_ {
        self.functions.iter().map(|one| (one.start, one.end))
    }

    /// Where the code at *address* goes on, if it is nothing but a jump.
    pub fn jump(&self, address: u64) -> Option<u64> {
        let at = self.offset(address).filter(|_| self.in_code(address))?;
        let there = i32::from_le_bytes(number(&self.data, at + 1)?);
        (self.data[at] == 0xE9).then(|| (address + 5).wrapping_add_signed(i64::from(there)))
    }

    /// The start of the function around *address*. A leaf function begins behind the padding or
    /// the function before it.
    pub fn owner(&self, address: u64) -> u64 {
        if let Some(&(start, _)) = self.function(address).first() {
            return start;
        }
        let Some(at) = self.offset(address) else { return address };
        let before = self.functions.partition_point(|one| one.start <= address);
        let reach = before
            .checked_sub(1)
            .map_or(LEAF_REACH, |one| address - self.functions[one].end)
            .min(LEAF_REACH) as usize;
        let inside = &self.data[at.saturating_sub(reach)..at];
        let own = inside
            .windows(2)
            .rposition(|two| two == [0xCC, 0xCC])
            .map_or(inside.len(), |padding| inside.len() - padding - 2);
        // One byte of padding alone is padding too: the function begins behind it.
        let filler = inside[inside.len() - own..].iter().take_while(|one| **one == 0xCC).count();
        address - (own - filler) as u64
    }

    /// Every part of the function around *address*, also the later ones.
    pub fn whole_function(&self, address: u64) -> Vec<(u64, u64)> {
        let Some(&first) = self.function(address).first() else { return self.leaf(address) };
        let index = self.functions.partition_point(|one| one.start < first.0);
        self.functions[index..]
            .iter()
            .map(|one| (one.start, one.end))
            .take_while(|one| self.function(one.0).first() == Some(&first))
            .collect()
    }

    /// A leaf function goes up to the padding or the next function.
    fn leaf(&self, address: u64) -> Vec<(u64, u64)> {
        let Some(at) = self.offset(address).filter(|_| self.in_code(address)) else {
            return Vec::new();
        };
        let next = self.functions.partition_point(|one| one.start <= address);
        let size = self.functions.get(next).map_or(LEAF_REACH, |one| one.start - address) as usize;
        let inside = &self.data[at..(at + size).min(self.data.len())];
        // Padding counts only where an instruction begins: a number can hold the same bytes.
        let mut end = 0;
        while end < inside.len() && inside[end] != 0xCC {
            match Code::read(&inside[end..]) {
                Some(code) => end += code.length,
                None => {
                    let rest = inside[end..].windows(2).position(|two| two == [0xCC, 0xCC]);
                    end = rest.map_or(inside.len(), |more| end + more);
                    break;
                }
            }
        }
        let end = if end == 0 { size } else { end.min(inside.len()) };
        vec![(address, address + end as u64)]
    }

    /// What *look* finds in the code, or in the data, in the order of the file. It gets a range
    /// of the file and the first offset and address of the section around it; what it finds has
    /// to begin in that range. All cores look.
    pub fn search<T: Send>(
        &self,
        code: bool,
        look: impl Fn(Range<usize>, &Section) -> Vec<T> + Sync,
    ) -> Vec<T> {
        let parts: Vec<(Range<usize>, &Section)> = self
            .sections
            .iter()
            .filter(|one| one.is_code == code)
            .flat_map(|one| {
                let end = (one.offset + one.size).min(self.data.len());
                (one.offset..end).step_by(PART).map(move |from| (from..(from + PART).min(end), one))
            })
            .collect();
        let cores = thread::available_parallelism().map_or(1, |cores| cores.get());
        let look = &look;
        thread::scope(|scope| {
            let running: Vec<_> = parts
                .chunks(parts.len().div_ceil(cores).max(1))
                .map(|mine| {
                    scope.spawn(move || {
                        mine.iter()
                            .flat_map(|(range, section)| look(range.clone(), section))
                            .collect::<Vec<T>>()
                    })
                })
                .collect();
            running.into_iter().flat_map(|one| one.join().expect("a search")).collect()
        })
    }

    /// The addresses of the bytes *pattern* in the code, or in the data.
    pub fn find(&self, pattern: &[u8], code: bool) -> Vec<u64> {
        let Some(&first) = pattern.first() else { return Vec::new() };
        self.search(code, |range, section| {
            let end = section.offset + section.size;
            range
                .filter(|&at| {
                    self.data[at] == first
                        && at + pattern.len() <= end
                        && self.data[at..].starts_with(pattern)
                })
                .map(|at| section.start + (at - section.offset) as u64)
                .collect()
        })
    }
}
