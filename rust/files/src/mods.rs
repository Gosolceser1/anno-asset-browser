//! What modders make: a folder that is laid over the files of the game by path, as one more archive
//! behind the last. Off unless somebody asks for it (`wants`).
//!
//! The mods come in the order of the game (`patch/order.rs`), and their lists of changes (`<ModOps>`)
//! are made in the game's own files (`patch/`). What is not done, and what was found in the mods
//! themselves: docs/shared/fixes/assets-and-packages.md, "The mods that are installed here".
use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::archive::{Archive, Entry, Loose};
use crate::cfg::resolved;
use crate::disk::{self, sorted};
use crate::game::Game;
use crate::json::Json;

/// Where both games have the mods that the player installed, beside `maindata`.
const FOLDER: &str = "mods";
/// The part of a mod that lies over the files of the game.
const DATA: &str = "data";
/// What a mod says of itself; the ones that come with Anno 117 have the second, with remarks in it.
const ABOUT: [&str; 2] = ["modinfo.json", "modinfo.jsonc"];
/// The first element of a list of changes to a file of the game.
const CHANGES: &str = "<ModOps";
/// Files that name others.
const TEXTS: [&str; 2] = ["cfg", "prp"];
/// What stands for another file (Anno 1800).
const LINK: &str = ".lnk";

/// A file of a mod: its name in the game, and where it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Own {
    pub name: String,
    pub path: PathBuf,
}

#[derive(Clone, Debug, Default)]
pub struct Mod {
    pub folder: PathBuf,
    /// `ModID`, `ModName` in English and `Version`, as far as it says them.
    pub id: Option<String>,
    pub name: Option<String>,
    pub version: Option<String>,
    /// All that its `modinfo.json` says.
    pub about: Option<Json>,
    /// What lies over the game, by name.
    pub files: Vec<Own>,
    /// The lists of changes: they are no files of their own.
    pub changes: Vec<Own>,
    /// Whether it lies as the games look for a mod: a folder of its own with a `data` or a
    /// `modinfo.json`, and no loose files.
    pub is_whole: bool,
    /// Where it was laid, when it does not say that itself: the path and what speaks for it.
    pub laid: Option<String>,
    /// What could not be read of it.
    pub problems: Vec<String>,
}

type Wanted = Vec<(PathBuf, Vec<PathBuf>)>;
static WANTED: Mutex<Wanted> = Mutex::new(Vec::new());

/// From the next opening on, `Game::shared` and `Game::anew` give the game in *folder* with these
/// *mods* over it, in the game's own order: folders, or single .cfg files. None: the game as it is.
pub fn wants(folder: &Path, mods: Vec<PathBuf>) {
    let mut all = WANTED.lock().unwrap_or_else(PoisonError::into_inner);
    all.retain(|own| own.0 != folder);
    all.push((folder.into(), mods));
}

pub fn wanted(folder: &Path) -> Vec<PathBuf> {
    let all = WANTED.lock().unwrap_or_else(PoisonError::into_inner);
    all.iter().find(|own| own.0 == folder).map_or_else(Vec::new, |own| own.1.clone())
}

fn is_named(path: &Path, name: &str) -> bool {
    path.file_name().is_some_and(|own| own.eq_ignore_ascii_case(name))
}

/// *text* without its remarks, which JSON does not know: `// ...` and `/* ... */`.
pub(crate) fn without_remarks(text: &str) -> String {
    let (mut found, mut rest) = (String::with_capacity(text.len()), text);
    let mut is_quoted = false;
    while let Some(letter) = rest.chars().next() {
        let remark = match rest {
            _ if is_quoted => None,
            own if own.starts_with("//") => Some(own.find('\n').unwrap_or(own.len())),
            own if own.starts_with("/*") => Some(own.find("*/").map_or(own.len(), |at| at + 2)),
            _ => None,
        };
        let mut takes = letter.len_utf8();
        if let Some(size) = remark {
            rest = &rest[size..];
            continue;
        }
        if is_quoted && letter == '\\' {
            takes += rest[takes..].chars().next().map_or(0, char::len_utf8);
        } else if letter == '"' {
            is_quoted = !is_quoted;
        }
        found.push_str(&rest[..takes]);
        rest = &rest[takes..];
    }
    found
}

