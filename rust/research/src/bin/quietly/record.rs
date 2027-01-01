//! What `logs/quietly.log` (told.rs) says of a command that ran before.
use std::ffi::OsString;

use crate::told;

/// So many of its last runs count.
const LAST: usize = 5;

/// How many seconds the same command took in the same kind of turn: the middle one of its last runs
/// that ended well. None: it never did.
pub fn took(turn: &str, command: &[OsString]) -> Option<u64> {
    let text = ["quietly.log.1", "quietly.log"].iter().filter_map(|own| {
        let own = std::fs::read(told::beside(own)?).ok()?;
        Some(String::from_utf8_lossy(&own).into_owned())
    });
    middle(&text.collect::<String>(), turn, &told::in_a_line(command))
}

fn middle(text: &str, turn: &str, command: &str) -> Option<u64> {
    let worked = |line: &str| {
        let all: Vec<&str> = line.splitn(7, " | ").collect();
        let [_, own, _, worked, ended, _, what] = all[..] else { return None };
        let is_it = own == turn && what == command && ended.starts_with("exit code 0");
        let worked = worked.strip_prefix("worked ")?.split(' ').next()?;
        worked.parse().ok().filter(|_| is_it)
    };
    let mut found: Vec<u64> = text.lines().rev().filter_map(worked).take(LAST).collect();
    found.sort_unstable();
    found.get(found.len() / 2).copied()
}

#[test]
fn the_middle_of_the_last_runs_that_ended_well() {
    let line = |turn: &str, worked: u64, ended: &str, command: &str| {
        format!(
            "2026-12-31 20:00:00 | {turn} | waited 3 s | worked {worked} s, 2.1 GB, 9 s of the processor | {ended} | here | {command}\n"
        )
    };
    let mut text = line("picture", 900, "exit code 0", "a | b");
    for own in [10, 30, 20, 50, 40] {
        text += &line("picture", own, "exit code 0 (held back for memory)", "a | b");
    }
    text += &line("picture", 1, "exit code 1", "a | b");
    text += &line("build", 2, "exit code 0", "a | b");
    text += "half a line";
    assert_eq!(middle(&text, "picture", "a | b"), Some(30));
    assert_eq!(middle(&text, "picture", "a"), None);
}
