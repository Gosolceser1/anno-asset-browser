//! One name or number in the files of a game: where it stands, inside of what, and what it says there.
use std::collections::HashMap;
use std::path::Path;
use std::thread;

use anno_files::archive::{Live, live, open_all, with_bytes};
use anno_files::game::Which;
use anno_files::which::which;

use crate::kinds;
use crate::unpacked;
use crate::word::Word;

const PART: usize = 1 << 22; // bytes that one core looks through at a time
const COUNTED: usize = 20_000; // places of a file whose assets are looked at
const LONGEST: usize = 110; // letters of a value that are shown
const LINES: usize = 16; // of an element that is shown
const HEAD: usize = 1 << 13; // so near to its beginning an asset says who it is

/// Who holds a place.
#[derive(Clone, Default, PartialEq)]
pub struct Asset {
    pub guid: String,
    pub name: String,
    pub template: String,
}

/// A place that is shown whole.
pub struct Place {
    pub file: String,
    pub line: usize,
    /// The elements around it, the nearest last; in an asset only those inside of it.
    pub within: Vec<String>,
    pub asset: Option<Asset>,
    /// It and all that is in it, a line each.
    pub text: Vec<String>,
    /// The lines that are not shown.
    pub left: usize,
}

type Counts = HashMap<String, usize>;

/// What the files of one kind say.
#[derive(Default)]
pub struct Found {
    /// One settings file, or the ending that all of them have.
    pub of: String,
    pub files: usize,
    /// It is the name of an element, so often, and what these say.
    pub elements: usize,
    pub values: Counts,
    /// It is what an element says, or a part of that, so often, and the names of these elements.
    pub said: usize,
    pub sayers: Counts,
    /// The templates of the assets with it.
    pub templates: Counts,
    pub places: Vec<Place>,
    /// The spellings, and the names of the elements directly inside.
    pub spelt: Counts,
    pub children: Vec<String>,
}

/// The files with the settings of the game. Of its texts only the English ones.
pub fn is_setting(name: &str) -> bool {
    let is_other = name.contains("/texts_") && !name.ends_with("texts_english.xml");
    name.contains("config/") && name.ends_with(".xml") && !is_other
}

fn is_end(byte: Option<&u8>) -> bool {
    byte.is_none_or(|own| own.is_ascii_whitespace() || matches!(own, b'>' | b'/'))
}

fn plain(bytes: &[u8]) -> String {
    let own = String::from_utf8_lossy(bytes);
    let own = own.split_whitespace().collect::<Vec<_>>().join(" ");
    match own.char_indices().nth(LONGEST) {
        Some((at, _)) => format!("{}...", &own[..at]),
        None => own,
    }
}

/// The name in a tag, from behind its `<`.
fn name(tag: &[u8]) -> &[u8] {
    let own = tag.strip_prefix(b"/").unwrap_or(tag);
    let end = own.iter().position(|one| is_end(Some(one))).unwrap_or(own.len());
    &own[..end]
}

/// What an element says before the next tag; *at*: its `<`.
fn value(text: &[u8], at: usize) -> &[u8] {
    let end = |from: usize, mark: u8| {
        text[from..].iter().position(|one| *one == mark).map_or(text.len(), |size| from + size)
    };
    let from = (end(at, b'>') + 1).min(text.len());
    if text[..from].ends_with(b"/>") { &[] } else { text[from..end(from, b'<')].trim_ascii() }
}

/// The value of the first element *tag* that is so near to *from*.
fn near(text: &[u8], from: usize, tag: &[u8]) -> String {
    let inside = &text[from..(from + HEAD).min(text.len())];
    let at = inside.windows(tag.len()).position(|own| own == tag);
    at.map_or(String::new(), |at| plain(value(inside, at)))
}

