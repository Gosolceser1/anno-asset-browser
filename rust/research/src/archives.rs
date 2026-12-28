//! The searches in the archives, as the command line asks for them.
use std::fmt::Write as _;
use std::path::{Component, Path};

use anno_files::archive::{Live, live, open_all, with_bytes};

use crate::census::{Census, TEXT};

fn save(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)
            .map_err(|error| format!("{}: {error}", folder.display()))?;
    }
    std::fs::write(path, bytes).map_err(|error| format!("{}: {error}", path.display()))
}

/// Writes every entry of the archives in *folder*, also deleted and replaced ones, to *out*.
pub fn index(folder: &Path, out: &Path) -> Result<String, String> {
    let mut table = String::from("archive\tflags\tname\toffset\tcomp\tuncomp\n");
    let mut told = String::new();
    let mut total = 0;
    for archive in open_all(folder)? {
        for one in &archive.entries {
            let _ = writeln!(
                table,
                "{}\t{}\t{}\t{}\t{}\t{}",
                archive.name, one.flags, one.name, one.offset, one.stored, one.size
            );
        }
        total += archive.entries.len();
        let _ = writeln!(told, "{}: {} entries", archive.name, archive.entries.len());
    }
    save(out, table.as_bytes())?;
    let _ = writeln!(told, "total {total} entries -> {}", out.display());
    Ok(told)
}

/// Tells the files that the game sees whose names hold one of the *parts*, at most *limit* of
/// them, and writes all of them below *out*.
pub fn files(
    folder: &Path,
    parts: &[String],
    out: Option<&Path>,
    limit: usize,
) -> Result<String, String> {
    let parts: Vec<String> = parts.iter().map(|part| part.to_lowercase()).collect();
    let archives = open_all(folder)?;
    let found = live(&archives, |name| parts.iter().any(|part| name.contains(part)));
    let mut told = String::new();
    for one in found.iter().take(limit) {
        let _ =
            writeln!(told, "{}  {}  {} bytes", one.entry.name, one.archive.name, one.entry.size);
    }
    let _ = writeln!(told, "{} files", found.len());
    let Some(out) = out else { return Ok(told) };
    let saved = with_bytes(&found, |one, bytes| {
        let inside = Path::new(&one.entry.name);
        // A name that leaves the folder is none of the games'.
        if !inside.components().all(|part| matches!(part, Component::Normal(_))) {
            return Err(format!("{}: not a place below a folder", one.entry.name));
        }
        save(&out.join(inside), bytes)
    });
    let (good, bad): (Vec<_>, Vec<_>) =
        saved.into_iter().map(Result::flatten).partition(Result::is_ok);
    let _ = writeln!(told, "{} written below {}", good.len(), out.display());
    if bad.is_empty() { Ok(told) } else { Err(problems(bad)) }
}

fn problems<T>(bad: impl IntoIterator<Item = Result<T, String>>) -> String {
    bad.into_iter().filter_map(Result::err).collect::<Vec<_>>().join("\n")
}

/// Counts the tags of all text files that the game sees; the table goes to *out*.
pub fn census(folder: &Path, out: &Path) -> Result<String, String> {
    let archives = open_all(folder)?;
    let found = live(&archives, |name| TEXT.iter().any(|ending| name.ends_with(ending)));
    let mut all = Census::default();
    let mut unread = Vec::new();
    for one in with_bytes(&found, |one: &Live, bytes| Census::of(&one.entry.name, bytes)) {
        match one {
            Ok(one) => all.join(one),
            Err(problem) => unread.push(problem),
        }
    }
    all.tags.sort_by_key(|tag| std::cmp::Reverse(tag.files));
    let mut table =
        String::from("tag\tfiles\toccurrences\textensions\texample_file\texample_value\n");
    for tag in &all.tags {
        let endings: Vec<&str> = tag.endings.iter().map(String::as_str).collect();
        let (file, value) = &tag.example;
        let _ = writeln!(
            table,
            "{}\t{}\t{}\t{}\t{file}\t{}",
            tag.name,
            tag.files,
            tag.times,
            endings.join(","),
            value.replace(['\t', '\n'], " ")
        );
    }
    save(out, table.as_bytes())?;
    let mut told: String = unread.iter().map(|problem| format!("NOT READ {problem}\n")).collect();
    let _ = writeln!(
        told,
        "{} text files, {} not read, {} tags -> {}",
        found.len(),
        unread.len(),
        all.tags.len(),
        out.display()
    );
    Ok(told)
}
