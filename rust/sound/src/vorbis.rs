//! Decodes the sound files of both games (.wem): Vorbis I, whose setup Wwise shortens and whose codebooks are in the
//! exe (books.rs). A packet has two bytes for its size and nothing else before it; what kind the blocks beside a long
//! one have is taken from the packets beside it.
use std::sync::Arc;

use crate::bits::{Bits, Stop, broken, width};
use crate::books::{Book, Library};
use crate::transform::{Transform, window};

/// What the multiplier of a floor stands for (Vorbis I, 7.2.3).
const RANGES: [i32; 4] = [256, 128, 86, 64];
/// The first number of the table in 10.1; the table is a geometric series up to 1.
const FAINTEST: f64 = 1.064_986_3e-7;
const STAGES: usize = 8;

struct Class {
    dimensions: usize,
    /// How many bits choose one of *books*.
    bits: u32,
    master: usize,
    books: Vec<Option<usize>>,
}

struct Floor {
    /// The class of each part.
    parts: Vec<usize>,
    classes: Vec<Class>,
    multiplier: i32,
    places: Vec<i32>,
    /// The nearest places before each that lie below and above it.
    beside: Vec<(usize, usize)>,
    /// Their numbers from the lowest up.
    order: Vec<usize>,
}

struct Residue {
    kind: u32,
    begin: usize,
    end: usize,
    size: usize,
    classes: usize,
    class_book: usize,
    books: Vec<[Option<usize>; STAGES]>,
}

struct Mapping {
    /// Pairs of channels: magnitude and angle.
    coupled: Vec<(usize, usize)>,
    /// The part of the mapping that each channel belongs to.
    part_of: Vec<usize>,
    /// Floor and residue of each part.
    parts: Vec<(usize, usize)>,
}

/// What the head of the file says about the packets.
pub struct Head<'a> {
    pub channels: usize,
    /// How many samples each channel has.
    pub samples: usize,
    /// Short and long.
    pub blocks: [usize; 2],
    pub setup: &'a [u8],
    pub packets: &'a [u8],
}

pub struct Decoder<'a> {
    head: Head<'a>,
    books: Vec<Arc<Book>>,
    floors: Vec<Floor>,
    residues: Vec<Residue>,
    mappings: Vec<Mapping>,
    /// Whether its blocks are long, and its mapping.
    modes: Vec<(bool, usize)>,
    transforms: [Transform; 2],
    /// That of the short blocks, and four of the long ones by what is beside them.
    windows: Vec<Vec<f64>>,
    levels: Vec<f64>,
    /// Packets that ran out early, and those of which a byte or more was left: both hint at a wrong reading.
    pub early: usize,
    pub unread: usize,
}

fn many<T>(
    from: &mut Bits,
    bits: u32,
    mut read: impl FnMut(&mut Bits) -> Result<T, Stop>,
) -> Result<Vec<T>, Stop> {
    (0..=from.read(bits)?).map(|_| read(from)).collect()
}

impl<'a> Decoder<'a> {
    pub fn new(head: Head<'a>, library: &Library) -> Result<Self, String> {
        Self::set_up(head, library).map_err(Stop::told)
    }

