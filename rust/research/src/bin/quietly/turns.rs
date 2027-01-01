//! Whose turn it is. Windows keeps it under names that all programs of this user see, and what a
//! program holds is free again when it ends, however it ends.
use std::io;
use std::ptr::null;
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::Handle;

/// So many builds at once; who draws has a place of its own beside them.
const BUILDS: usize = 4;
/// So many programs may draw at once; what takes long has only the second place.
const DRAW: usize = 2;
/// So many builds are counted that a picture keeps waiting.
const HELD: usize = 16;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateMutexW(security: *const u8, is_owned: i32, name: *const u16) -> Handle;
    fn ReleaseMutex(lock: Handle) -> i32;
    fn WaitForMultipleObjects(many: u32, locks: *const Handle, all: i32, wait: u32) -> u32;
}

pub struct Turns {
    /// Who holds it is the next one.
    gate: Handle,
    /// Who holds one makes a picture, or is the next to make one.
    pictures: [Handle; DRAW],
    /// Who holds one makes a picture, or waits for the memory of one: builds step back for it.
    drawn: [Handle; DRAW],
    /// Who holds one has begun to draw.
    works: [Handle; DRAW],
    /// Each build that a picture keeps waiting holds one: the next picture comes after it.
    held: [Handle; HELD],
    /// Those of the builds, then those of who draws: a `look` takes them all.
    places: [Handle; BUILDS + DRAW],
}

impl Turns {
    pub fn new(name: &str) -> Self {
        let lock = |own: &str| {
            let name: Vec<u16> = format!("Local\\{name}.{own}\0").encode_utf16().collect();
            // SAFETY: the name ends with a 0 and outlives the call; null means the usual rights.
            unsafe { CreateMutexW(null(), 0, name.as_ptr()) }
        };
        let places = std::array::from_fn(|own| match own.checked_sub(BUILDS) {
            None => lock(&own.to_string()),
            Some(own) => lock(&format!("draws.{own}")),
        });
        let held = std::array::from_fn(|own| lock(&format!("held.{own}")));
        Self {
            gate: lock("gate"),
            // The first ones have the names they had when there was one place.
            pictures: ["picture", "picture.second"].map(lock),
            drawn: ["drawn", "drawn.second"].map(lock),
            works: ["works", "works.second"].map(lock),
            held,
            places,
        }
    }

    /// Wait until one of these *places* is free that it may have by *is_next*, and then until all
    /// builds have begun that a picture kept waiting. The answer is the place.
    pub fn picture(
        &self,
        places: Places,
        is_next: impl Fn(usize) -> bool,
        milliseconds: u32,
    ) -> io::Result<usize> {
        const LOOKS: Duration = Duration::from_millis(500);
        let began = Instant::now();
        let left = || milliseconds.saturating_sub(began.elapsed().as_millis() as u32);
        // Of two that are free it takes the first.
        let may = |own: &usize| is_next(*own) && takes(&[self.pictures[*own]], true, 0).is_ok();
        let place = loop {
            if let Some(own) = places.all().iter().copied().find(may) {
                break own;
            }
            if left() == 0 {
                return Err(io::ErrorKind::TimedOut.into());
            }
            sleep(LOOKS);
        };
        takes(&self.held, true, left())?;
        self.held.into_iter().for_each(gives);
        takes(&[self.drawn[place]], true, left())?;
        Ok(place)
    }

    /// Somebody makes a picture, or waits for the memory of one.
    pub fn has_picture(&self) -> bool {
        self.drawn.into_iter().any(is_taken)
    }

    /// Somebody draws already, and not in this *place*.
    pub fn is_beside(&self, place: usize) -> bool {
        self.works.into_iter().enumerate().any(|(at, own)| at != place && is_taken(own))
    }

    /// Somebody has a place and waits for the memory to draw.
    pub fn has_picture_that_waits(&self) -> bool {
        self.drawn.into_iter().zip(self.works).any(|own| is_taken(own.0) && !is_taken(own.1))
    }

    /// The one who has this *place* begins to draw.
    pub fn begins(&self, place: usize) -> io::Result<()> {
        const LOOKED_AT: u32 = 1000; // somebody who only looks has it for a moment
        takes(&[self.works[place]], true, LOOKED_AT).map(drop)
    }

    /// A picture keeps this build waiting: no other picture comes before it. With more than `HELD` of them one may.
    pub fn is_held(&self) -> Option<Held> {
        let own = self.held.into_iter().find(|&own| takes(&[own], true, 0).is_ok());
        own.map(Held)
    }

    /// Wait until everybody who came before has started.
    pub fn next(&self, milliseconds: u32) -> io::Result<()> {
        takes(&[self.gate], true, milliseconds).map(drop)
    }

