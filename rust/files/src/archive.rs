//! The games' RDA archives (V2.2): which files are in them, and their bytes.
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError, mpsc};
use std::thread;

use crate::inflate::inflate;

const MAGIC: &[u8] = b"Resource File V2.2";
pub(crate) const FIRST_BLOCK: u64 = 0x310;
pub(crate) const HEADER: usize = 0x20;
const ENTRY: usize = 0x230;
const NAME: usize = 0x208; // bytes of the name in an entry; the numbers follow
pub(crate) const SIZES: u64 = 16; // before the header of a block that is one packed piece
/// Blocks whose headers are nearer to each other than this are read together. Half of the
/// entries of Anno 1800 are blocks of their own, with nothing but the name of a deleted file.
const NEAR: u64 = 4096;
const TOGETHER: u64 = 1 << 20;

const PACKED: u32 = 1;
const ENCRYPTED: u32 = 2;
pub(crate) const ONE_PIECE: u32 = 4;
pub(crate) const DELETED: u32 = 8;

/// One entry of an archive's lists, as it stands there.
#[derive(Clone)]
pub struct Entry {
    pub flags: u32,
    pub name: String,
    pub offset: u64,
    pub stored: u64,
    pub size: u64,
    /// When it was made, in seconds since 1970; 0: not said.
    pub time: u64,
    /// The packed piece that holds the file, for a block that is one: offset, stored, unpacked. None too where the
    /// piece is not packed, as each of the four of Anno 1800 (data8): its files lie there as they are, and nobody
    /// has to read 42 MB for one of them.
    piece: Option<(u64, u64, u64)>,
}

impl Entry {
    /// An entry without bytes, for the tests.
    #[cfg(test)]
    pub(crate) fn plain(name: &str, size: u64, is_deleted: bool) -> Self {
        let flags = if is_deleted { DELETED } else { 0 };
        Self { flags, name: name.into(), offset: 0, stored: size, size, time: 0, piece: None }
    }

    pub fn is_deleted(&self) -> bool {
        self.flags & DELETED != 0
    }
}

pub struct Archive {
    pub name: String,
    pub path: PathBuf,
    pub entries: Vec<Entry>,
}

pub(crate) fn read(file: &mut (impl Read + Seek), at: u64, size: u64) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(size as usize).map_err(|error| error.to_string())?;
    file.seek(SeekFrom::Start(at)).map_err(|error| error.to_string())?;
    file.take(size).read_to_end(&mut bytes).map_err(|error| error.to_string())?;
    if bytes.len() as u64 != size {
        return Err(format!("{size} bytes at {at:#x} run past the end"));
    }
    Ok(bytes)
}

/// A file, and what of it was read ahead.
struct Ahead<'a, F> {
    file: &'a mut F,
    size: u64,
    begins: u64,
    bytes: Vec<u8>,
}

impl<F: Read + Seek> Ahead<'_, F> {
    /// Read what follows *at*, unless that was read already.
    fn look(&mut self, at: u64) -> Result<(), String> {
        let ends = self.begins + self.bytes.len() as u64;
        if at < self.begins || at + NEAR > ends && ends < self.size {
            self.bytes = read(self.file, at, TOGETHER.min(self.size.saturating_sub(at)))?;
            self.begins = at;
        }
        Ok(())
    }

    fn read(&mut self, at: u64, size: u64) -> Result<Vec<u8>, String> {
        let known = || {
            let from = usize::try_from(at.checked_sub(self.begins)?).ok()?;
            self.bytes.get(from..from.checked_add(size as usize)?)
        };
        match known() {
            Some(own) => Ok(own.to_vec()),
            None => read(self.file, at, size),
        }
    }
}

fn number<const N: usize>(bytes: &[u8], at: usize) -> [u8; N] {
    bytes.get(at..at + N).and_then(|found| found.try_into().ok()).unwrap_or([0; N])
}

pub(crate) fn long(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(number(bytes, at))
}

pub(crate) fn short(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(number(bytes, at))
}

impl Archive {
    pub(crate) fn open(path: &Path) -> Result<Self, String> {
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let entries = Self::entries(path).map_err(|problem| format!("{name}: {problem}"))?;
        Ok(Self { name, path: path.into(), entries })
    }

