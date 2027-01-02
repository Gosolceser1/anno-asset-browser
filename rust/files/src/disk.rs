//! Files on the disk, also those in a .zip: a path may lead through one (`C:/x/mod.zip/data/a.cfg`),
//! which is then a folder like any other. Nothing is unpacked to the disk: a file is unpacked in
//! memory when somebody reads it. What a modder sends is read by these alone (`mods.rs`, `patch/`).
//!
//! A .zip comes from anywhere, so it is not trusted: a name that leads out of it is not taken, nor
//! is a program, and no size that it names is believed (`Zip::bytes`). Each is told (`refused`).
use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::extract::crc32;
use crate::inflate::{MOST, inflate_raw};

mod directory;

/// What Windows would run, and what a mod does not need to be seen. Our own choice, not the games'.
const PROGRAMS: [&str; 18] = [
    "exe", "dll", "com", "scr", "bat", "cmd", "ps1", "psm1", "vbs", "vbe", "js", "jse", "wsf",
    "hta", "msi", "msix", "lnk", "reg",
];
/// The marks of a .zip, by its specification (APPNOTE.TXT of PKWARE, 4.3): of a file, of its line in
/// the list at the end, and of the end; with their sizes.
const FILE: ([u8; 4], usize) = (*b"PK\x03\x04", 30);
const LINE: ([u8; 4], usize) = (*b"PK\x01\x02", 46);
const END: ([u8; 4], usize) = (*b"PK\x05\x06", 22);
/// A remark behind the end is as long as two bytes can say.
const REMARK: u64 = u16::MAX as u64;

struct Packed {
    /// As the .zip writes it.
    name: String,
    /// Where its own head begins.
    at: u64,
    stored: u64,
    size: u64,
    is_deflated: bool,
    sum: u32,
    time: u64,
}

#[derive(Default)]
struct Zip {
    /// A local header and its payload must both precede the central directory.
    directory: u64,
    /// By the name in lower case, as Windows finds a file.
    files: HashMap<String, Packed>,
    /// What each folder has in it, both in lower case, and as it is written.
    folders: HashMap<String, BTreeMap<String, String>>,
    refused: Vec<String>,
}

type Known = HashMap<PathBuf, (u64, Option<SystemTime>, Arc<Zip>)>;
static KNOWN: Mutex<Option<Known>> = Mutex::new(None);

fn short(own: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([own[at], own[at + 1]])
}

fn long(own: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([own[at], own[at + 1], own[at + 2], own[at + 3]])
}

fn read_at(file: &mut File, at: u64, size: u64) -> Result<Vec<u8>, String> {
    let mut own = Vec::new();
    file.seek(SeekFrom::Start(at)).map_err(|why| why.to_string())?;
    file.take(size).read_to_end(&mut own).map_err(|why| why.to_string())?;
    if own.len() as u64 == size { Ok(own) } else { Err("it ends too early".into()) }
}

/// The parts of a *name* in a .zip. Err: why it is not taken.
fn parts(name: &str) -> Result<Vec<&str>, &'static str> {
    if name.starts_with(['/', '\\']) {
        return Err("it begins at the root of a drive");
    }
    if name.contains([':', '\0']) {
        return Err("it names a drive");
    }
    let all: Vec<&str> =
        name.split(['/', '\\']).filter(|own| !own.is_empty() && *own != ".").collect();
    if all.contains(&"..") {
        return Err("it leads out of the .zip");
    }
    Ok(all)
}

/// The time of a .zip, which counts from 1980 and knows no zone, in seconds since 1970.
fn seconds(day: u16, time: u16) -> u64 {
    let (year, month) = (1980 + u64::from(day >> 9), u64::from(day >> 5 & 15).clamp(1, 12));
    // Years that begin in March: the day that some years have more is their last.
    let (year, month) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    let days = year * 365 + year / 4 - year / 100
        + year / 400
        + (month * 153 + 2) / 5
        + u64::from(day & 31).max(1)
        - 1;
    // 1970-01-01 counted so.
    let days = days - 719_468;
    let (hours, minutes) = (u64::from(time >> 11), u64::from(time >> 5 & 63));
    days * 86400 + hours * 3600 + minutes * 60 + u64::from(time & 31) * 2
}

