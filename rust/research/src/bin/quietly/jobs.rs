//! What each job of the queue does now: one line in `logs/quietly.now/<number of its program>`. It
//! lasts as long as the program: Windows takes the file away when the program ends, however it
//! ends. Only a power cut leaves one behind; who looks next takes that away. The turns themselves are not in it (turns.rs), only the order of those who wait for a
//! place that draws, and what `quietly status` tells.
use std::cell::RefCell;
use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::os::windows::fs::{FileExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::told;

const FOLDER: &str = "quietly.now";
/// Each line has so many bytes, so that one write replaces it whole.
const LENGTH: usize = 2048;
const WRITES: u32 = 0x4000_0000 | 0x1_0000; // GENERIC_WRITE | DELETE
/// FILE_SHARE_READ | _WRITE. Not _DELETE: so nobody can take away the line of a job that lives.
const NOT_TAKEN_AWAY: u32 = 1 | 2;
const GOES_WITH_ME: u32 = 0x0400_0000; // FILE_FLAG_DELETE_ON_CLOSE
/// What a command counts as that the record does not know, in seconds: what such jobs took in the middle, counted over
/// 1,052 jobs that drew until 2026-12-31.
pub const UNKNOWN: u64 = 145;
/// So long somebody waits behind shorter ones; then it comes before all that asked later.
const BEHIND: Duration = Duration::from_mins(15);

pub const WAITS: &str = "waits";
/// It has its place to draw; what it waits for then is told when it is memory.
pub const HAS_PLACE: &str = "has its place, waits to begin";
pub const NO_MEMORY: &str = "waits for memory";
pub const WORKS: &str = "works";
pub const HELD: &str = "held back";

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// Of the program that waits with it, this one.
    pub number: u32,
    pub state: String,
    /// On the user's clock: when that state began.
    pub since: String,
    /// Thousandths of a second since 1970.
    pub asked: u64,
    /// Seconds that the same command took before.
    pub took: Option<u64>,
    /// Those that it waits for, or the one it has. Empty: it does not draw.
    pub places: Vec<usize>,
    pub turn: String,
    pub folder: String,
    pub command: String,
}

impl Entry {
    fn line(&self) -> String {
        let places: String = self.places.iter().map(usize::to_string).collect();
        let took = self.took.map_or(String::new(), |own| own.to_string());
        format!(
            "{} | {} | {} | {} | {took} | {places} | {} | {} | {}",
            self.number, self.state, self.since, self.asked, self.turn, self.folder, self.command
        )
    }

    fn read(line: &str) -> Option<Self> {
        let all: Vec<&str> = line.trim_end_matches([' ', '\n']).splitn(9, " | ").collect();
        let [number, state, since, asked, took, places, turn, folder, command] = all[..] else {
            return None;
        };
        Some(Self {
            number: number.parse().ok()?,
            state: state.into(),
            since: since.into(),
            asked: asked.parse().ok()?,
            took: took.parse().ok(),
            places: places.bytes().map(|own| usize::from(own.wrapping_sub(b'0'))).collect(),
            turn: turn.into(),
            folder: folder.into(),
            command: command.into(),
        })
    }

    pub fn is_in_line(&self) -> bool {
        self.state == WAITS && !self.places.is_empty()
    }

    /// Who asked first comes first of all that have waited too long; of the others the shortest.
    fn order(&self, now: u64) -> (bool, u64, u64, u32) {
        let is_late = self.is_late(now);
        let long = if is_late { 0 } else { self.took.unwrap_or(UNKNOWN) };
        (!is_late, long, self.asked, self.number)
    }

    pub fn is_late(&self, now: u64) -> bool {
        u128::from(now.saturating_sub(self.asked)) >= BEHIND.as_millis()
    }

    /// Whose it is: the name of the worktree without its last part.
    pub fn who(&self) -> String {
        let mut parts = self.folder.split(['/', '\\']).skip_while(|own| *own != "worktrees");
        let own = parts.nth(1).unwrap_or("main folder");
        own.rsplit_once('-').map_or(own, |own| own.0).into()
    }
}

/// Of *all* who wait, in their order at the time *now*.
pub fn in_order(mut all: Vec<Entry>, now: u64) -> Vec<Entry> {
    all.retain(Entry::is_in_line);
    all.sort_by_key(|own| own.order(now));
    all
}

/// Whether the one with that *number* is the first of *all* who wait for this *place*. One whose
/// line is not there waits for nobody.
fn is_first(all: Vec<Entry>, number: u32, place: usize, now: u64) -> bool {
    if all.iter().all(|own| own.number != number) {
        return true;
    }
    let mut line = in_order(all, now).into_iter().filter(|own| own.places.contains(&place));
    line.next().is_none_or(|own| own.number == number)
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |own| own.as_millis() as u64)
}

fn folder() -> Option<PathBuf> {
    told::beside(FOLDER)
}

/// All jobs that wait or work now.
pub fn all() -> Vec<Entry> {
    folder().map_or(Vec::new(), |own| all_in(&own))
}