/// Let *files* find what the links of the *mods* stand for, and tell those that lead nowhere.
///
/// Anno 1800 (`0x1400a3ac0`): `x.dds.lnk` is a text with the name of another file, and whoever asks
/// for `x.dds` gets that one, as the game with its mods has it (`0x1400aa027` of `0x1400a9dc0` asks
/// for it anew). Of a link and a file with the same name that of the later mod counts.
pub(crate) fn follows(
    mods: &[Mod],
    files: &mut HashMap<String, (usize, usize)>,
) -> Vec<String> {
    let mut problems = Vec::new();
    let mut links: HashMap<String, (String, String)> = HashMap::new();
    for own in mods {
        for file in &own.files {
            if let Some(name) = file.name.strip_suffix(LINK) {
                match disk::read(&file.path) {
                    Ok(to) => {
                        let to = String::from_utf8_lossy(&to).trim().replace('\\', "/");
                        links.insert(name.into(), (to.to_lowercase(), own.title()));
                    }
                    Err(why) => problems.push(why),
                }
            } else {
                links.remove(&file.name);
            }
        }
    }
    let found = links.iter().map(|(name, (to, title))| {
        let mut to = to;
        let mut steps = 0;
        while let Some((next, _)) = links.get(to).filter(|_| steps <= links.len()) {
            (to, steps) = (next, steps + 1);
        }
        (name, files.get(to).copied().ok_or_else(|| format!("{title}: {name} leads to {to}, which is nowhere")))
    });
    for (name, own) in found.collect::<Vec<_>>() {
        match own {
            Ok(own) => _ = files.insert(name.clone(), own),
            Err(why) => problems.push(why),
        }
    }
    problems.sort();
    problems
}

/// What a folder is called; a .zip without its ending, which is the folder that was packed.
pub(crate) fn called(folder: &Path) -> String {
    let own = if disk::is_zip(folder) { folder.file_stem() } else { folder.file_name() };
    own.unwrap_or_default().to_string_lossy().into_owned()
}

impl Mod {
    fn says(&mut self, file: &Path) {
        let text = disk::read(file).map(|own| String::from_utf8_lossy(&own).into_owned());
        let about = text.and_then(|text| {
            Json::read(&without_remarks(&text)).ok_or_else(|| "it is damaged".into())
        });
        match about {
            Ok(own) => {
                let text = |path: &[&str]| own.at(path).and_then(Json::text).map(String::from);
                self.id = text(&["ModID"]);
                self.name = text(&["ModName", "English"]);
                self.version = text(&["Version"]);
                self.about = Some(own);
            }
            Err(why) => self.problems.push(format!("{}: {why}", file.display())),
        }
    }

    /// Everything in *folder*, which is *name* in the game.
    fn lays(&mut self, folder: &Path, name: &str) {
        let all = sorted(folder).unwrap_or_else(|why| {
            self.problems.push(why);
            Vec::new()
        });
        for path in all {
            let Some(last) = path.file_name().and_then(OsStr::to_str) else {
                self.problems.push(format!("{}: no name for the game", path.display()));
                continue;
            };
            let name = format!("{name}/{last}").to_lowercase();
            if disk::is_dir(&path) {
                self.lays(&path, &name);
                continue;
            }
            let is_list = name.ends_with(".xml")
                && disk::read(&path)
                    .is_ok_and(|own| String::from_utf8_lossy(&own).contains(CHANGES));
            if is_list {
                self.changes.push(Own { name, path });
            } else if name.ends_with(".xml") {
                // Both games take an .xml for a list whatever stands in it, and never lay it over
                // their own: 0x1400a85a0 of Anno 1800, 0x140402d7a of Anno 117.
                self.problems.push(format!("{name}: an .xml, but no list of changes"));
            } else {
                self.files.push(Own { name, path });
            }
        }
    }

    /// What it is called: its name, else that of its folder.
    pub fn title(&self) -> String {
        let folder = || called(&self.folder);
        self.name.clone().filter(|own| !own.is_empty()).unwrap_or_else(folder)
    }

    /// By what the lists of the player name it: its `ModID`, else its folder (Anno 1800,
    /// `0x1400b7cfb`).
    pub fn known_as(&self) -> String {
        self.id.clone().filter(|own| !own.is_empty()).unwrap_or_else(|| called(&self.folder))
    }

    /// As one more archive of the game, which is what the rest of the program knows.
    pub(crate) fn archive(&self) -> Archive {
        let one = |(at, own): (usize, &Own)| {
            let (size, time) = disk::about(&own.path).unwrap_or_default();
            Entry::loose(own.name.clone(), at, size, time)
        };
        Archive {
            name: format!("mod: {}", self.title()),
            path: self.folder.clone(),
            entries: self.files.iter().enumerate().map(one).collect(),
            loose: self.files.iter().map(|own| Loose::File(own.path.clone())).collect(),
        }
    }
}

