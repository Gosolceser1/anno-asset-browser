//! How long each step of opening an object took, from the thread that reads it to its first picture on the screen: one
//! line in the journal for each object, and `--check --steps` tells every step, to see what the next saving is.
use std::cell::RefCell;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};

use anno_render::program::{Spent, spent};

use crate::system::Pointer;

/// One request clock shared across workers. A worker reports its own intervals only.
/// These lines never include the user's input path or game folder.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ModSteps(Option<ModClock>);

#[derive(Clone, Copy, Debug)]
struct ModClock {
    id: u32,
    start: Instant,
    since: Instant,
    worker: &'static str,
    game: Option<anno_files::game::Which>,
}

impl ModSteps {
    pub fn start(worker: &'static str) -> Self {
        Self::enabled(worker, std::env::args().any(|arg| arg == "--steps"))
    }

    fn enabled(worker: &'static str, yes: bool) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(1);
        Self(yes.then(|| {
            let start = Instant::now();
            ModClock { id: NEXT.fetch_add(1, Relaxed), start, since: start, worker, game: None }
        }))
    }

    pub fn worker(mut self, worker: &'static str) -> Self {
        if let Some(clock) = self.0.as_mut() {
            clock.worker = worker;
            clock.since = Instant::now();
        }
        self
    }

    pub fn game(&mut self, which: anno_files::game::Which) {
        if let Some(clock) = self.0.as_mut() {
            clock.game = Some(which);
        }
    }

    fn line(&mut self, stage: &'static str, counts: impl FnOnce() -> String) -> Option<String> {
        use anno_files::game::Which;
        let clock = self.0.as_mut()?;
        let now = Instant::now();
        let ms = now.duration_since(clock.since).as_secs_f64() * 1000.0;
        let elapsed = now.duration_since(clock.start).as_secs_f64() * 1000.0;
        clock.since = now;
        let game = match clock.game {
            None => "",
            Some(Which::Anno117) => " game=117",
            Some(Which::Anno1800) => " game=1800",
        };
        Some(format!(
            "MOD_STEPS id={} worker={} stage={stage} ms={ms:.3} elapsed_ms={elapsed:.3}{game} {}",
            clock.id,
            clock.worker,
            counts()
        ))
    }

    pub fn failed(&mut self, stage: &'static str) {
        self.mark(stage, || "ok=false".into());
    }

    pub fn mark(&mut self, stage: &'static str, counts: impl FnOnce() -> String) {
        if let Some(line) = self.line(stage, counts) {
            crate::window::say(&line);
            if let Some(clock) = self.0.as_mut() {
                clock.since = Instant::now();
            }
        }
    }
}

#[cfg(test)]
mod mod_steps_tests {
    use super::ModSteps;
    use anno_files::game::Which;

    #[test]
    fn tracing_is_lazy_and_each_worker_keeps_the_request_and_game() {
        let mut off = ModSteps::enabled("match", false);
        assert!(off.line("prepare", || panic!("unexpected count")).is_none());
        for game in [Which::Anno117, Which::Anno1800] {
            let mut trace = ModSteps::enabled("match", true);
            let first = trace.line("prepare", || "mods=1".into()).unwrap();
            trace.game(game);
            let mut shelf = trace.worker("shelf");
            let next = shelf.line("changes", || "touched=2".into()).unwrap();
            assert_eq!(first.split_whitespace().nth(1), next.split_whitespace().nth(1));
            assert!(next.contains(" worker=shelf stage=changes ms="));
            assert!(next.contains(" elapsed_ms="));
            let expected = if game == Which::Anno117 { "117" } else { "1800" };
            assert!(next.ends_with(&format!(" game={expected} touched=2")));
        }
    }
}

const SHADERS: &str = "shaders";
/// The steps that only people and what else moves on joints need.
const PEOPLE: [&str; 5] = [
    "what moves",
    "joining what moves",
    "how small what moves is",
    "who wears what",
    "simpler meshes of people",
];
/// Between the thread that reads and the one that draws.
pub const WAITS: &str = "waiting for the picture before";
const WAITED: [&str; 3] = [WAITS, GOES, COMES];
pub const GOES: &str = "the object before goes";
/// It was made on a thread of its own, and comes to the one that draws.
pub const COMES: &str = "coming to the screen";
/// Those of the first picture itself.
pub const FIRST: [&str; 3] = ["its movement", "its drawing", "to the screen"];
const LISTED: usize = 4; // steps of one part that are named
const LEAST: f64 = 10.0; // milliseconds that a named step took

