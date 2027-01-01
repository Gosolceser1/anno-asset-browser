//! The settings files of a game, unpacked beside the tool: a question then reads them in a moment and opens no archive.
//! The file is made anew by itself when an archive of the game came, went or changed. Nothing is written into a game.
use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::{Read as _, Seek, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::UNIX_EPOCH;

use anno_files::archive::{kept, live, open_all};
use anno_files::catalogue::sources;
use anno_files::game::{Game, Which};

use crate::settings::is_setting;

/// What the file begins with; another number when its form changes.
const FORM: &str = "anno settings 1";
const ENDING: &str = "settings";

/// Where such files lie; without one they are not kept.
/// The sounds of Anno 117 are assets too, in a file of their own.
const SOUNDS_117: &str = "data/base/config/export/audio_generated.xml";

static FOLDER: OnceLock<PathBuf> = OnceLock::new();

/// Keep them beside that *exe*.
pub fn keeps_beside(exe: &Path) {
    if let Some(own) = exe.parent() {
        let _ = FOLDER.set(own.into());
    }
}

/// One settings file: its name in the archives and where it lies in the file of all.
#[derive(Clone, Debug, PartialEq)]
struct Lies {
    name: String,
    from: u64,
    size: u64,
}

/// All settings files of a game.
pub struct Unpacked {
    path: PathBuf,
    all: Vec<Lies>,
}

/// Every archive with its size and the time of its last change.
fn stamp(folder: &Path) -> Result<String, String> {
    let wrong = |why: std::io::Error| format!("{}: {why}", folder.display());
    let mut all = Vec::new();
    for own in fs::read_dir(folder).map_err(wrong)? {
        let own = own.map_err(wrong)?;
        let is_archive = own.path().extension().is_some_and(|own| own.eq_ignore_ascii_case("rda"));
        if is_archive {
            let of = own.metadata().map_err(wrong)?;
            let time = of.modified().ok().and_then(|own| own.duration_since(UNIX_EPOCH).ok());
            let time = time.map_or(0, |own| own.as_nanos());
            all.push(format!("{}:{}:{time}", own.file_name().to_string_lossy(), of.len()));
        }
    }
    all.sort();
    Ok(all.join("|"))
}

/// The head of the file: its form, the stamp, then name, place and size of each.
fn head(stamp: &str, files: &[(String, Vec<u8>)]) -> String {
    let mut told = format!("{FORM}\n{stamp}\n");
    let mut from = 0;
    for (name, bytes) in files {
        let _ = writeln!(told, "{name}\t{from}\t{}", bytes.len());
        from += bytes.len();
    }
    told
}

fn opened(path: &Path, stamp: &str) -> Option<Unpacked> {
    let mut file = File::open(path).ok()?;
    let mut size = [0; 8];
    file.read_exact(&mut size).ok()?;
    let size = u64::from_le_bytes(size);
    let whole = file.metadata().ok()?.len();
    let mut head = vec![0; usize::try_from(size).ok().filter(|_| size < whole)?];
    file.read_exact(&mut head).ok()?;
    let head = String::from_utf8(head).ok()?;
    let mut lines = head.lines();
    if lines.next()? != FORM || lines.next()? != stamp {
        return None;
    }
    let mut all = Vec::new();
    for line in lines {
        let mut own = line.split('\t');
        let (name, from, long) = (own.next()?, own.next()?, own.next()?);
        let from = 8 + size + from.parse::<u64>().ok()?;
        all.push(Lies { name: name.into(), from, size: long.parse().ok()? });
    }
    let end = all.last().map_or(8 + size, |own| own.from + own.size);
    (end == whole).then(|| Unpacked { path: path.into(), all })
}

/// Written beside itself first: another question at the same time never finds half of it.
fn keep(path: &Path, head: &str, files: &[(String, Vec<u8>)]) -> std::io::Result<()> {
    let half = path.with_extension(format!("{}.{ENDING}", std::process::id()));
    let mut file = File::create(&half)?;
    file.write_all(&(head.len() as u64).to_le_bytes())?;
    file.write_all(head.as_bytes())?;
    for (_, bytes) in files {
        file.write_all(bytes)?;
    }
    drop(file);
    fs::rename(&half, path).inspect_err(|_| {
        let _ = fs::remove_file(&half);
    })
}

/// The settings files of the game in *folder*. None: they are not kept, or one of them cannot be read.
pub fn of(folder: &Path, is_117: bool) -> Option<Unpacked> {
    let name = if is_117 { "anno117" } else { "anno1800" };
    let path = FOLDER.get()?.join(format!("{name}.{ENDING}"));
    let archives = folder.join("maindata");
    let stamp = stamp(&archives).ok()?;
    if let Some(own) = opened(&path, &stamp) {
        return Some(own);
    }
    let archives = open_all(&archives).ok()?;
    let files = live(&archives, is_setting);
    let names = files.iter().map(|own| own.entry.name.clone());
    let read: Result<Vec<_>, _> = kept(&files).into_iter().collect();
    let all: Vec<_> = names.zip(read.ok()?).collect();
    keep(&path, &head(&stamp, &all), &all).ok()?;
    opened(&path, &stamp)
}

/// Where the settings of a game are read from.
enum From {
    Kept(Unpacked),
    Game(Box<Game>),
}

/// The settings files of a game by their names, from what is kept or from its archives: both say the same.
pub struct Shipped {
    pub which: Which,
    from: From,
}

impl Shipped {
    pub fn open(folder: &Path) -> Result<Self, String> {
        let which = anno_files::which::which(folder)
            .ok_or_else(|| format!("{}: neither Anno 117 nor Anno 1800", folder.display()))?;
        let from = match of(folder, which == Which::Anno117) {
            Some(own) => From::Kept(own),
            None => From::Game(Box::new(Game::open(folder)?)),
        };
        Ok(Self { which, from })
    }

    pub fn bytes(&self, name: &str) -> Result<Vec<u8>, String> {
        match &self.from {
            From::Kept(own) => own.bytes(name),
            From::Game(own) => own.bytes(name),
        }
    }

    /// Every asset of the game, one file behind the other. What a scenario of Anno 1800 has of its own is not in it.
    pub fn assets(&self) -> Result<Vec<u8>, String> {
        let mut all = self.bytes(sources(self.which).assets)?;
        if self.which == Which::Anno117 {
            all.extend(self.bytes(SOUNDS_117)?);
        }
        Ok(all)
    }
}

impl Unpacked {
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.all.iter().map(|own| own.name.as_str())
    }

    pub fn bytes(&self, name: &str) -> Result<Vec<u8>, String> {
        let own = self.all.iter().find(|own| own.name.eq_ignore_ascii_case(name));
        let own = own.ok_or_else(|| format!("{name}: not in the archives"))?;
        let read = || {
            let mut file = File::open(&self.path)?;
            file.seek(SeekFrom::Start(own.from))?;
            let mut all = vec![0; own.size as usize];
            file.read_exact(&mut all)?;
            Ok(all)
        };
        read().map_err(|why: std::io::Error| format!("{name}: {why}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_kept_is_read_again_until_an_archive_changes() {
        let folder = std::env::temp_dir().join(format!("anno-unpacked-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("data0.rda"), b"one").unwrap();
        fs::write(folder.join("readme.txt"), b"no archive").unwrap();
        let before = stamp(&folder).unwrap();
        assert!(before.starts_with("data0.rda:3:") && !before.contains('|'));
        let files =
            [("config/a.xml".to_owned(), b"<A/>".to_vec()), ("config/b.xml".into(), b"".to_vec())];
        let path = folder.join("anno1800.settings");
        keep(&path, &head(&before, &files), &files).unwrap();
        let own = opened(&path, &before).unwrap();
        assert_eq!(own.names().collect::<Vec<_>>(), ["config/a.xml", "config/b.xml"]);
        assert_eq!(own.bytes("Config/A.xml").unwrap(), b"<A/>");
        assert!(own.bytes("config/b.xml").unwrap().is_empty());
        assert!(own.bytes("config/c.xml").is_err());
        fs::write(folder.join("data0.rda"), b"another").unwrap();
        assert!(opened(&path, &stamp(&folder).unwrap()).is_none());
        // Cut short: it is made anew instead of read.
        let whole = fs::read(&path).unwrap();
        fs::write(&path, &whole[..whole.len() - 1]).unwrap();
        assert!(opened(&path, &before).is_none());
        fs::remove_dir_all(&folder).unwrap();
    }
}