/// The elements around the tag at *at*, the outermost first, up to the asset that holds them, and where that is.
fn around(text: &[u8], mut at: usize) -> (Vec<String>, Option<usize>) {
    let (mut closed, mut found) = (0usize, Vec::new());
    while let Some(start) = text[..at].iter().rposition(|one| *one == b'<') {
        let tag = &text[start + 1..at];
        at = start;
        let end = tag.iter().position(|one| *one == b'>');
        match (tag.first(), end) {
            (Some(b'/'), _) => closed += 1,
            (Some(b'!' | b'?') | None, _) | (_, None | Some(0)) => {}
            (_, Some(end)) if tag[end - 1] == b'/' => {}
            _ if closed > 0 => closed -= 1,
            (_, Some(end)) => {
                let own = name(tag);
                let behind = text[start + end + 2..].trim_ascii_start();
                // <Asset>7</Asset> names one.
                if own == b"Asset" && behind.starts_with(b"<") {
                    found.reverse();
                    return (found, Some(start));
                }
                let called = behind.starts_with(b"<Name>").then(|| plain(value(behind, 0)));
                let own = String::from_utf8_lossy(own);
                found.push(called.map_or(own.to_string(), |name| format!("{own} \"{name}\"")));
            }
        }
    }
    found.reverse();
    (found, None)
}

fn asset(text: &[u8], start: usize) -> Asset {
    let standard = &text[start..(start + HEAD).min(text.len())];
    let own = standard.windows(10).position(|own| own == b"<Standard>").unwrap_or(0);
    let of = |tag| near(standard, own, tag);
    Asset { guid: of(b"<GUID>"), name: of(b"<Name>"), template: near(standard, 0, b"<Template>") }
}

/// The element at *at* and all inside of it, a line each: the first *most*, and how many more there are.
fn whole(text: &[u8], at: usize, most: usize) -> (Vec<String>, usize) {
    let (mut lines, mut left, mut depth, mut from) = (Vec::new(), 0, 0usize, at);
    while let Some(start) = text[from..].iter().position(|one| *one == b'<').map(|own| from + own) {
        let tag = &text[start + 1..];
        if tag.starts_with(b"!--") {
            let end = tag[3..].windows(3).position(|own| own == b"-->");
            from = end.map_or(text.len(), |end| start + end + 7);
            continue;
        }
        let end = tag.iter().position(|one| *one == b'>').unwrap_or(tag.len());
        from = (start + end + 1).min(text.len());
        if tag.starts_with(b"/") {
            depth = depth.saturating_sub(1);
        } else if lines.len() < most {
            let own = String::from_utf8_lossy(name(tag));
            let said = plain(value(text, start));
            lines.push(format!("{}{own} {said}", "  ".repeat(depth)).trim_end().to_owned());
        } else {
            left += 1;
        }
        if !tag.starts_with(b"/") && !tag[..end].ends_with(b"/") {
            depth += 1;
        }
        if depth == 0 {
            break;
        }
    }
    (lines, left)
}

/// What the element at *at* has inside of it, in one line; empty: nothing.
fn inside(text: &[u8], at: usize) -> String {
    let (lines, left) = whole(text, at, LINES);
    let own: Vec<&str> = lines.iter().skip(1).map(|own| own.trim_start()).collect();
    let more = if left > 0 { ", ..." } else { "" };
    if own.is_empty() {
        String::new()
    } else {
        format!("({}{more})", plain(own.join(", ").as_bytes()))
    }
}

/// The names of the elements directly inside of the one at *at*.
fn children(lines: &[String]) -> impl Iterator<Item = String> + '_ {
    let direct = lines.iter().filter_map(|own| own.strip_prefix("  "));
    let direct = direct.filter(|own| !own.starts_with(' '));
    direct.filter_map(|own| own.split(' ').next()).map(str::to_owned)
}

/// Where *word* stands in the text; all cores look at a large one.
fn places(text: &[u8], word: &Word) -> Vec<usize> {
    if text.len() <= PART {
        return word.places(text, 0..text.len());
    }
    let cores = thread::available_parallelism().map_or(1, |cores| cores.get());
    let size = text.len().div_ceil(cores);
    thread::scope(|scope| {
        let parts = (0..text.len()).step_by(size);
        let running: Vec<_> = parts
            .map(|from| scope.spawn(move || word.places(text, from..(from + size).min(text.len()))))
            .collect();
        running.into_iter().flat_map(|own| own.join().expect("a part of the text")).collect()
    })
}