impl Zip {
    fn read(path: &Path) -> Result<Self, String> {
        let mut file = File::open(path).map_err(|why| why.to_string())?;
        let size = file.metadata().map_err(|why| why.to_string())?.len();
        let from = size.saturating_sub(END.1 as u64 + REMARK);
        let last = read_at(&mut file, from, size - from)?;
        let is_end = |at: &usize| {
            last[*at..].starts_with(&END.0)
                && *at + END.1 + usize::from(short(&last, *at + 20)) == last.len()
        };
        // Even a complete-looking end marker may be part of a ZIP comment.
        let mut directory = Err("it is no .zip, or its end is missing".into());
        for end in (0..(last.len() + 1).saturating_sub(END.1)).rev().filter(is_end) {
            directory = directory::locate(&mut file, from + end as u64, &last[end..]);
            if directory.is_ok() {
                break;
            }
        }
        let (many, wide, at) = directory?;
        file.seek(SeekFrom::Start(at)).map_err(|why| why.to_string())?;
        let mut list = BufReader::new(file.take(wide));
        let mut zip = Self { directory: at, ..Self::default() };
        let mut line = [0; LINE.1];
        let mut tail = Vec::new();
        // Viewer memory budget for the index, including expanded folder prefixes.
        let mut budget = 512 * 1024 * 1024_usize;
        for _ in 0..many {
            list.read_exact(&mut line).map_err(|_| "short .zip directory entry")?;
            if !line.starts_with(&LINE.0) {
                return Err("its list of files is damaged".into());
            }
            let [name, extra, comment] = [28, 30, 32].map(|at| usize::from(short(&line, at)));
            tail.resize(name + extra + comment, 0);
            list.read_exact(&mut tail).map_err(|_| "short .zip directory record")?;
            let entry = directory::entry(&line, &tail[name..name + extra], at)?;
            let name = String::from_utf8_lossy(&tail[..name]);
            let too_big = "this .zip needs too much memory to index";
            budget = budget.checked_sub(512 + name.len() * 6).ok_or(too_big)?;
            zip.takes(&line, &name, entry, &mut budget).ok_or(too_big)?;
        }
        directory::finish(list)?;
        Ok(zip)
    }

    /// One *line* of the list, and its *name*.
    fn takes(
        &mut self,
        line: &[u8],
        name: &str,
        entry: directory::Entry,
        budget: &mut usize,
    ) -> Option<()> {
        let parts = match parts(name) {
            Ok(own) => own,
            Err(why) => {
                self.refused.push(format!("{name}: not taken: {why}"));
                return Some(());
            }
        };
        let Some((last, around)) = parts.split_last() else { return Some(()) };
        let is_folder = name.ends_with(['/', '\\']);
        let ending = last.rsplit_once('.').map_or("", |own| own.1).to_lowercase();
        let why = match short(line, 10) {
            _ if is_folder => None,
            _ if PROGRAMS.contains(&ending.as_str()) => Some("a program"),
            _ if short(line, 8) & 1 != 0 => Some("it has a password"),
            0 | 8 => None,
            _ => Some("it is packed in a way that is not read"),
        };
        if let Some(why) = why {
            self.refused.push(format!("{name}: not taken: {why}"));
            return Some(());
        }
        let mut folder = String::new();
        for part in around.iter().chain(is_folder.then_some(last)) {
            let own = part.to_lowercase();
            self.folders.entry(folder.clone()).or_default().insert(own.clone(), (*part).into());
            folder = below(&folder, &own);
            if !self.folders.contains_key(&folder) {
                *budget = budget.checked_sub(768 + 4 * folder.len())?;
                self.folders.entry(folder.clone()).or_default();
            }
        }
        if is_folder {
            return Some(());
        }
        let own = last.to_lowercase();
        self.folders.entry(folder.clone()).or_default().insert(own.clone(), (*last).into());
        let packed = Packed {
            name: name.into(),
            at: entry.at,
            stored: entry.stored,
            size: entry.size,
            is_deflated: short(line, 10) == 8,
            sum: long(line, 16),
            time: seconds(short(line, 14), short(line, 12)),
        };
        if let Some(first) = self.files.insert(below(&folder, &own), packed) {
            self.refused.push(format!("{}: it is there twice, the last one is taken", first.name));
        }
        Some(())
    }

