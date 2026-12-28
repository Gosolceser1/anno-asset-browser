//! The textures of a material as small pictures on the card, and below each what its name has
//! that the others' have not (app/texture_strip.py).
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use anno_files::game::Game;
use anno_render::unpacked::Pixels;

use super::icons::Icon;

pub const IN_A_ROW: usize = 4;
/// Pictures; how many more there are stands below them.
pub const MOST: usize = 2 * IN_A_ROW;
pub const NOT_SHIPPED: &str = "not in the game's files";
const SMALL: u32 = 256; // read for the card
const KEPT: usize = 64; // small pictures

/// The textures of one line of the card.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Strip {
    /// As the .cfg names them, and what each is in the game's archives.
    pub files: Vec<String>,
    pub shipped: Vec<Option<String>>,
    pub captions: Vec<String>,
}

impl Strip {
    /// *is_same_kind*: one of each material, not all of one.
    pub fn new(files: Vec<String>, game: &Game, is_same_kind: bool) -> Self {
        let shipped = files.iter().map(|own| game.pick(&own.to_lowercase())).collect();
        let captions = captions(&files, is_same_kind);
        Self { files, shipped, captions }
    }

    /// Those that can be seen large, and the place of picture *number* among them.
    pub fn large(&self, number: usize) -> Option<(Vec<String>, usize)> {
        let own = self.shipped.get(number)?.as_ref()?;
        let mut all: Vec<String> = Vec::new();
        for file in self.shipped.iter().flatten() {
            if !all.contains(file) {
                all.push(file.clone());
            }
        }
        let at = all.iter().position(|file| file == own)?;
        Some((all, at))
    }
}

/// The small picture of a shipped *file*; None: it cannot be read.
pub fn small(game: &Game, file: &str) -> Option<Pixels> {
    Pixels::read(&game.bytes(file).ok()?, SMALL)
}

struct Small {
    pixels: Option<Pixels>,
    /// As large as it was shown last.
    icon: Option<(i32, Rc<Icon>)>,
}

/// The small pictures that were read.
#[derive(Default)]
pub struct Smalls {
    known: RefCell<HashMap<String, Small>>,
}

impl Smalls {
    pub fn hears(&self, file: String, pixels: Option<Pixels>) {
        let mut known = self.known.borrow_mut();
        if known.len() >= KEPT {
            known.clear();
        }
        known.insert(file, Small { pixels, icon: None });
    }

    /// The picture of *file*, *size* pixels a side. Outside None: it is not read yet; inside:
    /// there is none.
    pub fn give(&self, file: &str, size: i32) -> Option<Option<Rc<Icon>>> {
        let mut known = self.known.borrow_mut();
        let own = known.get_mut(file)?;
        if own.icon.as_ref().is_none_or(|own| own.0 != size) {
            let pixels = own.pixels.as_ref();
            let icon = pixels.and_then(|own| {
                Icon::fitted(&own.own, [own.across, own.down], size.max(1) as usize)
            });
            own.icon = icon.map(|own| (size, Rc::new(own)));
        }
        Some(own.icon.as_ref().map(|own| own.1.clone()))
    }
}

/// The name of a file without its ending, and without the size of a shipped picture.
fn stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    let Some((stem, ending)) = name.rsplit_once('.') else { return name };
    let bare = stem.trim_end_matches(|own: char| own.is_ascii_digit());
    let is_sized = ending.eq_ignore_ascii_case("dds") && bare.len() < stem.len();
    bare.strip_suffix('_').filter(|_| is_sized).unwrap_or(stem)
}

/// Without the kind of the texture at its end: "wood" of wood_diff_02 (MAP in part_titles.py).
fn without_kind(stem: &str) -> &str {
    let mut left = stem;
    loop {
        let Some(at) = left.rfind(['_', ' ']) else { return stem };
        let word = left[at + 1..].to_ascii_lowercase();
        if ["dif", "diff", "norm", "metal", "mask"].contains(&word.as_str()) {
            return &left[..at];
        }
        let digits = word.strip_prefix('v').unwrap_or(&word);
        if digits.is_empty() || !digits.bytes().all(|own| own.is_ascii_digit()) {
            return stem;
        }
        left = &left[..at];
    }
}

