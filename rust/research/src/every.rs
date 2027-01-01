//! Every setting of a game in one table: a row for each tag that the game's own description of its settings names
//! (`meant`), and for each that its assets, templates and defaults say without a description. In a row stand what the
//! tag is, what it is where nobody says it, how many assets and templates say it, and which files of ours name it.
//!
//! How a tag of an asset finds its row: the tags of a property lie in each other as they are described. What is passed
//! over on the way is no setting: `Item`, and the name of a choice by which a list is kept (`Limits/Main/Limit` is a
//! `Limit` of `Limits`). `Values` inside of a property begins an asset of its own, and its properties count as such.
//! `VectorElement` says how a list is joined with the one of the parent, and is left out with all in it.
//!
//! That a file of ours names a tag says not that it reads this one: `Value` or `Item` is a name of many.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

use anno_files::cfg::Node;
use anno_files::game::Which;

use crate::exe::Exe;
use crate::meant::{self, inside, plain};
use crate::property::{self, Taken};
use crate::unpacked::Shipped;
use crate::{about, map, sources};

const SHOWN: usize = 3; // names of templates and files in a row
const KEPT: usize = 400; // different values of a tag that are counted
const COMMON: usize = 3; // of them in a row of the table
const LONGEST: usize = 60; // letters of a default that are shown
/// What holds all properties.
pub const ROOT: usize = 0;
const UNSEEN: &str = "nobody looked at it yet";
const AREA: &str = "# area\t";

/// A tag, and what is known of it.
#[derive(Default)]
struct Tag {
    name: String,
    above: usize,
    /// By the name in small letters.
    inside: HashMap<String, usize>,
    /// What the game's description says: its type, limits and sentence. None: it has none.
    is: Option<Is>,
    usual: Option<String>,
    assets: usize,
    templates: usize,
    /// The last entry that said it, so that each counts once.
    last: usize,
    /// Of a property: the first templates with it.
    first: Vec<String>,
    /// What the assets say, and how often; no more than `KEPT` different ones.
    said: HashMap<String, usize>,
}

#[derive(Default)]
struct Is {
    kind: String,
    /// The choices by which it is kept, or of which it is one.
    set: String,
    limits: String,
    said: String,
    area: String,
}

/// Which part of a settings file is walked through.
#[derive(Clone, Copy, PartialEq)]
pub enum Of {
    Assets,
    Templates,
    Defaults,
}

/// What the walk through a file is in.
#[derive(Clone, Copy)]
pub enum In {
    /// Not in the settings of anything yet.
    Outside,
    Tag(usize),
    /// In something that says no settings.
    Nothing,
}

/// All tags of a game.
pub struct Table {
    tags: Vec<Tag>,
    /// The names of all choices, in small letters.
    sets: HashMap<String, Set>,
    entries: usize,
}

/// The names of a choice in their order, and the same in small letters.
#[derive(Default)]
struct Set {
    names: Vec<String>,
    small: HashSet<String>,
}

fn choices(own: &Node, to: &mut HashMap<String, Set>) {
    for one in &own.children {
        if one.name == "dataset" {
            let items = one.child("items").into_iter().flat_map(|own| &own.children);
            let names: Vec<String> = items.map(|own| own.value("name").trim().to_owned()).collect();
            let small = names.iter().map(|own| own.to_lowercase()).collect();
            to.insert(one.value("name").trim().to_owned(), Set { names, small });
        } else {
            choices(one, to);
        }
    }
}

/// The name of the tag at the beginning of *text*, which stands behind a `<`, and where the tag ends.
fn tag(text: &[u8]) -> Option<(&[u8], usize)> {
    let end = text.iter().position(|own| *own == b'>')?;
    let own = text[..end].strip_suffix(b"/").unwrap_or(&text[..end]);
    let size = own.iter().position(u8::is_ascii_whitespace).unwrap_or(own.len());
    Some((&own[..size], end))
}

impl Table {
    fn new() -> Self {
        Self { tags: vec![Tag::default()], sets: HashMap::new(), entries: 0 }
    }

