//! What the program did, for who looks for a fault (app/debug_tools.py): `debug.log` has every
//! line, `problems.log` the warnings and errors, and `traces` one file for each object opened.
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::Instant;

use crate::saved::{clock, stamp};

const LARGEST: u64 = 4 << 20; // bytes; then a file begins anew
const MOST_LINES: usize = 20_000; // of one object
pub const LIMIT: &str = "bottleneck.txt";
pub const SLOW: &str = "slow_frames.txt";
const TRACES: usize = 40; // files that stay
const ERRORS: [&str; 5] = ["failed", "panicked", "cannot", "could not", "error:"];
const WARNINGS: [&str; 12] = [
    "not found",
    "not drawn",
    "unmapped",
    "unresolved",
    "missing",
    "unavailable",
    "skipped",
    "rejected",
    "warning",
    "omitted",
    "no guns",
    "do not hit",
];

/// One of the files that the menu Logs opens.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Log {
    Problems,
    Everything,
    LastObject,
    Objects,
}

/// The lines since an object was asked for.
struct Trace {
    title: String,
    name: String,
    begun: String,
    at: Instant,
    lines: Vec<String>,
}

struct Journal {
    folder: PathBuf,
    trace: Option<Trace>,
}

/// None: this is a check or a test, which would push out what the user's program wrote.
static JOURNAL: Mutex<Option<Journal>> = Mutex::new(None);

fn journal() -> MutexGuard<'static, Option<Journal>> {
    // It is also written in after a thread broke off with an error.
    JOURNAL.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `logs` of the project that the program lies in, else beside the settings.
fn folder() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?;
    let of_project = program.ancestors().find(|own| own.join("AGENTS.md").is_file());
    let own = of_project.map(Path::to_owned).or_else(|| {
        std::env::var_os("APPDATA").map(|own| PathBuf::from(own).join("anno-rda-extract"))
    });
    own.map(|own| own.join("logs"))
}

/// The folder *name* next to that of the logs.
pub fn beside(name: &str) -> Option<PathBuf> {
    folder().map(|own| own.with_file_name(name))
}

fn level(text: &str) -> &'static str {
    let low = text.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|own| low.contains(own));
    if has(&ERRORS) {
        "ERROR"
    } else if has(&WARNINGS) {
        "WARN"
    } else {
        "INFO"
    }
}

/// Add it to the end of that file; one that is too large makes room first.
fn adds(file: &Path, text: &str) -> std::io::Result<()> {
    if fs::metadata(file).is_ok_and(|own| own.len() > LARGEST) {
        let older = |own: usize| PathBuf::from(format!("{}.{own}", file.display()));
        let _ = fs::rename(older(1), older(2)); // there may be none
        fs::rename(file, older(1))?;
    }
    let mut own: File = OpenOptions::new().create(true).append(true).open(file)?;
    own.write_all(text.as_bytes()) // in one piece: the Python program may write there too
}

impl Journal {
    fn writes(&mut self, text: &str) {
        let level = level(text);
        let line = format!("{} {level:<5} {text}\n", clock());
        // A log that cannot be written must not stop the program.
        let _ = adds(&self.folder.join("debug.log"), &line);
        let of = self.trace.as_ref().map(|own| format!(" (asset {})", own.title));
        if level != "INFO" {
            let line = format!("{}{}\n", line.trim_end(), of.unwrap_or_default());
            let _ = adds(&self.folder.join("problems.log"), &line);
        }
        if let Some(own) = self.trace.as_mut().filter(|own| own.lines.len() < MOST_LINES) {
            own.lines.push(line);
        }
    }

    /// The file of the object asked for last, as far as it came.
    fn traces(&self) -> std::io::Result<()> {
        let Some(own) = self.trace.as_ref().filter(|own| !own.lines.is_empty()) else {
            return Ok(());
        };
        let folder = self.folder.join("traces");
        fs::create_dir_all(&folder)?;
        fs::write(folder.join(&own.name), told(own))?;
        let mut all = traces_in(&folder);
        all.truncate(all.len().saturating_sub(TRACES));
        all.iter().try_for_each(fs::remove_file)
    }
}

