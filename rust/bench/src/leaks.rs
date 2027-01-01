//! Does the program keep what it should give back? It opens the same objects round after round in its own window
//! (a tour, app/src/tour.rs) and is watched from outside four times a second: memory, the graphics card's memory, handles, threads.
//! The first round fills what is kept on purpose; from the second on a round must hold as much as the one before it.
use std::fmt::Write;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::Asked;
use crate::watched::{Program, Sample, clock};

/// What the user opened on 2026-12-27 when he asked for this check.
const USUAL: &str = "\
1800 data/graphics/buildings/production/agriculture_colony01_06/agriculture_colony01_06.cfg
1800 data/graphics/buildings/production/agriculture_colony01_07/agriculture_colony01_07.cfg
1800 data/graphics/buildings/production/agriculture_colony01_08/agriculture_colony01_08.cfg
1800 data/graphics/buildings/production/agriculture_colony01_10/agriculture_colony01_10.cfg
1800 data/eoy21/graphics/buildings/storytelling/village/production/food_colony01_03.cfg
1800 data/eoy21/graphics/buildings/storytelling/village/production/food_colony01_04.cfg
1800 data/eoy21/graphics/buildings/storytelling/village/production/food_colony01_05.cfg
";
/// A sample may come so long before the next object is asked for: a slow watch would catch that one while it loads.
const EVERY: Duration = Duration::from_millis(250);
const DAY: f64 = 86_400.0; // seconds
/// It ends the program itself after so long: `quietly.exe` ends a job after 15, and then nothing would be told.
const MINUTES: f64 = 14.0;
/// Rounds that are compared: the second and at least two after it.
const LEAST: usize = 3;

/// What one opening may add for good: MB of memory, MB of the card, handles, threads. Two openings of one object differ
/// by some 100 MB, as a show is picked at random: a round's mean over its objects is what is compared.
const LIMITS: [f64; 4] = [5.0, 5.0, 1.0, 0.3];
const HOLDS: [&str; 4] = ["memory MB", "card MB", "handles", "threads"];
/// So many times as long as in the second round the middle opening of the last one may take.
const SLOWER: f64 = 1.5;

/// An object, and in seconds of the day when it was asked for and when it was there.
struct Opened {
    name: String,
    asked: f64,
    shown: Option<f64>,
}

/// The steps for the program. None: a line of the *list* is not `117 <file>` or `1800 <file>`.
fn tour(list: &str, rounds: usize, stay: f64, shows: bool) -> Option<(String, usize)> {
    let lines = list.lines().map(str::trim).filter(|own| !own.is_empty() && !own.starts_with('#'));
    let all: Vec<(&str, &str)> = lines.map(|own| own.split_once(' ')).collect::<Option<_>>()?;
    if all.is_empty() {
        return None;
    }
    let (mut found, mut last) = (String::from("wait 1\n"), "");
    for (number, (game, file)) in (0..rounds).flat_map(|_| &all).enumerate() {
        if *game != last {
            let name = match *game {
                "117" => "Pax Romana",
                "1800" => "Anno 1800",
                _ => return None,
            };
            _ = write!(found, "game {name}\nwait 4\n");
            last = game;
        }
        if number == 0 && shows {
            found += "do A random show for each object I open\nwait 1\n";
        }
        _ = write!(found, "open {}\nwait {stay}\n", file.trim());
    }
    Some((found + "shut\n", all.len()))
}

/// What the journal tells of openings, in its order.
fn opened(journal: &str) -> Vec<Opened> {
    let (mut found, mut day, mut last): (Vec<Opened>, _, _) = (Vec::new(), 0.0, 0.0);
    for line in journal.lines() {
        let mut words = line.splitn(2, ' ');
        let Some(at) = words.next().and_then(clock) else { continue };
        let what = words.next().unwrap_or_default().trim_start();
        let what = what.split_once(' ').map_or("", |own| own.1.trim_start());
        if at + day < last - DAY / 2.0 {
            day += DAY;
        }
        last = at + day;
        if let Some(own) = what.strip_prefix("Opening ") {
            let name = own.trim_end_matches(['…', '.']).to_owned();
            found.push(Opened { name, asked: last, shown: None });
        } else if let (true, Some(own)) = (what.ends_with(" is shown"), found.last_mut()) {
            own.shown.get_or_insert(last);
        }
    }
    found
}

