//! The page that shows a file as a text: the .cfg of the object, or the list of all files that it
//! needs (`_show_text` and `_preview_cfg_deps` of app/anno_asset_browser.py, app/text_page.py and
//! app/text_find.py). A thread reads them; names of files in the text lead there.
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashSet};
use std::ops::Range;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};

use anno_files::cfg::{Node, resolved};
use anno_files::game::Game;

use super::Reporter;
use super::colored::{self, Span};
use super::inventory;
use super::list::thousands;
use super::look::{Font, Letters, Theme, blend};
use super::part::{Brush, Side};
use super::readable::{CUT, looks_like_text, readable};
use super::report::size;
use super::rich::Rich;
use super::script;
use super::tagged;
use super::used::{self, File, Group, Used};
use crate::project;
use crate::shelf::Shelf;
use crate::system::*;

/// Files that a .cfg can need, by their endings.
const NEEDED: [&str; 17] = [
    "rdm", "fbx", "dds", "ifo", "fc", "cf7", "pfx", "rdp", "prp", "bfg", "tga", "png", "psd",
    "tif", "tiff", "bmp", "cfg",
];
const BESIDE: [&str; 4] = ["ifo", "fc", "bfg", "prp"];
/// Files that are texts.
const TEXTS: [&str; 17] = [
    "cfg", "fc", "ifo", "xml", "json", "txt", "csv", "lua", "py", "ini", "yaml", "yml", "md",
    "log", "rdp", "fx", "fxh",
];
const BYTES_SHOWN: usize = 4096; // of a file that is no text
const TREE: usize = 1_500_000; // bytes of the text of a binary tag file
const UNREADABLE: &str = "it cannot be read";
const MOST_MISSING: usize = 40;
pub(super) const MARKED: usize = 2000; // found places that have a colour; stepping knows them all
const CLICK: i32 = 4; // pixels; a longer way with the button held marks text

/// Which text of a file.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    Source,
    /// Also what the files need that it names.
    Needs {
        deep: bool,
    },
    /// What a scene that was saved in Blender changed.
    Changes,
    /// What the game's buildings of its region share.
    Kit,
    /// The game's buildings that use this file.
    Users,
}

impl What {
    pub fn title(self) -> &'static str {
        match self {
            Self::Source => "Source XML",
            Self::Needs { .. } => "Dependencies",
            Self::Changes => "Changes",
            Self::Kit => "Shared regional files",
            Self::Users => "Used by",
        }
    }

    /// The last column of its table (`used::LAST`); None: it is a text.
    fn column(self) -> Option<usize> {
        match self {
            Self::Needs { .. } => Some(0),
            Self::Kit => Some(1),
            Self::Users => Some(2),
            Self::Source | Self::Changes => None,
        }
    }
}

/// The game, the file, what of it, and the region that it is shown in.
pub type Asked = (Arc<Shelf>, String, What, Option<String>);

pub struct Read {
    text: String,
    spans: Vec<Span>,
    /// How large the file is, and what was changed to show it.
    about: String,
    /// The files that it needs, for the table.
    files: Vec<Group>,
}

fn ending(name: &str) -> String {
    name.rsplit_once('.').map_or(String::new(), |own| own.1.to_lowercase())
}

pub fn is_text(file: &str) -> bool {
    TEXTS.contains(&ending(file).as_str())
}

/// The first bytes of a file that is no text, 16 on each line.
fn as_bytes(raw: &[u8]) -> String {
    let line = |(number, own): (usize, &[u8])| {
        let bytes: Vec<String> = own.iter().map(|own| format!("{own:02x}")).collect();
        let seen = |own: &u8| if (32..127).contains(own) { char::from(*own) } else { '.' };
        let letters: String = own.iter().map(seen).collect();
        format!("{:08x}  {:<47}  {letters}", 16 * number, bytes.join(" "))
    };
    let own = &raw[..raw.len().min(BYTES_SHOWN)];
    own.chunks(16).enumerate().map(line).collect::<Vec<_>>().join("\n")
}

