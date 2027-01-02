//! App diagnostics and reports (system_health_check and report of app/debug_tools.py):
//! how the parts of the program stand, and a file with all that is needed to find a fault.
use std::fmt::Write;

use crate::blender::TOOLS;

use super::does::Page;
use super::fields::Field;
use super::list::thousands;
use super::{State, has_model, is, windows};
use crate::card::CARD;
use crate::journal;
use crate::titles::Group;

const LAST_LINES: usize = 300; // of the log
const LAST_PROBLEMS: usize = 40;
const MATERIALS: usize = 200;
const LACKS: usize = 100; // lines of what is missing of the object, as in the Python report
/// So long the window waits for them; a larger object has the rest in its Debug report.
const LONGEST: std::time::Duration = std::time::Duration::from_secs(3);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Status {
    Good,
    Doubtful,
    Bad,
}

struct Row {
    part: String,
    status: Status,
    detail: String,
}

fn row(part: impl Into<String>, status: Status, detail: impl Into<String>) -> Row {
    Row { part: part.into(), status, detail: detail.into() }
}

/// "5/7 OK, 1 warning(s), 1 error(s)"
fn summary(rows: &[Row]) -> String {
    let many = |status| rows.iter().filter(|own| own.status == status).count();
    let (good, all) = (many(Status::Good), rows.len());
    let (doubtful, bad) = (many(Status::Doubtful), many(Status::Bad));
    format!("{good}/{all} OK, {doubtful} warning(s), {bad} error(s)")
}

fn lines(rows: &[Row]) -> Vec<String> {
    let line = |own: &Row| {
        let sign = match own.status {
            Status::Good => "OK",
            Status::Doubtful => "WARN",
            Status::Bad => "FAIL",
        };
        format!("  [{sign}] {}: {}", own.part, own.detail)
    };
    rows.iter().map(line).collect()
}

/// Each material of the object on show with all that is known of it, for somebody who has only
/// the report (the material rows of `report` in app/debug_tools.py).
fn made_of(all: &[Group]) -> Vec<String> {
    let rows = || all.iter().flat_map(|own| own.rows.iter().map(move |row| (own, row)));
    let many = rows().count();
    let triangles = all.iter().map(Group::triangles).sum();
    let mut lines = vec![format!(
        "{} files, {} materials, {} triangles",
        thousands(all.len()),
        thousands(many),
        thousands(triangles)
    )];
    lines.extend(rows().take(MATERIALS).map(|(group, row)| {
        // The first of them are in the line already.
        let known = ["Index", "Triangles", "Material", "Model file"];
        let more = row.facts.iter().filter(|own| !known.contains(&own.0));
        let more: Vec<_> = more.map(|(label, value)| format!("{label}: {value}")).collect();
        let (path, own) = (&group.path, thousands(row.triangles));
        let more = more.join(" · ");
        format!("  {path} · {} {}, {own} triangles · {more}", row.number, row.name)
    }));
    if many > MATERIALS {
        lines.push(format!("  … {} more", thousands(many - MATERIALS)));
    }
    lines
}

/// How many files are in that folder and below it, and how many bytes.
fn weighs(folder: &std::path::Path) -> (usize, u64) {
    let mut found = (0, 0);
    for own in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        match own.metadata() {
            Ok(about) if about.is_dir() => {
                let below = weighs(&own.path());
                found = (found.0 + below.0, found.1 + below.1);
            }
            Ok(about) => found = (found.0 + 1, found.1 + about.len()),
            Err(_) => {}
        }
    }
    found
}

/// The head of the report: of which version, when, on which Windows, and where extracted files go.
fn head(stamp: &str, windows: &str, output: &str) -> String {
    let output = if output.trim().is_empty() { "not chosen" } else { output.trim() };
    let title = super::WINDOW_TITLE;
    format!("{title} diagnostics, {stamp}\n\n{windows}\noutput: {output}\n")
}

impl State {
    /// How many pictures the object on show had and what they cost (`_gpu_stats` in
    /// app/mesh_viewer.py, "GPU setup/draw stats" in `report` of app/debug_tools.py).
    fn pictures(&self) -> Row {
        let object = self.object.borrow();
        let is_shown = object.as_ref().is_some_and(|own| own.is_shown && has_model(&own.file));
        match crate::speed::drawn() {
            _ if !is_shown => row("Pictures", Status::Good, "no 3D object is on show"),
            None => row("Pictures", Status::Doubtful, "none of the object on show yet"),
            Some((pictures, last, mean)) => {
                let pictures = thousands(pictures);
                let detail = format!(
                    "{pictures} of the object on show; the app worked {last} for the last \
                     one, {mean} on average"
                );
                row("Pictures", Status::Good, detail)
            }
        }
    }

