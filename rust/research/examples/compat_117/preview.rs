//! Offline suggestions for independent files. Never hand user operations to the loader,
//! which can follow an include or a content path. Evaluate only known selector shapes.
use super::*;
use anno_files::patch::{
    tree::{TOP, Tree},
    xpath,
};
use migration::{ICON, Mapping, list, named, proposal, root, rows};
use std::io::Read;

fn small(path: &Path) -> Result<String> {
    // Research command input budget for mod text and database only. Never parse a game
    // export as a mod or a TSV. Full exports go through Snapshot::load.
    const LIMIT: u64 = 1024 * 1024;
    let file = fs::File::open(path)?;
    if !file.metadata()?.is_file() || file.metadata()?.len() > LIMIT {
        return Err("expected a small mod or table".into());
    }
    let mut text = String::new();
    file.take(LIMIT + 1).read_to_string(&mut text)?;
    if text.len() as u64 > LIMIT {
        return Err("input grew while reading".into());
    }
    Ok(text)
}
fn count(data: &Snapshot, id: i64, path: &str) -> Result<usize> {
    let mut tree = data.tree(id)?;
    match xpath::finds(&mut tree, &xpath::read(path)?, TOP)? {
        xpath::Value::Nodes(nodes) => Ok(nodes.len()),
        _ => Err("not an element path".into()),
    }
}
fn supported(row: &Mapping, path: &str) -> bool {
    let Some(tail) = path.strip_prefix(row.old) else { return false };
    if row.identity == "name" {
        let Some(name) = row
            .old
            .strip_prefix(&format!("{}[Values/Standard/Name='", root(row.id)))
            .and_then(|s| s.strip_suffix("']"))
        else {
            return false;
        };
        !name.contains(['\'', '"', '[', ']', '<', '>', '&'])
            && row.old == named(row.id, name)
            && matches!(tail, "/Values/Standard" | ICON)
    } else {
        let (key, _) = list(row.template);
        tail.is_empty()
            && row
                .old
                .strip_prefix(&format!("{}{key}[", root(row.id)))
                .and_then(|s| s.strip_suffix(']'))
                .and_then(|s| s.parse::<usize>().ok())
                .is_some_and(|n| n > 0)
    }
}
fn suggestion(xml: &str, maps: &[Mapping], dst: &Snapshot) -> Result<(String, Option<String>)> {
    let tree = Tree::read(xml.as_bytes().to_vec())?;
    let node = tree.child(TOP, b"ModOps").ok_or("expected ModOps")?;
    let Some(op) = tree.child(node, b"ModOp") else { return Err("expected ModOp".into()) };
    let spans = spans::paths(xml)?;
    if spans.len() != 1
        || !tree.attributes(node).is_empty()
        || tree.attributes(op).len() != 2
        || !matches!(
            tree.attribute(op, "Type").as_deref(),
            Some("replace" | "remove" | "merge" | "add")
        )
    {
        return Ok((
            "Low. Expected one top-level Type + Path operation. Review manually.".into(),
            None,
        ));
    }
    let path = &xml[spans[0].clone()];
    let matches = maps.iter().filter(|r| supported(r, path)).collect::<Vec<_>>();
    if matches.len() > 1 {
        return Ok(("Low. Multiple historical identities match this selector.".into(), None));
    }
    let Some(m) = matches.first() else {
        return Ok((
            "Low. No supported historical selector match. No compatibility conclusion.".into(),
            None,
        ));
    };
    if !dst.records.contains_key(&m.id) {
        return Ok(("Unrepairable. Missing GUID.".into(), None));
    }
    let Some(after) = proposal(xml, maps, dst)? else {
        return Ok(("Low. Destination identity or template mismatch.".into(), None));
    };
    let changed = spans::paths(&after)?;
    let before_count = count(dst, m.id, path)?;
    let new_count = count(dst, m.id, &after[changed[0].clone()])?;
    if new_count != 1
        || (m.identity == "name" && before_count != 0)
        || (m.identity != "name" && before_count != 1)
    {
        return Ok(("Low. Unexpected match count. Review manually.".into(), None));
    }
    if m.identity != "name" {
        let (_, tag) = list(m.template);
        if count(dst, m.id, &format!("{path}[{tag}='{}']", m.identity))? != 0 {
            return Ok(("Compatible selector. The indexed member has not moved.".into(), None));
        }
    }
    Ok((
        format!(
            "Medium. Confirm identity {} of GUID {}. Old matches {before_count}, new matches {new_count}. No operations executed. Check author intent, payload, dependencies and load order manually.",
            m.identity, m.id
        ),
        Some(after),
    ))
}

pub fn run(
    out: &Path,
    target: &Path,
    table: &Path,
    file: &Path,
    source: Option<&Path>,
) -> Result<()> {
    let xml = small(file)?;
    let db = small(table)?;
    let dst = Snapshot::load(target)?;
    let maps = rows(&db)?;
    let (message, preview) = suggestion(&xml, &maps, &dst)?;
    let provenance = if let Some(folder) = source {
        let src = Snapshot::load(folder)?;
        if migration::build(&src, &dst)? != db {
            return Err("source and target do not reproduce database".into());
        }
        if preview.is_some() {
            let spans = spans::paths(&xml)?;
            let path = &xml[spans[0].clone()];
            let row = maps.iter().find(|row| supported(row, path)).ok_or("missing selector")?;
            if count(&src, row.id, path)? != 1 {
                return Err("source selector was not unique".into());
            }
        }
        "Candidate table reproduced from source and target."
    } else {
        "Unknown source. Historical table unverified."
    };

    fs::create_dir(out)?;
    if let Some(after) = preview {
        fs::write(out.join("before.xml"), xml)?;
        fs::write(out.join("after.xml"), after)?;
    }
    let report = format!("{provenance}\n{message}\n");
    fs::write(out.join("review.txt"), &report)?;
    print!("{report}");
    Ok(())
}
