//! The page with the lines of replaced text files that changed: `write_content_diffs` of app/anno_rda_extract.py.
use std::fmt::Write;
use std::sync::atomic::{AtomicBool, Ordering};

use anno_files::game::Game;
use anno_files::inspect::changes::{Changes, Replaced, version};
use anno_files::inspect::unified::{lines, unified};

use super::ending;
use super::words::{filled, plain, thousands};

const FILES: usize = 40; // with the most bytes
const LINES: usize = 200; // of each
/// Bytes; larger ones are not compared line by line, here and by `versions`.
pub const LARGEST: u64 = 2_000_000;
const TRIED: usize = 4096; // bytes, to see whether it is text
pub const TEXTS: [&str; 16] = [
    "xml", "json", "txt", "ini", "cfg", "csv", "yaml", "yml", "lua", "py", "md", "html", "js",
    "css", "tsv", "log",
];

/// How many replaced files there are, how many of them are on the page, and which are not.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Texts {
    pub all: usize,
    pub shown: usize,
    pub binary: usize,
    pub large: usize,
}

/// Whether a file begins as a text does.
pub fn is_text(own: &[u8]) -> bool {
    let begin = &own[..own.len().min(TRIED)];
    let is_read = match std::str::from_utf8(begin) {
        Ok(_) => true,
        // The cut may go through a letter of several bytes.
        Err(why) => begin.len() < own.len() && why.error_len().is_none(),
    };
    is_read && !begin.contains(&0)
}

fn block(own: &Replaced, archives: [&str; 2], mut diff: Vec<String>) -> String {
    let is_cut = diff.len() > LINES;
    diff.truncate(LINES);
    let count = |sign: &str, head: &str| {
        let is_one = |own: &&String| own.starts_with(sign) && !own.starts_with(head);
        thousands(diff.iter().filter(is_one).count() as u64)
    };
    let (added, removed) = (count("+", "+++"), count("-", "---"));
    let mut page = format!(
        "<details><summary>{} <span class='meta'>{} → {} · {} → {} B · <span class='plus'>+{added}</span> \
         <span class='minus'>−{removed}</span></span></summary><pre>",
        plain(&own.name),
        plain(archives[0]),
        plain(archives[1]),
        thousands(own.old),
        thousands(own.new),
    );
    for line in &diff {
        let line = line.replace("\r\n", "\n").replace('\n', "");
        let kind = match line.as_bytes() {
            [b'+', b'+', b'+', ..] | [b'-', b'-', b'-', ..] => "hdr",
            [b'@', b'@', ..] => "hunk",
            [b'+', ..] => "add",
            [b'-', ..] => "del",
            _ => "ctx",
        };
        let line = if line.is_empty() { " ".into() } else { plain(&line) };
        let _ = write!(page, "<span class='dl {kind}'>{line}</span>");
    }
    page += "</pre>";
    if is_cut {
        page += "<div class='cut'>… diff truncated (--diff-lines)</div>";
    }
    page + "</details>"
}

/// The page about the files that the archive *step* replaced; *problems*: those that cannot be read.
pub fn page(
    game: &Game,
    own: &Changes,
    step: usize,
    stop: &AtomicBool,
    problems: &mut Vec<String>,
) -> (String, Texts) {
    let mut files: Vec<&Replaced> = own.steps[step].replaced.iter().collect();
    files.sort_by_key(|own| std::cmp::Reverse(own.old));
    let mut told = Texts { all: files.len(), ..Texts::default() };
    let mut blocks = Vec::new();
    for file in files {
        if told.shown >= FILES || stop.load(Ordering::Relaxed) {
            break;
        }
        if file.old > LARGEST || file.new > LARGEST {
            told.large += 1;
            continue;
        }
        let (old, new) = match (version(game, own, file.before), version(game, own, file.now)) {
            (Ok(old), Ok(new)) => (old, new),
            (Err(why), _) | (_, Err(why)) => {
                problems.push(format!("could not read {} for a diff: {why}", file.name));
                continue;
            }
        };
        if !TEXTS.contains(&&*ending(&file.name)) && !(is_text(&old) && is_text(&new)) {
            told.binary += 1;
            continue;
        }
        let archives = [file.before, file.now].map(|own_at| own.steps[own_at.0].name.as_str());
        let (old, new) = (String::from_utf8_lossy(&old), String::from_utf8_lossy(&new));
        let diff = unified(&lines(&old), &lines(&new), archives, 2);
        if !diff.is_empty() {
            told.shown += 1;
            blocks.push(block(file, archives, diff));
        }
    }
    let blocks = match blocks.is_empty() {
        true => "<div class='sub'>no text differences found</div>".into(),
        false => blocks.join("\n"),
    };
    let numbers = [told.all, told.shown, told.binary, told.large].map(|own| thousands(own as u64));
    let page = filled(
        include_str!("texts.html"),
        &[
            ("detected", &numbers[0]),
            ("diffed", &numbers[1]),
            ("binary", &numbers[2]),
            ("big", &numbers[3]),
            ("blocks", &blocks),
        ],
    );
    (page, told)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_is_told_line_by_line() {
        assert!(is_text(b"") && is_text("ä".as_bytes()) && !is_text(b"a\0") && !is_text(&[0xFF]));
        let own =
            Replaced { name: "a<b.xml".into(), before: (0, 0), now: (1, 0), old: 5, new: 1205 };
        let diff =
            ["--- one\n", "+++ two\n", "@@ -1 +1 @@\n", "-<a>\r\n", "+<b>\r\n"].map(String::from);
        let page = block(&own, ["one", "two"], diff.to_vec());
        assert!(
            page.contains("a&lt;b.xml")
                && page.contains("5 → 1,205 B")
                && page.contains("+1</span>")
        );
        assert!(page.contains(
            "<span class='dl del'>-&lt;a&gt;</span><span class='dl add'>+&lt;b&gt;</span>"
        ));
        assert!(!page.contains("truncated"));
    }
}