fn source(game: &Game, file: &str) -> Result<Read, String> {
    let raw = game.bytes(file)?;
    let is_plain = looks_like_text(&raw);
    if let Some((mut text, is_all)) = if is_plain { None } else { tagged::tree(&raw, TREE) } {
        if !is_all {
            text += "\n… Preview truncated. Extract the file to view the full contents.";
        }
        let spans = colored::xml(&text);
        let about = format!("{}   |   Binary tags with hexadecimal values", size(raw.len() as u64));
        return Ok(Read { text, spans, about, files: Vec::new() });
    }
    if !is_text(file) && !is_plain {
        let (kind, long) = (ending(file), size(raw.len() as u64));
        let what = if kind.is_empty() { "this file".into() } else { format!(".{kind} files") };
        let text = format!(
            "No preview for {what}\n{long}. Extract to save the original file.\n\n{}",
            as_bytes(&raw)
        );
        let about = format!("{long}   |   Hex and text preview (up to 4 KB)");
        return Ok(Read { text, spans: Vec::new(), about, files: Vec::new() });
    }
    let (text, note) = readable(file, &raw);
    let is_xml = text.trim_start().starts_with('<');
    let spans = script::spans(&ending(file), &text);
    let spans = spans.unwrap_or_else(|| if is_xml { colored::xml(&text) } else { Vec::new() });
    let mut about = size(raw.len() as u64);
    if !note.is_empty() {
        about += &format!("   |   {note}");
    }
    Ok(Read { text, spans, about, files: Vec::new() })
}

fn names(node: &Node, found: &mut Vec<String>) {
    let own = node.text.trim();
    if NEEDED.contains(&ending(own).as_str()) {
        found.push(own.into());
    }
    node.children.iter().for_each(|own| names(own, found));
}

/// Every file that *root* names, and with *deep* also those that these name.
fn needs(shelf: &Shelf, root: &str, deep: bool) -> Read {
    let game = &shelf.game;
    let (mut left, mut read) = (vec![root.to_owned()], HashSet::new());
    let (mut found, mut missing) = (BTreeMap::from([(root.to_owned(), "cfg".into())]), Vec::new());
    while let Some(cfg) = left.pop() {
        if !read.insert(cfg.clone()) {
            continue;
        }
        let Ok(bytes) = game.bytes(&cfg) else {
            missing.push((cfg.clone(), UNREADABLE.into()));
            continue;
        };
        let mut all = Vec::new();
        names(&Node::read(&String::from_utf8_lossy(&bytes)), &mut all);
        for named in all {
            let target = resolved(&cfg, &named);
            let Some(file) = game.pick(&target) else {
                if !missing.iter().any(|own: &(String, String)| own.1 == target) {
                    missing.push((named, target));
                }
                continue;
            };
            let kind = match ending(&file).as_str() {
                "rdm" | "fbx" => "model",
                "cfg" | "bfg" => "cfg",
                _ => "asset",
            };
            if deep && ending(&file) == "cfg" {
                left.push(file.clone());
            }
            found.entry(file).or_insert_with(|| kind.into());
        }
        // What has the name of the .cfg belongs to it without being named.
        for kind in BESIDE {
            let beside = format!("{}.{kind}", cfg.strip_suffix(".cfg").unwrap_or(&cfg));
            if game.has(&beside) {
                found.entry(beside).or_insert_with(|| format!("sidecar .{kind}"));
            }
        }
    }
    let size_of = |file: &String| game.size(file).unwrap_or(0);
    let total: u64 = found.keys().map(size_of).sum();
    let scope = if deep { "including nested props" } else { "direct CFG references" };
    let mut lines = vec![
        format!("Dependency summary for: {root}"),
        format!("Scope: {scope}"),
        format!("Resolved files: {}   |   Total size: {}", thousands(found.len()), size(total)),
        String::new(),
        format!("Resolved entries ({}):", thousands(found.len())),
    ];
    let mut rows: Vec<_> = found.iter().collect();
    rows.sort_by_key(|own| own.1); // of one kind they stay in the order of their names
    for (file, kind) in rows {
        lines.push(format!("[{kind}] {file}"));
        let archive = game.archive_of(file).unwrap_or_default();
        lines.push(format!("    Archive: {archive}  ·  Size: {}", size(size_of(file))));
    }
    if !missing.is_empty() {
        let many = thousands(missing.len());
        let title = format!("Unresolved / engine-external references ({many}):");
        lines.extend([String::new(), title]);
        for (named, target) in missing.iter().take(MOST_MISSING) {
            lines.push(format!("  Requested: {named}"));
            lines.push(format!("  Target:    {target}"));
            lines.extend(["  Outcome:   MISSING".into(), String::new()]);
        }
        if missing.len() > MOST_MISSING {
            lines.push(format!("  … {} more", thousands(missing.len() - MOST_MISSING)));
        }
    }
    lines.push(String::new());
    lines.extend(inventory::lines(shelf, root));
    let mut about = format!("{} files   |   {}", thousands(found.len()), size(total));
    let first = shelf.catalogue.assets_of(root).first();
    about.extend(first.map(|own| format!("   |   GUID {own}")));
    let text = lines.join("\n");
    let lost = missing.into_iter().map(|(named, target)| File {
        path: if target == UNREADABLE { named } else { target },
        size: None,
        last: String::new(),
    });
    let there = found.into_keys().map(|path| File {
        size: Some(size_of(&path)),
        last: game.archive_of(&path).unwrap_or_default().to_string(),
        path,
    });
    let files = used::groups(lost.chain(there).collect());
    Read { spans: colored::needs(&text), text, about, files }
}

