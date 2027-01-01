//! What is different between two versions of a game's assets.xml, asset by asset and value by value, and the changes of
//! a mod (`<ModOps>`) that put the old values back.
//!
//! An asset is known by its GUID. Of two that are not byte for byte the same the trees are compared: children with a
//! name of their own by that name; a list (several with one name) entry by entry when it is as long as before, and else
//! as what went and what came. Nothing here is a rule of a game; how a mod says it: `patch/ops.rs`, both games alike.
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

use super::settings_lists::List;
use crate::archive;
use crate::assets::{self, Entry, Reading, Wanted};
use crate::patch::tree::{Kind, Place, TOP, Tree};

/// An asset as the lists name it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Who {
    pub guid: i64,
    pub template: String,
    pub name: String,
}

/// One value or part that is not as before. None: it was not there, or is not there any more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// From the asset on, as a mod writes it: `/Values/Building/BuildModeRandomRotation`.
    pub path: String,
    pub old: Option<String>,
    pub new: Option<String>,
}

/// One `<ModOp>` that takes a change back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Back {
    /// As a mod writes it: replace, add or remove.
    pub does: &'static str,
    pub path: String,
    /// What was there; empty for remove.
    pub content: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changed {
    pub who: Who,
    pub changes: Vec<Change>,
    pub back: Vec<Back>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// How many assets there were and are.
    pub assets: [usize; 2],
    pub added: Vec<Who>,
    pub gone: Vec<Who>,
    pub changed: Vec<Changed>,
    /// Different only in the blanks between the tags or in remarks.
    pub alike: usize,
    /// Numbers that more than one asset has: the last one counts here.
    pub twice: Vec<i64>,
    pub problems: Vec<String>,
    /// The other settings files, where they were compared.
    pub lists: Vec<List>,
}

type Found<'a> = HashMap<i64, (usize, Entry, &'a [u8])>;

fn found<'a>(text: &'a [u8], twice: &mut HashSet<i64>) -> Result<Found<'a>, String> {
    let wanted = Wanted::new(b"", b"").ok_or("the assets have no markers")?;
    let all =
        assets::entries(text, &wanted, Reading::Bytes).ok_or("the assets are not readable")?;
    let mut found = HashMap::with_capacity(all.len());
    for (at, own) in all.into_iter().enumerate() {
        let inside = &text[own.start as usize..own.end as usize];
        if found.insert(own.guid, (at, own, inside)).is_some() {
            twice.insert(own.guid);
        }
    }
    Ok(found)
}

fn read(inside: &[u8]) -> Result<Tree, String> {
    Tree::read([b"<Asset>", inside, b"</Asset>"].concat())
}

pub(super) fn said(own: &[u8]) -> String {
    String::from_utf8_lossy(own).trim().into()
}

pub(super) fn elements(tree: &Tree, own: Place) -> Vec<Place> {
    tree.below(own).filter(|own| tree.kind(*own) == Kind::Element).collect()
}

fn way(tree: &Tree, names: &[&str]) -> Option<Place> {
    let root = tree.first(TOP)?;
    names.iter().try_fold(root, |own, name| tree.child(own, name.as_bytes()))
}

fn who(guid: i64, tree: &Tree) -> Who {
    let text = |names: &[&str]| way(tree, names).map_or(String::new(), |own| said(&tree.text(own)));
    Who { guid, template: text(&["Template"]), name: text(&["Values", "Standard", "Name"]) }
}

fn escaped(own: &str) -> String {
    own.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// An element as XML, on one line, without the blanks between its tags.
fn written(tree: &Tree, own: Place, to: &mut String) {
    if tree.kind(own) == Kind::Text {
        to.push_str(&escaped(&said(&tree.text(own))));
        return;
    }
    let name = said(tree.name(own));
    let _ = write!(to, "<{name}");
    for (name, value) in tree.attributes(own) {
        let _ = write!(to, " {name}=\"{}\"", value.replace('"', "&quot;"));
    }
    if tree.first(own).is_none() {
        to.push_str("/>");
        return;
    }
    to.push('>');
    tree.below(own).for_each(|own| written(tree, own, to));
    let _ = write!(to, "</{name}>");
}

fn xml(tree: &Tree, own: Place) -> String {
    let mut found = String::new();
    written(tree, own, &mut found);
    found
}

/// What stands for a part in the list of changes: the bare value, or its XML.
pub(super) fn value(tree: &Tree, own: Place) -> String {
    if elements(tree, own).is_empty() { said(&tree.text(own)) } else { xml(tree, own) }
}

fn names(tree: &Tree, all: &[Place]) -> Vec<String> {
    all.iter().map(|own| said(tree.name(*own))).collect()
}

fn has_twice(names: &[String]) -> bool {
    let mut seen = HashSet::new();
    !names.iter().all(|own| seen.insert(own))
}

pub(super) struct Both<'a> {
    old: &'a Tree,
    new: &'a Tree,
    /// Whether the entries of a list are known by their `Name`, as in datasets.xml.
    is_by_name: bool,
    /// Whether the entries of a list are taken for one another, by `Name` or in order: for what is only told.
    are_paired: bool,
    pub(super) changes: Vec<Change>,
    back: Vec<Back>,
}

