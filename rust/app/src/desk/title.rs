//! Names to read for files that the data of the game does not name: "Institution 01 (diff) [LOD2]"
//! and where they lie: "DLC 1 · Roman / institution" (`format_asset_display_name`,
//! `_asset_context_hint` and `format_asset_list_row` of app/anno_asset_browser.py).
use std::ops::Range;

use anno_files::game::Which;

/// Words of the file names that are names.
const NAMES_117: [(&str, &str); 7] = [
    ("albion", "Albion"),
    ("latium", "Latium"),
    ("celtic", "Celtic"),
    ("roman", "Roman"),
    ("prydein", "Prydein"),
    ("egypt", "Egypt"),
    ("egyptian", "Egyptian"),
];
const NAMES_1800: [(&str, &str); 6] = [
    ("enbesa", "Enbesa"),
    ("africa", "Africa"),
    ("african", "African"),
    ("arctic", "Arctic"),
    ("docklands", "Docklands"),
    ("botanica", "Botanica"),
];
/// Words that are written together in the file names.
const JOINED_117: [(&str, &str); 15] = [
    ("pirateoutpost", "pirate outpost"),
    ("legioneagle", "legion eagle"),
    ("workareaslot", "work area slot"),
    ("3rdparty", "third-party"),
    ("marshveg", "marsh"),
    ("noskirt", "no skirt"),
    ("simplecfg", "model object"),
    ("questobject", "quest object"),
    ("stonepine", "stone pine"),
    ("waterplant", "water plant"),
    ("watergrass", "water grass"),
    ("fishshoal", "fish shoal"),
    ("wildhorse", "wild horse"),
    ("groundplane", "ground plane"),
    ("watertank", "water tank"),
];
const JOINED_1800: [(&str, &str); 14] = [
    ("3rdparty", "third-party"),
    ("questobject", "quest object"),
    ("questgiver", "quest giver"),
    ("groundplate", "ground plate"),
    ("nogroundplate", "no ground plate"),
    ("multifactory", "multi factory"),
    ("riverslot", "river slot"),
    ("hedgesystem", "hedge system"),
    ("wallsystem", "wall system"),
    ("waterpump", "water pump"),
    ("lightpost", "light post"),
    ("steampipe", "steam pipe"),
    ("winefestival", "wine festival"),
    ("goatenclosure", "goat enclosure"),
];
/// Folders that tell nothing.
const PLAIN: [&str; 20] = [
    "data",
    "base",
    "shared",
    "graphics",
    "maps",
    "textures",
    "texture",
    "rdm",
    "meshes",
    "mesh",
    "lod0",
    "lod1",
    "lod2",
    "lod3",
    "lod4",
    "buildings",
    "props",
    "library",
    "export",
    "main",
];
const PLAIN_TOO: [&str; 2] = ["asset", "assets"];
const PICTURES: [&str; 9] = ["dds", "png", "tga", "bmp", "jpg", "jpeg", "tif", "tiff", "webp"];
/// What a picture is for, by the last word of its name.
const ROLES: [(&str, &str); 16] = [
    ("diff", "diff"),
    ("diffuse", "diff"),
    ("albedo", "diff"),
    ("norm", "norm"),
    ("normal", "norm"),
    ("metal", "metal"),
    ("metallic", "metal"),
    ("mask", "mask"),
    ("height", "height"),
    ("rga", "rga"),
    ("ao", "ao"),
    ("emissive", "emissive"),
    ("glow", "glow"),
    ("opacity", "opacity"),
    ("alpha", "alpha"),
    ("rough", "rough"),
];
/// The longest label of a row, in letters. OURS: the old program cut each after 12 letters, also
/// in the middle of a word (`label[:12]` in app/anno_asset_browser.py): "Residence ti".
const LONGEST_LABEL: usize = 20;

type Pairs = &'static [(&'static str, &'static str)];

/// The names and the joined words of that game.
fn words(which: Which) -> (Pairs, Pairs) {
    match which {
        Which::Anno117 => (&NAMES_117, &JOINED_117),
        Which::Anno1800 => (&NAMES_1800, &JOINED_1800),
    }
}

fn known(all: Pairs, word: &str) -> Option<&'static str> {
    let low = word.to_lowercase();
    all.iter().find(|own| own.0 == low).map(|own| own.1)
}

fn is_gap(own: char) -> bool {
    own == '_' || own == '-'
}

