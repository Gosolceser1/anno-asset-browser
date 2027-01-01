//! One asset of a game, whole: every property that it carries, each tag with its value and where that comes from.
//!
//! The order is the one of our own reader (`rust/files/src/facts/entry.rs`): what the asset says itself, then its base
//! asset, the base of that, its template, and last the defaults in properties.xml. The nearest that says something
//! counts, tag by tag. A list is shown as the nearest writes it: how its items go on from those of the parent
//! (`VectorElement`, `InheritedIndex`, `InheritanceMapV2`) is not worked out here, and the line says so.
use std::collections::HashMap;
use std::fmt::Write as _;
use std::thread;

use anno_files::assets::{self, Entry, Reading, Wanted};
use anno_files::catalogue::sources;
use anno_files::game::Which;

use crate::every::{In, Of, ROOT, Table};
use crate::meant::plain;
use crate::unpacked::Shipped;

const LONGEST: usize = 160; // letters of a value that are shown
const CHOICES: usize = 8; // names of a choice that are shown
const BRIEF: usize = 8; // lines of values in a short answer
const JOINS: [&str; 3] = ["VectorElement", "InheritedIndex", "InheritanceMapV2"];

/// An element with its name as it is written.
#[derive(Default)]
pub struct Element<'a> {
    pub name: &'a str,
    pub text: &'a str,
    pub children: Vec<Self>,
}

impl<'a> Element<'a> {
    /// All that stands in a text, in an element without a name.
    pub fn read(text: &'a str) -> Self {
        let mut open = vec![Self::default()];
        let close = |open: &mut Vec<Self>| {
            if open.len() > 1
                && let Some(own) = open.pop()
                && let Some(above) = open.last_mut()
            {
                above.children.push(own);
            }
        };
        let mut rest = text;
        while let Some(start) = rest.find('<') {
            let tag = &rest[start + 1..];
            if let Some(comment) = tag.strip_prefix("!--") {
                rest = comment.find("-->").map_or("", |end| &comment[end + 3..]);
                continue;
            }
            let Some(end) = tag.find('>') else { break };
            let inside = &tag[..end];
            rest = &tag[end + 1..];
            if inside.starts_with('/') {
                close(&mut open);
            } else if !inside.starts_with(['?', '!']) {
                let name = inside.split(|own: char| own.is_whitespace() || own == '/').next();
                let text = rest[..rest.find('<').unwrap_or(0)].trim();
                let is_closed = inside.ends_with('/');
                let text = if is_closed { "" } else { text };
                open.push(Self { name: name.unwrap_or(""), text, children: Vec::new() });
                if is_closed {
                    close(&mut open);
                }
            }
        }
        while open.len() > 1 {
            close(&mut open);
        }
        open.pop().unwrap_or_default()
    }

    pub fn child(&self, name: &str) -> Option<&Self> {
        self.children.iter().find(|own| own.name.eq_ignore_ascii_case(name))
    }

    /// What stands at *path* below it.
    fn down(&self, path: &[&str]) -> Option<&Self> {
        path.iter().try_fold(self, |own, name| own.child(name))
    }

    fn holds(&self, names: &[&str]) -> bool {
        self.children.iter().any(|own| names.contains(&own.name) || own.holds(names))
    }
}

/// The settings files of a game as texts.
pub struct Files {
    which: Which,
    assets: String,
    templates: String,
    properties: String,
    texts: String,
    table: Table,
}

