//! What each show of the program keeps: one object is opened and plays a show, then another object is opened that
//! plays none. What the program holds then is compared with what it held there before the show. Each show comes
//! several times one after the other: what the first one adds may be files that are kept on purpose, what the
//! later ones add is lost. From one time to the next the memory goes up and down by some 60 MB, so what counts is
//! the row `all`: the last time against the time before the first.
use std::fmt::Write;
use std::path::Path;
use std::time::Duration;

use crate::Asked;
use crate::leaks::{Watched, duration, repetitions, watch};
use crate::watched::{Sample, clock};

const DAY: f64 = 86_400.0; // seconds
/// The object with the show, and the one that is opened after it.
const USUAL: [&str; 2] = [
    "1800 data/graphics/buildings/production/heavy_06/heavy_06.cfg",
    "1800 data/graphics/buildings/residence/residence_tier02_01/residence_tier02_01.cfg",
];
/// Both are opened so often before the first show: what they need themselves is there then.
const BEFORE: usize = 3;
const RESTS: f64 = 3.0; // seconds that the object without a show is looked at
/// The same half second is looked at in each: the middle of the last samples before the next step.
const LAST: usize = 3;

fn opens(own: &str) -> Result<(&'static str, &str), String> {
    match own.split_once(' ') {
        Some(("117", file)) => Ok(("Pax Romana", file.trim())),
        Some(("1800", file)) => Ok(("Anno 1800", file.trim())),
        _ => Err(format!("{own}: 117 <file> or 1800 <file> is needed")),
    }
}

/// The steps for the program. A name is as the menu has it, "<show> @ <menu>".
fn tour(on: [&str; 2], names: &[&str], times: usize, stay: f64) -> Result<String, String> {
    if names.is_empty() {
        return Err("the list needs at least one show".into());
    }
    let [(game, own), (other_game, other)] = [opens(on[0])?, opens(on[1])?];
    if game != other_game {
        return Err("both objects must be of one game".into());
    }
    let mut found = format!("wait 1\ngame {game}\nwait 4\n");
    for _ in 0..BEFORE {
        _ = write!(found, "open {own}\nwait {RESTS}\nopen {other}\nwait {RESTS}\n");
    }
    for name in names.iter().flat_map(|own| std::iter::repeat_n(own, times)) {
        _ = write!(
            found,
            "open {own}\nwait 1\ndo {name}\nwait {stay}\nopen {other}\nwait {RESTS}\n"
        );
    }
    // Once more, so that the last level too is looked at just before the next object is asked for.
    _ = write!(found, "open {own}\nwait 1\n");
    Ok(found + "shut\n")
}

/// The seconds of the day at which something was opened, in their order.
fn opened(journal: &str) -> Vec<f64> {
    let (mut found, mut day, mut last) = (Vec::new(), 0.0, 0.0);
    for line in journal.lines() {
        let Some((at, rest)) = line.split_once(' ') else { continue };
        let Some(at) = clock(at) else { continue };
        if at + day < last - DAY / 2.0 {
            day += DAY;
        }
        last = at + day;
        // Not the lines about its own window, which name that text too: "line:  -> Opening …".
        let said = rest.split_once(' ').map(|own| own.1.trim_start());
        if said.is_some_and(|own| own.starts_with("Opening ")) {
            found.push(last);
        }
    }
    found
}

fn holds(own: &Sample) -> [f64; 4] {
    [own.private, own.card, own.handles, own.threads]
}

/// What it held at the end of that time: of each kind the middle one of the last samples.
fn level(samples: &[Sample], from: f64, until: f64) -> Option<[f64; 4]> {
    let mine: Vec<_> = samples.iter().filter(|own| (from..until).contains(&own.at)).collect();
    let last = &mine[mine.len().checked_sub(LAST)?..];
    Some([0, 1, 2, 3].map(|kind| {
        let mut all: Vec<f64> = last.iter().map(|own| holds(own)[kind]).collect();
        all.sort_by(f64::total_cmp);
        all[LAST / 2]
    }))
}

/// What is held more than *before*.
fn row(name: &str, time: &str, most: &str, before: [f64; 4], after: [f64; 4]) -> String {
    let [memory, card, handles, threads] = [0, 1, 2, 3].map(|kind| after[kind] - before[kind]);
    format!(
        "{name:40} {time:>4} | {most:>7} | {memory:+9.1} | {card:+7.1} | {handles:+7.0} | {threads:+7.0}\n"
    )
}

