//! The archives of a game: whether they can be read whole, and what each of them has of a file.
use std::collections::BTreeMap;
use std::fs::File;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use super::Progress;
use crate::archive::{self, Archive, DELETED, FIRST_BLOCK, HEADER, Live, ONE_PIECE, SIZES, long, read, short};
use crate::extract::is_like;
use crate::game::Game;

/// What was found in one archive.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Audit {
    pub name: String,
    pub size: u64,
    pub blocks: usize,
    pub entries: usize,
    /// Files that it takes away from the archives before it.
    pub deleted: usize,
    /// Bytes of files and of their lists.
    pub files: u64,
    pub lists: u64,
    /// Files that were unpacked to try them, and what was wrong with some.
    pub tried: usize,
    pub wrong: Vec<String>,
    /// Why it cannot be read.
    pub problem: Option<String>,
}

impl Audit {
    /// The bytes that belong to nothing: none, when it is whole.
    pub fn unexplained(&self) -> i64 {
        let known = FIRST_BLOCK + 8 + self.files + self.lists + (self.blocks * HEADER) as u64;
        self.size as i64 - known as i64
    }

    pub fn is_good(&self) -> bool {
        self.problem.is_none() && self.wrong.is_empty() && self.unexplained() == 0
    }
}

/// Go along the blocks of an archive and count what they say.
fn walk(path: &Path, own: &mut Audit) -> Result<(), String> {
    let mut file = File::open(path).map_err(|why| why.to_string())?;
    own.size = file.metadata().map_err(|why| why.to_string())?.len();
    let mut at = long(&read(&mut file, FIRST_BLOCK, 8)?, 0);
    let mut free = FIRST_BLOCK + 8;
    while at < own.size {
        let header = read(&mut file, at, HEADER as u64)?;
        let (flags, count) = (short(&header, 0), short(&header, 4) as usize);
        let (stored, next) = (long(&header, 8), long(&header, 24));
        if next <= at {
            return Err(format!("the blocks do not go on at {at:#x}"));
        }
        let end = at - if flags & ONE_PIECE != 0 { SIZES } else { 0 };
        let start = end.checked_sub(stored).filter(|&start| start >= free);
        let start = start.ok_or(format!("the list of the block at {at:#x} begins in the block before"))?;
        own.files += start - free;
        own.lists += at - start;
        own.blocks += 1;
        *(if flags & DELETED != 0 { &mut own.deleted } else { &mut own.entries }) += count;
        free = at + HEADER as u64;
        at = next;
    }
    if at != own.size || free != own.size {
        return Err(format!("its blocks end at {free:#x}, the file at {:#x}", own.size));
    }
    Ok(())
}

/// Read all archives of the *game* from the disk again and unpack *samples* files of each.
pub fn audit(game: &Game, samples: usize, stop: &AtomicBool, told: impl Fn(Progress) + Sync) -> Vec<Audit> {
    // Also those that could not be read when the game was opened.
    let mut archives: Vec<(&str, &Path)> = Vec::new();
    archives.extend(game.archives().iter().map(|own| (own.name.as_str(), own.path.as_path())));
    archives.extend(game.unread().iter().map(|own| (own.name.as_str(), own.path.as_path())));
    let done = AtomicUsize::new(0);
    archive::each(&archives, |&(name, path)| {
        let mut found = Audit { name: name.into(), ..Audit::default() };
        if stop.load(Ordering::Relaxed) {
            found.problem = Some("stopped".into());
            return found;
        }
        let read = walk(path, &mut found).and_then(|()| Archive::open(path));
        match read {
            Err(why) => found.problem = Some(why),
            Ok(own) => {
                let all: Vec<_> = own.entries.iter().filter(|entry| !entry.is_deleted()).collect();
                let step = all.len().checked_div(samples).unwrap_or(1).max(1);
                for entry in all.into_iter().step_by(step).take(samples) {
                    let files = [Live { archive: &own, entry }];
                    let results = archive::with_bytes_until(stop, &files, |file, bytes| {
                        (bytes.len() as u64 != file.entry.size).then(|| format!("{}: another size", file.entry.name))
                    });
                    found.tried += 1;
                    found.wrong.extend(results.into_iter().filter_map(|own| own.unwrap_or_else(Some)));
                }
            }
        }
        told(Progress { done: done.fetch_add(1, Ordering::Relaxed) + 1, all: archives.len() });
        found
    })
}

/// What one archive has of a file; None: it takes the file away.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    pub archive: String,
    /// Where it lies, how many bytes there and how many unpacked, and when it was made (seconds since 1970).
    pub entry: Option<(u64, u64, u64, u64)>,
}

/// The name of a file as it was written last, and its layers: the last one counts.
pub type Layers = (String, Vec<Layer>);

fn all(game: &Game, wanted: impl Fn(&str) -> bool) -> BTreeMap<String, Layers> {
    let mut found: BTreeMap<String, Layers> = BTreeMap::new();
    for archive in game.archives() {
        for entry in &archive.entries {
            let name = entry.name.replace('\\', "/").to_lowercase();
            if !wanted(&name) {
                continue;
            }
            let own = (entry.offset, entry.stored, entry.size, entry.time);
            let entry_of = (!entry.is_deleted()).then_some(own);
            let layers = found.entry(name).or_default();
            layers.0.clone_from(&entry.name);
            layers.1.push(Layer { archive: archive.name.clone(), entry: entry_of });
        }
    }
    found
}

/// All files with *pattern* in their names; with `*`, `?` or `[` it is the whole name.
pub fn find(game: &Game, pattern: &str) -> Vec<Layers> {
    let pattern = pattern.trim().replace('\\', "/").to_lowercase();
    let has_signs = pattern.contains(['*', '?', '[']);
    all(game, |name| if has_signs { is_like(name, &pattern) } else { name.contains(&pattern) })
        .into_values()
        .collect()
}

/// What each archive has of the file *name*.
pub fn layers(game: &Game, name: &str) -> Option<Layers> {
    let name = name.trim().replace('\\', "/").to_lowercase();
    let name = name.trim_matches('/');
    all(game, |own| own == name).into_values().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_byte_of_a_whole_archive_is_known() {
        let own = Audit { size: FIRST_BLOCK + 8 + 100 + 16 + 32, blocks: 1, files: 100, lists: 16, ..Audit::default() };
        assert!(own.is_good());
        assert_eq!(Audit { size: own.size + 5, ..own }.unexplained(), 5);
    }
}
