//! The fields under Filters: the folder, the types and the archive of what the list shows. The
//! writing itself is a small window of Windows; a choice stands beside it.
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

use super::leads::{KINDS, Lead, Limits};

pub const FOLDER: usize = 0;
pub const TYPES: usize = 1;
pub const ARCHIVE: usize = 2;
pub const NAMES: [&str; 3] = ["Folder", "Types", "Archive"];
/// What stands in a field that leaves nothing out.
const ALL: [&str; 3] = ["(all folders)", "", "(all archives)"];
const MOST_FOLDERS: usize = 800; // of the program itself: a longer menu helps nobody
const LONGEST_TAG: usize = 30;

/// What is in force, "" for nothing, and the menu that is open.
pub struct Filters {
    values: RefCell<[String; 3]>,
    pub choices: RefCell<Vec<String>>,
    pub hides_low: Cell<bool>,
}

impl Default for Filters {
    fn default() -> Self {
        let own = Self {
            values: RefCell::default(),
            choices: RefCell::default(),
            hides_low: Cell::new(true),
        };
        own.clear();
        own
    }
}

impl Filters {
    /// Everything as at the start.
    pub fn clear(&self) {
        *self.values.borrow_mut() = [String::new(), KINDS[0].1.join(","), String::new()];
        self.hides_low.set(true);
    }

    /// Nothing is left out that would hide *file*; else as at the start.
    pub fn lets_in(&self, file: &str) {
        self.clear();
        let ending = file.rsplit_once('.').map_or("", |own| own.1).to_lowercase();
        if !KINDS[0].1.contains(&ending.as_str()) {
            self.values.borrow_mut()[TYPES].clear();
        }
    }

    pub fn value(&self, which: usize) -> String {
        self.values.borrow()[which].clone()
    }

    /// What its field shows.
    pub fn shown(&self, which: usize) -> String {
        let own = self.value(which);
        if own.is_empty() { ALL[which].into() } else { own }
    }

    /// Take what the user wrote.
    pub fn takes(&self, which: usize, text: &str) {
        let text = text.trim();
        let own = match which {
            _ if text.eq_ignore_ascii_case(ALL[which]) => String::new(),
            FOLDER => text.replace('\\', "/").trim_matches('/').into(),
            TYPES => endings(text).join(","),
            _ => text.into(),
        };
        self.values.borrow_mut()[which] = own;
    }

    pub fn limits(&self) -> Limits {
        Limits {
            endings: endings(&self.value(TYPES)),
            folder: self.value(FOLDER).to_lowercase(),
            archive: self.value(ARCHIVE).to_lowercase(),
            hides_low: self.hides_low.get(),
        }
    }

    /// The number of the kind that the types are; None: the user's own.
    pub fn kind(&self) -> Option<usize> {
        let own = self.value(TYPES);
        KINDS.iter().position(|kind| kind.1.join(",") == own)
    }

    /// Folder and archive, where one is in force.
    pub fn in_force(&self) -> impl Iterator<Item = usize> {
        [FOLDER, ARCHIVE].into_iter().filter(|&own| !self.value(own).is_empty())
    }

    /// The button that ends one while the fields are not to be seen.
    pub fn tag(&self, which: usize) -> String {
        format!("{}: {}  ×", NAMES[which], short(&self.value(which)))
    }

    /// Those of *all* that have what the user wrote so far; all, when it is one of them.
    pub fn offers(&self, which: usize, written: &str, all: Vec<String>) {
        let part = written.trim().to_lowercase();
        let is_whole = part.is_empty() || part == ALL[which] || part == self.shown(which);
        let mut own: Vec<String> = all;
        if !is_whole && own.iter().any(|own| has_words(own, &part)) {
            own.retain(|own| has_words(own, &part));
        }
        own.truncate(MOST_FOLDERS);
        own.insert(0, ALL[which].into());
        *self.choices.borrow_mut() = own;
    }
}