    fn entries(path: &Path) -> Result<Vec<Entry>, String> {
        let mut file = File::open(path).map_err(|error| error.to_string())?;
        let size = file.metadata().map_err(|error| error.to_string())?.len();
        Self::lists(&mut file, size)
    }

    fn lists(file: &mut (impl Read + Seek), size: u64) -> Result<Vec<Entry>, String> {
        let head = read(file, 0, FIRST_BLOCK + 8)?;
        if !head.starts_with(MAGIC) {
            return Err("not an RDA archive V2.2".into());
        }
        let mut entries = Vec::new();
        let mut at = long(&head, FIRST_BLOCK as usize);
        let file = &mut Ahead { file, size, begins: 0, bytes: Vec::new() };
        while at < size {
            let header = file.read(at, HEADER as u64)?;
            let next = long(&header, 24);
            if next <= at {
                return Err(format!("the blocks do not go on at {at:#x}"));
            }
            Self::block(file, at, &header, &mut entries)
                .map_err(|problem| format!("block at {at:#x}: {problem}"))?;
            if next - at < NEAR {
                file.look(at)?;
            }
            at = next;
        }
        if at != size {
            return Err(format!("its blocks end at {at:#x}, the file at {size:#x}"));
        }
        Ok(entries)
    }

    fn block(
        file: &mut Ahead<impl Read + Seek>,
        at: u64,
        header: &[u8],
        entries: &mut Vec<Entry>,
    ) -> Result<(), String> {
        let (flags, count) = (short(header, 0), short(header, 4) as usize);
        let (stored, size) = (long(header, 8), long(header, 16));
        if count == 0 {
            return Ok(());
        }
        if flags & ENCRYPTED != 0 {
            return Err("encrypted, which no file of this version was known to be".into());
        }
        let is_piece = flags & ONE_PIECE != 0;
        let end = at - if is_piece { SIZES } else { 0 };
        let start = end.checked_sub(stored).ok_or("its list begins before the file")?;
        let mut list = file.read(start, stored)?;
        if flags & PACKED != 0 {
            list = inflate(&list, size as usize).ok_or("its list does not unpack")?;
        }
        if list.len() != count * ENTRY {
            return Err(format!("{count} files, but a list of {} bytes", list.len()));
        }
        let (mut piece, mut begins) = (None, 0);
        if is_piece {
            let sizes = file.read(end, SIZES)?;
            let (stored, size) = (long(&sizes, 0), long(&sizes, 8));
            let at = start.checked_sub(stored).ok_or("its files begin before the file")?;
            if flags & PACKED != 0 {
                piece = Some((at, stored, size));
            } else {
                begins = at;
            }
        }
        entries.extend(list.chunks_exact(ENTRY).map(|entry| {
            let letters: Vec<u16> = entry[..NAME]
                .chunks_exact(2)
                .map(|two| u16::from_le_bytes([two[0], two[1]]))
                .take_while(|&one| one != 0)
                .collect();
            Entry {
                flags,
                name: String::from_utf16_lossy(&letters),
                offset: begins.saturating_add(long(entry, NAME)),
                stored: long(entry, NAME + 8),
                size: long(entry, NAME + 16),
                time: long(entry, NAME + 24),
                piece,
            }
        }));
        Ok(())
    }
}

/// The number of an archive's name, by which 1800 counts them.
fn count_in(name: &str) -> u64 {
    let digits: String = name
        .chars()
        .skip_while(|one| !one.is_ascii_digit())
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().unwrap_or(0)
}

/// An archive that cannot be read, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    pub name: String,
    pub path: PathBuf,
    pub why: String,
}

impl Unread {
    /// What the user has to know of it. The games go on without it too (Anno 1800: 0x14007e402 to
    /// 0x14007e437 test no result; Anno 117: 0x1403ddaf0 opens one when a file of it is wanted).
    pub fn told(&self) -> String {
        let what = "Its files are missing here, or are shown as an older archive has them";
        format!("{}. {what}", self.why)
    }
}