/// What a file says; *most*: the places of each sort that are shown.
fn in_text(file: &str, text: &[u8], word: &Word, most: usize) -> Found {
    let mut found = Found { of: file.into(), files: 1, ..Found::default() };
    let (mut line, mut counted) = (1, 0);
    let (mut named, mut saying) = (0, 0);
    for at in places(text, word) {
        let Some(start) = text[..at].iter().rposition(|one| matches!(one, b'<' | b'>')) else {
            continue;
        };
        let is_name = text[start] == b'<' && start + 1 == at;
        let is_closing = text[start..at].starts_with(b"</") || text[start..].starts_with(b"<!--");
        if is_closing {
            continue;
        }
        // The tag that says it: this one, or the one that the text behind it belongs to.
        let tag = match text[start] {
            b'<' => start,
            _ => text[..start].iter().rposition(|one| *one == b'<').unwrap_or(0),
        };
        if text.get(tag + 1) == Some(&b'/') {
            continue; // between two elements
        }
        let own = String::from_utf8_lossy(name(&text[tag + 1..])).into_owned();
        let (within, holder) = match found.elements + found.said < COUNTED {
            true => around(text, tag),
            false => (Vec::new(), None),
        };
        let shown = if is_name { &mut named } else { &mut saying };
        *shown += 1;
        if is_name {
            found.elements += 1;
            let said = value(text, tag);
            let inside = if said.is_empty() { inside(text, tag) } else { String::new() };
            let said = if inside.is_empty() { plain(said) } else { inside };
            *found.values.entry(said).or_default() += 1;
            *found.spelt.entry(own).or_default() += 1;
        } else {
            found.said += 1;
            *found.sayers.entry(own).or_default() += 1;
        }
        if let Some(holder) = holder {
            let of = asset(text, holder);
            *found.templates.entry(of.template.clone()).or_default() += 1;
        }
        if *shown <= most {
            line += text[counted..tag].iter().filter(|one| **one == b'\n').count();
            counted = tag;
            let (lines, left) = whole(text, tag, LINES);
            if is_name {
                let new: Vec<_> =
                    children(&lines).filter(|own| !found.children.contains(own)).collect();
                new.into_iter().for_each(|own| {
                    if !found.children.contains(&own) {
                        found.children.push(own);
                    }
                });
            }
            let asset = holder.map(|own| asset(text, own));
            found.places.push(Place { file: file.into(), line, within, asset, text: lines, left });
        }
    }
    found
}

fn add(to: &mut Counts, from: Counts) {
    from.into_iter().for_each(|(own, count)| *to.entry(own).or_default() += count);
}

