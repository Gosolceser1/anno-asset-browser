//! Bytes of which some may be anything, as our code names a place in an exe: `488b01ba????????ff5018`.
use crate::exe::{Exe, number};
use crate::leads;

/// So many bytes have to be given, else everything fits.
const LEAST: usize = 3;

/// None: any byte.
#[derive(Debug, PartialEq)]
pub struct Pattern(Vec<Option<u8>>);

impl Pattern {
    /// Spaces between the bytes do not count.
    pub fn of(text: &str) -> Result<Self, String> {
        let letters: Vec<char> = text.chars().filter(|own| !own.is_whitespace()).collect();
        let digit = |own: char| own.to_digit(16).map(|own| own as u8);
        let one = |two: &[char]| match *two {
            ['?', '?'] => Some(None),
            [high, low] => Some(Some(digit(high)? << 4 | digit(low)?)),
            _ => None,
        };
        let bytes: Option<Vec<_>> = letters.chunks(2).map(one).collect();
        let bytes = bytes.ok_or_else(|| format!("{text}: wanted are bytes like 488b05????????"))?;
        match bytes.iter().flatten().count() {
            0..LEAST => Err(format!("{text}: at least {LEAST} known bytes are needed")),
            _ => Ok(Self(bytes)),
        }
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    fn fits(&self, data: &[u8]) -> bool {
        data.len() >= self.0.len()
            && self.0.iter().zip(data).all(|(own, byte)| own.is_none_or(|own| own == *byte))
    }

    /// The first four known bytes that stand together, and how far inside.
    pub fn anchor(&self) -> Option<(usize, [u8; 4])> {
        self.0.windows(4).enumerate().find_map(|(at, own)| match own {
            [Some(a), Some(b), Some(c), Some(d)] => Some((at, [*a, *b, *c, *d])),
            _ => None,
        })
    }

    /// Does it stand at *address*?
    pub fn is_at(&self, exe: &Exe, address: u64) -> bool {
        exe.offset(address).is_some_and(|at| self.fits(&exe.data[at..]))
    }

    /// Where the code of an exe fits.
    pub fn places(&self, exe: &Exe) -> Vec<u64> {
        exe.search(true, |range, section| {
            let end = (section.offset + section.size).min(exe.data.len());
            range
                .filter(|&at| self.fits(&exe.data[at..end]))
                .map(|at| section.start + (at - section.offset) as u64)
                .collect()
        })
    }

    /// Where its open parts of four bytes begin.
    fn gaps(&self) -> Vec<usize> {
        let mut found = Vec::new();
        let mut at = 0;
        while at < self.0.len() {
            let size = self.0[at..].iter().take_while(|own| own.is_none()).count();
            found.extend((0..size / 4).map(|own| at + 4 * own));
            at += size.max(1);
        }
        found
    }

    /// What stands in the open parts at *address*: where the instruction leads, else the number.
    pub fn told(&self, exe: &Exe, address: u64) -> Vec<String> {
        let Some(at) = exe.offset(address) else { return Vec::new() };
        let one = |gap: usize| {
            let leads = leads::target(&exe.data, at + gap, address + gap as u64);
            if let Some((_, there)) = leads.filter(|own| exe.section(own.1).is_some()) {
                return Some(format!("-> {there:#x}"));
            }
            let own = i32::from_le_bytes(number(&exe.data, at + gap)?);
            Some(format!("{own} ({own:#x})"))
        };
        self.gaps().into_iter().filter_map(one).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::Pattern;

    #[test]
    fn bytes_and_open_parts() {
        let own = Pattern::of("48 8b01ba???????? ff50??").unwrap();
        assert!(own.fits(&[0x48, 0x8B, 1, 0xBA, 1, 2, 3, 4, 0xFF, 0x50, 0x18, 9]));
        assert!(!own.fits(&[0x48, 0x8B, 1, 0xBA, 1, 2, 3, 4, 0xFF, 0x51, 0x18]));
        assert!(!own.fits(&[0x48, 0x8B, 1, 0xBA, 1, 2, 3, 4, 0xFF, 0x50]));
        assert_eq!((own.gaps(), own.len()), (vec![4], 11));
        assert_eq!(Pattern::of("aa????????????????bbcc").unwrap().gaps(), [1, 5]);
        assert!(Pattern::of("48 8g").is_err() && Pattern::of("488").is_err());
        assert!(Pattern::of("48 8b ??").is_err());
    }
}