/// The mods in *folder*, itself or below it, by path: each folder that says of itself that it is one,
/// or that has a `data`. One can hold others.
pub fn inside(folder: &Path) -> Result<Vec<Mod>, String> {
    let all = sorted(folder)?;
    let about = ABOUT.iter().find_map(|name| all.iter().find(|own| is_named(own, name)));
    let data = all.iter().find(|own| is_named(own, DATA) && disk::is_dir(own));
    let mut found = Vec::new();
    if about.is_some() || data.is_some() {
        let mut own = Mod { folder: folder.into(), is_whole: true, ..Mod::default() };
        about.into_iter().for_each(|file| own.says(file));
        data.into_iter().for_each(|data| own.lays(data, DATA));
        found.push(own);
    }
    let is_around = found.is_empty();
    // The player switches a mod off with a sign before its name: 0x1400a57fa of Anno 1800,
    // 0x140405d09 of Anno 117.
    let is_off = |own: &Path| {
        let name = own.file_name().unwrap_or_default().to_string_lossy();
        is_around && name.starts_with(['-', '.'])
    };
    for below in all.iter().filter(|own| disk::is_dir(own) && Some(*own) != data && !is_off(own)) {
        found.extend(inside(below)?);
    }
    Ok(found)
}

/// Where the player's mods lie in the game in *folder*.
pub fn place(folder: &Path) -> PathBuf {
    folder.join(FOLDER)
}

/// The mods that the player installed in the game in *folder*. None there: the list is empty.
pub fn installed(folder: &Path) -> Result<Vec<Mod>, String> {
    let own = place(folder);
    if disk::is_dir(&own) { inside(&own) } else { Ok(Vec::new()) }
}

/// The nearest folder `data` around a *file*, and what the file is called in the game when that is the
/// one of a mod. Any folder of the disk can be called so: `loose` says when this counts.
fn holder(file: &Path) -> Option<(&Path, String)> {
    let data = file.ancestors().skip(1).find(|own| is_named(own, DATA))?;
    let rest = file.strip_prefix(data).ok()?.to_str()?;
    Some((data, format!("{DATA}/{rest}").replace('\\', "/").to_lowercase()))
}

/// What to ask for (`wants`) so that a *file* on the disk is there, and what it is called then: with
/// its mod where one says of itself that it is one, else as `loose` finds it.
///
/// A folder or a .zip opens as the first whole object in it (`wholes`).
pub fn opened(file: &Path) -> Result<(PathBuf, String), String> {
    if disk::is_dir(file) {
        let first = wholes(&read(&[file.into()])?).into_iter().next();
        let first = first.ok_or_else(|| format!("{}: there is no .cfg in it", file.display()))?;
        return Ok((file.into(), first));
    }
    let known = holder(file).and_then(|(data, name)| Some((data.parent()?, name)));
    let says = |own: &Path| ABOUT.iter().any(|about| disk::is_file(&own.join(about)));
    if let Some((folder, name)) = known.filter(|own| says(own.0)) {
        return Ok((folder.into(), name));
    }
    let own = loose(file)?;
    let found = own.files.iter().find(|own| own.path == file);
    let name = found.ok_or_else(|| format!("{}: not found", file.display()))?.name.clone();
    Ok((file.into(), name))
}

/// What a .cfg is called that belongs nowhere.
fn alone(file: &Path) -> String {
    let last = file.file_name().unwrap_or_default().to_string_lossy();
    format!("{DATA}/{FOLDER}/{last}").to_lowercase()
}

/// Whether *file* is what *stem* stands for: itself, a level of it (`_lod1`), or a size of the
/// picture (`_0`).
pub(crate) fn is_of(file: &str, stem: &str) -> bool {
    let own = file.rsplit_once('.').map_or(file, |own| own.0);
    let Some(rest) = own.strip_prefix(stem) else { return false };
    let level = rest.strip_prefix("_lod").or_else(|| rest.strip_prefix('_'));
    let is_number = |own: &str| !own.is_empty() && own.bytes().all(|own| own.is_ascii_digit());
    rest.is_empty() || level.is_some_and(is_number)
}

/// What the elements of *text* say that looks like the path of a file.
pub(crate) fn named(text: &str) -> impl Iterator<Item = &str> {
    let says = text.split('<').filter_map(|own| own.split_once('>')).map(|own| own.1.trim());
    says.filter(|own| own.contains(['/', '\\']) && own.contains('.'))
}

