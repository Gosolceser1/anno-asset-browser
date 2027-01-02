//! "Patched files…" and "Compare with index": what the archives of a game replace, as a page for the browser, and
//! whether the game's own list of files says the same as its archives (`overwrites` and `run_diff` of
//! app/anno_rda_gui.py; what they write on the page Output is that of app/anno_rda_extract.py).
use std::path::Path;

use anno_export::patched::{self, Written};
use anno_files::inspect::changes::Step;
use anno_files::inspect::{Beside, beside_list};

use super::fields::Field;
use super::job::{End, Works};
use super::list::thousands;
use super::report::{size, table};
use super::ruled::is_data;
use super::{State, is};
use crate::shelf::Shelf;
use crate::{dialog, journal, saved};

const BAR: f64 = 28.0;
const NAMED: usize = 20; // files of one kind
const LARGE: u64 = 15 << 20; // a page that takes the browser its time

fn bar(own: u64, peak: u64) -> String {
    if own == 0 {
        return String::new();
    }
    "#".repeat((BAR * own as f64 / peak as f64).round_ties_even().max(1.0) as usize)
}

/// What stands on the page, in short.
fn told(game: &str, own: &Written) -> Vec<String> {
    let steps = &own.changes.steps;
    let sum = |of: fn(&Step) -> u64| steps.iter().map(of).sum::<u64>();
    let many = |own: u64| thousands(own as usize);
    let peak = steps.iter().map(|own| own.replaced_bytes).max().unwrap_or(0);
    let row = |own: &Step| {
        let counts = [own.new, own.replaced.len(), own.gone.len()].map(thousands);
        let mut row = vec![own.name.clone()];
        row.extend(counts);
        row.extend([size(own.replaced_bytes), bar(own.replaced_bytes, peak)]);
        row
    };
    let rows: Vec<Vec<String>> = steps.iter().map(row).collect();
    let mut lines = vec![
        format!("what later archives replace - {game}"),
        format!(
            "  everything   ·   {} archives   ·   {} final files",
            steps.len(),
            thousands(own.changes.files)
        ),
        String::new(),
    ];
    let heads =
        ["archive", "new files", "replaced files", "deleted files", "replaced bytes", "share"];
    lines.extend(table(&heads, &[1, 2, 3, 4], &rows));
    lines.push(format!(
        "  {} replacement events, {} of earlier files replaced, {} deletions ({} removed)",
        many(sum(|own| own.replaced.len() as u64)),
        size(sum(|own| own.replaced_bytes)),
        many(sum(|own| own.gone.len() as u64)),
        size(sum(|own| own.gone_bytes)),
    ));
    lines.extend([String::new(), "  top folders by replaced bytes".into()]);
    let folders = own.changes.folders.iter();
    lines.extend(folders.map(|(name, bytes)| format!("    {:>12}  {name}", size(*bytes))));
    lines.extend([String::new(), "  most overwritten files".into()]);
    lines.extend(own.changes.most.iter().map(|own| {
        let (all, last) = (size(own.bytes), size(own.size));
        format!("    {:>3} versions  {all:>10} total  {last:>10} final  {}", own.versions, own.name)
    }));
    if let Some(step) = own.latest.map(|at| &steps[at]) {
        let (replaced, gone) = (thousands(step.replaced.len()), thousands(step.gone.len()));
        lines.push(String::new());
        lines.push(format!("  focus {}: {replaced} replaced, {gone} deleted", step.name));
        let mut files: Vec<_> = step.replaced.iter().collect();
        files.sort_by_key(|own| std::cmp::Reverse(own.old));
        lines.extend(files.into_iter().take(NAMED).map(|own| {
            let from = &steps[own.before.0].name;
            let (old, new) = (size(own.old), size(own.new));
            format!("    {old:>10} -> {new:<10} from {from:<24} {}", own.name)
        }));
    }
    let place = |own: &Path| own.display().to_string();
    let texts = thousands(own.texts.1.shown);
    let images = thousands(own.images.1.shown);
    lines.extend([
        String::new(),
        format!("  diffs   {}  ({texts} text files)", place(&own.texts.0)),
        String::new(),
        format!("  images  {}  ({images} thumbnails)", place(&own.images.0)),
        String::new(),
        format!("  report  {}  ({})", place(&own.page), size(own.bytes)),
    ]);
    if own.bytes > LARGE {
        lines.push("  note: everything is expanded; the browser takes its time with it".into());
    }
    lines.extend(own.problems.iter().map(|own| format!("  {own}")));
    lines
}