/// "41 buildings"
fn buildings(many: usize) -> String {
    format!("{} building{}", thousands(many), if many == 1 { "" } else { "s" })
}

/// What the game's buildings of that *region* are made of, the most used first: what a building of a
/// mod can be made of to belong there.
fn kit(shelf: &Shelf, region: Option<&str>) -> Result<Read, String> {
    let region = region.ok_or("Unknown asset region")?;
    let files: Vec<File> = shelf
        .kit()?
        .of(region)
        .into_iter()
        .map(|own| File {
            size: Some(shelf.game.size(&own.file).unwrap_or(0)),
            last: buildings(own.buildings),
            path: own.file,
        })
        .collect();
    if files.is_empty() {
        return Err(format!("No buildings in {region} share files"));
    }
    let head = format!("Files shared by buildings in {region}:");
    let files = used::in_order(files);
    let mut lines = vec![head];
    for own in &files {
        lines.extend([String::new(), format!("{} ({}):", own.title, thousands(own.files.len()))]);
        lines.extend(own.files.iter().map(|own| format!("{:>14}  {}", own.last, own.path)));
    }
    let about = format!("Region: {region}");
    Ok(Read { text: lines.join("\n"), spans: Vec::new(), about, files })
}

fn users(shelf: &Shelf, file: &str) -> Result<Read, String> {
    let all = shelf.kit()?.users(file);
    if all.is_empty() {
        let text = "No buildings use this file.".into();
        let about = String::new();
        return Ok(Read { text, spans: Vec::new(), about, files: Vec::new() });
    }
    let mut lines = vec![format!("{file} is used by {}:", buildings(all.len())), String::new()];
    lines.extend(all.iter().map(|(name, cfg)| format!("{name}: {cfg}")));
    let files = all.iter().map(|(name, cfg)| File {
        path: (*cfg).into(),
        size: Some(shelf.game.size(cfg).unwrap_or(0)),
        last: (*name).into(),
    });
    let files = used::together("Buildings", files.collect());
    Ok(Read { text: lines.join("\n"), spans: Vec::new(), about: String::new(), files })
}

fn changes(shelf: &Shelf, file: &str) -> Result<Read, String> {
    let text = project::compared(shelf, file)?.join("\n");
    let about = "Changes to the original".into();
    Ok(Read { text, spans: Vec::new(), about, files: Vec::new() })
}

/// How the text begins that stands for a file that was not read.
const UNREAD: &str = "This file cannot be read";

