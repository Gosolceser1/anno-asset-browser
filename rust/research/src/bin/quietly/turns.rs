//! Whose turn it is. Windows keeps it under names that all programs of this user see, and what a
//! program holds is free again when it ends, however it ends.
use std::io;
use std::ptr::null;
use std::time::Instant;

use crate::Handle;

/// So many builds at once.
const BUILDS: usize = 4;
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
    /// Who holds it makes a picture, or is the next to make one.
    picture: Handle,
    /// Who holds it makes a picture, and builds step back for it.
    drawn: Handle,
    /// Each build that a picture keeps waiting holds one: the next picture comes after it.
    held: [Handle; HELD],
    places: [Handle; BUILDS],
}

impl Turns {
    pub fn new(name: &str) -> Self {
        let lock = |own: &str| {
            let name: Vec<u16> = format!("Local\\{name}.{own}\0").encode_utf16().collect();
            unsafe { CreateMutexW(null(), 0, name.as_ptr()) }
        };
        let places = std::array::from_fn(|own| lock(&own.to_string()));
        let held = std::array::from_fn(|own| lock(&format!("held.{own}")));
        Self {
            gate: lock("gate"),
            picture: lock("picture"),
            drawn: lock("drawn"),
            held,
            places,
        }
    }

    /// Wait until nobody else makes a picture, or asks for it before this one, and then until all
    /// builds have begun that such a picture kept waiting.
    pub fn picture(&self, milliseconds: u32) -> io::Result<()> {
        let began = Instant::now();
        let left = || milliseconds.saturating_sub(began.elapsed().as_millis() as u32);
        takes(&[self.picture], true, left())?;
        takes(&self.held, true, left())?;
        self.held.into_iter().for_each(gives);
        takes(&[self.drawn], true, left())
    }

    /// Nobody makes a picture or asks for it. Only a look: it takes no place in the line.
    pub fn is_free(&self) -> bool {
        let is_free = takes(&[self.picture], true, 0).is_ok();
        if is_free {
            gives(self.picture);
        }
        is_free
    }

    /// Somebody makes a picture, or waits for the memory of one.
    pub fn has_picture(&self) -> bool {
        let is_free = takes(&[self.drawn], true, 0).is_ok();
        if is_free {
            gives(self.drawn);
        }
        !is_free
    }

    /// A picture keeps this build waiting: no other picture comes before it. With more than `HELD` of them one may.
    pub fn is_held(&self) -> Option<Held> {
        let own = self
            .held
            .into_iter()
            .find(|&own| takes(&[own], true, 0).is_ok());
        own.map(Held)
    }

    /// Wait until everybody who came before has started.
    pub fn next(&self, milliseconds: u32) -> io::Result<()> {
        takes(&[self.gate], true, milliseconds)
    }

    /// It has begun, or cannot begin yet: those behind it come forward.
    pub fn steps_aside(&self) {
        unsafe { ReleaseMutex(self.gate) };
    }

    /// Somebody works, and gives memory back at the end.
    pub fn has_work(&self) -> bool {
        let is_free = takes(&self.places, true, 0).is_ok();
        if is_free {
            for own in self.places {
                unsafe { ReleaseMutex(own) };
            }
        }
        !is_free
    }

    /// The next one takes one place. The one behind it comes forward when this one steps aside.
    pub fn build(&self, milliseconds: u32) -> io::Result<()> {
        takes(&self.places, false, milliseconds)
    }

    /// The next one wants to be alone: it takes all places and stays at the gate.
    pub fn look(&self, milliseconds: u32) -> io::Result<()> {
        takes(&self.places, true, milliseconds)
    }
}

/// Of the jobs that are held back for lack of memory one at a time goes on, or is ended.
pub struct Tries(Handle);

impl Tries {
    pub fn new(name: &str) -> Self {
        let name: Vec<u16> = format!("Local\\{name}.tries\0").encode_utf16().collect();
        Self(unsafe { CreateMutexW(null(), 0, name.as_ptr()) })
    }