    fn set_up(head: Head<'a>, library: &Library) -> Result<Self, Stop> {
        let mut from = Bits::new(head.setup);
        let books = many(&mut from, 8, |from| library.get(from.size(10)?))?;
        let floors = many(&mut from, 6, Floor::read)?;
        let residues = many(&mut from, 6, Residue::read)?;
        let mappings = many(&mut from, 6, |from| Mapping::read(from, head.channels))?;
        let modes = many(&mut from, 6, |from| Ok((from.is_set()?, from.size(8)?)))?;
        let fits = |own: &Mapping| {
            own.parts.iter().all(|own| own.0 < floors.len() && own.1 < residues.len())
                && own.part_of.iter().all(|&own_part| own_part < own.parts.len())
                && own.coupled.iter().all(|own| own.0.max(own.1) < head.channels && own.0 != own.1)
        };
        let is_known = |book: &Option<usize>| book.is_none_or(|own| own < books.len());
        let floor_fits = |own: &Floor| {
            let mut classes = own.classes.iter();
            classes.all(|own| own.master < books.len() && own.books.iter().all(is_known))
        };
        let residue_fits = |own: &Residue| {
            own.class_book < books.len()
                && books[own.class_book].dimensions > 0
                && own.books.iter().flatten().all(is_known)
        };
        let is_whole = mappings.iter().all(fits)
            && floors.iter().all(floor_fits)
            && residues.iter().all(residue_fits)
            && modes.iter().all(|own| own.1 < mappings.len())
            && head.blocks.iter().all(|&size| size.is_power_of_two() && size >= 8);
        if !is_whole {
            return broken("its setup names what it does not have");
        }
        let transforms = head.blocks.map(Transform::new);
        let [short, long] = head.blocks;
        let mut windows = vec![window(short, short, [false; 2])];
        for sides in [[false, false], [false, true], [true, false], [true, true]] {
            windows.push(window(long, short, sides));
        }
        let step = FAINTEST.powf(-1.0 / 255.0);
        let levels = (0..256).map(|own| step.powi(own - 255)).collect();
        Ok(Self {
            head,
            books,
            floors,
            residues,
            mappings,
            modes,
            transforms,
            windows,
            levels,
            early: 0,
            unread: 0,
        })
    }

    fn packets(&self) -> Result<Vec<&'a [u8]>, String> {
        let mut rest = self.head.packets;
        let mut all = Vec::new();
        while let Some((size, after)) = rest.split_first_chunk() {
            let size = usize::from(u16::from_le_bytes(*size));
            let own = after.get(..size).ok_or("a packet runs past the end")?;
            all.push(own);
            rest = &after[size..];
        }
        Ok(all)
    }

    /// The samples of all channels in turn.
    pub fn decode(&mut self) -> Result<Vec<i16>, String> {
        let packets = self.packets()?;
        // Never less than one bit: the files of 117 with a single mode have it too.
        let bits = width(self.modes.len() - 1).max(1);
        let mode_of = |own: &[u8]| own.first().map(|own| usize::from(own & ((1 << bits) - 1)));
        let all = self.head.samples * self.head.channels;
        let mut out = Vec::with_capacity(all.min(1 << 26));
        let mut last: Option<Vec<Vec<f64>>> = None;
        let mut was_long = false;
        for (number, packet) in packets.iter().enumerate() {
            let Some(mode) = mode_of(packet) else { continue };
            let is_long = self.modes.get(mode).ok_or("a packet of a mode that is not there")?.0;
            let next = packets.get(number + 1).and_then(|own| mode_of(own));
            let is_next_long = next.and_then(|own| self.modes.get(own)).is_some_and(|own| own.0);
            let block = self.block(packet, bits, mode, [was_long, is_next_long]);
            let block = block.map_err(Stop::told)?;
            if let Some(last) = &last {
                add(&mut out, last, &block);
            }
            last = Some(block);
            was_long = is_long;
            if out.len() >= all {
                break;
            }
        }
        out.truncate(all);
        Ok(out)
    }

    fn block(
        &mut self,
        packet: &[u8],
        mode_bits: u32,
        mode: usize,
        sides: [bool; 2],
    ) -> Result<Vec<Vec<f64>>, Stop> {
        let mut from = Bits::new(packet);
        from.read(mode_bits)?;
        let (is_long, mapping) = self.modes[mode];
        let size = self.head.blocks[usize::from(is_long)];
        let half = size / 2;
        let mapping = &self.mappings[mapping];
        let channels = self.head.channels;
        let mut curves: Vec<Option<Vec<f64>>> = Vec::with_capacity(channels);
        for &part in &mapping.part_of {
            let floor = &self.floors[mapping.parts[part].0];
            let heights = match floor.heights(&mut from, &self.books) {
                Err(Stop::End) => None,
                own => own?,
            };
            curves.push(heights.map(|own| floor.curve(&own, half, &self.levels)));
        }
        let mut is_silent: Vec<bool> = curves.iter().map(Option::is_none).collect();
        for &(one, other) in &mapping.coupled {
            if !is_silent[one] || !is_silent[other] {
                (is_silent[one], is_silent[other]) = (false, false);
            }
        }
        let mut spectra = vec![vec![0.0; half]; channels];
        for (number, &(_, residue)) in mapping.parts.iter().enumerate() {
            let is_member = |own: &usize| mapping.part_of[*own] == number;
            let members: Vec<usize> = (0..channels).filter(is_member).collect();
            let residue = &self.residues[residue];
            match residue.read_all(&mut from, &self.books, &mut spectra, &members, &is_silent) {
                Err(Stop::End) => self.early += 1,
                own => own?,
            }
        }
        self.unread += usize::from(from.left() >= 8);
        for &(magnitude, angle) in mapping.coupled.iter().rev() {
            for at in 0..half {
                let (m, a) = (spectra[magnitude][at], spectra[angle][at]);
                let (one, other) = match (m > 0.0, a > 0.0) {
                    (true, true) => (m, m - a),
                    (true, false) => (m + a, m),
                    (false, true) => (m, m + a),
                    (false, false) => (m - a, m),
                };
                (spectra[magnitude][at], spectra[angle][at]) = (one, other);
            }
        }
        let beside = 1 + 2 * usize::from(sides[0]) + usize::from(sides[1]);
        let window = &self.windows[if is_long { beside } else { 0 }];
        let transform = &self.transforms[usize::from(is_long)];
        let sound = |(spectrum, curve): (Vec<f64>, Option<Vec<f64>>)| {
            let Some(curve) = curve else { return vec![0.0; size] };
            let own: Vec<f64> = spectrum.iter().zip(curve).map(|(own, by)| own * by).collect();
            transform.samples(&own).into_iter().zip(window).map(|(own, by)| own * by).collect()
        };
        Ok(spectra.into_iter().zip(curves).map(sound).collect())
    }
}

