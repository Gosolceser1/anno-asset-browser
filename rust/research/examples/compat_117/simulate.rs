//! Apply the app's Anno 117 ModOps to a projected game tree. Compare every resulting
//! element, attribute and scalar with an independent edit of the intended source record.
use super::*;
use anno_files::{
    game::Which,
    patch::{
        ops::{self, Around},
        tree::{Kind, Place, TOP, Tree},
    },
};
use migration::{ICON, Mapping, icon, proposal, root};
use std::io::Write;

fn canonical(tree: &Tree, node: Place, out: &mut Vec<String>) {
    if tree.kind(node) == Kind::Text {
        out.push(format!("text {:?}", tree.text(node)));
        return;
    }
    if node != TOP {
        out.push(format!("{:?} {:?}", tree.name(node), tree.attributes(node)))
    }
    for n in tree.below(node) {
        canonical(tree, n, out)
    }
    out.push("/".into());
}
pub(crate) fn tokens(tree: &Tree) -> Vec<String> {
    let mut out = vec![];
    canonical(tree, TOP, &mut out);
    out
}
fn envelope(body: &str) -> String {
    format!("<AssetList><Groups><Group><Assets>{body}</Assets></Group></Groups></AssetList>")
}
const LABEL: &str = "data/ui/mods/my_custom_icon.png";
const COMMENT: &str = "<!-- My local icon and list preferences. -->";
fn op(kind: &str, path: &str, body: &str) -> String {
    format!("  <ModOp Type=\"{kind}\" Path=\"{path}\">{body}</ModOp>\n")
}
fn custom(id: i64, base: i64, name: &str) -> String {
    format!(
        "<Asset><BaseAssetGUID>{base}</BaseAssetGUID><Values><Standard><GUID>{id}</GUID><Name>{name}</Name></Standard></Values></Asset>"
    )
}
enum Goal<'a> {
    Icon(bool),
    Custom(i64),
    RemoveMember(&'a str),
    MissingPath(&'a str),
    MissingId,
    Reference(i64),
    Ambiguous(i64),
}
struct Case<'a> {
    name: &'a str,
    id: i64,
    ops: String,
    goal: Goal<'a>,
    follow: bool,
}
impl Case<'_> {
    fn expected(&self, data: &Snapshot, raw: &str) -> Result<Option<String>> {
        if !data.records.contains_key(&self.id) {
            return Ok(None);
        }
        let expected = match self.goal {
            Goal::Icon(remove) => {
                let old = format!("<IconFilename>{}</IconFilename>", icon(data, self.id)?);
                if raw.matches(&old).count() != 1 {
                    return Ok(None);
                }
                raw.replacen(
                    &old,
                    &if remove {
                        String::new()
                    } else {
                        format!("<IconFilename>{LABEL}</IconFilename>")
                    },
                    1,
                )
            }
            Goal::Custom(guid) | Goal::Reference(guid) => {
                format!("{raw}{}", custom(guid, self.id, "Local"))
            }
            Goal::RemoveMember(key) => {
                let (_, tag) = migration::list(&data.records[&self.id].template);
                let item = format!("<Item>\n<{tag}>{key}</{tag}>\n</Item>");
                let source = raw.replace("\r\n", "\n");
                if source.matches(&item).count() != 1 {
                    return Ok(None);
                }
                source.replacen(&item, "", 1)
            }
            Goal::MissingId | Goal::Ambiguous(_) => String::new(),
            Goal::MissingPath(path) => {
                let mut tree = data.tree(self.id)?;
                let mut at = TOP;
                for part in path.split('/') {
                    let Some(child) = tree.child(at, part.as_bytes()) else { return Ok(None) };
                    at = child;
                }
                tree.goes(at);
                let bytes = anno_files::patch::tree::together(raw.as_bytes(), &tree.pieces())
                    .ok_or("bad splice")?;
                String::from_utf8(bytes)?
            }
        };
        Ok(Some(envelope(&(expected + &self.extra(data)?))))
    }
    fn extra(&self, data: &Snapshot) -> Result<String> {
        if let Goal::Ambiguous(other) = self.goal
            && data.records.contains_key(&other)
        {
            return Ok(String::from_utf8(data.raw(other)?)?);
        }
        Ok(String::new())
    }
    // The third output comes only from the app's loader, before comparing to the oracle.
    fn apply(&self, data: &Snapshot, modfile: &Path) -> Result<(bool, String, ops::Told)> {
        let raw = if data.records.contains_key(&self.id) {
            String::from_utf8(data.raw(self.id)?)?
        } else {
            String::new()
        };
        let mut tree = Tree::read(envelope(&(raw.clone() + &self.extra(data)?)).into_bytes())?;
        let around = Around {
            which: Which::Anno117,
            ids: &Default::default(),
            options: &Default::default(),
            id: "CompatTest",
            folder: modfile.parent().ok_or("missing folder")?,
        };
        let result = ops::make(&mut tree, modfile, &around);
        if !result.problems.is_empty() || result.unmet != 0 {
            return Ok((false, format!("{} unmet {:?}", result.unmet, result.problems), result));
        }
        let Some(expected) = self.expected(data, &raw)? else {
            return Ok((false, "silent missing dependency or target".into(), result));
        };
        let same = tokens(&tree) == tokens(&Tree::read(expected.into_bytes())?);
        Ok((same, if same { "intended tree" } else { "silent wrong result" }.into(), result))
    }
    fn run(
        &self,
        dir: &Path,
        from: &Snapshot,
        to: &Snapshot,
        maps: &[Mapping],
        report: &mut impl Write,
    ) -> Result<()> {
        let dest = dir.join(self.name);
        let folder = dest.join("data/base/config/export");
        fs::create_dir_all(&folder)?;
        let file = folder.join("assets.xml");
        let xml = format!("<ModOps>\n  {COMMENT}\n{}</ModOps>\n", self.ops);
        fs::write(&file, &xml)?;
        let (works, reason, before) = self.apply(from, &file)?;
        let intent = if self.follow {
            match self.goal {
                Goal::RemoveMember(key) => {
                    format!("Follow GUID {} member {key}, irrespective of position", self.id)
                }
                _ => format!("Follow GUID {} irrespective of Standard/Name", self.id),
            }
        } else {
            "No consent to follow renamed or reordered targets".to_string()
        };
        fs::write(dest.join("intent.txt"), intent)?;
        if !works {
            return Err(format!("{} invalid source fixture: {reason}", self.name).into());
        }
        let (same, problem, after) = self.apply(to, &file)?;
        let candidate = proposal(&xml, maps, to)?;
        let diagnosed = !after.problems.is_empty()
            || after.unmet != 0
            || before.touched != after.touched
            || candidate.is_some();
        if diagnosed == same {
            return Err(format!("{} detection disagrees with oracle", self.name).into());
        }
        let mut applied = false;
        let mut preview = "none";
        let class = if !diagnosed {
            "Compatible"
        } else if let Some(repaired) = candidate {
            Tree::read(repaired.as_bytes().to_vec())?;
            let after = dest.join("after.xml");
            fs::write(&after, &repaired)?;
            let (valid, why, _) = self.apply(to, &after)?;
            if !valid {
                return Err(format!("{} invalid preview: {why}", self.name).into());
            }
            fs::write(dest.join("before.xml"), &xml)?;
            preview = "verified";
            if self.follow {
                let backup = dest.join("backup.xml");
                fs::File::create_new(&backup)?.write_all(xml.as_bytes())?;
                if fs::read(&backup)? != fs::read(&file)? {
                    return Err("backup mismatch".into());
                }
                fs::copy(&after, &file)?;
                let ok = self.apply(to, &file);
                fs::copy(&backup, &file)?;
                if !ok?.0 || fs::read_to_string(&file)? != xml {
                    return Err("repair or undo failed".into());
                }
                applied = true;
                "High"
            } else {
                "Medium"
            }
        } else if !to.records.contains_key(&self.id) {
            "Unrepairable"
        } else {
            "Low"
        };
        if applied != self.follow || same != (self.name == "working") {
            return Err(format!("{} unexpected {class} for {}", self.name, self.id).into());
        }
        writeln!(
            report,
            "{}\t{}\tpass\t{problem}\t{class}\t{preview}\t{applied}",
            self.name, self.id
        )?;
        Ok(())
    }
}
pub fn suite(dir: &Path, src: &Snapshot, dst: &Snapshot) -> Result<()> {
    let path = dir.join("migration.tsv");
    fs::write(&path, migration::build(src, dst)?)?;
    let db = fs::read_to_string(path)?;
    let maps = migration::rows(&db)?;
    let mut report = fs::File::create(dir.join("results.tsv"))?;
    writeln!(report, "case\tguid\tsource\ttarget\tconfidence\tpreview\tapplied_and_restored")?;
    let mut anchors = Vec::new();
    for m in &maps {
        if m.identity == "name" {
            let a = icon(src, m.id)?;
            let b = icon(dst, m.id)?;
            if !a.is_empty() && !b.is_empty() {
                anchors.push((a != b, m))
            }
        }
    }
    anchors.sort_by_key(|x| x.0);
    let &(_, m) = anchors.first().ok_or("no icon anchor")?;
    let id = m.id;
    let path = format!("{}{ICON}", m.old);
    let body = format!("<IconFilename>{LABEL}</IconFilename>");
    let fresh = (1..i32::MAX as i64)
        .rev()
        .find(|n| !src.records.contains_key(n) && !dst.records.contains_key(n))
        .ok_or("no free test id")?;
    let removed = *src
        .records
        .keys()
        .find(|&&k| k > 0 && !dst.records.contains_key(&k))
        .ok_or("no removed record")?;
    let list = maps.iter().find(|x| x.identity != "name").ok_or("no shifted member")?;
    let added = *dst
        .records
        .keys()
        .find(|&&k| k > 0 && !src.records.contains_key(&k))
        .ok_or("no added record")?;
    let broad = format!("//Asset[Values/Standard/GUID='{id}' or Values/Standard/GUID='{added}']");
    let changes = fs::read_to_string(dir.join("changes.tsv"))?;
    let (lost, field) = changes
        .lines()
        .find_map(|row| {
            let mut parts = row.split('\t');
            let lost: i64 = parts.next()?.parse().ok()?;
            let field = parts.next()?;
            (lost > 0
                && field.starts_with("Asset/Values/")
                && !field.contains("/Item/")
                && row.contains("\tlost\t1\t0\t1\tSome(\"")
                && !row.contains("<container>")
                && !row.contains("Some(\"\")"))
            .then_some((lost, field))
        })
        .ok_or("no removed field")?;
    let add = op("add", &format!("{}/..", m.old), &custom(fresh, id, "Local"));
    let dependent = op("add", &format!("{}/..", m.old), &custom(fresh, id, "Pending"))
        + &op("replace", &format!("{}/Values/Standard/Name", root(fresh)), "<Name>Local</Name>");
    for case in [
        Case {
            name: "ambiguous",
            id,
            ops: op("remove", &broad, ""),
            goal: Goal::Ambiguous(added),
            follow: false,
        },
        Case {
            name: "replace",
            id,
            ops: op("replace", &path, &body),
            goal: Goal::Icon(false),
            follow: true,
        },
        Case {
            name: "remove",
            id,
            ops: op("remove", &path, ""),
            goal: Goal::Icon(true),
            follow: true,
        },
        Case {
            name: "merge",
            id,
            ops: op(
                "merge",
                &format!("{}/Values/Standard", m.old),
                &format!("<Standard>{body}</Standard>"),
            ),
            goal: Goal::Icon(false),
            follow: true,
        },
        Case { name: "add-custom", id, ops: add, goal: Goal::Custom(fresh), follow: true },
        Case { name: "dependent", id, ops: dependent, goal: Goal::Custom(fresh), follow: true },
        Case {
            name: "unknown-intent",
            id,
            ops: op("replace", &path, &body),
            goal: Goal::Icon(false),
            follow: false,
        },
        Case {
            name: "working",
            id,
            ops: op("replace", &format!("{}{ICON}", root(id)), &body),
            goal: Goal::Icon(false),
            follow: false,
        },
        Case {
            name: "removed-guid",
            id: removed,
            ops: op("remove", &root(removed), ""),
            goal: Goal::MissingId,
            follow: false,
        },
        Case {
            name: "lost-field",
            id: lost,
            ops: op("remove", &format!("{}{}", root(lost), &field["Asset".len()..]), ""),
            goal: Goal::MissingPath(field),
            follow: false,
        },
        Case {
            name: "missing-base",
            id: removed,
            ops: op("add", "/AssetList/Groups/Group/Assets", &custom(fresh, removed, "Local")),
            goal: Goal::Reference(fresh),
            follow: false,
        },
        Case {
            name: "shifted-list",
            id: list.id,
            ops: op("remove", list.old, ""),
            goal: Goal::RemoveMember(list.identity),
            follow: true,
        },
    ] {
        case.run(dir, src, dst, &maps, &mut report)?
    }
    Ok(())
}

