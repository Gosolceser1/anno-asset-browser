//! What a material has in the fields that a .cfg or .prp leaves out: the defaults that the shipped shaders declare.
//!
//! Anno 1800 declares them in the effects, one set for each. The words of that grammar are read from its exe
//! (app/material_params.py tells how they were found). Anno 117 declares classes in .fxm files, and each group of a
//! material names its class: `<Normal [ModelCommon]>`.
use std::collections::{HashMap, HashSet};

use crate::cfg::Node;
use crate::effects::{self, Grammar, Sources};
use crate::game::{Game, Which};
use crate::operands::place;
use crate::program::Program;

const EFFECTS: &str = "data/shaders/fx/";
const CLASSES: &str = "data/shaders/materials/";

// The functions of Anno1800.exe that each hold one word of the grammar.
const MATERIAL: u64 = 0x1_41f5_a7b0;
const CATEGORY: u64 = 0x1_41f5_a3b0;
const DEFINE: u64 = 0x1_41f5_a4b0;
const TYPES: [u64; 13] = [
    0x1_41f5_a6f0,
    0x1_41f5_a5b0,
    0x1_41f5_a9f0,
    0x1_41f5_aa30,
    0x1_41f5_aa70,
    0x1_41f5_a6b0,
    0x1_41f5_a9b0,
    0x1_41f5_a630,
    0x1_41f5_a570,
    0x1_41f5_a3f0,
    0x1_41f5_a5f0,
    0x1_41f5_a370,
    0x1_41f5_a670,
];
/// How each of them begins: lea rdx, [word].
const WORD: &str = "4053 4883ec20 488b01 488d15???????? 488bd9 488bc8 ff5050 488b03 488b4818";

/// Values by the names of the fields in lower case, as the files write them.
pub(crate) type Template = HashMap<String, String>;

#[derive(Debug, Default)]
pub struct Templates {
    /// By the path of an effect (Anno 1800) or the name of a class in lower case (Anno 117).
    all: HashMap<String, Template>,
    /// Anno 1800: all that an effect declares, by its path, also what has no default.
    declared: HashMap<String, HashSet<String>>,
    pub not_found: Vec<String>,
}

impl Templates {
    pub fn read(game: &Game) -> Self {
        let mut own = Self::default();
        match game.which {
            Which::Anno1800 => match of_effects(game) {
                Ok(all) => (own.all, own.declared) = all,
                Err(problem) => own.not_found.push(problem),
            },
            Which::Anno117 => {
                for (name, bytes) in
                    game.all(|name| name.starts_with(CLASSES) && name.ends_with(".fxm"))
                {
                    let text = bytes
                        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                        .unwrap_or_default();
                    match classes(&text) {
                        Some(found) => own.all.extend(found),
                        None => own.not_found.push(name),
                    }
                }
            }
        }
        if own.all.is_empty() {
            own.not_found.push("the defaults of the materials".into());
        }
        own
    }

    /// The fields of the material *node*, which the effect *effect* draws.
    pub(crate) fn fields<'a>(&'a self, node: &'a Node, effect: &str) -> Fields<'a> {
        Fields { node, templates: self.of(node, effect), declared: self.declared.get(effect) }
    }

    /// The templates that fill the material *node*, which the effect *effect* draws.
    fn of(&self, node: &Node, effect: &str) -> Vec<&Template> {
        let mut classes: Vec<&str> =
            node.children.iter().filter_map(|one| class_of(&one.text)).collect();
        classes.sort_unstable();
        classes.dedup();
        let classes =
            classes.into_iter().map(str::to_lowercase).filter_map(|name| self.all.get(&name));
        self.all.get(effect).into_iter().chain(classes).collect()
    }
}

/// The fields of a material: what its file says, and else what the shaders declare.
pub(crate) struct Fields<'a> {
    pub node: &'a Node,
    pub templates: Vec<&'a Template>,
    /// What counts at all; None: everything. Anno 1800 makes a block from what the effect declares (0x141e7ba20) and asks
    /// the file for each entry of it (0x141ec99b0), for the materials of a .cfg (0x141ca8e70) and of a .prp (0x141f05280).
    /// How Anno 117 does it is not known yet: there every field of a file counts.
    pub declared: Option<&'a HashSet<String>>,
}