    /// It has begun, or cannot begin yet: those behind it come forward.
    pub fn steps_aside(&self) {
        // SAFETY: a lock of ours, never closed; Windows refuses it for a thread that does not hold
        // it.
        unsafe { ReleaseMutex(self.gate) };
    }

    /// Somebody works, and gives memory back at the end.
    pub fn has_work(&self) -> bool {
        let is_free = takes(&self.places, true, 0).is_ok();
        if is_free {
            for own in self.places {
                // SAFETY: a lock of ours, never closed, and taken just now by this thread.
                unsafe { ReleaseMutex(own) };
            }
        }
        !is_free
    }

    /// The next one takes one place. The one behind it comes forward when this one steps aside.
    pub fn build(&self, milliseconds: u32) -> io::Result<()> {
        takes(&self.places[..BUILDS], false, milliseconds).map(drop)
    }

    /// The next one draws in that *place*: no build keeps it waiting, only a `look`.
    pub fn draw(&self, place: usize, milliseconds: u32) -> io::Result<()> {
        takes(&[self.places[BUILDS + place]], true, milliseconds).map(drop)
    }

    /// A build that draws is one of the builds too: it takes a place of theirs beside its own, or neither.
    pub fn draw_and_build(&self, place: usize, milliseconds: u32) -> io::Result<()> {
        self.draw(place, milliseconds)?;
        self.build(milliseconds).inspect_err(|_| gives(self.places[BUILDS + place]))
    }

    /// The next one wants to be alone: it takes all places and stays at the gate.
    pub fn look(&self, milliseconds: u32) -> io::Result<()> {
        takes(&self.places, true, milliseconds).map(drop)
    }
}

/// Which places somebody may take who draws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Places {
    Second,
    Both,
}

impl Places {
    pub fn all(self) -> &'static [usize] {
        match self {
            Self::Second => &[1],
            Self::Both => &[0, 1],
        }
    }
}

/// Of the jobs that are held back for lack of memory one at a time goes on, or is ended.
pub struct Tries(Handle);

impl Tries {
    pub fn new(name: &str) -> Self {
        let name: Vec<u16> = format!("Local\\{name}.tries\0").encode_utf16().collect();
        // SAFETY: the name ends with a 0 and outlives the call; null means the usual rights.
        Self(unsafe { CreateMutexW(null(), 0, name.as_ptr()) })
    }

    /// The turn, when no other job has it.
    pub fn turn(&self) -> Option<Held> {
        takes(&[self.0], true, 0).ok().map(|_| Held(self.0))
    }
}

/// The place of a build that waits for the end of a picture; free again when it is dropped.
pub struct Held(Handle);

impl Drop for Held {
    fn drop(&mut self) {
        gives(self.0);
    }
}

fn gives(lock: Handle) {
    // SAFETY: a lock of ours, never closed; Windows refuses it for a thread that does not hold it.
    unsafe { ReleaseMutex(lock) };
}

/// Whether another thread has it. Only a look.
fn is_taken(lock: Handle) -> bool {
    let is_free = takes(&[lock], true, 0).is_ok();
    if is_free {
        gives(lock);
    }
    !is_free
}