fn middle(own: impl Iterator<Item = f64>) -> f64 {
    let mut all: Vec<f64> = own.collect();
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied().unwrap_or(f64::NAN)
}

fn mean(own: impl Iterator<Item = f64> + Clone) -> f64 {
    own.clone().sum::<f64>() / own.count() as f64
}

/// The mean of what Windows told; no number only where it told nothing at all.
fn mean_of_told(own: impl Iterator<Item = f64> + Clone) -> f64 {
    mean(own.filter(|own| !own.is_nan()))
}

/// How much is added from one to the next, all of them taken together.
fn slope(all: &[f64]) -> f64 {
    let half = (all.len() as f64 - 1.0) / 2.0;
    let level = mean(all.iter().copied());
    let each = all.iter().enumerate().map(|(at, own)| (at as f64 - half, own - level));
    let [up, all] = each.fold([0.0; 2], |sum, (at, own)| [sum[0] + at * own, sum[1] + at * at]);
    up / all
}

fn holds(own: &Sample) -> [f64; 4] {
    [own.private, own.card, own.handles, own.threads]
}

/// The table, and what is over its limit. *each*: objects in a round; *stay*: seconds that each was on show.
fn told(
    all: &[Opened],
    samples: &[Sample],
    each: usize,
    stay: f64,
    limits: [f64; 4],
) -> (String, Vec<String>) {
    let mut text = String::from(
        "no  object                          opens ms | working  private  card MB  handles  threads  cpu %  card %\n",
    );
    let mut faults = Vec::new();
    // Of each object the last sample before the next one is asked for, and how long it took.
    let mut ends: Vec<Option<(Sample, f64)>> = Vec::new();
    for (number, own) in all.iter().enumerate() {
        // After the last one the program gives everything back and ends.
        let ends_at = own.shown.unwrap_or(own.asked) + stay;
        let until = all.get(number + 1).map_or(ends_at, |own| own.asked);
        let mine: Vec<&Sample> =
            samples.iter().filter(|at| (own.asked..until).contains(&at.at)).collect();
        let took = own.shown.map_or(f64::NAN, |at| (at - own.asked) * 1000.0);
        if own.shown.is_none() {
            faults.push(format!("{} (no {}) was never shown", own.name, number + 1));
        }
        let (Some(first), Some(last)) = (mine.first(), mine.last()) else {
            faults.push(format!("{} (no {}) has no samples", own.name, number + 1));
            ends.push(None);
            continue;
        };
        if own.shown.is_some_and(|shown| last.at < shown) {
            faults.push(format!("{} (no {}) sampled only while opening", own.name, number + 1));
            ends.push(None);
            continue;
        }
        let cpu = 100.0 * (last.worked - first.worked) / (last.at - first.at).max(0.001);
        let load = mean(mine.iter().map(|own| own.load));
        _ = writeln!(
            text,
            "{:3} {:30} {took:9.0} | {:7.0} {:8.0} {:8.0} {:8.0} {:8.0} {cpu:6.0} {load:7.0}",
            number + 1,
            own.name.chars().take(30).collect::<String>(),
            last.working,
            last.private,
            last.card,
            last.handles,
            last.threads
        );
        ends.push(Some((**last, took)));
    }
    let rounds: Vec<Vec<&(Sample, f64)>> =
        ends.chunks_exact(each).map(|own| own.iter().flatten().collect()).collect();
    text += "\nMeans of each round, just before the next object is asked for:\n";
    text += "round | memory MB | card MB | handles | threads | middle opening ms\n";
    let mut means = Vec::new();
    for (number, own) in rounds.iter().enumerate() {
        let level =
            [0, 1, 2, 3].map(|kind| mean_of_told(own.iter().map(|own| holds(&own.0)[kind])));
        let took = middle(own.iter().map(|own| own.1).filter(|own| !own.is_nan()));
        let [memory, card, handles, threads] = level;
        _ = writeln!(
            text,
            "{:5} | {memory:9.0} | {card:7.0} | {handles:7.0} | {threads:7.1} | {took:17.0}",
            number + 1
        );
        means.push((level, took));
    }
    let missing = rounds.iter().flatten().filter(|own| own.0.card.is_nan()).count();
    if missing > 0 {
        _ = writeln!(
            text,
            "The card's memory was not told for {missing} objects: they are not in the means."
        );
    }
    if means.len() < LEAST {
        faults.push(format!("only {} whole rounds, {LEAST} are needed", means.len()));
        return (text, faults);
    }
    let grows = [0, 1, 2, 3].map(|kind| {
        slope(&means[1..].iter().map(|own| own.0[kind]).collect::<Vec<_>>()) / each as f64
    });
    text += "\nOne opening adds, from round 2 on (and may add):";
    for ((name, own), most) in HOLDS.iter().zip(grows).zip(limits) {
        _ = write!(text, " {name} {own:+.2} ({most});");
        // No number at all is a fault too.
        if own.is_nan() || own > most {
            faults.push(format!("{name} grow by {own:.2} with each opening, {most} are allowed"));
        }
    }
    text.push('\n');
    let (first, last) = (means[1].1, means[means.len() - 1].1);
    if first.is_nan() || last.is_nan() || last > first * SLOWER {
        faults.push(format!(
            "the middle opening took {first:.0} ms in round 2 and {last:.0} in the last"
        ));
    }
    (text, faults)
}

