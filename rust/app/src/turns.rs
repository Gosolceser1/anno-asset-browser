//! Work of the thread that draws, done a little with every picture: it has a stack of its own (a
//! fiber of Windows), so it can stop in the middle of what it does and go on there with the next
//! picture. It stays in the same thread, so the card is the same and nothing has to be handed over.
//! What needs no card goes to a thread `beside` it meanwhile. OURS: the games bring what is new in
//! small bits of their own.
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, Location, catch_unwind, resume_unwind};
use std::ptr::{null, null_mut};
use std::rc::Rc;
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};

use crate::system::Pointer;

/// Bytes of its stack: a scene is made in one piece (as in `next_scene`).
const ROOM: usize = 8 << 20;
const AT_ONCE: usize = 64 << 10; // of them are there from the beginning
const NAP: Duration = Duration::from_millis(1);

// SAFETY: names, arguments and results as winbase.h of Windows declares them (a BOOL is an i32,
// a SIZE_T a usize).
#[link(name = "kernel32")]
unsafe extern "system" {
    fn IsThreadAFiber() -> i32;
    fn ConvertThreadToFiber(own: *const u8) -> Pointer;
    fn CreateFiberEx(
        at_once: usize,
        room: usize,
        how: u32,
        does: extern "system" fn(Pointer),
        own: *const u8,
    ) -> Pointer;
    fn SwitchToFiber(own: Pointer);
}

type Where = &'static Location<'static>;
type Work = Box<dyn FnOnce()>;

thread_local! {
    /// The one that draws, and the one that works. The second stays as long as the program: when a
    /// fiber goes, Windows ends what the libraries keep for it.
    static FIBERS: Cell<[Pointer; 2]> = const { Cell::new([null_mut(); 2]) };
    static WORK: RefCell<Option<Work>> = const { RefCell::new(None) };
    /// When the turn is over that the second one has now; None: it has none.
    static UNTIL: Cell<Option<Instant>> = const { Cell::new(None) };
    /// Between the beginning and the end of a work.
    static IS_BUSY: Cell<bool> = const { Cell::new(false) };
    /// It stopped because it waits for something, not because its turn was over.
    static WAITS: Cell<bool> = const { Cell::new(false) };
    /// When this turn began, and how long each turn was, with the place where it ended.
    static BEGAN: Cell<Option<Instant>> = const { Cell::new(None) };
    static TURNS: RefCell<Vec<(Duration, Where)>> = const { RefCell::new(Vec::new()) };
    /// Nobody wants it any more: it ends where it stopped.
    static IS_OFF: Cell<bool> = const { Cell::new(false) };
}

extern "system" fn works(_: Pointer) {
    loop {
        let work = WORK.with_borrow_mut(Option::take);
        // Its panic is caught in it: none may leave this function.
        work.into_iter().for_each(|own| own());
        IS_BUSY.set(false);
        stops();
    }
}

/// The one that draws goes on; comes back with the next turn.
fn stops() {
    // SAFETY: only called on the second fiber, so the first one is there and rests.
    unsafe { SwitchToFiber(FIBERS.get()[0]) };
}

/// As `stops`, in the middle of a work. When it is given up meanwhile, all that it has is dropped
/// as after a panic, which ends in `Making::begins`.
#[track_caller]
fn rests() {
    let (by, took) = (Location::caller(), BEGAN.get().map(|own| own.elapsed()));
    TURNS.with_borrow_mut(|own| own.extend(took.map(|took| (took, by))));
    stops();
    BEGAN.set(Some(Instant::now()));
    if IS_OFF.get() && !thread::panicking() {
        resume_unwind(Box::new("given up"));
    }
}

fn fibers() -> Result<[Pointer; 2], String> {
    let known = FIBERS.get();
    if !known[1].is_null() {
        return Ok(known);
    }
    // SAFETY: this thread is no fiber yet, and `works` never returns.
    let own = unsafe {
        if IsThreadAFiber() != 0 {
            return Err("the thread that draws is a fiber of somebody else".into());
        }
        let first = ConvertThreadToFiber(null());
        [first, CreateFiberEx(AT_ONCE, ROOM, 0, works, null())]
    };
    if own.contains(&null_mut()) {
        return Err("Windows gives no fiber".into());
    }
    FIBERS.set(own);
    Ok(own)
}

