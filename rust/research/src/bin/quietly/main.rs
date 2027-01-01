//! quietly [build | picture | unseen | look] <command and its words>
//!
//! Runs builds, tests and other long work so that it disturbs neither the user's program nor a
//! test whose speed is measured: it and all it starts get only the time of the processor that
//! nobody else wants. The answer is the exit code of the command.
//!
//! Several chats work on this computer. With one of these words in front a command waits for its
//! turn by itself; started in the background it tells its chat when it is done.
//!
//! * `build`: four at once, while nobody looks and 3 GB are free. As nothing is measured beside
//!   it, it may use every core, but half of them while the user has the program open. Without a
//!   turn a command gets half of them. With little memory
//!   left they begin one after the other. Beside a picture, or while one waits for the memory of
//!   those that work, it begins only with 6 GB free, for ten minutes: it grows, and the picture
//!   would be ended. The next picture then waits until it has begun.
//! * `picture`, for the viewer without a window: beside builds, with 4.5 GB free, or 10 while
//!   another one draws. Two may draw at once. Who took the least time before gets the place that comes free
//!   (record.rs), and after 15 minutes who asked first (jobs.rs). It does not step back, and is
//!   ended like a look.
//!   A `build` that draws on the graphics card (card.rs: a viewer, or `cargo test -p anno_app --
//!   --ignored`) waits for the
//!   second place by itself, and is one of the four builds too; it steps back like a build and may
//!   take as long as it needs.
//! * `unseen`, for a viewer whose window is used, but not to measure its speed: the window, its
//!   menus and its boxes are on a desktop that no screen shows. It waits like a picture. Each of
//!   the two that draw needs a folder of its own for its settings (APPDATA).
//! * `picture --long` and `unseen --long`, for what takes more than about five minutes: it has only
//!   the second place, so the first one is always there for short jobs.
//! * `look`, for a viewer: alone, with 6 GB free, and it does not step back. The builds that run
//!   end first, new ones wait. It is ended after 15 minutes of work.
//!
//! With 2.2 GB left a job is held back, not ended (user rule, 2026-12-27): it all but stands still
//! and takes no more memory, and goes on with 2.8 GB free, or after half a minute for a try: one
//! held job at a time, so that jobs which wait for each other get on one after the other. Only
//! when 0.5 GB stay free for eight seconds, or all held jobs stand for three minutes with less than
//! 1.2 GB, one held job is ended, with the exit code 75.
//!
//! None but builds begin while the user has the program itself open (tools/bin), also when it was
//! opened while they stood in the line.
//!
//! Who had no turn within 30 minutes gets the exit code 75 and may ask again; a picture keeps its
//! place in the line of pictures for 90. `quietly status` tells who works and who waits, and in which
//! order (status.rs); who waits for memory says who takes it (outside.rs).
//!
//! What draws (`picture`, `unseen`, `look`, and a `build` that waits as a picture does) gets a store of
//! built shaders apart from the user's (store.rs).
//!
//! Each job leaves a line in `logs/quietly.log` of the project (told.rs).
mod card;
mod job;
mod jobs;
mod outside;
mod record;
mod settings;
mod status;
mod store;
mod tested;
mod told;
mod turns;
mod unseen;

use std::cell::Cell;
use std::ffi::OsStr;
use std::io;
use std::os::windows::io::AsRawHandle;
use std::process::{Child, Command, ExitCode, ExitStatus};
use std::thread::sleep;
use std::time::{Duration, Instant};

use job::Job;
use jobs::Note;
use turns::{Held, Places, Tries, Turns};

