//! Stream the line-oriented Anno 117 export. Retain offsets and identity, never the full tree.
use super::*;
use anno_files::patch::tree::{Kind, Place, TOP, Tree};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};

#[derive(Debug)]
pub struct Record {
    pub name: String,
    pub template: String,
    pub base: String,
    start: u64,
    length: usize,
}
pub struct Snapshot {
    pub records: BTreeMap<i64, Record>,
    file: File,
    pub defaults: Fields,
    pub templates: Fields,
}

pub fn value(tree: &Tree, mut node: Place, path: &str) -> String {
    for part in path.split('/') {
        let Some(next) = tree.child(node, part.as_bytes()) else { return String::new() };
        node = next;
    }
    String::from_utf8_lossy(&tree.text(node)).into_owned()
}
pub type Fields = BTreeMap<String, Vec<String>>;
pub fn fields(tree: &Tree) -> Fields {
    paths(tree, false)
}

pub fn types(dir: &Path) -> Result<Fields> {
    let tree = Tree::read(fs::read(dir.join("properties-meta.xml"))?)?;
    let out = paths(&tree, true);
    if out.is_empty() {
        return Err("missing DataType declarations".into());
    }
    Ok(out)
}

fn paths(tree: &Tree, metadata: bool) -> Fields {
    let mut out = Fields::new();
    for node in tree.all(TOP).filter(|&n| tree.kind(n) == Kind::Element) {
        if metadata && tree.name(node) != b"DataType" {
            continue;
        }
        let mut path = Vec::new();
        let mut at = node;
        while at != TOP {
            let tag = String::from_utf8_lossy(tree.name(at));
            let key = if matches!(tag.as_ref(), "Group" | "Template")
                || (metadata && matches!(tag.as_ref(), "Property" | "ValueDefinition"))
            {
                value(tree, at, "Name")
            } else {
                String::new()
            };
            path.push(if key.is_empty() { tag.into_owned() } else { format!("{tag}[{key}]") });
            at = tree.above(at).unwrap_or(TOP);
        }
        path.reverse();
        let text = if tree.below(node).any(|n| tree.kind(n) == Kind::Element) {
            "<container>".into()
        } else {
            String::from_utf8_lossy(&tree.text(node)).into_owned()
        };
        out.entry(path.join("/")).or_default().push(text);
    }
    out
}
impl Snapshot {
    pub fn load(dir: &Path) -> Result<Self> {
        let file = File::open(dir.join("assets.xml"))?;
        let mut stream = BufReader::new(&file);
        let mut records = BTreeMap::new();
        let mut line = String::new();
        let mut block = Vec::new();
        let (mut level, mut start, mut offset) = (0u32, 0u64, 0u64);
        let mut end = false;
        loop {
            line.clear();
            let n = stream.read_line(&mut line)?;
            if n == 0 {
                break;
            }
            match line.trim() {
                "<Asset>" => {
                    if level == 0 {
                        start = offset
                    }
                    level += 1;
                }
                "</AssetList>" => end = true,
                other
                    if (other.contains("<Asset>") || other.contains("</Asset>"))
                        && other != "</Asset>"
                        && !(other.starts_with("<Asset>")
                            && other.ends_with("</Asset>")
                            && level > 0) =>
                {
                    return Err(format!("unsupported asset layout at {offset}").into());
                }
                _ => {}
            }
            if level > 0 {
                block.extend_from_slice(line.as_bytes())
            }
            offset += n as u64;
            if line.trim() != "</Asset>" {
                continue;
            }
            level = level.checked_sub(1).ok_or("unmatched Asset")?;
            if level > 0 {
                continue;
            }
            let length = block.len();
            let tree = Tree::read(std::mem::take(&mut block))?;
            let a = tree.child(TOP, b"Asset").ok_or("missing Asset")?;
            let get = |key| value(&tree, a, key);
            let id: i64 = get("Values/Standard/GUID")
                .trim()
                .parse()
                .map_err(|_| format!("invalid GUID at {start}"))?;
            let rec = Record {
                name: get("Values/Standard/Name"),
                template: get("Template"),
                base: get("BaseAssetGUID"),
                start,
                length,
            };
            if records.insert(id, rec).is_some() {
                return Err(format!("duplicate GUID {id}").into());
            }
        }
        if level != 0 || records.is_empty() || !end {
            return Err("incomplete assets export".into());
        }
        let schema =
            |file: &str| -> Result<Fields> { Ok(fields(&Tree::read(fs::read(dir.join(file))?)?)) };
        Ok(Self {
            file,
            records,
            defaults: schema("properties.xml")?,
            templates: schema("templates.xml")?,
        })
    }
    pub fn raw(&self, id: i64) -> Result<Vec<u8>> {
        let r = self.records.get(&id).ok_or("missing asset")?;
        let mut file = &self.file;
        file.seek(SeekFrom::Start(r.start))?;
        let mut bytes = vec![0; r.length];
        file.read_exact(&mut bytes)?;
        Ok(bytes)
    }
    pub fn tree(&self, id: i64) -> Result<Tree> {
        Ok(Tree::read(self.raw(id)?)?)
    }
}
