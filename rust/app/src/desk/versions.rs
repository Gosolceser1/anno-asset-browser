//! The versions that the archives have of one file, saved or compared: `stat --save` and `--diff`
//! of app/anno_rda_extract.py.
use std::path::Path;

use anno_export::patched::is_text;
use anno_files::extract::versions::{Version, save, versions};
use anno_files::inspect::sha1;
use anno_files::inspect::unified::{lines, unified};

use super::list::thousands;
use crate::shelf::Shelf;

const LINES: usize = 160; // of the differences of two versions
const LARGEST: usize = 2_000_000; // bytes; larger ones are not compared line by line
const AROUND: usize = 2; // equal lines by each change
const SIGNS: usize = 12; // of a checksum

/// Writes each version below *to*, and says where.
pub(super) fn saves(shelf: &Shelf, name: &str, to: &Path) -> Result<Vec<String>, String> {
    let all = versions(&shelf.game, name)?;
    let places = save(&shelf.game, &all, to)?;
    let line = |(own, place): (&Version, &String)| {
        format!("saved {} ({} bytes)", to.join(place).display(), thousands(own.2.len()))
    };
    Ok(all.iter().zip(&places).map(line).collect())
}

fn difference(old: &Version, new: &Version) -> Vec<String> {
    let bytes = |own: &Version| thousands(own.2.len());
    let mut all = vec![format!("{} -> {}  ({} -> {} bytes)", old.0, new.0, bytes(old), bytes(new))];
    if old.2 == new.2 {
        all.push("  the same".into());
        return all;
    }
    let is_plain = |own: &Version| own.2.len() <= LARGEST && is_text(&own.2);
    if !is_plain(old) || !is_plain(new) {
        let sum = |own: &Version| sha1(&own.2)[..SIGNS].to_string();
        all.push(format!("  no text, or too large: sha1 {} -> {}", sum(old), sum(new)));
        return all;
    }
    let texts = [old, new].map(|own| String::from_utf8_lossy(&own.2));
    let found = unified(&lines(&texts[0]), &lines(&texts[1]), [&old.0, &new.0], AROUND);
    all.extend(found.iter().take(LINES).map(|own| own.trim_end_matches(['\r', '\n']).into()));
    if found.len() > LINES {
        all.push(format!("  … {} more lines", thousands(found.len() - LINES)));
    }
    all
}

/// What each version changed of the one before it.
pub(super) fn compares(shelf: &Shelf, name: &str) -> Result<Vec<String>, String> {
    let all = versions(&shelf.game, name)?;
    if all.len() < 2 {
        return Ok(vec![format!("only {} has it: nothing to compare", all[0].0)]);
    }
    let mut lines = Vec::new();
    for pair in all.windows(2) {
        lines.extend(difference(&pair[0], &pair[1]));
        lines.push(String::new());
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_versions_differ_by_lines_or_by_sums() {
        let own = |archive: &str, bytes: &[u8]| (archive.into(), "a.txt".into(), bytes.to_vec());
        let said = difference(&own("a.rda", b"one\r\ntwo\r\n"), &own("b.rda", b"one\r\nsix\r\n"));
        assert!(said.contains(&"-two".into()) && said.contains(&"+six".into()), "{said:?}");
        let said = difference(&own("a.rda", b"\0a"), &own("b.rda", b"\0b"));
        assert!(said[1].contains("sha1"), "{said:?}");
        assert!(difference(&own("a", b"x"), &own("b", b"x"))[1].contains("the same"));
    }
}