/// Take *all* of these locks or the first that is free; the answer is its number.
fn takes(locks: &[Handle], all: bool, milliseconds: u32) -> io::Result<usize> {
    const LEFT_BEHIND: u32 = 0x80;
    const LATE: u32 = 0x102;
    const FAILED: u32 = u32::MAX;
    let many = locks.len() as u32;
    // One that was left behind by a program that ended counts as taken too.
    // SAFETY: *many* is the length of `locks`, which are ours and never closed.
    match unsafe { WaitForMultipleObjects(many, locks.as_ptr(), all.into(), milliseconds) } {
        LATE => Err(io::ErrorKind::TimedOut.into()),
        FAILED => Err(io::Error::last_os_error()),
        own if own >= LEFT_BEHIND => Ok((own - LEFT_BEHIND) as usize),
        own => Ok(own as usize),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::sync::{Barrier, Mutex};
    use std::thread::spawn;

    use super::*;

    const LONG: u32 = 60_000;

    /// So long a thread has to take its place in the line.
    fn soon() -> Duration {
        Duration::from_millis(300)
    }

    /// The next one that tells something. It may take long: the queue holds a whole job back while
    /// memory is short, and these tests with it.
    fn hears<T>(told: &Receiver<T>) -> T {
        told.recv_timeout(Duration::from_millis(LONG.into())).unwrap()
    }

    /// Whether nobody tells anything for a while.
    fn is_quiet<T>(told: &Receiver<T>) -> bool {
        told.recv_timeout(soon()).is_err()
    }

    /// The names of the locks hold for the whole PC: other chats run these tests at the same time.
    fn ours(name: &str) -> Turns {
        Turns::new(&format!("{name}.{}", std::process::id()))
    }

    /// Somebody who tells when it has its turn, and keeps it until the other end of the second one is gone.
    fn comes(name: &'static str, looks: bool, tell: Sender<&'static str>) -> Sender<()> {
        let (ends, waits): (Sender<()>, Receiver<()>) = channel();
        let (starts, runs) = channel();
        spawn(move || {
            let turns = ours("anno_test_turns");
            starts.send(()).unwrap();
            turns.next(LONG).unwrap();
            if looks { turns.look(LONG) } else { turns.build(LONG) }.unwrap();
            if !looks {
                turns.steps_aside();
            }
            tell.send(name).unwrap();
            let _ = waits.recv();
        });
        hears(&runs);
        sleep(soon());
        ends
    }

    #[test]
    fn a_look_is_alone_and_the_builds_behind_it_wait() {
        let (tell, told) = channel();
        let first = comes("first build", false, tell.clone());
        let second = comes("second build", false, tell.clone());
        let look = comes("look", true, tell.clone());
        let third = comes("third build", false, tell);
        assert_eq!([hears(&told), hears(&told)], ["first build", "second build"]);
        assert!(is_quiet(&told));
        drop(first);
        assert!(is_quiet(&told), "one still builds");
        drop(second);
        assert_eq!(hears(&told), "look");
        assert!(is_quiet(&told));
        drop(look);
        assert_eq!(hears(&told), "third build");
        drop(third);
    }

    #[test]
    fn who_draws_waits_for_no_build_but_for_a_look() {
        let turns = || ours("anno_test_beside_builds");
        let (ends, waits) = channel::<()>();
        // Each tells when it has its place: a busy PC starts a thread late.
        let (tell, told) = channel();
        let builds: Vec<_> = (0..BUILDS).map(|_| channel::<()>()).collect();
        let builds: Vec<_> = builds
            .into_iter()
            .map(|(ends, waits)| {
                let tell = tell.clone();
                let own = spawn(move || {
                    turns().build(LONG).unwrap();
                    tell.send(()).unwrap();
                    _ = waits.recv();
                });
                (ends, own)
            })
            .collect();
        (0..BUILDS).for_each(|_| hears(&told));
        assert!(turns().build(0).is_err(), "all places of the builds are taken");
        assert!(turns().draw_and_build(1, 0).is_err(), "no fifth build");
        assert!(
            spawn(move || turns().draw(1, 0).is_ok()).join().unwrap(),
            "it gave its place back"
        );
        let draws = spawn(move || {
            turns().draw(0, 0).unwrap();
            tell.send(()).unwrap();
            _ = waits.recv();
        });
        hears(&told);
        for (ends, own) in builds {
            drop(ends);
            own.join().unwrap();
        }
        assert!(turns().has_work() && turns().look(0).is_err(), "one draws");
        let one = spawn(move || {
            turns().draw_and_build(1, 0).unwrap();
            // Counted by another thread: Windows gives a thread what it has already.
            let taken =
                move || turns().places[..BUILDS].iter().filter(|own| is_taken(**own)).count();
            assert_eq!(spawn(taken).join().unwrap(), 1, "it is one of the four");
        });
        one.join().unwrap();
        drop(ends);
        draws.join().unwrap();
        turns().look(LONG).unwrap();
        assert!(spawn(move || turns().draw(1, 0).is_err()).join().unwrap(), "one looks");
    }

    #[test]
    fn one_at_a_time_has_a_place_and_builds_go_on() {
        let (tell, told) = channel();
        let picture = |name: &'static str| {
            let (tell, (ends, waits)) = (tell.clone(), channel::<()>());
            spawn(move || {
                let turns = ours("anno_test_pictures");
                let place = turns.picture(Places::Second, |_| true, LONG).unwrap();
                turns.next(LONG).unwrap();
                turns.draw(place, LONG).unwrap();
                turns.steps_aside();
                tell.send(name).unwrap();
                let _ = waits.recv();
            });
            sleep(soon());
            ends
        };
        let first = picture("first picture");
        let _second = picture("second picture");
        let builds = ours("anno_test_pictures");
        builds.next(LONG).unwrap();
        builds.build(LONG).unwrap();
        builds.steps_aside();
        assert_eq!(hears(&told), "first picture");
        assert!(is_quiet(&told));
        drop(first);
        assert_eq!(hears(&told), "second picture");
    }

    /// The names of those who wait, as they came.
    static LINE: Mutex<Vec<&str>> = Mutex::new(Vec::new());

    /// Somebody who draws: it tells its name, its place and whether another one draws already.
    fn draws(
        name: &'static str,
        places: Places,
        tell: &Sender<(&'static str, usize, bool)>,
    ) -> Sender<()> {
        let (tell, (ends, waits)) = (tell.clone(), channel::<()>());
        LINE.lock().unwrap().push(name); // here: the threads may start in another order
        spawn(move || {
            let turns = ours("anno_test_beside");
            let is_next = |place| {
                let line = LINE.lock().unwrap();
                // A long one does not stand in the way of a short one in the first place.
                let mut line = line.iter().filter(|own| place == 1 || !own.contains("long"));
                line.next() == Some(&name)
            };
            let place = turns.picture(places, is_next, LONG).unwrap();
            LINE.lock().unwrap().retain(|own| *own != name);
            let is_beside = turns.is_beside(place);
            turns.begins(place).unwrap();
            tell.send((name, place, is_beside)).unwrap();
            let _ = waits.recv();
        });
        sleep(soon());
        ends
    }

    #[test]
    fn who_is_next_gets_the_place_and_long_ones_share_the_second() {
        let (tell, told) = channel();
        let looks = ours("anno_test_beside");
        let long = draws("long", Places::Second, &tell);
        assert_eq!(hears(&told), ("long", 1, false));
        assert!(looks.has_picture() && looks.is_beside(0) && !looks.is_beside(1));
        let _more = draws("another long", Places::Second, &tell);
        assert!(is_quiet(&told), "the first place is free and it leaves it so");
        let short = draws("short", Places::Both, &tell);
        assert_eq!(hears(&told), ("short", 0, true), "it waits for no long one");
        let _next = draws("next short", Places::Both, &tell);
        let _last = draws("last short", Places::Both, &tell);
        assert!(is_quiet(&told), "two draw already");
        drop(short);
        assert_eq!(hears(&told), ("next short", 0, true), "it came before the last one");
        assert!(is_quiet(&told));
        drop(long);
        assert_eq!(hears(&told), ("another long", 1, true), "it came before the short ones");
    }

    #[test]
    fn a_picture_comes_after_the_builds_that_the_last_one_held() {
        let (tell, told) = channel();
        let turns = || ours("anno_test_held");
        let own = turns();
        own.picture(Places::Second, |_| true, LONG).unwrap();
        // The build comes while a picture is made, the second picture after it.
        let (begins, waits) = channel::<()>();
        let says = tell.clone();
        spawn(move || {
            let own = turns();
            assert!(own.has_picture() && own.has_picture_that_waits());
            let held = own.is_held();
            assert!(held.is_some());
            waits.recv().unwrap();
            says.send("the build begins").unwrap();
            drop(held);
        });
        sleep(soon());
        spawn(move || {
            turns().picture(Places::Second, |_| true, LONG).unwrap();
            tell.send("the next picture").unwrap();
        });
        sleep(soon());
        assert!(is_quiet(&told));
        gives(own.drawn[1]);
        gives(own.pictures[1]);
        assert!(is_quiet(&told), "a build waits yet");
        assert!(!own.has_picture(), "so it need not step back");
        begins.send(()).unwrap();
        assert_eq!([hears(&told), hears(&told)], ["the build begins", "the next picture"]);
    }

    #[test]
    fn who_steps_aside_lets_the_next_one_in() {
        let own = ours("anno_test_aside");
        own.next(LONG).unwrap();
        let next = || spawn(|| ours("anno_test_aside").next(50).is_ok()).join().unwrap();
        assert!(!next());
        own.steps_aside();
        assert!(next());
    }

    #[test]
    fn who_works_is_seen_and_who_looks_for_it_takes_no_place() {
        let turns = ours("anno_quietly.test.work");
        assert!(!turns.has_work());
        let is_working = Barrier::new(2);
        std::thread::scope(|all| {
            let other = all.spawn(|| {
                let other = ours("anno_quietly.test.work");
                other.next(0).unwrap();
                other.build(0).unwrap();
                other.steps_aside();
                is_working.wait();
                is_working.wait();
            });
            is_working.wait();
            assert!(turns.has_work());
            is_working.wait();
            other.join().unwrap(); // only then has Windows ended it
        });
        assert!(!turns.has_work());
    }

    #[test]
    fn who_waits_too_long_hears_it() {
        let turns = ours("anno_test_late");
        turns.next(LONG).unwrap();
        let late = spawn(|| ours("anno_test_late").next(50)).join().unwrap();
        assert_eq!(late.unwrap_err().kind(), io::ErrorKind::TimedOut);
    }
}