/// Whether this is the work, and not what draws.
fn is_turn() -> bool {
    UNTIL.get().is_some()
}

/// As `anno_render::pause` asks it.
fn pauses(is_waiting: bool) -> bool {
    if is_waiting {
        return waits();
    }
    gives();
    is_turn()
}

/// The longest turns of the last work, for a check: milliseconds, and the place where each ended.
pub fn longest(count: usize) -> Vec<String> {
    let mut all = TURNS.take();
    all.sort_by_key(|own| std::cmp::Reverse(own.0));
    let own = all.iter().take(count);
    let one = |(took, by): &(Duration, Where)| {
        let file = by.file().rsplit(['/', '\\']).next().unwrap_or_default();
        format!("{:.1} to {file}:{}", took.as_secs_f64() * 1000.0, by.line())
    };
    own.map(one).collect()
}

/// The picture may go on when this turn is over. Does nothing outside of such a work.
#[track_caller]
pub fn gives() {
    if UNTIL.get().is_some_and(|own| Instant::now() >= own) {
        rests();
    }
}

/// The same at once, as there is nothing to do but to wait. False: nobody else could go on, so the
/// caller has to wait itself.
#[track_caller]
pub fn waits() -> bool {
    if is_turn() {
        WAITS.set(true);
        rests();
    }
    is_turn()
}

/// What needs no card is done by a thread of its own, and pictures go on meanwhile. Outside of
/// such a work it is simply done.
#[track_caller]
pub fn beside<T: Send>(does: impl FnOnce() -> T + Send) -> T {
    if !is_turn() {
        return does();
    }
    let done = thread::scope(|scope| {
        let own = scope.spawn(does);
        while !own.is_finished() && waits() {}
        own.join()
    });
    done.unwrap_or_else(|why| resume_unwind(why))
}

/// Whether a work may begin: there is none in this thread.
pub fn is_free() -> bool {
    !IS_BUSY.get()
}

type Outcome<T> = Rc<RefCell<Option<thread::Result<Result<T, String>>>>>;

/// A work that is not through yet; one that is dropped in its own thread is given up.
pub struct Making<T> {
    outcome: Outcome<T>,
    by: ThreadId,
    is_done: bool,
}

fn told(why: &(dyn Any + Send)) -> String {
    let own = why.downcast_ref::<&str>().map(|own| (*own).to_owned());
    own.or_else(|| why.downcast_ref::<String>().cloned()).unwrap_or_else(|| "a panic".into())
}

impl<T: 'static> Making<T> {
    /// Nothing of it is done before the first turn. An error: there is one already in this thread.
    pub fn begins(does: impl FnOnce() -> Result<T, String> + 'static) -> Result<Self, String> {
        fibers()?;
        if IS_BUSY.replace(true) {
            return Err("one work at a time".into());
        }
        let outcome = Outcome::<T>::default();
        let into = outcome.clone();
        TURNS.take();
        WORK.set(Some(Box::new(move || {
            BEGAN.set(Some(Instant::now()));
            let done = catch_unwind(AssertUnwindSafe(does));
            *into.borrow_mut() = Some(done);
        })));
        Ok(Self { outcome, by: thread::current().id(), is_done: false })
    }
}

impl<T> Making<T> {
    /// One turn of it, which ends with the first step that ends after *lasts*. Its outcome, when
    /// that was the last.
    pub fn goes(&mut self, lasts: Duration) -> Option<Result<T, String>> {
        UNTIL.set(Some(Instant::now() + lasts));
        anno_render::pause::by(Some(pauses));
        // SAFETY: `begins` made it in this thread (this type is not Send), and it rests.
        unsafe { SwitchToFiber(FIBERS.get()[1]) };
        UNTIL.set(None);
        anno_render::pause::by(None);
        let done = self.outcome.borrow_mut().take()?;
        self.is_done = true;
        Some(done.unwrap_or_else(|why| Err(told(&*why))))
    }