    fn bytes(&self, zip: &Path, name: &str) -> Result<Vec<u8>, String> {
        let mut file = File::open(zip).map_err(|why| why.to_string())?;
        self.member(&mut file, name)
    }

    fn member(&self, file: &mut File, name: &str) -> Result<Vec<u8>, String> {
        let own = self.files.get(name).ok_or("there is no such file in the .zip")?;
        // A small file can say that it is a huge one.
        let most =
            if own.is_deflated { own.stored.saturating_mul(MOST as u64) } else { own.stored };
        // The viewer returns a complete member in memory. Limit both buffers separately.
        if own.stored.max(own.size) > 1024 * 1024 * 1024 {
            return Err("this .zip member exceeds the viewer's 1 GiB read limit".into());
        }
        if own.size > most || (!own.is_deflated && own.stored != own.size) {
            return Err("it is damaged: it cannot be as large as it says".into());
        }
        let head = read_at(file, own.at, FILE.1 as u64)?;
        if !head.starts_with(&FILE.0)
            || short(&head, 6) & 1 != 0
            || short(&head, 8) != if own.is_deflated { 8 } else { 0 }
        {
            return Err("it is damaged: it does not begin where the list says".into());
        }
        let skips = FILE.1 as u64 + u64::from(short(&head, 26)) + u64::from(short(&head, 28));
        if skips > self.directory - own.at - own.stored {
            return Err("a .zip member overlaps the directory".into());
        }
        let name = read_at(file, own.at + FILE.1 as u64, u64::from(short(&head, 26)))?;
        if String::from_utf8_lossy(&name) != own.name {
            return Err("the .zip directory names a different file".into());
        }
        let bytes = read_at(file, own.at + skips, own.stored)?;
        let bytes = if own.is_deflated {
            let size = usize::try_from(own.size).map_err(|why| why.to_string())?;
            inflate_raw(&bytes, size).ok_or("it is damaged")?
        } else {
            bytes
        };
        if crc32(&bytes) == own.sum { Ok(bytes) } else { Err("it is damaged".into()) }
    }
}

fn below(folder: &str, name: &str) -> String {
    if folder.is_empty() { name.into() } else { format!("{folder}/{name}") }
}

pub fn is_zip(path: &Path) -> bool {
    path.extension().is_some_and(|own| own.eq_ignore_ascii_case("zip")) && path.is_file()
}

/// The .zip through which *path* leads, or which it is, and what it is called in there, in lower
/// case; None there: it leads out of it.
fn through(path: &Path) -> Option<(&Path, Option<String>)> {
    let zip = path.ancestors().find(|own| is_zip(own))?;
    Some((zip, member_name(zip, path)))
}

fn member_name(zip: &Path, path: &Path) -> Option<String> {
    let mut inside: Vec<String> = Vec::new();
    for part in path.strip_prefix(zip).ok()?.components() {
        match part {
            Component::Normal(own) => inside.push(own.to_string_lossy().to_lowercase()),
            Component::CurDir => {}
            Component::ParentDir if inside.pop().is_some() => {}
            _ => return None,
        }
    }
    Some(inside.join("/"))
}

/// A single pass over the virtual files of one mod. Revalidate the archive
/// through zip() on each new pass. Never store a handle on a mod or game.
pub(crate) struct Batch {
    archive: Option<(PathBuf, Arc<Zip>, File)>,
}

impl Batch {
    pub(crate) fn new(folder: &Path) -> Self {
        let archive = through(folder).and_then(|(path, name)| {
            name?;
            let file = File::open(path).ok()?;
            Some((path.to_owned(), zip(path).ok()?, file))
        });
        Self { archive }
    }

    /// Only a real ZIP directory supplies trusted virtual children. Files
    /// reached on disk still need the caller's normal symlink checks.
    pub(crate) fn children(&self, folder: &Path) -> Option<Vec<(PathBuf, bool)>> {
        let (path, zip, _) = self.archive.as_ref()?;
        let name = member_name(path, folder)?;
        let mut children: Vec<_> = zip
            .folders
            .get(&name)?
            .iter()
            .map(|(key, child)| (folder.join(child), zip.folders.contains_key(&below(&name, key))))
            .collect();
        children.sort_unstable();
        Some(children)
    }