impl Files {
    pub fn read(game: &Shipped) -> Result<Self, String> {
        let from = sources(game.which);
        let read = |name: &str| {
            let own = game.bytes(name)?;
            String::from_utf8(own).map_err(|why| format!("{name}: {why}"))
        };
        let (assets, table, texts) = thread::scope(|scope| {
            let assets = scope.spawn(|| {
                let all = String::from_utf8(game.assets()?);
                all.map_err(|why| format!("{}: {why}", from.assets))
            });
            let texts = scope.spawn(|| read(from.texts));
            let table = Table::described(game);
            (assets.join().expect("the assets"), table, texts.join().expect("the texts"))
        });
        let properties = read(from.properties)?;
        let mut table = table?;
        table.walk(properties.as_bytes(), Of::Defaults);
        Ok(Self {
            which: game.which,
            assets: assets?,
            templates: read(from.templates)?,
            properties,
            texts: texts?,
            table,
        })
    }
}

/// All of them, taken apart.
pub struct Known<'a> {
    files: &'a Files,
    entries: HashMap<i64, Entry>,
    templates: HashMap<&'a str, Element<'a>>,
    /// The `<DefaultValues>` of all groups.
    usual: Vec<Element<'a>>,
    texts: HashMap<&'a str, &'a str>,
}

/// From whom an asset has something.
#[derive(Clone, Debug, PartialEq)]
enum From {
    Own,
    Base(i64),
    Template(String),
    Usual,
}

impl From {
    fn told(&self) -> String {
        match self {
            Self::Own => "its own".into(),
            Self::Base(own) => format!("base {own}"),
            Self::Template(own) => format!("template {own}"),
            Self::Usual => "default".into(),
        }
    }
}

type Level<'b> = (From, &'b Element<'b>);

/// A tag of the asset.
struct Row {
    path: String,
    /// What it says, with what that means; a list says how long it is.
    told: String,
    from: From,
    usual: Option<String>,
    /// The items of a list, as written.
    inside: Vec<String>,
}

impl Row {
    fn is_changed(&self) -> bool {
        self.usual.is_some()
    }

    fn line(&self) -> String {
        let usual = self.usual.as_ref().map_or(String::new(), |own| format!("; default {own}"));
        let mark = if self.is_changed() { '*' } else { ' ' };
        format!("  {mark} {} = {}  [{}{usual}]\n", self.path, self.told, self.from.told())
    }
}

/// How an asset is shown.
pub struct How<'a> {
    pub only: Option<&'a str>,
    pub is_changed: bool,
    pub is_brief: bool,
}

fn said(text: &str) -> String {
    let own = plain(text);
    match own.char_indices().nth(LONGEST) {
        Some((at, _)) => format!("{}...", &own[..at]),
        None => own,
    }
}

fn texts(text: &str) -> HashMap<&str, &str> {
    let own = |tag: &str| {
        let mut all = Vec::new();
        let (begin, end) = (format!("<{tag}>"), format!("</{tag}>"));
        for part in text.split(&*begin).skip(1) {
            let Some((id, rest)) = part.split_once(&*end) else { continue };
            let Some(rest) = rest.trim_start().strip_prefix("<Text>") else { continue };
            all.push((id.trim(), rest.split("</Text>").next().unwrap_or("").trim()));
        }
        all
    };
    // Anno 1800 calls the number GUID, Anno 117 LineId.
    own("GUID").into_iter().chain(own("LineId")).collect()
}

