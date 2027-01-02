//! Anno 117 archive transitions, independent of inferred marketing release numbers.
use super::*;
use anno_files::{
    archive::{self, Archive, Live},
    game::{Game, Which},
};
use std::{
    collections::{BTreeSet, HashMap},
    io::{BufWriter, Write},
};
pub(super) type Index = HashMap<String, (usize, usize)>;
fn label(a: &Archive) -> Option<&str> {
    a.name
        .strip_prefix("zz_patchfiles_")?
        .strip_suffix(".rda")
        .filter(|s| !s.is_empty() && s.bytes().all(|x| x.is_ascii_digit()))
}
pub(super) fn read(archives: &[Archive], (i, j): (usize, usize)) -> Result<Vec<u8>> {
    let a = &archives[i];
    let e = &a.entries[j];
    let bytes = archive::bytes(&Live { archive: a, entry: e })?;
    if bytes.len() as u64 != e.size || bytes.is_empty() {
        return Err(format!("invalid length: {}", e.name).into());
    }
    Ok(bytes)
}
pub fn run(out: &Path, game: &Path, src: &Path, dst: &Path, id: i64) -> Result<()> {
    let game = Game::open(game)?;
    if game.which != Which::Anno117 || !game.unread().is_empty() {
        return Err("need complete 117 archives".into());
    }
    let archives = game.archives();
    let current = archive::table(archives);
    let first = archives.iter().position(|a| label(a).is_some()).ok_or("no patch archives")?;
    fs::create_dir(out)?;
    let mut inventory = BufWriter::new(fs::File::create(out.join("layers.tsv"))?);
    writeln!(
        inventory,
        "layer\tadded\treplaced\tdeleted\tmarkers_without_source\tentries\tchecked_file\tbefore_bytes\tlayer_bytes\tchanged\tcurrent_origin\tcurrent_bytes\tcurrent_equals_layer\tcfg_examined\tcfg_control"
    )?;
    let mut settings = fs::File::create(out.join("exports.tsv"))?;
    writeln!(settings, "archive\tpath\tbytes\tdeleted")?;
    for a in archives {
        for e in &a.entries {
            if let Some(name) = e.name.strip_prefix("data/base/config/export/")
                && matches!(
                    name,
                    "assets.xml" | "properties.xml" | "properties-meta.xml" | "templates.xml"
                )
            {
                writeln!(settings, "{}\t{}\t{}\t{}", a.name, e.name, e.size, e.is_deleted())?;
            }
        }
    }
    let mut selected = BufWriter::new(fs::File::create(out.join("selected.tsv"))?);
    writeln!(selected, "layer\tchange\tprevious\tcurrent\tpath")?;
    let pair = resources::Pair::from(src, dst, id)?;
    let mut moved = false;
    let mut results = fs::File::create(out.join("results.tsv"))?;
    writeln!(results, "case\tsource\ttarget\tpreview\tnote")?;
    let mut before = archive::table(&archives[..first]);
    for (i, a) in archives.iter().enumerate().skip(first) {
        let mut after = before.clone();
        for e in a.entries.iter().filter(|e| e.is_deleted()) {
            after.remove(&e.name.to_lowercase());
        }
        for (j, e) in a.entries.iter().enumerate().filter(|(_, e)| !e.is_deleted()) {
            after.insert(e.name.to_lowercase(), (i, j));
        }
        if let Some(layer) = label(a) {
            let mut counts = [0usize; 4];
            let mut checked = None;
            let mut configs = 0;
            let mut found = false;
            let paths = a.entries.iter().map(|e| e.name.to_lowercase()).collect::<BTreeSet<_>>();
            for path in paths.into_iter().filter(|p| p.starts_with("data/")) {
                let old = before.get(&path).copied();
                let new = after.get(&path).copied();
                let kind = match (old, new) {
                    (None, Some(_)) => 0,
                    (Some(_), Some(_)) => 1,
                    (Some(_), None) => 2,
                    (None, None) => 3,
                };
                counts[kind] += 1;
                if kind == 2 && path == pair.old {
                    pair.test(&game, &before, &after, out, &mut results)?;
                    moved = true;
                }
                if path.ends_with("/platforminfo.xml")
                    && let (Some(x), Some(y)) = (old, new)
                {
                    resources::metadata(
                        out,
                        &path,
                        layer,
                        read(archives, x)?,
                        read(archives, y)?,
                        &mut results,
                    )?;
                }
                let ext = path.rsplit_once('.').map(|p| p.1).unwrap_or("");
                if ext == "cfg"
                    && !found
                    && let (Some(x), Some(y)) = (old, new)
                {
                    configs += 1;
                    let p = read(archives, x)?;
                    let q = read(archives, y)?;
                    if p != q {
                        found = resources::cfg_control(out, &path, layer, p, q, &mut results)?
                    }
                }
                let ui = path.starts_with("data/ui/studio/generated/");
                if kind != 3 && (ui || matches!(ext, "cfg" | "xml" | "rdm" | "dds" | "png")) {
                    let origin = |index: &Index| {
                        index.get(&path).map_or("", |&(n, _)| archives[n].name.as_str())
                    };
                    writeln!(
                        selected,
                        "{layer}\t{}\t{}\t{}\t{path}",
                        ["added", "replaced", "deleted"][kind],
                        origin(&before),
                        origin(&current)
                    )?;
                    if checked.is_none()
                        && let (Some(x), Some(y)) = (old, new)
                        && (ui || matches!(ext, "cfg" | "dds" | "png"))
                    {
                        let p = read(archives, x)?;
                        let q = read(archives, y)?;
                        if p != q {
                            checked = Some((path, p.len(), q.len()))
                        }
                    }
                }
            }
            let (path, old, new) =
                checked.ok_or_else(|| format!("no changed sample in {layer}"))?;
            let [add, replace, delete, absent] = counts;
            let (source, size, same) = if let Some(&last) = current.get(&path) {
                let bytes = read(archives, last)?;
                (&*archives[last.0].name, bytes.len(), bytes == read(archives, after[&path])?)
            } else {
                ("missing", 0, false)
            };
            writeln!(
                inventory,
                "{layer}\t{add}\t{replace}\t{delete}\t{absent}\t{}\t{path}\t{old}\t{new}\tyes\t{source}\t{size}\t{same}\t{configs}\t{found}",
                a.entries.len()
            )?;
            println!("{layer} {counts:?} {configs} cfg examined, control {found}");
        }
        before = after;
    }
    if before != current {
        return Err("layer order mismatch".into());
    }
    if !moved {
        return Err("no verified deletion for this resource".into());
    }
    inventory.flush()?;
    selected.flush()?;
    Ok(())
}
