//! What `{:?}` writes of a value, as one number for each named field.
//!
//! So a field that is new, or gone, does not look like a change of all the others.
use std::fmt::{Debug, Write};

/// The number that a field starts with, and what each letter does to it (fnv1a).
const START: u32 = 0x811c_9dc5;
const TIMES: u32 = 0x0100_0193;

/// A field: whose it is, its name, and the number of all that was written into it.
struct Field {
    of: usize,
    name: String,
    number: u32,
}

/// What is open: `{` with the field that all of it belongs to, or a `(` or `[`.
#[derive(Clone, Copy)]
enum Open {
    Named { of: usize },
    List,
}

/// Reads the text as it is written: a mesh would be hundreds of megabytes of it.
struct Reading {
    all: Vec<Field>,
    now: usize,
    open: Vec<Open>,
    /// A name that may be a field's, until the letter after it tells.
    word: String,
    starts: bool,
    quoted: Option<char>,
    escaped: bool,
    /// A space that counts only when no `}` follows: that one belongs to no field.
    spaced: bool,
}

impl Reading {
    fn of(name: &str) -> Reading {
        let whole = Field { of: 0, name: name.to_owned(), number: START };
        Reading {
            all: vec![whole],
            now: 0,
            open: Vec::new(),
            word: String::new(),
            starts: false,
            quoted: None,
            escaped: false,
            spaced: false,
        }
    }

    fn keep(&mut self, letter: char) {
        let own = &mut self.all[self.now].number;
        *own = (*own ^ u32::from(letter)).wrapping_mul(TIMES);
    }

    /// The word was no field's name: it belongs to the value.
    fn give_back(&mut self) {
        for letter in std::mem::take(&mut self.word).chars() {
            self.keep(letter);
        }
    }

    fn enter(&mut self, of: usize) {
        let is_it = |own: &Field| own.of == of && own.name == self.word;
        // The first is the whole, which is its own owner.
        let known = self.all.iter().skip(1).position(is_it).map(|at| at + 1);
        self.now = known.unwrap_or_else(|| {
            self.all.push(Field { of, name: self.word.clone(), number: START });
            self.all.len() - 1
        });
        self.word.clear();
    }

    fn read(&mut self, letter: char) {
        if let Some(end) = self.quoted {
            self.keep(letter);
            match letter {
                _ if self.escaped => self.escaped = false,
                '\\' => self.escaped = true,
                _ if letter == end => self.quoted = None,
                _ => {}
            }
            return;
        }
        if self.starts {
            let is_first = self.word.is_empty();
            if is_first && letter == ' ' {
                return;
            }
            let is_digit = letter.is_ascii_digit();
            if letter == '_' || letter.is_alphabetic() || (is_digit && !is_first) {
                self.word.push(letter);
                return;
            }
            self.starts = false;
            if letter == ':'
                && !is_first
                && let Some(&Open::Named { of }) = self.open.last()
            {
                self.enter(of);
                return;
            }
            self.give_back();
        }
        if std::mem::take(&mut self.spaced) && letter != '}' {
            self.keep(' ');
        }
        match letter {
            ' ' => {
                self.spaced = true;
                return;
            }
            '"' | '\'' => self.quoted = Some(letter),
            '{' => {
                self.keep(letter);
                self.open.push(Open::Named { of: self.now });
                self.starts = true;
                return;
            }
            '(' | '[' => self.open.push(Open::List),
            ')' | ']' => {
                self.open.pop();
            }
            '}' => {
                if let Some(Open::Named { of }) = self.open.pop() {
                    self.now = of;
                }
            }
            ',' => {
                if let Some(&Open::Named { of }) = self.open.last() {
                    self.now = of;
                    self.starts = true;
                    return; // else the owner would change with the number of its fields
                }
            }
            _ => {}
        }
        self.keep(letter);
    }

    fn name(&self, at: usize) -> String {
        let own = &self.all[at];
        if at == 0 { own.name.clone() } else { format!("{}.{}", self.name(own.of), own.name) }
    }
}