    /// The tag *name* in the one at *above*, made where there is none.
    fn at(&mut self, above: usize, name: &str) -> usize {
        let small = name.to_lowercase();
        if let Some(own) = self.tags[above].inside.get(&small) {
            return *own;
        }
        let new = self.tags.len();
        self.tags.push(Tag { name: name.to_owned(), above, ..Tag::default() });
        self.tags[above].inside.insert(small, new);
        new
    }

    fn describe(&mut self, own: &Node, above: usize, area: &str) {
        let name = own.value("name").trim();
        if name.is_empty() {
            return;
        }
        let at = self.at(above, name);
        let value = |name: &str| plain(own.value(name));
        let kind = if above == ROOT { "a property".to_owned() } else { value("datatype") };
        let limit = |name: &str, what: &str| {
            Some(value(name)).filter(|own| !own.is_empty()).map(|own| format!("{what} {own}"))
        };
        let limits = [limit("min", "at least"), limit("max", "at most")];
        let limits = limits.into_iter().flatten().collect::<Vec<_>>().join(", ");
        let said = value("description");
        // A property can be described in two groups: the first one counts, and what each holds.
        self.tags[at].is.get_or_insert_with(|| Is {
            kind,
            set: value("dataset"),
            limits,
            said,
            area: area.replace("&amp;", "&"),
        });
        inside(own).for_each(|one| self.describe(one, at, area));
    }

    fn groups(&mut self, own: &Node, area: &str) {
        for one in &own.children {
            match &*one.name {
                "property" => self.describe(one, ROOT, area),
                "group" => {
                    let name = plain(one.value("name"));
                    let way = [area, &name].into_iter().filter(|own| !own.is_empty());
                    self.groups(one, &way.collect::<Vec<_>>().join("/"));
                }
                "properties" | "groups" => self.groups(one, area),
                _ => {}
            }
        }
    }

    /// Where the tag *name* leads from the one at *at*. None: nobody spoke of it yet.
    pub fn known(&self, at: usize, name: &str) -> Option<In> {
        let small = name.to_lowercase();
        if let Some(own) = self.tags[at].inside.get(&small) {
            return Some(In::Tag(*own));
        }
        match name {
            "Item" => return Some(In::Tag(at)),
            "VectorElement" => return Some(In::Nothing),
            "Values" if at != ROOT => return Some(In::Tag(ROOT)),
            _ => {}
        }
        let set = self.tags[at].is.as_ref().and_then(|own| self.sets.get(&own.set));
        set.filter(|own| own.small.contains(&small)).map(|_| In::Tag(at))
    }

    fn down(&mut self, at: usize, name: &str) -> In {
        self.known(at, name).unwrap_or_else(|| In::Tag(self.at(at, name)))
    }

    /// The type of a tag and the choices that it is one of. None: the game does not describe it.
    pub fn kind(&self, at: usize) -> Option<(&str, &str)> {
        self.tags[at].is.as_ref().map(|own| (&*own.kind, &*own.set))
    }

    /// Its default, when `walk` has been through the defaults.
    pub fn usual(&self, at: usize) -> Option<&str> {
        self.tags[at].usual.as_deref()
    }

    /// The names of a choice.
    pub fn names(&self, set: &str) -> &[String] {
        self.sets.get(set).map_or(&[], |own| &own.names)
    }

    /// What the texts of the two files say that describe the settings.
    pub fn of(definitions: &str, names: &str) -> Self {
        let mut table = Self::new();
        choices(&Node::read(names), &mut table.sets);
        table.groups(&Node::read(definitions), "");
        table
    }

    /// The tags that a game describes; nothing is counted yet.
    pub fn described(game: &Shipped) -> Result<Self, String> {
        let from = meant::source(game.which == Which::Anno117);
        let read = |file: &str| -> Result<String, String> {
            Ok(String::from_utf8_lossy(&game.bytes(file)?).into_owned())
        };
        Ok(Self::of(&read(from.definitions)?, &read(from.names)?))
    }

