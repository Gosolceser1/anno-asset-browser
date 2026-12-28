//! A name, number or exe address as it is looked for in texts: whole words, whatever letters are large.

/// *Daytime* finds that word only, `Daytime*` all that begin so, `*time` all that end so.
pub struct Word {
    /// How it can be written, in lower case.
    forms: Vec<String>,
    typed: String,
    is_begun: bool,
    is_ended: bool,
    pub is: Is,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Is {
    Name,
    Number(i64),
    Address(u64),
}

/// Both games lie there, and are smaller than 0x20000000.
const PROGRAM: std::ops::Range<i64> = 0x1_4000_0000..0x1_6000_0000;

fn is_letter(byte: Option<&u8>) -> bool {
    byte.is_some_and(|own| own.is_ascii_alphanumeric() || *own == b'_')
}

impl Word {
    pub fn of(text: &str) -> Self {
        let plain = text.trim().replace('_', "");
        let number = match plain.strip_prefix("0x").or_else(|| plain.strip_prefix("0X")) {
            Some(digits) => i64::from_str_radix(digits, 16).ok(),
            None => plain.parse().ok(),
        };
        let typed = text.trim().trim_matches('*').to_owned();
        let whole = |forms: Vec<String>, is| Self {
            forms,
            typed: typed.clone(),
            is_begun: true,
            is_ended: true,
            is,
        };
        match number {
            Some(own) if PROGRAM.contains(&own) => {
                let digits = format!("{own:x}");
                let forms = vec![format!("0x{digits}"), format!("sub_{digits}"), digits];
                whole(forms, Is::Address(own as u64))
            }
            Some(own) if own < 0 => whole(vec![own.to_string()], Is::Number(own)),
            Some(own) => whole(vec![own.to_string(), format!("{own:#x}")], Is::Number(own)),
            None => {
                let own = text.trim().to_lowercase();
                let (is_begun, is_ended) = (!own.starts_with('*'), !own.ends_with('*'));
                let forms = vec![typed.to_lowercase()];
                Self { forms, typed, is_begun, is_ended, is: Is::Name }
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.forms.iter().all(String::is_empty)
    }

    /// As it was asked for, without its stars.
    pub fn typed(&self) -> &str {
        &self.typed
    }

    /// How the games' files write it: a number in tens.
    pub fn in_files(&self) -> &str {
        &self.forms[0]
    }

    /// Is one of its forms at *at* of the text, and how long is it?
    fn fits(&self, text: &[u8], at: usize, form: &str) -> bool {
        let end = at + form.len();
        text.get(at..end).is_some_and(|own| own.eq_ignore_ascii_case(form.as_bytes()))
            && !(self.is_begun && at > 0 && is_letter(text.get(at - 1)))
            && !(self.is_ended && is_letter(text.get(end)))
    }

    /// Every place in *range* of a file's bytes where the form of the files begins.
    pub fn places(&self, text: &[u8], range: std::ops::Range<usize>) -> Vec<usize> {
        let form = self.in_files();
        let Some(&first) = form.as_bytes().first() else { return Vec::new() };
        let other = first.to_ascii_uppercase();
        range
            .filter(|&at| (text[at] == first || text[at] == other) && self.fits(text, at, form))
            .collect()
    }

    /// Where a *line* of our own texts says it, in any form. Our code writes long numbers with `_`.
    pub fn in_line(&self, line: &str) -> Option<usize> {
        let find = |text: &str| {
            let bytes = text.as_bytes();
            let begins = |at: &usize| self.forms.iter().any(|form| self.fits(bytes, *at, form));
            (0..bytes.len()).find(begins)
        };
        let has_marks = self.is != Is::Name && line.contains('_');
        find(line).or_else(|| has_marks.then(|| find(&line.replace('_', "")))?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_words_only_unless_a_star_says_so() {
        let line = "<NightTimespans> of the nighttimespans";
        let places = |word: &str| Word::of(word).places(line.as_bytes(), 0..line.len());
        assert_eq!(places("nightTimespans"), [1, 24]);
        assert!(places("NightTimespan").is_empty());
        assert_eq!(places("Night*"), [1, 24]);
        assert_eq!(places("*spans"), [10, 33]);
    }

    #[test]
    fn numbers_and_addresses_in_all_their_forms() {
        let number = Word::of("142671");
        assert_eq!(number.is, Is::Number(142671));
        assert_eq!(Word::of("0x22D4F").is, Is::Number(142671));
        assert_eq!(number.in_line("asset 0x22D4F (142671)"), Some(6));
        assert_eq!(number.in_line("const A: u32 = 142_671;"), Some(15));
        assert_eq!(number.in_line("1426711 or 31426 71"), None);
        let address = Word::of("0x14348c290");
        assert_eq!(address.is, Is::Address(0x1_4348_C290));
        for line in ["`sub_14348C290`", "at 0x1_4348_c290", "14348c290"] {
            assert!(address.in_line(line).is_some(), "{line}");
        }
        assert!(address.in_line("0x14348c2901").is_none());
    }
}
