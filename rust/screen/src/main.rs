//! Watches when the pictures of a window really come to the screen, for tests.
//!
//!     anno_screen <window handle>             until its input ends or the window is gone
//!     anno_screen <window handle> <seconds>   that long, and then only the sum
//!
//! It reads lines: a number is the second of the performance counter at which the program gave a
//! picture away; `table <file>` says where all pictures go at the end. It writes lines:
//!
//!     now <pictures a second> <the same for the slowest 1 of 100> <ms between the pictures>...
//!     card <heat, power and memory of the graphics card>
//!     why <what does not work>
//!     told <one line of the sum at the end>
//!
//! PresentMon (Intel, MIT license, github.com/GameTechDev/PresentMon) gets such times from the
//! event tracing of Windows, which only an administrator may start. Here Windows tells each
//! change of the screen instead (desktop duplication), which every program may ask for. A
//! change counts for the window when it touches at least half of what one sees of it: the pixel
//! that app/screen_beat.py keeps Windows awake with, the mouse and the panel of a test do not.

mod card;
mod numbers;
mod windows;

use std::io::BufRead;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use windows::{Point, Rect, Screen, TIMEOUT, now, place_of, prepare, seen_at};

const WAIT: u32 = 100; // ms for one change, then it looks whether it should end
const COUNTS: f64 = 0.5; // of what one sees of the window: less is none of its pictures
const SEES: f64 = 0.1; // of the window: with less in sight nothing can be said
const LOOKS: Duration = Duration::from_millis(500); // for windows that lie over it
const COLUMNS: i32 = 24;
const ROWS: i32 = 14;
const AGAIN: Duration = Duration::from_millis(200); // the screen was taken away, by a new mode say
const TELLS: Duration = Duration::from_millis(250);
const CARD: Duration = Duration::from_secs(1);
const LAST: f64 = 5.0; // seconds: of these it tells while it runs

/// What both sides know, in seconds of the performance counter.
#[derive(Default)]
struct Known {
    given: Vec<f64>,
    shown: Vec<f64>,
    table: String,
}

#[derive(Default)]
struct Shared {
    known: Mutex<Known>,
    ends: AtomicBool,
    covered: AtomicBool,
}

impl Shared {
    fn known(&self) -> MutexGuard<'_, Known> {
        self.known.lock().unwrap_or_else(|broken| broken.into_inner())
    }

    fn goes_on(&self) -> bool {
        !self.ends.load(Ordering::Relaxed)
    }
}

const VERSION: &str = concat!("anno_screen ", env!("CARGO_PKG_VERSION"));
const HELP: &str = "anno_screen <window handle> [seconds]
anno_screen --help | -h | --version
Use the decimal handle of an open window. Give a positive duration for a summary.
Without a duration, read performance counter timestamps in seconds from stdin,
one per line. Use 'table <file>' to save the results. EOF or window closure ends the run.";

fn arguments(words: &[String]) -> Result<(isize, Option<Duration>), &'static str> {
    let [handle, rest @ ..] = words else { return Err("missing window handle") };
    let window = handle.parse::<isize>().map_err(|_| "expected a decimal window handle")?;
    let duration = match rest {
        [] => None,
        [seconds] => Some(
            seconds
                .parse()
                .ok()
                .and_then(|value| Duration::try_from_secs_f64(value).ok())
                .filter(|time| !time.is_zero())
                .ok_or("expected a finite positive duration in seconds")?,
        ),
        _ => return Err("too many arguments"),
    };
    Ok((window, duration))
}

fn information(words: &[String]) -> Option<&'static str> {
    let [word] = words else { return None };
    match word.as_str() {
        "--help" | "-h" => Some(HELP),
        "--version" => Some(VERSION),
        _ => None,
    }
}