/// A .cfg that belongs nowhere, with what lies beside it of the files that it names: in its folder, or
/// in a folder there that is called as in the path (`maps`, `rdm`). Nothing else is looked at, as it
/// can lie among anything. This is no rule of a game, which knows no such files.
fn beside(file: &Path) -> Result<Mod, String> {
    let folder = file.parent().ok_or_else(|| format!("{}: in no folder", file.display()))?;
    let mut own = Mod { folder: folder.into(), name: Some(alone_title(file)), ..Mod::default() };
    let mut lists: HashMap<PathBuf, Vec<PathBuf>> = HashMap::new();
    let mut looks = vec![alone(file)];
    let mut known: HashSet<String> = looks.iter().cloned().collect();
    let mut taken = HashSet::new();
    while let Some(name) = looks.pop() {
        let Some((to, last)) = name.rsplit_once('/') else { continue };
        let stem = last.rsplit_once('.').map_or(last, |own| own.0);
        // `maps/x.psd` before `x.psd`: the nearest to what is written.
        let mut below: Vec<PathBuf> = vec![folder.into()];
        let parts: Vec<&str> = to.split('/').collect();
        below.extend((0..parts.len()).map(|at| parts[at..].iter().fold(folder.into(), join)));
        for place in below.into_iter().rev() {
            let all = lists.entry(place).or_insert_with_key(|own| sorted(own).unwrap_or_default());
            let mut has_it = false;
            for path in all.iter().filter(|own| disk::is_file(own)) {
                let Some(last) = path.file_name().and_then(OsStr::to_str) else { continue };
                let last = last.to_lowercase();
                if !is_of(&last, stem) {
                    continue;
                }
                has_it = true;
                let called = format!("{to}/{last}");
                if !taken.insert(called.clone()) {
                    continue;
                }
                let is_text = TEXTS.iter().any(|own| last.ends_with(&format!(".{own}")));
                if let Some(bytes) = is_text.then(|| disk::read(path).ok()).flatten() {
                    let text = String::from_utf8_lossy(&bytes);
                    let more = named(&text).map(|own| resolved(&called, own));
                    looks.extend(more.filter(|own| known.insert(own.clone())));
                }
                own.files.push(Own { name: called, path: path.clone() });
            }
            if has_it {
                break;
            }
        }
    }
    Ok(own)
}

fn join(to: PathBuf, part: &&str) -> PathBuf {
    to.join(part)
}

/// The .cfg and .prp files in *folder* and, when *is_deep*, below it: the nearest first.
fn texts_in(folder: &Path, is_deep: bool) -> Vec<PathBuf> {
    let (mut found, mut below) = (Vec::new(), vec![folder.to_owned()]);
    while !below.is_empty() {
        let all: Vec<PathBuf> =
            below.iter().flat_map(|own| sorted(own).unwrap_or_default()).collect();
        let (folders, files): (Vec<_>, Vec<_>) = all.into_iter().partition(|own| disk::is_dir(own));
        found.extend(files.into_iter().filter(|own| TEXTS.iter().any(|end| ends(own, end))));
        below = if is_deep { folders } else { Vec::new() };
    }
    found
}

fn ends(path: &Path, ending: &str) -> bool {
    path.extension().is_some_and(|own| own.eq_ignore_ascii_case(ending))
}

/// Where a folder without a `data` belongs, by what *texts* in it name: such a path has the name of
/// one of the folders *around* them, and what follows it there is on the disk. The most such files
/// decide, and of folders in each other the outer one. The folder, its path in the game, and how
/// many files speak for it. None: nothing does. Err: two paths have as many.
fn belongs(
    texts: &[PathBuf],
    around: &[&Path],
) -> Result<Option<(PathBuf, String, usize)>, String> {
    let mut lists: HashMap<PathBuf, Vec<String>> = HashMap::new();
    let mut votes: HashMap<(usize, String), usize> = HashMap::new();
    let mut known = HashSet::new();
    let names: Vec<String> = around.iter().map(|own| called(own)).collect();
    for file in texts {
        let bytes = disk::read(file).map_err(|why| format!("{}: {why}", file.display()))?;
        for path in named(&String::from_utf8_lossy(&bytes)).map(|own| resolved("", own)) {
            if !path.starts_with("data/") || !known.insert(path.clone()) {
                continue;
            }
            let parts: Vec<&str> = path.split('/').collect();
            for (at, place) in around.iter().enumerate() {
                for cut in
                    (0..parts.len() - 1).filter(|&cut| names[at].eq_ignore_ascii_case(parts[cut]))
                {
                    let rest = &parts[cut + 1..];
                    let folder = rest[..rest.len() - 1].iter().fold(place.to_path_buf(), join);
                    let all = lists.entry(folder).or_insert_with_key(|own| {
                        let all = sorted(own).unwrap_or_default();
                        all.iter().map(|own| alone_title(own).to_lowercase()).collect()
                    });
                    let last = rest[rest.len() - 1];
                    let stem = last.rsplit_once('.').map_or(last, |own| own.0);
                    if all.iter().any(|own| is_of(own, stem)) {
                        *votes.entry((at, parts[..=cut].join("/"))).or_default() += 1;
                    }
                }
            }
        }
    }
    let Some(most) = votes.values().copied().max() else { return Ok(None) };
    // *around* begins with the innermost.
    let best = votes.iter().filter(|own| *own.1 == most).map(|own| own.0.0).max().unwrap_or(0);
    let mut paths: Vec<&String> =
        votes.iter().filter(|own| own.0.0 == best && *own.1 == most).map(|own| &own.0.1).collect();
    paths.sort();
    match paths[..] {
        [path] => Ok(Some((around[best].into(), path.clone(), most))),
        _ => Err(format!(
            "{}: it can belong at {}: put it below a folder data as it belongs",
            around[best].display(),
            paths.iter().map(|own| own.as_str()).collect::<Vec<_>>().join(" or at ")
        )),
    }
}