/// Reads what is asked for until the window is gone; only the last one counts.
pub fn reads(asked: &Receiver<Asked>, reporter: &Reporter) {
    while let Ok(first) = asked.recv() {
        let (shelf, file, what, region) = asked.try_iter().last().unwrap_or(first);
        // One file that breaks its reader must not end the thread: no text would come after it.
        let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match what {
            What::Source => source(&shelf.game, &file),
            What::Needs { deep } => Ok(needs(&shelf, &file, deep)),
            What::Changes => changes(&shelf, &file),
            What::Kit => kit(&shelf, region.as_deref()),
            What::Users => users(&shelf, &file),
        }));
        let broke = |_| Err("Unexpected error while reading file data".to_string());
        let read = read.unwrap_or_else(broke).unwrap_or_else(|why| Read {
            about: String::new(),
            text: format!("{UNREAD}: {why}"),
            spans: Vec::new(),
            files: Vec::new(),
        });
        reporter.reads_text(shelf, file, what, read);
    }
}

/// The name of a file at that byte of the *line*: a path of the game, or all between two quotes
/// or brackets when it ends like a file.
fn named_at(line: &str, at: usize) -> Option<Range<usize>> {
    let is_edge = |own: char| "\"'<>|".contains(own);
    let from = line[..at].rfind(is_edge).map_or(0, |own| own + 1);
    let to = line[at..].find(is_edge).map_or(line.len(), |own| at + own);
    let part = &line[from..to];
    let is_file = |own: &str| {
        let kind = own.rsplit_once('.').map_or("", |own| own.1);
        let is_kind = (2..=7).contains(&kind.len())
            && kind.starts_with(|own: char| own.is_ascii_alphabetic())
            && kind.chars().all(|own| own.is_ascii_alphanumeric());
        is_kind && !own.contains([':', '*', '?'])
    };
    // A path of the game counts alone, whatever stands before it on the line.
    let low = part.to_ascii_lowercase();
    let roots = low.match_indices("data/").chain(low.match_indices("data\\"));
    for begin in roots.map(|own| own.0) {
        let own = part[begin..].split(char::is_whitespace).next().unwrap_or_default();
        let range = from + begin..from + begin + own.len();
        if range.contains(&at) && is_file(own) {
            return Some(range);
        }
    }
    let begin = from + part.len() - part.trim_start().len();
    let own = part.trim();
    let range = begin..begin + own.len();
    (range.contains(&at) && is_file(own)).then_some(range)
}

/// How many letters Windows counts in it.
fn long(text: &str) -> i32 {
    text.encode_utf16().count() as i32
}

#[derive(Default)]
struct Shown {
    text: String,
    spans: Vec<Span>,
    about: String,
    /// Where each line begins: in bytes, and in letters as Windows counts them.
    lines: Vec<(usize, i32)>,
}

impl Shown {
    fn new(own: Read) -> Self {
        let (mut lines, mut at) = (vec![(0, 0)], (0, 0));
        for line in own.text.split_inclusive('\n') {
            at = (at.0 + line.len(), at.1 + long(line));
            if line.ends_with('\n') {
                lines.push(at);
            }
        }
        Self { text: own.text, spans: own.spans, about: own.about, lines }
    }

    fn line_of(&self, letter: i32) -> usize {
        self.lines.partition_point(|own| own.1 <= letter).saturating_sub(1)
    }

    fn line(&self, number: usize) -> &str {
        let Some(&(from, _)) = self.lines.get(number) else { return "" };
        self.text[from..].split('\n').next().unwrap_or_default()
    }

    /// The letter of Windows at that byte.
    fn letter(&self, byte: usize) -> i32 {
        let line = self.lines.partition_point(|own| own.0 <= byte).saturating_sub(1);
        let (from, letter) = self.lines[line];
        letter + long(&self.text[from..byte])
    }

    /// The file name under that letter: its letters, and the name.
    fn named(&self, letter: i32) -> Option<([i32; 2], &str)> {
        let number = self.line_of(letter);
        let line = self.line(number);
        let (_, begins) = *self.lines.get(number)?;
        let mut left = letter - begins;
        let at = line.char_indices().find(|own| {
            left -= own.1.len_utf16() as i32;
            left < 0
        })?;
        let own = named_at(line, at.0)?;
        let from = begins + long(&line[..own.start]);
        Some(([from, from + long(&line[own.clone()])], &line[own]))
    }
}