/// How much of the start of *stem* one of *others* has too, in whole words.
fn shared(stem: &str, others: impl Iterator<Item = String>) -> usize {
    let common = |other: String| {
        let same = stem.chars().zip(other.chars()).take_while(|own| own.0 == own.1);
        let far: usize = same.map(|own| own.0.len_utf8()).sum();
        stem[..far].rfind('_').map_or(0, |at| at + 1)
    };
    others.map(common).max().unwrap_or(0)
}

/// What tells *files* apart: "diff", "norm" of wood_diff.psd and wood_norm_0.dds. Of files of
/// the same kind it is not the kind: "wood", "roof" of wood_diff.psd and roof_diff.psd. The
/// start stays where the rest is no word, or the same for several.
fn captions(files: &[String], is_same_kind: bool) -> Vec<String> {
    let many = |all: &[&str], one: &str| all.iter().filter(|own| **own == one).count();
    let mut stems: Vec<&str> = files.iter().map(|own| stem(own)).collect();
    if is_same_kind {
        let bare: Vec<&str> = stems.iter().map(|own| without_kind(own)).collect();
        let own = bare.iter().zip(&stems);
        stems = own
            .map(|(name, stem)| if many(&bare, name) == many(&stems, stem) { *name } else { *stem })
            .collect();
    }
    let rests: Vec<&str> = stems
        .iter()
        .enumerate()
        .map(|(at, own)| {
            let others = stems.iter().enumerate().filter(|other| other.0 != at);
            &own[shared(own, others.map(|other| (*other.1).to_owned()))..]
        })
        .collect();
    let is_word = |own: &str| {
        let own: Vec<bool> = own.chars().map(char::is_alphabetic).collect();
        own.windows(2).any(|own| own[0] && own[1])
    };
    let own = rests
        .iter()
        .zip(&stems)
        .map(|(rest, stem)| if is_word(rest) && many(&rests, rest) == 1 { *rest } else { *stem });
    own.map(str::to_owned).collect()
}

/// *text* in one line of at most *wide*, or in two that part after a "_". What is too long for
/// that loses its start: the end of a texture's name tells what it is for.
pub fn in_lines(text: &str, wide: i32, measure: impl Fn(&str) -> i32) -> Vec<String> {
    for (start, _) in text.char_indices() {
        let left = if start > 0 { format!("…{}", &text[start..]) } else { text.to_owned() };
        if measure(&left) <= wide {
            return vec![left];
        }
        let parted = left.match_indices('_').map(|own| left.split_at(own.0 + 1));
        let best = parted
            .map(|own| (measure(own.0).max(measure(own.1)), own))
            .min_by_key(|own| own.0)
            .filter(|own| own.0 <= wide);
        if let Some((_, (above, below))) = best {
            return vec![above.into(), below.into()];
        }
    }
    vec![text.to_owned()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(files: &[&str], is_same_kind: bool) -> Vec<String> {
        captions(&files.iter().map(|own| (*own).to_owned()).collect::<Vec<_>>(), is_same_kind)
    }

    #[test]
    fn a_caption_is_what_the_others_have_not() {
        let own = ["a/wood_diff.psd", "a/wood_norm_0.dds", "b/skin_dye_01.psd"];
        assert_eq!(said(&own, false), ["diff", "norm", "skin_dye_01"]);
        assert_eq!(said(&["a/wood_diff.psd", "a/roof_diff_02.psd"], true), ["wood", "roof"]);
        assert_eq!(
            said(&["a/worker_06.psd", "a/worker_07.psd"], false),
            ["worker_06", "worker_07"]
        );
    }

    #[test]
    fn a_long_caption_parts_or_loses_its_start() {
        let measure = |own: &str| own.chars().count() as i32;
        assert_eq!(in_lines("diff", 6, measure), ["diff"]);
        assert_eq!(in_lines("skin_dye", 6, measure), ["skin_", "dye"]);
        assert_eq!(in_lines("terracotta", 6, measure), ["…cotta"]);
    }
}