/// The archives of `opens`; those that cannot be read are told to who started the program.
pub fn open_all(folder: &Path) -> Result<Vec<Archive>, String> {
    let (all, unread) = opens(folder, &|_, _| ())?;
    unread.iter().for_each(|own| eprintln!("{}", own.told()));
    Ok(all)
}

/// Hears how many of how many are done.
pub type Told<'a> = dyn Fn(usize, usize) + Sync + 'a;

/// All archives in *folder*: data0, data1 and so on, then the others by number and name. One that
/// is damaged stands beside them. *told* hears of each when it is read, also of a damaged one,
/// from any thread but one after the other and in order. Err: none can be read.
pub fn opens(folder: &Path, told: &Told) -> Result<(Vec<Archive>, Vec<Unread>), String> {
    let list =
        std::fs::read_dir(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let mut names: Vec<String> = list
        .flatten()
        .map(|one| one.file_name().to_string_lossy().into_owned())
        .filter(|name| name.to_lowercase().ends_with(".rda"))
        .collect();
    names.sort_by_key(|name| (!name.starts_with("data"), count_in(name), name.clone()));
    if names.is_empty() {
        return Err(format!("{}: no archives", folder.display()));
    }
    let (mut all, mut unread) = (Vec::new(), Vec::new());
    let done = Mutex::new(0);
    let opened = each(&names, |name| {
        let own = Archive::open(&folder.join(name));
        let mut done = done.lock().unwrap_or_else(PoisonError::into_inner);
        *done += 1;
        told(*done, names.len());
        own
    });
    for (name, own) in names.into_iter().zip(opened) {
        match own {
            Ok(own) => all.push(own),
            Err(why) => unread.push(Unread { path: folder.join(&name), name, why }),
        }
    }
    match unread.first() {
        Some(own) if all.is_empty() => Err(own.why.clone()),
        _ => Ok((all, unread)),
    }
}

/// What *work* makes of each of the *items*, in their order; all cores work.
pub(crate) fn each<I: Sync, T: Send>(items: &[I], work: impl Fn(&I) -> T + Sync) -> Vec<T> {
    let cores = thread::available_parallelism().map_or(1, |cores| cores.get());
    let next = AtomicUsize::new(0);
    let (send, receive) = mpsc::channel();
    thread::scope(|scope| {
        for _ in 0..cores.min(items.len()) {
            let (send, next, work) = (send.clone(), &next, &work);
            scope.spawn(move || {
                while let Some((index, item)) = Some(next.fetch_add(1, Ordering::Relaxed))
                    .and_then(|index| Some((index, items.get(index)?)))
                {
                    let _ = send.send((index, work(item)));
                }
            });
        }
        drop(send);
        let mut done: Vec<(usize, T)> = receive.into_iter().collect();
        done.sort_unstable_by_key(|&(index, _)| index);
        done.into_iter().map(|(_, one)| one).collect()
    })
}

/// A file as the game sees it: the entry of the last archive that has it.
#[derive(Clone)]
pub struct Live<'a> {
    pub archive: &'a Archive,
    pub entry: &'a Entry,
}

impl Live<'_> {
    /// By this they are in the order in which they lie on the disk.
    pub fn place(&self) -> impl Ord {
        let entry = self.entry;
        (self.archive.path.as_path(), entry.piece, entry.offset, entry.name.as_str())
    }
}

/// The files that are there after all *archives*, in their order: a later one replaces a file
/// or deletes it. For each name in lower case the numbers of its archive and its entry.
pub fn table(archives: &[Archive]) -> HashMap<String, (usize, usize)> {
    chosen(archives, |_| true)
}

fn chosen(archives: &[Archive], wanted: impl Fn(&str) -> bool) -> HashMap<String, (usize, usize)> {
    let mut found = HashMap::new();
    for (index, archive) in archives.iter().enumerate() {
        // An archive's own deletions are of what the earlier ones hold.
        for entry in archive.entries.iter().filter(|entry| entry.is_deleted()) {
            found.remove(&entry.name.to_lowercase());
        }
        for (number, entry) in archive.entries.iter().enumerate().filter(|(_, one)| !one.is_deleted()) {
            let name = entry.name.to_lowercase();
            if wanted(&name) {
                found.insert(name, (index, number));
            }
        }
    }
    found
}