const NORMAL: u32 = 0x20; // NORMAL_PRIORITY_CLASS
const IDLE: u32 = 0x40; // IDLE_PRIORITY_CLASS; programs that it starts begin with the same one
const SHARE: usize = 2; // one of so many cores
const NO_TURN: u8 = 75;
const PATIENCE: Duration = Duration::from_mins(30);
/// So long a picture waits for those before it: six jobs of the longest kind.
const IN_LINE: Duration = Duration::from_mins(90);
/// So long a job lets others go first while it lacks memory or the others still work; then it
/// keeps them back until it has its turn; not when nobody works, for then no memory comes free.
const POLITE: Duration = Duration::from_mins(10);
const LONGEST_LOOK: Duration = Duration::from_mins(15);
/// `quietly unseen <this> <command>`: one run that lasts an hour. It has the second place all that
/// time, and nobody gets a `look`: so only when the lead has said yes to that run.
const HOUR: &str = "--an-hour-that-the-lead-allowed";
/// `quietly picture | unseen <this> <command>`: it takes more than some minutes, and leaves the
/// first place to short jobs.
const LONG: &str = "--long";
const LONGEST_HOUR: Duration = Duration::from_mins(70);
/// What `unseen` calls itself on the desktop that no screen shows.
const HIDDEN: &str = "hidden";
const BUILD_NEEDS: f64 = 3.0; // GB
/// So long a build grows: with less than twice what one needs the next one looks only then.
const GROWS: Duration = Duration::from_secs(40);
const BESIDE_A_PICTURE: f64 = 6.0;
// A picture that waits for more keeps all builds behind it waiting too.
const PICTURE_NEEDS: f64 = 4.5;
/// While another one draws. One holds some 3 GB, with the largest object 4.4, and takes them bit by
/// bit.
const BESIDE_ONE_NEEDS: f64 = 10.0;
const LOOK_NEEDS: f64 = 6.0;
const LEAST: f64 = 2.2;
/// A job that was held back for lack of memory goes on with so much more than `LEAST`: less than
/// `BUILD_NEEDS`, so that no new build takes the room the held ones wait for.
const EASE: f64 = 0.6;
/// Below this a job is held at once, also one that has just gone on.
const AT_ONCE: f64 = 1.2;
/// With so little left for `LOW` one held job is ended after all: below it Windows itself
/// stands still. It gets the exit code 75 and may ask again.
const FLOOR: f64 = 0.5;
const LOW: Duration = Duration::from_secs(8);
/// So long held jobs may stand with less than `AT_ONCE` free before one of them ends.
const STUCK: Duration = Duration::from_mins(3);
const TICK: Duration = Duration::from_millis(250);
/// So many milliseconds a job that keeps the others back waits before it looks again whether the
/// user has opened the program.
const STEP: u32 = 2000;
/// So long a held job waits for room before it tries without (held jobs give nothing back, so
/// somebody has to go on), and so long a try lasts before the next held one may go on.
const HOLD: Duration = Duration::from_secs(30);
const TRY: Duration = Duration::from_secs(20);
/// So often a build looks whether the user has opened or closed the program.
const LOOKS: Duration = Duration::from_secs(2);

pub type Handle = *mut std::ffi::c_void;

/// MEMORYSTATUSEX
#[repr(C)]
#[derive(Default)]
struct Memory {
    length: u32,
    percent: u32,
    whole: u64,
    free: u64,
    others: [u64; 5],
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> Handle;
    fn SetPriorityClass(process: Handle, class: u32) -> i32;
    fn GetProcessAffinityMask(process: Handle, allowed: *mut usize, whole: *mut usize) -> i32;
    fn SetProcessAffinityMask(process: Handle, allowed: usize) -> i32;
    fn GlobalMemoryStatusEx(memory: *mut Memory) -> i32;
}

/// The last of the cores that are *allowed*, one of every `SHARE`, but at least one.
fn share(allowed: usize) -> usize {
    let cores: Vec<u32> = (0..usize::BITS).filter(|own| allowed >> own & 1 == 1).collect();
    let many = (cores.len() / SHARE).max(1).min(cores.len());
    cores[cores.len() - many..].iter().fold(0, |all, own| all | 1 << own)
}

/// The cores that this program may use.
fn cores() -> Option<usize> {
    let (mut allowed, mut whole) = (0, 0);
    let is_told =
        // SAFETY: Windows writes one number into each of the two; the program's own handle is
        // always valid.
        unsafe { GetProcessAffinityMask(GetCurrentProcess(), &mut allowed, &mut whole) } != 0;
    (is_told && allowed != 0).then_some(allowed)
}

