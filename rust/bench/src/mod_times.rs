//! Viewer --steps. Workers overlap, so rank individual durations and keep the
//! handoff clock separate. Never echo paths, arbitrary log text or file errors.
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

use crate::Asked;

#[derive(Debug)]
struct Step {
    id: u64,
    worker: String,
    stage: String,
    ms: f64,
    elapsed: f64,
    game: Option<u16>,
    details: String,
    failed: bool,
    mods: Option<u64>,
}

impl Step {
    fn parse(text: &str) -> Option<Self> {
        let mut fields = BTreeMap::new();
        for word in text.split_whitespace() {
            let (name, value) = word.split_once('=')?;
            if fields.insert(name, value).is_some() {
                return None;
            }
        }
        let time = |key: &str| {
            let t: f64 = fields.get(key)?.parse().ok()?;
            (t.is_finite() && t >= 0.).then_some(t)
        };
        let worker = *fields.get("worker")?;
        let stage = *fields.get("stage")?;
        if !matches!(worker, "match" | "shelf" | "ui" | "cli" | "standalone")
            || stage.is_empty()
            || !stage.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        {
            return None;
        }
        let game = match fields.get("game").copied() {
            None => None,
            Some("117") => Some(117),
            Some("1800") => Some(1800),
            _ => return None,
        };
        let mut details = String::new();
        for key in [
            "mods",
            "named",
            "hits",
            "cached",
            "model",
            "requests",
            "external",
            "archives",
            "things",
            "others",
            "ok",
            "touched",
            "own",
            "game_files",
            "missing",
            "absent",
            "whole",
            "rows",
        ] {
            if let Some(value) = fields.get(key) {
                if matches!(key, "cached" | "model" | "external" | "ok") {
                    value.parse::<bool>().ok()?;
                } else {
                    value.parse::<u64>().ok()?;
                }
                details.push_str(&format!(" {key}={value}"));
            }
        }
        Some(Self {
            id: fields.get("id")?.parse().ok()?,
            worker: worker.into(),
            stage: stage.into(),
            ms: time("ms")?,
            elapsed: time("elapsed_ms")?,
            game,
            details,
            mods: fields.get("mods").and_then(|n| n.parse().ok()),
            failed: fields.get("ok") == Some(&"false")
                || fields.contains_key("error")
                || matches!(stage, "failed" | "error"),
        })
    }

    fn handoff(&self) -> bool {
        self.stage == "handoff" && matches!(self.worker.as_str(), "ui" | "cli")
    }

    fn label(&self) -> String {
        let game = self.game.map_or(String::new(), |own| format!(" game={own}"));
        format!("{}/{}{}{}", self.worker, self.stage, game, self.details)
    }
}

type Requests = Vec<Vec<Step>>;

/// Follow the viewer's three opening routes. A background reload never
/// hands off a model. On a menu preview the shelf can outlive the UI handoff.
fn terminal(steps: &[Step]) -> Option<&Step> {
    let first = steps.first()?;
    let last = steps.last()?;
    let mount = steps.iter().find(|own| own.stage == "mount")?;
    let mounted = mount.mods? != 0;
    let mut clocks = BTreeMap::new();
    for step in steps {
        if clocks.insert(&step.worker, step.elapsed).is_some_and(|before| before > step.elapsed) {
            return None;
        }
    }
    let stages = |worker: &str| {
        steps.iter().filter(|s| s.worker == worker).map(|s| s.stage.as_str()).collect::<Vec<_>>()
    };
    let tail = if mounted { &["report", "references"][..] } else { &[] };
    let shelf = ["mount", "catalogue", "changes", "scope"];
    match first.worker.as_str() {
        "cli" => {
            let expected = ["early", "lookup", "mount", "catalogue"]
                .into_iter()
                .chain(tail.iter().copied())
                .chain(["handoff"]);
            (steps.iter().all(|s| s.worker == "cli") && stages("cli").into_iter().eq(expected))
                .then_some(last)
        }
        "standalone" => {
            let expected = shelf.into_iter().chain(["list"]).chain(mounted.then_some("references"));
            (steps.iter().all(|s| s.worker == "standalone")
                && stages("standalone").into_iter().eq(expected))
            .then_some(last)
        }
        "match" => {
            let candidates = steps.iter().take_while(|s| s.worker == "match").count();
            let (head, rest) = steps.split_at(candidates);
            if first.stage != "prepare"
                || candidates < 2
                || head[1..].iter().any(|s| s.stage != "compare")
                || !head[1..].iter().any(|s| s.game == mount.game)
                || !rest.iter().take(shelf.len() + 1).all(|s| s.worker == "shelf")
                || rest.iter().any(|s| !matches!(s.worker.as_str(), "shelf" | "ui"))
                || stages("ui") != ["handoff"]
            {
                return None;
            }
            let listed = stages("shelf");
            let expected = shelf
                .into_iter()
                .chain(["selection", "list"])
                .chain(mounted.then_some("references"))
                .collect::<Vec<_>>();
            if listed != expected {
                return None;
            }
            steps.iter().find(|s| s.handoff())
        }
        _ => None,
    }
}