/// Add what two blocks have in common: from the middle of the one to the middle of the other.
fn add(out: &mut Vec<i16>, last: &[Vec<f64>], block: &[Vec<f64>]) {
    let (before, size) = (last[0].len(), block[0].len());
    let own = |all: &[f64], at: isize| {
        usize::try_from(at).ok().and_then(|at| all.get(at)).copied().unwrap_or(0.0)
    };
    let shift = (size / 4) as isize - (3 * before / 4) as isize;
    for at in before / 2..3 * before / 4 + size / 4 {
        for (one, other) in last.iter().zip(block) {
            let value = own(one, at as isize) + own(other, at as isize + shift);
            out.push((value * 32767.0).round_ties_even() as i16);
        }
    }
}

impl Floor {
    fn read(from: &mut Bits) -> Result<Self, Stop> {
        let parts: Vec<usize> =
            (0..from.read(5)?).map(|_| from.size(4)).collect::<Result<_, _>>()?;
        let mut classes = Vec::new();
        for _ in 0..parts.iter().max().map_or(0, |own| own + 1) {
            let dimensions = from.size(3)? + 1;
            let bits = from.read(2)?;
            let master = if bits > 0 { from.size(8)? } else { 0 };
            let books = (0..1 << bits).map(|_| from.size(8).map(|own| own.checked_sub(1)));
            let books = books.collect::<Result<_, _>>()?;
            classes.push(Class { dimensions, bits, master, books });
        }
        let multiplier = from.read(2)? as i32 + 1;
        let bits = from.read(4)?;
        let mut places = vec![0, 1 << bits];
        for &part in &parts {
            for _ in 0..classes[part].dimensions {
                places.push(from.read(bits)? as i32);
            }
        }
        let mut beside = vec![(0, 0); 2];
        for (at, &own) in places.iter().enumerate().skip(2) {
            let before = || places[..at].iter().enumerate();
            // Of two at one place the first.
            let low = before().rev().filter(|one| *one.1 < own).max_by_key(|one| one.1);
            let high = before().filter(|one| *one.1 > own).min_by_key(|one| one.1);
            let (Some(low), Some(high)) = (low, high) else {
                return broken("a floor with a place outside its ends");
            };
            beside.push((low.0, high.0));
        }
        let mut order: Vec<usize> = (0..places.len()).collect();
        order.sort_by_key(|&own| places[own]);
        Ok(Self { parts, classes, multiplier, places, beside, order })
    }