/// Have this program, and all it starts from now on, give way to the others; on *half* of the
/// cores something else has the processor for itself.
fn steps_back(half: bool) {
    let allowed = cores().filter(|_| half);
    // SAFETY: the program's own handle is always valid, and only numbers are handed over.
    unsafe {
        let own = GetCurrentProcess();
        SetPriorityClass(own, IDLE);
        if let Some(allowed) = allowed {
            SetProcessAffinityMask(own, share(allowed));
        }
    }
}

/// GB of the memory that nobody uses.
fn free() -> f64 {
    let mut memory = Memory { length: size_of::<Memory>() as u32, ..Memory::default() };
    // SAFETY: `memory` has the layout that Windows writes, and `length` tells its size.
    unsafe { GlobalMemoryStatusEx(&mut memory) };
    memory.free as f64 / f64::from(1 << 30)
}

/// Which turn a command asks for.
#[derive(Clone, Copy, PartialEq)]
enum Turn {
    Build,
    /// A build that draws: it waits like a picture and works like a build.
    Drawing,
    Picture,
    /// Like a picture, on a desktop that no screen shows.
    Unseen,
    /// One of these two that said that it takes long: only in the second place.
    Long,
    /// The same for an hour.
    Hour,
    Look,
}

impl Turn {
    fn named(word: &OsStr) -> Option<Self> {
        match word.to_str()? {
            "build" => Some(Self::Build),
            "picture" => Some(Self::Picture),
            HIDDEN => Some(Self::Unseen),
            "look" => Some(Self::Look),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Build => "build",
            Self::Drawing => "build that draws",
            Self::Picture => "picture",
            Self::Unseen => "unseen",
            Self::Long => "long",
            Self::Hour => "unseen for an hour",
            Self::Look => "look",
        }
    }

    /// The places for those who draw; None: it asks for none of them. What may take long shares one
    /// place, so that no short job waits for it.
    fn places(self) -> Option<Places> {
        match self {
            Self::Picture | Self::Unseen => Some(Places::Both),
            Self::Drawing | Self::Long | Self::Hour => Some(Places::Second),
            Self::Build | Self::Look => None,
        }
    }

    /// What it becomes with this *word* behind it, when that tells how long it takes.
    fn lasts(self, word: &OsStr) -> Option<Self> {
        match (self, word.to_str()?) {
            (Self::Picture | Self::Unseen, LONG) => Some(Self::Long),
            (Self::Unseen, HOUR) => Some(Self::Hour),
            _ => None,
        }
    }

    /// It is ended when it has worked so long.
    fn longest(self) -> Duration {
        if self == Self::Hour { LONGEST_HOUR } else { LONGEST_LOOK }
    }

    /// It gets only the time that nobody else wants.
    fn steps_back(self) -> bool {
        matches!(self, Self::Build | Self::Drawing)
    }
}

/// Wait until the user has closed the program: nothing takes the graphics card from it. The answer
/// is how long that took.
fn leaves_the_user_alone() -> Duration {
    let began = Instant::now();
    if tested::is_open() {
        eprintln!("quietly: waits until the user has closed the program");
    }
    while tested::is_open() {
        sleep(Duration::from_secs(5));
    }
    began.elapsed()
}

