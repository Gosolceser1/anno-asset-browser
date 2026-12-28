//! Where our own notes and our own code say a word.
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::word::Word;

const LONGEST: usize = 190; // letters of a line that are shown
const BEFORE: usize = 70; // of these before the word

pub struct Line {
    pub file: String,
    pub number: usize,
    pub text: String,
}

/// All files below *folder* with one of the *endings*, without the folders that are *left_out*.
fn files(folder: &Path, endings: &[&str], left_out: &[&str], found: &mut Vec<PathBuf>) {
    let Ok(all) = std::fs::read_dir(folder) else { return };
    for path in all.flatten().map(|own| own.path()) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if path.is_dir() {
            if !left_out.contains(&&*name) {
                files(&path, endings, left_out, found);
            }
        } else if endings.iter().any(|end| name.ends_with(end)) {
            found.push(path);
        }
    }
}

/// The part of a long line around the word at *at*.
fn cut(line: &str, at: usize) -> String {
    let letters: Vec<char> = line.trim().chars().collect();
    if letters.len() <= LONGEST {
        return letters.into_iter().collect();
    }
    let at = line.get(..at).map_or(0, |before| before.trim_start().chars().count());
    let from = at.saturating_sub(BEFORE).min(letters.len() - LONGEST);
    let own: String = letters[from..from + LONGEST].iter().collect();
    let end = if from + LONGEST < letters.len() { "..." } else { "" };
    format!("{}{own}{end}", if from > 0 { "..." } else { "" })
}

/// All files below *folder* with one of the *endings*; what was written last comes first.
pub fn newest(folder: &Path, endings: &[&str], left_out: &[&str]) -> Vec<PathBuf> {
    let mut all = Vec::new();
    files(folder, endings, left_out, &mut all);
    let written = |path: &PathBuf| {
        std::fs::metadata(path).and_then(|own| own.modified()).unwrap_or(SystemTime::UNIX_EPOCH)
    };
    all.sort_by_cached_key(|path| (std::cmp::Reverse(written(path)), path.clone()));
    all
}

/// The lines below *folder* that say the *word*; what was written last comes first.
pub fn lines(folder: &Path, endings: &[&str], left_out: &[&str], word: &Word) -> Vec<Line> {
    let mut found = Vec::new();
    for path in newest(folder, endings, left_out) {
        let Ok(bytes) = std::fs::read(&path) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        let file = path.strip_prefix(folder).unwrap_or(&path).to_string_lossy().replace('\\', "/");
        for (index, line) in text.lines().enumerate() {
            if let Some(at) = word.in_line(line) {
                found.push(Line { file: file.clone(), number: index + 1, text: cut(line, at) });
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::cut;

    #[test]
    fn a_long_line_is_cut_around_the_word() {
        let line = format!("  {} HERE {}", "a ".repeat(200), "b ".repeat(200));
        let own = cut(&line, line.find("HERE").unwrap());
        assert!(own.starts_with("...") && own.ends_with("...") && own.contains("HERE"));
        assert_eq!(own.chars().count(), 196);
        assert_eq!(cut("  short ", 2), "short");
    }
}
