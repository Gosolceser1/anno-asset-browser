//! What the values of the shipped tags are, by the kind of file, and the names that shaders and attributes have
//! (tools/audits/crosscheck_data.py).
use std::collections::{BTreeMap, HashMap, HashSet};

/// The files whose tags are the content of what is drawn.
pub const ASSETS: [&str; 5] = [".cfg", ".prp", ".rdp", ".fc", ".ifo"];
const TEXT: [&str; 4] = [".xml", ".cdf", ".gui", ".include"];
const SHADERS: [&str; 4] = [".fx", ".fxh", ".hlsl", ".hlsli"];
const VALUE: usize = 80; // letters of a value that are looked at

#[derive(Clone, Default)]
pub struct Tag {
    pub files: usize,
    pub times: usize,
    /// How many values of each kind, by the ending of the file.
    pub kinds: BTreeMap<String, BTreeMap<&'static str, usize>>,
    /// In how many files a value is neither empty nor zero, by their ending.
    pub set: BTreeMap<String, usize>,
    pub example: (String, String),
}

#[derive(Default)]
pub struct Kinds {
    pub tags: BTreeMap<String, Tag>,
    /// Attributes, and the words of the shaders.
    pub names: HashSet<String>,
}

pub fn is_read(name: &str) -> bool {
    [&ASSETS[..], &TEXT, &SHADERS].iter().any(|all| all.iter().any(|own| name.ends_with(own)))
}

fn kind(value: &str) -> &'static str {
    let digits = value.trim_start_matches(['+', '-']);
    match value {
        "" => "empty",
        "0" | "1" => "flag",
        _ if value.len() - digits.len() < 2
            && !digits.is_empty()
            && digits.bytes().all(|own| own.is_ascii_digit()) =>
        {
            "int"
        }
        _ if value.parse::<f64>().is_ok() => "float",
        _ => "text",
    }
}

fn is_name(own: u8) -> bool {
    own.is_ascii_alphanumeric() || matches!(own, b'_' | b'.' | b'-')
}

/// The length of the name at the beginning of *text*; 0: there is none.
fn name(text: &[u8]) -> usize {
    match text.first() {
        Some(own) if own.is_ascii_alphabetic() || *own == b'_' => {
            text.iter().take_while(|&&own| is_name(own)).count()
        }
        _ => 0,
    }
}

impl Kinds {
    pub fn of(file: &str, bytes: &[u8]) -> Self {
        let ending = file.rfind('.').map_or("", |at| &file[at..]).to_lowercase();
        let wide = |of: fn([u8; 2]) -> u16| {
            let letters: Vec<u16> =
                bytes[2..].as_chunks::<2>().0.iter().map(|&own| of(own)).collect();
            String::from_utf16_lossy(&letters)
        };
        let text = match bytes {
            [0xFF, 0xFE, ..] => wide(u16::from_le_bytes),
            [0xFE, 0xFF, ..] => wide(u16::from_be_bytes),
            _ => String::from_utf8_lossy(bytes).into_owned(),
        };
        let mut own = Self::default();
        if SHADERS.contains(&ending.as_str()) {
            let words = text.split(|own: char| !own.is_ascii_alphanumeric() && own != '_');
            own.names = words.filter(|own| own.len() > 2).map(String::from).collect();
            return own;
        }
        for part in text.split('<').skip(1) {
            let length = name(part.as_bytes());
            let Some((head, value)) = part.split_once('>').filter(|_| length > 0) else { continue };
            let between = &head[length..];
            if !between.is_empty() && !between.starts_with(char::is_whitespace) {
                continue;
            }
            for (at, _) in between.match_indices('=') {
                let before = between[..at].trim_end();
                let from = before.rfind(|own: char| !own.is_ascii() || !is_name(own as u8));
                own.names.extend(from.map(|from| before[from..].trim().to_owned()));
            }
            let value: String = value.chars().take(VALUE).collect();
            let value = value.trim();
            let tag = own.tags.entry(part[..length].to_owned()).or_default();
            if tag.files == 0 {
                (tag.files, tag.example) = (1, (file.to_owned(), value.to_owned()));
            }
            tag.times += 1;
            *tag.kinds.entry(ending.clone()).or_default().entry(kind(value)).or_default() += 1;
            if value.parse::<f64>().map_or(!value.is_empty(), |own| own != 0.0) {
                tag.set.insert(ending.clone(), 1);
            }
        }
        own
    }

    pub fn join(&mut self, later: Self) {
        self.names.extend(later.names);
        for (name, tag) in later.tags {
            let known = self.tags.entry(name).or_default();
            if known.files == 0 {
                known.example = tag.example;
            }
            known.files += tag.files;
            known.times += tag.times;
            for (ending, kinds) in tag.kinds {
                let known = known.kinds.entry(ending).or_default();
                kinds
                    .into_iter()
                    .for_each(|(kind, count)| *known.entry(kind).or_default() += count);
            }
            tag.set.into_iter().for_each(|(at, count)| *known.set.entry(at).or_default() += count);
        }
    }
}

impl Tag {
    /// The kind that most of its values have.
    pub fn main_kind(&self) -> &'static str {
        let mut all: HashMap<&'static str, usize> = HashMap::new();
        self.kinds
            .values()
            .flatten()
            .for_each(|(kind, count)| *all.entry(kind).or_default() += count);
        all.into_iter().max_by_key(|own| (own.1, own.0)).map_or("?", |own| own.0)
    }

    pub fn told(&self) -> String {
        let one = |(ending, kinds): (&String, &BTreeMap<&str, usize>)| {
            let kinds: Vec<_> =
                kinds.iter().map(|(kind, count)| format!("{kind}:{count}")).collect();
            format!("{ending}[{}]", kinds.join(","))
        };
        self.kinds.iter().map(one).collect::<Vec<_>>().join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_counted_by_kind() {
        let text = b"<?x?><A>1</A><A B=\"2\" c-d = \"3\">0.5</A><E/><F> word </F></G>";
        let mut own = Kinds::of("x.CFG", text);
        own.join(Kinds::of("y.xml", b"<A>-7</A><A></A>"));
        own.join(Kinds::of("z.fxh", b"float cGlow; // it"));
        let tag = &own.tags["A"];
        assert_eq!(tag.told(), ".cfg[flag:1,float:1] .xml[empty:1,int:1]");
        assert_eq!((tag.files, tag.times, tag.set[".cfg"]), (2, 4, 1));
        assert_eq!(tag.example, ("x.CFG".into(), "1".into()));
        assert_eq!(own.tags["F"].main_kind(), "text");
        assert_eq!(own.tags.len(), 2);
        for name in ["B", "c-d", "cGlow", "float"] {
            assert!(own.names.contains(name), "{name}");
        }
    }
}