    pub(crate) fn read(&mut self, path: &Path) -> Result<Vec<u8>, String> {
        if let Some((root, archive, file)) = self.archive.as_mut()
            && let Some(name) = member_name(root, path)
        {
            return archive.member(file, &name);
        }
        read(path)
    }

    pub(crate) fn about(&self, path: &Path) -> Option<(u64, u64)> {
        if let Some((root, archive, _)) = &self.archive
            && let Some(name) = member_name(root, path)
        {
            return archive.files.get(&name).map(|entry| (entry.size, entry.time));
        }
        about(path)
    }
}

/// The list of a .zip, read anew when the file is another one than it was.
fn zip(path: &Path) -> Result<Arc<Zip>, String> {
    let about = fs::metadata(path).map_err(|why| why.to_string())?;
    let (size, time) = (about.len(), about.modified().ok());
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    let known = known.get_or_insert_default();
    if let Some(own) = known.get(path).filter(|own| (own.0, own.1) == (size, time)) {
        return Ok(own.2.clone());
    }
    let own = Arc::new(Zip::read(path)?);
    known.insert(path.into(), (size, time, own.clone()));
    Ok(own)
}

pub fn read(path: &Path) -> Result<Vec<u8>, String> {
    match through(path) {
        Some((own, Some(name))) => zip(own)?.bytes(own, &name),
        Some((_, None)) => Err("it leads out of the .zip".into()),
        None => fs::read(path).map_err(|why| why.to_string()),
    }
}

/// What is in a *folder*, by name.
pub fn sorted(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let told = |why: String| format!("{}: {why}", folder.display());
    let mut all: Vec<PathBuf> = match through(folder) {
        Some((own, name)) => {
            let zip = zip(own).map_err(told)?;
            let inside = name.as_ref().and_then(|name| zip.folders.get(name));
            let inside = inside.ok_or_else(|| told("there is no such folder".into()))?;
            inside.values().map(|own| folder.join(own)).collect()
        }
        None => {
            let all = fs::read_dir(folder).map_err(|why| told(why.to_string()))?;
            all.flatten().map(|own| own.path()).collect()
        }
    };
    all.sort();
    Ok(all)
}

/// A .zip is a folder, also a damaged one: who reads it is told why.
pub fn is_dir(path: &Path) -> bool {
    match through(path) {
        Some((own, Some(name))) => {
            name.is_empty() || zip(own).is_ok_and(|own| own.folders.contains_key(&name))
        }
        Some(_) => false,
        None => path.is_dir(),
    }
}

pub fn is_file(path: &Path) -> bool {
    match through(path) {
        Some((own, Some(name))) => zip(own).is_ok_and(|own| own.files.contains_key(&name)),
        Some(_) => false,
        None => path.is_file(),
    }
}

/// How many bytes a file has, and when it was changed, in seconds since 1970.
pub fn about(path: &Path) -> Option<(u64, u64)> {
    if let Some((own, name)) = through(path) {
        let zip = zip(own).ok()?;
        return zip.files.get(&name?).map(|own| (own.size, own.time));
    }
    let own = fs::metadata(path).ok()?;
    let time = own.modified().ok().and_then(|own| own.duration_since(UNIX_EPOCH).ok());
    Some((own.len(), time.map_or(0, |own| own.as_secs())))
}