/// Wait for that turn; it lasts until this program ends. A build is still at the gate then.
fn waits(turn: Turn, note: &Note) -> io::Result<Turns> {
    if turn != Turn::Build {
        leaves_the_user_alone();
    }
    let (asked, turns) = (Instant::now(), Turns::new("anno_quietly"));
    let mut place = None;
    if let Some(places) = turn.places() {
        let own = turns.picture(places, |own| note.is_next(own), IN_LINE.as_millis() as u32)?;
        note.has(own);
        place = Some(own);
        leaves_the_user_alone(); // it can have been opened since
    }
    // The other one can begin or end while this one waits.
    let needs = || match (turn, place) {
        (_, Some(own)) if turns.is_beside(own) => BESIDE_ONE_NEEDS,
        (_, Some(_)) => PICTURE_NEEDS,
        (Turn::Look, _) => LOOK_NEEDS,
        _ => BUILD_NEEDS,
    };
    let (began, his) = (Instant::now(), Cell::new(Duration::ZERO));
    // The user's time is not that of the queue.
    let stood = || began.elapsed().saturating_sub(his.get());
    let left = || PATIENCE.saturating_sub(stood()).as_millis() as u32;
    // The program can be opened while this one stands in the line.
    let is_in_the_way = || turn != Turn::Build && tested::is_open();
    let (mut held, mut is_told) = (None, false);
    loop {
        if is_in_the_way() {
            his.set(his.get() + leaves_the_user_alone());
        }
        turns.next(left())?;
        // A build does not keep one back that has its place to draw: that one is done sooner.
        let is_polite = stood() <= POLITE;
        // One that waits for the user to close the program is not near its turn: that build goes on as ever.
        let is_behind =
            || turn == Turn::Build && !tested::is_open() && turns.has_picture_that_waits();
        let insists = || !is_polite && !is_behind();
        // While the user has the program open no picture begins; and when nobody works, one that
        // waits for memory gets none by it that a build waits too.
        let gives_way = turn == Turn::Build
            && is_polite
            && !tested::is_open()
            && turns.has_picture()
            && turns.has_work();
        let needs = || if gives_way { BESIDE_A_PICTURE } else { needs() };
        if gives_way && held.is_none() {
            held = turns.is_held(); // until it begins, or gives up
        }
        if !is_told && free() < needs() {
            is_told = true;
            note.is(jobs::NO_MEMORY);
            let (free, needs) = (free(), needs());
            eprintln!("quietly: waits for memory, {free:.1} of {needs} GB; {}", outside::told());
        }
        while insists() && free() < needs() && left() > 0 && turns.has_work() && !is_in_the_way() {
            sleep(Duration::from_secs(2));
        }
        let goes = loop {
            if free() < needs() || is_in_the_way() {
                break false;
            }
            let wait = if insists() { left().min(STEP) } else { 0 };
            let has_it = match (turn, place) {
                (Turn::Look, _) => turns.look(wait),
                (Turn::Drawing, Some(own)) => turns.draw_and_build(own, wait),
                (_, Some(own)) => turns.draw(own, wait),
                _ => turns.build(wait),
            }
            .is_ok();
            if has_it || wait == 0 {
                break has_it;
            }
        };
        if goes {
            if let Some(own) = place {
                turns.begins(own)?;
                turns.steps_aside();
            }
            break;
        }
        turns.steps_aside();
        if left() == 0 {
            return Err(io::Error::other(format!("{:.1} of {} GB were free", free(), needs())));
        }
        sleep(Duration::from_secs(2));
    }
    let waited = asked.elapsed().as_secs();
    if waited > 1 {
        eprintln!("quietly: waited {waited} s for the turn");
    }
    note.is(jobs::WORKS);
    Ok(turns)
}

/// Run a viewer until it ends, takes too long or takes too much.
fn looks(mut command: Command, longest: Duration, note: &Note) -> io::Result<Ended> {
    let (began, mut child) = (Instant::now(), command.spawn()?);
    let job = Job::of(child.as_raw_handle().cast())?;
    let ended = guards(&job, &mut child, began, Some(longest), None, note)?;
    if ended.notes.iter().any(|own| own.starts_with(HELD_BACK)) {
        eprintln!("quietly: it was held back meanwhile; times measured in it do not count");
    }
    Ok(ended)
}

