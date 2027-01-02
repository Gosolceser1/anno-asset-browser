//! Summarise structural changes without inferring migrations from similar names.
use super::*;
use snapshot::{Fields, fields};
use std::io::{BufWriter, Write};

fn shape(s: &str) -> &'static str {
    if s == "<container>" {
        "branch"
    } else if s.is_empty() {
        "empty"
    } else if s.parse::<i128>().is_ok() {
        "integer"
    } else if s.parse::<f64>().is_ok() {
        "decimal"
    } else {
        "text"
    }
}
fn diff(w: &mut impl Write, id: &str, old: &Fields, new: &Fields) -> Result<()> {
    for key in old.keys().chain(new.keys().filter(|x| !old.contains_key(*x))) {
        let a = old.get(key).map_or(&[][..], Vec::as_slice);
        let b = new.get(key).map_or(&[][..], Vec::as_slice);
        if a == b {
            continue;
        }
        let kind = if a.is_empty() {
            "added"
        } else if b.is_empty() {
            "lost"
        } else if a.len() != b.len() {
            "multiplicity"
        } else if a.len() == 1 && shape(&a[0]) != shape(&b[0]) {
            "shape"
        } else {
            "value"
        };
        let first = a.iter().zip(b).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()));
        let sample = |v: &[String]| v.get(first).map(|s| s.chars().take(96).collect::<String>());
        writeln!(
            w,
            "{id}\t{key}\t{kind}\t{}\t{}\t{}\t{:?}\t{:?}",
            a.len(),
            b.len(),
            first + 1,
            sample(a),
            sample(b)
        )?;
    }
    Ok(())
}
pub fn types(dir: &Path, from: &Path, to: &Path) -> Result<()> {
    let mut w = BufWriter::new(fs::File::create(dir.join("types.tsv"))?);
    writeln!(
        w,
        "domain\tpath\tchange\told_count\tnew_count\tfirst_difference\told_sample\tnew_sample"
    )?;
    diff(&mut w, "properties-meta", &snapshot::types(from)?, &snapshot::types(to)?)?;
    w.flush()?;
    Ok(())
}
pub fn compare(dir: &Path, from: &Snapshot, to: &Snapshot) -> Result<()> {
    let mut w = BufWriter::new(fs::File::create(dir.join("changes.tsv"))?);
    writeln!(
        w,
        "domain\tpath\tchange\told_count\tnew_count\tfirst_difference\told_sample\tnew_sample"
    )?;
    diff(&mut w, "properties", &from.defaults, &to.defaults)?;
    diff(&mut w, "templates", &from.templates, &to.templates)?;
    let mut ids = BufWriter::new(fs::File::create(dir.join("guids.tsv"))?);
    writeln!(
        ids,
        "guid\tstatus\told_name\tnew_name\told_template\tnew_template\told_base\tnew_base"
    )?;
    for (&id, old) in &from.records {
        let Some(new) = to.records.get(&id) else {
            writeln!(ids, "{id}\tremoved\t{:?}\t\t{}\t\t{}\t", old.name, old.template, old.base)?;
            continue;
        };
        if from.raw(id)? == to.raw(id)? {
            continue;
        }
        writeln!(
            ids,
            "{id}\tchanged\t{:?}\t{:?}\t{}\t{}\t{}\t{}",
            old.name, new.name, old.template, new.template, old.base, new.base
        )?;
        diff(&mut w, &id.to_string(), &fields(&from.tree(id)?), &fields(&to.tree(id)?))?;
    }
    for (&id, new) in &to.records {
        if !from.records.contains_key(&id) {
            writeln!(ids, "{id}\tadded\t\t{:?}\t\t{}\t\t{}", new.name, new.template, new.base)?;
        }
    }
    w.flush()?;
    ids.flush()?;
    Ok(())
}