/// Whether the program writes its journal beside its settings, and not into the project it lies in.
fn is_outside(exe: &Path) -> bool {
    !exe.ancestors().any(|own| own.join("AGENTS.md").is_file())
}

fn journal(folder: &Path) -> String {
    let one = |own: &str| std::fs::read(folder.join(own)).unwrap_or_default();
    let all = ["debug.log.2", "debug.log.1", "debug.log"].map(one).concat();
    String::from_utf8_lossy(&all).into_owned()
}

fn limits(asked: Option<&str>) -> Result<[f64; 4], String> {
    let Some(own) = asked else { return Ok(LIMITS) };
    let all: Option<Vec<f64>> = own.split(',').map(|own| own.trim().parse().ok()).collect();
    all.filter(|values| values.iter().all(|value| value.is_finite()))
        .and_then(|own| own.try_into().ok())
        .ok_or(format!("--limits {own}: four finite numbers are needed"))
}

/// Both tour commands need a real measurement after warm-up.
pub fn repetitions(asked: &Asked, name: &str, usual: usize) -> Result<usize, String> {
    let Some(value) = asked.switch(name) else { return Ok(usual) };
    value
        .parse::<usize>()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| format!("{name} {value}: expected a positive integer"))
}

pub fn duration(asked: &Asked, name: &str, usual: f64) -> Result<f64, String> {
    let Some(value) = asked.switch(name) else { return Ok(usual) };
    value
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && *n > 0.0)
        .ok_or_else(|| format!("{name} {value}: expected a positive finite duration"))
}

/// What a watched run left behind.
pub struct Watched {
    pub samples: Vec<Sample>,
    pub journal: String,
    /// None: it was ended because the time was over.
    pub code: Option<ExitStatus>,
}