/// What of a .zip was not taken, and why. Nothing for a folder.
pub fn refused(path: &Path) -> Vec<String> {
    if !is_zip(path) {
        return Vec::new();
    }
    zip(path).map_or_else(|_| Vec::new(), |own| own.refused.clone())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A .zip of *files*, stored as they are: name, bytes, how it says that it is packed.
    pub(crate) fn packed(files: &[(&str, &[u8], u16)]) -> Vec<u8> {
        let (mut made, mut list) = (Vec::new(), Vec::new());
        for (name, bytes, method) in files {
            let at = made.len() as u32;
            let mut head = Vec::new();
            // 2026-12-29, 13:14:16.
            for own in [0_u16, *method, 13 << 11 | 14 << 5 | 8, 46 << 9 | 12 << 5 | 29] {
                head.extend(own.to_le_bytes());
            }
            for own in [crc32(bytes), bytes.len() as u32, bytes.len() as u32] {
                head.extend(own.to_le_bytes());
            }
            head.extend((name.len() as u16).to_le_bytes());
            head.extend([0, 0]);
            made.extend(FILE.0);
            made.extend([20, 0]);
            made.extend(&head);
            made.extend(name.as_bytes());
            made.extend(*bytes);
            list.extend(LINE.0);
            list.extend([20, 0, 20, 0]);
            list.extend(&head);
            list.extend([0; 10]);
            list.extend(at.to_le_bytes());
            list.extend(name.as_bytes());
        }
        let many = (files.len() as u16).to_le_bytes();
        let (at, wide) = ((made.len() as u32).to_le_bytes(), (list.len() as u32).to_le_bytes());
        made.extend(list);
        made.extend(END.0);
        made.extend([0; 4]);
        made.extend([many, many].concat());
        made.extend([wide, at].concat());
        made.extend([0, 0]);
        made
    }

    /// A file that goes with the test.
    struct Place(PathBuf);

    impl Drop for Place {
        fn drop(&mut self) {
            _ = fs::remove_file(&self.0);
        }
    }

    fn place(name: &str, bytes: &[u8]) -> Place {
        let own = std::env::temp_dir().join(format!("anno-{name}-{}.zip", std::process::id()));
        fs::write(&own, bytes).unwrap();
        Place(own)
    }

    #[test]
    fn a_zip_is_a_folder() {
        let files: [(&str, &[u8], u16); 3] =
            [("Mod/Data/A.cfg", b"one", 0), ("Mod/maps/", b"", 0), ("Mod\\b.txt", b"two", 0)];
        let own = place("folder", &packed(&files));
        let root = own.0.join("Mod");
        assert!(is_dir(&own.0) && is_dir(&root) && is_dir(&root.join("maps")));
        assert!(!is_dir(&root.join("Data/A.cfg")) && is_file(&root.join("data/a.CFG")));
        assert_eq!(sorted(&own.0).unwrap(), std::slice::from_ref(&root));
        assert_eq!(sorted(&root).unwrap(), ["Data", "b.txt", "maps"].map(|own| root.join(own)));
        assert_eq!(read(&root.join("Data/../data/a.cfg")).unwrap(), b"one");
        // 2026-12-29T13:14:16Z
        assert_eq!(about(&root.join("b.txt")), Some((3, 1_798_550_056)));
        assert!(read(&root.join("c.txt")).is_err() && sorted(&root.join("no")).is_err());
        assert!(refused(&own.0).is_empty());
    }

    #[test]
    fn mods_open_in_both_games_with_classic_and_zip64_directories() {
        use crate::game::Which;
        let manifest = br#"{"ModID":"fixture","Version":"1.0"}"#;
        let old = packed(&[("a/modinfo.json", manifest, 0), ("a/data/one.cfg", b"hello", 0)]);
        for (name, bytes) in [("small", old.clone()), ("large", as_zip64(old))] {
            let path = place(name, &bytes);
            for game in [Which::Anno117, Which::Anno1800] {
                let mods = crate::mods::read(std::slice::from_ref(&path.0)).unwrap();
                let (mods, problems) = crate::patch::order::ordered(game, mods);
                assert!(problems.is_empty(), "{problems:?}");
                assert_eq!(mods.len(), 1);
                assert_eq!(mods[0].id.as_deref(), Some("fixture"));
                assert_eq!(read(&mods[0].files[0].path).unwrap(), b"hello");
            }
        }
    }

    fn as_zip64(mut data: Vec<u8>) -> Vec<u8> {
        let mut end = data.split_off(data.len() - END.1);
        let at = data.len() as u64;
        data.extend(b"PK\x06\x06");
        data.extend(44_u64.to_le_bytes());
        data.extend([45, 0, 45, 0]);
        data.extend([0; 8]);
        for value in [
            short(&end, 8).into(),
            short(&end, 10).into(),
            u64::from(long(&end, 12)),
            long(&end, 16).into(),
        ] {
            data.extend(value.to_le_bytes());
        }
        data.extend(b"PK\x06\x07");
        data.extend([0; 4]);
        data.extend(at.to_le_bytes());
        data.extend(1_u32.to_le_bytes());
        end[8..12].fill(255);
        data.extend(end);
        data
    }

    #[test]
    fn classic_count_limit_and_signatures_inside_comments() {
        let mut data = packed(&vec![("folder/", &b""[..], 0); u16::MAX as usize]);
        let end = data.len() - END.1;
        let last = end - LINE.1 - "folder/".len();
        data[last + 32] = 20;
        let length = long(&data, end + 12) + 20;
        data[end + 12..end + 16].copy_from_slice(&length.to_le_bytes());
        data[end + 20] = 22;
        data.splice(end..end, *b"PK\x06\x07ordinary comment");
        data.extend(END.0);
        data.extend([0; 18]);
        let path = place("literal-count", &data);
        assert!(Zip::read(&path.0).unwrap().folders.contains_key("folder"));
    }

    #[test]
    fn reading_a_member_rechecks_local_bounds_and_identity() {
        let mut archive = as_zip64(packed(&[("a", b"x", 0)]));
        for byte in [6, 8, 26, 28, 30] {
            let old = archive[byte];
            archive[byte] = 255;
            let path = place("bad-local", &archive);
            let index = Zip::read(&path.0).unwrap();
            assert!(index.bytes(&path.0, "a").is_err(), "byte {byte}");
            archive[byte] = old;
        }
    }

    #[test]
    fn zip64_end_is_checked_even_when_the_classic_sizes_fit() {
        let archive = as_zip64(packed(&[("one.cfg", b"yes", 0)]));
        let start = archive.len() - END.1 - 20 - 56;
        let mut full = archive.clone();
        full[start + 80..start + 96].fill(255);
        let path = place("all-wide", &full);
        assert_eq!(read(&path.0.join("one.cfg")).unwrap(), b"yes");
        // Signature, record size, disk numbers, counts, length, offset,
        // locator, offset to record, number of disks, and old header.
        for i in [0, 4, 16, 20, 24, 32, 40, 48, 56, 60, 64, 72, 80, 82, 84, 88, 92, 96] {
            let mut damaged = archive.clone();
            damaged[start + i] ^= 1;
            let path = place("wrong-end", &damaged);
            assert!(Zip::read(&path.0).is_err(), "byte {i}");
        }
    }

    #[test]
    fn all_zip64_fields_keep_their_high_bits_and_check_ranges() {
        let mut line = [0; LINE.1];
        for start in [20, 24, 42] {
            line[start..start + 4].fill(255);
        }
        line[34..36].fill(255);
        let mut extra = vec![1, 0, 28, 0];
        let size = 1_u64 << 35;
        let stored = 1_u64 << 33;
        let at = 1_u64 << 34;
        for value in [size, stored, at] {
            extra.extend(value.to_le_bytes());
        }
        extra.extend([0; 4]);
        let limit = at + stored + FILE.1 as u64;
        let found = directory::entry(&line, &extra, limit).unwrap();
        assert_eq!((found.size, found.stored, found.at), (size, stored, at));
        assert!(directory::entry(&line, &extra, limit - 1).is_err());
        assert!(directory::entry(&line, &[extra.clone(), extra.clone()].concat(), limit).is_err());
        for end in 0..extra.len() {
            assert!(directory::entry(&line, &extra[..end], limit).is_err());
        }
        extra[20..28].fill(255);
        assert!(directory::entry(&line, &extra, u64::MAX).is_err());
    }

    #[test]
    fn zip64_member_fields_follow_only_their_own_sentinels() {
        let mut archive = packed(&[("a", b"x", 0), ("b", b"test", 0)]);
        let end = archive.len() - END.1;
        let second = long(&archive, end + 16) as usize + LINE.1 + 1;
        let at = long(&archive, second + 42);
        let mut extra = vec![9, 0, 1, 0, 42, 1, 0, 20, 0];
        extra.extend(4_u64.to_le_bytes());
        extra.extend(u64::from(at).to_le_bytes());
        extra.extend([0; 4]);
        archive[second + 20..second + 24].fill(255);
        archive[second + 42..second + 46].fill(255);
        archive[second + 34..second + 36].fill(255);
        archive[second + 30] = extra.len() as u8;
        archive[end + 12] += extra.len() as u8;
        archive.splice(end..end, extra);
        let path = place("partial", &archive);
        assert_eq!(read(&path.0.join("b")).unwrap(), b"test");
        for i in [5, 7, 16, 24, 25] {
            let mut bad = archive.clone();
            bad[end + i] = 255;
            assert!(Zip::read(&place("bad-member", &bad).0).is_err(), "extra {i}");
        }
    }

    #[test]
    #[ignore = "read-only discovery of a mod ZIP64 archive in ANNO_ZIP"]
    fn zip64_mod() {
        let path = PathBuf::from(std::env::var_os("ANNO_ZIP").unwrap());
        let found = zip(&path).unwrap();
        assert!(!sorted(&path).unwrap().is_empty());
        assert!(found.files.len() > u16::MAX as usize);
        let mods = crate::mods::read(std::slice::from_ref(&path)).unwrap();
        assert!(!mods.is_empty());
        let cfgs = found.files.iter().filter(|(name, _)| name.ends_with(".cfg"));
        println!(
            "{} files, {} CFGs, {} mods, {} refused",
            found.files.len(),
            cfgs.clone().count(),
            mods.len(),
            found.refused.len()
        );
        for deflated in [true, false] {
            if let Some((name, member)) =
                cfgs.clone().find(|(_, member)| member.is_deflated == deflated)
            {
                let bytes = read(&path.join(name)).unwrap();
                assert_eq!(member.size, bytes.len() as u64);
                println!("deflated={deflated}, read {} bytes", bytes.len());
            }
        }
    }

    #[test]
    fn no_name_leads_out_and_no_program_comes_in() {
        let bad = ["../a.cfg", "x/../../a.cfg", "C:/a.cfg", "/a.cfg", "\\\\pc\\a.cfg", "x/Run.EXE"];
        let mut files: Vec<(&str, &[u8], u16)> =
            bad.iter().map(|own| (*own, &b"x"[..], 0)).collect();
        files.extend([("ok.cfg", &b"x"[..], 0), ("odd.cfg", b"x", 99), ("OK.cfg", b"y", 0)]);
        let own = place("bad", &packed(&files));
        assert_eq!(sorted(&own.0).unwrap(), [own.0.join("OK.cfg")]);
        assert_eq!(read(&own.0.join("ok.cfg")).unwrap(), b"y");
        let told = refused(&own.0);
        assert_eq!(told.len(), 8, "{told:?}");
        assert!(bad.iter().zip(&told).all(|(name, told)| told.starts_with(name)));
        // Nor does a path that somebody asks for: the .zip itself lies there.
        let out = own.0.join("..").join(own.0.file_name().unwrap());
        assert!(read(&out).is_err() && !is_file(&out) && about(&out).is_none());
    }

    #[test]
    fn a_damaged_zip_is_told() {
        let whole = packed(&[("a.cfg", b"some bytes", 0), ("b.cfg", b"others", 8)]);
        for cut in 0..whole.len() {
            let own = place("cut", &whole[..cut]);
            assert!(is_dir(&own.0) && sorted(&own.0).is_err(), "{cut}");
        }
        let mut other = whole.clone();
        let at = other.windows(4).position(|own| own == b"some").unwrap();
        other[at] = b'S';
        let own = place("other", &other);
        assert_eq!(read(&own.0.join("a.cfg")).unwrap_err(), "it is damaged");
        assert!(read(&own.0.join("b.cfg")).is_err());
    }

    #[test]
    #[ignore = "needs a .zip in ANNO_ZIP, and the same as a folder in ANNO_LOOSE"]
    fn a_real_zip_has_the_same_files_as_its_folder() {
        fn compare(one: &Path, other: &Path) -> usize {
            let (own, next) = (sorted(one).unwrap(), sorted(other).unwrap());
            assert_eq!(own.len(), next.len(), "{}", one.display());
            let pair = |(own, next): (&PathBuf, &PathBuf)| {
                assert_eq!(own.file_name(), next.file_name());
                if is_dir(own) {
                    return compare(own, next);
                }
                assert_eq!(read(own).unwrap(), fs::read(next).unwrap(), "{}", own.display());
                1
            };
            own.iter().zip(&next).map(pair).sum()
        }
        let zip = PathBuf::from(std::env::var("ANNO_ZIP").unwrap());
        let folder = PathBuf::from(std::env::var("ANNO_LOOSE").unwrap());
        let files = compare(&zip.join(folder.file_name().unwrap()), &folder);
        println!("{files} files the same, refused: {:?}", refused(&zip));
        assert!(files > 0);
    }
}