/// The `Name` of each, when all have one and no two the same.
fn own_names(tree: &Tree, all: &[Place]) -> Option<Vec<String>> {
    let name = |own: &Place| Some(said(&tree.text(tree.child(*own, b"Name")?)));
    let names: Vec<String> = all.iter().map(name).collect::<Option<_>>()?;
    (!has_twice(&names)).then_some(names)
}

/// The `Name` of each; empty: it has none.
fn called(tree: &Tree, all: &[Place]) -> Vec<String> {
    let name = |own: &Place| tree.child(*own, b"Name").map(|own| said(&tree.text(own)));
    all.iter().map(|own| name(own).unwrap_or_default()).collect()
}

/// How each entry of a list is called in a path: by its `Name` where only one has it, else by its number.
fn places(path: &str, tags: &[String], names: &[String]) -> Vec<String> {
    let mut counts: HashMap<(&str, &str), usize> = HashMap::new();
    for (tag, name) in tags.iter().zip(names) {
        *counts.entry((tag, name)).or_default() += 1;
    }
    let mut numbers: HashMap<&str, usize> = HashMap::new();
    let mut found = Vec::with_capacity(tags.len());
    for (tag, name) in tags.iter().zip(names) {
        let number = numbers.entry(tag).or_default();
        *number += 1;
        found.push(match name.is_empty() || counts[&(tag.as_str(), name.as_str())] > 1 {
            true => format!("{path}/{tag}[{number}]"),
            false => format!("{path}/{tag} \"{name}\""),
        });
    }
    found
}

impl<'a> Both<'a> {
    pub(super) fn of(old: &'a Tree, new: &'a Tree, is_by_name: bool) -> Self {
        let (changes, back) = (Vec::new(), Vec::new());
        Self { old, new, is_by_name, are_paired: false, changes, back }
    }

    /// For a file that is no list of assets: nothing is put back in it.
    pub(super) fn of_files(old: &'a Tree, new: &'a Tree) -> Self {
        Self { are_paired: true, ..Self::of(old, new, false) }
    }

    pub(super) fn goes(&mut self, old: Place, new: Place, path: &str) {
        let (mut of_old, mut of_new) = (elements(self.old, old), elements(self.new, new));
        if of_old.is_empty() && of_new.is_empty() {
            let [was, is] = [value(self.old, old), value(self.new, new)];
            let have_same = self.old.attributes(old) == self.new.attributes(new);
            if was != is || !have_same {
                let [was, is] = match have_same {
                    true => [was, is],
                    false => [xml(self.old, old), xml(self.new, new)],
                };
                self.changes.push(Change { path: path.into(), old: Some(was), new: Some(is) });
                self.replaces(old, path);
            }
            return;
        }
        // A value became a part with parts of its own, or the other way round.
        let has_words = |tree: &Tree, own: Place, all: &[Place]| {
            all.is_empty() && !said(&tree.text(own)).is_empty()
        };
        if has_words(self.old, old, &of_old) || has_words(self.new, new, &of_new) {
            let (was, is) = (value(self.old, old), value(self.new, new));
            self.changes.push(Change { path: path.into(), old: Some(was), new: Some(is) });
            return self.replaces(old, path);
        }
        // No part of the settings that has parts of its own has attributes, in both games: so a mod puts none back.
        if self.are_paired {
            self.attributes([old, new], path);
        }
        let (mut names_old, mut names_new) = (names(self.old, &of_old), names(self.new, &of_new));
        if self.are_paired {
            self.rows((&mut of_old, &mut names_old), (&mut of_new, &mut names_new), path);
        }
        if self.is_by_name {
            let known = (own_names(self.old, &of_old), own_names(self.new, &of_new));
            if let (Some(old), Some(new)) = known {
                (names_old, names_new) = (old, new);
            }
        }
        if has_twice(&names_old) || has_twice(&names_new) {
            if self.are_paired {
                return self.pairs((&of_old, &names_old), (&of_new, &names_new), path);
            }
            return self.lists((old, &of_old, &names_old), (&of_new, &names_new), path);
        }
        for (own, name) in of_old.iter().zip(&names_old) {
            let here = format!("{path}/{name}");
            match names_new.iter().position(|own| own == name) {
                Some(at) => self.goes(*own, of_new[at], &here),
                None => {
                    let was = value(self.old, *own);
                    self.changes.push(Change { path: here, old: Some(was), new: None });
                    let content = xml(self.old, *own);
                    self.back.push(Back { does: "add", path: path.into(), content });
                }
            }
        }
        for (own, name) in of_new.iter().zip(&names_new).filter(|own| !names_old.contains(own.1)) {
            let path = format!("{path}/{name}");
            let is = value(self.new, *own);
            self.back.push(Back { does: "remove", path: path.clone(), content: String::new() });
            self.changes.push(Change { path, old: None, new: Some(is) });
        }
    }