/// Where *wanted* stands in *text*, small and large letters alike: byte ranges.
pub(super) fn places(text: &str, wanted: &str) -> Vec<Range<usize>> {
    let (mut low, mut wanted) = (text.to_lowercase(), wanted.to_lowercase());
    if low.len() != text.len() {
        // A letter whose small form is longer: only those of ASCII are alike then.
        (low, wanted) = (text.to_ascii_lowercase(), wanted.to_ascii_lowercase());
    }
    if wanted.is_empty() {
        return Vec::new();
    }
    low.match_indices(&wanted).map(|own| own.0..own.0 + own.1.len()).collect()
}

#[derive(Default)]
pub struct Texts {
    rich: RefCell<Option<Rich>>,
    /// Which one it is: the file, and what of it.
    of: RefCell<Option<(String, What)>>,
    shown: RefCell<Option<Shown>>,
    found: RefCell<Vec<[i32; 2]>>,
    /// Which of them is marked.
    at: Cell<usize>,
    /// The link under the mouse: its letters, and the file that it leads to.
    link: RefCell<Option<([i32; 2], String)>>,
    pressed: Cell<Option<(i32, i32)>>,
    /// The files that it needs, as a table; and whether the text is seen instead of it.
    pub table: Used,
    pub is_report: Cell<bool>,
}

impl Texts {
    pub fn forgets(&self) {
        self.of.take();
        self.shown.take();
        self.found.take();
        self.link.take();
        self.pressed.take();
        self.is_report.set(false);
        self.table.takes(Vec::new(), 0);
    }

    pub fn make(&self, owner: Pointer) -> Result<(), String> {
        self.rich.replace(Some(Rich::make(owner)?));
        Ok(())
    }

    pub fn window(&self) -> Pointer {
        self.rich.borrow().as_ref().map_or(std::ptr::null_mut(), Rich::window)
    }

    /// Ask for that text, unless it is there.
    pub fn follows(
        &self,
        shelf: Arc<Shelf>,
        file: &str,
        (what, region): (What, Option<String>),
        asks: &Sender<Asked>,
    ) {
        let own = Some((file.to_owned(), what));
        if *self.of.borrow() != own {
            self.of.replace(own);
            self.shown.take();
            self.found.take();
            self.link.take();
            let _ = asks.send((shelf, file.into(), what, region)); // its thread lives as long as this
        }
    }

    pub fn hears(&self, file: String, what: What, mut own: Read, look: (&Theme, &Letters)) {
        if *self.of.borrow() == Some((file, what)) {
            self.table.takes(std::mem::take(&mut own.files), what.column().unwrap_or(0));
            self.shown.replace(Some(Shown::new(own)));
            self.paints(look);
        }
    }

    /// Write it again: another text, other colours or larger letters.
    pub fn paints(&self, (theme, letters): (&Theme, &Letters)) {
        if let (Some(rich), Some(own)) = (&*self.rich.borrow(), &*self.shown.borrow()) {
            self.link.take();
            rich.set(&own.text, &own.spans, theme, letters);
        }
    }

    /// The table is seen, not a text.
    pub fn is_table(&self) -> bool {
        let is_list = self.of.borrow().as_ref().is_some_and(|own| own.1.column().is_some());
        // Why it was not read is a text: an empty table would say "Nothing found".
        let is_unread =
            self.shown.borrow().as_ref().is_some_and(|own| own.text.starts_with(UNREAD));
        is_list && !self.is_report.get() && !is_unread
    }

    pub fn is_there(&self) -> bool {
        self.shown.borrow().is_some()
    }

    pub fn text(&self) -> String {
        self.shown.borrow().as_ref().map_or(String::new(), |own| own.text.clone())
    }