pub(super) fn report(shelf: &Shelf, place: &Path, works: &Works) -> Result<End, String> {
    let game = is(shelf.which());
    let goes = |own: anno_files::inspect::Progress| works.counts(own.done, own.all, "steps");
    let own = patched::report(&shelf.game, place, (game, &minutes()), &works.stop, goes)?;
    let Some(own) = own else {
        let lines = vec!["stopped; nothing was written".into()];
        return Ok(End { lines, is_stopped: true, ..End::default() });
    };
    Ok(End {
        lines: told(game, &own),
        has_problems: !own.problems.is_empty(),
        opens: Some(own.page),
        ..End::default()
    })
}

fn differences(game: &str, own: &Beside) -> Vec<String> {
    let mut lines = vec![
        format!("diff {game}   [everything]"),
        format!("  layered view {} paths", thousands(own.archives)),
        format!("  index view   {} paths", thousands(own.listed)),
        format!("  only in layered {}", thousands(own.only_archives.len())),
        format!("  only in index   {}", thousands(own.only_listed.len())),
        format!("  size differs    {}", thousands(own.sizes.len())),
    ];
    let sizes = own.sizes.iter().map(|(name, one, other)| {
        let [one, other] = [one, other].map(|own| thousands(*own as usize));
        format!("{name}  layered {one} B, index {other} B")
    });
    let sizes: Vec<String> = sizes.collect();
    let kinds = [
        ("only in layered", &own.only_archives),
        ("only in index", &own.only_listed),
        ("size differs", &sizes),
    ];
    for (what, all) in kinds.into_iter().filter(|own| !own.1.is_empty()) {
        lines.extend([String::new(), format!("  {what} (first {}):", all.len().min(NAMED))]);
        lines.extend(all.iter().take(NAMED).map(|own| format!("    {own}")));
    }
    lines
}

/// Whether the game's own list of files says the same as its archives.
pub(super) fn beside(shelf: &Shelf, works: &Works) -> Result<End, String> {
    works.cannot_stop();
    let own = beside_list(&shelf.game, |own| works.counts(own.done, own.all, "steps"))?;
    let lines = differences(is(shelf.which()), &own);
    Ok(End { lines, has_problems: !own.is_same(), ..End::default() })
}

/// What the patches did with the files that have *word* in their name, or with all. *patch*: only the archives
/// with that in their name. *page*: where it stands as a page too.
pub(super) fn by_name(
    shelf: &Shelf,
    (word, patch): (Option<&str>, Option<&str>),
    page: Option<&Path>,
    works: &Works,
) -> Result<End, String> {
    let game = is(shelf.which());
    let goes = |done: usize, all: usize| works.counts(done, all, "archives");
    let mut own = patched::named(&shelf.game, (word, patch), &works.stop, goes)?;
    if own.is_stopped {
        let lines = vec!["stopped; nothing was written".into()];
        return Ok(End { lines, is_stopped: true, ..End::default() });
    }
    let mut lines = vec![format!("{game}: what the patches changed")];
    lines.extend(own.lines());
    if let Some(to) = page {
        let text = for_sharing(&mut own, game, word, patch, is_data(to));
        std::fs::write(to, text).map_err(|why| format!("{}: {why}", to.display()))?;
        lines.extend([String::new(), format!("  page    {}", to.display())]);
    }
    let has_problems = !own.problems.is_empty();
    Ok(End { lines, has_problems, opens: page.map(Path::to_path_buf), ..End::default() })
}

/// A search may be a pasted local path. Keep the original for matching, but
/// leave it out of both the suggested filename and the report.
pub(super) fn shared_label(word: &str) -> &str {
    let path = word.trim().trim_matches(['"', '\'']).trim();
    let drive = path
        .as_bytes()
        .windows(3)
        .any(|s| s[0].is_ascii_alphabetic() && s[1] == b':' && matches!(s[2], b'/' | b'\\'));
    if drive
        || path.starts_with(['/', '\\'])
        || path.get(..5).is_some_and(|s| s.eq_ignore_ascii_case("file:"))
    {
        "local path omitted"
    } else {
        word
    }
}

fn for_sharing(
    own: &mut patched::Named,
    game: &str,
    word: Option<&str>,
    patch: Option<&str>,
    data: bool,
) -> String {
    // The normal page repeats the normalized query. The large page also
    // uses the original query and optional archive filter in its title.
    own.word = shared_label(&own.word).to_owned();
    if data {
        return own.data();
    }
    if !own.is_short {
        return own.page(game, &minutes());
    }
    let what = patch.map_or_else(|| "the patches".into(), |s| format!("\"{}\"", shared_label(s)));
    let about = word.map_or(String::new(), |s| format!(" of \"{}\"", shared_label(s)));
    let title = format!("{game}: all that {what} changed{about}");
    own.whole_page(&title, &minutes())
}

/// The time without its seconds.
fn minutes() -> String {
    let stamp = saved::stamp();
    stamp.rsplit_once(':').map_or(&*stamp, |own| own.0).into()
}