    /// Count what the *text* of a file says.
    pub fn walk(&mut self, text: &[u8], of: Of) {
        let begins = |name: &[u8]| match of {
            Of::Assets => name == b"Values",
            Of::Templates => name == b"Properties",
            Of::Defaults => matches!(name, b"DefaultValues" | b"DefaultContainerValues"),
        };
        let mut open: Vec<In> = Vec::new();
        let (mut at, mut template) = (0, String::new());
        while let Some(start) = text[at..].iter().position(|own| *own == b'<').map(|own| at + own) {
            let behind = &text[start + 1..];
            if behind.starts_with(b"!--") {
                let end = behind.windows(3).position(|own| own == b"-->");
                at = end.map_or(text.len(), |end| start + 1 + end + 3);
                continue;
            }
            let Some((name, end)) = tag(behind) else { break };
            at = start + end + 2;
            if name.starts_with(b"/") {
                open.pop();
                continue;
            }
            if name.starts_with(b"?") || name.starts_with(b"!") {
                continue;
            }
            let next = text[at..].iter().position(|own| *own == b'<').unwrap_or(0);
            let is_closed = behind[..end].ends_with(b"/");
            let said = if is_closed { &[][..] } else { text[at..at + next].trim_ascii() };
            let own = match open.last().copied().unwrap_or(In::Outside) {
                In::Outside if begins(name) => {
                    self.entries += 1;
                    In::Tag(ROOT)
                }
                In::Outside => {
                    if of == Of::Templates && name == b"Name" {
                        template = String::from_utf8_lossy(said).into_owned();
                    }
                    In::Outside
                }
                In::Nothing => In::Nothing,
                In::Tag(above) => match self.down(above, &String::from_utf8_lossy(name)) {
                    In::Tag(own) if own != above && own != ROOT => {
                        self.count(own, of, said, &template);
                        In::Tag(own)
                    }
                    own => own,
                },
            };
            if !is_closed {
                open.push(own);
            }
        }
    }

    /// The property *name*, whatever letters of it are large.
    pub fn property(&self, name: &str) -> Option<usize> {
        self.tags[ROOT].inside.get(&name.to_lowercase()).copied()
    }

    /// The names of all properties.
    pub fn properties(&self) -> impl Iterator<Item = &str> {
        let mut all: Vec<&str> =
            self.tags[ROOT].inside.values().map(|own| &*self.tags[*own].name).collect();
        all.sort_unstable();
        all.into_iter()
    }

    pub fn name(&self, at: usize) -> &str {
        &self.tags[at].name
    }

    /// A tag and all that are in it, in the order in which the game names them.
    pub fn below(&self, at: usize) -> Vec<usize> {
        let mut inside: Vec<usize> = self.tags[at].inside.values().copied().collect();
        inside.sort_unstable();
        let deeper = inside.into_iter().flat_map(|own| self.below(own));
        std::iter::once(at).chain(deeper).collect()
    }

    /// How many assets and templates say a tag.
    pub fn said_by(&self, at: usize) -> String {
        let own = &self.tags[at];
        format!("said by {} assets and {} templates", own.assets, own.templates)
    }

    /// The values that the assets say most often.
    pub fn common(&self, at: usize, most: usize) -> String {
        let mut all: Vec<(&String, &usize)> = self.tags[at].said.iter().collect();
        all.sort_by(|one, other| other.1.cmp(one.1).then(one.0.cmp(other.0)));
        let all = all.iter().take(most).map(|(own, times)| format!("{own} ({times})"));
        all.collect::<Vec<_>>().join(", ")
    }

    /// What a tag is, in one line; of a choice so many names.
    pub fn told(&self, at: usize, choices: usize) -> String {
        let own = &self.tags[at];
        let mut told = self.path(at);
        let Some(is) = &own.is else { return told + ": not described by the game" };
        let _ = write!(told, ": {}", is.kind);
        if !is.limits.is_empty() {
            let _ = write!(told, "; {}", is.limits);
        }
        if !is.set.is_empty() {
            let names = self.names(&is.set);
            let more = names.len().saturating_sub(choices);
            let more = if more > 0 { format!(" and {more} more") } else { String::new() };
            let names = names.iter().take(choices).map(String::as_str).collect::<Vec<_>>();
            let _ = write!(told, "; one of {}: {}{more}", is.set, names.join(", "));
        }
        if let Some(own) = &own.usual {
            let _ = write!(told, "; default {own}");
        }
        if !is.said.is_empty() {
            let _ = write!(told, "; \"{}\"", is.said);
        }
        told
    }