fn read(input: impl BufRead) -> Result<Requests, String> {
    let mut requests = Requests::new();
    let mut active = BTreeMap::<u64, usize>::new();
    for (n, line) in input.lines().enumerate() {
        let line = line.map_err(|_| format!("cannot read line {}", n + 1))?;
        let Some((prefix, text)) = line.split_once("MOD_STEPS ") else { continue };
        if prefix.ends_with(['/', '\\'])
            || prefix.ends_with(char::is_alphanumeric)
            || prefix.ends_with('_')
        {
            continue;
        }
        let step =
            Step::parse(text).ok_or_else(|| format!("invalid MOD_STEPS on line {}", n + 1))?;
        // Combined logs can contain another process with the same request number.
        let restarted = step.stage == "mount"
            && active.get(&step.id).is_some_and(|&i| {
                requests[i].iter().any(|own| own.stage == "mount" || own.handoff())
            });
        if restarted || matches!(step.stage.as_str(), "prepare" | "early") {
            active.remove(&step.id);
        }
        let index = *active.entry(step.id).or_insert_with(|| {
            requests.push(Vec::new());
            requests.len() - 1
        });
        requests[index].push(step);
    }
    if requests.is_empty() {
        return Err("no MOD_STEPS records".into());
    }
    Ok(requests)
}

#[derive(Default)]
struct Report {
    peaks: BTreeMap<String, (usize, f64)>,
    incomplete: usize,
}

impl Report {
    fn peak(&mut self, key: String, ms: f64) {
        let (n, peak) = self.peaks.entry(key).or_default();
        *n += 1;
        *peak = peak.max(ms);
    }

    fn add(&mut self, mut steps: Vec<Step>) {
        let first = &steps[0];
        let end = terminal(&steps);
        let last = end.unwrap_or(first);
        let valid = end.is_some()
            && last.game.is_some()
            && steps.iter().all(|own| {
                !own.failed
                    && own.ms <= own.elapsed
                    && (own.elapsed <= last.elapsed
                        || (own.worker == "shelf"
                            && matches!(own.stage.as_str(), "list" | "references")))
                    && if own.stage == "compare" {
                        own.game.is_some()
                    } else {
                        own.game.is_none() || own.game == last.game
                    }
            });
        let status = if valid {
            format!("{} elapsed {:.3} ms", last.stage, last.elapsed)
        } else {
            self.incomplete += 1;
            "incomplete or inconsistent".into()
        };
        println!("request {}  {status}", first.id);
        // Compare a candidate only against that candidate, within the same
        // selected game and entry route. A candidate is never the selection.
        let key = last
            .game
            .filter(|_| valid)
            .map(|game| format!("selected={game} via {}", first.label()));
        if let Some(key) = &key {
            self.peak(format!("{key}  elapsed through {}", last.label()), last.elapsed);
        }
        steps.sort_by(|a, b| b.ms.total_cmp(&a.ms));
        for step in steps {
            let label = step.label();
            println!("  {:>10.3} ms  {label}  elapsed {:.3} ms", step.ms, step.elapsed);
            if let Some(key) = &key {
                self.peak(format!("{key}  {label}"), step.ms);
            }
        }
    }

    fn compare(&self, other: &Self) -> bool {
        println!(
            "Matching stage peaks in ms (second minus first). Verify the same mods were used."
        );
        let mut matches = 0;
        for (key, (n, a)) in &self.peaks {
            if let Some((m, b)) = other.peaks.get(key) {
                println!("{:+.3}  {a:.3} ({n}) -> {b:.3} ({m})  {key}", b - a);
                matches += 1;
            }
        }
        println!(
            "{matches} matched, {} first only, {} second only",
            self.peaks.len() - matches,
            other.peaks.len() - matches
        );
        matches != 0
    }
}

fn report(path: &str, number: usize) -> Result<Report, String> {
    let file = File::open(path).map_err(|_| format!("cannot open log {number}"))?;
    let requests = read(BufReader::new(file)).map_err(|why| format!("log {number} {why}"))?;
    println!("Log {number}, slowest stages first. Handoff precedes drawing.");
    let mut report = Report::default();
    for request in requests {
        report.add(request);
    }
    Ok(report)
}