/// Wait for a job. With little memory left it is held back, not ended (user rule, 2026-12-27), and
/// goes on when there is room again: one held job at a time, so that they do not take the room
/// from each other; the time it stood does not count. It is ended when it worked longer than
/// *longest*; and as the last way out one held job, when for `LOW` nothing came free below `FLOOR`.
/// A build (*aside*) works on half of the cores while the user has the program open.
fn guards(
    job: &Job,
    child: &mut Child,
    began: Instant,
    longest: Option<Duration>,
    mut aside: Option<(&Turns, Duration)>,
    note: &Note,
) -> io::Result<Ended> {
    // The child keeps the low class it began with; the guard itself must not wait for a core.
    // SAFETY: the program's own handle is always valid, and only numbers are handed over.
    unsafe { SetPriorityClass(GetCurrentProcess(), NORMAL) };
    let tries = Tries::new("anno_quietly");
    let (mut worked, mut held, mut low) = (Duration::ZERO, None::<Instant>, None::<Instant>);
    let (mut trial, mut was_held) = (None::<(Held, Instant)>, None::<String>);
    let (mut tight, mut cannot) = (None::<Instant>, false);
    let (all, mut looked) = (cores().filter(|_| aside.is_some()), None::<Instant>);
    let (mut is_half, mut was_half) = (false, false);
    let ended = |own: Option<ExitStatus>, was_held: Option<String>, was_half: bool| {
        let notes = was_held.into_iter().chain(was_half.then(|| HALF.to_owned())).collect();
        Ended { own, notes, used: job.used() }
    };
    loop {
        if let Some(own) = child.try_wait()? {
            return Ok(ended(Some(own), was_held, was_half));
        }
        if let Some(all) = all.filter(|_| looked.is_none_or(|own| own.elapsed() > LOOKS)) {
            looked = Some(Instant::now());
            let is_open = tested::is_open();
            if is_open != is_half && job.works_on(if is_open { share(all) } else { all }) {
                (is_half, was_half) = (is_open, true);
                let now = if is_open { "half of the" } else { "all" };
                eprintln!("quietly: goes on with {now} cores");
            }
        }
        if aside.is_some_and(|own| began.elapsed() >= own.1) {
            aside.take().unwrap().0.steps_aside();
        }
        let left = free();
        // Who has just gone on has `TRY` to get somewhere, but not below `AT_ONCE`.
        let is_spared = trial.as_ref().is_some_and(|own| own.1.elapsed() < TRY) && left > AT_ONCE;
        if held.is_none() && left < LEAST && !is_spared && !cannot {
            if job.slows(true) {
                (held, trial) = (Some(Instant::now()), None);
                note.is(jobs::HELD);
                let (after, who) = (began.elapsed().as_secs(), outside::told());
                eprintln!("quietly: held back after {after} s, {left:.1} GB were free; {who}");
                was_held.get_or_insert(format!("{HELD_BACK}, {left:.1} GB were free; {who}"));
            } else {
                // Told once; such a job can still be ended as the last way out.
                cannot = true;
                eprintln!("quietly: cannot hold the job back: {}", io::Error::last_os_error());
            }
        } else if let Some(since) = held {
            let may = left > LEAST + EASE || (since.elapsed() > HOLD && left > AT_ONCE);
            if may
                && let Some(turn) = tries.turn()
                && job.slows(false)
            {
                (held, trial) = (None, Some((turn, Instant::now())));
                note.is(jobs::WORKS);
                eprintln!("quietly: goes on, {left:.1} GB are free");
            }
        }
        // The next held one may try when this one has shown what it takes.
        if trial.as_ref().is_some_and(|own| own.1.elapsed() > TRY) {
            trial = None;
        }
        if held.is_none() {
            worked += TICK;
        }
        low = if left < FLOOR { low.or(Some(Instant::now())) } else { None };
        // Held jobs give nothing back: when all stand and the room stays under `AT_ONCE`, nobody
        // would ever go on. Then one of them ends too, and may ask again.
        tight = match (held.is_some() && left < AT_ONCE, tight) {
            (true, since) => since.or(Some(Instant::now())),
            (false, _) => None,
        };
        let is_late = longest.is_some_and(|own| worked > own);
        let is_low = low.is_some_and(|own| own.elapsed() > LOW);
        let is_stuck = tight.is_some_and(|own| own.elapsed() > STUCK);
        let is_out = (held.is_some() || cannot) && is_low || is_stuck;
        if is_late || is_out {
            // One at a time: who ends gives memory back, and the others look again.
            let turn = tries.turn();
            if turn.is_none() && !is_late {
                sleep(TICK);
                continue;
            }
            eprintln!(
                "quietly: ended after {} s, {left:.1} GB were free",
                began.elapsed().as_secs()
            );
            job.slows(false);
            job.ends();
            let own = child.wait()?;
            if is_out {
                sleep(LOW);
            }
            return Ok(ended((!is_out).then_some(own), was_held, was_half));
        }
        sleep(TICK);
    }
}

