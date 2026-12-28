//! Reads single bits of a packet, the lowest of each byte first.

/// Why a packet is not read on.
#[derive(Debug)]
pub enum Stop {
    /// It has no more bits; the rest of its block is silent.
    End,
    Broken(String),
}

impl Stop {
    pub fn told(self) -> String {
        match self {
            Self::End => "it ends too early".into(),
            Self::Broken(why) => why,
        }
    }
}

pub fn broken<T>(why: &str) -> Result<T, Stop> {
    Err(Stop::Broken(why.to_owned()))
}

pub struct Bits<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Bits<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, at: 0 }
    }

    /// The next *count* bits, at most 32, without going on; what is past the end is 0.
    pub fn peek(&self, count: u32) -> u32 {
        let byte = self.at / 8;
        let mut eight = [0; 8];
        let own = self.data.get(byte..).unwrap_or_default();
        let have = own.len().min(8);
        eight[..have].copy_from_slice(&own[..have]);
        (u64::from_le_bytes(eight) >> (self.at % 8) & ((1 << count) - 1)) as u32
    }

    pub fn read(&mut self, count: u32) -> Result<u32, Stop> {
        let found = self.peek(count);
        self.at += count as usize;
        if self.at > 8 * self.data.len() {
            self.at = 8 * self.data.len();
            return Err(Stop::End);
        }
        Ok(found)
    }

    pub fn is_set(&mut self) -> Result<bool, Stop> {
        self.read(1).map(|own| own == 1)
    }

    /// As a number to count with.
    pub fn size(&mut self, count: u32) -> Result<usize, Stop> {
        self.read(count).map(|own| own as usize)
    }

    pub fn left(&self) -> usize {
        8 * self.data.len() - self.at
    }

    pub fn place(&self) -> usize {
        self.at
    }
}

/// How many bits a number takes.
pub fn width(value: usize) -> u32 {
    usize::BITS - value.leading_zeros()
}
