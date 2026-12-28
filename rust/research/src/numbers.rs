//! Where a number stands in the data of an exe as a constant.
use crate::exe::{Exe, number};

const ROUNDED: usize = 5; // with so many digits a number can be meant that was rounded

/// A number as somebody wrote it down.
pub struct Wanted {
    value: f64,
    /// So far another one may be away.
    near: f64,
}

pub struct Constant {
    pub address: u64,
    pub is_double: bool,
    pub value: f64,
}

impl Wanted {
    pub fn of(text: &str) -> Result<Self, String> {
        let value: f64 = text.parse().map_err(|_| format!("{text}: not a number"))?;
        if value == 0.0 || !value.is_finite() {
            return Err(format!("{text}: that stands everywhere"));
        }
        let digits = text.chars().filter(char::is_ascii_digit).count();
        let behind = text.split_once('.').map_or(0, |own| own.1.len());
        let is_plain = text.chars().all(|own| own.is_ascii_digit() || matches!(own, '.' | '-'));
        let is_rounded = is_plain && behind > 0 && digits >= ROUNDED;
        let near = if is_rounded { 0.500_001 * 0.1_f64.powi(behind as i32) } else { 0.0 };
        Ok(Self { value, near })
    }

    fn is(&self, own: f64) -> bool {
        (own - self.value).abs() <= self.near
    }

    fn is_single(&self, own: f32) -> bool {
        own == self.value as f32 || self.is(own.into())
    }

    /// The bytes of the number as a float, as an instruction can hold them.
    pub fn bits(&self) -> i64 {
        i64::from((self.value as f32).to_bits() as i32)
    }

    /// All places in the data, floats and doubles.
    pub fn places(&self, exe: &Exe) -> Vec<Constant> {
        exe.search(false, |range, section| {
            let address = |at: usize| section.start + (at - section.offset) as u64;
            let mut found = Vec::new();
            for at in range.filter(|&at| address(at) % 4 == 0) {
                let single = number(&exe.data, at).map(f32::from_le_bytes);
                if let Some(own) = single.filter(|own| self.is_single(*own)) {
                    found.push(Constant {
                        address: address(at),
                        is_double: false,
                        value: own.into(),
                    });
                }
                let double = number(&exe.data, at).map(f64::from_le_bytes);
                let double = double.filter(|own| address(at) % 8 == 0 && self.is(*own));
                if let Some(value) = double {
                    found.push(Constant { address: address(at), is_double: true, value });
                }
            }
            found
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Wanted;

    #[test]
    fn a_number_of_many_digits_may_be_rounded() {
        let own = Wanted::of("57.2958").unwrap();
        assert!(own.is_single(57.29578) && own.is(57.295_779_513) && !own.is(57.2957));
        let own = Wanted::of("0.1").unwrap();
        assert!(own.is_single(0.1) && !own.is_single(0.1001) && own.is(0.1));
        assert_eq!(Wanted::of("0.5").unwrap().bits(), 0x3F00_0000);
        assert!(Wanted::of("0").is_err() && Wanted::of("x").is_err());
    }
}
