//! The strings of an exe, and numbers as text.
use std::collections::BTreeSet;

use crate::exe::Exe;

const BEFORE: usize = 400; // how far a string goes at most before the text and from there on
const BEHIND: usize = 800;

/// The whole ASCII and UTF-16 strings in the data that hold *text*, with their addresses.
pub fn strings(exe: &Exe, text: &str) -> Vec<(u64, String)> {
    let mut found = BTreeSet::new();
    if let Some(bytes) = text.chars().map(|one| u8::try_from(one).ok()).collect::<Option<Vec<_>>>()
    {
        for (address, whole) in around(exe, &bytes, 1) {
            found.insert((address, whole.iter().map(|&byte| char::from(byte)).collect()));
        }
    }
    let wide: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    for (address, whole) in around(exe, &wide, 2) {
        let letters: Vec<u16> = whole
            .as_chunks::<2>()
            .0
            .iter()
            .map(|two| u16::from_le_bytes([two[0], two[1]]))
            .collect();
        found.insert((address, String::from_utf16_lossy(&letters)));
    }
    found.into_iter().collect()
}

/// What stands around each *pattern* up to the zeros, letters being *step* bytes long.
fn around<'a>(exe: &'a Exe, pattern: &[u8], step: usize) -> impl Iterator<Item = (u64, &'a [u8])> {
    let data = &exe.data;
    let ends = move |from: usize| {
        data.get(from..from + step).is_none_or(|letter| letter.iter().all(|&byte| byte == 0))
    };
    exe.find(pattern, false).into_iter().filter_map(move |address| {
        let at = exe.offset(address)?;
        let (mut first, mut last) = (at, at);
        while at - first < BEFORE && first >= step && !ends(first - step) {
            first -= step;
        }
        while last - at < BEHIND && !ends(last) {
            last += step;
        }
        Some((address - (at - first) as u64, &data[first..last]))
    })
}

/// *value* with nine digits that count, as `%.9g` writes it.
pub fn short(value: f32) -> String {
    let value = f64::from(value);
    if value.is_nan() || value.is_infinite() {
        return if value.is_nan() { "nan".into() } else { format!("{value}") };
    }
    let scientific = format!("{value:.8e}");
    let (digits, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let plain = |text: &str| match text.contains('.') {
        true => text.trim_end_matches('0').trim_end_matches('.').to_string(),
        false => text.to_string(),
    };
    if (-4..9).contains(&exponent) {
        plain(&format!("{value:.*}", (8 - exponent) as usize))
    } else {
        let sign = if exponent < 0 { '-' } else { '+' };
        format!("{}e{sign}{:02}", plain(digits), exponent.abs())
    }
}

#[cfg(test)]
mod tests {
    use super::short;

    #[test]
    fn numbers_as_python_writes_them() {
        for (value, text) in [
            (0.0, "0"),
            (-0.0, "-0"),
            (1.0, "1"),
            (0.1, "0.100000001"),
            (1e-5, "9.99999975e-06"),
            (123456789.0, "123456792"),
            (1e9, "1e+09"),
            (f32::INFINITY, "inf"),
            (f32::NAN, "nan"),
            (0.0001, "9.99999975e-05"),
            (100.0, "100"),
            (-2.5e20, "-2.50000005e+20"),
        ] {
            assert_eq!(short(value), text);
        }
    }
}