/// Those files whose names in lower case are *wanted*, by archive and place.
pub fn live<'a>(archives: &'a [Archive], wanted: impl Fn(&str) -> bool) -> Vec<Live<'a>> {
    let mut found: Vec<(usize, &Entry)> = chosen(archives, wanted)
        .into_values()
        .map(|(index, number)| (index, &archives[index].entries[number]))
        .collect();
    found.sort_by_key(|(index, entry)| (*index, entry.piece, entry.offset, &entry.name));
    found.into_iter().map(|(index, entry)| Live { archive: &archives[index], entry }).collect()
}

/// Put *files* in the order in which they lie on the disk.
pub(crate) fn sort(files: &mut [Live]) {
    files.sort_unstable_by(|one, next| {
        let of = |live: &Live| (live.entry.piece, live.entry.offset);
        let archives = one.archive.path.cmp(&next.archive.path);
        archives.then(of(one).cmp(&of(next))).then_with(|| one.entry.name.cmp(&next.entry.name))
    });
}

/// The bytes of one file.
pub fn bytes(own: &Live) -> Result<Vec<u8>, String> {
    if own.entry.piece.is_some() {
        let found = kept(std::slice::from_ref(own)).pop();
        return found.unwrap_or_else(|| Err(own.entry.name.clone()));
    }
    let (archive, entry) = (own.archive, own.entry);
    File::open(&archive.path)
        .map_err(|error| error.to_string())
        .and_then(|mut file| read(&mut file, entry.offset, entry.stored))
        .and_then(|raw| unpack(entry, raw, entry.size))
        .map_err(|problem| format!("{}: {}: {problem}", archive.name, entry.name))
}

/// What *work* makes of the bytes of each of the *files*, which are as `live` gives them, in
/// their order. All cores work; a packed piece is unpacked once.
pub fn with_bytes<T: Send>(
    files: &[Live],
    work: impl Fn(&Live, &[u8]) -> T + Sync,
) -> Vec<Result<T, String>> {
    with_bytes_until(&AtomicBool::new(false), files, work)
}

/// The bytes of each of the *files*, in their order, for somebody who keeps them.
pub fn kept(files: &[Live]) -> Vec<Result<Vec<u8>, String>> {
    with_own(&AtomicBool::new(false), files, |_, bytes| bytes.into_owned())
}

/// As `with_bytes`, until *stop* is set: the files that are not read by then have a problem instead.
pub fn with_bytes_until<T: Send>(
    stop: &AtomicBool,
    files: &[Live],
    work: impl Fn(&Live, &[u8]) -> T + Sync,
) -> Vec<Result<T, String>> {
    with_own(stop, files, |own, bytes| work(own, &bytes))
}

/// What *work* makes of the archive at *path*, which stays open for the next question of the same thread: the files of an
/// archive are asked for one after the other, and opening it takes as long as reading a small one. Only for the threads
/// of `each`: they end with their work, and with them the archive is closed.
fn in_open<T>(path: &Path, work: impl FnOnce(&mut File) -> Result<T, String>) -> Result<T, String> {
    thread_local! {
        static OPEN: RefCell<Option<(PathBuf, File)>> = const { RefCell::new(None) };
    }
    OPEN.with_borrow_mut(|open| {
        let own = match open.take() {
            Some(own) if own.0 == path => own,
            _ => (path.to_owned(), File::open(path).map_err(|error| error.to_string())?),
        };
        work(&mut open.insert(own).1)
    })
}

