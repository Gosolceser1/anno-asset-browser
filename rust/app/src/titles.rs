//! What the parts of a model are called: `words` of app/part_titles.py and the rows of
//! app/outliner_panel.py. A part is a material, as everywhere where one is clicked.
use std::collections::HashMap;

use anno_files::layers::RippleKind;
use anno_files::material::{Alpha, Material, Written};
use anno_files::plants::Sway;

use crate::desk::thousands;

/// That of a decal, which the .cfg gives none.
const DECAL: &str = "anno_decal";
/// The fact that names its picture.
pub const PICTURE: &str = "Diffuse";

/// How one part is called.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Title {
    /// Among those of its file.
    pub part: String,
    /// After its file; "": it is on none.
    pub file: String,
    /// In the list of parts.
    pub row: String,
}

/// Whether that says nothing: v, var or lod with a number, a number alone, and so on.
fn says_nothing(word: &str) -> bool {
    let own = word.to_ascii_lowercase();
    let after = |own: &str| own.trim_start_matches(|own: char| own.is_ascii_digit()).to_string();
    let is_end = |own: &str| {
        own.is_empty()
            || matches!(own, "a" | "b" | "c" | "d" | "e")
            || own.chars().all(|own| own == 'x')
    };
    let heads = ["", "v", "var", "lod"];
    if heads.iter().filter_map(|head| own.strip_prefix(head)).any(|own| is_end(&after(own))) {
        return true;
    }
    let rest = after(&own);
    let is_counted = rest.len() < own.len() && matches!(rest.as_str(), "dif" | "diff" | "k");
    is_counted || matches!(own.as_str(), "daynight" | "lp" | "new" | "mesh")
}

/// Without a number at the end, behind two letters; that of "tier04" stays.
fn unnumbered(word: &str) -> &str {
    let own = word.trim_end_matches(|own: char| own.is_ascii_digit());
    let mut last = own.chars().rev();
    let has_letters = (0..2).all(|_| last.next().is_some_and(|own| own.is_ascii_alphabetic()));
    let is_tier = own.to_ascii_lowercase().ends_with("tier");
    if has_letters && !is_tier { own } else { word }
}

/// "tree_moderate_var01_01" reads "tree moderate"; a name of numbers alone stays as it is.
pub fn words(name: &str) -> String {
    let letters: Vec<char> = name.chars().collect();
    let mut apart = String::new();
    for (at, &own) in letters.iter().enumerate() {
        // dirtyCanal
        let is_joined = own.is_ascii_uppercase()
            && at > 0
            && letters[at - 1].is_ascii_lowercase()
            && letters.get(at + 1).is_some_and(char::is_ascii_lowercase);
        if is_joined {
            apart.push(' ');
            apart.push(own.to_ascii_lowercase());
        } else {
            apart.push(own);
        }
    }
    let kept: Vec<&str> = apart
        .split(|own: char| own == '_' || own.is_whitespace())
        .filter(|own| !says_nothing(own))
        .map(unnumbered)
        .collect();
    if kept.is_empty() { apart } else { kept.join(" ") }
}

/// The name of a file in plain words; "" for no file.
pub fn of_file(path: &str) -> String {
    let base = path.rsplit('/').next().unwrap_or(path);
    let stem = base.rsplit_once('.').map_or(base, |own| own.0);
    if stem.is_empty() { String::new() } else { words(stem) }
}

/// The *names* of the materials of one file in plain words, without what all of them share. Two
/// that would read the same keep their numbers.
fn labels(names: &[String]) -> Vec<String> {
    let split: Vec<Vec<&str>> = names.iter().map(|own| own.split('_').collect()).collect();
    let is_shared = |part: &str| split.len() > 1 && split.iter().all(|own| own.contains(&part));
    let kept: Vec<String> = split
        .iter()
        .zip(names)
        .map(|(own, name)| {
            let own: Vec<&str> = own.iter().copied().filter(|own| !is_shared(own)).collect();
            let own = own.join("_");
            if own.is_empty() { name.clone() } else { own }
        })
        .collect();
    let plain: Vec<String> = kept.iter().map(|own| words(own)).collect();
    let is_alone = |text: &String| plain.iter().filter(|own| *own == text).count() == 1;
    let each = plain.iter().zip(&kept);
    each.map(|(own, name)| if is_alone(own) { own.clone() } else { name.replace('_', " ") })
        .collect()
}