const HELD_BACK: &str = "held back for memory";
const HALF: &str = "on half of the cores beside the user's program";

/// How a job ended, what happened to it meanwhile, and what it used.
struct Ended {
    /// None: for memory.
    own: Option<ExitStatus>,
    notes: Vec<String>,
    used: Option<(f64, u64)>,
}

/// Run a build that is still at the gate: with little memory left the next one comes forward only
/// when this one has shown how much it takes. It is guarded from its first moment.
fn builds(mut command: Command, turns: &Turns, note: &Note) -> io::Result<Ended> {
    let grows = if free() < 2.0 * BUILD_NEEDS { GROWS } else { Duration::ZERO };
    let (began, mut child) = (Instant::now(), command.spawn()?);
    let job = Job::of(child.as_raw_handle().cast())?;
    guards(&job, &mut child, began, None, Some((turns, grows)), note)
}

/// Windows has more than 255 of them; what is no success must not become one.
fn answer(code: Option<i32>) -> ExitCode {
    code.and_then(|own| u8::try_from(own).ok()).unwrap_or(1).into()
}

fn standalone(word: Option<&OsStr>, count: usize) -> Option<Result<&str, String>> {
    let option = word?.to_str()?;
    if !matches!(option, "--help" | "-h" | "--version" | "status") {
        return None;
    }
    Some(if count == 1 { Ok(option) } else { Err(format!("quietly {option} takes no arguments")) })
}

#[test]
fn only_standalone_queries_reject_arguments() {
    for word in ["status", "--help", "-h", "--version"] {
        let first = Some(OsStr::new(word));
        assert_eq!(standalone(first, 1), Some(Ok(word)));
        assert!(matches!(standalone(first, 2), Some(Err(_))));
    }
    for word in ["build", "look", "unseen", "picture", "cargo"] {
        assert_eq!(standalone(Some(OsStr::new(word)), 3), None);
    }
}

fn requested_turn(
    words: &mut std::iter::Peekable<impl Iterator<Item = std::ffi::OsString>>,
) -> (Option<Turn>, bool) {
    let mut turn = words.peek().and_then(|own| Turn::named(own));
    // Keep this before --long makes a picture and a hidden tour the same queue entry.
    let unseen = turn == Some(Turn::Unseen);
    if turn.is_some() {
        words.next();
    }
    if let Some(own) = turn.zip(words.peek()).and_then(|(turn, own)| turn.lasts(own)) {
        words.next();
        turn = Some(own);
    }
    (turn, unseen)
}

