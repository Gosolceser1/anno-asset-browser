//! Experiments on non-asset records recovered from the installed archive chain.
//! Output always lives below a fresh directory. No installed mod is opened.
use super::*;
use anno_files::{
    cfg,
    game::{Game, Which},
    patch::{
        ops::{self, Around},
        tree::{TOP, Tree},
    },
    rdm,
};
use archives::{Index, read};
use snapshot::value;
use std::{io::Write, path::PathBuf};

pub(super) struct Pair {
    pub old: String,
    new: String,
    id: i64,
    source: Vec<u8>,
    target: Vec<u8>,
    name: String,
}
fn variation(s: &Snapshot, id: i64) -> Result<String> {
    let fields = snapshot::fields(&s.tree(id)?);
    let items =
        fields.get("Asset/Values/Object/Variations/Item/Filename").ok_or("missing variation")?;
    let [path] = items.as_slice() else { return Err("nonunique variation".into()) };
    check(path)?;
    Ok(path.clone())
}
fn check(path: &str) -> Result<()> {
    if !path.starts_with("data/")
        || path.split('/').any(|p| {
            p.is_empty()
                || p == "."
                || p == ".."
                || !p.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        })
    {
        return Err("unsupported archive path".into());
    }
    Ok(())
}
fn patch(out: &Path, case: &str, path: &str, xpath: &str, body: &str) -> Result<PathBuf> {
    check(path)?;
    let suffix = if path.ends_with(".cfg") { ".xml" } else { "" };
    let file = out.join(case).join(format!("{path}{suffix}"));
    fs::create_dir_all(file.parent().ok_or("missing folder")?)?;
    let xml = format!(
        "<ModOps>\n  <!-- Offline XML effect test -->\n  <ModOp Type=\"replace\" Path=\"{xpath}\">{body}</ModOp>\n</ModOps>\n"
    );
    Tree::read(xml.as_bytes().to_vec())?;
    fs::File::create_new(&file)?.write_all(xml.as_bytes())?;
    Ok(file)
}
fn applied(input: &[u8], file: &Path, replaced: &str, body: &str) -> Result<bool> {
    let mut tree = Tree::read(input.to_vec())?;
    let around = Around {
        which: Which::Anno117,
        ids: &Default::default(),
        options: &Default::default(),
        id: "Test",
        folder: file.parent().ok_or("missing parent")?,
    };
    let result = ops::make(&mut tree, file, &around);
    if !result.problems.is_empty() {
        if result.problems.len() == 1
            && result.problems[0].contains("nothing is at")
            && result.made == 0
        {
            return Ok(false);
        }
        return Err(format!("{:?}", result.problems).into());
    }
    let s = std::str::from_utf8(input)?;
    if s.matches(replaced).count() != 1 || body == replaced {
        return Err(format!("expected unique edit {replaced}").into());
    }
    let expected = Tree::read(s.replacen(replaced, body, 1).into_bytes())?;
    if result.made != 1
        || result.unmet != 0
        || simulate::tokens(&tree) != simulate::tokens(&expected)
    {
        return Err("unexpected tree".into());
    }
    Ok(true)
}
pub(super) fn metadata(
    out: &Path,
    path: &str,
    layer: &str,
    a: Vec<u8>,
    b: Vec<u8>,
    rows: &mut fs::File,
) -> Result<()> {
    // Metadata only. No media, banks or sound engine calls.
    let align = |bytes: &[u8]| -> Result<String> {
        let tree = Tree::read(bytes.to_vec())?;
        Ok(value(&tree, TOP, "PlatformInfo/DefaultAlign"))
    };
    let case = format!("metadata-{layer}");
    let before = align(&a)?;
    let after = align(&b)?;
    if before.is_empty() || after.is_empty() {
        return Err("missing alignment metadata".into());
    }
    let old = format!("<DefaultAlign>{before}</DefaultAlign>");
    let new = format!("<DefaultAlign>{after}</DefaultAlign>");
    let body = "<DefaultAlign>32</DefaultAlign>";
    let file = patch(out, &case, path, "/PlatformInfo/DefaultAlign", body)?;
    if !applied(&a, &file, &old, body)? || !applied(&b, &file, &new, body)? {
        return Err("metadata effect missing".into());
    }
    writeln!(
        rows,
        "{case}\tpass\tpass\tunchanged\t{} to {} bytes, identical={}",
        a.len(),
        b.len(),
        a == b
    )?;
    let guard = |raw: Vec<u8>| -> Result<String> {
        let tree = Tree::read(raw)?;
        let key = value(&tree, TOP, "PlatformInfo/FileHash");
        if key.is_empty() || !key.bytes().all(|c| c.is_ascii_hexdigit() || b"-{}".contains(&c)) {
            return Err("unsupported metadata guard".into());
        }
        Ok(format!("/PlatformInfo[FileHash='{key}']/DefaultAlign"))
    };
    let former = guard(a.clone())?;
    let latest = guard(b.clone())?;
    if former != latest {
        let guarded = patch(out, &format!("guard-{layer}/before"), path, &former, body)?;
        let preview = patch(out, &format!("guard-{layer}/after"), path, &latest, body)?;
        if !applied(&a, &guarded, &old, body)?
            || applied(&b, &guarded, &new, body)?
            || !applied(&b, &preview, &new, body)?
        {
            return Err("version guard check failed".into());
        }
        writeln!(
            rows,
            "guard-{layer}\tpass\tno match\tverified\tversion guard, request confirmation"
        )?;
    }
    Ok(())
}
pub(super) fn cfg_control(
    out: &Path,
    path: &str,
    layer: &str,
    a: Vec<u8>,
    b: Vec<u8>,
    rows: &mut fs::File,
) -> Result<bool> {
    let scalar = |bytes: &[u8]| -> Option<String> {
        let tree = Tree::read(bytes.to_vec()).ok()?;
        let radius = value(&tree, TOP, "Config/Radius");
        let tag = format!("<Radius>{radius}</Radius>");
        if radius.parse::<f64>().is_err()
            || std::str::from_utf8(bytes).ok()?.matches(&tag).count() != 1
        {
            return None;
        }
        Some(tag)
    };
    let (Some(old), Some(new)) = (scalar(&a), scalar(&b)) else { return Ok(false) };
    if check(path).is_err() {
        return Ok(false);
    }
    let case = format!("cfg-{layer}");
    let body = "<Radius>3.125</Radius>";
    if old == body || new == body {
        return Ok(false);
    }
    let file = patch(out, &case, path, "/Config/Radius", body)?;
    if !applied(&a, &file, &old, body)? || !applied(&b, &file, &new, body)? {
        return Err("CFG control failed".into());
    }
    writeln!(rows, "{case}\tpass\tpass\tunchanged\t{} to {} bytes, whole CFG", a.len(), b.len())?;
    Ok(true)
}
fn model(bytes: &[u8], path: &str) -> Result<(String, String, Vec<u8>)> {
    let (folder, _) = path.rsplit_once('/').ok_or("missing CFG parent")?;
    let prefix = format!("{folder}/");
    let tree = cfg::Node::read(std::str::from_utf8(bytes)?);
    let main = tree.child("config").ok_or("missing CFG")?;
    let mut projected = String::from("<Models>");
    for n in main.entries("models", "MODEL") {
        let (link, name) = (n.value("filename"), n.value("name"));
        if link.contains(['<', '>', '&']) || name.contains(['<', '>', '&', '\'', '"']) {
            return Err("unsafe model key".into());
        }
        projected.push_str(&format!("<Config><ConfigType>MODEL</ConfigType><FileName>{link}</FileName><Name>{name}</Name></Config>"));
    }
    projected.push_str("</Models>");
    let mut matches = main
        .entries("models", "MODEL")
        .map(|n| (n.value("filename").to_string(), n.value("name").to_string()))
        .filter(|p| p.0.ends_with(".fbx") && p.0.starts_with(&prefix));
    let item = matches.next().ok_or("missing named model")?;
    if matches.next().is_some() {
        return Err("multiple models".into());
    }
    check(&item.0)?;
    Ok((item.0, item.1, projected.into_bytes()))
}
fn stats(bytes: &[u8]) -> Result<(usize, usize, usize)> {
    let model = rdm::read(bytes, false).map_err(|e| e.to_string())?;
    let vertices = model.meshes.iter().map(|m| m.positions.len()).sum::<usize>();
    let indices = model.meshes.iter().map(|m| m.indices.len()).sum::<usize>();
    if vertices == 0 || indices == 0 || indices % 3 != 0 {
        return Err("invalid geometry".into());
    }
    Ok((model.meshes.len(), vertices, indices / 3))
}
impl Pair {
    pub fn from(src: &Path, dst: &Path, id: i64) -> Result<Self> {
        let a = Snapshot::load(src)?;
        let b = Snapshot::load(dst)?;
        let old = variation(&a, id)?;
        let new = variation(&b, id)?;
        let x = &a.records[&id];
        let y = &b.records[&id];
        if x.template.is_empty()
            || x.name.is_empty()
            || x.template != y.template
            || x.name != y.name
            || x.base != y.base
            || old == new
            || !old.ends_with(".cfg")
            || !new.ends_with(".cfg")
        {
            return Err("expected a stable identity with one changed CFG".into());
        }
        Ok(Self { old, new, id, source: a.raw(id)?, target: b.raw(id)?, name: x.name.clone() })
    }
    pub fn test(
        &self,
        game: &Game,
        before: &Index,
        after: &Index,
        out: &Path,
        rows: &mut fs::File,
    ) -> Result<()> {
        let (x, y) = (&self.old, &self.new);
        let a = game.archives();
        let i = *before.get(x).ok_or("no source CFG")?;
        let j = *after.get(y).ok_or("no new CFG")?;
        if game.pick(x).is_some()
            || before.contains_key(y)
            || game.archive_of(y) != Some(&a[j.0].name)
        {
            return Err("unexpected current or prior CFG".into());
        }
        let old = read(a, i)?;
        let new = read(a, j)?;
        let (from, name, old_proj) = model(&old, x)?;
        let (to, now, new_proj) = model(&new, y)?;
        if name != now || name.is_empty() || from == to {
            return Err("ambiguous model identity".into());
        }
        let old_rdm =
            cfg::resolved(x, &from).strip_suffix(".fbx").ok_or("source extension")?.to_owned()
                + ".rdm";
        let new_rdm = game.pick(&cfg::resolved(y, &to)).ok_or("no target model")?;
        if game.pick(&from).is_some()
            || after.contains_key(&old_rdm)
            || before.contains_key(&new_rdm)
        {
            return Err("unexpected model visibility".into());
        }
        let pre = *before.get(&old_rdm).ok_or("no source RDM")?;
        let post = *after.get(&new_rdm).ok_or("no target RDM")?;
        let old_mesh = read(a, pre)?;
        let new_mesh = read(a, post)?;
        if new_mesh != game.bytes(&new_rdm)? {
            return Err("current model changed again".into());
        }
        let mut evidence = fs::File::create(out.join("move.tsv"))?;
        writeln!(
            evidence,
            "guid\told_archive\tnew_archive\told_path\tnew_path\told_bytes\tnew_bytes\tequal\told_geometry\tnew_geometry"
        )?;
        let head = format!("{}\t{}\t{}", self.id, a[i.0].name, a[j.0].name);
        writeln!(evidence, "{head}\t{x}\t{y}\t{}\t{}\t{}\t-\t-", old.len(), new.len(), old == new)?;
        let head = format!("{}\t{}\t{}", self.id, a[pre.0].name, a[post.0].name);
        writeln!(
            evidence,
            "{head}\t{old_rdm}\t{new_rdm}\t{}\t{}\t{}\t{:?}\t{:?}",
            old_mesh.len(),
            new_mesh.len(),
            old_mesh == new_mesh,
            stats(&old_mesh)?,
            stats(&new_mesh)?
        )?;
        let body = "<Name>My custom monument</Name>";
        let from_tag = format!("<Name>{name}</Name>");
        let selector = |link: &str| format!("//Config[FileName='{link}']/Name");
        let file = patch(out, "model/before", x, &selector(&from), body)?;
        let candidate = patch(out, "model/after", y, &selector(&to), body)?;
        let parsing =
            |raw: &[u8]| Tree::read(raw.to_vec()).map(|_| "ok".to_string()).unwrap_or_else(|e| e);
        writeln!(
            rows,
            "raw-cfg\t{}\t{}\twithheld\tFull CFG needs dialect-specific handling",
            parsing(&old),
            parsing(&new)
        )?;
        if !applied(&old_proj, &file, &from_tag, body)?
            || applied(&new_proj, &file, &from_tag, body)?
            || !applied(&new_proj, &candidate, &from_tag, body)?
        {
            return Err("unexpected selector behavior".into());
        }
        writeln!(
            rows,
            "model-projection\tpass\tno destination\tprojected only\tfolder move alone still fails old FileName selector"
        )?;
        let anchor = migration::root(self.id);
        let selector = |path: &str| {
            format!(
                "{anchor}[Values/Object/Variations/Item/Filename='{path}']/Values/Standard/Name"
            )
        };
        let assets = "data/base/config/export/assets.xml";
        let before_file = patch(out, "asset/before", assets, &selector(x), body)?;
        let after_file = patch(out, "asset/after", assets, &selector(y), body)?;
        let renamed = format!("<Name>{}</Name>", self.name);
        if !applied(&self.source, &before_file, &renamed, body)?
            || applied(&self.target, &before_file, &renamed, body)?
            || !applied(&self.target, &after_file, &renamed, body)?
        {
            return Err("unexpected asset guard effect".into());
        }
        writeln!(
            rows,
            "asset-guard\tpass\tno match\tverified\tconfirm same-GUID intent before changing path predicate"
        )?;
        let control =
            patch(out, "working", assets, &format!("{anchor}/Values/Standard/Name"), body)?;
        if !applied(&self.source, &control, &renamed, body)?
            || !applied(&self.target, &control, &renamed, body)?
        {
            return Err("unaffected variant failed".into());
        }
        writeln!(rows, "working\tpass\tpass\tunchanged\tstable GUID control")?;
        let literal = format!("<FileName>{from}</FileName>");
        let current = format!("<FileName>{to}</FileName>");
        let stale = patch(
            out,
            "stale-reference",
            y,
            &format!("//Config[Name='{name}']/FileName"),
            &literal,
        )?;
        if !applied(&new_proj, &stale, &current, &literal)? {
            return Err("missing stale reference".into());
        }
        writeln!(
            rows,
            "stale-reference\treference resolved\tmissing model\twithheld\tProjected XML applies but introduces an unresolved dependency"
        )?;
        Ok(())
    }
}

#[test]
fn rejects_external_paths_and_ambiguous_local_models() {
    for path in ["../data/example.cfg", "data/x/../b.cfg", "data//b.cfg", "data/c:\\b.cfg"] {
        assert!(check(path).is_err())
    }
    let item = "<Config><ConfigType>MODEL</ConfigType><Name>test</Name><FileName>data/test/a.fbx</FileName></Config>";
    let xml = format!("<Config><Models>{item}{item}</Models></Config>");
    assert!(model(xml.as_bytes(), "data/test/example.cfg").is_err());
}