/// Lets the program do those *steps* of a tour and watches it from outside. Everything is written into the *folder*,
/// which must be a new one. After *longest* it is ended.
pub fn watch(exe: &str, folder: &Path, steps: &str, longest: Duration) -> Result<Watched, String> {
    let exe = std::fs::canonicalize(exe).map_err(|why| format!("{exe}: {why}"))?;
    if !is_outside(&exe) {
        return Err(
            "the program lies in the project and would write into its logs: copy it out".into()
        );
    }
    let failed = |why| format!("{}: {why}", folder.display());
    // A journal of an earlier run would be read as this one's.
    let settings = folder.join("settings");
    if settings.exists() {
        return Err(format!("{} is there: a new folder for each run", settings.display()));
    }
    std::fs::create_dir_all(&settings).map_err(failed)?;
    let folder = std::path::absolute(folder).map_err(|why| why.to_string())?;
    let (settings, file) = (folder.join("settings"), folder.join("tour.txt"));
    std::fs::write(&file, steps).map_err(|why| why.to_string())?;
    let says = std::fs::File::create(folder.join("said.txt")).map_err(|why| why.to_string())?;
    let mut child = Command::new(&exe)
        .arg("--tour")
        .arg(&file)
        // USERPROFILE is quietly's or the caller's: the driver's store of built shaders lies there, and
        // without one an opening takes some 5 s more (measured by the drawing helper, 2026-12-27).
        .env("APPDATA", &settings)
        .stdin(Stdio::null())
        .stderr(says.try_clone().map_err(|why| why.to_string())?)
        .stdout(says)
        .spawn()
        .map_err(|why| format!("{}: {why}", exe.display()))?;
    let mut program = Program::of(&child);
    let mut samples: Vec<Sample> = Vec::new();
    // Each line at once, so that a run which somebody ends leaves what it has seen.
    let file = std::fs::File::create(folder.join("samples.csv"));
    let mut lines = file.map_err(|why| why.to_string())?;
    let writes = |why: std::io::Error| format!("samples.csv: {why}");
    writeln!(lines, "second of the day;working MB;private MB;card MB;handles;threads;cpu s;card %")
        .map_err(writes)?;
    let began = Instant::now();
    // None: it was ended because the time was over.
    let code = loop {
        sleep(EVERY);
        if let Some(own) = child.try_wait().map_err(|why| why.to_string())? {
            break Some(own);
        }
        if began.elapsed() > longest {
            child.kill().and_then(|()| child.wait()).map_err(|why| why.to_string())?;
            break None;
        }
        let Some(mut own) = program.sample() else { continue };
        if samples.last().is_some_and(|last| own.at < last.at - DAY / 2.0) {
            own.at += DAY;
        }
        writeln!(
            lines,
            "{:.1};{:.0};{:.0};{:.0};{:.0};{:.0};{:.1};{:.0}",
            own.at,
            own.working,
            own.private,
            own.card,
            own.handles,
            own.threads,
            own.worked,
            own.load
        )
        .map_err(writes)?;
        samples.push(own);
    };
    let journal = journal(&settings.join("anno-rda-extract").join("logs"));
    Ok(Watched { samples, journal, code })
}

/// Whether nothing grows. Everything is written into the *folder*.
pub fn run(asked: &Asked) -> Result<bool, String> {
    let [exe, folder] = &asked.words[..] else {
        return Err("leaks needs the program and a folder".into());
    };
    let rounds = repetitions(asked, "--rounds", 4)?;
    let stay = duration(asked, "--stay", 7.0)?;
    let longest = Duration::try_from_secs_f64(duration(asked, "--minutes", MINUTES)? * 60.0)
        .map_err(|why| format!("--minutes: {why}"))?;
    let limits = limits(asked.switch("--limits"))?;
    let list = asked.switch("--list").map(std::fs::read_to_string).transpose();
    let list = list.map_err(|why| format!("--list: {why}"))?;
    let shows = asked.switch("--shows") != Some("no");
    let steps = tour(list.as_deref().unwrap_or(USUAL), rounds, stay, shows);
    let (steps, each) = steps.ok_or("the list needs at least one 117 <file> or 1800 <file>")?;

    let folder = Path::new(folder);
    let run = watch(exe, folder, &steps, longest)?;
    let (text, passed) = report(run, each, rounds, stay, limits, longest);
    std::fs::write(folder.join("told.txt"), &text).map_err(|why| why.to_string())?;
    print!("{text}");
    Ok(passed)
}