    fn count(&mut self, at: usize, of: Of, said: &[u8], template: &str) {
        let own = &mut self.tags[at];
        if of == Of::Defaults {
            if !said.is_empty() {
                let said = plain(&String::from_utf8_lossy(said));
                own.usual.get_or_insert_with(|| said.chars().take(LONGEST).collect());
            }
            return;
        }
        if of == Of::Assets && !said.is_empty() {
            let said = plain(&String::from_utf8_lossy(said)).chars().take(LONGEST).collect();
            if own.said.len() < KEPT || own.said.contains_key(&said) {
                *own.said.entry(said).or_default() += 1;
            }
        }
        if own.last == self.entries {
            return;
        }
        own.last = self.entries;
        if of == Of::Assets {
            own.assets += 1;
        } else {
            own.templates += 1;
            if own.above == ROOT && own.first.len() < SHOWN {
                own.first.push(template.to_owned());
            }
        }
    }

    fn path(&self, mut at: usize) -> String {
        let mut way = Vec::new();
        while at != ROOT {
            way.push(&*self.tags[at].name);
            at = self.tags[at].above;
        }
        way.reverse();
        way.join("/")
    }

    /// The area of the property that the tag at *at* belongs to.
    fn area(&self, mut at: usize) -> &str {
        while self.tags[at].above != ROOT {
            at = self.tags[at].above;
        }
        self.tags[at].is.as_ref().map_or("not described", |own| &own.area)
    }
}

/// The group of each property by the defaults: the groups of properties.xml have names where those of the description
/// of Anno 117 have none.
fn groups(own: &Node, path: &str, to: &mut HashMap<String, String>) {
    for one in &own.children {
        match &*one.name {
            "group" => {
                let name = one.value("name");
                let (name, both) = (name.trim(), !path.is_empty());
                let path = match name {
                    "" => path.to_owned(),
                    _ => format!("{path}{}{name}", if both { "/" } else { "" }),
                };
                groups(one, &path, to);
            }
            "defaultvalues" | "defaultcontainervalues" => {
                for own in &one.children {
                    to.entry(own.name.to_lowercase()).or_insert_with(|| path.into());
                }
            }
            _ => groups(one, path, to),
        }
    }
}

/// The files of ours that say a word in a text of their code, by the word in small letters.
pub fn named(rust: &Path) -> Result<HashMap<String, BTreeSet<String>>, String> {
    let mut found: HashMap<String, BTreeSet<String>> = HashMap::new();
    for own in sources::all(rust, &about::NOT_OURS)? {
        let file = own.place.rsplit_once(':').map_or(&*own.place, |(file, _)| file);
        let words = own.text.split(|one: char| !one.is_alphanumeric() && one != '_');
        for word in words.filter(|own| own.len() > 1) {
            found.entry(word.to_lowercase()).or_default().insert(file.replace('\\', "/"));
        }
    }
    Ok(found)
}

pub fn shown(names: &BTreeSet<String>) -> String {
    let more = names.len().saturating_sub(SHOWN);
    let own = names.iter().take(SHOWN).map(String::as_str).collect::<Vec<_>>().join(", ");
    if more > 0 { format!("{own} and {more} more") } else { own }
}

/// In how many functions the value of a tag is used. Empty: the map of the exe does not know its reader.
fn used(reader: Option<u64>, tag: &str) -> String {
    let said = reader.and_then(|own| map::loaded()?.said(own, tag));
    let said = said.and_then(|own| own.split_once("; ").map(|own| own.1.to_owned()));
    said.unwrap_or_default()
}

/// What a table that is there already says of each area; it is written by hand and is kept.
fn judged(old: &str) -> HashMap<&str, &str> {
    let lines = old.lines().filter_map(|own| own.strip_prefix(AREA));
    lines.filter_map(|own| Some((own.split('\t').next()?, own.rsplit('\t').next()?))).collect()
}

