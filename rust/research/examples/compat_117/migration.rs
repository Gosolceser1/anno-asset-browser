//! Candidate database. A surviving identity does not prove an author's intent.
use super::*;
use anno_files::patch::tree::TOP;
use snapshot::value;
use std::fmt::Write;

pub fn list(template: &str) -> (&'static str, &'static str) {
    if template == "ConstructionCategory" {
        ("/Values/ConstructionCategory/BuildingList/Item", "Building")
    } else {
        ("/Values/AssetPool/AssetList/Item", "Asset")
    }
}
pub const ICON: &str = "/Values/Standard/IconFilename";
pub fn root(id: i64) -> String {
    format!("//Asset[Values/Standard/GUID='{id}']")
}
pub fn named(id: i64, name: &str) -> String {
    format!("{}[Values/Standard/Name='{name}']", root(id))
}
pub fn icon(src: &Snapshot, id: i64) -> Result<String> {
    Ok(value(&src.tree(id)?, TOP, &format!("Asset{ICON}")))
}
fn members(src: &Snapshot, id: i64) -> Result<Vec<i64>> {
    let tree = src.tree(id)?;
    let mut at = TOP;
    let (path, field) = list(&src.records[&id].template);
    for tag in format!("Asset{path}").split('/').take(4) {
        let Some(n) = tree.child(at, tag.as_bytes()) else { return Ok(vec![]) };
        at = n;
    }
    let mut out = Vec::new();
    for n in tree.below(at) {
        let Ok(key) = value(&tree, n, field).parse() else { return Ok(vec![]) };
        if tree.name(n) != b"Item" || tree.below(n).count() != 1 {
            return Ok(vec![]);
        }
        out.push(key);
    }
    Ok(out)
}
fn safe(name: &str) -> bool {
    !name.is_empty() && !name.contains(['\'', '"', '<', '>', '&', '\t', '\n', '\r', '[', ']'])
}
pub fn build(src: &Snapshot, dst: &Snapshot) -> Result<String> {
    let mut db = String::from("guid\tidentity\told_xpath\tnew_xpath\ttemplate\n");
    for (&id, a) in &src.records {
        let Some(b) = dst.records.get(&id) else { continue };
        if a.template != b.template || a.base != b.base || !safe(&a.template) || id <= 0 {
            continue;
        }
        if a.name != b.name
            && safe(&a.name)
            && safe(&b.name)
            && !["unused", "(old)", "deprecated"].iter().any(|x| b.name.to_lowercase().contains(x))
        {
            writeln!(
                db,
                "{id}\tname\t{}\t{}\t{}",
                named(id, &a.name),
                named(id, &b.name),
                a.template
            )?;
        }
        if !(a.template.starts_with("AssetPool") || a.template == "ConstructionCategory")
            || src.raw(id)? == dst.raw(id)?
        {
            continue;
        }
        let (path, field) = list(&a.template);
        let old = members(src, id)?;
        let new = members(dst, id)?;
        for (pos, &key) in old.iter().enumerate() {
            if pos >= new.len()
                || new[pos] == key
                || old.iter().filter(|x| **x == key).count() != 1
                || new.iter().filter(|x| **x == key).count() != 1
                || !src.records.contains_key(&key)
                || !dst.records.contains_key(&key)
            {
                continue;
            }
            let start = format!("{}{path}", root(id));
            writeln!(
                db,
                "{id}\t{key}\t{start}[{}]\t{start}[{field}='{key}']\t{}",
                pos + 1,
                a.template
            )?;
        }
    }
    Ok(db)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mapping<'a> {
    pub id: i64,
    pub identity: &'a str,
    pub old: &'a str,
    pub new: &'a str,
    pub template: &'a str,
}
pub fn rows(db: &str) -> Result<Vec<Mapping<'_>>> {
    let mut lines = db.lines();
    if lines.next() != Some("guid\tidentity\told_xpath\tnew_xpath\ttemplate") {
        return Err("incorrect migration header".into());
    }
    lines
        .map(|line| {
            let cols = line.split('\t').collect::<Vec<_>>();
            let &[id, identity, old, new, template] = cols.as_slice() else {
                return Err("invalid row".into());
            };
            Ok(Mapping { id: id.parse()?, identity, old, new, template })
        })
        .collect()
}
/// Unknown origin is allowed for suggestions only. Conflicting histories are not resolved by order.
pub fn proposal(xml: &str, maps: &[Mapping], dst: &Snapshot) -> Result<Option<String>> {
    let mut result = None;
    let spans = spans::paths(xml)?;
    for m in maps {
        let Some(candidate) = spans::rewrite(xml, &spans, m.old, m.new)? else { continue };
        if !m.old.starts_with(&root(m.id)) {
            return Ok(None);
        }
        let Some(asset) = dst.records.get(&m.id) else { continue };
        let verified = if m.identity == "name" {
            m.new == named(m.id, &asset.name) && safe(&asset.name)
        } else {
            let key = m.identity.parse::<i64>()?;
            let (path, field) = list(m.template);
            dst.records.contains_key(&key)
                && members(dst, m.id)?.iter().filter(|x| **x == key).count() == 1
                && m.new == format!("{}{path}[{field}='{key}']", root(m.id))
        };
        if !verified || asset.template != m.template {
            return Ok(None);
        }
        // A conflicting target or an ambiguous history must never pick a winner.
        if result.as_ref().is_some_and(|prior| *prior != candidate) {
            return Ok(None);
        }
        result = Some(candidate)
    }
    Ok(result)
}