/// The files of objects in that folder, the newest last: their names begin with their time.
fn traces_in(folder: &Path) -> Vec<PathBuf> {
    let files = fs::read_dir(folder).into_iter().flatten().flatten().map(|own| own.path());
    let mut all: Vec<_> = files.filter(|own| own.extension() == Some("txt".as_ref())).collect();
    all.sort();
    all
}

/// The warnings and errors since the object on show was asked for, each once.
pub fn problems() -> Vec<String> {
    journal().as_ref().and_then(|own| own.trace.as_ref()).map(problems_of).unwrap_or_default()
}

fn problems_of(own: &Trace) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    // Before the text stand the time and the level (`Journal::writes`).
    for line in own.lines.iter().filter(|own| !own[13..].starts_with("INFO")) {
        let text = line[19..].trim();
        if !all.iter().any(|own| own == text) {
            all.push(text.into());
        }
    }
    all
}

fn told(own: &Trace) -> String {
    let is = |line: &&String, level: &str| line[13..].starts_with(level);
    let errors = own.lines.iter().filter(|own| is(own, "ERROR")).count();
    let problems: Vec<_> =
        own.lines.iter().filter(|own| is(own, "ERROR") || is(own, "WARN")).collect();
    let mut text = format!(
        "Asset   : {}\nStarted : {}\nDuration: {:.1} s\nResult  : {errors} error(s), {} warning(s), \
         {} line(s)\n\n== PROBLEMS {}\n",
        own.title,
        own.begun,
        own.at.elapsed().as_secs_f64(),
        problems.len() - errors,
        own.lines.len(),
        "=".repeat(60),
    );
    if problems.is_empty() {
        text += "(none)\n";
    }
    problems.iter().for_each(|own| text += own);
    text += &format!("\n== TIMELINE {}\n", "=".repeat(60));
    own.lines.iter().for_each(|own| text += own);
    text
}

/// The user started the program: from here on it is written down.
pub fn starts() {
    let Some(folder) = folder().filter(|own| fs::create_dir_all(own).is_ok()) else { return };
    // `desk::grouped::last_run` looks for this line.
    let begins = format!("=== {} the Rust program, process {} ===\n", stamp(), std::process::id());
    for own in ["debug.log", "problems.log"] {
        let _ = adds(&folder.join(own), &begins);
    }
    let log = folder.join("debug.log");
    *journal() = Some(Journal { folder, trace: None });
    let before = std::panic::take_hook();
    // A job on a thread of its own is caught and told in the window (`desk::job`). The thread
    // that began here has the window: when it stops, all stops, and the user is told why and
    // where the log is, as the Python program did.
    let first = std::thread::current().id();
    std::panic::set_hook(Box::new(move |own| {
        // Not `notes`: when the error came while this thread wrote into the log, it would wait
        // for itself for ever.
        let journal = match JOURNAL.try_lock() {
            Ok(journal) => Some(journal),
            Err(TryLockError::Poisoned(journal)) => Some(journal.into_inner()),
            Err(TryLockError::WouldBlock) => None,
        };
        if let Some(mut journal) = journal
            && let Some(journal) = journal.as_mut()
        {
            journal.writes(&own.to_string()); // "… panicked at file:line: why"
        }
        before(own);
        if std::thread::current().id() == first {
            let why = format!("The program stopped with an error.\n\n{own}\n\n");
            let text = format!("{why}The log: {}", log.display());
            // From a thread of its own: a box shown here would let the window answer in the
            // middle of what broke, break again, and Windows would end the program at once.
            let _ = std::thread::spawn(move || crate::window::warn(&text)).join();
        }
    }));
}

/// Write that down.
pub fn notes(text: &str) {
    if let Some(own) = journal().as_mut() {
        own.writes(text);
    }
}

/// Write it down, and tell it to who started the program from a console.
pub fn tells(text: &str) {
    eprintln!("{text}");
    notes(text);
}