/// A .cfg is XML, and so are the names in it.
pub fn unescaped(text: &str) -> String {
    let signs = [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&apos;", "'"), ("&amp;", "&")];
    signs.iter().fold(text.to_string(), |own, (from, to)| own.replace(from, to))
}

/// What of a fact is shown while nobody asks for more, and how it is called then (_USUAL).
const USUAL: [(&str, &str); 9] = [
    ("Triangles", "Triangles"),
    ("Material", "Material"),
    ("Model file", "Model"),
    ("Shader", "Shader"),
    ("LOD", "LOD"),
    ("Alpha", "Alpha"),
    ("Double-sided", "Double-sided"),
    ("Cloth", "Cloth"),
    ("Diffuse", "Texture"),
];

/// One material of a file.
#[derive(Clone, Debug, Default)]
pub struct Row {
    /// Its place among the looks of the model.
    pub number: usize,
    pub name: String,
    /// The name in plain words.
    pub label: String,
    pub triangles: usize,
    /// All that is known of it, each with its label.
    pub facts: Vec<(&'static str, String)>,
    /// Where the game's files say it: `all` tells it.
    pub written: Written,
}

impl Row {
    /// All that is known of it, and all that its file sets. That is put together only when it is
    /// asked for: a large building has thousands of these rows.
    pub fn all(&self) -> Vec<(&'static str, String)> {
        let mut found = self.facts.clone();
        let Some(said) = &self.written.by else { return found };
        let kind = if said.file.to_lowercase().ends_with(".prp") { "PRP" } else { "CFG" };
        found.push((kind, said.file.clone()));
        if let Some(group) = self.written.group {
            found.push(("RDM group", (group + 1).to_string()));
        }
        found.push(("Material there", (said.number + 1).to_string()));
        let own = said.settings.iter().map(|(name, value)| ("", format!("{name} = {value}")));
        found.extend(own);
        found
    }

    /// The few facts that say what it is; files without their folders.
    pub fn usual(&self) -> Vec<(&'static str, String)> {
        let own = self.facts.iter().filter_map(|(label, value)| {
            let called = USUAL.iter().find(|own| own.0 == *label)?.1;
            Some((called, value.rsplit('/').next().unwrap_or(value).to_string()))
        });
        own.collect()
    }
}

/// One file of the model with its materials.
#[derive(Clone, Debug, Default)]
pub struct Group {
    /// Which object of a scene has it.
    pub object: usize,
    pub path: String,
    pub title: String,
    pub is_ground: bool,
    pub rows: Vec<Row>,
}

impl Group {
    pub fn triangles(&self) -> usize {
        self.rows.iter().map(|own| own.triangles).sum()
    }
}

/// The titles of files side by side: those that would read the same get what their names differ
/// in, two of one name a number.
fn of_files(paths: &[&str]) -> Vec<String> {
    let plain: Vec<String> = paths.iter().map(|own| of_file(own)).collect();
    let stem = |path: &str| {
        let base = path.rsplit('/').next().unwrap_or(path);
        let own = base.rsplit_once('.').map_or(base, |own| own.0);
        let bare = own.trim_end_matches(|own: char| own.is_ascii_digit());
        let is_level = bare.len() < own.len() && bare.ends_with("_lod");
        if is_level { bare.trim_end_matches("_lod") } else { own }.to_string()
    };
    let stems: Vec<String> = paths.iter().map(|own| stem(own)).collect();
    let mut titles: Vec<String> = Vec::new();
    for (title, own) in plain.iter().zip(&stems) {
        let alike: Vec<Vec<&str>> = plain
            .iter()
            .zip(&stems)
            .filter(|other| other.0 == title)
            .map(|other| other.1.split('_').collect())
            .collect();
        let is_shared = |part: &&str| alike.iter().all(|own| own.contains(part));
        let differs = own.split('_').filter(|part| !title.is_empty() && !is_shared(part));
        titles.push(std::iter::once(title.as_str()).chain(differs).collect::<Vec<_>>().join(" "));
    }
    let many = |own: &String, all: &[String]| all.iter().filter(|other| *other == own).count();
    let number = |(at, own): (usize, &String)| {
        if own.is_empty() || many(own, &titles) < 2 {
            return own.clone();
        }
        format!("{own} ({})", many(own, &titles[..at]) + 1)
    };
    titles.iter().enumerate().map(number).collect()
}

/// The number of the detail level in the name of a file.
fn level(path: &str) -> Option<&str> {
    let base = path.rsplit('/').next()?;
    let after = &base[base.to_ascii_lowercase().rfind("lod")? + 3..];
    after.get(..1).filter(|own| own.as_bytes()[0].is_ascii_digit())
}

/// What the colours of the vertices tell the *effect* of that material: they are numbers, no paint.
/// By what the material asks for, not by whether its mesh has them: vertex_data_role in
/// app/prp_fields.py.
fn vertex_colors(own: &Material, effect: &str) -> Vec<&'static str> {
    let follows = own.follow.as_ref().is_some_and(|own| own.is_weighted || own.has_pivots);
    let ripples = own.layers.ripples.as_ref();
    let (wind, leaves) = match own.sway {
        Some(Sway::Prop { .. }) => (true, false),
        Some(Sway::Plant { has_leaf_mask, .. }) => (false, has_leaf_mask),
        _ => (false, false),
    };
    [
        (effect == "cloth", "where a cloth is held"),
        (follows, "how far it follows the ground"),
        (wind, "how far the wind moves it"),
        (leaves, "what is leaf"),
        (own.surface.plant_shade.is_some(), "shade of a plant"),
        (own.layers.second.is_some(), "where the second texture is"),
        (
            ripples.is_some_and(|own| matches!(own.kind, RippleKind::Model { by_color: true, .. })),
            "how strong its ripples are",
        ),
    ]
    .into_iter()
    .filter_map(|(is_so, words)| is_so.then_some(words))
    .collect()
}

fn facts(
    own: &Material,
    name: &str,
    (number, path): (usize, &str),
    triangles: usize,
) -> Vec<(&'static str, String)> {
    let floats = |own: &[f64]| {
        let own: Vec<String> = own.iter().map(|own| format!("{own:.3}")).collect();
        format!("({})", own.join(", "))
    };
    let effect = own.effect.rsplit('/').next().unwrap_or_default();
    let effect = effect.rsplit_once('.').map_or(effect, |own| own.0);
    let (alpha, cutoff) = match own.alpha {
        Alpha::Opaque => ("OPAQUE", None),
        Alpha::Mask(least) => ("MASK", Some(format!("{least:.3}"))),
        Alpha::Blend => ("BLEND", None),
        Alpha::Cut => ("CUTOUT", None),
    };
    let text = |own: &Option<String>| own.clone().unwrap_or_default();
    let mut found = vec![
        ("Index", number.to_string()),
        ("Triangles", thousands(triangles)),
        ("Material", name.into()),
        ("Model file", path.into()),
        ("Shader", effect.into()),
        ("ShaderID", own.shader.map(|own| own.to_string()).unwrap_or_default()),
        ("LOD", level(path).unwrap_or_default().into()),
        ("Alpha", alpha.into()),
        ("Alpha cutoff", cutoff.unwrap_or_default()),
        ("Double-sided", if own.is_double_sided { "yes".into() } else { String::new() }),
        (
            "Cloth",
            if effect.to_lowercase().contains("cloth") { "yes".into() } else { String::new() },
        ),
        (PICTURE, own.diffuse.clone().unwrap_or("none".into())),
        ("Diffuse colour", floats(&own.color)),
        ("Normal", text(&own.normal)),
        ("Metal", text(&own.metallic)),
        ("Gloss", text(&own.gloss)),
        ("Night glow", text(&own.night_glow)),
        ("Vertex colours are", vertex_colors(own, effect).join(" + ")),
        ("Not in the game's files", own.missing.join(", ")),
    ];
    found.retain(|own| !own.1.is_empty());
    found
}

/// All parts of a model by their files, as they come first in it. *triangles*: how many each of
/// the *looks* has; without any it is no part.
pub fn groups(
    looks: &[Material],
    (files, objects): (&[String], &[usize]),
    triangles: &[usize],
) -> Vec<Group> {
    let mut found: Vec<Group> = Vec::new();
    let mut places: HashMap<(usize, &str), usize> = HashMap::new();
    for (number, own) in looks.iter().enumerate().filter(|own| triangles[own.0] > 0) {
        let path = files.get(number).map_or("", String::as_str);
        let name = match own.name.as_str() {
            "" if path.is_empty() => DECAL.into(),
            "" => format!("material {}", number + 1),
            own => unescaped(own),
        };
        let object = objects.get(number).copied().unwrap_or_default();
        let at = *places.entry((object, path)).or_insert_with(|| {
            found.push(Group { object, path: path.into(), ..Group::default() });
            found.len() - 1
        });
        let facts = facts(own, &name, (number, path), triangles[number]);
        let (triangles, written) = (triangles[number], own.origin.written.clone());
        let row = Row { number, name, facts, triangles, written, ..Row::default() };
        found[at].rows.push(row);
    }
    for own in &mut found {
        own.is_ground = own.path.is_empty() && own.rows.iter().all(|own| own.name == DECAL);
        let names: Vec<String> = own.rows.iter().map(|own| own.name.clone()).collect();
        for (row, label) in own.rows.iter_mut().zip(labels(&names)) {
            row.label = label;
        }
    }
    found.sort_by_key(|own| own.object);
    for found in found.chunk_by_mut(|one, other| one.object == other.object) {
        let path = |own: &Group| if own.is_ground { "ground".into() } else { own.path.clone() };
        let paths: Vec<String> = found.iter().map(path).collect();
        let titles = of_files(&paths.iter().map(String::as_str).collect::<Vec<_>>());
        for (own, title) in found.iter_mut().zip(titles) {
            own.title = if title.is_empty() { "(no source file)".into() } else { title };
        }
    }
    found
}

/// How the part with that *number* is called.
pub fn title(groups: &[Group], number: usize) -> Option<Title> {
    let find = |own: &Group| own.rows.iter().position(|own| own.number == number);
    let (own, at) = groups.iter().find_map(|own| Some((own, find(own)?)))?;
    let (part, file) = (own.rows[at].label.clone(), of_file(&own.path));
    let row = match own.rows.len() {
        _ if own.is_ground => "ground".into(),
        1 if !own.path.is_empty() => file.clone(),
        _ => part.clone(),
    };
    Some(Title { part, file, row })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_of_a_material_has_what_its_file_sets() {
        let settings = vec![("shaderid".to_string(), "8".to_string())];
        let by = Some(std::sync::Arc::new(anno_files::material::Said {
            file: "a/b.cfg".into(),
            number: 0,
            settings,
        }));
        let mut own = Row { facts: vec![("Triangles", "5".into())], ..Row::default() };
        assert_eq!(own.all(), own.facts); // no file says it
        own.written = Written { by, group: Some(2) };
        let told: Vec<String> =
            own.all().iter().map(|(label, value)| format!("{label}|{value}")).collect();
        let wanted =
            ["Triangles|5", "CFG|a/b.cfg", "RDM group|3", "Material there|1", "|shaderid = 8"];
        assert_eq!(told, wanted);
    }

    #[test]
    fn what_the_colours_of_the_vertices_are() {
        let sway = Some(Sway::Prop { trunk: 1.0, leaf: 1.0, is_grass: false, field: None });
        let own = Material { sway, ..Material::default() };
        assert_eq!(vertex_colors(&own, "prop_plant"), ["how far the wind moves it"]);
        assert_eq!(vertex_colors(&Material::default(), "cloth"), ["where a cloth is held"]);
        assert!(vertex_colors(&Material::default(), "model_pbr").is_empty());
    }

    #[test]
    fn a_name_is_said_in_words_as_in_python() {
        // What words() of app/part_titles.py gives.
        for (name, said) in [
            ("tree_moderate_var01_01", "tree moderate"),
            ("dirtyCanal", "dirty canal"),
            ("residence_tier04", "residence tier04"),
            ("detail01_lod2", "detail"),
            ("t2_wall_12diff", "t2 wall"),
            ("01_02", "01_02"),
            ("box_xx_a", "box"),
        ] {
            assert_eq!(words(name), said, "{name}");
        }
    }

    #[test]
    fn the_materials_of_one_file_are_told_apart() {
        let names = ["pbr_ut_walls_248b7a7e_5", "pbr_ut_props_248b7a7e_2"].map(String::from);
        assert_eq!(labels(&names), ["walls", "props"]);
        let alike = ["wall_01", "wall_02"].map(String::from);
        assert_eq!(labels(&alike), ["01", "02"]);
    }

    #[test]
    fn files_that_would_read_the_same_are_told_apart() {
        // What file_titles() of app/outliner_panel.py gives.
        let paths = ["a/house_01_lod0.rdm", "a/house_02_lod0.rdm", "b/tree.rdm", "c/tree.rdm", ""];
        assert_eq!(of_files(&paths), ["house 01", "house 02", "tree (1)", "tree (2)", ""]);
    }
}