    /// So wide are the numbers of the lines.
    pub fn numbers(&self, letters: &Letters) -> i32 {
        if self.of.borrow().as_ref().is_some_and(|own| own.1.column().is_some()) {
            return 0;
        }
        let many = self.shown.borrow().as_ref().map_or(1, |own| own.lines.len());
        letters.wide("0", Font::Fixed) * many.to_string().len().max(3) as i32 + 12
    }

    /// "12.0 KiB   |   345 lines"
    pub fn about(&self) -> String {
        let shown = self.shown.borrow();
        let Some(own) = shown.as_ref() else { return String::new() };
        let many = own.lines.len();
        // Of a text that is cut: "First n lines", as the Python window says at the right.
        let lines = if own.text.ends_with(CUT) {
            format!("First {} lines", thousands(many))
        } else {
            format!("{} line{}", thousands(many), if many == 1 { "" } else { "s" })
        };
        if own.about.is_empty() { lines } else { format!("{}   |   {lines}", own.about) }
    }

    /// What stands beside the search of the table: of a kit also whose it is.
    pub fn summary(&self) -> String {
        let is_kit = matches!(*self.of.borrow(), Some((_, What::Kit)));
        let shown = self.shown.borrow();
        match shown.as_ref().filter(|_| is_kit) {
            Some(own) => format!("{} · {}", own.about, self.table.summary()),
            None => self.table.summary(),
        }
    }

    /// The numbers of the lines that are seen, left of the text in *place*.
    pub fn draw(&self, on: &Brush, place: Rect) {
        let (rich, shown) = (self.rich.borrow(), self.shown.borrow());
        let (Some(rich), Some(own)) = (rich.as_ref(), shown.as_ref()) else { return };
        let wide = self.numbers(on.letters);
        if wide == 0 {
            return;
        }
        let color = blend(on.theme.text, on.theme.field, 0.5);
        let first = own.line_of(rich.letter_at(2, 2));
        let high = on.letters.line_of(Font::Fixed);
        for (number, line) in own.lines.iter().enumerate().skip(first) {
            let top = place.top + rich.place_of(line.1).y;
            if top >= place.bottom {
                break;
            }
            let (left, right) = (place.left - wide, place.left - 6);
            let row = Rect { left, top, right, bottom: top + high };
            if top >= place.top && row.bottom <= place.bottom {
                on.text(&(number + 1).to_string(), row, Font::Fixed, color, Side::Right);
            }
        }
    }

    /// Look for *wanted* in it and mark every place.
    pub fn finds(&self, wanted: &str, theme: &Theme) {
        let (rich, shown) = (self.rich.borrow(), self.shown.borrow());
        let (Some(rich), Some(own)) = (rich.as_ref(), shown.as_ref()) else { return };
        let letters = |range: Range<usize>| {
            let from = own.letter(range.start);
            [from, from + long(&own.text[range])]
        };
        let found: Vec<_> = places(&own.text, wanted).into_iter().map(letters).collect();
        rich.marks(&found[..found.len().min(MARKED)], theme.near);
        if let Some(&first) = found.first() {
            rich.selects(first);
        }
        self.found.replace(found);
        self.at.set(0);
    }

    pub fn steps(&self, is_next: bool) {
        let (rich, found) = (self.rich.borrow(), self.found.borrow());
        if let Some(rich) = rich.as_ref().filter(|_| !found.is_empty()) {
            let by = if is_next { 1 } else { found.len() - 1 };
            self.at.set((self.at.get() + by) % found.len());
            rich.selects(found[self.at.get()]);
        }
    }

    /// "3 of 120"; *wanted*: what stands in the field.
    pub fn count(&self, wanted: &str) -> String {
        let many = self.found.borrow().len();
        match (many, wanted.is_empty()) {
            (_, true) => String::new(),
            (0, false) => {
                let is_cut = |own: &Shown| own.text.ends_with(CUT);
                let is_cut = self.shown.borrow().as_ref().is_some_and(is_cut);
                if is_cut { "Not in the part shown" } else { "Not found" }.into()
            }
            _ => format!("{} of {}", thousands(self.at.get() + 1), thousands(many)),
        }
    }