/// The name of the file without its folder, and its ending in small letters.
fn split(path: &str) -> (&str, String) {
    let name = path.rsplit_once('/').map_or(path, |own| own.1);
    match name.rsplit_once('.') {
        Some((stem, ending)) if !stem.trim_start_matches('.').is_empty() => {
            (stem, ending.to_lowercase())
        }
        _ => (name, String::new()),
    }
}

/// *stem* without the word at its end that says what the picture is for, and that.
fn role(stem: &str) -> Option<(&str, &'static str)> {
    let own = match stem.as_bytes() {
        [.., b'_', b'0'..=b'4'] => &stem[..stem.len() - 2],
        _ => stem,
    };
    ROLES.iter().find_map(|&(word, short)| {
        let at = own.len().checked_sub(word.len())?;
        let is_it = own.is_char_boundary(at) && own[at..].eq_ignore_ascii_case(word);
        let before = own.get(..at)?.strip_suffix(is_gap)?;
        (is_it && !before.is_empty()).then_some((before, short))
    })
}

/// So many digits are at the start of *text*.
fn digits(text: &str) -> usize {
    text.bytes().take_while(u8::is_ascii_digit).count()
}

/// Where a size of a picture stands in *text*, "_1024x1024".
fn measure(text: &str) -> Option<Range<usize>> {
    text.match_indices(is_gap).find_map(|(at, _)| {
        let own = &text[at + 1..];
        let wide = digits(own);
        let rest = own[wide..].strip_prefix(['x', 'X'])?;
        let high = digits(rest);
        let is_end = rest[high..].is_empty() || rest[high..].starts_with(is_gap);
        let is_it = (2..=4).contains(&wide) && (2..=4).contains(&high) && is_end;
        is_it.then_some(at..at + 2 + wide + high)
    })
}

/// *stem* without the copy that it is, which may stand before one last word: and its number.
fn level(stem: &str) -> Option<(String, u8)> {
    let low = stem.to_ascii_lowercase();
    low.match_indices("lod").find_map(|(at, _)| {
        let from = match at {
            0 => 0,
            _ if low[..at].ends_with(is_gap) => at - 1,
            _ => return None,
        };
        let rest = &low[at + 3..];
        let rest = rest.strip_prefix(is_gap).unwrap_or(rest);
        let number = rest.bytes().next().filter(|own| (b'0'..=b'4').contains(own))?;
        let word = &rest[1..];
        let is_word = word
            .strip_prefix(is_gap)
            .is_some_and(|own| !own.is_empty() && own.bytes().all(|own| own.is_ascii_lowercase()));
        if !word.is_empty() && !is_word {
            return None;
        }
        let own = format!("{}{}", &stem[..from], &stem[stem.len() - word.len()..]);
        Some((if own.is_empty() { stem.into() } else { own }, number - b'0'))
    })
}

/// The words of a name: at capitals, at gaps, and a number that ends a word for itself.
fn parts(stem: &str, joined: Pairs) -> Vec<String> {
    let (mut spaced, mut before) = (String::new(), ' ');
    for own in stem.chars() {
        if before.is_ascii_lowercase() && own.is_ascii_uppercase() {
            spaced.push(' ');
        }
        spaced.push(if is_gap(own) { ' ' } else { own });
        before = own;
    }
    let mut found = Vec::new();
    for word in spaced.split_whitespace() {
        if let Some(own) = known(joined, word) {
            found.extend(own.split(' ').map(String::from));
            continue;
        }
        let head = word.trim_end_matches(|own: char| own.is_ascii_digit());
        let is_both = head.len() >= 3
            && head.len() < word.len()
            && head.bytes().all(|own| own.is_ascii_alphabetic());
        if is_both {
            found.extend(known(joined, head).unwrap_or(head).split(' ').map(String::from));
            found.push(word[head.len()..].into());
        } else {
            found.push(word.into());
        }
    }
    found
}