/// The table: a row for each time that a show played, and one for all of them.
fn told(opened: &[f64], samples: &[Sample], names: &[&str], times: usize) -> (String, bool) {
    let mut text = String::from(
        "What is held when the other object is there, against the time before the show.\n\
         show                                     time | most MB | memory MB | card MB | handles | threads\n",
    );
    let end = |at: usize| opened.get(at).copied();
    let rest = |at: usize| level(samples, end(at)?, end(at + 1)?);
    let (mut before, mut is_whole) = (rest(2 * BEFORE - 1), true);
    let mut first = before;
    let played = names.iter().flat_map(|own| (1..=times).map(move |time| (own, time)));
    for (number, (name, time)) in played.enumerate() {
        let at = 2 * (BEFORE + number);
        let after = rest(at + 1);
        let name: String = name.chars().take(40).collect();
        if time == 1 {
            first = before;
        }
        let (Some(own), Some(last)) = (before, after) else {
            _ = writeln!(text, "{name:40} {time:4} | was not measured");
            (before, is_whole) = (after.or(before), false);
            continue;
        };
        let during = samples.iter().filter(|own| opened[at] <= own.at && own.at < opened[at + 1]);
        let most = during.map(|own| own.private).fold(0.0, f64::max);
        text += &row(&name, &time.to_string(), &format!("{most:.0}"), own, last);
        if let (true, Some(first)) = (time == times, first) {
            text += &row(&name, "all", "", first, last);
        }
        before = after;
    }
    (text, is_whole)
}

pub fn run(asked: &Asked) -> Result<bool, String> {
    let [exe, folder, list] = &asked.words[..] else {
        return Err("shows needs the program, a new folder and a list of shows".into());
    };
    let times = repetitions(asked, "--times", 3)?;
    let stay = duration(asked, "--stay", 14.0)?;
    let longest = Duration::try_from_secs_f64(duration(asked, "--minutes", 14.0)? * 60.0)
        .map_err(|why| format!("--minutes: {why}"))?;
    let list = std::fs::read_to_string(list).map_err(|why| format!("{list}: {why}"))?;
    let lines = list.lines().map(str::trim);
    let names: Vec<&str> = lines.filter(|own| !own.is_empty() && !own.starts_with('#')).collect();
    let on = [("--on", USUAL[0]), ("--then", USUAL[1])];
    let on = on.map(|(name, usual)| asked.switch(name).unwrap_or(usual));
    let folder = Path::new(folder);
    let Watched { samples, journal, code } =
        watch(exe, folder, &tour(on, &names, times, stay)?, longest)?;
    let opened = opened(&journal);
    let (mut text, mut is_whole) = told(&opened, &samples, &names, times);
    let wanted = 2 * (BEFORE + names.len() * times) + 1;
    if opened.len() != wanted || !code.is_some_and(|own| own.success()) {
        _ = writeln!(text, "NOT WHOLE: {} of {wanted} objects, ended with {code:?}", opened.len());
        is_whole = false;
    }
    std::fs::write(folder.join("told.txt"), &text).map_err(|why| why.to_string())?;
    print!("{text}");
    Ok(is_whole)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warmup_alone_is_not_a_show_measurement() {
        assert!(tour(USUAL, &[], 3, 14.0).is_err());
        for value in ["0", "-1", "0.5", "NaN", "inf"] {
            let words = ["--times", value].into_iter().map(str::to_owned);
            let asked = Asked::of(words, &["--times"]).unwrap();
            assert!(repetitions(&asked, "--times", 3).is_err());
        }
    }

    #[test]
    fn each_show_comes_so_often_with_the_other_object_after_it() {
        let own = tour(["117 a.cfg", "117 b.cfg"], &["Fold @ Assemble"], 2, 9.0).unwrap();
        assert_eq!(own.matches("open a.cfg").count(), BEFORE + 2 + 1);
        assert!(own.contains("open a.cfg\nwait 1\ndo Fold @ Assemble\nwait 9\nopen b.cfg\n"));
        assert!(tour(["117 a.cfg", "1800 b.cfg"], &["Fold"], 1, 1.0).is_err());
    }

    #[test]
    fn what_the_journal_says_of_the_window_is_no_opening() {
        let journal = "16:32:08.500 INFO  Opening Heavy Weapons Factory…\n\
             16:32:10.406 INFO    line:  -> Opening Heavy Weapons Factory…\n\
             16:32:10.408 INFO    + [text] Opening Heavy Weapons Factory…\n\
             16:32:20.500 INFO  Opening Residence tier02 01…\n";
        let found = opened(journal);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!((found[1] - found[0] - 12.0).abs() < 1e-6, "{found:?}");
    }

    #[test]
    fn what_stays_after_the_show_is_told_and_not_what_it_takes_meanwhile() {
        // Ten seconds each; the show takes 500 MB, and 20 stay the first time.
        let opened: Vec<f64> = (0..11).map(|own| 10.0 * f64::from(own)).collect();
        let stays = |second: f64| match second {
            ..60.0 => 1000.0,
            60.0..70.0 | 80.0..90.0 => 1500.0,
            _ => 1020.0,
        };
        let samples = (0..400).map(|own| f64::from(own) / 4.0);
        let samples: Vec<_> =
            samples.map(|at| Sample { at, private: stays(at), ..Sample::default() }).collect();
        let (text, is_whole) = told(&opened, &samples, &["Fold"], 2);
        let rows: Vec<&str> = text.lines().skip(2).collect();
        assert!(is_whole && rows[0].contains("1500 |     +20.0"), "{text}");
        assert!(rows[1].contains("1500 |      +0.0"), "{text}");
        assert!(rows[2].contains(" all ") && rows[2].contains("+20.0"), "{text}");
        assert!(!told(&opened[..7], &samples, &["Fold"], 2).1);
    }
}