/// Whether *name* holds every word of *written*, in any order.
fn has_words(name: &str, written: &str) -> bool {
    let name = name.to_lowercase();
    written.replace('\\', "/").split_whitespace().all(|word| name.contains(word))
}

fn endings(text: &str) -> Vec<String> {
    let own = text.split(',').map(|own| own.trim().trim_start_matches('.').to_lowercase());
    own.filter(|own| !own.is_empty()).collect()
}

/// The last folders, which tell it from others.
fn short(value: &str) -> String {
    let own: Vec<char> = value.chars().collect();
    if own.len() <= LONGEST_TAG {
        return value.into();
    }
    let end: String = own[own.len() + 2 - LONGEST_TAG..].iter().collect();
    end.split_once('/').map_or(format!("…{end}"), |own| format!("…/{}", own.1))
}

/// Every folder that holds one of them, and those above it.
pub fn folders(leads: &[Lead]) -> Vec<String> {
    let mut own = BTreeSet::new();
    for file in leads.iter().flat_map(|own| &own.files) {
        let mut folder = file.as_str();
        while let Some((above, _)) = folder.rsplit_once('/') {
            if !own.insert(above.to_string()) {
                break; // those above are there as well
            }
            folder = above;
        }
    }
    own.into_iter().collect()
}

/// What stands grey in the field for archives: the last of this game's own, with a star for its
/// number. A typed name was that of Anno 117, which Anno 1800 does not have.
pub fn example<'a>(names: impl Iterator<Item = &'a str>) -> Option<String> {
    let low = names.last()?.to_lowercase();
    let stem = low.strip_suffix(".rda").unwrap_or(&low);
    Some(format!("{}*", stem.trim_end_matches(|own: char| own.is_ascii_digit())))
}

/// data2 before data10, and those of patches (zz_) behind the others.
pub fn by_number(name: &str) -> (bool, String, Option<u64>, String) {
    let low = name.to_lowercase();
    let low = low.strip_suffix(".rda").unwrap_or(&low).to_string();
    let stem = low.trim_end_matches(|own: char| own.is_ascii_digit());
    let (stem, number) = (stem.to_string(), low[stem.len()..].parse().ok());
    (low.starts_with("zz_"), stem, number, low)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grey_example_is_an_archive_of_the_game_itself() {
        assert_eq!(example(["data0.rda", "data27.rda"].into_iter()).unwrap(), "data*");
        assert_eq!(
            example(["a.rda", "zz_patchfiles_3.rda"].into_iter()).unwrap(),
            "zz_patchfiles_*"
        );
        assert_eq!(example([].into_iter()), None);
    }

    #[test]
    fn the_types_tell_the_kind() {
        let own = Filters::default();
        assert_eq!(own.kind(), Some(0));
        own.takes(TYPES, " .DDS, png ");
        assert_eq!((own.kind(), own.value(TYPES).as_str()), (None, "dds,png"));
        own.takes(TYPES, "rdm");
        assert_eq!(own.kind(), Some(2));
        own.takes(TYPES, "");
        assert_eq!(own.kind(), Some(6));
    }

    #[test]
    fn everything_is_no_filter() {
        let own = Filters::default();
        own.takes(FOLDER, "\\data\\dlc02/");
        own.takes(ARCHIVE, "(All archives)");
        assert_eq!(own.value(FOLDER), "data/dlc02");
        assert_eq!(own.in_force().collect::<Vec<_>>(), [FOLDER]);
    }

    #[test]
    fn a_tag_keeps_the_end() {
        assert_eq!(short("data/dlc02"), "data/dlc02");
        let own = short("data/base/graphics/roman/buildings/public");
        assert_eq!(own, "…/roman/buildings/public");
    }

    #[test]
    fn archives_go_by_their_number() {
        let mut own = ["zz_patchfiles_2.rda", "data10.rda", "data2.rda", "config.rda"];
        own.sort_by_key(|own| by_number(own));
        assert_eq!(own, ["config.rda", "data2.rda", "data10.rda", "zz_patchfiles_2.rda"]);
    }
}