    /// None: the channel is silent in this block.
    fn heights(&self, from: &mut Bits, books: &[Arc<Book>]) -> Result<Option<Vec<i32>>, Stop> {
        if !from.is_set()? {
            return Ok(None);
        }
        let bits = width(RANGES[self.multiplier as usize - 1] as usize - 1);
        let mut all = vec![from.read(bits)? as i32, from.read(bits)? as i32];
        for &part in &self.parts {
            let own = &self.classes[part];
            let mut choice = if own.bits > 0 { books[own.master].entry(from)? } else { 0 };
            for _ in 0..own.dimensions {
                let book = own.books[choice & ((1 << own.bits) - 1)];
                choice >>= own.bits;
                all.push(book.map_or(Ok(0), |book| books[book].entry(from))? as i32);
            }
        }
        Ok(Some(all))
    }

    /// How loud each frequency is.
    fn curve(&self, heights: &[i32], half: usize, levels: &[f64]) -> Vec<f64> {
        let range = RANGES[self.multiplier as usize - 1];
        let mut found = heights.to_vec();
        let mut is_used = vec![false; found.len()];
        is_used[..2].fill(true);
        for at in 2..found.len() {
            let (low, high) = self.beside[at];
            let across = self.places[high] - self.places[low];
            let up = found[high] - found[low];
            let part = up.abs() * (self.places[at] - self.places[low]) / across;
            let guess = found[low] + if up < 0 { -part } else { part };
            let value = heights[at];
            let (above, below) = (range - guess, guess);
            found[at] = match value {
                0 => guess,
                _ if value >= 2 * above.min(below) && above > below => value - below + guess,
                _ if value >= 2 * above.min(below) => guess - value + above - 1,
                _ if value & 1 == 1 => guess - (value + 1) / 2,
                _ => guess + value / 2,
            };
            if value != 0 {
                [low, high, at].into_iter().for_each(|own| is_used[own] = true);
            }
        }
        let mut drawn = vec![0; half];
        let mut last = (0, found[self.order[0]] * self.multiplier);
        for &at in self.order[1..].iter().filter(|&&at| is_used[at]) {
            let next = (self.places[at], found[at] * self.multiplier);
            line(last, next, &mut drawn);
            last = next;
        }
        line(last, (half as i32, last.1), &mut drawn);
        drawn.into_iter().map(|own| levels[own.clamp(0, 255) as usize]).collect()
    }
}

fn line(from: (i32, i32), to: (i32, i32), drawn: &mut [i32]) {
    let (up, across) = (to.1 - from.1, to.0 - from.0);
    if across <= 0 {
        return;
    }
    let base = up / across;
    let step = if up < 0 { base - 1 } else { base + 1 };
    let rest = up.abs() - base.abs() * across;
    let (mut height, mut error) = (from.1, 0);
    for at in from.0..to.0.min(drawn.len() as i32) {
        if at > from.0 {
            error += rest;
            let is_over = error >= across;
            error -= if is_over { across } else { 0 };
            height += if is_over { step } else { base };
        }
        drawn[at as usize] = height;
    }
}