    fn replaces(&mut self, old: Place, path: &str) {
        let content = xml(self.old, old);
        self.back.push(Back { does: "replace", path: path.into(), content });
    }

    /// Several bare values with one tag are a row, as the heights of a map: what is told is the stretch that differs, and
    /// they go out of the lists.
    fn rows(
        &mut self,
        (old, tags_old): (&mut Vec<Place>, &mut Vec<String>),
        (new, tags_new): (&mut Vec<Place>, &mut Vec<String>),
        path: &str,
    ) {
        fn row(tree: &Tree, all: &[Place], tags: &[String], tag: &str) -> Option<Vec<String>> {
            let own = all.iter().zip(tags).filter(|own| own.1 == tag);
            let value = |(own, _): (&Place, &String)| {
                let is_bare = elements(tree, *own).is_empty() && tree.attributes(*own).is_empty();
                is_bare.then(|| said(&tree.text(*own)))
            };
            own.map(value).collect()
        }
        fn without(all: &mut Vec<Place>, tags: &mut Vec<String>, tag: &str) {
            let mut is_kept = tags.iter().map(|own| own != tag).collect::<Vec<_>>().into_iter();
            all.retain(|_| is_kept.next().unwrap_or(true));
            tags.retain(|own| own != tag);
        }
        let mut seen = HashSet::new();
        for tag in tags_old.iter().chain(tags_new.iter()).cloned().collect::<Vec<_>>() {
            if !seen.insert(tag.clone()) {
                continue;
            }
            let was = row(self.old, old, tags_old, &tag);
            let is = row(self.new, new, tags_new, &tag);
            let (Some(was), Some(is)) = (was, is) else { continue };
            if was.len().max(is.len()) < 2 {
                continue;
            }
            without(old, tags_old, &tag);
            without(new, tags_new, &tag);
            let begin = was.iter().zip(&is).take_while(|own| own.0 == own.1).count();
            let back = was[begin..].iter().rev().zip(is[begin..].iter().rev());
            let end = back.take_while(|own| own.0 == own.1).count();
            let [was, is] = [&was, &is].map(|own| &own[begin..own.len() - end]);
            let path = match was.len().max(is.len()) {
                0 => continue,
                1 => format!("{path}/{tag}[{}]", begin + 1),
                many => format!("{path}/{tag}[{} to {}]", begin + 1, begin + many),
            };
            let value = |own: &[String]| (!own.is_empty()).then(|| own.join(", "));
            self.changes.push(Change { path, old: value(was), new: value(is) });
        }
    }

    fn attributes(&mut self, [old, new]: [Place; 2], path: &str) {
        let said = |tree: &Tree, own: Place| {
            let all = tree.attributes(own).into_iter();
            all.map(|(name, value)| format!("{name}=\"{value}\"")).collect::<Vec<_>>().join(" ")
        };
        let (was, is) = (said(self.old, old), said(self.new, new));
        if was != is {
            let value = |own: String| (!own.is_empty()).then_some(own);
            let path = format!("{path} (attributes)");
            self.changes.push(Change { path, old: value(was), new: value(is) });
        }
    }

