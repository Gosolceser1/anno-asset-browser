//! What is different between two versions of the other settings files of a game: the lists of names (datasets.xml), the
//! templates, the defaults of each property (properties.xml) and the English texts.
//!
//! An entry is known by its name, a text by its number. The values of two are compared as those of two assets are
//! (settings.rs); the items of a list of names by their names, because their order says nothing about which is which.
use std::collections::{HashMap, HashSet};

use super::settings::{Both, Change, elements, said, value};
use crate::archive;
use crate::patch::tree::{Place, TOP, Tree};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    DataSets,
    Templates,
    Defaults,
    Texts,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Named {
    pub name: String,
    /// Empty for what is new or gone, but for a text: there it is the text.
    pub changes: Vec<Change>,
}

/// The files that are compared beside assets.xml, each with where the game has it. The lists of names have no reader of
/// ours for both games, so their place stands here: found in the archives of each, and NOT FOUND is said.
fn files(game: crate::game::Which) -> [(Which, &'static str); 4] {
    let own = crate::catalogue::sources(game);
    let sets = match game {
        crate::game::Which::Anno1800 => "data/config/export/main/asset/datasets.xml",
        crate::game::Which::Anno117 => "data/base/config/game/datasets.xml",
    };
    [
        (Which::DataSets, sets),
        (Which::Templates, own.templates),
        (Which::Defaults, own.properties),
        (Which::Texts, own.texts),
    ]
}

/// Where the game has them.
pub fn names(game: crate::game::Which) -> [&'static str; 4] {
    files(game).map(|own| own.1)
}

/// One of these files in two versions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct List {
    pub file: String,
    /// How many entries there were and are.
    pub counts: [usize; 2],
    pub added: Vec<Named>,
    pub gone: Vec<Named>,
    pub changed: Vec<Named>,
    /// Why it was not compared.
    pub not: Option<String>,
}

fn named(tree: &Tree, own: Place, tag: &str) -> Option<String> {
    tree.child(own, tag.as_bytes()).map(|own| said(&tree.text(own))).filter(|own| !own.is_empty())
}

/// The entries below *own*, each with what it is known by and where its values stand.
fn gathers(tree: &Tree, which: Which, own: Place, to: &mut Vec<(String, Place)>) {
    for below in elements(tree, own) {
        let tag = said(tree.name(below));
        match which {
            Which::DataSets if tag == "DataSet" => {
                to.extend(named(tree, below, "Name").map(|own| (own, below)));
            }
            Which::Templates if tag == "Template" => {
                to.extend(named(tree, below, "Name").map(|own| (own, below)));
            }
            Which::Defaults if tag == "DefaultValues" || tag == "DefaultContainerValues" => {
                let all = elements(tree, below).into_iter();
                to.extend(all.map(|own| (format!("{tag}/{}", said(tree.name(own))), own)));
            }
            Which::Texts if tag == "Text" => {
                let number = named(tree, below, "GUID").or_else(|| named(tree, below, "LineId"));
                to.extend(number.zip(tree.child(below, b"Text")));
            }
            _ => gathers(tree, which, below, to),
        }
    }
}

/// An entry that is there twice: the later one has its count behind its name, so none is left out.
fn entries(tree: &Tree, which: Which) -> Vec<(String, Place)> {
    let mut all = Vec::new();
    gathers(tree, which, TOP, &mut all);
    let mut counts: HashMap<String, usize> = HashMap::new();
    for (name, _) in &mut all {
        let count = counts.entry(name.clone()).or_default();
        *count += 1;
        if *count > 1 {
            *name = format!("{name} ({count})");
        }
    }
    all
}

/// All of them. *read*: the older and the newer text of a file of the game, or why there is none.
pub fn all(
    game: crate::game::Which,
    read: impl Fn(&str) -> Result<(Vec<u8>, Vec<u8>), String> + Sync,
) -> Vec<List> {
    archive::each(&files(game), |(which, name)| {
        let file = name.rsplit('/').next().unwrap_or(name);
        match read(name) {
            Ok((old, new)) => compared(*which, file, old, new),
            Err(why) => List { file: file.into(), not: Some(why), ..List::default() },
        }
    })
}

/// *old* and *new*: two whole texts of the *file*.
fn compared(which: Which, file: &str, old: Vec<u8>, new: Vec<u8>) -> List {
    let mut own = List { file: file.into(), ..List::default() };
    let (old, new) = match (Tree::read(old), Tree::read(new)) {
        (Ok(old), Ok(new)) => (old, new),
        (Err(why), _) | (_, Err(why)) => {
            own.not = Some(format!("could not be read: {why}"));
            return own;
        }
    };
    let (was, is) = (entries(&old, which), entries(&new, which));
    own.counts = [was.len(), is.len()];
    let places: HashMap<&str, Place> = was.iter().map(|own| (&*own.0, own.1)).collect();
    for (name, at) in &is {
        let Some(before) = places.get(&**name) else {
            let text = |is| Change { path: String::new(), old: None, new: Some(is) };
            own.added.push(alone(which, name, &new, *at, text));
            continue;
        };
        let mut both = Both::of(&old, &new, which == Which::DataSets);
        both.goes(*before, *at, "");
        if !both.changes.is_empty() {
            own.changed.push(Named { name: name.clone(), changes: both.changes });
        }
    }
    let now: HashSet<&str> = is.iter().map(|own| &*own.0).collect();
    for (name, at) in was.iter().filter(|own| !now.contains(&*own.0)) {
        let text = |was| Change { path: String::new(), old: Some(was), new: None };
        own.gone.push(alone(which, name, &old, *at, text));
    }
    own
}

