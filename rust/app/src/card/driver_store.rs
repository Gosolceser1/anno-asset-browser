//! The driver keeps what it built of our shaders in a store that all programs share. NVIDIA's takes 1,025 MB. There was
//! a session in which nothing that it built was found again, not even for the next object: 1.7 to 7.5 s for each opening
//! (docs/shared/fixes/performance.md, "Where v0.0.19 is slow"). INFERRED: because that store was full. So this program
//! has one of its own, which stays far below that.
//!
//! The driver looks for it in `AppData/Local/NVIDIA` below USERPROFILE, when the first context is made, and makes that
//! folder where `AppData/Local` is there. So USERPROFILE leads elsewhere for that moment alone, and that is before this
//! program has a second thread: whoever asks for the folder of the user then would get ours. NOT COVERED: the stores of
//! other makers' drivers, which were not looked at; for them nothing changes.
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::sync::OnceLock;

use super::Card;
use crate::system::{
    ALL_SCALES, DestroyWindow, OVERLAPPED, SetProcessDpiAwarenessContext, makes_window, wide,
};
use crate::window::Place;

const HOME: &str = "USERPROFILE";
/// Below the folder of the user: where `caches::folder` lies, too. With a USERPROFILE of `quietly` it is a test's.
const OURS: &str = "AppData/Local/anno-rda-extract/driver";
/// What the driver looks for below its home. Windows asks for the second one.
const PLACES: [&str; 2] = ["AppData/Local", "AppData/LocalLow"];
const STORE: &str = "AppData/Local/NVIDIA";
/// Bytes of the store with which it begins anew: under half of what the driver allows, and many versions of our shaders
/// (both games: about 30 MB).
const ROOM: u64 = 400 << 20;

static WAS_EMPTY: OnceLock<bool> = OnceLock::new();

/// Whether the driver had nothing of ours when the first card was made.
pub fn was_empty() -> bool {
    WAS_EMPTY.get().copied().unwrap_or(false)
}

/// Gives the driver its place: with a first context, for nothing else, in a window that is never shown. To be called
/// once and before the program starts any thread.
pub fn begins() {
    WAS_EMPTY.get_or_init(|| {
        let home = std::env::var_os(HOME);
        let ours = home.as_ref().map(|own| Path::new(own).join(OURS));
        let Some(ours) = ours.filter(|own| is_ready(own)) else { return false };
        let was_empty = clears(&ours.join(STORE), ROOM) == 0;
        let _back = Leads::to(&ours, home);
        first_context();
        was_empty
    });
}

/// Without one nothing is lost here: the picture asks for its own and says why there is none.
fn first_context() {
    // Windows takes it only before the first window of a program, which is this one.
    SetProcessDpiAwarenessContext(ALL_SCALES);
    let window = makes_window(&wide("STATIC"), "", [0, OVERLAPPED], [0, 0, 1, 1], null_mut());
    if window.is_null() {
        return;
    }
    drop(Card::new(Place::of(window)));
    DestroyWindow(window);
}

fn is_ready(ours: &Path) -> bool {
    PLACES.iter().all(|own| fs::create_dir_all(ours.join(own)).is_ok())
}

/// USERPROFILE as long as the driver looks for its store; then it is what it was, also after a panic.
struct Leads(Option<OsString>);

impl Leads {
    fn to(ours: &Path, before: Option<OsString>) -> Self {
        // SAFETY: "always sound to call on Windows, in single-threaded and multi-threaded programs"
        // (the standard library on `set_var`), and this program is for Windows alone.
        unsafe { std::env::set_var(HOME, ours) };
        Self(before)
    }
}

impl Drop for Leads {
    fn drop(&mut self) {
        let Some(before) = &self.0 else { return };
        // SAFETY: as above.
        unsafe { std::env::set_var(HOME, before) };
    }
}

/// Delete all in that *store* when it is larger than *room*; the bytes that are left. What another window of this
/// program uses now stays.
fn clears(store: &Path, room: u64) -> u64 {
    let size = |all: &[(PathBuf, u64)]| all.iter().map(|own| own.1).sum::<u64>();
    let all = files(store);
    if size(&all) <= room {
        return size(&all);
    }
    all.iter().for_each(|own| drop(fs::remove_file(&own.0)));
    size(&files(store))
}

/// Each file below that *folder* and its bytes.
fn files(folder: &Path) -> Vec<(PathBuf, u64)> {
    let mut found = Vec::new();
    for own in fs::read_dir(folder).into_iter().flatten().flatten() {
        match own.metadata() {
            Ok(about) if about.is_dir() => found.extend(files(&own.path())),
            Ok(about) => found.push((own.path(), about.len())),
            Err(_) => {} // it is gone meanwhile
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_store_begins_anew_when_it_is_too_large() {
        let own = std::env::temp_dir().join(format!("anno-driver-store-{}", std::process::id()));
        fs::create_dir_all(own.join("a/b")).unwrap();
        fs::write(own.join("a/one.bin"), [0; 60]).unwrap();
        fs::write(own.join("a/b/two.bin"), [0; 50]).unwrap();
        let found = [clears(&own, 110), clears(&own, 109), clears(&own, 0)];
        fs::remove_dir_all(&own).unwrap();
        assert_eq!(found, [110, 0, 0]);
        assert_eq!(clears(&own, 0), 0); // not there
    }

    #[test]
    fn the_home_of_the_user_is_the_same_afterwards() {
        let before = std::env::var_os(HOME);
        drop(Leads::to(Path::new("C:/elsewhere"), before.clone()));
        assert_eq!(std::env::var_os(HOME), before);
    }
}