/// The name of the file *path* as one reads it.
pub fn readable(path: &str, which: Which) -> String {
    let (first, ending) = split(path);
    let (mut stem, mut used) = (first.to_owned(), None);
    if PICTURES.contains(&ending.as_str()) {
        if let Some((own, short)) = role(first) {
            (stem, used) = (own.into(), Some(short));
        }
        let mut own = stem.clone();
        if own.get(..3).is_some_and(|own| own.eq_ignore_ascii_case("pbr"))
            && own[3..].starts_with(is_gap)
        {
            own = own[3..].trim_start_matches(is_gap).into();
        }
        while let Some(range) = measure(&own) {
            own.replace_range(range, "");
        }
        let own = own.trim_matches(|own| is_gap(own) || own == ' ');
        if !own.is_empty() {
            stem = own.into();
        }
    }
    let mut copy = 0;
    if let Some((own, number)) = level(&stem) {
        (stem, copy) = (own, number);
    }
    let (names, joined) = words(which);
    let (mut found, mut is_numbered): (Vec<String>, bool) = (Vec::new(), false);
    for word in parts(&stem, joined) {
        // "02 a" is one of several: "02a".
        if is_numbered && word.len() == 1 && word.as_bytes()[0].is_ascii_lowercase() {
            found.last_mut().expect("a number came before").push_str(&word);
            is_numbered = false;
            continue;
        }
        is_numbered = word.ends_with(|own: char| own.is_ascii_digit());
        let is_short = word.len() <= 2 && word.bytes().all(|own| own.is_ascii_uppercase());
        found.push(match known(names, &word) {
            Some(own) => own.into(),
            None if !is_short && word.chars().all(char::is_alphabetic) => word.to_lowercase(),
            None => word,
        });
    }
    let mut own = if found.is_empty() { stem } else { found.join(" ") };
    if let Some(first) = own.chars().next().filter(|own| own.is_lowercase()) {
        own.replace_range(..first.len_utf8(), &first.to_uppercase().to_string());
    }
    own.extend(used.map(|own| format!(" ({own})")));
    if copy > 0 {
        own += &format!(" [LOD{copy}]");
    }
    own
}

/// The name on the card of a picture: without its kind, which stands below it.
pub fn picture(path: &str, which: Which) -> String {
    let own = readable(path, which);
    let kind = own.rfind(" (").and_then(|from| Some(from..from + own[from..].find(')')? + 1));
    let plain = kind.map_or(own.clone(), |kind| own[..kind.start].to_owned() + &own[kind.end..]);
    if plain.trim().is_empty() { own } else { plain }
}

/// Which addition to the game that folder is of: "DLC 3".
fn pack(folder: &str) -> Option<String> {
    let number = |kind: &str| {
        let own = folder.strip_prefix(kind)?;
        let is_one = !own.is_empty() && own.bytes().all(|own| own.is_ascii_digit());
        is_one.then(|| own.parse::<u64>().ok()).flatten()
    };
    match folder {
        "shared" => Some("shared".into()),
        "addondata" => Some("Addon".into()),
        _ => number("cdlc")
            .map(|own| format!("CDLC {own}"))
            .or_else(|| number("dlc").map(|own| format!("DLC {own}"))),
    }
}

/// *stem*, in small letters, without the copy or the picture that it is.
fn base(stem: &str) -> &str {
    let copy = stem.strip_suffix(|own| ('0'..='4').contains(&own));
    if let Some(own) = copy.and_then(|own| own.strip_suffix("lod")?.strip_suffix(is_gap)) {
        return own;
    }
    let plain = stem.trim_end_matches(|own: char| own.is_ascii_digit());
    let plain = plain.strip_suffix('_').filter(|_| plain.len() < stem.len()).unwrap_or(stem);
    let kinds = ["diff", "norm", "metal", "mask"];
    let found = kinds.iter().find_map(|own| plain.strip_suffix(own)?.strip_suffix(is_gap));
    found.unwrap_or(stem)
}

/// The folders of the file that tell it from others; not that which *label* says already.
fn place(path: &str, which: Which, label: &str) -> String {
    let (folders, stem) = (path.rsplit_once('/').map_or("", |own| own.0), split(path).0);
    let folders: Vec<&str> = folders.split('/').filter(|own| !own.is_empty()).collect();
    let stem = stem.to_lowercase();
    let own = base(&stem);
    let is_told = |own: &str| {
        !label.is_empty() && {
            let (low, label) = (own.to_lowercase(), label.to_lowercase());
            fitting(&low) == label || low == label
        }
    };
    let first = match folders[..] {
        [own @ ("shared" | "addondata"), ..] | [_, own, ..] => pack(own),
        _ => None,
    };
    let names = words(which).0;
    let tells = |folder: &&&str| {
        let low = folder.to_lowercase();
        let has_mark = low.contains('_') || low.bytes().any(|own| own.is_ascii_digit());
        let is_before =
            has_mark && own.strip_prefix(low.as_str()).is_some_and(|own| own.starts_with(is_gap));
        let low = low.as_str();
        let is_plain = PLAIN.contains(&low) || PLAIN_TOO.contains(&low) || pack(low).is_some();
        !is_plain && low != stem && low != own && !is_before
    };
    let all: Vec<String> = folders
        .iter()
        .filter(tells)
        .map(|own| known(names, own).map_or(own.replace('_', " "), String::from))
        .collect();
    let last = &all[all.len().saturating_sub(2)..];
    let last: Vec<&str> = last.iter().map(String::as_str).filter(|own| !is_told(own)).collect();
    let first = first.filter(|own| !is_told(own));
    let last = (!last.is_empty()).then(|| last.join(" / "));
    first.into_iter().chain(last).collect::<Vec<_>>().join(" · ")
}