    /// The turn, when no other job has it.
    pub fn turn(&self) -> Option<Held> {
        takes(&[self.0], true, 0).ok().map(|()| Held(self.0))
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
    unsafe { ReleaseMutex(lock) };
}

/// Take *all* of these locks or the first that is free.
fn takes(locks: &[Handle], all: bool, milliseconds: u32) -> io::Result<()> {
    const LATE: u32 = 0x102;
    const FAILED: u32 = u32::MAX;
    let many = locks.len() as u32;
    // One that was left behind by a program that ended counts as taken too.
    match unsafe { WaitForMultipleObjects(many, locks.as_ptr(), all.into(), milliseconds) } {
        LATE => Err(io::ErrorKind::TimedOut.into()),
        FAILED => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Barrier;
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::thread::{sleep, spawn};
    use std::time::Duration;

    use super::*;

    const LONG: u32 = 10_000;

    fn soon() -> Duration {
        Duration::from_millis(150)
    }

    /// Somebody who tells when it has its turn, and keeps it until the other end of the second one is gone.
    fn comes(name: &'static str, looks: bool, tell: Sender<&'static str>) -> Sender<()> {
        let (ends, waits): (Sender<()>, Receiver<()>) = channel();
        spawn(move || {
            let turns = Turns::new("anno_test_turns");
            turns.next(LONG).unwrap();
            if looks {
                turns.look(LONG)
            } else {
                turns.build(LONG)
            }
            .unwrap();
            if !looks {
                turns.steps_aside();
            }
            tell.send(name).unwrap();
            let _ = waits.recv();
        });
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
        let now = || told.recv_timeout(soon()).ok();
        assert_eq!(
            [now(), now(), now()],
            [Some("first build"), Some("second build"), None]
        );
        drop(first);
        assert_eq!(now(), None, "one still builds");
        drop(second);
        assert_eq!([now(), now()], [Some("look"), None]);
        drop(look);
        assert_eq!(now(), Some("third build"));
        drop(third);
    }

    #[test]
    fn one_picture_at_a_time_and_builds_go_on() {
        let (tell, told) = channel();
        let picture = |name: &'static str| {
            let (tell, (ends, waits)) = (tell.clone(), channel::<()>());
            spawn(move || {
                let turns = Turns::new("anno_test_pictures");
                turns.picture(LONG).unwrap();
                turns.next(LONG).unwrap();
                turns.build(LONG).unwrap();
                turns.steps_aside();
                tell.send(name).unwrap();
                let _ = waits.recv();
            });
            sleep(soon());
            ends
        };
        assert!(Turns::new("anno_test_pictures").is_free());
        let first = picture("first picture");
        assert!(!Turns::new("anno_test_pictures").is_free());
        let _second = picture("second picture");
        let builds = Turns::new("anno_test_pictures");
        builds.next(50).unwrap();
        builds.build(50).unwrap();
        builds.steps_aside();
        let now = || told.recv_timeout(soon()).ok();
        assert_eq!([now(), now()], [Some("first picture"), None]);
        drop(first);
        assert_eq!(now(), Some("second picture"));
    }

    #[test]
    fn a_picture_comes_after_the_builds_that_the_last_one_held() {
        let (tell, told) = channel();
        let turns = || Turns::new("anno_test_held");
        let own = turns();
        own.picture(LONG).unwrap();
        // The build comes while a picture is made, the second picture after it.
        let (begins, waits) = channel::<()>();
        let says = tell.clone();
        spawn(move || {
            let own = turns();
            assert!(own.has_picture());
            let held = own.is_held();
            assert!(held.is_some());
            waits.recv().unwrap();
            says.send("the build begins").unwrap();
            drop(held);
        });
        sleep(soon());
        spawn(move || {
            turns().picture(LONG).unwrap();
            tell.send("the next picture").unwrap();
        });
        sleep(soon());
        let now = || told.recv_timeout(soon()).ok();
        assert_eq!(now(), None);
        gives(own.drawn);
        gives(own.picture);
        assert_eq!(now(), None, "a build waits yet");
        assert!(!own.has_picture(), "so it need not step back");
        begins.send(()).unwrap();
        assert_eq!(
            [now(), now()],
            [Some("the build begins"), Some("the next picture")]
        );
    }

    #[test]
    fn who_steps_aside_lets_the_next_one_in() {
        let own = Turns::new("anno_test_aside");
        own.next(LONG).unwrap();
        let next = || {
            spawn(|| Turns::new("anno_test_aside").next(50).is_ok())
                .join()
                .unwrap()
        };
        assert!(!next());
        own.steps_aside();
        assert!(next());
    }

    #[test]
    fn who_works_is_seen_and_who_looks_for_it_takes_no_place() {
        let turns = Turns::new("anno_quietly.test.work");
        assert!(!turns.has_work());
        let is_working = Barrier::new(2);
        std::thread::scope(|all| {
            let other = all.spawn(|| {
                let other = Turns::new("anno_quietly.test.work");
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
        let turns = Turns::new("anno_test_late");
        turns.next(LONG).unwrap();
        let late = spawn(|| Turns::new("anno_test_late").next(50))
            .join()
            .unwrap();
        assert_eq!(late.unwrap_err().kind(), io::ErrorKind::TimedOut);
    }
}
