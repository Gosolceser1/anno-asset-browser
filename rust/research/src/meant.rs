//! What the studio itself says a tag of assets.xml is: type, default, limits, names and, in Anno 1800, a sentence.
//! Each game ships the description that the studio's editor works with. PROVEN by it: type, default, limits, names. Its
//! sentence is a lead: what the program does with the tag stands in the exe.
use std::path::Path;

use anno_files::archive::{kept, live, open_all};
use anno_files::cfg::Node;

use crate::word::Word;

const SHOWN: usize = 3; // properties that have such a tag and are told whole
const NAMES: usize = 14; // of a choice, or of what a property holds
const DEFINITION: &str = "valuedefinition";

/// Where a game keeps the definitions, and the names that a choice has.
pub struct Source {
    pub definitions: &'static str,
    pub names: &'static str,
}

pub fn source(is_117: bool) -> Source {
    if is_117 {
        Source {
            definitions: "data/base/config/export/properties-meta.xml",
            names: "data/base/config/game/datasets.xml",
        }
    } else {
        Source {
            definitions: "data/config/export/main/asset/properties-toolone.xml",
            names: "data/config/export/main/asset/datasets.xml",
        }
    }
}

pub fn plain(text: &str) -> String {
    let marks = [("&quot;", "\""), ("&apos;", "'"), ("&lt;", "<"), ("&gt;", ">"), ("&amp;", "&")];
    let text = marks.iter().fold(text.to_owned(), |own, (from, to)| own.replace(from, to));
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The first of them, and how many more there are.
fn listed<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let all: Vec<&str> = names.filter(|own| !own.is_empty()).collect();
    let more = all.len().saturating_sub(NAMES);
    let own = all[..all.len() - more].join(", ");
    if more > 0 { format!("{own} and {more} more") } else { own }
}

/// What a tag is, with the tags it stands in, the property first.
struct Meant<'a> {
    path: Vec<&'a str>,
    own: &'a Node,
    group: &'a Node,
}

pub fn inside(own: &Node) -> impl Iterator<Item = &Node> {
    let parts = own.children.iter().filter(|one| matches!(&*one.name, "items" | "properties"));
    let direct = own.children.iter();
    direct.chain(parts.flat_map(|one| &one.children)).filter(|one| one.name == DEFINITION)
}

/// Every definition under *own* that the *word* names.
fn gather<'a>(
    own: &'a Node,
    path: &[&'a str],
    group: &'a Node,
    word: &Word,
    to: &mut Vec<Meant<'a>>,
) {
    let name = own.value("name").trim();
    let path = [path, &[name]].concat();
    if !word.places(name.as_bytes(), 0..name.len()).is_empty() {
        to.push(Meant { path: path.clone(), own, group });
    }
    inside(own).for_each(|one| gather(one, &path, group, word, to));
}

fn in_groups<'a>(own: &'a Node, word: &Word, to: &mut Vec<Meant<'a>>) {
    for one in &own.children {
        match &*one.name {
            "property" => gather(one, &[], own, word, to),
            "properties" | "groups" | "group" => in_groups(one, word, to),
            _ => {}
        }
    }
}

impl Meant<'_> {
    /// What a new asset gets, or a new entry of the list that it stands in.
    fn default(&self) -> Option<String> {
        ["defaultvalues", "defaultcontainervalues"]
            .iter()
            .zip(["default", "in a new entry"])
            .find_map(|(from, what)| {
                let down = |own: &Node, name: &&str| own.child(&name.to_lowercase()).cloned();
                let from = self.group.child(from)?.clone();
                let own = self.path.iter().try_fold(from, |own, name| down(&own, name))?;
                let text = plain(&own.text);
                (!text.is_empty()).then(|| format!("{what} {text}"))
            })
    }

    /// One line. *sets*: the names of all choices.
    fn told(&self, sets: Option<&Node>) -> String {
        let value = |name: &str| Some(plain(self.own.value(name))).filter(|own| !own.is_empty());
        let holds = || listed(inside(self.own).map(|own| own.value("name").trim()));
        let holds = Some(holds()).filter(|own| !own.is_empty()).map(|own| format!("holds {own}"));
        let set = value("dataset").map(|name| {
            let of = sets.and_then(|own| set(own, &name));
            let names =
                of.and_then(|own| own.child("items")).into_iter().flat_map(|own| &own.children);
            match listed(names.map(|own| own.value("name").trim())) {
                own if own.is_empty() => format!("one of {name} (names NOT FOUND)"),
                own => format!("one of {name}: {own}"),
            }
        });
        let parts = [
            Some(value("datatype").unwrap_or_else(|| "a property".into())),
            value("min").map(|own| format!("at least {own}")),
            value("max").map(|own| format!("at most {own}")),
            self.default(),
            value("neededproperty").map(|own| format!("an asset with {own}")),
            set,
            holds,
            value("description").map(|own| format!("\"{own}\"")),
        ];
        let parts: Vec<String> = parts.into_iter().flatten().collect();
        format!("  is: {}: {}\n", self.path.join("/"), parts.join("; "))
    }
}