/// The same; *work* may keep the bytes, which are no copy but for those of a packed piece.
fn with_own<T: Send>(
    stop: &AtomicBool,
    files: &[Live],
    work: impl Fn(&Live, Cow<[u8]>) -> T + Sync,
) -> Vec<Result<T, String>> {
    let together: Vec<&[Live]> = files
        .chunk_by(|one, next| {
            one.entry.piece.is_some()
                && one.entry.piece == next.entry.piece
                && one.archive.path == next.archive.path
        })
        .collect();
    each(&together, |files| {
        let (archive, first) = (files[0].archive, files[0].entry);
        let (at, stored, size) = first.piece.unwrap_or((first.offset, first.stored, first.size));
        let raw = if stop.load(Ordering::Relaxed) {
            Err("stopped".to_string())
        } else {
            in_open(&archive.path, |file| read(file, at, stored))
        };
        let whole = raw.and_then(|raw| unpack(first, raw, size));
        let told = |one: &Live, problem: String| {
            format!("{}: {}: {problem}", archive.name, one.entry.name)
        };
        if first.piece.is_none() {
            // Such a file is alone here.
            let made = whole.map(|bytes| work(&files[0], Cow::Owned(bytes)));
            return vec![made.map_err(|problem| told(&files[0], problem))];
        }
        files
            .iter()
            .map(|one| {
                let bytes = whole.as_ref().map_err(Clone::clone).and_then(|whole| {
                    usize::try_from(one.entry.offset)
                        .ok()
                        .and_then(|at| whole.get(at..at.checked_add(one.entry.size as usize)?))
                        .ok_or("runs past its packed piece".to_string())
                });
                bytes
                    .map(|bytes| work(one, Cow::Borrowed(bytes)))
                    .map_err(|problem| told(one, problem))
            })
            .collect::<Vec<_>>()
    })
    .into_iter()
    .flatten()
    .collect()
}

/// The first *wanted* file of an archive that lies in memory, as the maps of the games are ones.
pub fn inside(bytes: &[u8], wanted: impl Fn(&str) -> bool) -> Result<Option<Vec<u8>>, String> {
    let mut file = Cursor::new(bytes);
    let entries = Archive::lists(&mut file, bytes.len() as u64)?;
    let own = entries.iter().find(|own| !own.is_deleted() && wanted(&own.name));
    own.map(|own| taken(&mut file, own)).transpose()
}

/// All files of such an archive, by their names.
pub fn members(bytes: &[u8]) -> Result<Vec<(String, Result<Vec<u8>, String>)>, String> {
    let mut file = Cursor::new(bytes);
    let entries = Archive::lists(&mut file, bytes.len() as u64)?;
    let live = entries.iter().filter(|own| !own.is_deleted());
    Ok(live.map(|own| (own.name.clone(), taken(&mut file, own))).collect())
}

fn taken(file: &mut Cursor<&[u8]>, own: &Entry) -> Result<Vec<u8>, String> {
    let Some((at, stored, size)) = own.piece else {
        return unpack(own, read(file, own.offset, own.stored)?, own.size);
    };
    let whole = unpack(own, read(file, at, stored)?, size)?;
    let end = own.offset.checked_add(own.size).ok_or("runs past its packed piece")?;
    let found = whole.get(own.offset as usize..end as usize).ok_or("runs past its packed piece")?;
    Ok(found.to_vec())
}

