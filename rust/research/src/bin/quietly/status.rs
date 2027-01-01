//! What `quietly --help` and `quietly status` say. They start nothing and take no turn.
use crate::jobs::{self, Entry};
use crate::outside;

pub const HELP: &str = "\
quietly <kind of turn> <command and its words>     runs the command when it is its turn
  build            builds, tests, checks; four at once
  picture          the viewer without a window (--check); two draw at once, the shortest first
  unseen           a viewer whose window is on no screen (tours)
                   private APPDATA and LOCALAPPDATA in Temp unless scratch paths were set
  picture --long   and unseen --long: takes more than about five minutes; only the second place
  look             a window, a film or a measurement of speed; alone
quietly <command and its words>                    without a turn, on half of the cores
quietly status     who works, who waits and in which order, who takes the memory
quietly --help     this
quietly --version  the tools package version

Exit code: that of the command; 75: no turn, or ended for memory: ask again; 127: did not start.
What draws waits by the time that the same command took before; a new one counts as 145 s, and after
15 minutes it goes before all that asked later. Each job leaves a line in logs/quietly.log.";

const PLACES: [&str; 2] = ["first place", "second place"];

pub fn status(free: f64, held_below: f64) -> String {
    let memory = format!("{free:.1} GB are free; with less than {held_below} a job is held back");
    format!("{memory}\n{}\n{}\n", outside::told(), lines(jobs::all(), jobs::now()))
}

fn lines(mut all: Vec<Entry>, now: u64) -> String {
    all.sort_by_key(|own| own.asked);
    let mut found = Vec::new();
    for own in all.iter().filter(|own| own.state != jobs::WAITS) {
        let place = own.places.first().and_then(|own| PLACES.get(*own));
        let place = place.map_or(String::new(), |own| format!(", {own}"));
        found.push(format!("{}{place}: {}", own.state, said(own)));
    }
    for (at, own) in jobs::in_order(all.clone(), now).iter().enumerate() {
        let why = match own.took {
            _ if own.is_late(now) => {
                "has waited 15 minutes, so it goes before who asked later".into()
            }
            Some(own) => format!("took {own} s before"),
            None => format!("not known, counts as {} s", jobs::UNKNOWN),
        };
        found.push(format!("waits to draw, number {} ({why}): {}", at + 1, said(own)));
    }
    for own in all.iter().filter(|own| own.state == jobs::WAITS && !own.is_in_line()) {
        let before = own.took.map_or(String::new(), |own| format!(" (took {own} s before)"));
        found.push(format!("waits{before}: {}", said(own)));
    }
    if found.is_empty() { "nobody works or waits".into() } else { found.join("\n") }
}

fn said(own: &Entry) -> String {
    const LONGEST: usize = 90; // letters of a command
    let command: String = own.command.chars().take(LONGEST).collect();
    format!("{}, {}, since {}: {command}", own.who(), own.turn, own.since)
}

#[test]
fn each_job_has_its_line_and_those_that_draw_their_order() {
    let one = |number, state: &str, took, places: &[usize], turn: &str| Entry {
        number,
        state: state.into(),
        since: "2026-12-31 20:00:00".into(),
        asked: u64::from(number),
        took,
        places: places.to_vec(),
        turn: turn.into(),
        folder: "C:/p/.claude/worktrees/files-4f133f".into(),
        command: "a.sh".into(),
    };
    let all = vec![
        one(1, jobs::WAITS, None, &[0, 1], "picture"),
        one(2, jobs::WAITS, Some(9), &[0, 1], "picture"),
        one(3, jobs::WAITS, Some(70), &[], "build"),
        one(4, jobs::WORKS, None, &[1], "long"),
        one(5, jobs::HELD, None, &[], "build"),
    ];
    let found = lines(all, 1000);
    let begins: Vec<_> = found.lines().map(|own| own.split(": ").next().unwrap()).collect();
    let wanted = [
        "works, second place",
        "held back",
        "waits to draw, number 1 (took 9 s before)",
        "waits to draw, number 2 (not known, counts as 145 s)",
        "waits (took 70 s before)",
    ];
    assert_eq!(begins, wanted);
    assert!(found.contains("files, picture, since 2026-12-31 20:00:00: a.sh"));
    assert_eq!(lines(Vec::new(), 0), "nobody works or waits");
}
