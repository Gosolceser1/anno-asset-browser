//! One line for each job in `logs/quietly.log` of the project: when it began to ask, which turn,
//! how long it waited and
//! worked, how it ended, and what it was. What is ended from outside together with this program
//! leaves none.
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// SYSTEMTIME: year, month, day of the week, day, hour, minute, second, thousandths.
type Now = [u16; 8];

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetLocalTime(now: *mut Now);
    fn FileTimeToSystemTime(own: *const u64, found: *mut Now) -> i32;
}

const LONGEST: usize = 300; // letters of a command
const MOST: u64 = 1 << 20; // bytes; then the file begins anew, and the last one is kept

/// What is told of a job.
pub struct Line {
    pub asked: String,
    pub turn: &'static str,
    pub waited: Duration,
    pub worked: Duration,
    pub ended: String,
    /// What else there was to say: held back, half of the cores.
    pub notes: Vec<String>,
    /// The most memory it had, in GB, and the seconds that the processor worked for it.
    pub used: Option<(f64, u64)>,
    pub command: Vec<OsString>,
}

impl Line {
    fn text(&self, folder: &str) -> String {
        let command = in_a_line(&self.command);
        let notes = if self.notes.is_empty() {
            String::new()
        } else {
            format!(" ({})", self.notes.join(", "))
        };
        let (waited, worked) = (self.waited.as_secs(), self.worked.as_secs());
        let used = self.used.map_or(String::new(), |(gb, seconds)| {
            format!(", {gb:.1} GB, {seconds} s of the processor")
        });
        format!(
            "{} | {} | waited {waited} s | worked {worked} s{used} | {}{notes} | {folder} | {command}\n",
            self.asked, self.turn, self.ended
        )
    }

    /// Nothing stops because of it: a log that cannot be written is left out.
    pub fn writes(&self) {
        let Some(file) = beside("quietly.log") else { return };
        let folder = std::env::current_dir().map_or(String::new(), |own| own.display().to_string());
        _ = adds(&file, &self.text(&folder));
    }
}

/// The words of a command, as many as there is room for.
pub fn in_a_line(command: &[OsString]) -> String {
    let words: Vec<_> = command.iter().map(|own| own.to_string_lossy()).collect();
    words.join(" ").replace(['\r', '\n'], " ").chars().take(LONGEST).collect()
}

/// A file in logs/ of the project, from tools/dev/quietly.exe.
pub fn beside(name: &str) -> Option<PathBuf> {
    let own = std::env::current_exe().ok()?;
    let folder = own.ancestors().nth(3)?.join("logs");
    folder.is_dir().then(|| folder.join(name))
}

fn adds(file: &Path, line: &str) -> std::io::Result<()> {
    if std::fs::metadata(file).is_ok_and(|own| own.len() > MOST) {
        std::fs::rename(file, file.with_extension("log.1"))?;
    }
    // Written at once, so that two jobs that end together do not mix their lines.
    std::fs::OpenOptions::new().create(true).append(true).open(file)?.write_all(line.as_bytes())
}

/// The time on the user's clock.
pub fn now() -> String {
    let mut now = Now::default();
    // SAFETY: Windows writes these eight numbers.
    unsafe { GetLocalTime(&mut now) };
    in_words(now)
}

/// The same for a FILETIME that is on the user's clock.
pub fn clock(own: u64) -> String {
    let mut found = Now::default();
    // SAFETY: Windows reads one number and writes these eight.
    unsafe { FileTimeToSystemTime(&own, &mut found) };
    in_words(found)
}

fn in_words(own: Now) -> String {
    let [year, month, _, day, hour, minute, second, _] = own;
    format!("{year}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_job_is_one_line_and_the_file_does_not_grow_for_ever() {
        let own = Line {
            asked: "2026-12-27 21:00:00".into(),
            turn: "build",
            waited: Duration::from_secs(3),
            worked: Duration::from_secs(70),
            ended: "0".into(),
            notes: vec!["half of the cores".into()],
            used: Some((2.14, 9)),
            command: ["bash", "-c", "a\nb"].map(OsString::from).to_vec(),
        };
        let line = "2026-12-27 21:00:00 | build | waited 3 s | worked 70 s, 2.1 GB, 9 s of the processor | 0 (half of the cores) | here | bash -c a b\n";
        assert_eq!(own.text("here"), line);
        let folder = std::env::temp_dir().join(format!("quietly_{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let file = folder.join("quietly.log");
        std::fs::write(&file, vec![b'x'; MOST as usize + 1]).unwrap();
        adds(&file, line).unwrap();
        adds(&file, line).unwrap();
        let (now, before) = (std::fs::read_to_string(&file), folder.join("quietly.log.1").exists());
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!((now.unwrap(), before), (line.repeat(2), true));
    }

    #[test]
    fn the_clock_has_nineteen_letters() {
        assert_eq!(now().len(), 19);
        assert_eq!(clock(0), "1601-01-01 00:00:00");
    }
}
