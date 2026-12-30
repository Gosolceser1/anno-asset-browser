//! The job that runs, one at a time in a thread of its own, and the line at the bottom of the
//! window that tells how far it is and how it ended (app/job_bar.py).
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use anno_files::extract::Progress;

use super::Reporter;
use super::bars::Line;
use super::does::Does;
use super::extract::Act;
use super::look::{Font, Letters, Theme};
use super::part::{Brush, Kind, Part, Side};
use super::report;
use super::status::plain;
use crate::system::Rect;
use crate::taskbar::Taskbar;
use crate::window::say;

const SEEN: usize = 200; // files that the list gets at once while a job runs
const TOLD_EVERY: Duration = Duration::from_millis(80);
const LONG: i32 = 200; // of the progress
/// While it is not known how much there is to do a piece goes to and fro (ttk::progressbar).
const PIECE: i32 = 30;
const THERE_AND_BACK: f32 = 1.2; // seconds

/// How a job ended.
#[derive(Default)]
pub struct End {
    /// What follows its name in the line.
    pub details: String,
    pub lines: Vec<String>,
    /// Each file that was written, when they are to be listed.
    pub files: Vec<String>,
    pub has_problems: bool,
    pub is_stopped: bool,
    /// It has more to say than that it was done.
    pub tells: bool,
    /// Its folder is not opened by itself.
    pub stays: bool,
    /// A page that is shown when it is done.
    pub opens: Option<PathBuf>,
    /// A picture that was made of an object: the file of the object, and the picture.
    pub draws: Option<(String, PathBuf)>,
    /// The numbers for another program (`--json`).
    pub numbers: String,
}

/// What its thread has to say.
pub enum Word {
    /// So much, and of what.
    Goes(Progress, &'static str),
    /// These files were written, a line for each.
    Lists(String),
    /// A line of what it does, as soon as it is known.
    Says(String),
    /// The number of the job, and how it ended.
    Ended(u64, Result<End, String>),
}

/// What a job gets to work with.
pub struct Works {
    pub stop: Arc<AtomicBool>,
    /// The job has no way to hear `stop`: the window lets go of it at once then.
    deaf: Arc<AtomicBool>,
    /// None: the program runs without a window.
    reporter: Option<Reporter>,
    /// Nothing is told until the end: another program reads the answer.
    is_quiet: bool,
    last: Mutex<Option<Instant>>,
    /// What was written since then.
    listed: Mutex<Vec<String>>,
}

impl Works {
    pub fn alone() -> Self {
        Self {
            stop: Arc::default(),
            deaf: Arc::default(),
            reporter: None,
            is_quiet: false,
            last: Mutex::default(),
            listed: Mutex::default(),
        }
    }

    pub fn quiet() -> Self {
        Self { is_quiet: true, ..Self::alone() }
    }

    /// Tell how far it is; more often than anyone can see it is passed over.
    pub fn goes(&self, own: Progress) {
        self.tells(own, "files");
    }

    /// The same for so many of *what*.
    pub fn counts(&self, done: usize, all: usize, what: &'static str) {
        self.tells(Progress { done, all, ..Progress::default() }, what);
    }

    /// That file is written; the window hears of it with the next word on how far it is.
    pub fn lists(&self, line: String) {
        if self.reporter.is_some() {
            self.listed.lock().unwrap_or_else(|own| own.into_inner()).push(line);
        }
    }

    /// Tell this line now, and not when all is done.
    pub fn says(&self, line: String) {
        if self.is_gone() {
            return;
        }
        match &self.reporter {
            Some(own) => own.works(Word::Says(line)),
            None if self.is_quiet => {}
            None => say(&line),
        }
    }

    /// For what still happens when the job itself is done: it is said in the line of the window.
    pub fn later(&self) -> impl Fn(String) + Send + 'static {
        let reporter = self.reporter.clone();
        move |what| reporter.iter().for_each(|own| own.says(what.clone()))
    }

    pub fn is_stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    /// What this job calls takes no word to stop. Stop then ends it for the window at once, as
    /// the Python window does; what it still finds is thrown away.
    pub fn cannot_stop(&self) {
        self.deaf.store(true, Ordering::Relaxed);
    }