fn all_in(folder: &Path) -> Vec<Entry> {
    let Ok(files) = folder.read_dir() else { return Vec::new() };
    let text = |own: std::fs::DirEntry| {
        // Windows refuses this while the job lives: what goes was left behind, and would keep its place for ever.
        if std::fs::remove_file(own.path()).is_ok() {
            return None;
        }
        std::fs::read_to_string(own.path()).ok()
    };
    files.flatten().filter_map(text).filter_map(|own| Entry::read(&own)).collect()
}

/// The line of this program.
pub struct Note {
    /// None: it cannot be written; nothing stops because of it.
    file: Option<File>,
    own: RefCell<Entry>,
}

impl Note {
    pub fn new(turn: &str, places: &[usize], took: Option<u64>, command: &[OsString]) -> Self {
        let here = std::env::current_dir().map_or(String::new(), |own| own.display().to_string());
        let own = Entry {
            number: std::process::id(),
            state: WAITS.into(),
            since: told::now(),
            asked: now(),
            took,
            places: places.to_vec(),
            turn: turn.into(),
            folder: here,
            command: told::in_a_line(command),
        };
        Self::at(folder().as_deref(), own)
    }

    fn at(folder: Option<&Path>, own: Entry) -> Self {
        let file = folder.and_then(|folder| {
            std::fs::create_dir_all(folder).ok()?;
            let mut how = OpenOptions::new();
            how.write(true).create(true).access_mode(WRITES).share_mode(NOT_TAKEN_AWAY);
            how.custom_flags(GOES_WITH_ME).open(folder.join(own.number.to_string())).ok()
        });
        let own = Self { file, own: RefCell::new(own) };
        own.writes();
        own
    }

    fn writes(&self) {
        let Some(file) = &self.file else { return };
        let line = format!("{:<LENGTH$}", self.own.borrow().line());
        _ = file.seek_write(line.as_bytes(), 0);
    }

    pub fn is(&self, state: &str) {
        if self.own.borrow().state == state {
            return;
        }
        {
            let mut own = self.own.borrow_mut();
            (own.state, own.since) = (state.into(), told::now());
        }
        self.writes();
    }

    /// It has that place from now on.
    pub fn has(&self, place: usize) {
        self.own.borrow_mut().places = vec![place];
        self.is(HAS_PLACE);
    }

    /// Whether nobody else should have this place before it.
    pub fn is_next(&self, place: usize) -> bool {
        is_first(all(), self.own.borrow().number, place, now())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: u64 = 60_000;

    fn one(number: u32, asked: u64, took: Option<u64>, places: &[usize]) -> Entry {
        Entry {
            number,
            state: WAITS.into(),
            since: "2026-12-31 20:00:00".into(),
            asked: asked * MINUTE,
            took,
            places: places.to_vec(),
            turn: "picture".into(),
            folder: "C:\\x\\.claude\\worktrees\\shows-d87e4a\\rust".into(),
            command: "bash a.sh | b".into(),
        }
    }

    #[test]
    fn a_line_is_read_as_it_was_written() {
        for own in [one(7, 3, Some(12), &[0, 1]), one(8, 3, None, &[])] {
            assert_eq!(Entry::read(&format!("{:<LENGTH$}", own.line())), Some(own));
        }
        assert_eq!(Entry::read("half a | line"), None);
        assert_eq!(one(7, 3, None, &[]).who(), "shows");
    }

    #[test]
    fn the_shortest_goes_first_but_nobody_waits_behind_shorter_ones_for_ever() {
        let all = || {
            let mut works = one(1, 0, Some(1), &[0]);
            works.state = WORKS.into();
            vec![
                works,
                one(2, 10, Some(300), &[0, 1]),
                one(3, 12, None, &[0, 1]),
                one(4, 13, Some(20), &[0, 1]),
                one(5, 13, Some(5), &[1]),
            ]
        };
        let order = |now: u64| {
            in_order(all(), now * MINUTE).iter().map(|own| own.number).collect::<Vec<_>>()
        };
        assert_eq!(order(14), [5, 4, 3, 2]);
        assert_eq!(order(25), [2, 5, 4, 3], "the first has waited 15 minutes");
        assert_eq!(order(40), [2, 3, 4, 5], "all have");
        assert!(is_first(all(), 4, 0, 14 * MINUTE), "the shorter one does not want this place");
        assert!(!is_first(all(), 4, 1, 14 * MINUTE));
        assert!(is_first(all(), 9, 1, 14 * MINUTE), "one without a line waits for nobody");
    }

    #[test]
    fn the_line_is_there_as_long_as_the_job() {
        let folder = std::env::temp_dir().join(format!("quietly_now_{}", std::process::id()));
        let note = Note::at(Some(&folder), one(7, 3, Some(12), &[0, 1]));
        assert!(all_in(&folder)[0].is_in_line());
        note.has(1);
        note.is(WORKS);
        let found = all_in(&folder);
        assert_eq!((found.len(), &*found[0].state, &*found[0].places), (1, WORKS, &[1][..]));
        let left_behind = folder.join("8");
        std::fs::write(&left_behind, one(8, 1, Some(1), &[0, 1]).line()).unwrap();
        assert_eq!(all_in(&folder), found, "the one that lives stays, the other one goes");
        assert!(!left_behind.exists() && folder.join("7").exists());
        drop(note);
        assert_eq!(all_in(&folder), []);
        std::fs::remove_dir(&folder).unwrap();
    }
}