impl<'a> Known<'a> {
    pub fn of(files: &'a Files) -> Result<Self, String> {
        let wanted = Wanted::new(b"", b"<Values>").ok_or("no tags")?;
        let entries = assets::entries(files.assets.as_bytes(), &wanted, Reading::Bytes);
        let entries = entries.ok_or("assets.xml: not readable")?;
        let mut found = Vec::new();
        let all = Element::read(&files.templates);
        fn take<'a>(own: Element<'a>, name: &str, found: &mut Vec<Element<'a>>) {
            for one in own.children {
                if one.name == name { found.push(one) } else { take(one, name, found) }
            }
        }
        take(all, "Template", &mut found);
        let templates = found
            .into_iter()
            .filter_map(|mut own| {
                let name = own.child("Name")?.text;
                let at = own.children.iter().position(|own| own.name == "Properties")?;
                Some((name, own.children.swap_remove(at)))
            })
            .collect();
        let mut usual = Vec::new();
        take(Element::read(&files.properties), "DefaultValues", &mut usual);
        Ok(Self {
            entries: entries.into_iter().map(|own| (own.guid, own)).collect(),
            templates,
            usual,
            texts: texts(&files.texts),
            files,
        })
    }

    /// What stands in an asset: its template, its base, its values.
    fn element(&self, guid: i64) -> Option<Element<'a>> {
        let own = self.entries.get(&guid)?;
        Some(Element::read(&self.files.assets[own.start as usize..own.end as usize]))
    }

    /// The numbers from the asset up to its last base.
    fn line(&self, guid: i64) -> Vec<i64> {
        let (mut line, mut next) = (Vec::new(), guid);
        while let Some(own) = self.entries.get(&next).filter(|_| !line.contains(&next)) {
            line.push(next);
            next = own.base;
        }
        line
    }

    fn template(&self, guid: i64) -> &'a str {
        let of = |own: &i64| {
            let own = self.entries.get(own)?;
            let text = &self.files.assets[own.template_start as usize..own.template_end as usize];
            Some(text).filter(|own| !own.is_empty())
        };
        self.line(guid).iter().find_map(of).unwrap_or("")
    }

    /// An asset by its number: its name in assets.xml and its template. None: there is none.
    fn named(&self, guid: i64) -> Option<String> {
        let own = self.element(guid)?;
        let name = own.down(&["Values", "Standard", "Name"]).map_or("", |own| own.text);
        Some(format!("\"{}\" ({})", said(name), self.template(guid)))
    }

    /// What a *text* means for a tag of that kind.
    fn meaning(&self, text: &str, tag: Option<usize>) -> Option<String> {
        let (kind, set) = self.files.table.kind(tag?)?;
        let number = text.parse::<i64>().ok().filter(|own| *own != 0);
        let asset = || self.named(number?);
        let words = || Some(format!("\"{}\"", said(self.texts.get(text)?)));
        match kind {
            "Text" | "TextGroup" => {
                words().or_else(asset).or_else(|| number.map(|_| "NOT FOUND".into()))
            }
            _ if !set.is_empty() && number.is_none() => {
                let all = self.files.table.names(set);
                let more = all.len().saturating_sub(CHOICES);
                let more = if more > 0 { format!(", {more} more") } else { String::new() };
                let all: Vec<&str> = all.iter().take(CHOICES).map(String::as_str).collect();
                (!all.is_empty()).then(|| format!("one of {set}: {}{more}", all.join(", ")))
            }
            "Asset" | "AssetGroup" | "Quest" | "QuestGroup" => {
                asset().or_else(|| number.map(|_| "NOT FOUND".into()))
            }
            _ => None,
        }
    }

    fn value(&self, text: &str, tag: Option<usize>) -> String {
        let own = if text.is_empty() { "(nothing)".into() } else { said(text) };
        self.meaning(text, tag).map_or(own.clone(), |more| format!("{own} {more}"))
    }

    fn inside(&self, tag: Option<usize>, name: &str) -> Option<usize> {
        match self.files.table.known(tag?, name)? {
            In::Tag(own) => Some(own),
            _ => None,
        }
    }

    /// An element as it is written, a line each.
    fn written(&self, own: &Element, tag: Option<usize>, depth: usize, to: &mut Vec<String>) {
        for one in &own.children {
            let tag = self.inside(tag, one.name);
            let said = match one.children.is_empty() {
                true => format!(" = {}", self.value(one.text, tag)),
                false => String::new(),
            };
            to.push(format!("{}{}{said}", "  ".repeat(depth), one.name));
            self.written(one, tag, depth + 1, to);
        }
    }

    /// What the *levels* say at *path*, the nearest first; each of them has something there.
    fn lay(&self, path: &str, tag: Option<usize>, levels: &[Level], to: &mut Vec<Row>) {
        let Some((from, own)) = levels.first() else { return };
        let is_list = |own: &Element| {
            own.children.iter().any(|own| JOINS[0] == own.name || own.name == "Item")
        };
        let usual = levels.iter().find(|own| own.0 == From::Usual).map(|own| own.1);
        if levels.iter().any(|own| is_list(own.1)) {
            let count = own.children.iter().filter(|own| own.name == "Item").count();
            let mut told = format!("a list of {count}, as written");
            let more = levels[1..].iter().find(|own| is_list(own.1));
            if own.holds(&JOINS) {
                told += "; NOT PROVEN how it is joined with what it goes on from";
            }
            if let Some((from, _)) = more {
                let _ = write!(told, "; {} has one too", from.told());
            }
            let mut inside = Vec::new();
            self.written(own, tag, 0, &mut inside);
            let usual = (*from != From::Usual)
                .then(|| usual.map_or(0, |own| own.children.len()))
                .map(|count| format!("a list of {count}"));
            to.push(Row { path: path.into(), told, from: from.clone(), usual, inside });
            return;
        }
        if levels.iter().all(|own| own.1.children.is_empty()) {
            // An element without a word says nothing: the next one counts.
            let (from, own) =
                levels.iter().find(|own| !own.1.text.is_empty()).unwrap_or(&levels[0]);
            // What is kept by the names of a choice has one default for all of them, without the name.
            let usual = match usual {
                Some(own) => own.text,
                None => tag.and_then(|own| self.files.table.usual(own)).unwrap_or(""),
            };
            let is_same = *from == From::Usual || own.text == usual;
            to.push(Row {
                path: path.into(),
                told: self.value(own.text, tag),
                from: from.clone(),
                usual: (!is_same)
                    .then(|| if usual.is_empty() { "none".into() } else { said(usual) }),
                inside: Vec::new(),
            });
            return;
        }
        let mut names: Vec<&str> = Vec::new();
        for own in levels.iter().flat_map(|own| &own.1.children) {
            if !names.contains(&own.name) {
                names.push(own.name);
            }
        }
        for name in names {
            let below: Vec<Level> = levels
                .iter()
                .filter_map(|(from, own)| Some((from.clone(), own.child(name)?)))
                .collect();
            self.lay(&format!("{path}/{name}"), self.inside(tag, name), &below, to);
        }
    }

    /// The properties of an asset in the order in which they are met, and all rows of them.
    fn rows(&self, guid: i64, only: Option<&str>) -> (Vec<String>, Vec<Row>) {
        let line = self.line(guid);
        let bases: Vec<Element> = line.iter().filter_map(|own| self.element(*own)).collect();
        let mut levels: Vec<Level> = Vec::new();
        for (at, own) in bases.iter().enumerate() {
            let from = if at == 0 { From::Own } else { From::Base(line[at]) };
            levels.extend(own.child("Values").map(|own| (from, own)));
        }
        let template = self.template(guid);
        let own = self.templates.get(template);
        levels.extend(own.map(|own| (From::Template(template.into()), own)));
        let mut names: Vec<&str> = Vec::new();
        for own in levels.iter().flat_map(|own| &own.1.children) {
            if !names.iter().any(|name| name.eq_ignore_ascii_case(own.name)) {
                names.push(own.name);
            }
        }
        levels.extend(self.usual.iter().map(|own| (From::Usual, own)));
        let mut rows = Vec::new();
        for name in names.iter().filter(|own| only.is_none_or(|one| own.eq_ignore_ascii_case(one)))
        {
            let below: Vec<Level> = levels
                .iter()
                .filter_map(|(from, own)| Some((from.clone(), own.child(name)?)))
                .collect();
            self.lay(name, self.inside(Some(ROOT), name), &below, &mut rows);
        }
        (names.into_iter().map(str::to_owned).collect(), rows)
    }

    /// What an asset or a text with that number is, in a few lines.
    fn head(&self, guid: i64) -> String {
        let mut told = String::new();
        let game = if self.files.which == Which::Anno117 { "117" } else { "1800" };
        if let Some(name) = self.named(guid) {
            let _ = writeln!(told, "  asset {guid} of Anno {game}: {name}");
            for own in self.line(guid).iter().skip(1) {
                let _ = writeln!(
                    told,
                    "  on the base asset {own}: {}",
                    self.named(*own).unwrap_or_default()
                );
            }
        }
        if let Some(own) = self.texts.get(&*guid.to_string()) {
            let _ = writeln!(told, "  text {guid} of Anno {game}: \"{}\"", plain(own));
        }
        if told.is_empty() {
            let _ = writeln!(told, "  Anno {game}: no asset and no text has the number {guid}");
        }
        told
    }

    /// An asset as it was asked for.
    pub fn told(&self, guid: i64, how: &How) -> String {
        let mut told = self.head(guid);
        if !self.entries.contains_key(&guid) {
            return told;
        }
        let (names, rows) = self.rows(guid, how.only);
        if let Some(only) = how.only.filter(|_| rows.is_empty()) {
            let _ = writeln!(told, "  it has no {only}; it has {}", names.join(", "));
            return told;
        }
        let changed = rows.iter().filter(|own| own.is_changed()).count();
        let _ = writeln!(told, "  {} properties: {}", names.len(), names.join(", "));
        let _ = writeln!(
            told,
            "  {} tags, {changed} differ from the default (*). Each has what the nearest says: the asset, its base, \
             its template, the default; as our own reader lays them (files/src/facts/entry.rs)",
            rows.len()
        );
        if how.is_brief {
            // What it says itself tells most of it; its number and name stand in the head.
            let own = |own: &&Row| {
                own.is_changed() && own.from == From::Own && !own.path.starts_with("Standard/")
            };
            let all: Vec<&Row> = rows.iter().filter(own).collect();
            all.iter().take(BRIEF).for_each(|own| told += &own.line());
            if all.len() > BRIEF {
                let _ = writeln!(told, "    and {} more of its own (--changed)", all.len() - BRIEF);
            }
            return told;
        }
        for own in rows.iter().filter(|own| !how.is_changed || own.is_changed()) {
            told += &own.line();
            own.inside.iter().for_each(|line| told += &format!("        {line}\n"));
        }
        told
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    const ASSETS: &str = "<Assets><Asset><Template>House</Template><Values><Standard><GUID>7</GUID><Name>A house\
        </Name></Standard><Farm><Side>Left</Side><Of>9</Of><Goods><Item><Of>8</Of></Item></Goods></Farm></Values>\
        </Asset><Asset><BaseAssetGUID>7</BaseAssetGUID><Values><Standard><GUID>8</GUID><Name>Another</Name>\
        </Standard><Farm><Side/><Time>5</Time><Said>9</Said><Goods><Item><VectorElement><InheritedIndex>0\
        </InheritedIndex></VectorElement></Item></Goods></Farm></Values></Asset></Assets>";
    const TEMPLATES: &str = "<T><Group><Template><Name>House</Name><Properties><Standard/><Farm><Time>4</Time>\
        <Wide>3</Wide></Farm><Empty/></Properties></Template></Group></T>";
    const USUAL: &str = "<P><Groups><Group><DefaultValues><Farm><Side>Right</Side><Time>5</Time><Wide>1</Wide>\
        <High>2</High><Goods/></Farm></DefaultValues></Group></Groups></P>";
    const IS: &str = "<Properties><Groups><Group><Name>A</Name><Property><Name>Farm</Name><ValueDefinition><DataType>Choice\
        </DataType><Name>Side</Name><DataSet>Sides</DataSet></ValueDefinition><ValueDefinition><DataType>Asset\
        </DataType><Name>Of</Name></ValueDefinition><ValueDefinition><DataType>Text</DataType><Name>Said</Name>\
        </ValueDefinition></Property></Group></Groups></Properties>";
    const SETS: &str = "<D><DataSet><Name>Sides</Name><Items><Item><Name>Left</Name></Item><Item><Name>Right</Name>\
        </Item></Items></DataSet></D>";

    fn files() -> Files {
        Files {
            which: Which::Anno1800,
            assets: ASSETS.into(),
            templates: TEMPLATES.into(),
            properties: USUAL.into(),
            texts: "<T><Text><GUID>9</GUID><Text>Nine &amp; more</Text></Text></T>".into(),
            table: Table::of(IS, SETS),
        }
    }

    #[test]
    fn a_value_says_from_whom_it_is() {
        let files = files();
        let known = Known::of(&files).unwrap();
        let how = How { only: Some("farm"), is_changed: false, is_brief: false };
        let told = known.told(8, &how);
        for line in [
            "  asset 8 of Anno 1800: \"Another\" (House)\n  on the base asset 7: \"A house\" (House)\n",
            "  * Farm/Side = Left one of Sides: Left, Right  [base 7; default Right]\n",
            "    Farm/Time = 5  [its own]\n",
            "  * Farm/Said = 9 \"Nine & more\"  [its own; default none]\n",
            "  * Farm/Of = 9 NOT FOUND  [base 7; default none]\n",
            "  * Farm/Wide = 3  [template House; default 1]\n",
            "    Farm/High = 2  [default]\n",
            "NOT PROVEN how it is joined with what it goes on from; base 7 has one too  [its own; ",
        ] {
            assert!(told.contains(line), "{line}\n{told}");
        }
        let changed = known.told(8, &How { is_changed: true, ..how });
        assert!(!changed.contains("Farm/High") && changed.contains("Farm/Wide"));
        assert!(
            known
                .told(9, &How { only: None, is_changed: false, is_brief: true })
                .contains("text 9")
        );
    }

    /// What is told of an asset stands so in the file that it is said to come from.
    /// ANNO_GAMES: the folders of both, Anno 1800 first.
    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn what_is_told_stands_in_the_files() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Shipped::open(Path::new(folder)).unwrap();
            let clock = std::time::Instant::now();
            let files = Files::read(&game).unwrap();
            let known = Known::of(&files).unwrap();
            println!("{:?} read in {:.2} s", game.which, clock.elapsed().as_secs_f64());
            // Ten spread over the file, of those that stand on another one.
            let mut all: Vec<&Entry> = known.entries.values().collect();
            all.retain(|own| known.entries.contains_key(&own.base));
            all.sort_by_key(|own| own.start);
            let mut counts = [0; 4];
            for own in all.iter().step_by(all.len() / 10).take(10) {
                let element = known.element(own.guid).unwrap();
                for row in known.rows(own.guid, None).1 {
                    let path: Vec<&str> = row.path.split('/').collect();
                    let base;
                    let (at, found) = match &row.from {
                        From::Own => (0, element.child("Values").and_then(|own| own.down(&path))),
                        From::Base(guid) => {
                            base = known.element(*guid).unwrap();
                            (1, base.child("Values").and_then(|own| own.down(&path)))
                        }
                        From::Template(name) => (2, known.templates[&**name].down(&path)),
                        From::Usual => (3, known.usual.iter().find_map(|own| own.down(&path))),
                    };
                    let found = found.unwrap_or_else(|| panic!("{} {}", own.guid, row.path));
                    let is_list = row.told.starts_with("a list of");
                    assert!(
                        is_list || found.text.is_empty() || row.told.starts_with(&said(found.text))
                    );
                    counts[at] += 1;
                }
            }
            println!("of its own, a base, a template, a default: {counts:?}");
            assert!(counts.iter().all(|own| *own > 0));
        }
    }
}