    /// What is marked.
    pub fn marked(&self) -> String {
        let (rich, shown) = (self.rich.borrow(), self.shown.borrow());
        let (Some(rich), Some(own)) = (rich.as_ref(), shown.as_ref()) else {
            return String::new();
        };
        let [from, to] = rich.selected();
        let all = own.text.encode_utf16().skip(from.max(0) as usize);
        String::from_utf16_lossy(&all.take((to - from).max(0) as usize).collect::<Vec<_>>())
    }

    /// The mouse went there: the link under it gets its line. Whether there is one.
    pub fn nears(&self, x: i32, y: i32, game: &Game) -> bool {
        let (rich, shown) = (self.rich.borrow(), self.shown.borrow());
        let (Some(rich), Some(own)) = (rich.as_ref(), shown.as_ref()) else { return false };
        let letter = rich.letter_at(x, y);
        let known = self.link.borrow().as_ref().is_some_and(|own| {
            let [from, to] = own.0;
            (from..to).contains(&letter)
        });
        // Beside the end of a line the nearest letter is not under the mouse.
        let (at, next) = (rich.place_of(letter), rich.place_of(letter + 1));
        let is_over = x >= at.x - 2 && (next.y != at.y || x <= next.x + 2);
        if known && is_over {
            return true;
        }
        let inside = self.of.borrow().as_ref().map(|own| own.0.clone()).unwrap_or_default();
        let link = own.named(letter).filter(|_| is_over).and_then(|(range, name)| {
            let file = game.pick(&resolved(&inside, name))?;
            (file != inside).then_some((range, file))
        });
        let before = self.link.replace(link.clone());
        if before != link {
            before.into_iter().for_each(|own| rich.underlines(own.0, false));
            link.iter().for_each(|own| rich.underlines(own.0, true));
        }
        link.is_some()
    }

    pub fn link(&self) -> Option<String> {
        self.link.borrow().as_ref().map(|own| own.1.clone())
    }

    pub fn presses(&self, x: i32, y: i32) {
        self.pressed.set(Some((x, y)));
    }

    /// The button is up there: the file that was clicked.
    pub fn releases(&self, x: i32, y: i32) -> Option<String> {
        let (from, to) = self.pressed.take()?;
        ((x - from).abs() + (y - to).abs() <= CLICK).then(|| self.link()).flatten()
    }

    /// Draw the numbers of the lines again.
    pub fn redraws(&self, owner: Pointer, place: Rect, letters: &Letters) {
        let beside = Rect { left: place.left - self.numbers(letters), right: place.left, ..place };
        draws_anew(owner, (beside.left < beside.right).then_some(&beside), false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(line: &str, part: &str) -> Option<String> {
        named_at(line, line.find(part).unwrap()).map(|own| line[own].into())
    }

    #[test]
    fn names_of_files_are_found_under_the_mouse() {
        let line = "<FileName>data/a b/wall.rdm</FileName>";
        assert_eq!(named(line, "wall").as_deref(), Some("data/a b/wall.rdm"));
        assert_eq!(named(line, "FileName"), None);
        assert_eq!(named("[model] data/a/x.rdm", "x.rdm").as_deref(), Some("data/a/x.rdm"));
        assert_eq!(named("<a> x_diff.psd </a>", "diff").as_deref(), Some("x_diff.psd"));
        assert_eq!(named("<a>0.25</a>", "25"), None);
    }

    #[test]
    fn letters_are_counted_as_windows_counts_them() {
        let own = Shown::new(Read {
            text: "ä😀\ndata/x.cfg".into(),
            spans: Vec::new(),
            about: String::new(),
            files: Vec::new(),
        });
        assert_eq!(own.lines, [(0, 0), (7, 4)]);
        assert_eq!((own.letter(7), own.letter(12)), (4, 9));
        assert_eq!(own.named(6), Some(([4, 14], "data/x.cfg")));
        assert_eq!((own.line_of(3), own.line_of(4)), (0, 1));
    }

    #[test]
    fn small_and_large_letters_are_alike() {
        assert_eq!(places("Wall wall WALL", "wall"), [0..4, 5..9, 10..14]);
        assert!(places("a", "").is_empty());
    }
}