impl Fields<'_> {
    /// Whether the game asks for the field *name*; of a vector each number has one, `cDiffuseColor.r`.
    pub fn counts(&self, name: &str) -> bool {
        let whole = name.split_once('.').map_or(name, |own| own.0);
        self.declared.is_none_or(|all| all.contains(whole))
    }

    pub fn value(&self, name: &str) -> &str {
        Some(self.node.value(name))
            .filter(|own| !own.is_empty() && self.counts(name))
            .or_else(|| self.templates.iter().find_map(|one| one.get(name)).map(String::as_str))
            .unwrap_or("")
    }

    pub fn number(&self, name: &str) -> Option<f64> {
        self.value(name).parse().ok()
    }

    pub fn is_on(&self, name: &str) -> bool {
        self.value(name) == "1"
    }

    pub fn color(&self, name: &str) -> Option<[f64; 3]> {
        let part = |part| self.number(&format!("{name}.{part}"));
        Some([part("r")?, part("g")?, part("b")?])
    }
}

/// `Common [ModelCommon]` names a class.
fn class_of(text: &str) -> Option<&str> {
    let (_, inside) = text.split_once('[')?;
    Some(inside.split_once(']')?.0.trim())
}

/// Add the default of a parameter. One of several numbers has a field for each.
fn add(template: &mut Template, kind: &str, name: &str, default: &str) {
    let value = |raw: &str| match raw.trim().trim_matches('"') {
        "true" => "1".to_string(),
        "false" => "0".to_string(),
        value => value.to_string(),
    };
    let parts: &[&str] = match (kind, kind.chars().last()) {
        ("color", _) => &["r", "g", "b"],
        (_, Some('2')) => &["x", "y"],
        (_, Some('3')) => &["x", "y", "z"],
        (_, Some('4')) => &["x", "y", "z", "w"],
        _ => &[],
    };
    let name = name.to_lowercase();
    let is_vector = kind == "color" || kind.starts_with("float") || kind.starts_with("int");
    if parts.is_empty() || !is_vector {
        template.entry(name).or_insert(value(default));
        return;
    }
    let inside = default
        .split_once('(')
        .and_then(|(_, rest)| Some(rest.rsplit_once(')')?.0))
        .unwrap_or(default);
    let numbers: Vec<&str> = inside.split(',').filter(|one| !one.trim().is_empty()).collect();
    for (at, part) in parts.iter().enumerate() {
        // A single number is meant for all of them.
        if let Some(number) = if numbers.len() == 1 { numbers.first() } else { numbers.get(at) } {
            template.entry(format!("{name}.{part}")).or_insert(value(number));
        }
    }
}

type Declared = (HashMap<String, Template>, HashMap<String, HashSet<String>>);

fn of_effects(game: &Game) -> Result<Declared, String> {
    let program = Program::open(&game.exe())?;
    let word = |function| {
        let at = program.located(function, WORD).and_then(|(at, code)| place(at, &code, 16, 16));
        at.and_then(|at| program.long_text(at))
            .ok_or(format!("a word of the material grammar in {function:#x}"))
    };
    let (material, category, define) = (word(MATERIAL)?, word(CATEGORY)?, word(DEFINE)?);
    let types = TYPES.into_iter().map(word).collect::<Result<Vec<String>, String>>()?;
    let is_source = |name: &str| {
        name.starts_with("data/shaders/") && (name.ends_with(".fx") || name.ends_with(".fxh"))
    };
    let files: HashMap<String, String> = game
        .all(is_source)
        .into_iter()
        .filter_map(|(name, bytes)| {
            Some((name, String::from_utf8_lossy(&bytes.ok()?).into_owned()))
        })
        .collect();
    let mut includes = HashMap::new();
    for (path, text) in &files {
        for (_, rest) in text
            .lines()
            .filter_map(|line| line.trim_start().strip_prefix('#')?.split_once("include"))
        {
            if let Some(target) = rest.split(['"', '<', '>']).nth(1) {
                includes.insert((path.as_str(), target), beside(path, target));
            }
        }
    }
    let sources = Sources {
        files: files.iter().map(|(path, text)| (path.as_str(), text.as_str())).collect(),
        includes: includes.iter().map(|(&from, to)| (from, to.as_str())).collect(),
    };
    let grammar = Grammar {
        material: &material,
        category: &category,
        define: &define,
        types: types.iter().map(String::as_str).collect(),
    };
    let paths: Vec<&str> = files
        .keys()
        .map(String::as_str)
        .filter(|name| name.starts_with(EFFECTS) && name.ends_with(".fx"))
        .collect();
    let found = effects::read(&paths, &sources, &grammar)
        .ok_or("the materials of the effects: a strange letter")?;
    let paths: Vec<String> = paths.into_iter().map(str::to_string).collect();
    let declared = paths.iter().cloned().zip(found.iter().map(names_of)).collect();
    Ok((paths.into_iter().zip(found.iter().map(template_of)).collect(), declared))
}