fn main() -> ExitCode {
    let words = std::env::args().skip(1).collect::<Vec<_>>();
    if let Some(text) = information(&words) {
        println!("{text}");
        return ExitCode::SUCCESS;
    }
    let (window, seconds) = match arguments(&words) {
        Ok(args) => args,
        Err(why) => {
            eprintln!("{why}\n{HELP}");
            return ExitCode::from(2);
        }
    };
    let ticks = prepare();
    if place_of(window).is_none() {
        eprintln!("cannot find window {window}");
        return ExitCode::FAILURE;
    }
    let shared = Arc::new(Shared::default());
    let read = shared.clone();
    std::thread::spawn(move || {
        match seconds {
            Some(own) => std::thread::sleep(own),
            None => listen(&read, std::io::stdin().lock()),
        }
        read.ends.store(true, Ordering::Relaxed);
    });
    let tell = shared.clone();
    let teller = std::thread::spawn(move || {
        if seconds.is_none() {
            tells(&tell, ticks);
        }
    });
    let mut said = String::new();
    while shared.goes_on() {
        let Some(inside) = place_of(window) else { break };
        match Screen::of(&inside) {
            Ok(mut screen) => watch(&mut screen, window, ticks, &shared),
            Err(why) => {
                if why != said {
                    println!("why {why}");
                    said = why;
                }
                std::thread::sleep(AGAIN);
            }
        }
    }
    shared.ends.store(true, Ordering::Relaxed);
    let _ = teller.join();
    finish(&shared.known(), seconds.is_some())
}

fn finish(known: &Known, timed: bool) -> ExitCode {
    let pictures = numbers::pictures(&known.given, &known.shown);
    let mut result = ExitCode::SUCCESS;
    if !known.table.is_empty()
        && let Err(why) = std::fs::write(&known.table, numbers::table(&pictures))
    {
        println!("why {}: {why}", known.table);
        result = ExitCode::FAILURE;
    }
    for line in numbers::told(&pictures, known.shown.len()) {
        println!("told {line}");
    }
    if timed {
        println!("told {}", numbers::even(&known.shown));
    }
    result
}

/// Reads what the program says, until that ends.
fn listen(shared: &Shared, input: impl BufRead) {
    for line in input.lines().map_while(Result::ok) {
        if let Some(path) = line.strip_prefix("table ") {
            shared.known().table = path.trim_end().to_string();
        } else if let Ok(at) = line.trim().parse() {
            shared.known().given.push(at);
        }
    }
}

/// Tells how it stands, some times a second.
fn tells(shared: &Shared, ticks: f64) {
    let (card, mut looked) = (card::Card::first(), None::<Instant>);
    while shared.goes_on() {
        std::thread::sleep(TELLS);
        let seen = numbers::Seen::since(&shared.known().shown, now(ticks) - LAST);
        let gaps = seen.0.iter().map(|gap| format!(" {gap:.1}")).collect::<String>();
        println!("now {:.1} {:.1}{gaps}", seen.rate(), seen.worst());
        if let Some(card) = &card
            && looked.is_none_or(|at| at.elapsed() >= CARD)
        {
            println!("card {}", card.told());
            looked = Some(Instant::now());
        }
    }
}

/// Notes the pictures as long as the window stays and the screen is not taken away.
fn watch(screen: &mut Screen, window: isize, ticks: f64, shared: &Shared) {
    let (mut seen, mut looked) = (Vec::new(), None::<Instant>);
    while shared.goes_on() {
        let Some(inside) = place_of(window) else { return };
        if looked.is_none_or(|at| at.elapsed() >= LOOKS) {
            let was_covered = shared.covered.load(Ordering::Relaxed);
            let points = grid(&inside);
            seen = seen_at(window, &points);
            looked = Some(Instant::now());
            let covered = (seen.len() as f64) < SEES * points.len() as f64;
            if covered != was_covered {
                shared.covered.store(covered, Ordering::Relaxed);
                println!("{}", if covered { "why another window covers the test" } else { "why" });
            }
        }
        match screen.next(WAIT) {
            Ok((shown, parts)) if shown != 0 && changed(&seen, &parts) >= COUNTS => {
                shared.known().shown.push(shown as f64 / ticks);
            }
            Ok(_) | Err(TIMEOUT) => {}
            Err(_) => return,
        }
    }
}