    fn health(&self) -> Vec<Row> {
        let mut rows = Vec::new();
        let program = std::env::current_exe().unwrap_or_default();
        rows.push(row("Program", Status::Good, program.display().to_string()));
        rows.push(match CARD.get() {
            Some(own) => row("3D view", Status::Good, own),
            None => row("3D view", Status::Bad, "the graphics card has not answered"),
        });
        rows.push(self.pictures());
        rows.push(match journal::place(journal::Log::Everything) {
            Some(own) => row("Log", Status::Good, own.display().to_string()),
            None => row("Log", Status::Doubtful, "it cannot be written"),
        });
        let programs = self.programs();
        for (tool, &(name, ..)) in TOOLS.iter().enumerate() {
            rows.push(match &programs.places[tool] {
                Some(own) if own.is_file() => row(name, Status::Good, own.display().to_string()),
                Some(own) => row(name, Status::Bad, format!("missing: {}", own.display())),
                // Nothing is wrong without it: only what goes to Blender uses it.
                None => row(name, Status::Good, "not found; only what goes to Blender needs it"),
            });
        }
        let installs = self.installs.borrow();
        if installs.is_empty() {
            rows.push(row(
                "Games",
                Status::Bad,
                "No games found. Use Games and tools > Choose game folder…",
            ));
        }
        for (which, folder) in installs.iter() {
            let folder = folder.display();
            let Some(own) = self.shelf_of(*which) else {
                let detail = format!("{folder}, not read yet (choose it to read it)");
                rows.push(row(is(*which), Status::Good, detail));
                continue;
            };
            let files = own.game.names().count();
            let archives = own.game.archive_names().count();
            let things = own.catalogue.things.len();
            let detail = format!(
                "{folder}, {} files in {archives} archives, {} things in its assets",
                thousands(files),
                thousands(things)
            );
            let is_whole = files > 0 && things > 0;
            let status = if is_whole { Status::Good } else { Status::Bad };
            rows.push(row(is(*which), status, detail));
        }
        if let Some(own) = &*self.object.borrow() {
            let summary = &self.plays.borrow().summary;
            rows.push(if !own.why.is_empty() {
                row(own.file.as_str(), Status::Bad, own.why.as_str())
            } else if !own.is_shown {
                row(own.file.as_str(), Status::Good, "not shown in 3D")
            } else if summary.contains("PARTIAL") || summary.contains("missing") {
                row(own.file.as_str(), Status::Doubtful, summary.as_str())
            } else {
                row(own.file.as_str(), Status::Good, summary.as_str())
            });
        }
        let status = self.sounds.status();
        let has_failed =
            ["No sound:", "The sound output failed"].iter().any(|own| status.starts_with(own));
        rows.push(row("Sound", if has_failed { Status::Doubtful } else { Status::Good }, status));
        rows
    }

    /// The answer is on the page Output, below what a job has told there: it can still run.
    pub(super) fn tests_itself(&self) {
        let rows = self.health();
        let sum = summary(&rows);
        journal::notes(&format!("test of the app: {sum}"));
        let mut told = vec![format!("\n=== App diagnostics: {sum} ===")];
        told.extend(lines(&rows));
        told.push("To verify archives, use Tools > Game files > Verify.".into());
        self.extract.shows_files.set(false);
        self.entries.adds(Field::Messages, &told.join("\n"));
        self.stays_on_page();
        self.page.set(Page::Output);
        self.say(format!("App diagnostics: {sum}"));
        self.lay_out();
    }

    /// What is missing of the object on show, and what is wrong with what moves: the first lines
    /// of its Debug report (the rows of parts and of what is unresolved in `report` of
    /// app/debug_tools.py).
    fn lacks(&self) -> Vec<String> {
        let Some(own) = self.object.borrow().clone() else { return Vec::new() };
        let Some(shelf) = self.shelf_of(own.which) else { return Vec::new() };
        if !own.is_shown || !own.file.to_lowercase().ends_with(".cfg") {
            return Vec::new();
        }
        let works = super::job::Works::alone();
        let stop = works.stop.clone();
        std::thread::spawn(move || {
            std::thread::sleep(LONGEST);
            stop.store(true, std::sync::atomic::Ordering::Relaxed);
        });
        let picked = self.plays.borrow().picks.sequence;
        let mut lines = match super::asked::object(&shelf, &works, &own.file, picked) {
            Ok(own) => own.lines,
            Err(why) => vec![format!("it cannot be told: {why}")],
        };
        let all = lines.len();
        lines.truncate(LACKS);
        if all > LACKS {
            lines.push(format!(
                "… {} more lines: Asset > Inspect > Asset diagnostics",
                thousands(all - LACKS)
            ));
        }
        if works.is_stopped() {
            let seconds = LONGEST.as_secs();
            lines.push(format!(
                "… analysis exceeded {seconds} s (Asset > Inspect > Asset diagnostics)"
            ));
        }
        lines
    }