/// The row of the list for that file: what it is, its name, and where it lies. *label*: the folder
/// that tells it from others of the same name.
pub fn row(path: &str, which: Which, label: &str) -> String {
    let ending: String = split(path).1.to_uppercase().chars().take(4).collect();
    let kind = if ending.is_empty() { "FILE" } else { &ending };
    let (name, place) = (readable(path, which), place(path, which, label));
    let label = if label.is_empty() { String::new() } else { format!("{label} · ") };
    let place = if place.is_empty() { place } else { format!("  · {place}") };
    format!("{kind}  {label}{name}{place}")
}

/// The recording that a sound file was made from, *name* as its makers wrote it, without what one
/// need not read: "Voices/hello_01.wav" is "hello_01".
pub fn recording(name: &str) -> &str {
    let own = name.rsplit('/').next().unwrap_or(name);
    own.strip_suffix(".wav").filter(|own| !own.is_empty()).unwrap_or(own)
}

/// The `row` of a sound file that is called *name*: that first, then its number.
pub fn sound_row(path: &str, which: Which, label: &str, name: &str) -> String {
    row(path, which, label).replacen("  ", &format!("  {} · ", recording(name)), 1)
}

/// For files of one name the first folder in which they differ, None: there is none.
pub fn labels(same: &[&str]) -> Option<Vec<String>> {
    // data/ and shared/ of Anno 117 have copies of one file: the first folder tells nothing.
    let folders = |own: &&str| {
        let own = own.rsplit_once('/').map_or("", |own| own.0).to_lowercase();
        own.split('/').skip(1).map(String::from).collect::<Vec<_>>()
    };
    let all: Vec<_> = same.iter().map(folders).collect();
    let depth = all.iter().map(Vec::len).min()?;
    let at = (0..depth).find(|&at| all.iter().any(|own| own[at] != all[0][at]))?;
    Some(all.iter().map(|own| fitting(&told(&own[at]))).collect())
}

/// The words of *label* that fit into a label, at least the first one; half a word only where
/// the first one alone is too long.
fn fitting(label: &str) -> String {
    if label.chars().count() <= LONGEST_LABEL {
        return label.into();
    }
    let mut kept = String::new();
    for word in label.split_whitespace() {
        let gap = usize::from(!kept.is_empty());
        if kept.chars().count() + gap + word.chars().count() > LONGEST_LABEL {
            break;
        }
        kept += if gap == 1 { " " } else { "" };
        kept += word;
    }
    if kept.is_empty() { label.chars().take(LONGEST_LABEL).collect() } else { kept }
}

/// A folder as a label says it.
fn told(folder: &str) -> String {
    pack(folder).filter(|_| folder.contains("dlc")).unwrap_or_else(|| {
        let own = folder.replace('_', " ");
        let mut letters = own.trim().chars();
        let first = letters.next().map(|own| own.to_uppercase().to_string());
        first.unwrap_or_default() + letters.as_str()
    })
}

