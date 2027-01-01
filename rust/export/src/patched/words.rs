//! Numbers and names as they stand on the pages.

pub fn thousands(own: u64) -> String {
    let digits = own.to_string();
    let mut found = String::with_capacity(digits.len() * 4 / 3);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            found.push(',');
        }
        found.push(digit);
    }
    found
}

/// How much more it is, with its sign.
pub fn more(old: u64, new: u64) -> String {
    format!("{}{}", if new < old { '-' } else { '+' }, thousands(new.abs_diff(old)))
}

/// The date and the time (UTC) of so many seconds since 1970 (days to civil, H. Hinnant).
pub fn date(seconds: u64) -> String {
    if seconds == 0 {
        return "-".into();
    }
    let (days, rest) = ((seconds / 86400) as i64 + 719_468, seconds % 86400);
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year + year / 4 - year / 100);
    let shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 { shifted + 3 } else { shifted - 9 };
    let year = year + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02}", rest / 3600, rest % 3600 / 60)
}

/// The day alone.
pub fn day(seconds: u64) -> String {
    date(seconds).chars().take(10).collect()
}

pub fn size(bytes: u64) -> String {
    let mut own = bytes as f64;
    for unit in ["B", "KiB", "MiB", "GiB"] {
        if own < 1024.0 {
            return if unit == "B" { format!("{bytes} B") } else { format!("{own:.1} {unit}") };
        }
        own /= 1024.0;
    }
    format!("{own:.1} TiB")
}

/// A text so that it stands on a page as it is.
pub fn plain(own: &str) -> String {
    let mut found = String::with_capacity(own.len());
    for letter in own.chars() {
        match letter {
            '&' => found.push_str("&amp;"),
            '<' => found.push_str("&lt;"),
            '>' => found.push_str("&gt;"),
            '"' => found.push_str("&quot;"),
            '\'' => found.push_str("&#x27;"),
            _ => found.push(letter),
        }
    }
    found
}

/// A page with its `<?name?>` filled in.
pub fn filled(page: &str, values: &[(&str, &str)]) -> String {
    let mut found = String::new();
    let mut parts = page.split("<?");
    found.push_str(parts.next().unwrap_or_default());
    for part in parts {
        let (name, rest) = part.split_once("?>").unwrap_or(("", part));
        found.push_str(values.iter().find(|own| own.0 == name).map_or("", |own| own.1));
        found.push_str(rest);
    }
    found
}

const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64(own: &[u8]) -> String {
    let mut found = String::with_capacity(own.len().div_ceil(3) * 4);
    for part in own.chunks(3) {
        let bits = (0..3).fold(0, |sum, at| sum << 8 | u32::from(*part.get(at).unwrap_or(&0)));
        for at in 0..4 {
            let letter = LETTERS[(bits >> (18 - 6 * at) & 63) as usize];
            found.push(if at <= part.len() { char::from(letter) } else { '=' });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_names_are_readable() {
        assert_eq!(
            (thousands(1234567), more(5, 5), more(2000, 1)),
            ("1,234,567".into(), "+0".into(), "-1,999".into())
        );
        assert_eq!(plain("<a> & 'b'"), "&lt;a&gt; &amp; &#x27;b&#x27;");
        assert_eq!(filled("<i><?a?></i><?b?>", &[("a", "1"), ("b", "<?a?>")]), "<i>1</i><?a?>");
        assert_eq!([base64(b"Man"), base64(b"Ma"), base64(b"M")], ["TWFu", "TWE=", "TQ=="]);
    }
}