/// Points spread evenly over *inside*.
fn grid(inside: &Rect) -> Vec<Point> {
    let (wide, high) = (inside.right - inside.left, inside.bottom - inside.top);
    let middle = |from: i32, long: i32, at: i32, many: i32| from + long * (2 * at + 1) / (2 * many);
    (0..ROWS)
        .flat_map(|row| (0..COLUMNS).map(move |column| (column, row)))
        .map(|(column, row)| Point {
            x: middle(inside.left, wide, column, COLUMNS),
            y: middle(inside.top, high, row, ROWS),
        })
        .collect()
}

/// The share of the points at which one sees the window that lie in one of the changed *parts*.
fn changed(seen: &[Point], parts: &[Rect]) -> f64 {
    let hit = seen.iter().filter(|&&point| parts.iter().any(|part| part.holds(point))).count();
    hit as f64 / seen.len().max(1) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Rect = Rect { left: 100, top: 50, right: 2100, bottom: 1050 };

    #[test]
    fn information_requires_a_single_switch() {
        for (flag, expected) in [("-h", HELP), ("--help", HELP), ("--version", VERSION)] {
            assert_eq!(information(&[flag.into()]), Some(expected));
            for extra in [[flag.into(), "1".into()], ["1".into(), flag.into()]] {
                assert_eq!(information(&extra), None);
                assert!(arguments(&extra).is_err());
            }
        }
        assert_eq!(information(&["42".into()]), None);
    }

    #[test]
    fn only_an_omitted_duration_selects_stdin() {
        assert_eq!(arguments(&["42".into()]), Ok((42, None)));
        assert_eq!(
            arguments(&["42".into(), "0.25".into()]),
            Ok((42, Some(Duration::from_millis(250))))
        );
        for bad in ["bad", "NaN", "-1", "inf", "0", "1e-99", "1e30"] {
            assert!(arguments(&["42".into(), bad.into()]).is_err(), "{bad}");
        }
        assert!(arguments(&[]).is_err());
        assert!(arguments(&["bad".into()]).is_err());
        assert!(arguments(&["42".into(), "1".into(), "extra".into()]).is_err());
    }

    #[test]
    fn stdin_keeps_timestamps_and_table_write_failures_reach_the_caller() {
        let shared = Shared::default();
        listen(&shared, &b"1.5\n2.75\ntable .\n"[..]);
        let mut known = shared.known();
        assert_eq!(known.given, [1.5, 2.75]);
        assert_eq!(known.table, ".");
        assert_eq!(finish(&known, false), ExitCode::FAILURE);
        known.table.clear();
        assert_eq!(finish(&known, false), ExitCode::SUCCESS);
    }

    #[test]
    fn a_pixel_is_no_picture_and_the_whole_window_is_one() {
        let points = grid(&WINDOW);
        assert_eq!(points.len(), (ROWS * COLUMNS) as usize);
        assert!(points.iter().all(|&point| WINDOW.holds(point)));
        let pixel = Rect { left: 100, top: 50, right: 101, bottom: 51 };
        assert_eq!(changed(&points, &[pixel]), 0.0);
        assert_eq!(changed(&points, &[pixel, WINDOW]), 1.0);
        assert_eq!(changed(&points, &[]), 0.0);
        assert_eq!(changed(&[], &[WINDOW]), 0.0);
    }

    #[test]
    fn a_picture_in_several_parts_and_one_that_is_half_covered_count() {
        let points = grid(&WINDOW);
        let strips =
            [0, 250, 500, 750].map(|y| Rect { bottom: WINDOW.top + 250, ..WINDOW }.moved(0, y));
        assert_eq!(changed(&points, &strips), 1.0);
        let left = Rect { right: 1100, ..WINDOW };
        let seen = points.into_iter().filter(|&point| left.holds(point)).collect::<Vec<_>>();
        assert_eq!(changed(&seen, &[left]), 1.0);
    }

    #[test]
    fn what_lies_beside_the_window_shares_nothing() {
        let one = Rect { left: 0, top: 0, right: 10, bottom: 10 };
        assert_eq!(one.shared(&one.moved(10, 0)), 0);
        assert_eq!(one.shared(&one.moved(5, 5)), 25);
    }
}