/// One step: its milliseconds, and whether the thread that reads did it.
struct Took {
    name: &'static str,
    ms: f64,
    is_read: bool,
}

/// The steps in the order in which they came first.
struct Steps {
    path: String,
    begun: Instant,
    /// When the last step ended.
    since: Instant,
    /// Who takes the steps now: first who reads, then who draws.
    by: ThreadId,
    is_read: bool,
    /// What this thread had spent on shaders when the last step ended.
    spent: Spent,
    programs: u32,
    all: Vec<Took>,
    /// Its first picture is on the screen.
    is_opened: bool,
}

impl Steps {
    fn new() -> Self {
        let now = Instant::now();
        Self {
            path: String::new(),
            begun: now,
            since: now,
            by: thread::current().id(),
            is_read: true,
            spent: spent(),
            programs: 0,
            all: Vec::new(),
            is_opened: false,
        }
    }

    fn adds(&mut self, name: &'static str, took: f64) {
        match self.all.iter_mut().find(|own| own.name == name && own.is_read == self.is_read) {
            Some(known) => known.ms += took,
            None => self.all.push(Took { name, ms: took, is_read: self.is_read }),
        }
    }

    /// All since the last step was *name*, but for what the driver built meanwhile: that is a step of its own.
    fn ends(&mut self, name: &'static str) {
        let (now, spent) = (Instant::now(), spent());
        let shaders = (spent.time - self.spent.time).as_secs_f64() * 1000.0;
        self.programs += spent.programs - self.spent.programs;
        self.adds(name, ((now - self.since).as_secs_f64() * 1000.0 - shaders).max(0.0));
        if shaders > 0.0 {
            self.adds(SHADERS, shaders);
        }
        (self.since, self.spent) = (now, spent);
    }

    fn told(&self) -> String {
        let all: f64 = self.all.iter().map(|own| own.ms).sum();
        let each: Vec<_> =
            self.all.iter().map(|own| format!("{}={:.0}", own.name, own.ms)).collect();
        format!("STEPS {all:.0} ms: {}", each.join("; "))
    }

    /// One part: the time of the steps that are *among* it, and the longest of them by name.
    fn part(&self, title: &str, among: impl Fn(&Took) -> bool) -> String {
        let mut own: Vec<&Took> = self.all.iter().filter(|own| among(own)).collect();
        own.sort_by(|a, b| b.ms.total_cmp(&a.ms));
        let all: f64 = own.iter().map(|own| own.ms).sum();
        let long = own.iter().filter(|own| own.ms >= LEAST).take(LISTED);
        let long: Vec<_> = long.map(|own| format!("{} {:.0}", own.name, own.ms)).collect();
        let long = if long.is_empty() { String::new() } else { format!(" ({})", long.join(", ")) };
        format!("{title} {all:.0}{long}")
    }

    /// The line for the journal. Its parts do not overlap: together they are the whole.
    fn line(&self) -> String {
        let is_people = |own: &Took| PEOPLE.contains(&own.name);
        let is_first = |own: &Took| FIRST.contains(&own.name);
        let is_waited = |own: &Took| WAITED.contains(&own.name);
        let is_shaders = |own: &Took| own.name == SHADERS;
        let is_other =
            |own: &Took| !(is_people(own) || is_first(own) || is_waited(own) || is_shaders(own));
        let parts = [
            self.part("files read", |own| own.is_read && is_other(own)),
            self.part("people", is_people),
            self.part("waited", is_waited),
            self.part("scene made", |own| !own.is_read && is_other(own)),
            format!("{SHADERS} {:.0} of {} programs", self.ms_of(is_shaders), self.programs),
            self.part("first picture", is_first),
        ];
        let all = (self.since - self.begun).as_secs_f64() * 1000.0;
        format!("OPENED {} in {all:.0} ms: {}", self.path, parts.join("; "))
    }