/// Replay the very same mod at each intermediate version. A valid direct suggestion
/// alone does not establish that a sequence of upgrades gives the same result.
pub fn routes(out: &Path, data: &[Snapshot], versions: &[&str]) -> Result<()> {
    let mut result = fs::File::create(out.join("sequential.tsv"))?;
    writeln!(result, "from\tto\tguid\tstep\tdirect_equals_chain\tsemantic_match")?;
    let dir = out.join("routes");
    fs::create_dir(&dir)?;
    for (a, b) in [(0, 2), (0, 3), (1, 3)] {
        let pair = |i: usize, j: usize| format!("{}-{}", versions[i], versions[j]);
        let root = out.join(pair(a, b)).join("replace");
        let xml = fs::read_to_string(root.join("before.xml"))?;
        let direct = fs::read_to_string(root.join("after.xml"))?;
        let target = fs::read_to_string(out.join(pair(a, b)).join("migration.tsv"))?;
        let maps = migration::rows(&target)?;
        let id = maps.iter().find(|m| xml.contains(m.old)).ok_or("no route anchor")?.id;
        let case =
            Case { name: "route", id, ops: String::new(), goal: Goal::Icon(false), follow: true };
        let mut current = xml;
        for i in a..=b {
            let file = dir.join(format!("{}-{}.xml", pair(a, b), versions[i]));
            let before = current.clone();
            if i > a {
                let db = fs::read_to_string(out.join(pair(i - 1, i)).join("migration.tsv"))?;
                if let Some(changed) = proposal(&current, &migration::rows(&db)?, &data[i])? {
                    current = changed
                }
            }
            fs::write(&file, &current)?;
            let (valid, why, _) = case.apply(&data[i], &file)?;
            if !valid || (i == b && current != direct) {
                return Err(format!("route mismatch {} {why}", pair(a, b)).into());
            }
            let action = if i == a {
                "identity"
            } else if before == current {
                "unchanged"
            } else {
                "repaired"
            };
            let check = if i == b { "yes" } else { "pending" };
            writeln!(result, "{}\t{}\t{id}\t{action}\t{check}\tpass", versions[a], versions[i])?;
        }
    }
    Ok(())
}