fn names_of(effect: &effects::Effect) -> HashSet<String> {
    effect.entries.iter().map(|entry| entry.name.to_lowercase()).collect()
}

fn template_of(effect: &effects::Effect) -> Template {
    let mut own = Template::new();
    // The last one that says it counts.
    for entry in effect.entries.iter().rev() {
        if let Some((_, default)) = entry.fields.iter().rfind(|(name, _)| name == "default") {
            add(&mut own, &entry.kind, &entry.name, default);
        }
    }
    own
}

/// The path that *target* means in the file *path*.
fn beside(path: &str, target: &str) -> String {
    let mut parts: Vec<&str> = path.split('/').collect();
    parts.pop();
    let target = target.replace('\\', "/");
    for part in target.split('/') {
        match part {
            ".." => drop(parts.pop()),
            "." | "" => {}
            part => parts.push(part),
        }
    }
    parts.join("/").to_lowercase()
}

/// Names, texts and single signs, without the remarks and the conditions in square brackets.
fn words(text: &str) -> Vec<&str> {
    let (mut found, mut rest) = (Vec::new(), text.trim_start());
    while let Some(first) = rest.chars().next() {
        let length = match first {
            '/' if rest.starts_with("//") => rest.find('\n').unwrap_or(rest.len()),
            '/' if rest.starts_with("/*") => rest.find("*/").map_or(rest.len(), |end| end + 2),
            '[' => rest.find(']').map_or(rest.len(), |end| end + 1),
            '"' => rest[1..].find('"').map_or(rest.len(), |end| end + 2),
            sign if is_word(sign) => rest.find(|letter| !is_word(letter)).unwrap_or(rest.len()),
            sign => sign.len_utf8(),
        };
        if !matches!(first, '/' | '[') {
            found.push(&rest[..length]);
        }
        rest = rest[length..].trim_start();
    }
    found
}

fn is_word(letter: char) -> bool {
    letter.is_alphanumeric() || matches!(letter, '_' | '.' | '-' | '+')
}

/// `material Name { section Common { kind name { default = 1, ... } ... } ... }`
fn classes(text: &str) -> Option<HashMap<String, Template>> {
    let words = words(text);
    let (mut found, mut at) = (HashMap::new(), 0);
    while at < words.len() {
        let [&"material", name, &"{"] = words.get(at..at + 3)?.iter().collect::<Vec<_>>()[..]
        else {
            return None;
        };
        let (mut own, mut depth) = (Template::new(), 1);
        at += 3;
        while depth > 0 {
            match *words.get(at..at + 3)? {
                ["section", _, "{"] => (depth, at) = (depth + 1, at + 3),
                [kind, name, "{"] => {
                    let end = at + 3 + words[at + 3..].iter().position(|&word| word == "}")?;
                    if let Some(default) = default_of(&words[at + 3..end]) {
                        add(&mut own, kind, name, &default);
                    }
                    at = end + 1;
                }
                ["}", ..] => (depth, at) = (depth - 1, at + 1),
                _ => return None,
            }
            // The last bracket has nothing behind it.
            while depth > 0 && words.get(at) == Some(&"}") {
                (depth, at) = (depth - 1, at + 1);
            }
        }
        found.insert(name.to_lowercase(), own);
    }
    Some(found)
}