fn report(
    run: Watched,
    each: usize,
    rounds: usize,
    stay: f64,
    limits: [f64; 4],
    longest: Duration,
) -> (String, bool) {
    let Watched { samples, journal, code } = run;
    let mut all = opened(&journal);
    if code.is_none() {
        all.pop(); // it was just being opened, or on show for less long than the others
    }
    let (text, mut faults) = told(&all, &samples, each, stay, limits);
    if all.len() != each * rounds {
        faults.push(format!("{} of {} objects were opened", all.len(), each * rounds));
    }
    if let Some(code) = code.filter(|own| !own.success()) {
        faults.push(format!("the program ended with {code}, see said.txt"));
    }
    let mut text = format!("{} samples, {} objects opened\n{text}", samples.len(), all.len());
    if code.is_none() {
        faults.push("the tour timed out".into());
        _ = writeln!(
            text,
            "STOPPED after {:.1} minutes, with {} of {} objects; only whole rounds are compared.",
            longest.as_secs_f64() / 60.0,
            all.len(),
            each * rounds
        );
    }
    faults.iter().for_each(|own| _ = writeln!(text, "OVER: {own}"));
    if faults.is_empty() {
        text += "Nothing grows.\n";
    }
    (text, faults.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_lists_and_nonfinite_limits_do_not_start_a_tour() {
        for list in ["", "  \n # no objects\n"] {
            assert!(tour(list, 4, 7.0, true).is_none());
        }
        for values in ["NaN,5,1,0.3", "5,inf,1,0.3", "5,5,1,-inf"] {
            assert!(limits(Some(values)).is_err());
        }
    }

    #[test]
    fn a_timeout_after_enough_stable_rounds_still_fails_the_gate() {
        let mut journal = String::new();
        let mut samples = Vec::new();
        for second in [0, 10, 20, 30, 40] {
            writeln!(journal, "00:00:{second:02}.000 INFO  Opening a…").unwrap();
            writeln!(journal, "00:00:{second:02}.500 INFO  a.cfg is shown").unwrap();
            samples.push(Sample { at: f64::from(second) + 1.0, ..Sample::default() });
        }
        let run = Watched { samples, journal, code: None };
        let (text, passed) = report(run, 1, 6, 7.0, LIMITS, Duration::from_secs(45));
        assert!(!passed && !text.contains("Nothing grows"), "{text}");
        assert!(text.contains("4 of 6 objects") && text.contains("timed out"), "{text}");
        assert!(text.contains("One opening adds"), "{text}");
    }

    #[test]
    fn a_tour_changes_the_game_only_where_the_list_does() {
        let (own, each) = tour("# two\n1800 a.cfg\n117 b.cfg\n", 2, 3.0, true).unwrap();
        assert_eq!((each, own.matches("open ").count(), own.matches("game ").count()), (2, 4, 4));
        let first = "wait 1\ngame Anno 1800\nwait 4\ndo A random show for each object I open\nwait 1\nopen a.cfg\nwait 3\n";
        assert!(own.starts_with(first), "{own}");
        let (own, _) = tour("117 a.cfg", 3, 3.0, false).unwrap();
        assert_eq!((own.matches("game ").count(), own.contains("show")), (1, false));
        assert!(tour("a.cfg", 1, 1.0, true).is_none() && tour("118 a.cfg", 1, 1.0, true).is_none());
    }

    #[test]
    fn the_journal_tells_when_an_object_is_there_also_over_midnight() {
        let text = "23:59:59.500 INFO  Opening a…\n00:00:00.250 INFO  x/a.cfg is shown\n\
                    00:00:04.000 INFO  Show: b\n00:00:05.000 INFO  Opening c…\n";
        let own = opened(text);
        assert_eq!((own.len(), own[0].name.as_str(), own[1].shown), (2, "a", None));
        assert!((own[0].shown.unwrap() - own[0].asked - 0.75).abs() < 1e-6);
    }

    /// Four rounds of two objects, one sample each: *adds* MB with each opening.
    fn rounds(adds: f64) -> (String, Vec<String>) {
        let at = |own: usize| 10.0 * own as f64;
        let all: Vec<_> = (0..8)
            .map(|own| Opened { name: "a".into(), asked: at(own), shown: Some(at(own) + 0.3) })
            .collect();
        let samples: Vec<_> = (0..8)
            .map(|own| Sample {
                at: at(own) + 5.0,
                private: 1000.0 + adds * own as f64 + 200.0 * (own % 2) as f64,
                ..Sample::default()
            })
            .collect();
        told(&all, &samples, 2, 7.0, LIMITS)
    }

    #[test]
    fn an_opening_with_no_sample_after_display_fails_even_if_the_round_has_others() {
        let at = |n: usize| n as f64 * 10.0;
        let all: Vec<_> = (0..8)
            .map(|n| Opened { name: "a".into(), asked: at(n), shown: Some(at(n) + 1.0) })
            .collect();
        let mut samples: Vec<_> =
            (0..8).map(|n| Sample { at: at(n) + 1.0, ..Sample::default() }).collect();
        assert!(told(&all, &samples, 2, 7.0, LIMITS).1.is_empty());
        samples[3].at -= 0.5;
        let (_, faults) = told(&all, &samples, 2, 7.0, LIMITS);
        assert_eq!(faults, ["a (no 4) sampled only while opening"]);
        samples.remove(3);
        let (_, faults) = told(&all, &samples, 2, 7.0, LIMITS);
        assert_eq!(faults, ["a (no 4) has no samples"]);
    }

    #[test]
    fn a_sample_without_the_card_does_not_take_its_round_away() {
        let at = |own: usize| 10.0 * own as f64;
        let all: Vec<_> = (0..8)
            .map(|own| Opened { name: "a".into(), asked: at(own), shown: Some(at(own) + 0.3) })
            .collect();
        let samples = |is_gone: fn(usize) -> bool| -> Vec<_> {
            let card = |own| if is_gone(own) { f64::NAN } else { 500.0 };
            (0..8)
                .map(|own| Sample { at: at(own) + 5.0, card: card(own), ..Sample::default() })
                .collect()
        };
        let (text, faults) = told(&all, &samples(|own| own == 2), 2, 7.0, LIMITS);
        assert!(faults.is_empty() && text.contains("not told for 1 objects"), "{text}{faults:?}");
        // A whole round without it is still no "nothing grows".
        let (_, faults) = told(&all, &samples(|own| own / 2 == 1), 2, 7.0, LIMITS);
        assert!(faults.iter().any(|own| own.contains("card")), "{faults:?}");
    }

    #[test]
    fn what_grows_with_each_opening_is_a_fault() {
        assert_eq!(rounds(0.0).1, Vec::<String>::new());
        assert_eq!(rounds(4.0).1, Vec::<String>::new());
        assert!(rounds(5.0).1.is_empty());
        assert!(!rounds(5.01).1.is_empty());
        let (text, faults) = rounds(20.0);
        assert_eq!(faults, ["memory MB grow by 20.00 with each opening, 5 are allowed"]);
        assert!(text.contains("memory MB +20.00 (5)"), "{text}");
    }

    #[test]
    fn what_the_program_gives_back_at_its_end_does_not_count() {
        let all = [Opened { name: "a".into(), asked: 1.0, shown: Some(2.0) }];
        let sample = |at: f64, private: f64| Sample { at, private, ..Sample::default() };
        let samples = [sample(4.0, 900.0), sample(5.5, 20.0)];
        let (text, _) = told(&all, &samples, 1, 3.0, LIMITS);
        assert!(text.contains("     900 ") && !text.contains("      20 "), "{text}");
    }

    #[test]
    fn too_few_rounds_are_no_proof() {
        assert!(!told(&[], &[], 2, 7.0, LIMITS).1.is_empty());
        assert_eq!(limits(Some("1,2,3,4")), Ok([1.0, 2.0, 3.0, 4.0]));
        assert!(limits(Some("1,2")).is_err());
    }
}