pub fn run(asked: &Asked) -> Result<bool, String> {
    match asked.words.as_slice() {
        [a] => Ok(report(a, 1)?.incomplete == 0),
        [a, b] => {
            let (a, b) = (report(a, 1)?, report(b, 2)?);
            Ok(a.compare(&b) && a.incomplete == 0 && b.incomplete == 0)
        }
        _ => Err("anno_bench mod-times <log> [second-log]".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: &str =
        "[12:00] MOD_STEPS id=1 worker=match stage=prepare ms=1 elapsed_ms=1 mods=1\n";
    const MATCH: &str = "MOD_STEPS id=1 worker=match stage=compare game=117 ms=2 elapsed_ms=3 named=4 hits=2 cached=false\n";
    const END: &str =
        "MOD_STEPS id=1 worker=ui stage=handoff game=117 ms=0 elapsed_ms=7 model=true\n";

    fn events(worker: &str, stages: &str) -> String {
        stages.split_whitespace().map(|stage| {
            let count = if stage=="mount" {" mods=1"} else {""};
            format!("MOD_STEPS id=1 worker={worker} stage={stage} ms=1 elapsed_ms=5 game=117{count}\n")
        }).collect()
    }

    fn preview() -> String {
        let shelf = events("shelf", "mount catalogue changes scope selection list references");
        format!("{START}{MATCH}{shelf}{END}")
    }

    #[test]
    fn only_paired_routes_are_complete() {
        let cli = events("cli", "early lookup mount catalogue report references handoff");
        let standalone = events("standalone", "mount catalogue changes scope list references");
        let empty =
            events("standalone", "mount catalogue changes scope list").replace("mods=1", "mods=0");
        for good in [&cli, &standalone, &empty] {
            assert_eq!(measured(good).incomplete, 0);
        }
        for bad in [
            preview().replace("compare game=117", "compare game=1800"),
            preview().replace("stage=references", "stage=list"),
            preview().replace("stage=scope ms=1 elapsed_ms=5", "stage=scope ms=1 elapsed_ms=4"),
            cli.replace("worker=cli stage=handoff", "worker=ui stage=handoff"),
            preview().replace("worker=ui", "worker=cli"),
            preview().replace("stage=selection", "stage=list"),
            standalone.replace("stage=references", "stage=handoff"),
            events("standalone", "mount catalogue changes scope list"),
            format!("{}{END}", events("shelf", "mount catalogue changes scope")),
        ] {
            assert!(measured(&bad).peaks.is_empty(), "{bad}");
        }
        let noise = format!("log C:/private/MOD_STEPS directory/file\n{cli}");
        assert_eq!(measured(&noise).incomplete, 0);
    }

    fn measured(log: &str) -> Report {
        let mut result = Report::default();
        for steps in read(log.as_bytes()).unwrap() {
            result.add(steps);
        }
        result
    }

    #[test]
    fn shelf_can_finish_after_ui_handoff() {
        let shelf = events("shelf", "mount catalogue changes scope selection");
        let tail =
            events("shelf", "list references").replace("ms=1 elapsed_ms=5", "ms=9 elapsed_ms=14");
        let report = measured(&format!("{START}{MATCH}{shelf}{END}{tail}"));
        assert_eq!(report.incomplete, 0);
        assert!(report.peaks.values().any(|&pair| pair == (1, 9.)));
        assert!(report.peaks.values().any(|&pair| pair == (1, 7.)));
    }

    #[test]
    fn repeated_workers_and_ids_keep_maximum_and_elapsed_distinct() {
        let other = START.replace("id=1", "id=2");
        let log = format!("noise\n{other}{}{}", preview(), preview());
        let r = measured(&log);
        assert_eq!(r.incomplete, 1);
        assert_eq!(r.peaks.len(), 11);
        assert!(r.peaks.values().any(|&pair| pair == (2, 2.)));
        assert!(r.peaks.values().any(|&pair| pair == (2, 0.)));
    }

    #[test]
    fn selected_game_candidate_and_cache_are_separate() {
        let log = preview();
        let a = measured(&log);
        assert!(!a.compare(&measured(&log.replace("game=117", "game=1800"))));
        assert!(a.compare(&measured(&log.replace("ms=2", "ms=1"))));
        let b = measured(&log.replace("cached=false", "cached=true"));
        assert_eq!(a.peaks.keys().filter(|key| b.peaks.contains_key(*key)).count(), 10);
    }

    #[test]
    fn incomplete_or_malformed_input_cannot_claim_a_gain() {
        let failed = preview().replace("cached=false", "ok=false");
        assert!(measured(&failed).peaks.is_empty());
        for text in [START, END, &format!("{START}{MATCH}")] {
            assert!(measured(text).peaks.is_empty());
        }
        assert!(read("other log".as_bytes()).is_err());
        for value in ["-1", "NaN", "inf", "1 ms=9", ""] {
            let log = START.replace(" ms=1", &format!(" ms={value} private=SECRET"));
            let error = read(log.as_bytes()).unwrap_err();
            assert!(!error.contains("SECRET"));
        }
    }
}