fn default_of(words: &[&str]) -> Option<String> {
    let at = words.windows(2).position(|two| two == ["default", "="])? + 2;
    let mut depth = 0;
    let own = words[at..].iter().take_while(|&&word| {
        depth += i32::from(word == "(") - i32::from(word == ")");
        word != "," || depth > 0
    });
    Some(own.copied().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_class_declares_its_defaults() {
        let text = "material Some [option: A, B]\n{ section One [required: A] { color cA { max = color(2.0), \
                    default = color(1.0) } // no {\n define B_ON { default = false, } float2 cC { default = \
                    float2(0.5, -1) } } Texture2D cD { default = \"a/b.png\" } }";
        let found = classes(text).unwrap();
        let own = &found["some"];
        let told = |name: &str| own.get(name).map(String::as_str);
        assert_eq!((told("ca.b"), told("b_on")), (Some("1.0"), Some("0")));
        assert_eq!(
            (told("cc.x"), told("cc.y"), told("cd")),
            (Some("0.5"), Some("-1"), Some("a/b.png"))
        );
        assert_eq!(classes("material Some { float"), None);
    }

    #[test]
    fn only_what_is_declared_counts() {
        let node = Node::read("<cOpacity>0.4</cOpacity><cTint.r>2</cTint.r>");
        let known = HashSet::from(["ctint".to_owned()]);
        let of = |declared| Fields { node: &node, templates: Vec::new(), declared };
        assert_eq!((of(None).value("copacity"), of(None).value("ctint.r")), ("0.4", "2"));
        let own = of(Some(&known));
        assert_eq!((own.value("copacity"), own.value("ctint.r")), ("", "2"));
    }

    #[test]
    #[ignore = "reads the installed games"]
    fn the_effects_of_anno_1800_say_what_counts() {
        let open = |name: &str| {
            let folder = format!("C:/Program Files (x86)/Steam/steamapps/common/{name}");
            Game::open(folder.as_ref()).unwrap()
        };
        let node = Node::read("<cOpacity>0.4</cOpacity><cEmissiveColor.r>2</cEmissiveColor.r>");
        let game = open("Anno 1800");
        let shaders = game.shaders();
        for (effect, opacity, glow) in [
            ("model_pbr", "", "2"),
            ("model_water", "", ""),
            ("decal_terrain", "", ""),
            ("model_decal", "0.4", "2"),
            ("model_glass", "", ""),
        ] {
            let own = shaders.templates.fields(&node, &format!("{EFFECTS}{effect}.fx"));
            assert!(own.declared.is_some(), "{effect}");
            let found = (own.value("copacity"), own.value("cemissivecolor.r"));
            assert_eq!(found, (opacity, glow), "{effect}");
        }
        for (effect, asks) in [
            ("prop_plant", true),
            ("prop_decal_detail", true),
            ("cloth", true),
            ("prop_decal", false),
        ] {
            let own = shaders.templates.fields(&node, &format!("{EFFECTS}{effect}.fx"));
            assert_eq!(own.counts("calpharef"), asks, "{effect}");
        }
        let game = open("Anno 117 - Pax Romana");
        let own = game.shaders().templates.fields(&node, &format!("{EFFECTS}model_pbr.fx"));
        assert_eq!((own.declared, own.value("copacity")), (None, "0.4"));
    }

    #[test]
    fn a_material_names_its_classes() {
        let all = [("modelcommon".into(), Template::new())].into();
        let templates = Templates { all, ..Templates::default() };
        let node = Node::read("<A [ModelCommon]></A [ModelCommon]><B>B [ModelCommon]</B><C>1</C>");
        assert_eq!(templates.of(&node, "").len(), 1);
        assert_eq!(
            beside("data/shaders/fx/a.fx", "../include\\B.fxh"),
            "data/shaders/include/b.fxh"
        );
    }
}