/// The whole table. *is_told*: with the sentences of the game.
fn told(
    table: &Table,
    named: &HashMap<String, BTreeSet<String>>,
    taken: &HashMap<usize, Taken>,
    old: &str,
    is_told: bool,
) -> String {
    let none = BTreeSet::new();
    let ours = |own: &Tag| named.get(&own.name.to_lowercase()).unwrap_or(&none);
    let mut rows: Vec<(String, usize)> =
        (1..table.tags.len()).map(|at| (table.path(at), at)).collect();
    rows.sort();
    // Of each area: its tags, those that an asset says, and those of them that we name.
    let mut areas: BTreeMap<&str, [usize; 3]> = BTreeMap::new();
    for (_, at) in &rows {
        let (own, of) = (&table.tags[*at], areas.entry(table.area(*at)).or_default());
        of[0] += 1;
        of[1] += usize::from(own.assets > 0);
        of[2] += usize::from(own.assets > 0 && !ours(own).is_empty());
    }
    let judged = judged(old);
    let mut text = String::new();
    for (area, [all, said, named]) in areas {
        let word = judged.get(area).unwrap_or(&UNSEEN);
        let _ = writeln!(text, "{AREA}{area}\t{all}\t{said}\t{named}\t{word}");
    }
    text += "tag\tis\tchoices\tlimits\tusual\tassets\tmost say\ttemplates\tthe exe takes it\tinto\tused in\tnamed in";
    text += if is_told { "\tthe game says\n" } else { "\n" };
    for (path, at) in rows {
        let own = &table.tags[at];
        let nothing = Is { kind: "not described".into(), ..Is::default() };
        let is = own.is.as_ref().unwrap_or(&nothing);
        let templates = match own.first.is_empty() {
            true => own.templates.to_string(),
            false => format!("{}: {}", own.templates, own.first.join(", ")),
        };
        let files = ours(own);
        let files = if files.is_empty() { "nobody".into() } else { shown(files) };
        let usual = own.usual.as_deref().unwrap_or("");
        let _ = write!(text, "{path}\t{}\t{}\t{}\t{usual}", is.kind, is.set, is.limits);
        let most = table.common(at, COMMON);
        let exe = taken.get(&at).map_or(String::new(), |own| format!("{:#x}", own.function));
        let field = taken.get(&at).and_then(|own| own.field.as_deref());
        // A register that was set somewhere before says nothing of the place.
        let field = field.filter(|own| !own.contains("(set ")).unwrap_or("");
        // "used in 3 functions: .." from the map of the exe (`map`), where there is one.
        let used = used(taken.get(&at).map(|own| own.function), &own.name);
        let _ =
            write!(text, "\t{}\t{most}\t{templates}\t{exe}\t{field}\t{used}\t{files}", own.assets);
        text += &if is_told { format!("\t{}\n", is.said) } else { "\n".into() };
    }
    text
}

/// Write the table of the game in *folder* into *out*; *exe*: its program, *rust*: our own sources.
pub fn write(
    folder: &Path,
    exe: &Exe,
    rust: &Path,
    out: &Path,
    is_told: bool,
) -> Result<String, String> {
    let game = Shipped::open(folder)?;
    let is_117 = game.which == Which::Anno117;
    let files = anno_files::catalogue::sources(game.which);
    let mut table = Table::described(&game)?;
    let described = table.tags.len() - 1;
    table.walk(&game.bytes(files.properties)?, Of::Defaults);
    table.walk(&game.bytes(files.templates)?, Of::Templates);
    // The description of Anno 117 has one group without a name for all.
    let mut known = HashMap::new();
    groups(&Node::read(&String::from_utf8_lossy(&game.bytes(files.properties)?)), "", &mut known);
    for own in table.tags.iter_mut().filter(|own| own.above == ROOT) {
        if let Some(is) = own.is.as_mut().filter(|own| own.area.is_empty()) {
            let area = known.get(&own.name.to_lowercase());
            is.area = area.map_or("in no group with defaults", String::as_str).into();
        }
    }
    let before = table.entries;
    table.walk(&game.bytes(files.assets)?, Of::Assets);
    let (assets, rows) = (table.entries - before, table.tags.len() - 1);
    let names: HashSet<String> =
        table.tags[1..].iter().map(|own| own.name.to_lowercase()).collect();
    let named = named(rust)?;
    let lost = names.iter().filter(|own| !named.contains_key(*own)).count();
    let old = std::fs::read_to_string(out).unwrap_or_default();
    let number = if is_117 { "117" } else { "1800" };
    let head = format!(
        "# Anno {number}: every setting of the game (generated by `anno_research {number} settings`; an index, not a \
         decode)\n# {rows} tags with {} names, {described} of them described by the game; {assets} assets. \
         {lost} names stand in no file of ours.\n# \"named in\": files that say this name; a name of many (Value, \
         Item) proves nothing. The last column of an area is written by hand and is kept.\n\
         # area\tits tags\tsaid by an asset\tof these named by us\tfor our program\n",
        names.len()
    );
    let text = told(&table, &named, &property::of_all(exe, is_117, &table), &old, is_told);
    std::fs::write(out, format!("{head}{text}")).map_err(|why| why.to_string())?;
    Ok(head)
}