impl Found {
    fn join(&mut self, later: Self, most: usize) {
        self.files += later.files;
        self.elements += later.elements;
        self.said += later.said;
        add(&mut self.values, later.values);
        add(&mut self.sayers, later.sayers);
        add(&mut self.templates, later.templates);
        add(&mut self.spelt, later.spelt);
        self.places.extend(later.places);
        self.places.truncate(most);
        for own in later.children {
            if !self.children.contains(&own) {
                self.children.push(own);
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.elements + self.said == 0
    }

    /// Does another file say just the same?
    pub fn is_like(&self, other: &Self) -> bool {
        let texts = |own: &Self| own.places.iter().map(|one| one.text.clone()).collect::<Vec<_>>();
        (self.elements, self.said) == (other.elements, other.said)
            && self.values == other.values
            && self.sayers == other.sayers
            && texts(self) == texts(other)
    }

    /// The name of the file, or the ending.
    pub fn short(&self) -> &str {
        self.of.rsplit('/').next().unwrap_or(&self.of)
    }
}

/// What the files of the game in *folder* say of the *word*: each settings file by itself, or (*is_rest*) all other
/// text files by their ending. The second answer: what could not be read.
pub fn found(
    folder: &Path,
    word: &Word,
    is_rest: bool,
    most: usize,
) -> Result<(Vec<Found>, Vec<String>), String> {
    // What is kept answers without an archive.
    let is_117 = which(folder) == Some(Which::Anno117);
    if let Some(own) = (!is_rest).then(|| unpacked::of(folder, is_117)).flatten() {
        let look = |name: &str| Ok(in_text(name, &own.bytes(name)?, word, most));
        let all: Vec<Result<Found, String>> = thread::scope(|scope| {
            let running: Vec<_> = own.names().map(|name| scope.spawn(move || look(name))).collect();
            running.into_iter().map(|own| own.join().expect("a settings file")).collect()
        });
        return Ok(sorted(all, false, most));
    }
    let archives = open_all(&folder.join("maindata"))?;
    let is_wanted = |name: &str| match is_rest {
        true => kinds::is_read(name) && !name.contains("/texts_") && !is_setting(name),
        false => is_setting(name),
    };
    let files = live(&archives, is_wanted);
    let look = |one: &Live, bytes: &[u8]| in_text(&one.entry.name, bytes, word, most);
    Ok(sorted(with_bytes(&files, look), is_rest, most))
}

/// What the files say, in the order in which it is told; *is_rest*: one for each ending.
fn sorted(
    read: Vec<Result<Found, String>>,
    is_rest: bool,
    most: usize,
) -> (Vec<Found>, Vec<String>) {
    let (mut all, mut unread) = (Vec::<Found>::new(), Vec::new());
    for own in read {
        match own {
            Ok(own) if own.is_empty() => {}
            Ok(mut own) if is_rest => {
                own.of = own.of.rsplit_once('.').map_or(String::new(), |end| format!(".{}", end.1));
                match all.iter_mut().find(|known| known.of == own.of) {
                    Some(known) => known.join(own, most),
                    None => all.push(own),
                }
            }
            Ok(own) => all.push(own),
            Err(why) => unread.push(why),
        }
    }
    // assets.xml before assetspc.xml, as the short names are those that the games are built from.
    all.sort_by_key(|own| (own.short().len(), own.of.clone()));
    (all, unread)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "<Assets>\n<Asset>\n<Template>Day</Template>\n<Values><Standard><GUID>7</GUID>\
        <Name>A day</Name></Standard>\n<Feature><Hours>\n<Begin>19.8</Begin><End/></Hours><Of>7;8</Of>\
        <Asset>9</Asset></Feature></Values></Asset>\n<Group><Name>All</Name><Hours>5</Hours></Group></Assets>";

    #[test]
    fn a_name_with_its_asset_and_what_is_in_it() {
        let own = in_text("a.xml", TEXT.as_bytes(), &Word::of("hours"), 9);
        assert_eq!((own.elements, own.said), (2, 0));
        assert_eq!(own.values["5"], 1);
        assert_eq!(own.values["(Begin 19.8, End)"], 1);
        assert_eq!(own.children, ["Begin", "End"]);
        let first = &own.places[0];
        let asset = first.asset.as_ref().unwrap();
        assert_eq!((&*asset.guid, &*asset.name, &*asset.template), ("7", "A day", "Day"));
        assert_eq!(first.within, ["Values", "Feature"]);
        assert_eq!((first.line, first.left), (5, 0));
        assert_eq!(first.text, ["Hours", "  Begin 19.8", "  End"]);
        assert_eq!(own.places[1].within, ["Assets", "Group \"All\""]);
        assert!(own.places[1].asset.is_none());
    }

    #[test]
    fn a_number_and_who_says_it() {
        let own = in_text("a.xml", TEXT.as_bytes(), &Word::of("7"), 9);
        assert_eq!((own.elements, own.said), (0, 2));
        assert_eq!((own.sayers["GUID"], own.sayers["Of"]), (1, 1));
        assert_eq!(own.places[1].text, ["Of 7;8"]);
        assert_eq!(own.templates["Day"], 2);
    }
}