fn set<'a>(own: &'a Node, name: &str) -> Option<&'a Node> {
    let is_it = |one: &&Node| one.name == "dataset" && one.value("name").trim() == name;
    let deeper = || own.children.iter().filter(|one| one.name != "dataset");
    own.children.iter().find(is_it).or_else(|| deeper().find_map(|one| set(one, name)))
}

fn lines(definitions: &Node, sets: Option<&Node>, word: &Word) -> String {
    let mut found = Vec::new();
    in_groups(definitions, word, &mut found);
    let mut told: String = found.iter().take(SHOWN).map(|own| own.told(sets)).collect();
    if found.len() > SHOWN {
        let more: Vec<String> = found[SHOWN..].iter().map(|own| own.path.join("/")).collect();
        told += &format!("  is also: {}\n", listed(more.iter().map(String::as_str)));
    }
    told
}

/// What the game in *folder* says the *word* is, a line for each property that has it. Empty: it is no such name.
pub fn told(folder: &Path, is_117: bool, word: &Word) -> Result<String, String> {
    let from = source(is_117);
    let archives = open_all(&folder.join("maindata"))?;
    let files = live(&archives, |name| name == from.definitions || name == from.names);
    let read = kept(&files);
    let of = |name: &str| {
        let at = files.iter().position(|own| own.entry.name == name);
        at.and_then(|at| read[at].as_ref().ok())
            .map(|own| Node::read(&String::from_utf8_lossy(own)))
    };
    let Some(definitions) = of(from.definitions) else {
        return Ok(format!("  is: NOT FOUND, {} is not readable\n", from.definitions));
    };
    Ok(lines(&definitions, of(from.names).as_ref(), word))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "<Properties><Groups><Group><Name>A</Name><Groups><Group><Name>B</Name>\
        <Property><Name>Farm</Name><ValueDefinition><DataType>Array</DataType><Name>Limits</Name>\
        <DataSet>Kind</DataSet><Items><ValueDefinition><DataType>Integer</DataType><Name>Limit</Name>\
        <Min>1</Min><Description>Use &quot;1&quot; for\n  all</Description></ValueDefinition></Items>\
        </ValueDefinition><ValueDefinition><DataType>Float</DataType><Name>Time</Name>\
        </ValueDefinition></Property><DefaultValues><Farm><Time>30</Time></Farm></DefaultValues>\
        <DefaultContainerValues><Farm><Limits><Limit>7</Limit></Limits></Farm>\
        </DefaultContainerValues></Group></Groups></Group></Groups></Properties>";
    const SETS: &str = "<DataSets><Group><Name>G</Name><DataSet><Name>Kind</Name><Items>\
        <Item><Name>Main</Name><Id>0</Id></Item><Item><Name>Palace</Name></Item></Items></DataSet>\
        </Group></DataSets>";

    fn of(word: &str) -> String {
        lines(&Node::read(TEXT), Some(&Node::read(SETS)), &Word::of(word))
    }

    #[test]
    fn a_tag_with_all_that_is_said_of_it() {
        assert_eq!(of("time"), "  is: Farm/Time: Float; default 30\n");
        let limit = "  is: Farm/Limits/Limit: Integer; at least 1; in a new entry 7; \"Use \"1\" for all\"\n";
        assert_eq!(of("Limit"), limit);
        assert_eq!(
            of("Limits"),
            "  is: Farm/Limits: Array; one of Kind: Main, Palace; holds Limit\n"
        );
        assert_eq!(of("Farm"), "  is: Farm: a property; holds Limits, Time\n");
        assert_eq!(of("Lim*").lines().count(), 2);
        assert_eq!(of("Unknown"), "");
    }

    /// ANNO_GAMES: the folders of both, Anno 1800 first.
    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn each_game_tells_it_from_its_own_file() {
        let games = std::env::var("ANNO_GAMES").unwrap();
        let (one, other) = games.split_once(';').unwrap();
        let of = |is_117: bool, word: &str| {
            told(Path::new(if is_117 { other } else { one }), is_117, &Word::of(word)).unwrap()
        };
        for word in [
            "CycleTime",
            "NeededAreaPercent",
            "ShortenSailsAfter",
            "AdditionalOutputCycle",
            "ModuleLimits",
            "ModuleBuildRadius",
            "FarmType",
            "Limit",
            "FactoryBase",
        ] {
            println!("1800\n{}117\n{}", of(false, word), of(true, word));
        }
        assert!(
            of(false, "CycleTime").starts_with("  is: FactoryBase/CycleTime: Integer; default 30")
        );
        assert!(of(false, "NeededAreaPercent").contains("Float; default 60"));
        assert_eq!(of(true, "NeededAreaPercent"), "");
        assert!(of(true, "AdditionalOutputCycle").contains("Integer; at least 1"));
        assert!(of(false, "ModuleLimits").contains("Main, Pavilion, Connector, Palace"));
        assert!(of(true, "ModuleLimits").contains("Main, Connector, AdditionalModule"));
    }
}