/// For files whose rows would read the same: the folders that tell each from the others, the
/// one first in which most of them differ; empty for all where no folder does.
pub fn apart(same: &[&str]) -> Vec<String> {
    let folders = |own: &&str| {
        let own = own.rsplit_once('/').map_or("", |own| own.0).to_lowercase();
        own.split('/').map(String::from).collect::<Vec<_>>()
    };
    let all: Vec<Vec<String>> = same.iter().map(folders).collect();
    let mut found = vec![String::new(); same.len()];
    let mut open = vec![(0..same.len()).collect::<Vec<usize>>()];
    while let Some(rows) = open.pop() {
        let at = |own: usize, depth: usize| all[own].get(depth).map_or("", String::as_str);
        let differ = |depth: usize| {
            rows.iter().map(|&own| at(own, depth)).collect::<std::collections::BTreeSet<_>>().len()
        };
        let deep = rows.iter().map(|&own| all[own].len()).max().unwrap_or(0);
        // Of several that tell as much the first one: it is the more general.
        let best =
            (0..deep).map(|depth| (differ(depth), depth)).max_by_key(|own| (own.0, deep - own.1));
        let Some((many, depth)) = best.filter(|own| own.0 > 1 && rows.len() > 1) else { continue };
        let mut parts = std::collections::BTreeMap::<&str, Vec<usize>>::new();
        for &own in &rows {
            parts.entry(at(own, depth)).or_default().push(own);
            let (label, more) = (&mut found[own], told(at(own, depth)));
            if !more.is_empty() {
                *label += if label.is_empty() { "" } else { " / " };
                *label += &more;
            }
        }
        if many < rows.len() {
            open.extend(parts.into_values().filter(|own| own.len() > 1));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sound_has_its_name_before_its_number() {
        let file = "data/sound/generatedsoundbanks/windows/123456.wem";
        let row = sound_row(file, Which::Anno1800, "", "Voices/hello_01.wav");
        assert!(row.starts_with("WEM  hello_01 · 123456"), "{row}");
        assert_eq!(["a.wav", "b/c", ".wav"].map(recording), ["a", "c", ".wav"]);
    }

    #[test]
    fn rows_are_those_of_the_old_program() {
        let all = [
            (
                "data/dlc01/graphics/roman/institution_01/maps/institution_01_lod2_diff_0.dds",
                Which::Anno117,
                "",
                "DDS  Institution 01 (diff) [LOD2]  · DLC 1 · Roman",
            ),
            (
                "data/base/graphics/celtic/institution_01/rdm/institution_01_main.rdm",
                Which::Anno117,
                "Celtic",
                "RDM  Celtic · Institution 01 main",
            ),
            (
                "data/graphics/props/pbr_wall_1024x1024_norm_1.dds",
                Which::Anno1800,
                "",
                "DDS  Wall (norm)",
            ),
            (
                "data/cdlc04/graphics/vehicles/airship/anim/airships_idle01.rdm",
                Which::Anno1800,
                "",
                "RDM  Airships idle 01  · CDLC 4 · airship / anim",
            ),
            (
                "data/graphics/buildings/africa/riverslot_02_a_lod0_cutout.rdm",
                Which::Anno1800,
                "",
                "RDM  River slot 02a cutout  · Africa",
            ),
            (
                "shared/graphics/legionEagle_3rdparty_LOD4.cfg",
                Which::Anno117,
                "",
                "CFG  Legion eagle third-party [LOD4]  · shared",
            ),
            ("readme", Which::Anno1800, "", "FILE  Readme"),
        ];
        for (path, which, label, expected) in all {
            assert_eq!(row(path, which, label), expected, "{path}");
        }
    }

    #[test]
    fn a_picture_leaves_its_kind_to_the_line_below() {
        let file = "data/dlc01/graphics/roman/institution_01/maps/institution_01_lod2_diff_0.dds";
        assert_eq!(picture(file, Which::Anno117), "Institution 01 [LOD2]");
    }

    #[test]
    fn files_of_one_name_differ_by_a_folder() {
        let same = ["data/base/celtic/a/x.cfg", "shared/base/roman/a/x.cfg"];
        assert_eq!(labels(&same).unwrap(), ["Celtic", "Roman"]);
        assert_eq!(
            labels(&["data/dlc03/x.cfg", "data/cdlc11/x.cfg"]).unwrap(),
            ["DLC 3", "CDLC 11"]
        );
        assert_eq!(labels(&["data/a/x.cfg", "shared/a/x.cfg"]), None);
    }

    #[test]
    fn a_label_ends_with_a_whole_word() {
        let same = [
            "data/graphics/residence_tier_01/x.cfg",
            "data/graphics/residence_tier_02_upgraded_and_painted/x.cfg",
            "data/graphics/shared_textures/x.cfg",
            "data/graphics/a_very_long_word_supercalifragilistic/x.cfg",
            "data/graphics/supercalifragilisticexpialidocious/x.cfg",
        ];
        let all = labels(&same).unwrap();
        assert_eq!(all[0], "Residence tier 01");
        assert_eq!(all[1], "Residence tier 02");
        assert_eq!(all[2], "Shared textures");
        assert_eq!(all[3], "A very long word");
        assert_eq!(all[4], "Supercalifragilistic");
        assert!(all.iter().all(|own| own.chars().count() <= LONGEST_LABEL));
        // The folder that the label says already is not said again behind the name.
        let file = "data/graphics/theory_of_evolution_of_species/maps/x_diff_0.dds";
        let row = row(file, Which::Anno1800, &fitting("Theory of evolution of species"));
        assert!(row.starts_with("DDS  Theory of evolution · "), "{row}");
        assert!(!row.contains("theory of evolution of species"), "{row}");
    }
}