    /// All that is left of it, now.
    pub fn ends(&mut self) -> Result<T, String> {
        loop {
            if let Some(own) = self.goes(Duration::MAX.min(Duration::from_secs(3600))) {
                return own;
            }
            if WAITS.replace(false) {
                thread::sleep(NAP);
            }
        }
    }
}

impl<T> Drop for Making<T> {
    fn drop(&mut self) {
        // In another thread it can only be left lying: that has other fibers, or none.
        if self.is_done || self.by != thread::current().id() {
            return;
        }
        IS_OFF.set(true);
        while IS_BUSY.get() {
            UNTIL.set(Some(Instant::now()));
            // SAFETY: as in `goes`.
            unsafe { SwitchToFiber(FIBERS.get()[1]) };
            UNTIL.set(None);
            if WAITS.replace(false) {
                thread::sleep(NAP); // something `beside` it still needs what it has
            }
        }
        IS_OFF.set(false);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    const NOW: Duration = Duration::ZERO;

    #[test]
    fn it_goes_on_where_it_stopped() {
        let said = Rc::new(RefCell::new(Vec::new()));
        let own = said.clone();
        let mut work = Making::begins(move || {
            let mut sum = 0;
            for number in 1..=3 {
                own.borrow_mut().push(number);
                sum += number;
                gives();
            }
            Ok(sum)
        })
        .unwrap();
        assert!(said.borrow().is_empty());
        assert!(work.goes(NOW).is_none());
        assert_eq!(*said.borrow(), [1]);
        assert!(Making::begins(|| Ok(())).is_err(), "one at a time");
        assert!(work.goes(NOW).is_none() && work.goes(NOW).is_none());
        assert_eq!(work.goes(NOW), Some(Ok(6)));
        // The next one has the same fiber, and all of it in one turn.
        let mut next = Making::begins(|| Ok([(); 3].map(|()| gives()).len())).unwrap();
        assert_eq!(next.ends(), Ok(3));
    }

    #[test]
    fn what_needs_no_card_does_not_hold_the_picture() {
        let pictures = Arc::new(AtomicU32::new(0));
        let drawn = pictures.clone();
        let mut work = Making::begins(move || {
            let text = String::from("borrowed");
            let long = beside(|| {
                // It takes as long as two pictures, however busy the PC is.
                while drawn.load(Ordering::Relaxed) < 2 {
                    thread::sleep(NAP);
                }
                text.len()
            });
            Ok(long)
        })
        .unwrap();
        let long = loop {
            if let Some(own) = work.goes(NOW) {
                break own;
            }
            pictures.fetch_add(1, Ordering::Relaxed);
            thread::sleep(NAP);
        };
        assert_eq!(long, Ok(8));
        assert!(pictures.load(Ordering::Relaxed) > 1);
        assert_eq!(beside(|| 5), 5, "no work: simply done");
    }

    #[test]
    fn who_is_given_up_drops_what_it_has() {
        let held = Rc::new(());
        let own = held.clone();
        let mut work = Making::begins(move || {
            let _own = own;
            gives();
            unreachable!("nobody wanted it")
        })
        .map(|own: Making<()>| own)
        .unwrap();
        assert!(work.goes(NOW).is_none());
        assert_eq!(Rc::strong_count(&held), 2);
        drop(work);
        assert_eq!(Rc::strong_count(&held), 1);
        drop(Making::begins(|| Ok(1)).unwrap()); // not even begun
        assert_eq!(Making::begins(|| Ok(2)).unwrap().ends(), Ok(2));
    }

    #[test]
    fn a_panic_is_an_error_and_the_next_one_goes() {
        let mut work = Making::begins(|| -> Result<(), String> { panic!("no wood") }).unwrap();
        assert_eq!(work.ends(), Err("no wood".into()));
        let mut work = Making::begins(|| Ok(beside(|| -> u8 { panic!("no stone") }))).unwrap();
        assert_eq!(work.ends(), Err("no stone".into()));
        assert_eq!(Making::begins(|| Ok(1)).unwrap().ends(), Ok(1));
    }
}