    /// The window has let go of it: it tells nothing any more.
    fn is_gone(&self) -> bool {
        self.deaf.load(Ordering::Relaxed) && self.is_stopped()
    }

    fn tells(&self, own: Progress, what: &'static str) {
        if self.is_gone() {
            return; // the next job has the line now
        }
        let mut last = self.last.lock().unwrap_or_else(|own| own.into_inner());
        if own.done == own.all || last.is_none_or(|own| own.elapsed() >= TOLD_EVERY) {
            *last = Some(Instant::now());
            self.reporter.iter().for_each(|desk| desk.works(Word::Goes(own, what)));
            let new =
                std::mem::take(&mut *self.listed.lock().unwrap_or_else(|own| own.into_inner()));
            if !new.is_empty() {
                // Nobody reads more in that time.
                let new = new[new.len().saturating_sub(SEEN)..].join("\n");
                self.reporter.iter().for_each(|desk| desk.works(Word::Lists(new.clone())));
            }
        }
    }
}

struct Running {
    /// As it was called when it began: what happens at its end goes by that.
    called: String,
    /// The same as a title, for the line at the bottom.
    name: String,
    since: Instant,
    stop: Arc<AtomicBool>,
    deaf: Arc<AtomicBool>,
    number: u64,
    thread: JoinHandle<()>,
}

/// What the line at the bottom offers.
#[derive(Clone, Copy, Default, PartialEq)]
enum Offers {
    #[default]
    Nothing,
    /// To stop it; true: its messages are not open.
    Stop(bool),
    /// It ended; true: there is a folder to open.
    Ended(bool),
    /// A file was saved, that can be shown.
    Saved,
}

/// Where its files are: the folder, and those of the game that it was about.
pub type Made = (PathBuf, Vec<String>);

#[derive(Default)]
pub struct Jobs {
    now: RefCell<Option<Running>>,
    /// How many jobs have begun: a late answer of one that was let go is known by its number.
    begun: Cell<u64>,
    offers: Cell<Offers>,
    text: RefCell<String>,
    share: Cell<Option<f32>>,
    pub made: RefCell<Option<Made>>,
    pub taskbar: Taskbar,
    pub saved: RefCell<PathBuf>,
    /// Where the progress and the text stand.
    places: Cell<[Rect; 2]>,
}

/// Windows does not go to sleep while this thread is there.
pub fn stays_awake() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetThreadExecutionState(how: u32) -> u32;
    }
    unsafe { SetThreadExecutionState(0x8000_0001) }; // ES_CONTINUOUS, ES_SYSTEM_REQUIRED
}

impl Jobs {
    pub fn runs(&self) -> bool {
        self.now.borrow().is_some()
    }

    /// Its name, while it runs.
    pub fn name(&self) -> Option<String> {
        self.now.borrow().as_ref().map(|own| own.name.clone())
    }

    /// What it was called when it began, while it runs. `name` begins with a capital letter and is
    /// for the eye: compared with the name of a job it is never the same.
    pub fn called(&self) -> Option<String> {
        self.now.borrow().as_ref().map(|own| own.called.clone())
    }