fn main() -> ExitCode {
    let mut words = std::env::args_os().skip(1).peekable();
    if words.peek().is_some_and(|own| own == "unseen") {
        return match unseen::runs(HIDDEN) {
            Ok(own) => answer(Some(own as i32)),
            Err(why) => {
                eprintln!("quietly: no desktop of its own: {why}");
                ExitCode::from(127)
            }
        };
    }
    let count = words.len();
    if count == 0 {
        println!("{}", status::HELP);
        return ExitCode::from(2); // a script that lost its command must not count as done
    }
    if let Some(query) = standalone(words.peek().map(|word| word.as_os_str()), count) {
        match query {
            Ok("status") => print!("{}", status::status(free(), LEAST)),
            Ok("--version") => println!("quietly {}", env!("CARGO_PKG_VERSION")),
            Ok(_) => println!("{}", status::HELP),
            Err(why) => {
                eprintln!("{why}");
                return ExitCode::from(2);
            }
        }
        return ExitCode::SUCCESS;
    }
    let (mut turn, unseen) = requested_turn(&mut words);
    let words: Vec<_> = words.collect();
    let Some((name, more)) = words.split_first() else {
        eprintln!("quietly: which command? See quietly --help");
        return ExitCode::from(2);
    };
    if turn == Some(Turn::Build) && card::uses(&words) {
        eprintln!("quietly: it draws on the graphics card, so it waits as a picture does");
        turn = Some(Turn::Drawing);
    }
    let (asked, began) = (told::now(), Instant::now());
    let tells = |waited: Duration, ended: String, notes: Vec<String>, used| {
        let (turn, command) = (turn.map_or("no turn asked", Turn::name), words.clone());
        let worked = began.elapsed().saturating_sub(waited);
        let asked = asked.clone();
        told::Line { asked, turn, waited, worked, ended, notes, used, command }.writes();
    };
    // It is there until this function ends, just before the turn does.
    let note = turn.map(|own| {
        let places = own.places().map_or(&[][..], turns::Places::all);
        Note::new(own.name(), places, record::took(own.name(), &words), &words)
    });
    let has_it = turn.zip(note.as_ref()).map(|(own, note)| waits(own, note));
    let turns = match has_it.transpose() {
        Ok(own) => own,
        Err(why) => {
            eprintln!("quietly: no turn: {why}");
            tells(began.elapsed(), "no turn".into(), Vec::new(), None);
            return ExitCode::from(NO_TURN);
        }
    };
    let waited = began.elapsed();
    if turn.is_none_or(Turn::steps_back) {
        steps_back(turn.is_none());
    }
    let mut command = Command::new(name);
    command.args(more);
    if unseen && let Err(why) = settings::isolate(&mut command) {
        eprintln!("quietly: cannot isolate unseen settings: {why}");
        tells(waited, format!("did not start: {why}"), Vec::new(), None);
        return ExitCode::from(127);
    }
    // Named here, PATH is searched first: "bash" is else the one of Windows and not Git's.
    if let Some(own) = std::env::var_os("PATH") {
        command.env("PATH", own);
    }
    if turn.is_some_and(|own| own != Turn::Build) {
        store::gives(&mut command);
    }
    let ended = match (turn, &turns, &note) {
        (Some(own), Some(turns), Some(note)) if own.steps_back() => builds(command, turns, note),
        (Some(own), _, Some(note)) => looks(command, own.longest(), note),
        _ => command.status().map(|own| Ended { own: Some(own), notes: Vec::new(), used: None }),
    };
    match ended {
        Ok(Ended { own: Some(own), notes, used }) => {
            let code =
                own.code().map_or("ended from outside".into(), |own| format!("exit code {own}"));
            tells(waited, code, notes, used);
            answer(own.code())
        }
        // Like no turn: who asked may ask again.
        Ok(Ended { own: None, notes, used }) => {
            tells(waited, "ended for memory".into(), notes, used);
            ExitCode::from(NO_TURN)
        }
        Err(why) => {
            eprintln!("{}: {why}", name.to_string_lossy());
            tells(waited, format!("did not start: {why}"), Vec::new(), None);
            ExitCode::from(127)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_takes_long_leaves_the_first_place_to_the_others() {
        let lasts = |own: Turn, word: &str| own.lasts(OsStr::new(word)).map(Turn::name);
        assert_eq!(lasts(Turn::Picture, LONG), Some("long"));
        assert_eq!(lasts(Turn::Unseen, LONG), Some("long"));
        assert_eq!(lasts(Turn::Unseen, HOUR), Some("unseen for an hour"));
        assert_eq!(lasts(Turn::Picture, HOUR), None, "only a tour lasts an hour");
        assert_eq!(lasts(Turn::Build, LONG), None);
        for own in [Turn::Long, Turn::Hour, Turn::Drawing] {
            assert_eq!(own.places(), Some(Places::Second));
        }
        for own in [Turn::Picture, Turn::Unseen] {
            assert_eq!(own.places(), Some(Places::Both));
        }
    }

    #[test]
    fn half_of_the_cores_the_last_ones() {
        assert_eq!(share(0b1111), 0b1100);
        assert_eq!(share(0b1_0110), 0b1_0000);
        assert_eq!(share(0b1), 0b1);
    }

    #[test]
    fn the_free_memory_is_a_part_of_this_computers() {
        assert!((0.1..4096.0).contains(&free()));
    }

    #[test]
    fn a_job_ends_what_it_holds() {
        let mut child = Command::new("ping").args(["-n", "30", "127.0.0.1"]).spawn().unwrap();
        Job::made(child.as_raw_handle().cast(), None).unwrap().ends();
        assert!(!child.wait().unwrap().success());
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetProcessTimes(own: Handle, a: *mut u64, b: *mut u64, c: *mut u64, d: *mut u64) -> i32;
    }

    /// Tenths of a microsecond that the processor has worked for it.
    fn worked(child: &Child) -> u64 {
        let (mut a, mut b, mut inside, mut own) = (0, 0, 0, 0);
        let process = child.as_raw_handle().cast();
        // SAFETY: the child is held by the caller, and Windows writes one number into each of the
        // four.
        unsafe { GetProcessTimes(process, &mut a, &mut b, &mut inside, &mut own) };
        inside + own
    }

    #[test]
    fn a_job_that_is_held_back_all_but_stands_and_goes_on_then() {
        // A loop that does nothing else than use one core.
        let busy = ["/c", "for /L %i in (1,1,2000000000) do @rem"];
        // With the usual class: the tests themselves may run with the low one, beside builds.
        let mut command = Command::new("cmd");
        std::os::windows::process::CommandExt::creation_flags(&mut command, NORMAL);
        let child = command.args(busy).spawn().unwrap();
        let job = Job::made(child.as_raw_handle().cast(), None).unwrap();
        let during = |span: Duration| {
            let before = worked(&child);
            sleep(span);
            worked(&child) - before
        };
        let free = during(Duration::from_secs(1));
        assert!(job.slows(true));
        sleep(Duration::from_millis(300));
        let held = during(Duration::from_secs(2));
        assert!(job.slows(false));
        let again = during(Duration::from_secs(1));
        job.ends();
        assert!(free > 5_000_000, "it worked {free} of 10,000,000");
        assert!(held * 20 < free, "held it worked {held} in two seconds, free {free} in one");
        assert!(again * 2 > free, "it goes on: {again} after {free}");
    }

    /// By hand before an installation: `QUIETLY_HOLDS="<program> <words>"`, a viewer that draws one
    /// picture. It is held in the middle of its work for some seconds and must still end well.
    #[test]
    #[ignore = "needs a viewer and a graphics card"]
    fn a_viewer_that_is_held_while_it_draws_still_ends_well() {
        let line = std::env::var("QUIETLY_HOLDS").expect("QUIETLY_HOLDS names the program");
        let mut words = line.split('|');
        let mut child = Command::new(words.next().unwrap()).args(words).spawn().unwrap();
        let job = Job::made(child.as_raw_handle().cast(), None).unwrap();
        for wait in [3, 2, 2] {
            sleep(Duration::from_secs(wait));
            assert!(job.slows(true));
            sleep(Duration::from_secs(5));
            assert!(job.slows(false));
        }
        assert!(child.wait().unwrap().success());
    }

    #[test]
    fn a_job_tells_what_it_used_and_which_programs_it_holds() {
        // No program has it, and no other chat that tests at the same time.
        let number = u32::MAX - std::process::id();
        let busy = ["/c", "for /L %i in (1,1,2000000000) do @rem"];
        let child = Command::new("cmd").args(busy).spawn().unwrap();
        let job = Job::made(child.as_raw_handle().cast(), Some(number)).unwrap();
        sleep(Duration::from_secs(3));
        let (gb, seconds) = job.used().unwrap();
        let held = job::holds(number);
        job.ends();
        assert!(gb > 0.0001 && gb < 1.0 && seconds < 5, "{gb} GB, {seconds} s");
        assert!(held.contains(&child.id()), "{held:?}");
        assert_eq!(job::holds(number - 1), [number - 1]);
    }

    #[test]
    fn one_held_job_at_a_time_has_the_turn() {
        let name = format!("anno_quietly_test_{}", std::process::id());
        let (here, other) = (Tries::new(&name), name.clone());
        let turn = here.turn().expect("nobody has it");
        let taken = std::thread::spawn(move || Tries::new(&other).turn().is_some());
        assert!(!taken.join().unwrap(), "another one would go on at the same time");
        drop(turn);
        let free = std::thread::spawn(move || Tries::new(&name).turn().is_some());
        assert!(free.join().unwrap());
    }
}