#[cfg(test)]
mod tests {
    use super::*;

    const IS: &str = "<Properties><Groups><Group><Name>A</Name><Property><Name>Farm</Name><ValueDefinition>\
        <DataType>Array</DataType><Name>Limits</Name><DataSet>Kind</DataSet><Items><ValueDefinition>\
        <DataType>Integer</DataType><Name>Limit</Name><Min>1</Min></ValueDefinition></Items>\
        </ValueDefinition></Property></Group></Groups></Properties>";
    const SETS: &str = "<D><DataSet><Name>Kind</Name><Items><Item><Name>Main</Name></Item></Items>\
        </DataSet></D>";
    const ASSETS: &str = "<Assets><!-- <Values> --><Asset><Template>T</Template><Values><Farm><Limits>\
        <Main><Limit>2</Limit></Main><Limit>3</Limit></Limits><List><Item><VectorElement><X>1</X>\
        </VectorElement><Own><Template>U</Template><Values><Farm/><Other>4</Other></Values></Own>\
        </Item></List></Farm></Values></Asset><Asset><Values><Farm/></Values></Asset></Assets>";

    fn table() -> Table {
        let mut table = Table::of(IS, SETS);
        table.walk(
            b"<A><DefaultValues><Farm><Limits><Limit>7</Limit></Limits></Farm></DefaultValues></A>",
            Of::Defaults,
        );
        table.walk(ASSETS.as_bytes(), Of::Assets);
        table
    }

    #[test]
    fn a_tag_counts_once_in_each_asset() {
        let table = table();
        let of = |path: &str| {
            let at = (1..table.tags.len()).find(|at| table.path(*at) == path);
            at.map(|at| (table.tags[at].assets, table.tags[at].is.is_some()))
        };
        assert_eq!(of("Farm"), Some((2, true)));
        assert_eq!(of("Farm/Limits/Limit"), Some((1, true)));
        assert_eq!(of("Farm/Limits/Main"), None);
        assert_eq!(of("Farm/List/Own"), Some((1, false)));
        assert_eq!(of("Other"), Some((1, false)));
        assert!((1..table.tags.len()).all(|at| table.tags[at].name != "X"));
    }

    #[test]
    fn a_property_is_in_the_group_that_has_its_defaults() {
        let own = Node::read(
            "<P><Groups><Group><Name>Objects</Name><DefaultValues><Farm><A>1</A></Farm></DefaultValues>\
             <Groups><Group><Name>Animals</Name><DefaultValues><Herd/></DefaultValues></Group></Groups>\
             </Group></Groups></P>",
        );
        let mut found = HashMap::new();
        groups(&own, "", &mut found);
        assert_eq!((&*found["farm"], &*found["herd"]), ("Objects", "Objects/Animals"));
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn what_is_said_of_an_area_is_kept() {
        let named = HashMap::from([("limit".to_owned(), BTreeSet::from(["a.rs".to_owned()]))]);
        let first = told(&table(), &named, &HashMap::new(), "", false);
        assert!(first.contains("# area\tA\t6\t6\t1\tnobody looked at it yet\n"), "{first}");
        assert!(first.contains(
            "Farm/Limits/Limit\tInteger\t\tat least 1\t7\t1\t2 (1), 3 (1)\t0\t\t\t\ta.rs\n"
        ));
        let again = told(&table(), &named, &HashMap::new(), &first.replace(UNSEEN, "used"), false);
        assert!(again.contains("# area\tA\t6\t6\t1\tused\n"));
    }
}