    /// Where entries stand in another order than before: a mesh of a .cfg names its material by the number in the list.
    /// *known*: the entry there and here. *changed*: the tags of entries that have no name and are not the same: then the
    /// others without one may have moved, or others came in their place.
    fn order(
        &mut self,
        known: &[(usize, usize)],
        changed: &HashSet<&String>,
        (tags, places): (&[String], &[String]),
        path: &str,
    ) {
        let mut told: Vec<&String> = Vec::new();
        for tag in known.iter().map(|own| &tags[own.0]) {
            if told.contains(&tag) {
                continue;
            }
            told.push(tag);
            let of_tag = known.iter().filter(|own| tags[own.0] == *tag).copied();
            let is_sure =
                |own: &(usize, usize)| !changed.contains(tag) || places[own.0].ends_with('"');
            let (mut all, mut others): (Vec<_>, Vec<_>) = of_tag.partition(is_sure);
            all.sort_unstable();
            others.sort_unstable();
            let path = format!("{path}/{tag} (order)");
            if !others.is_sorted_by_key(|own| own.1) {
                let new =
                    "another one, or others came in their place: these have no name".to_string();
                self.changes.push(Change { path: path.clone(), old: None, new: Some(new) });
            }
            if all.is_sorted_by_key(|own| own.1) {
                continue;
            }
            let was = all.clone();
            all.sort_unstable_by_key(|own| own.1);
            // Only the stretch that differs.
            let begin = was.iter().zip(&all).take_while(|own| own.0 == own.1).count();
            let end = was.iter().rev().zip(all.iter().rev()).take_while(|own| own.0 == own.1);
            let end = was.len() - end.count();
            let said = |all: &[(usize, usize)]| {
                let head = path.len() - " (order)".len();
                let name =
                    |own: &(usize, usize)| places[own.0].get(head..).unwrap_or_default().trim();
                Some(all[begin..end].iter().map(name).collect::<Vec<_>>().join(", "))
            };
            self.changes.push(Change { old: said(&was), new: said(&all), path });
        }
    }

    /// The entries of a list without those that are the same in both. What is left here is taken for the one with the
    /// same tag and `Name` there, then for the first with the same tag.
    fn pairs(
        &mut self,
        (old, tags_old): (&[Place], &[String]),
        (new, tags_new): (&[Place], &[String]),
        path: &str,
    ) {
        let (names_old, names_new) = (called(self.old, old), called(self.new, new));
        let places_old = places(path, tags_old, &names_old);
        let places_new = places(path, tags_new, &names_new);
        let mut same: HashMap<String, Vec<usize>> = HashMap::new();
        for (at, own) in new.iter().enumerate().rev() {
            same.entry(xml(self.new, *own)).or_default().push(at);
        }
        let mut is_left = vec![true; new.len()];
        let (mut left, mut known) = (Vec::new(), Vec::new());
        for (at, own) in old.iter().enumerate() {
            match same.get_mut(&xml(self.old, *own)).and_then(Vec::pop) {
                Some(there) => {
                    is_left[there] = false;
                    known.push((at, there));
                }
                None => left.push(at),
            }
        }
        let is_bare = |own: &usize| !places_old[*own].ends_with('"');
        let mut changed: HashSet<&String> =
            left.iter().filter(|own| is_bare(own)).map(|own| &tags_old[*own]).collect();
        let more = (0..new.len()).filter(|own| is_left[*own] && !places_new[*own].ends_with('"'));
        changed.extend(more.map(|own| &tags_new[own]));
        let mut pairs = Vec::new();
        for is_by_name in [true, false] {
            left.retain(|at| {
                let is = |own: &usize| {
                    let has_name = !names_old[*at].is_empty() && names_old[*at] == names_new[*own];
                    is_left[*own] && tags_new[*own] == tags_old[*at] && (has_name || !is_by_name)
                };
                let there = (0..new.len()).find(is);
                if let Some(there) = there {
                    is_left[there] = false;
                    pairs.push((*at, there));
                }
                there.is_none()
            });
            if is_by_name {
                known.extend(pairs.iter().filter(|own| places_old[own.0].ends_with('"')));
            }
        }
        pairs.sort_unstable();
        self.order(&known, &changed, (tags_old, &places_old), path);
        for (at, there) in pairs {
            self.goes(old[at], new[there], &places_new[there]);
        }
        for at in left {
            let (path, was) = (places_old[at].clone(), value(self.old, old[at]));
            self.changes.push(Change { path, old: Some(was), new: None });
        }
        for at in (0..new.len()).filter(|own| is_left[*own]) {
            let (path, is) = (places_new[at].clone(), value(self.new, new[at]));
            self.changes.push(Change { path, old: None, new: Some(is) });
        }
    }