/// The word for all files.
pub(super) const ALL: &str = "all";

pub(super) fn one(word: &str) -> Option<&str> {
    (word != ALL).then_some(word)
}

/// What can be the name of a file.
fn as_name(word: &str) -> String {
    word.chars().map(|own| if own.is_alphanumeric() { own } else { '-' }).collect()
}

impl State {
    /// The word is that of the field "Find"; without one it is all files.
    pub(super) fn finds_patched(&self) {
        let word = self.entries.text(Field::FindFile).trim().to_string();
        let word = if word.is_empty() { ALL.to_string() } else { word };
        let Some(shelf) = self.ready() else { return };
        let number = is(shelf.which()).split([' ', ':']).nth(1).unwrap_or_default();
        let Some(folder) = journal::beside("reports") else {
            return self.say("There is no folder for reports".into());
        };
        let to = folder.join(format!("patched-{number}-{}.html", as_name(shared_label(&word))));
        self.extract.shows_files.set(false);
        let line = self.line_of("patched", &[&word, "--report", &to.display().to_string()]);
        self.starts("patched files by name", &line, None, move |works| {
            std::fs::create_dir_all(&folder).map_err(|own| own.to_string())?;
            by_name(&shelf, (one(&word), None), Some(&to), works)
        });
    }

    pub(super) fn reports_patched(&self) {
        let Some(shelf) = self.ready() else { return };
        let number = is(shelf.which()).split([' ', ':']).nth(1).unwrap_or_default();
        let folder = journal::beside("reports").unwrap_or_default();
        let _ = std::fs::create_dir_all(&folder); // without it the window begins somewhere else
        let usual = folder.join(format!("overwrites-{number}.html"));
        let title = "Save the overwrite report as";
        let Some(to) = dialog::save(self.window.get(), title, &usual, "HTML report", "html") else {
            return;
        };
        if self.shelves_hold(&to) {
            return self.say("Nothing is written into the folder of the game".into());
        }
        self.extract.shows_files.set(false);
        let line = self.line_of("overwrites", &[&to.display().to_string()]);
        self.starts("overwrite report", &line, None, move |works| report(&shelf, &to, works));
    }

    pub(super) fn compares_index(&self) {
        let Some(shelf) = self.ready() else { return };
        self.extract.shows_files.set(false);
        let line = self.line_of("index", &[]);
        self.starts("layered vs index diff", &line, None, move |works| beside(&shelf, works));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_patch_pages_omit_local_search_paths() {
        for game in ["Anno 1800", "Anno 117"] {
            for query in [
                r"X:\Users\ProbeIdentity\data",
                "x:/Users/ProbeIdentity/data",
                r"\\ProbeIdentity\share\file",
                "//ProbeIdentity/share/file",
                r"\\?\C:\ProbeIdentity",
                "  \"file:///ProbeIdentity\" ",
                "/home/ProbeIdentity",
            ] {
                assert_eq!(as_name(shared_label(query)), "local-path-omitted");
                for is_short in [true, false] {
                    let mut own = patched::Named {
                        word: query.trim().to_lowercase().replace('\\', "/"),
                        is_short,
                        ..Default::default()
                    };
                    for data in [false, true] {
                        let text = for_sharing(&mut own, game, Some(query), Some(query), data);
                        assert!(!text.to_lowercase().contains("probeidentity"));
                        assert!(data || text.contains("local path omitted"));
                    }
                }
            }
        }
    }

    #[test]
    fn shared_patch_pages_keep_relative_game_paths_and_escape_text() {
        for query in ["aqueduct", r"data\graphics\heavy_06", "data/base/<a>&b"] {
            assert_eq!(shared_label(query), query);
        }
        for is_short in [false, true] {
            let word = "data/base/<a>&b";
            let mut own = patched::Named { word: word.into(), is_short, ..Default::default() };
            let html = for_sharing(&mut own, "Anno 117", Some(word), None, false);
            assert!(html.contains("data/base/&lt;a&gt;&amp;b"));
            assert!(!html.contains(word));
        }
    }

    #[test]
    fn what_is_different_is_named() {
        let mut own = Beside { archives: 1200, listed: 1200, ..Beside::default() };
        assert_eq!(differences("Anno 1800", &own).len(), 6);
        own.sizes = vec![("data/a.cfg".into(), 1500, 2)];
        let lines = differences("Anno 1800", &own);
        let told = ["", "  size differs (first 1):", "    data/a.cfg  layered 1,500 B, index 2 B"];
        assert_eq!(lines[6..], told);
        assert_eq!([bar(0, 9).len(), bar(1, 900).len(), bar(9, 9).len()], [0, 1, 28]);
    }
}