impl Write for Reading {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        text.chars().for_each(|letter| self.read(letter));
        Ok(())
    }
}

/// The fields of *own* by their names from *name* on, each with its number.
pub fn fields(name: &str, own: &impl Debug) -> Vec<(String, u32)> {
    let mut reading = Reading::of(name);
    // A `Reading` never fails, and neither does a derived `Debug`.
    let _ = write!(reading, "{own:?}");
    reading.give_back();
    (0..reading.all.len()).map(|at| (reading.name(at), reading.all[at].number)).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    // Only what `Debug` writes of it is read.
    #[allow(dead_code)]
    #[derive(Debug)]
    struct Paint {
        name: &'static str,
        shine: f32,
    }

    mod newer {
        #[derive(Debug)]
        #[allow(dead_code)]
        pub struct Paint {
            pub name: &'static str,
            pub is_wet: bool,
            pub shine: f32,
        }
    }

    #[derive(Debug)]
    #[allow(dead_code)]
    struct Holds<T> {
        at: (i32, i32),
        all: Vec<T>,
        named: BTreeMap<&'static str, u8>,
        last: Option<char>,
    }

    fn told<T: Debug>(own: &T) -> BTreeMap<String, u32> {
        fields("part", own).into_iter().collect()
    }

    fn holds<T>(all: Vec<T>) -> Holds<T> {
        Holds { at: (1, 2), all, named: BTreeMap::from([("a: {b", 3), ("c", 4)]), last: Some('}') }
    }

    #[test]
    fn every_field_has_its_own_number() {
        let own = told(&holds(vec![Paint { name: "a, b: \"c\"", shine: 1.0 }]));
        let names: Vec<&str> = own.keys().map(|own| &own[..]).collect();
        let wanted =
            ["part", "part.all", "part.all.name", "part.all.shine", "part.at", "part.last"];
        assert_eq!(names[..6], wanted);
        assert_eq!(names[6..], ["part.named"]);
    }

    #[test]
    fn only_the_changed_field_differs() {
        let paint =
            |shine| holds(vec![Paint { name: "a", shine: 1.0 }, Paint { name: "b", shine }]);
        let (one, other) = (told(&paint(2.0)), told(&paint(2.5)));
        let changed: Vec<_> = one.iter().filter(|(name, own)| other[*name] != **own).collect();
        assert_eq!(changed.len(), 1);
        assert_eq!(changed[0].0, "part.all.shine");
    }

    #[test]
    fn a_new_field_leaves_the_others_as_they_were() {
        let old = told(&Paint { name: "a", shine: 1.0 });
        let new = told(&newer::Paint { name: "a", is_wet: true, shine: 1.0 });
        assert_eq!(old["part"], new["part"]);
        assert_eq!(old["part.name"], new["part.name"]);
        assert_eq!(old["part.shine"], new["part.shine"]);
        assert!(!old.contains_key("part.is_wet") && new.contains_key("part.is_wet"));
    }

    #[test]
    fn a_new_field_at_the_end_leaves_the_one_before_as_it_was() {
        #[derive(Debug)]
        #[allow(dead_code)]
        struct Longer {
            name: &'static str,
            shine: f32,
            is_wet: bool,
        }
        let old = told(&Paint { name: "a", shine: 1.0 });
        let new = told(&Longer { name: "a", shine: 1.0, is_wet: true });
        assert_eq!(old["part.shine"], new["part.shine"]);
    }

    #[test]
    fn order_and_length_of_a_list_count() {
        let list = |all: &[f32]| told(&holds(all.to_vec()));
        assert_ne!(list(&[1.0, 2.0])["part.all"], list(&[2.0, 1.0])["part.all"]);
        assert_ne!(list(&[1.0])["part.all"], list(&[1.0, 1.0])["part.all"]);
        let paints = |count: usize| {
            told(&holds((0..count).map(|_| Paint { name: "a", shine: 1.0 }).collect()))
        };
        assert_ne!(paints(1)["part.all"], paints(2)["part.all"]);
    }
}