    /// The entries of a list have no name of their own.
    fn lists(
        &mut self,
        (own, old, names_old): (Place, &[Place], &[String]),
        (new, names_new): (&[Place], &[String]),
        path: &str,
    ) {
        if names_old == names_new {
            let mut counts: HashMap<&str, usize> = HashMap::new();
            for ((old, new), name) in old.iter().zip(new).zip(names_old) {
                let count = counts.entry(name).or_default();
                *count += 1;
                self.goes(*old, *new, &format!("{path}/{name}[{count}]"));
            }
            return;
        }
        let mut left: Vec<Option<String>> =
            new.iter().map(|own| Some(xml(self.new, *own))).collect();
        let mut count = 0;
        for (own, name) in old.iter().zip(names_old) {
            let was = xml(self.old, *own);
            match left.iter_mut().find(|own| own.as_ref() == Some(&was)) {
                Some(own) => *own = None,
                None => {
                    count += 1;
                    let path = format!("{path}/{name}");
                    self.changes.push(Change { path, old: Some(was), new: None });
                }
            }
        }
        for (is, name) in left.into_iter().zip(names_new) {
            let Some(is) = is else { continue };
            count += 1;
            let path = format!("{path}/{name}");
            self.changes.push(Change { path, old: None, new: Some(is) });
        }
        // The list as it was, whole: where an entry stands may matter.
        if count > 0 {
            self.replaces(own, path);
        }
    }
}

/// None: only blanks or remarks are different.
fn one(guid: i64, old: &[u8], new: &[u8]) -> Result<Option<Changed>, String> {
    let (old, new) = (read(old)?, read(new)?);
    let root = |tree: &Tree| tree.first(TOP).ok_or("an asset without a beginning");
    let mut both = Both::of(&old, &new, false);
    both.goes(root(&old)?, root(&new)?, "");
    let Both { changes, back, .. } = both;
    let who = who(guid, &new);
    Ok((!changes.is_empty()).then_some(Changed { who, changes, back }))
}

/// *old* and *new*: two whole texts of assets.xml.
pub fn settings(old: &[u8], new: &[u8]) -> Result<Settings, String> {
    let mut twice = HashSet::new();
    let (was, is) = (found(old, &mut twice)?, found(new, &mut twice)?);
    let mut own = Settings { assets: [was.len(), is.len()], ..Settings::default() };
    let in_order = |all: &Found, others: &Found| {
        let mut all: Vec<(usize, i64)> = all
            .iter()
            .filter(|(guid, _)| !others.contains_key(guid))
            .map(|(guid, own)| (own.0, *guid))
            .collect();
        all.sort_unstable();
        all
    };
    for (all, others, to) in [(&is, &was, &mut own.added), (&was, &is, &mut own.gone)] {
        for (_, guid) in in_order(all, others) {
            match read(all[&guid].2) {
                Ok(tree) => to.push(who(guid, &tree)),
                Err(why) => own.problems.push(format!("{guid}: {why}")),
            }
        }
    }
    let mut others: Vec<(usize, i64, &[u8], &[u8])> = is
        .iter()
        .filter_map(|(guid, new)| Some((new.0, *guid, was.get(guid)?.2, new.2)))
        .filter(|own| own.2 != own.3)
        .collect();
    others.sort_unstable_by_key(|own| own.0);
    let done = archive::each(&others, |own| one(own.1, own.2, own.3));
    for (from, done) in others.iter().zip(done) {
        match done {
            Ok(Some(changed)) => own.changed.push(changed),
            Ok(None) => own.alike += 1,
            Err(why) => own.problems.push(format!("{}: {why}", from.1)),
        }
    }
    own.twice = twice.into_iter().collect();
    own.twice.sort_unstable();
    Ok(own)
}

