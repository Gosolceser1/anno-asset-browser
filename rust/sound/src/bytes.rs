//! Reads numbers from bytes one after the other; past the end is an error, never a guess.

pub struct Reader<'a> {
    data: &'a [u8],
    pub at: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, at: 0 }
    }

    pub fn bytes(&mut self, count: usize) -> Result<&'a [u8], String> {
        let end = self.at.checked_add(count).filter(|&end| end <= self.data.len());
        let end = end.ok_or_else(|| format!("{count} bytes at {} are past the end", self.at))?;
        let found = &self.data[self.at..end];
        self.at = end;
        Ok(found)
    }

    pub fn skip(&mut self, count: usize) -> Result<(), String> {
        self.bytes(count).map(|_| ())
    }

    fn fixed<const N: usize>(&mut self) -> Result<[u8; N], String> {
        self.bytes(N)?.try_into().map_err(|_| "too few bytes".to_owned())
    }

    pub fn u8(&mut self) -> Result<u8, String> {
        self.fixed::<1>().map(|own| own[0])
    }

    pub fn u16(&mut self) -> Result<u16, String> {
        self.fixed().map(u16::from_le_bytes)
    }

    pub fn i16(&mut self) -> Result<i16, String> {
        self.fixed().map(i16::from_le_bytes)
    }

    pub fn u32(&mut self) -> Result<u32, String> {
        self.fixed().map(u32::from_le_bytes)
    }

    pub fn i32(&mut self) -> Result<i32, String> {
        self.fixed().map(i32::from_le_bytes)
    }

    pub fn f32(&mut self) -> Result<f64, String> {
        self.fixed().map(|own| f32::from_le_bytes(own).into())
    }

    /// Groups of 7 bits, the highest first; 0x80 says that another one follows.
    pub fn var(&mut self) -> Result<u32, String> {
        let mut value: u32 = 0;
        for _ in 0..10 {
            let byte = self.u8()?;
            value = value << 7 | u32::from(byte & 0x7f);
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err("a number of more than 10 bytes".into())
    }

    /// As many of what *read* reads as a count of four bytes says that stands before them.
    pub fn list<T>(
        &mut self,
        mut read: impl FnMut(&mut Self) -> Result<T, String>,
    ) -> Result<Vec<T>, String> {
        let count = self.u32()?;
        (0..count).map(|_| read(self)).collect()
    }

    pub fn is_at_end(&self) -> bool {
        self.at == self.data.len()
    }

    pub fn skips_rest(&mut self) {
        self.at = self.data.len();
    }
}