    pub(super) fn writes_report(&self) {
        let rows = self.health();
        let output = self.entries.text(Field::SaveTo);
        let mut text = head(&crate::saved::stamp(), &windows::version(), &output);
        let _ = writeln!(text, "test of the app: {}", summary(&rows));
        lines(&rows).iter().for_each(|own| text += &format!("{own}\n"));
        let inside = self.inside();
        let _ = writeln!(text, "\nwindow: {}x{}", inside.right, inside.bottom);
        let _ = writeln!(text, "page: {:?}", self.page.get());
        let _ = writeln!(text, "last message: {}", self.says.borrow());
        let _ = writeln!(text, "chosen to see: {:?}", self.now.get().wishes);
        let _ = writeln!(text, "chosen to play: {:?}", self.plays.borrow().picks);
        let job = self.jobs.name().unwrap_or_else(|| "none".into());
        let _ = writeln!(text, "running job: {job}");
        let _ = writeln!(text, "rows shown: {}", self.list.counted());
        if let Some(folder) = super::caches::folder() {
            let (files, bytes) = weighs(&folder);
            let (files, bytes) = (thousands(files), thousands(bytes as usize));
            let _ = writeln!(text, "cache: {}, {files} files, {bytes} bytes", folder.display());
        }
        let lacks = self.lacks();
        if !lacks.is_empty() {
            text += "\nwhat is missing of the object on show:\n";
            lacks.iter().for_each(|own| text += &format!("  {own}\n"));
        }
        if self.object.borrow().as_ref().is_some_and(|own| own.is_shown) {
            text += "\nwhat the object on show is made of:\n";
            for own in made_of(&self.plays.borrow().parts) {
                text += &format!("{own}\n");
            }
        }
        text += "\nwhat is in the window:\n";
        for own in self.parts.borrow().iter().filter(|own| !own.text.is_empty()) {
            let place = own.place;
            let _ = writeln!(
                text,
                "  {},{} {}x{} {:?} {}",
                place.left,
                place.top,
                place.right - place.left,
                place.bottom - place.top,
                own.does,
                own.text
            );
        }
        let last = |what, many| {
            let own = journal::place(what).and_then(|own| std::fs::read(own).ok());
            let own = String::from_utf8_lossy(&own.unwrap_or_default()).into_owned();
            let from = own.lines().count().saturating_sub(many);
            own.lines().skip(from).fold(String::new(), |all, own| all + own + "\n")
        };
        text += "\nthe last lines of the log:\n";
        text += &last(journal::Log::Everything, LAST_LINES);
        text += "\nthe problems, and how often each of them came:\n";
        for own in super::grouped::grouped(&last(journal::Log::Problems, usize::MAX)) {
            text += &format!("{own}\n");
        }
        text += "\nthe last problems:\n";
        text += &last(journal::Log::Problems, LAST_PROBLEMS);
        match journal::reports(&text) {
            Ok(file) => {
                self.entries.adds(Field::Messages, &format!("report: {}", file.display()));
                self.say(format!("Report saved: {}", file.display()));
                // The line at the bottom keeps it, with a button that shows the file.
                self.saved("Report saved", &file);
            }
            Err(why) => self.say(format!("The report cannot be written: {why}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_tells_windows_and_the_folder_of_the_output() {
        let own = head("now", "Windows 11 (10.0.26300)", "D:/out");
        assert!(own.ends_with("\n\nWindows 11 (10.0.26300)\noutput: D:/out\n"), "{own}");
        assert!(head("now", "", " ").ends_with("output: not chosen\n"));
    }

    #[test]
    fn each_material_has_a_line_of_its_own() {
        let row = crate::titles::Row {
            number: 3,
            name: "wall".into(),
            triangles: 1200,
            facts: vec![("Index", "3".into()), ("Alpha", "MASK".into())],
            ..Default::default()
        };
        let own = Group { path: "a/b.rdm".into(), rows: vec![row; 201], ..Group::default() };
        let lines = made_of(&[own]);
        assert_eq!(lines[1], "  a/b.rdm · 3 wall, 1,200 triangles · Alpha: MASK");
        assert_eq!((lines.len(), lines[201].as_str()), (202, "  … 1 more"));
    }

    #[test]
    fn a_folder_is_weighed_with_all_below_it() {
        let folder = std::env::temp_dir().join(format!("anno-weighs-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("below")).unwrap();
        std::fs::write(folder.join("a.list"), [0; 10]).unwrap();
        std::fs::write(folder.join("below").join("b.glb"), [0; 5]).unwrap();
        let found = weighs(&folder);
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(found, (2, 15));
        assert_eq!(weighs(&folder), (0, 0)); // one that is not there weighs nothing
    }

    #[test]
    fn rows_are_counted_by_how_they_stand() {
        let rows =
            [row("a", Status::Good, "x"), row("b", Status::Bad, "y"), row("c", Status::Good, "")];
        assert_eq!(summary(&rows), "2/3 OK, 0 warning(s), 1 error(s)");
        assert_eq!(lines(&rows)[1], "  [FAIL] b: y");
    }
}
