//! Every tag of the games' text files, counted.
use std::collections::{BTreeSet, HashMap};

/// The kinds of files that hold tags.
pub const TEXT: [&str; 9] = [".xml", ".cfg", ".prp", ".fxh", ".fx", ".rdp", ".ifo", ".fc", ".cdf"];
const VALUE: usize = 80; // bytes of a value that are kept as the example at most

pub struct Tag {
    pub name: String,
    pub files: usize,
    pub times: usize,
    pub endings: BTreeSet<String>,
    /// A file that has it and its value there, not empty if one is not.
    pub example: (String, String),
}

/// Tags in the order in which they were met.
#[derive(Default)]
pub struct Census {
    pub tags: Vec<Tag>,
    places: HashMap<String, usize>,
}

impl Census {
    /// The tags of the *file* with these *bytes*.
    pub fn of(file: &str, bytes: &[u8]) -> Self {
        let ending = file.rfind('.').map_or(String::new(), |at| file[at..].to_lowercase());
        let mut census = Self::default();
        for (name, value) in tags(bytes) {
            let value: String = value.utf8_chunks().map(|chunk| chunk.valid()).collect();
            census.add(
                Tag {
                    name: String::from_utf8_lossy(name).into_owned(),
                    files: 1,
                    times: 1,
                    endings: BTreeSet::new(),
                    example: (file.into(), value.trim().into()),
                },
                true,
            );
        }
        for tag in &mut census.tags {
            tag.endings.insert(ending.clone());
        }
        census
    }

    /// The tags of *later* files as well.
    pub fn join(&mut self, later: Self) {
        for tag in later.tags {
            self.add(tag, false);
        }
    }

    fn add(&mut self, tag: Tag, is_same_file: bool) {
        let Some(&at) = self.places.get(&tag.name) else {
            self.places.insert(tag.name.clone(), self.tags.len());
            self.tags.push(tag);
            return;
        };
        let known = &mut self.tags[at];
        known.files += if is_same_file { 0 } else { tag.files };
        known.times += tag.times;
        known.endings.extend(tag.endings);
        if known.example.1.is_empty() && !tag.example.1.is_empty() {
            known.example = tag.example;
        }
    }
}

/// Each `<name>` of *bytes* with what follows it, up to the next `<`.
fn tags(bytes: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    let mut at = 0;
    std::iter::from_fn(move || {
        while let Some(open) = bytes[at..].iter().position(|&one| one == b'<') {
            let from = at + open + 1;
            at = from;
            let is_letter = |one: u8| one.is_ascii_alphanumeric() || one == b'_';
            let length = bytes[from..]
                .iter()
                .take_while(|&&one| is_letter(one) || matches!(one, b'.' | b'-'))
                .count();
            let name = &bytes[from..from + length];
            let starts_well =
                name.first().is_some_and(|&one| is_letter(one) && !one.is_ascii_digit());
            if !starts_well || bytes.get(from + length) != Some(&b'>') {
                continue;
            }
            let value = &bytes[from + length + 1..];
            let end = value
                .iter()
                .take(VALUE)
                .position(|&one| one == b'<')
                .unwrap_or(value.len().min(VALUE));
            at = from + length + 1 + end;
            return Some((name, &value[..end]));
        }
        None
    })
}

#[cfg(test)]
mod tests {
    use super::Census;

    #[test]
    fn counts_and_examples() {
        let mut all =
            Census::of("a.XML", b"<A></A><B x='1'>2</B><A> 5 </A><1>no</1><A.b-c>\xFF\n6");
        all.join(Census::of("b.cfg", b"<A>7</A><C>8"));
        let told: Vec<_> = all
            .tags
            .iter()
            .map(|one| {
                let endings: Vec<&str> = one.endings.iter().map(String::as_str).collect();
                (one.name.as_str(), one.files, one.times, endings.join(","), one.example.1.as_str())
            })
            .collect();
        assert_eq!(
            told,
            [
                ("A", 2, 3, ".cfg,.xml".into(), "5"),
                ("A.b-c", 1, 1, ".xml".into(), "6"),
                ("C", 1, 1, ".cfg".into(), "8")
            ]
        );
    }
}
