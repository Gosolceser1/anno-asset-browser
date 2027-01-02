//! Narrow grammar: one top-level ModOp per line, simple literal Path, no indirections.
use super::*;
use anno_files::patch::tree::{TOP, Tree};
use std::ops::Range;

/// Cross-check the attribute's physical range against the parsed node at the same line.
/// A nested Path, comment or lookalike attribute cannot be the source of a replacement.
pub fn paths(xml: &str) -> Result<Vec<Range<usize>>> {
    let tree = Tree::read(xml.as_bytes().to_vec())?;
    let top = tree.child(TOP, b"ModOps").ok_or("expected ModOps")?;
    if tree.below(TOP).count() != 1 {
        return Err("multiple roots".into());
    }
    let lines = xml.split_inclusive('\n').collect::<Vec<_>>();
    let mut last = 0;
    let mut spans = Vec::new();
    for node in tree.below(top) {
        if tree.name(node) != b"ModOp" {
            return Err("unsupported operation group".into());
        }
        let line = tree.line(node);
        if line <= last {
            return Err("expected one operation per line".into());
        }
        last = line;
        let prefix = lines[..line - 1].iter().map(|s| s.len()).sum::<usize>();
        let raw = lines[line - 1];
        let mut tail = raw.trim_start().strip_prefix("<ModOp ").ok_or("unsupported start")?;
        let mut seen = false;
        loop {
            tail = tail.trim_start();
            if tail.starts_with('>') || tail.starts_with("/>") {
                break;
            }
            let (name, rest) = tail.split_once('=').ok_or("unsupported attribute")?;
            let rest = rest.trim_start();
            let quote =
                rest.chars().next().filter(|c| matches!(c, '\'' | '"')).ok_or("missing quotes")?;
            let (value, next) = rest[1..].split_once(quote).ok_or("multiline attribute")?;
            if name.trim_end() == "Path" {
                if seen || tree.attribute(node, "Path").as_deref() != Some(value) {
                    return Err("ambiguous path".into());
                }
                let start = prefix + raw.len() - rest.len() + 1;
                spans.push(start..start + value.len());
                seen = true;
            }
            tail = next;
        }
        if !seen {
            return Err("no explicit path".into());
        }
    }
    Ok(spans)
}

pub fn rewrite(xml: &str, spans: &[Range<usize>], old: &str, new: &str) -> Result<Option<String>> {
    let mut hit = None;
    for span in spans {
        let Some(suffix) = xml[span.clone()].strip_prefix(old) else { continue };
        if !matches!(suffix, "" | "/Values/Standard" | "/Values/Standard/IconFilename" | "/..") {
            continue;
        }
        if hit.replace(span.start).is_some() {
            return Ok(None);
        }
    }
    let Some(start) = hit else { return Ok(None) };
    let mut after = String::from(xml);
    after.replace_range(start..start + old.len(), new);
    if xml[..start] != after[..start]
        || xml[start + old.len()..] != after[start + new.len()..]
        || paths(&after)?.len() != spans.len()
    {
        return Err("unverified edit".into());
    }
    Ok(Some(after))
}

#[test]
fn only_the_top_level_path_changes() -> Result<()> {
    let xml = "<ModOps>\r\n<!-- Path=\"old\" -->\r\n  <ModOp Type='add' Path=\"old\"><Value Path=\"old\"> Path=\"old\"</Value></ModOp>\r\n  <ModOp Path=\"older\" Type='remove'/>\r\n</ModOps>";
    let spans = paths(xml)?;
    assert_eq!(
        rewrite(xml, &spans, "old", "new")?,
        Some(xml.replacen("add' Path=\"old", "add' Path=\"new", 1))
    );
    assert_eq!(rewrite(xml, &spans, "ol", "new")?, None);
    assert!(paths(&xml.replace(" Path=\"older\"", " Path=\"older\" Path=\"foo\"")).is_err());
    Ok(())
}