    fn ms_of(&self, among: impl Fn(&Took) -> bool) -> f64 {
        self.all.iter().filter(|own| among(own)).map(|own| own.ms).sum()
    }
}

/// The steps of one object. They go with its model from the thread that reads to the one that draws.
#[derive(Clone)]
pub struct Times(Arc<Mutex<Steps>>);

impl Times {
    fn own(&self) -> MutexGuard<'_, Steps> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Default for Times {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(Steps::new())))
    }
}

thread_local! {
    /// Those of the object that this thread opens; None: it opens nothing.
    static NOW: RefCell<Option<Times>> = const { RefCell::new(None) };
}

/// An object is opened from now on, by this thread.
pub fn starts() {
    let own = Times::default();
    watches(&own);
    NOW.set(Some(own));
}

/// The steps of the object with that *path*, for its model.
pub fn of(path: &str) -> Times {
    OPENED.fetch_add(1, Relaxed);
    let is_mine = |own: &Times| own.own().by == thread::current().id();
    if !NOW.with_borrow(|own| own.as_ref().is_some_and(is_mine)) {
        starts(); // who opens it did not say so, or the last one is with the thread that draws
    }
    let own = NOW.with_borrow(|own| own.clone()).unwrap_or_default();
    own.own().path = path.into();
    own
}

/// This thread goes on with the object of those *times*: it makes its scene, or draws it.
pub fn goes_on(times: &Times) {
    let mut own = times.own();
    own.is_read = false;
    if own.by != thread::current().id() {
        (own.by, own.spent) = (thread::current().id(), spent());
    }
    drop(own);
    NOW.set(Some(times.clone()));
}

/// All since the last call was the step *name*.
#[track_caller]
pub fn took(name: &'static str) {
    NOW.with_borrow(|own| {
        let Some(own) = own else { return };
        let mut own = own.own();
        if own.by == thread::current().id() {
            own.ends(name);
        }
    });
    crate::turns::gives();
}

/// This thread has done its part, whatever came of it: only the model knows the times now. A thread that stays would keep
/// them until its next object, and `watches` could not see that an object was given up.
pub fn leaves() {
    NOW.set(None);
}

/// Its first picture is on the screen: the line for the journal. None: that was told, or it is no object of a game.
pub fn opened() -> Option<String> {
    let own = NOW.take()?;
    let mut own = own.own();
    own.is_opened = true;
    (!own.path.is_empty()).then(|| own.line())
}

/// All steps together and each, of the object that was opened last, and the most memory so far.
pub fn told() -> String {
    let steps = NOW.take().map_or_else(|| "STEPS none".into(), |own| own.own().told());
    format!("{steps}\nMEMORY {} MB at most", most_memory())
}

/// How many objects were opened, for work that is only done until the next one is.
static OPENED: AtomicU32 = AtomicU32::new(0);

pub fn many() -> u32 {
    OPENED.load(Relaxed)
}

/// The window whose thread is asked whether it answers while an object opens; 0: none.
static WINDOW: AtomicIsize = AtomicIsize::new(0);
const ASKS: Duration = Duration::from_millis(10); // from one question to the next
const AFTER: Duration = Duration::from_secs(1); // it goes on so long after the first picture
const LONGEST: Duration = Duration::from_secs(60);
const STUCK: f64 = 50.0; // milliseconds without an answer that are told
const PATIENCE: u32 = 20_000; // milliseconds for one answer

pub fn asks(window: Pointer) {
    WINDOW.store(window as isize, Relaxed);
}