/// The folder with *texts* in it, of which the first is the nearest, laid where it belongs.
fn placed(texts: &[PathBuf]) -> Result<Option<Mod>, String> {
    let Some(first) = texts.first() else { return Ok(None) };
    let around: Vec<&Path> = first.ancestors().skip(1).collect();
    let Some((folder, name, files)) = belongs(texts, &around)? else { return Ok(None) };
    let laid = format!("{name}, as {files} of the files that it names there are in it");
    // That of the folder around it says more than `data`.
    let around = folder.parent().filter(|_| name == DATA).unwrap_or(&folder).to_owned();
    let mut own = Mod { folder: around, laid: Some(laid), ..Mod::default() };
    own.lays(&folder, &name);
    Ok(Some(own))
}

/// A single file from anywhere: with the folder that it belongs to by what it names, or by what those
/// beside it name; else with what lies beside it; else as a folder `data` around it has it.
fn loose(file: &Path) -> Result<Mod, String> {
    if let Some(own) = placed(&[file.into()])? {
        return Ok(own);
    }
    let texts = file.parent().map_or_else(Vec::new, |own| texts_in(own, false));
    let others = placed(&texts)?.filter(|own| own.files.iter().any(|own| own.path == file));
    if let Some(own) = others {
        return Ok(own);
    }
    let mut own = beside(file)?;
    let to = format!("{DATA}/{FOLDER}/");
    match holder(file) {
        // Nothing that it names is there. Only it and what bears its name: such a folder can be
        // half a disk (3480 files in the first trial).
        Some((_, name)) if own.files.iter().all(|own| own.name.starts_with(&to)) => {
            let around = name.rsplit_once('/').map_or(DATA, |own| own.0);
            for file in &mut own.files {
                file.name = format!("{around}/{}", &file.name[to.len()..]);
            }
            Ok(own)
        }
        _ => Ok(own),
    }
}

/// Whether *with*, a folder or a file from outside, is meant for *game*, which is open as it is: how
/// many of the files that it names and does not bring there are, and how many of them the game has.
/// That of the two games which has the larger part of them is the one; none of either says nothing.
pub fn fits(game: &Game, with: &Path) -> Result<[usize; 2], String> {
    let mods = read(&[with.into()])?;
    let own: Vec<&Own> = mods.iter().flat_map(|own| &own.files).collect();
    let mut stems: HashMap<&str, Vec<&str>> = HashMap::new();
    for (to, last) in own.iter().filter_map(|own| own.name.rsplit_once('/')) {
        stems.entry(to).or_default().push(last);
    }
    let brings = |path: &str| {
        let (to, last) = path.rsplit_once('/').unwrap_or(("", path));
        let stem = last.rsplit_once('.').map_or(last, |own| own.0);
        stems.get(to).is_some_and(|own| own.iter().any(|own| is_of(own, stem)))
    };
    let (mut known, mut found) = (HashSet::new(), [0, 0]);
    for file in own.iter().filter(|own| TEXTS.iter().any(|end| ends(&own.path, end))) {
        let Ok(bytes) = disk::read(&file.path) else { continue };
        for path in named(&String::from_utf8_lossy(&bytes)).map(|own| resolved(&file.name, own)) {
            if !brings(&path) && known.insert(path.clone()) {
                found[0] += 1;
                found[1] += usize::from(game.pick(&path).is_some());
            }
        }
    }
    Ok(found)
}

/// The .cfg files of *mods* that no other file of theirs names, by name: the whole objects.
pub fn wholes(mods: &[Mod]) -> Vec<String> {
    let texts = || mods.iter().flat_map(|own| &own.files).filter(|own| own.name.ends_with(".cfg"));
    let mut parts = HashSet::new();
    for file in mods.iter().flat_map(|own| &own.files) {
        if !TEXTS.iter().any(|end| ends(&file.path, end)) {
            continue;
        }
        let bytes = disk::read(&file.path).unwrap_or_default();
        let text = String::from_utf8_lossy(&bytes);
        let all = named(&text).map(|own| resolved(&file.name, own));
        parts.extend(all.filter(|own| *own != file.name));
    }
    let mut found: Vec<String> =
        texts().filter(|own| !parts.contains(&own.name)).map(|own| own.name.clone()).collect();
    found.sort();
    found
}

