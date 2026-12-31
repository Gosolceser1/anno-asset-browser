//! What the driver made of our shaders, kept in files of our own. A program that was built once is not built
//! again, not for the next object and not after the next start. The driver has a store for that, too, but
//! throws out of it what it likes when it is full: then every object paid 2 to 7 seconds for its 42 to 63
//! programs (the user's journal, 2026-12-30). OURS: the games bring their shaders built.
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, SystemTime};

use crate::gl::{Gl, LINK_STATUS};

const MARK: &[u8; 8] = b"annoGL01";
const HEAD: usize = 20; // the mark, the driver's number for the form, the sum of what follows
const ENDING: &str = "list"; // as all that the program keeps between two starts
const HALF: &str = "half"; // a file that is being written
const ROOM: u64 = 256 << 20; // bytes of all files together
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// Where they are kept, and the driver that built them.
struct Store {
    folder: PathBuf,
    driver: String,
}

static STORE: Mutex<Option<Store>> = Mutex::new(None);

/// Which program it is: by its texts and the driver.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Key(PathBuf);

/// A program as the driver gave it.
#[derive(Debug, PartialEq)]
struct Kept {
    form: u32,
    bytes: Vec<u8>,
}

/// Keep them in that *folder* from now on; the first call counts. *driver*: its name and version, for another
/// one cannot use them. What was used longest ago goes when all together are larger than `ROOM`.
pub fn keeps_in(folder: &Path, driver: &str) {
    let mut own = STORE.lock().unwrap_or_else(PoisonError::into_inner);
    if own.is_some() || fs::create_dir_all(folder).is_err() {
        return;
    }
    *own = Some(Store { folder: folder.to_owned(), driver: driver.to_owned() });
    let folder = folder.to_owned();
    // Without the thread the folder stays as large as it is until the next start.
    let _ =
        thread::Builder::new().name("built shaders".into()).spawn(move || clears(&folder, ROOM));
}

/// Delete the oldest until the rest has room, and what was never written to its end.
fn clears(folder: &Path, room: u64) {
    let files = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut all: Vec<_> = files
        .filter_map(|own| {
            let (about, path) = (own.metadata().ok()?, own.path());
            let since = about.modified().ok()?;
            let ending = path.extension()?;
            if ending == HALF && since.elapsed().is_ok_and(|own| own > DAY) {
                let _ = fs::remove_file(&path); // one in use stays
            }
            (ending == ENDING).then_some((since, about.len(), path))
        })
        .collect();
    all.sort_unstable_by_key(|own| std::cmp::Reverse(own.0));
    let mut sum = 0;
    for (_, bytes, path) in all {
        sum += bytes;
        if sum > room {
            let _ = fs::remove_file(path);
        }
    }
}

/// None: nothing is kept.
pub(crate) fn key(texts: &[(u32, &str)]) -> Option<Key> {
    let own = STORE.lock().unwrap_or_else(PoisonError::into_inner);
    let store = own.as_ref()?;
    let half = |which: u8| {
        let mut own = DefaultHasher::new();
        (which, &store.driver, texts).hash(&mut own);
        own.finish()
    };
    Some(Key(store.folder.join(format!("{:016x}{:016x}.{ENDING}", half(0), half(1)))))
}

fn sum(bytes: &[u8]) -> u64 {
    let mut own = DefaultHasher::new();
    bytes.hash(&mut own);
    own.finish()
}

fn packed(own: &Kept) -> Vec<u8> {
    [&MARK[..], &own.form.to_le_bytes(), &sum(&own.bytes).to_le_bytes(), &own.bytes].concat()
}

/// None: not one of ours, or not whole. The driver gets nothing that it did not make.
fn unpacked(mut file: Vec<u8>) -> Option<Kept> {
    let form = u32::from_le_bytes(file.get(8..12)?.try_into().ok()?);
    let told = u64::from_le_bytes(file.get(12..HEAD)?.try_into().ok()?);
    if !file.starts_with(MARK) || file.len() == HEAD || sum(&file[HEAD..]) != told {
        return None;
    }
    file.drain(..HEAD);
    Some(Kept { form, bytes: file })
}