fn alone(
    which: Which,
    name: &str,
    tree: &Tree,
    at: Place,
    change: impl Fn(String) -> Change,
) -> Named {
    let is_text = which == Which::Texts;
    let changes = is_text.then(|| change(value(tree, at))).into_iter().collect();
    Named { name: name.into(), changes }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where, what it was and what it is.
    type Row<'a> = (&'a str, Option<&'a str>, Option<&'a str>);

    fn rows(own: &[Named]) -> Vec<(&str, Vec<Row<'_>>)> {
        own.iter()
            .map(|own| {
                let all = own.changes.iter();
                let all = all.map(|own| (&*own.path, own.old.as_deref(), own.new.as_deref()));
                (&*own.name, all.collect())
            })
            .collect()
    }

    #[test]
    fn an_item_is_known_by_its_name_and_not_by_its_place() {
        let set = |name: &str, items: &[(&str, u8)]| {
            let item =
                |own: &(&str, u8)| format!("<Item><Name>{}</Name><Id>{}</Id></Item>", own.0, own.1);
            let items: String = items.iter().map(item).collect();
            format!("<DataSet><Name>{name}</Name><Id>1</Id><Items>{items}</Items></DataSet>")
        };
        let all = |own: String| format!("<DataSets><Group>{own}</Group></DataSets>").into_bytes();
        let old = all(set("Ground", &[("Water", 0), ("Coast", 1)]) + &set("Gone", &[("A", 0)]));
        let new = all(set("Ground", &[("Land", 0), ("Water", 1), ("Coast", 1)]) + &set("New", &[]));
        let own = compared(Which::DataSets, "datasets.xml", old, new);
        assert_eq!(own.counts, [2, 2]);
        assert_eq!(rows(&own.added), [("New", vec![])]);
        assert_eq!(rows(&own.gone), [("Gone", vec![])]);
        let land = "<Item><Name>Land</Name><Id>0</Id></Item>";
        let changes =
            vec![("/Items/Water/Id", Some("0"), Some("1")), ("/Items/Land", None, Some(land))];
        assert_eq!(rows(&own.changed), [("Ground", changes)]);
    }

    #[test]
    fn templates_defaults_and_texts_are_told_by_value() {
        let of = |which, old: &str, new: &str| compared(which, "", old.into(), new.into());
        let template = |own: &str| {
            format!(
                "<Templates><Group><Name>G</Name><Group><Template><Name>House</Name><Properties>\
                 <Building><Turns>{own}</Turns></Building></Properties></Template></Group></Group></Templates>"
            )
        };
        let own = of(Which::Templates, &template("1"), &template("0"));
        let change = ("/Properties/Building/Turns", Some("1"), Some("0"));
        assert_eq!(rows(&own.changed), [("House", vec![change])]);

        let defaults = |own: &str| {
            format!(
                "<Properties><Groups><Group><DefaultContainerValues><Cost><A>1</A></Cost></DefaultContainerValues>\
                 <DefaultValues><Cost><A>{own}</A></Cost></DefaultValues></Group></Groups></Properties>"
            )
        };
        let own = of(Which::Defaults, &defaults("1"), &defaults("2"));
        assert_eq!(own.counts, [2, 2]);
        assert_eq!(
            rows(&own.changed),
            [("DefaultValues/Cost", vec![("/A", Some("1"), Some("2"))])]
        );

        let texts = |own: &str| format!("<TextExport><Texts>{own}</Texts></TextExport>");
        let text = |tag: &str, number: i64, own: &str| {
            format!("<Text><{tag}>{number}</{tag}><Text>{own}</Text></Text>")
        };
        let old = texts(&(text("GUID", 7, "Bridge") + &text("LineId", -8, "Wall")));
        let new = texts(&(text("LineId", -8, "High wall") + &text("LineId", -9, "Gate")));
        let own = of(Which::Texts, &old, &new);
        assert_eq!(rows(&own.changed), [("-8", vec![("", Some("Wall"), Some("High wall"))])]);
        assert_eq!(rows(&own.added), [("-9", vec![("", None, Some("Gate"))])]);
        assert_eq!(rows(&own.gone), [("7", vec![("", Some("Bridge"), None)])]);
    }

    #[test]
    fn what_cannot_be_read_says_so() {
        let own = compared(Which::DataSets, "datasets.xml", b"<DataSets>".into(), b"<A/>".into());
        assert!(own.not.is_some());
    }
}