/// Where the files are that *mods* name: with them, in the game, or nowhere (by name).
#[derive(Debug, Default, PartialEq)]
pub struct Reached {
    pub own: usize,
    pub games: usize,
    pub nowhere: Vec<String>,
}

/// For the mods of *game*, each file that they name counted once.
pub fn reached(game: &Game) -> Reached {
    let mut found = Reached::default();
    let mut known = HashSet::new();
    let texts = game.mods().iter().flat_map(|own| &own.files);
    for file in texts.filter(|own| TEXTS.iter().any(|end| ends(&own.path, end))) {
        let Ok(bytes) = game.bytes(&file.name) else { continue };
        for path in named(&String::from_utf8_lossy(&bytes)).map(|own| resolved(&file.name, own)) {
            if !known.insert(path.clone()) {
                continue;
            }
            match game.pick(&path) {
                Some(own) if game.is_modded(&own) => found.own += 1,
                Some(_) => found.games += 1,
                None => found.nowhere.push(path),
            }
        }
    }
    found.nowhere.sort();
    found
}

fn alone_title(file: &Path) -> String {
    file.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// The mods of what is *wanted*, in that order, each once.
pub(crate) fn read(wanted: &[PathBuf]) -> Result<Vec<Mod>, String> {
    let mut found: Vec<Mod> = Vec::new();
    for own in wanted {
        if disk::is_dir(own) {
            let mut all = inside(own)?;
            if all.is_empty() {
                all.extend(placed(&texts_in(own, true))?);
            }
            let Some(first) = all.first_mut() else {
                return Err(format!("{}: there is no mod in it", own.display()));
            };
            first.problems.extend(disk::refused(own));
            found.retain(|own| all.iter().all(|new| new.folder != own.folder));
            found.extend(all);
        } else if disk::is_file(own) {
            found.push(loose(own)?);
        } else {
            return Err(format!("{}: there is no such file or folder", own.display()));
        }
    }
    Ok(found)
}

/// The files that several of *mods* bring, with their titles: the last one counts here.
pub fn twice(mods: &[Mod]) -> Vec<(String, Vec<String>)> {
    let mut by_name: HashMap<&str, Vec<String>> = HashMap::new();
    for own in mods {
        own.files.iter().for_each(|file| by_name.entry(&file.name).or_default().push(own.title()));
    }
    let several = by_name.into_iter().filter(|own| own.1.len() > 1);
    let mut found: Vec<_> = several.map(|(name, own)| (name.to_owned(), own)).collect();
    found.sort();
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// A folder that goes with the test.
    struct Place(PathBuf);

    impl Place {
        fn new(name: &str) -> Self {
            let own = format!("anno-mods-{name}-{}", std::process::id());
            let own = std::env::temp_dir().join(own);
            _ = fs::remove_dir_all(&own);
            fs::create_dir_all(&own).unwrap();
            Self(own)
        }

        fn has(&self, name: &str, text: &str) -> PathBuf {
            let own = self.0.join(name);
            fs::create_dir_all(own.parent().unwrap()).unwrap();
            fs::write(&own, text).unwrap();
            own
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            _ = fs::remove_dir_all(&self.0);
        }
    }

    fn called(file: &Path) -> Result<String, String> {
        opened(file).map(|own| own.1)
    }

    fn names(own: &Mod) -> Vec<&str> {
        own.files.iter().map(|own| own.name.as_str()).collect()
    }

    #[test]
    fn a_link_stands_for_what_it_names() {
        let folder = std::env::temp_dir().join(format!("anno_links_{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let own = |name: &str, text: &str| {
            let path = folder.join(name);
            std::fs::write(&path, text).unwrap();
            Own { name: format!("data/{name}"), path }
        };
        let mods = [
            Mod {
                files: vec![
                    own("a.dds.lnk", "Data\\b.dds\r\n"),
                    own("b.dds.lnk", "data/c.dds"),
                    own("d.dds.lnk", "data/none.dds"),
                    own("e.dds.lnk", "data/c.dds"),
                    own("f.dds.lnk", "data/g.dds"),
                    own("g.dds.lnk", "data/f.dds"),
                ],
                ..Mod::default()
            },
            Mod { files: vec![own("e.dds", "")], ..Mod::default() },
        ];
        let mut files: HashMap<String, (usize, usize)> =
            [("data/c.dds".into(), (0, 7)), ("data/e.dds".into(), (2, 0))].into();
        let told = follows(&mods, &mut files);
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(told.len(), 3, "{told:?}");
        assert_eq!([files["data/a.dds"], files["data/b.dds"], files["data/e.dds"]], [(0, 7), (0, 7), (2, 0)]);
    }

    #[test]
    fn remarks_go_and_texts_stay() {
        let text = r#"{ // one
            "a": "http://x \" // y", /* two
            */ "b": 1 }"#;
        let own = Json::read(&without_remarks(text)).unwrap();
        assert_eq!(own.get("a").and_then(Json::text), Some(r#"http://x " // y"#));
        assert_eq!(own.get("b").and_then(Json::number), Some(1.0));
    }

    #[test]
    fn a_folder_of_mods_is_read_with_those_in_it() {
        let place = Place::new("inside");
        place.has("One/modinfo.json", r#"{"ModID": "one", "ModName": {"English": "First"}}"#);
        place.has("One/data/g/House.cfg", "<Config></Config>");
        place.has("One/data/config/assets.xml", "<!-- x --><ModOps></ModOps>");
        place.has("One/data/config/whole.xml", "<Other/>");
        place.has("One/readme.md", "");
        place.has("One/shared/Two/data/g/house.cfg", "");
        place.has("-Off/data/g/house.cfg", "");
        place.has("nothing/readme.md", "");
        let all = inside(&place.0).unwrap();
        let titles: Vec<String> = all.iter().map(Mod::title).collect();
        assert_eq!(titles, ["First", "Two"]);
        assert_eq!(names(&all[0]), ["data/g/house.cfg"]);
        assert_eq!(all[0].changes.len(), 1);
        assert_eq!(all[0].problems, ["data/config/whole.xml: an .xml, but no list of changes"]);
        assert_eq!(names(&all[1]), ["data/g/house.cfg"]);
        let both = vec!["First".to_string(), "Two".to_string()];
        assert_eq!(twice(&all), [("data/g/house.cfg".to_string(), both)]);
        let house = place.0.join("One/data/g/House.cfg");
        let named = (place.0.join("One"), "data/g/house.cfg".to_string());
        assert_eq!(opened(&house).unwrap(), named);
        assert!(read(&[place.0.join("nothing")]).is_err() && read(&[place.0.join("no")]).is_err());
    }

    #[test]
    fn a_cfg_alone_brings_what_lies_beside_it() {
        let place = Place::new("beside");
        let text = "<A>data/g/rdm/x.rdm</A><B>data/g/maps/x_diff.psd</B><C>data/g/y.cfg</C>\
            <D>data/g/maps/not_here.psd</D>";
        let cfg = place.has("X.cfg", text);
        place.has("x.ifo", "");
        place.has("rdm/x_lod1.rdm", "");
        place.has("x_diff_0.dds", "");
        place.has("x_diffuse_0.dds", "");
        place.has("y.cfg", "<A>data/h/z.rdm</A>");
        place.has("z.rdm", "");
        place.has("unnamed.rdm", "");
        let mut own = read(std::slice::from_ref(&cfg)).unwrap().remove(0);
        own.files.sort_by(|one, next| one.name.cmp(&next.name));
        let wanted = [
            "data/g/maps/x_diff_0.dds",
            "data/g/rdm/x_lod1.rdm",
            "data/g/y.cfg",
            "data/h/z.rdm",
            "data/mods/x.cfg",
            "data/mods/x.ifo",
        ];
        assert_eq!(names(&own), wanted);
        assert_eq!(called(&cfg).unwrap(), "data/mods/x.cfg");
        // Also in a folder that is called data and is none of a mod.
        for name in ["X.cfg", "x_diff_0.dds"] {
            place.has(&format!("data/some/{name}"), text);
        }
        assert_eq!(called(&place.0.join("data/some/X.cfg")).unwrap(), "data/mods/x.cfg");
        // And in one that is, as nothing else is known of it.
        let bare = place.has("data/g/bare.cfg", "<A>data/base/b.rdm</A>");
        assert_eq!(called(&bare).unwrap(), "data/g/bare.cfg");
    }

    #[test]
    fn a_folder_without_data_is_laid_where_its_own_files_say() {
        let around = Place::new("loose");
        // A folder of that name which is none of a mod.
        let place = Place(around.0.join("data/of_mine"));
        let own = "data/me/graphics/inn";
        let text = format!("<A>{own}/props/a.cfg</A><B>{own}/maps/x.psd</B><C>data/base/b.cfg</C>");
        let main = place.has("inn/inn.cfg", &text);
        let part = place.has("inn/props/a.cfg", &format!("<A>{own}/props/rdm/a.fbx</A>"));
        let bare = place.has("inn/props/bare.cfg", "<A>data/base/b.rdm</A>");
        place.has("inn/props/rdm/a.rdm", "");
        place.has("inn/maps/x_0.dds", "");
        assert_eq!(called(&main).unwrap(), format!("{own}/inn.cfg"));
        assert_eq!(called(&part).unwrap(), format!("{own}/props/a.cfg"));
        assert_eq!(called(&bare).unwrap(), format!("{own}/props/bare.cfg"));
        // The same by the folder, and by the one around it.
        for folder in [place.0.join("inn"), place.0.clone()] {
            let found = read(&[folder]).unwrap().remove(0);
            assert_eq!((found.folder.clone(), found.files.len()), (place.0.join("inn"), 5));
            assert!(found.laid.unwrap().starts_with(own));
        }
        // As it lies in a tree of its own.
        let tree = place.has(&format!("tree/{own}/inn.cfg"), &text);
        place.has(&format!("tree/{own}/maps/x_0.dds"), "");
        assert_eq!(called(&tree).unwrap(), format!("{own}/inn.cfg"));
        // Two paths with as much for them.
        place.has("inn/inn.cfg", &text.replace(&format!("{own}/maps"), "data/you/inn/maps"));
        assert!(called(&main).unwrap_err().contains("data/you/inn"));
    }

    /// A folder as a modder sends it: ANNO_LOOSE, for Anno 117.
    #[test]
    #[ignore = "needs a modder's folder"]
    fn a_modders_folder_reaches_its_files() {
        let folder = PathBuf::from(std::env::var("ANNO_LOOSE").unwrap());
        let games = std::env::var("ANNO_GAMES").unwrap();
        let game = games.split(';').find(|own| own.contains("117")).unwrap();
        let game = Game::open_with(game.as_ref(), &[folder]).unwrap();
        println!("{:?}", game.mods()[0].laid);
        let own = reached(&game);
        println!("{} own, {} the game's, nowhere: {:#?}", own.own, own.games, own.nowhere);
        assert!(own.own > 0 && own.games > 0);
        let wholes = wholes(game.mods());
        println!("whole: {wholes:#?}");
        assert!(!wholes.is_empty());
        let folder = PathBuf::from(std::env::var("ANNO_LOOSE").unwrap());
        for own in games.split(';') {
            println!("{own}: {:?} named, there", fits(&Game::open(own.as_ref()).unwrap(), &folder));
        }
    }

    /// The mods that are installed here, each alone and all together over their game.
    #[test]
    #[ignore = "needs the games and their mods"]
    fn installed_mods_lie_over_their_game() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let folder = Path::new(folder);
            let all = installed(folder).unwrap();
            assert!(!all.is_empty());
            all.iter().for_each(|own| assert!(own.problems.is_empty(), "{:?}", own.problems));
            assert!(twice(&all).is_empty());
            let plain = Game::open(folder).unwrap();
            assert!(plain.mods().is_empty());
            let game = Game::open_with(folder, &[folder.join(FOLDER)]).unwrap();
            let (mut over, mut new) = (0, 0);
            for own in all.iter().flat_map(|own| &own.files) {
                if plain.has(&own.name) {
                    over += 1
                } else {
                    new += 1
                }
                assert!(game.is_modded(&own.name) && !plain.is_modded(&own.name));
                assert_eq!(game.bytes(&own.name).unwrap(), fs::read(&own.path).unwrap());
            }
            // The same by the way that reads many at once, and nothing else is another file.
            // The files that a list changes are of no mod: `patch/changed.rs` tries those.
            let is_changed = |name: &str| game.changed().any(|own| own.name() == name);
            let brought = game.all(|name| game.is_modded(name) && !is_changed(name));
            assert!(brought.iter().all(|own| own.1.is_ok()) && brought.len() == over + new);
            assert_eq!(game.names().count(), plain.names().count() + new);
            let has_all = plain.names().all(|name| {
                game.is_modded(name) || game.archive_of(name) == plain.archive_of(name)
            });
            assert!(has_all);
            let lists: usize = all.iter().map(|own| own.changes.len()).sum();
            println!(
                "{}: {} mods, {over} over, {new} new, {lists} lists",
                folder.display(),
                all.len()
            );
        }
    }

    #[test]
    #[ignore = "needs the games and their mods"]
    fn the_game_that_all_share_has_what_was_asked_for() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let folder = Path::new(folder);
            let plain = Game::shared(folder).unwrap();
            wants(folder, vec![folder.join(FOLDER)]);
            let game = Game::shared(folder).unwrap();
            assert!(plain.mods().is_empty() && !game.mods().is_empty());
            assert!(std::sync::Arc::ptr_eq(&game, &Game::shared(folder).unwrap()));
            wants(folder, Vec::new());
            assert!(Game::shared(folder).unwrap().mods().is_empty());
        }
    }
}