impl Residue {
    fn read(from: &mut Bits) -> Result<Self, Stop> {
        let kind = from.read(2)?;
        if kind > 2 {
            return broken("a residue of a kind that is not known");
        }
        let (begin, end) = (from.size(24)?, from.size(24)?);
        let size = from.size(24)? + 1;
        let classes = from.size(6)? + 1;
        let class_book = from.size(8)?;
        let mut stages = Vec::new();
        for _ in 0..classes {
            let low = from.read(3)?;
            let high = if from.is_set()? { from.read(5)? } else { 0 };
            stages.push(high << 3 | low);
        }
        let mut books = Vec::new();
        for own in stages {
            let mut all = [None; STAGES];
            for (stage, book) in all.iter_mut().enumerate() {
                if own >> stage & 1 == 1 {
                    *book = Some(from.size(8)?);
                }
            }
            books.push(all);
        }
        Ok(Self { kind, begin, end, size, classes, class_book, books })
    }

    fn read_all(
        &self,
        from: &mut Bits,
        books: &[Arc<Book>],
        spectra: &mut [Vec<f64>],
        members: &[usize],
        is_silent: &[bool],
    ) -> Result<(), Stop> {
        let heard: Vec<usize> = members.iter().copied().filter(|&own| !is_silent[own]).collect();
        if heard.is_empty() {
            return Ok(());
        }
        if self.kind != 2 {
            return self.parts(from, books, spectra, &heard);
        }
        let half = spectra[0].len();
        let mut all = [vec![0.0; half * members.len()]];
        let read = self.parts(from, books, &mut all, &[0]);
        for (number, own) in all[0].iter().enumerate() {
            spectra[members[number % members.len()]][number / members.len()] += own;
        }
        read
    }

    fn parts(
        &self,
        from: &mut Bits,
        books: &[Arc<Book>],
        spectra: &mut [Vec<f64>],
        heard: &[usize],
    ) -> Result<(), Stop> {
        let length = spectra[0].len();
        let (begin, end) = (self.begin.min(length), self.end.min(length));
        let count = end.saturating_sub(begin) / self.size;
        let class_book = &books[self.class_book];
        let per_word = class_book.dimensions;
        let mut classes = vec![vec![0; count + per_word]; heard.len()];
        for stage in 0..STAGES {
            for first in (0..count).step_by(per_word) {
                if stage == 0 {
                    for own in &mut classes {
                        let mut word = class_book.entry(from)?;
                        for at in (first..first + per_word).rev() {
                            own[at] = word % self.classes;
                            word /= self.classes;
                        }
                    }
                }
                for part in first..(first + per_word).min(count) {
                    for (classes, &channel) in classes.iter().zip(heard) {
                        let Some(book) = self.books[classes[part]][stage] else { continue };
                        let start = begin + part * self.size;
                        let own = &mut spectra[channel][start..start + self.size];
                        self.part(from, &books[book], own)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn part(&self, from: &mut Bits, book: &Book, own: &mut [f64]) -> Result<(), Stop> {
        if self.kind == 0 {
            let step = own.len() / book.dimensions.max(1);
            for at in 0..step {
                for (number, value) in book.vector(from)?.iter().enumerate() {
                    own[at + number * step] += value;
                }
            }
            return Ok(());
        }
        let mut at = 0;
        while at < own.len() {
            for value in book.vector(from)? {
                if let Some(own) = own.get_mut(at) {
                    *own += value;
                }
                at += 1;
            }
        }
        Ok(())
    }
}

impl Mapping {
    fn read(from: &mut Bits, channels: usize) -> Result<Self, Stop> {
        let parts = if from.is_set()? { from.read(4)? + 1 } else { 1 };
        let mut coupled = Vec::new();
        if from.is_set()? {
            let bits = width(channels - 1);
            for _ in 0..=from.read(8)? {
                coupled.push((from.size(bits)?, from.size(bits)?));
            }
        }
        if from.read(2)? != 0 {
            return broken("a mapping with bits that have to be 0");
        }
        let part = |_| if parts > 1 { from.size(4) } else { Ok(0) };
        let part_of = (0..channels).map(part).collect::<Result<_, _>>()?;
        let mut own = Vec::new();
        for _ in 0..parts {
            from.read(8)?;
            own.push((from.size(8)?, from.size(8)?));
        }
        Ok(Self { coupled, part_of, parts: own })
    }
}