    /// Begin *work*; *made*: where its files go, None: it writes none.
    pub fn starts(
        &self,
        name: &str,
        made: Option<Made>,
        reporter: Reporter,
        work: impl FnOnce(&Works) -> Result<End, String> + Send + 'static,
    ) {
        let called = name.to_string();
        let mut letters = name.chars();
        let name = letters.next().map(|own| own.to_uppercase().chain(letters).collect::<String>());
        let name = name.unwrap_or_default();
        let (stop, deaf) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
        let number = self.begun.get() + 1;
        self.begun.set(number);
        let works = Works {
            stop: stop.clone(),
            deaf: deaf.clone(),
            reporter: Some(reporter.clone()),
            ..Works::alone()
        };
        *self.text.borrow_mut() = format!("{name}…");
        self.share.set(None);
        self.offers.set(Offers::Stop(made.is_some()));
        self.made.replace(made);
        let thread = thread::spawn(move || {
            stays_awake();
            let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(&works)));
            let ended = ended.unwrap_or_else(|_| Err("the job stopped with an error".into()));
            reporter.works(Word::Ended(number, ended));
        });
        let since = Instant::now();
        self.now.replace(Some(Running { called, name, since, stop, deaf, number, thread }));
    }

    pub fn goes(&self, own: Progress, what: &str) {
        if let Some(now) = &*self.now.borrow()
            && !now.stop.load(Ordering::Relaxed)
        {
            self.share.set((own.all > 0).then_some(own.done as f32 / own.all as f32));
            *self.text.borrow_mut() = report::progress(&now.name, (own, what), now.since.elapsed());
        }
    }

    /// It runs, and how much there is to do is not known: its line moves by itself.
    pub fn waits(&self) -> bool {
        self.share.get().is_none() && self.runs()
    }

    /// How much of it is done, of one; None: not known.
    pub fn share(&self) -> Option<f32> {
        self.share.get()
    }

    pub fn stops(&self) {
        if let Some(own) = &*self.now.borrow() {
            own.stop.store(true, Ordering::Relaxed);
            *self.text.borrow_mut() = format!("Stopping: {}…", own.name);
        }
    }

    /// The job that runs was told to stop and cannot hear it: its number.
    pub fn is_deaf(&self) -> Option<u64> {
        let now = self.now.borrow();
        let own = now.as_ref()?;
        let is_deaf = own.deaf.load(Ordering::Relaxed) && own.stop.load(Ordering::Relaxed);
        is_deaf.then_some(own.number)
    }

    /// Whether the job of that number is the one that runs; not one that was let go before.
    pub fn is_now(&self, number: u64) -> bool {
        self.now.borrow().as_ref().is_some_and(|own| own.number == number)
    }

    /// Stop it and wait until it has: no file is left half written. One that cannot hear the
    /// stop only reads and is not waited for, or the window would stand still until it is through.
    pub fn ends_now(&self) {
        self.stops();
        if let Some(own) = self.now.take()
            && !own.deaf.load(Ordering::Relaxed)
        {
            // How it ended does not count any more.
            let _ = own.thread.join();
        }
        self.share.set(None);
    }

    /// It ended; what the line says now, and how long it took.
    pub fn ended(&self, own: &Result<End, String>) -> (String, Duration) {
        let Some(now) = self.now.take() else { return Default::default() };
        // A late word of a job that was let go must not put its share back on the task bar.
        self.share.set(None);
        let (name, took) = (now.name, now.since.elapsed());
        let text = match own {
            Err(why) => format!("{name} did not finish: {}", plain(why)),
            Ok(own) => {
                let how = match (own.is_stopped, own.has_problems) {
                    (true, _) => "Stopped",
                    (_, true) => "Ended with problems",
                    _ => "Done",
                };
                format!("{how}: {name}{} · {:.1} s", own.details, took.as_secs_f64())
            }
        };
        let folder = self.made.borrow().as_ref().map(|own| own.0.is_dir());
        // Without a folder its messages are open and tell the same.
        self.offers.set(folder.map_or(Offers::Nothing, Offers::Ended));
        self.text.borrow_mut().clone_from(&text);
        (text, took)
    }

    /// *what* was saved there; false: a job runs, and its line stays.
    pub fn saved(&self, what: &str, to: &Path) -> bool {
        if self.runs() {
            return false;
        }
        let name = to.file_name().unwrap_or_default().to_string_lossy();
        let folder = to.parent().unwrap_or(Path::new("")).display();
        *self.text.borrow_mut() = format!("{what}: {name} in {folder}");
        self.saved.replace(to.to_path_buf());
        self.offers.set(Offers::Saved);
        true
    }

    pub fn shuts(&self) {
        if !self.runs() {
            self.offers.set(Offers::Nothing);
        }
    }

    /// Put its line at the bottom of *whole*; what is free above it.
    pub fn lay(
        &self,
        parts: &mut Vec<Part>,
        (letters, theme): (&Letters, &Theme),
        whole: Rect,
    ) -> Rect {
        let buttons: &[(&str, Act)] = match self.offers.get() {
            Offers::Nothing => return whole,
            Offers::Stop(false) => &[("Stop", Act::Stop)],
            Offers::Stop(true) => &[("Details", Act::Details), ("Stop", Act::Stop)],
            Offers::Saved => &[("×", Act::Shut), ("Show in folder", Act::ShowsSaved)],
            Offers::Ended(false) => &[("×", Act::Shut), ("Details", Act::Details)],
            Offers::Ended(true) => {
                &[("×", Act::Shut), ("Details", Act::Details), ("Open folder", Act::OpenMade)]
            }
        };
        let place = Rect { top: whole.bottom - letters.high - 7, ..whole };
        parts.push(Part::new(place, Kind::Fill(theme.bar), "", None));
        let rule = Rect { bottom: place.top + 1, ..place };
        parts.push(Part::new(rule, Kind::Fill(theme.line), "", None));
        let (left, right) = (whole.left + 8, whole.right - 8);
        let mut line = Line { parts, letters, left, right, top: place.top + 4 };
        for (text, act) in buttons {
            line.end(Kind::Button, text, Some(Does::Extract(*act)));
            line.right -= 6;
        }
        let (top, bottom) = (line.top, line.top + letters.high);
        let is_running = matches!(self.offers.get(), Offers::Stop(_));
        let long = if is_running { letters.scaled(LONG) } else { 0 };
        let progress = Rect { left, top, right: left + long, bottom };
        let text = if is_running { progress.right + 10 } else { left };
        self.places.set([progress, Rect { left: text, top, right: line.right - 6, bottom }]);
        Rect { bottom: place.top, ..whole }
    }

    /// Which piece of a line that is *long* is full.
    fn piece(&self, long: i32, own: i32) -> [i32; 2] {
        if let Some(share) = self.share.get() {
            return [0, (long as f32 * share) as i32];
        }
        let since = self.now.borrow().as_ref().map_or(0.0, |own| own.since.elapsed().as_secs_f32());
        let way = 1.0 - (since / THERE_AND_BACK).fract().mul_add(2.0, -1.0).abs();
        let from = ((long - own).max(0) as f32 * way) as i32;
        [from, (from + own).min(long)]
    }

    /// What changes all the time is no part: nothing has to be laid out again for it.
    pub fn draw(&self, on: &Brush) {
        if self.offers.get() == Offers::Nothing {
            return;
        }
        let [progress, text] = self.places.get();
        if progress.right > progress.left {
            let high = on.letters.line / 2;
            let top = (progress.top + progress.bottom - high) / 2;
            let place = Rect { top, bottom: top + high, ..progress };
            on.frame(place, on.theme.line, on.theme.field);
            let [from, to] = self.piece(place.right - place.left - 2, on.letters.scaled(PIECE));
            let (left, right) = (place.left + 1 + from, place.left + 1 + to);
            let done = Rect { left, top: top + 1, right, bottom: place.bottom - 1 };
            on.fill(done, on.theme.accent);
        }
        // While nobody knows how much there is to do, the seconds count (as in the Python window).
        let waited = self.now.borrow().as_ref().and_then(|own| {
            let counts = self.share.get().is_none() && !own.stop.load(Ordering::Relaxed);
            counts.then(|| own.since.elapsed().as_secs())
        });
        let said = match waited {
            Some(seconds) => format!("{} {seconds} s", self.text.borrow()),
            None => self.text.borrow().clone(),
        };
        on.text(&said, text, Font::Usual, on.theme.soft, Side::Left);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The box after a job, and the line at the bottom, go by the name that the job was begun with:
    /// "Launch Blender" was once compared with "launch Blender", and the line stayed for ever.
    #[test]
    fn a_job_is_known_by_the_name_it_was_begun_with() {
        let (news, hears) = std::sync::mpsc::channel();
        let jobs = Jobs::default();
        jobs.starts("launch Blender", None, Reporter { news, desk: 0 }, |_| Ok(End::default()));
        assert_eq!(jobs.called().as_deref(), Some("launch Blender"));
        assert_eq!(jobs.name().as_deref(), Some("Launch Blender"));
        assert!(hears.recv().is_ok());
        assert!(jobs.ended(&Ok(End::default())).0.starts_with("Done: Launch Blender"));
        assert_eq!(jobs.called(), None);
    }
}
