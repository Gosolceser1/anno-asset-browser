//! Sizes and dates as a command line has them: parse_size and parse_when of
//! app/anno_rda_extract.py. A date is one of the user's own clock.
use std::time::{SystemTime, UNIX_EPOCH};

/// Year, month, day of the week, day, hour, minute, second, thousandth.
type Parts = [u16; 8];

#[link(name = "kernel32")]
unsafe extern "system" {
    fn FileTimeToSystemTime(from: *const u64, to: *mut Parts) -> i32;
    fn SystemTimeToFileTime(from: *const Parts, to: *mut u64) -> i32;
    fn SystemTimeToTzSpecificLocalTime(zone: *const u8, from: *const Parts, to: *mut Parts) -> i32;
    fn TzSpecificLocalTimeToSystemTime(zone: *const u8, from: *const Parts, to: *mut Parts) -> i32;
}

/// Between 1601 and 1970, in seconds.
const BEFORE: u64 = 11_644_473_600;
const PART: u64 = 10_000_000; // of a second, in which Windows counts

/// "10m", "1.5 GB" or "512": bytes.
pub fn size(text: &str) -> Option<u64> {
    let low = text.trim().to_lowercase();
    let end = low.find(|own: char| !own.is_ascii_digit() && own != '.').unwrap_or(low.len());
    let (number, unit) = (&low[..end], low[end..].trim_start());
    let is_number = number.starts_with(|own: char| own.is_ascii_digit()) && !number.ends_with('.');
    let unit = unit.strip_suffix('b').unwrap_or(unit);
    let unit = unit.strip_suffix('i').unwrap_or(unit);
    let power = ["", "k", "m", "g", "t"].iter().position(|own| *own == unit)?;
    let number: f64 = number.parse().ok().filter(|_| is_number)?;
    Some((number * (1_u64 << (10 * power)) as f64) as u64)
}

/// "2025-01-31T14:30", "2025-01-31", "2025-01", "2025", an age as "30d" (h, d, w, m of 30 and y of
/// 365 days), or seconds since 1970 with ten digits or more; as such seconds.
pub fn moment(text: &str) -> Option<u64> {
    let text = text.trim();
    let is_digits = |own: &str| !own.is_empty() && own.bytes().all(|own| own.is_ascii_digit());
    if let Some((at, unit)) = text.char_indices().last()
        && is_digits(text[..at].trim_end())
        && let Some(each) = age(unit.to_ascii_lowercase())
    {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
        return now.checked_sub(text[..at].trim_end().parse::<u64>().ok()?.checked_mul(each)?);
    }
    if text.len() >= 10 && is_digits(text) {
        return text.parse().ok();
    }
    let (day, time) = text.split_once(['T', 't']).map_or((text, None), |own| (own.0, Some(own.1)));
    let parts = |text: &str, sign| -> Option<Vec<u16>> {
        text.split(sign).map(|own| own.parse().ok().filter(|_| is_digits(own))).collect()
    };
    let (days, times) = (parts(day, '-')?, time.map(|own| parts(own, ':')));
    let times = match times {
        None => Vec::new(),
        Some(own) => own.filter(|own| days.len() == 3 && matches!(own.len(), 2 | 3))?,
    };
    if days.len() > 3 || days[0] < 1000 {
        return None;
    }
    let day = |at: usize| days.get(at).copied().unwrap_or(1);
    let time = |at: usize| times.get(at).copied().unwrap_or(0);
    let own = [days[0], day(1), 0, day(2), time(0), time(1), time(2), 0];
    let (mut there, mut found) = ([0; 8], 0);
    // SAFETY: null: the time zone of this PC. The other words are references to one structure each.
    let is_date = unsafe {
        TzSpecificLocalTimeToSystemTime(std::ptr::null(), &own, &mut there) != 0
            && SystemTimeToFileTime(&there, &mut found) != 0
    };
    (found / PART).checked_sub(BEFORE).filter(|_| is_date)
}

fn age(unit: char) -> Option<u64> {
    let day = 86_400;
    Some(match unit {
        'h' => 3600,
        'd' => day,
        'w' => 7 * day,
        'm' => 30 * day,
        'y' => 365 * day,
        _ => return None,
    })
}

/// The day of those seconds since 1970: "2025-01-31".
pub fn day(moment: u64) -> String {
    let (mut there, mut own) = ([0; 8], [0; 8]);
    let time = moment.saturating_add(BEFORE).saturating_mul(PART);
    // SAFETY: null: the time zone of this PC. The other words are references to one structure each.
    unsafe {
        FileTimeToSystemTime(&time, &mut there);
        SystemTimeToTzSpecificLocalTime(std::ptr::null(), &there, &mut own);
    }
    format!("{:04}-{:02}-{:02}", own[0], own[1], own[3])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_have_units() {
        let all = ["10k", "1.5 MB", "2GiB", "7", "x", "1.", "3q", ""].map(size);
        let own = [Some(10240), Some(1_572_864), Some(2 << 30), Some(7), None, None, None, None];
        assert_eq!(all, own);
    }

    #[test]
    fn a_date_is_read_and_said_again() {
        let own = moment("2025-01-31").unwrap();
        assert_eq!(day(own), "2025-01-31");
        assert_eq!(moment("2025-01-31T14:30"), Some(own + 14 * 3600 + 1800));
        assert_eq!(moment("2025-02").map(|other| other - own), Some(86_400));
        assert!(moment("2025") < moment("2025-01-02"));
        assert_eq!(moment("1700000000"), Some(1_700_000_000));
        assert!(moment("1d").unwrap() - moment("2d").unwrap() - 86_400 < 3);
        for wrong in ["", "x", "2025-13-01", "2025-01T10:00", "12", "2025-01-31T14"] {
            assert_eq!(moment(wrong), None, "{wrong}");
        }
    }
}