fn unpack(entry: &Entry, bytes: Vec<u8>, size: u64) -> Result<Vec<u8>, String> {
    if entry.flags & PACKED != 0 {
        return inflate(&bytes, size as usize).ok_or("does not unpack".into());
    }
    if bytes.len() as u64 != size {
        return Err(format!("{} bytes stored, {size} expected, and not packed", bytes.len()));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;

    /// An archive without files: the first block would begin where the file ends.
    fn empty() -> Vec<u8> {
        let mut own = MAGIC.to_vec();
        own.resize(FIRST_BLOCK as usize, 0);
        own.extend((FIRST_BLOCK + 8).to_le_bytes());
        own
    }

    /// An archive with one block that is one piece: two files, "ab" and "cde".
    fn of_one_piece(flags: u32, stored: &[u8]) -> Vec<u8> {
        let mut own = MAGIC.to_vec();
        own.resize(FIRST_BLOCK as usize + 8, 0);
        own.extend(stored);
        for (name, at, size) in [("a.cfg", 0_u64, 2_u64), ("b.cfg", 2, 3)] {
            let mut entry: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
            entry.resize(NAME, 0);
            [at, size, size, 0, 0].iter().for_each(|own| entry.extend(own.to_le_bytes()));
            own.extend(entry);
        }
        [stored.len() as u64, 5].iter().for_each(|size| own.extend(size.to_le_bytes()));
        let at = own.len() as u64;
        own.extend([flags, 2].iter().flat_map(|one| one.to_le_bytes()));
        let list = 2 * ENTRY as u64;
        [list, list, at + HEADER as u64].iter().for_each(|one| own.extend(one.to_le_bytes()));
        own[FIRST_BLOCK as usize..][..8].copy_from_slice(&at.to_le_bytes());
        own
    }

    #[test]
    fn a_file_of_a_piece_that_is_not_packed_is_read_alone() {
        let own = of_one_piece(ONE_PIECE, b"abcde");
        let entries = Archive::lists(&mut Cursor::new(&own), own.len() as u64).unwrap();
        assert!(entries.iter().all(|own| own.piece.is_none()));
        let begins = FIRST_BLOCK + 8;
        assert_eq!(entries.iter().map(|own| own.offset).collect::<Vec<_>>(), [begins, begins + 2]);
        let all = members(&own).unwrap();
        let all: Vec<_> = all.into_iter().map(|(name, own)| (name, own.unwrap())).collect();
        assert_eq!(all, [("a.cfg".into(), b"ab".to_vec()), ("b.cfg".into(), b"cde".to_vec())]);
    }

    #[test]
    fn a_damaged_archive_does_not_stop_the_game() {
        // `which` knows Anno 117 by its index, Anno 1800 by the other one.
        for index in ["file_h.db", "file.db"] {
            let own = format!("anno-damaged-{}-{index}", std::process::id());
            let own = std::env::temp_dir().join(own);
            let data = own.join("maindata");
            std::fs::create_dir_all(&data).unwrap();
            std::fs::write(data.join(index), b"").unwrap();
            std::fs::write(data.join("data0.rda"), empty()).unwrap();
            assert!(Game::open(&own).unwrap().unread().is_empty());
            std::fs::write(data.join("data1.rda"), b"cut off").unwrap();
            std::fs::write(data.join("data2.rda"), empty()).unwrap();
            let heard = Mutex::new(Vec::new());
            let hears = |done, all| heard.lock().unwrap().push((done, all));
            let game = Game::anew_told(&own, &hears).unwrap();
            assert_eq!(*heard.lock().unwrap(), [(1, 3), (2, 3), (3, 3)]); // the damaged one too
            assert_eq!(game.archive_names().collect::<Vec<_>>(), ["data0.rda", "data2.rda"]);
            let unread: Vec<_> = game.unread().iter().map(|own| own.name.as_str()).collect();
            assert_eq!(unread, ["data1.rda"]);
            assert!(game.unread()[0].told().starts_with("data1.rda: "));
            // The check of the archives has it too, as a bad one.
            let all = crate::inspect::audit(&game, 1, &AtomicBool::new(false), |_| ());
            let good: Vec<_> = all.iter().map(|own| (own.name.as_str(), own.is_good())).collect();
            assert_eq!(good, [("data0.rda", true), ("data2.rda", true), ("data1.rda", false)]);
            for name in ["data0.rda", "data2.rda"] {
                std::fs::write(data.join(name), b"cut off").unwrap();
            }
            assert!(Game::open(&own).is_err());
            std::fs::remove_dir_all(own).unwrap();
        }
    }

    /// All files that lie in a packed piece, and every 400th of the others.
    #[test]
    #[ignore = "needs the games"]
    fn files_that_are_kept_are_the_same_as_looked_at() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let mut files = live(game.archives(), |_| true);
            let mut number = 0;
            files.retain(|own| {
                number += 1;
                own.entry.piece.is_some() || number % 400 == 0
            });
            let packed = files.iter().filter(|own| own.entry.piece.is_some()).count();
            let looked = with_bytes(&files, |_, bytes| bytes.to_vec());
            let unread = looked.iter().filter(|own| own.is_err()).count();
            let all = files.len();
            println!("{folder}: {all} files, {packed} of a packed piece, {unread} unread");
            assert!(kept(&files) == looked);
        }
    }
}