/// Give the *program*, which has no shaders yet, what is kept for it. False: nothing is, or the driver does not
/// take it (it says so when it was changed); then it has to be built.
pub(crate) fn takes(gl: &Gl, program: u32, key: &Key) -> bool {
    let Some(own) = fs::read(&key.0).ok().and_then(unpacked) else { return false };
    let Ok(length) = i32::try_from(own.bytes.len()) else { return false };
    let mut good = 0;
    // SAFETY: the context is current on this thread (`Gl::load`); the driver reads as many bytes as the list
    // has. They are what a driver of the same name and version gave (`key`), whole (`unpacked`), and one that
    // cannot use them says so with LINK_STATUS, for which there is room for the number it writes.
    unsafe {
        (gl.glProgramBinary)(program, own.form, own.bytes.as_ptr().cast(), length);
        (gl.glGetProgramiv)(program, LINK_STATUS, &mut good);
    }
    if good == 0 {
        let _ = fs::remove_file(&key.0);
        return false;
    }
    // It is told once a day that it was used, for `clears`.
    let since = fs::metadata(&key.0).and_then(|own| own.modified());
    if since.is_ok_and(|own| own.elapsed().is_ok_and(|own| own > DAY)) {
        let file = fs::File::options().write(true).open(&key.0);
        let _ = file.and_then(|own| own.set_modified(SystemTime::now()));
    }
    true
}

/// Keep that *program*, which the driver has built. The file is written beside; one that cannot be written is
/// built again the next time.
pub(crate) fn keeps(gl: &Gl, program: u32, key: Key) {
    static NUMBER: AtomicU64 = AtomicU64::new(0);
    let mut length = 0;
    // SAFETY: the context is current on this thread (`Gl::load`); the driver writes one number.
    unsafe { (gl.glGetProgramiv)(program, PROGRAM_BINARY_LENGTH, &mut length) };
    let Some(room) = usize::try_from(length).ok().filter(|&own| own > 0) else { return };
    let (mut bytes, mut form, mut wrote) = (vec![0_u8; room], 0, 0);
    // SAFETY: as above; the driver writes at most *length* bytes, for which there is room, and one number
    // each into the two others.
    unsafe {
        let into = bytes.as_mut_ptr().cast();
        (gl.glGetProgramBinary)(program, length, &mut wrote, &mut form, into);
    }
    bytes.truncate(usize::try_from(wrote).unwrap_or(0));
    if bytes.is_empty() {
        return;
    }
    let writes = move || {
        let number = NUMBER.fetch_add(1, Ordering::Relaxed);
        let half = key.0.with_extension(format!("{}-{number}.{HALF}", std::process::id()));
        let file = packed(&Kept { form, bytes });
        // At once under its name: another program of ours can read it at any moment.
        if fs::write(&half, file).and_then(|()| fs::rename(&half, &key.0)).is_err() {
            let _ = fs::remove_file(&half);
        }
    };
    let _ = thread::Builder::new().name("built shader".into()).spawn(writes);
}

const PROGRAM_BINARY_LENGTH: u32 = 0x8741;
/// To be said before a program is linked that shall be kept.
pub(crate) const RETRIEVABLE: u32 = 0x8257;

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let own = std::env::temp_dir().join(format!("anno-built-{name}-{}", std::process::id()));
        fs::create_dir_all(&own).unwrap();
        own
    }

    #[test]
    fn only_what_is_whole_is_taken() {
        let own = Kept { form: 0x8E21, bytes: vec![7; 100] };
        let file = packed(&own);
        assert_eq!(unpacked(file.clone()), Some(own));
        assert_eq!(unpacked(file[..90].to_vec()), None);
        assert_eq!(unpacked(file[..HEAD].to_vec()), None);
        assert_eq!(unpacked(Vec::new()), None);
        let mut other = file;
        other[50] ^= 1;
        assert_eq!(unpacked(other), None);
    }

    #[test]
    fn the_oldest_go_when_there_is_no_room() {
        let own = folder("oldest");
        for (at, name) in ["a.list", "b.list", "c.list", "note.txt"].into_iter().enumerate() {
            fs::write(own.join(name), [0; 100]).unwrap();
            let file = fs::File::options().write(true).open(own.join(name)).unwrap();
            file.set_modified(SystemTime::now() - DAY * (10 - at as u32)).unwrap();
        }
        clears(&own, 200);
        let there = ["a.list", "b.list", "c.list", "note.txt"].map(|name| own.join(name).exists());
        fs::remove_dir_all(&own).unwrap();
        assert_eq!(there, [false, true, true, true]);
    }

    /// The only test that sets where they are kept: it holds for the whole program.
    #[test]
    fn a_program_is_known_by_its_texts_and_kinds() {
        let own = folder("key");
        keeps_in(&own, "a driver 1.0");
        let of = |texts: &[(u32, &str)]| key(texts).unwrap();
        let first = of(&[(1, "one"), (2, "two")]);
        assert_eq!(first, of(&[(1, "one"), (2, "two")]));
        for other in [[(1, "one"), (2, "twO")], [(1, "on"), (2, "etwo")], [(2, "one"), (1, "two")]]
        {
            assert_ne!(first, of(&other));
        }
        assert!(first.0.starts_with(&own));
        fs::remove_dir_all(&own).unwrap();
    }
}