/// From here on it is about that file.
pub fn begins(file: &str) {
    if let Some(own) = journal().as_mut() {
        let _ = own.traces();
        let short = file.rsplit('/').next().unwrap_or(file);
        let begun = stamp();
        let time: String = begun.chars().filter(|own| !"-:".contains(*own)).collect();
        own.trace = Some(Trace {
            title: file.into(),
            name: format!("{}-{short}.txt", time.replace(' ', "-")),
            begun,
            at: Instant::now(),
            lines: Vec::new(),
        });
        own.writes(&format!("opens {file}"));
    }
}

/// Write what is left, at the end of the program.
pub fn ends() {
    if let Some(own) = journal().as_ref() {
        let _ = own.traces();
    }
}

/// Write a report beside the logs; the oldest of too many go.
pub fn reports(text: &str) -> Result<PathBuf, String> {
    let journal = journal();
    let folder = &journal.as_ref().ok_or("there is no folder for logs")?.folder;
    let time: String = stamp().chars().filter(|own| !"-:".contains(*own)).collect();
    let file = folder.join(format!("diagnostics-{}.txt", time.replace(' ', "-")));
    fs::write(&file, text).map_err(|why| why.to_string())?;
    let is_report = |own: &PathBuf| {
        let name = own.file_name().unwrap_or_default().to_string_lossy();
        name.starts_with("diagnostics-")
    };
    let mut all: Vec<_> = traces_in(folder).into_iter().filter(is_report).collect();
    all.truncate(all.len().saturating_sub(TRACES));
    all.iter().for_each(|own| drop(fs::remove_file(own)));
    Ok(file)
}

/// Write that report over the one of before with that *name*, SLOW or LIMIT.
pub fn over(name: &str, text: &str) -> Result<PathBuf, String> {
    let journal = journal();
    let file = journal.as_ref().ok_or("there is no folder for logs")?.folder.join(name);
    fs::write(&file, text).map_err(|why| why.to_string())?;
    Ok(file)
}

/// Where that is; None: there is none yet.
pub fn place(what: Log) -> Option<PathBuf> {
    let journal = journal();
    let own = journal.as_ref()?;
    let traces = own.folder.join("traces");
    let found = match what {
        Log::Problems => own.folder.join("problems.log"),
        Log::Everything => own.folder.join("debug.log"),
        Log::Objects => {
            fs::create_dir_all(&traces).ok()?;
            traces
        }
        Log::LastObject => {
            own.traces().ok()?;
            traces_in(&traces).pop()?
        }
    };
    found.exists().then_some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_has_its_level_from_its_words() {
        assert_eq!(level("NOT FOUND: a texture"), "WARN");
        assert_eq!(level("x.cfg cannot be shown"), "ERROR");
        assert_eq!(level("590 of 590 parts drawn"), "INFO");
    }

    #[test]
    fn problems_of_an_object_come_first() {
        let line = |level: &str, text: &str| format!("12:00:00.000 {level:<5} {text}\n");
        let own = Trace {
            title: "a.cfg".into(),
            name: String::new(),
            begun: String::new(),
            at: Instant::now(),
            lines: vec![line("INFO", "opens"), line("WARN", "NOT FOUND: b")],
        };
        let twice = Trace {
            title: String::new(),
            name: String::new(),
            begun: String::new(),
            at: own.at,
            lines: [own.lines.clone(), own.lines.clone()].concat(),
        };
        assert_eq!(problems_of(&twice), ["NOT FOUND: b"]);
        let text = told(&own);
        assert!(text.contains("0 error(s), 1 warning(s), 2 line(s)"));
        assert_eq!(text.matches("NOT FOUND: b").count(), 2);
        assert_eq!(text.matches("opens").count(), 1);
    }

    #[test]
    fn a_file_that_is_too_large_begins_anew() {
        let folder = std::env::temp_dir().join(format!("anno-journal-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("own.log");
        fs::write(&file, vec![b'x'; LARGEST as usize + 1]).unwrap();
        adds(&file, "new\n").unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "new\n");
        assert!(folder.join("own.log.1").is_file());
        fs::remove_dir_all(&folder).unwrap();
    }
}