/// A remark may have no two dashes together.
fn in_remark(own: &str) -> String {
    let mut found = String::with_capacity(own.len());
    for letter in own.chars() {
        if letter == '-' && found.ends_with('-') {
            found.push(' ');
        }
        found.push(letter);
    }
    found
}

/// The list of a mod that takes the changes of these assets back.
pub fn mod_ops<'a>(all: impl Iterator<Item = &'a Changed>) -> String {
    let mut found = String::from("<ModOps>\n");
    for own in all {
        let name = in_remark(&own.who.name);
        let _ = writeln!(found, "  <!-- {} {name} -->", own.who.guid);
        // From the last to the first: what is taken out of a list moves those behind it.
        for back in own.back.iter().rev() {
            let Back { does, path, content } = back;
            let head =
                format!("  <ModOp GUID=\"{}\" Type=\"{does}\" Path=\"{path}\"", own.who.guid);
            let _ = match content.is_empty() {
                true => writeln!(found, "{head} />"),
                false => writeln!(found, "{head}>{content}</ModOp>"),
            };
        }
    }
    found + "</ModOps>\n"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Which;
    use crate::patch::ops::{Around, make};
    use crate::patch::tree::together;

    const OLD: &str = "<AssetList><Assets>\
        <Asset><Template>Wall</Template><Values><Standard><GUID>1</GUID><Name>Wall A</Name></Standard>\
        <Building><Many>5</Many><Few><A>1</A></Few><None/><River>1</River><Gone>7</Gone><Costs><Item><P>3</P><N>4</N></Item>\
        <Item><P>5</P><N>6</N></Item></Costs><List><Item>a</Item><Item>b</Item></List></Building>\
        </Values></Asset>\
        <Asset><Values><Standard><GUID>2</GUID><Name>Same</Name></Standard></Values></Asset>\
        <Asset><Values><Standard><GUID>3</GUID><Name>Leaves</Name></Standard></Values></Asset>\
        </Assets></AssetList>";

    const NEW: &str = "<AssetList><Assets>\
        <Asset><Template>Wall</Template><Values><Standard><GUID>1</GUID><Name>Wall A</Name></Standard>\
        <Building><Many><I>5</I><I>6</I></Many><Few>7</Few><None><A>2</A></None><River>0</River><Costs><Item><P>3</P><N>4</N></Item>\
        <Item><P>5</P><N>9</N></Item></Costs><List><Item>b</Item><Item>c</Item><Item>d</Item></List>\
        <Came><X>1</X></Came></Building></Values></Asset>\
        <Asset>\n<Values><Standard><GUID>2</GUID><Name>Same</Name></Standard></Values></Asset>\
        <Asset><Values><Standard><GUID>4</GUID><Name>Comes</Name></Standard></Values></Asset>\
        </Assets></AssetList>";

    fn change(path: &str, old: Option<&str>, new: Option<&str>) -> Change {
        Change { path: path.into(), old: old.map(Into::into), new: new.map(Into::into) }
    }

    #[test]
    fn each_value_is_told_with_what_it_was() {
        let own = settings(OLD.as_bytes(), NEW.as_bytes()).unwrap();
        let name = |all: &[Who]| all.iter().map(|own| own.name.clone()).collect::<Vec<_>>();
        assert_eq!((own.assets, own.alike), ([3, 3], 1));
        assert_eq!(
            (name(&own.added), name(&own.gone)),
            (vec!["Comes".into()], vec!["Leaves".into()])
        );
        let [wall] = &own.changed[..] else { panic!("{own:?}") };
        assert_eq!((wall.who.guid, &*wall.who.template, &*wall.who.name), (1, "Wall", "Wall A"));
        let wanted = [
            change("/Values/Building/Many", Some("5"), Some("<Many><I>5</I><I>6</I></Many>")),
            change("/Values/Building/Few", Some("<Few><A>1</A></Few>"), Some("7")),
            change("/Values/Building/None/A", None, Some("2")),
            change("/Values/Building/River", Some("1"), Some("0")),
            change("/Values/Building/Gone", Some("7"), None),
            change("/Values/Building/Costs/Item[2]/N", Some("6"), Some("9")),
            change("/Values/Building/List/Item", Some("<Item>a</Item>"), None),
            change("/Values/Building/List/Item", None, Some("<Item>c</Item>")),
            change("/Values/Building/List/Item", None, Some("<Item>d</Item>")),
            change("/Values/Building/Came", None, Some("<Came><X>1</X></Came>")),
        ];
        assert_eq!(wall.changes, wanted);
    }

    #[test]
    fn a_remark_has_no_two_dashes_together() {
        let all = [("a--b", "a- -b"), ("a---b", "a- - -b"), ("----", "- - - -"), ("a-b", "a-b")];
        all.iter().for_each(|own| assert_eq!(in_remark(own.0), own.1));
    }

    /// The reader of each game's mods makes the changes, and then nothing of the patch is left.
    #[test]
    fn the_mod_takes_it_back_in_both_games() {
        let own = settings(OLD.as_bytes(), NEW.as_bytes()).unwrap();
        let place = std::env::temp_dir().join(format!("anno_back_{}", std::process::id()));
        std::fs::create_dir_all(&place).unwrap();
        let file = place.join("assets.xml");
        std::fs::write(&file, mod_ops(own.changed.iter())).unwrap();
        let mut left = Vec::new();
        for which in [Which::Anno1800, Which::Anno117] {
            let mut tree = Tree::read(NEW.into()).unwrap();
            let (ids, options) = (HashSet::new(), HashMap::new());
            let around = Around { which, ids: &ids, options: &options, id: "me", folder: &place };
            let told = make(&mut tree, &file, &around);
            let text = together(NEW.as_bytes(), &tree.pieces()).unwrap();
            left.push((told.problems, settings(OLD.as_bytes(), &text).unwrap().changed));
        }
        std::fs::remove_dir_all(&place).unwrap();
        assert_eq!(left, [(Vec::new(), Vec::new()), (Vec::new(), Vec::new())]);
    }

    /// The last two versions in the archives; ANNO_OLDER: an assets.xml for a game that keeps only one.
    fn last_two(game: &crate::game::Game) -> [Vec<u8>; 2] {
        let name = crate::catalogue::sources(game.which).assets;
        let all = game.archives().iter().filter_map(|archive| {
            let entry = archive.entries.iter().rfind(|own| {
                !own.is_deleted() && own.name.replace('\\', "/").eq_ignore_ascii_case(name)
            })?;
            Some(archive::Live { archive, entry })
        });
        let mut all: Vec<_> = all.collect();
        all.sort_by_key(|own| own.entry.time);
        let bytes = |at: usize| archive::bytes(&all[all.len() - at]).unwrap();
        match all.len() {
            1 => [std::fs::read(std::env::var("ANNO_OLDER").unwrap()).unwrap(), bytes(1)],
            _ => [bytes(2), bytes(1)],
        }
    }

    /// After the whole mod the values are those of the older version. ANNO_GAMES: the folders of both games.
    #[test]
    #[ignore = "needs both games and an older assets.xml of Anno 117"]
    fn the_whole_mod_leaves_nothing_of_a_real_patch() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = crate::game::Game::open(std::path::Path::new(folder)).unwrap();
            leaves_nothing(game.which, last_two(&game));
        }
    }

    fn leaves_nothing(which: Which, [old, new]: [Vec<u8>; 2]) {
        let found = settings(&old, &new).unwrap();
        let place = std::env::temp_dir().join(format!("anno_whole_back_{}", std::process::id()));
        std::fs::create_dir_all(&place).unwrap();
        let file = place.join("assets.xml");
        std::fs::write(&file, mod_ops(found.changed.iter())).unwrap();
        let mut tree = Tree::read(new.clone()).unwrap();
        let (ids, options) = (HashSet::new(), HashMap::new());
        let around = Around { which, ids: &ids, options: &options, id: "me", folder: &place };
        let told = make(&mut tree, &file, &around);
        std::fs::remove_dir_all(&place).unwrap();
        let left = settings(&old, &together(&new, &tree.pieces()).unwrap()).unwrap();
        let backs: usize = found.changed.iter().map(|own| own.back.len()).sum();
        println!(
            "BACK {which:?}: {} assets changed, {backs} ops, {} made, {} problems; left {}, twice {:?}",
            found.changed.len(),
            told.made,
            told.problems.len(),
            left.changed.len(),
            found.twice
        );
        told.problems.iter().take(5).for_each(|own| println!("BACK   {own}"));
        left.changed.iter().take(8).for_each(|own| println!("BACK   {own:?}"));
        assert_eq!((told.problems.len(), left.changed.len()), (0, 0));
    }
}