/// The user calls it a freeze when the window itself stands still: from a thread of its own it is asked again and again
/// until a second after the first picture, and the longest wait is told.
fn watches(times: &Times) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SendMessageTimeoutW(
            window: Pointer,
            kind: u32,
            word: usize,
            long: isize,
            how: u32,
            most: u32,
            answer: *mut usize,
        ) -> isize;
    }
    let window = WINDOW.load(Relaxed);
    if window == 0 {
        return; // a check, a test, or the first object that came with the program
    }
    let (times, begun) = (Arc::downgrade(&times.0), Instant::now());
    let asks = move || {
        let (mut longest, mut at, mut path) = (0.0, 0.0, String::new());
        let mut ends = begun + LONGEST;
        while Instant::now() < ends {
            let asked = Instant::now();
            let mut answer = 0;
            // SAFETY: WM_NULL does nothing, also to a window that is gone; one number is written.
            unsafe { SendMessageTimeoutW(window as Pointer, 0, 0, 0, 0, PATIENCE, &mut answer) };
            let took = asked.elapsed().as_secs_f64() * 1000.0;
            if took > longest {
                (longest, at) = (took, (asked - begun).as_secs_f64());
            }
            // Without its model, which could not be read or was never drawn, it is over too.
            let is_over = times.upgrade().is_none_or(|own| {
                // Only the thread that reads still knows it, and this one: its model was not read, or nobody wants it.
                let is_left = Arc::strong_count(&own) == 2;
                let own = Times(own);
                let own = own.own();
                path.clone_from(&own.path);
                own.is_opened || (is_left && !path.is_empty())
            });
            if is_over {
                ends = ends.min(Instant::now() + AFTER);
            }
            thread::sleep(ASKS);
        }
        if longest >= STUCK && !path.is_empty() {
            crate::journal::notes(&format!(
                "LATE window: it gave no answer for {longest:.0} ms, {at:.2} s after {path} was begun"
            ));
        }
    };
    // Without it the program only tells less.
    let _ = thread::Builder::new().name("asks the window".into()).spawn(asks);
}

/// The most that the program had for itself since it began, in MB; 0: Windows does not say it.
fn most_memory() -> usize {
    /// PROCESS_MEMORY_COUNTERS; the last of its numbers is the peak of what is promised to it.
    #[repr(C)]
    struct Counters {
        size: u32,
        faults: u32,
        numbers: [usize; 8],
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> Pointer;
        fn K32GetProcessMemoryInfo(process: Pointer, counters: *mut Counters, size: u32) -> i32;
    }
    let size = size_of::<Counters>() as u32;
    let mut own = Counters { size, faults: 0, numbers: [0; 8] };
    // SAFETY: the structure has the shape and the size that it says.
    let is_told = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut own, size) } != 0;
    if is_told { own.numbers[7] >> 20 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thread_that_leaves_keeps_no_times() {
        let times = Times::default();
        goes_on(&times);
        assert_eq!(Arc::strong_count(&times.0), 2);
        leaves();
        assert_eq!(Arc::strong_count(&times.0), 1);
    }

    #[test]
    fn a_step_that_comes_again_is_added_to_itself() {
        let mut own = Steps::new();
        for (name, took) in [("parts", 20.0), ("pictures", 300.4), ("parts", 5.0)] {
            own.adds(name, took);
        }
        assert_eq!(own.told(), "STEPS 325 ms: parts=25; pictures=300");
    }

    #[test]
    fn the_line_has_every_step_in_one_part() {
        let mut own = Steps::new();
        own.path = "a.cfg".into();
        own.adds("pictures", 30.0);
        own.adds("what moves", 12.0);
        own.is_read = false;
        own.adds(WAITS, 3.0);
        own.adds("pieces", 40.0);
        own.adds("streams", 2.0);
        own.adds(SHADERS, 50.0);
        own.adds("its drawing", 7.0);
        (own.programs, own.since) = (4, own.begun + Duration::from_millis(144));
        assert_eq!(
            own.line(),
            "OPENED a.cfg in 144 ms: files read 30 (pictures 30); people 12 (what moves 12); waited 3; scene made 42 \
             (pieces 40); shaders 50 of 4 programs; first picture 7"
        );
    }

    #[test]
    fn who_draws_goes_on_where_who_read_it_ended() {
        starts();
        let own = of("b.cfg");
        took("pictures");
        let line = thread::spawn(move || {
            goes_on(&own);
            took(WAITS);
            opened()
        });
        let line = line.join().unwrap().unwrap();
        assert!(line.starts_with("OPENED b.cfg in ") && line.contains("; waited "), "{line}");
        took("rest of reading"); // it is no longer this thread's
        assert!(!told().contains("rest of reading"));
        assert_eq!(opened(), None);
    }
}
