//! Anno 1800: which bank has an event, from soundbanksinfo.json. That file has a hundred megabytes, nearly all of which
//! is of no use here, so it is walked through and not taken into memory as a tree.
use std::collections::HashMap;

pub(crate) struct Walk<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Walk<'a> {
    /// From the first object on; None: there is none.
    pub(crate) fn new(data: &'a [u8]) -> Option<Self> {
        Some(Self { data, at: data.iter().position(|&own| own == b'{')? })
    }

    fn next(&mut self) -> Option<u8> {
        let rest = self.data.get(self.at..)?;
        self.at +=
            rest.iter().position(|own| !own.is_ascii_whitespace() && !b",:".contains(own))?;
        self.data.get(self.at).copied()
    }

    /// A text without its quotes; what is written with a backslash stays so.
    pub(crate) fn text(&mut self) -> Option<&'a [u8]> {
        if self.next()? != b'"' {
            return None;
        }
        let start = self.at + 1;
        let mut end = start;
        while *self.data.get(end)? != b'"' {
            end += if self.data[end] == b'\\' { 2 } else { 1 };
        }
        self.at = end + 1;
        self.data.get(start..end)
    }

    pub(crate) fn skip(&mut self) -> Option<()> {
        let mut depth = 0;
        loop {
            match self.next()? {
                b'"' => {
                    self.text()?;
                }
                b'{' | b'[' => {
                    depth += 1;
                    self.at += 1;
                }
                b'}' | b']' => {
                    depth -= 1;
                    self.at += 1;
                }
                _ => {
                    let rest = &self.data[self.at..];
                    self.at += rest.iter().position(|own| b",]}\r\n".contains(own))?;
                }
            }
            if depth == 0 {
                return Some(());
            }
        }
    }

    /// Go through what stands between *open* and its end.
    pub(crate) fn inside(
        &mut self,
        open: u8,
        mut each: impl FnMut(&mut Self) -> Option<()>,
    ) -> Option<()> {
        if self.next()? != open {
            return None;
        }
        self.at += 1;
        while !b"}]".contains(&self.next()?) {
            each(self)?;
        }
        self.at += 1;
        Some(())
    }
}

/// The bank with this name has the mixing buses: Wwise calls it so in every game.
const BUSES: &[u8] = b"Init";

#[derive(Debug, Default)]
pub struct Banks {
    /// Those of each event, without those of a language.
    pub events: HashMap<u32, Vec<String>>,
    /// Those with speech: the language in small letters, the bank and its events.
    pub spoken: Vec<(String, String, Vec<u32>)>,
    pub buses: Option<String>,
}

/// None: it is damaged.
pub fn read(data: &[u8]) -> Option<Banks> {
    let mut found = Banks::default();
    let mut walk = Walk::new(data)?;
    walk.inside(b'{', |walk| match walk.text()? {
        b"SoundBanksInfo" => walk.inside(b'{', |walk| match walk.text()? {
            b"SoundBanks" => walk.inside(b'[', |walk| bank(walk, &mut found)),
            _ => walk.skip(),
        }),
        _ => walk.skip(),
    })?;
    Some(found)
}

fn bank(walk: &mut Walk, found: &mut Banks) -> Option<()> {
    let (mut language, mut path, mut name, mut own) = (&b""[..], &b""[..], &b""[..], Vec::new());
    walk.inside(b'{', |walk| {
        match walk.text()? {
            b"Language" => language = walk.text()?,
            b"Path" => path = walk.text()?,
            b"ShortName" => name = walk.text()?,
            b"IncludedEvents" => walk.inside(b'[', |walk| {
                walk.inside(b'{', |walk| match walk.text()? {
                    b"Id" => {
                        own.extend(std::str::from_utf8(walk.text()?).ok()?.parse::<u32>());
                        Some(())
                    }
                    _ => walk.skip(),
                })
            })?,
            _ => walk.skip()?,
        }
        Some(())
    })?;
    if path.is_empty() {
        return Some(());
    }
    let path = String::from_utf8_lossy(path).replace("\\\\", "/").to_lowercase();
    if !matches!(language, b"SFX" | b"") {
        found.spoken.push((String::from_utf8_lossy(language).to_lowercase(), path, own));
    } else {
        if name == BUSES {
            found.buses = Some(path.clone());
        }
        for id in own {
            let banks = found.events.entry(id).or_default();
            if !banks.contains(&path) {
                banks.push(path.clone());
            }
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_banks_without_a_language_count() {
        let text =
            br#"{"Other": [1, {"a": null}], "SoundBanksInfo": {"RootPaths": {"P": "D:\\x\\"},
            "SoundBanks": [
            {"Id": "5", "Language": "SFX", "Path": "Sub\\One.bnk", "IncludedEvents":
                [{"Id": "7", "Name": "a \" b", "Many": [{"Id": "8"}]}, {"Id": "9"}], "Size": 4},
            {"Path": "Two.bnk", "IncludedEvents": [{"Id": "7"}], "Language": "en_us"},
            {"Path": "Many.bnk", "ShortName": "Init", "Language": "SFX"},
            {"Path": "Three.bnk", "IncludedEvents": [{"Id": "7"}]}]}}"#;
        let own = super::read(text).unwrap();
        assert_eq!(own.buses.as_deref(), Some("many.bnk"));
        assert_eq!(own.spoken, [("en_us".into(), "two.bnk".into(), vec![7])]);
        let own = own.events;
        assert_eq!(own[&7], ["sub/one.bnk", "three.bnk"]);
        assert_eq!((own.len(), &own[&9][..]), (2, &["sub/one.bnk".to_owned()][..]));
        assert!(super::read(b"{\"SoundBanksInfo\": {").is_none());
    }
}
