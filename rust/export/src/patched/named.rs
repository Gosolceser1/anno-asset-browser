//! What the patches did with the files that have a word in their name: patch by patch, the oldest first, as lines for
//! the terminal and as one page that holds everything.
//!
//! The same lines changed in many files are said once. What a kind is (by the ending of a name) is OURS.
use std::collections::{HashMap, HashSet};
use std::fmt::Write;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicBool, Ordering};

use anno_files::catalogue::sources;
use anno_files::game::Game;
use anno_files::inspect::changes::{self, Changes, Replaced, version};
use anno_files::inspect::layers;
use anno_files::inspect::unified::{lines, unified};

use super::ending;
use super::texts::{LARGEST, TEXTS, is_text};
use super::words::{day, filled, plain, size, thousands};

/// So many changed lines of a group are shown in the terminal; the page has them all.
const SHOWN: usize = 24;
/// Of all files together so many of a change are kept (OURS): the page has to open in a browser.
const KEPT: usize = 60;
/// Of these the terminal names the first.
const FIRST: usize = 5;
const NO_TEXT: &str = "holds data that is no text";
const TOO_LARGE: &str = "text, too large for its lines";
const PICTURES: [&str; 6] = ["dds", "png", "psd", "jpg", "tga", "bmp"];
const MODELS: [&str; 2] = ["rdm", "glb"];
const SOUNDS: [&str; 3] = ["wem", "bnk", "ogg"];
/// Texts by what both games ship, beside `TEXTS`.
const XML: [&str; 4] = ["ifo", "fc", "prp", "cf7"];

/// The same change in one file or more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub files: Vec<String>,
    /// What went, with `-`, and what came, with `+`, without the blanks around it.
    pub lines: Vec<String>,
    /// So many more changed lines there are.
    pub left: usize,
}

/// A replaced file whose lines are not told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Other {
    pub name: String,
    pub sizes: [u64; 2],
    pub why: &'static str,
}

/// What one patch did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Patch {
    pub archive: String,
    /// When the newest file in it was made, in seconds since 1970; 0: not said.
    pub made: u64,
    pub replaced: usize,
    /// Of these by kind, as `KINDS`: a text is what reads as one, and the rest goes by the endings.
    pub kinds: [u64; 5],
    /// Stored anew with the same bytes.
    pub same: Vec<String>,
    /// The texts, the change that most files have first.
    pub groups: Vec<Group>,
    pub others: Vec<Other>,
    pub added: Vec<String>,
    pub gone: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Named {
    pub word: String,
    /// Names that have the word, and how many of them a later archive replaced.
    pub names: usize,
    pub replaced: usize,
    /// Of these the ones that are text.
    pub texts: usize,
    /// Names that the archives only take away: no archive here ever had the file.
    pub never: usize,
    /// What can be said of the game's settings.
    pub settings: String,
    pub patches: Vec<Patch>,
    /// What could not be read.
    pub problems: Vec<String>,
    pub is_stopped: bool,
}

fn kind(name: &str) -> &'static str {
    let own = ending(name);
    let is = |all: &[&str]| all.contains(&&*own);
    match () {
        () if is(&TEXTS) || is(&XML) => "text",
        () if is(&PICTURES) => "pictures",
        () if is(&MODELS) => "models",
        () if is(&SOUNDS) => "sounds",
        () => "other",
    }
}

const KINDS: [&str; 5] = ["text", "pictures", "models", "sounds", "other"];

fn place(kind: &str) -> usize {
    KINDS.iter().position(|own| *own == kind).unwrap_or(KINDS.len() - 1)
}

/// "3 text, 2 models".
fn kinds<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let mut counts = [0; 5];
    names.for_each(|own| counts[place(kind(own))] += 1);
    counted(counts)
}

fn counted(own: [u64; 5]) -> String {
    let all = own.into_iter().zip(KINDS).filter(|own| own.0 > 0);
    all.map(|own| format!("{} {}", thousands(own.0), own.1)).collect::<Vec<_>>().join(", ")
}

/// What changed from one text to the other. The blanks around a line and the ends of lines are no change.
fn changed(old: &[u8], new: &[u8]) -> Vec<String> {
    let (old, new) = (String::from_utf8_lossy(old), String::from_utf8_lossy(new));
    let [old, new] = [&old, &new].map(|own| {
        let all = lines(own).into_iter().map(str::trim);
        all.filter(|own| !own.is_empty()).collect::<Vec<_>>()
    });
    let all = unified(&old, &new, ["", ""], 0);
    let all = all.iter().skip(2).filter(|own| own.starts_with(['+', '-']));
    all.map(|own| format!("{} {}", &own[..1], own[1..].trim_end())).collect()
}

enum Is {
    Same,
    /// The sum of its lines, those that are kept and how many more there are.
    Text(u64, Vec<String>, usize),
    Not(&'static str),
}

/// *most*: so many lines are kept.
fn compared(old: &[u8], new: &[u8], most: usize) -> Is {
    match () {
        () if old == new => Is::Same,
        () if !is_text(old) || !is_text(new) => Is::Not(""),
        () if old.len().max(new.len()) as u64 > LARGEST => Is::Not(TOO_LARGE),
        () => match changed(old, new) {
            own if own.is_empty() => Is::Not("only blanks or the ends of lines"),
            mut own => {
                let (sum, left) = (sum(&own), own.len().saturating_sub(most));
                own.truncate(most);
                Is::Text(sum, own, left)
            }
        },
    }
}

/// The sum of all lines tells two changes apart, also where not all are kept.
fn sum(lines: &[String]) -> u64 {
    let mut own = std::hash::DefaultHasher::new();
    lines.hash(&mut own);
    own.finish()
}

/// What became of one replaced file; None: stopped before it.
struct Looked {
    is: Result<Is, String>,
    is_text: bool,
}

/// What needs no reading is not read: another size of what is no text is another content.
fn looked(
    file: &Replaced,
    most: usize,
    read: &impl Fn(&Replaced) -> Result<(Vec<u8>, Vec<u8>), String>,
) -> Looked {
    let kind = kind(&file.name);
    let is_other = file.old != file.new;
    if is_other && ["pictures", "models", "sounds"].contains(&kind) {
        return Looked { is: Ok(Is::Not("")), is_text: false };
    }
    if is_other && file.old.max(file.new) > LARGEST {
        let is_text = kind == "text";
        return Looked { is: Ok(Is::Not(if is_text { TOO_LARGE } else { "" })), is_text };
    }
    match read(file) {
        Ok((old, new)) => {
            let is = match compared(&old, &new, most) {
                Is::Not("") if kind == "text" => Is::Not(NO_TEXT),
                own => own,
            };
            Looked { is_text: is_text(&old) && is_text(&new), is: Ok(is) }
        }
        Err(why) => Looked { is: Err(why), is_text: false },
    }
}

/// *word*: only files with that in their name, and None all; *patch*: only the archives with that in their name.
/// *goes*: how many of how many archives are through.
pub fn named(
    game: &Game,
    (word, patch): (Option<&str>, Option<&str>),
    stop: &AtomicBool,
    goes: impl Fn(usize, usize),
) -> Result<Named, String> {
    let word = word.unwrap_or_default().trim().replace('\\', "/").to_lowercase();
    let all = changes::changes(game, 0)?;
    let read =
        |own: &Replaced| Ok((version(game, &all, own.before)?, version(game, &all, own.now)?));
    Ok(Named { settings: settings(game), ..of(&all, (&word, patch), read, stop, goes) })
}

/// The rules of the game stand in one file; whether its versions can be compared.
fn settings(game: &Game) -> String {
    let name = sources(game.which).assets;
    let Some((name, all)) = layers(game, name) else {
        return format!("The settings of the game ({name}): NOT FOUND in the archives");
    };
    let all: Vec<String> = all
        .iter()
        .filter_map(|own| Some(format!("{} ({})", own.archive, day(own.entry?.3))))
        .collect();
    match &all[..] {
        [one] => format!(
            "The rules of the game (who may stand where, costs, ranges) stand in {name}, not in these files. \
             Every update writes it anew and there is one version only, in {one}: what it said before is NOT \
             FOUND here. With an older copy of that file, \
             `--ask settings-changes <game folder> <its folder>` tells what changed."
        ),
        _ => format!(
            "The rules of the game (who may stand where, costs, ranges) stand in {name}, not in these files. \
             {} versions of it are in the archives: {}. `--ask settings-changes <game folder> \
             <older archive>..<newer archive>` compares two of them value by value.",
            all.len(),
            all.join(", ")
        ),
    }
}

fn of(
    all: &Changes,
    (word, patch): (&str, Option<&str>),
    read: impl Fn(&Replaced) -> Result<(Vec<u8>, Vec<u8>), String> + Sync,
    stop: &AtomicBool,
    goes: impl Fn(usize, usize),
) -> Named {
    let has = |own: &str| own.to_lowercase().replace('\\', "/").contains(word);
    let patch = patch.map(str::to_lowercase);
    let most = if word.is_empty() { KEPT } else { usize::MAX };
    let mut names = HashSet::new();
    let (mut replaced, mut texts, mut never) = (names.clone(), names.clone(), names.clone());
    let mut own = Named { word: word.into(), ..Named::default() };
    for (at, step) in all.steps.iter().enumerate() {
        goes(at, all.steps.len());
        let added: Vec<String> = step.added.iter().filter(|own| has(own)).cloned().collect();
        names.extend(added.iter().map(|own| own.to_lowercase()));
        never.extend(step.never.iter().filter(|own| has(own)).map(|own| own.to_lowercase()));
        let is_patch = !step.replaced.is_empty() || !step.gone.is_empty();
        let is_asked = patch.as_ref().is_none_or(|own| step.name.to_lowercase().contains(own));
        if !is_patch || !is_asked {
            continue;
        }
        let gone = step.gone.iter().filter(|own| has(&own.0)).map(|own| own.0.clone()).collect();
        let mut found =
            Patch { archive: step.name.clone(), made: step.made, added, gone, ..Patch::default() };
        let files: Vec<&Replaced> = step.replaced.iter().filter(|own| has(&own.name)).collect();
        let done = changes::each(&files, |file| {
            (!stop.load(Ordering::Relaxed)).then(|| looked(file, most, &read))
        });
        let mut places: HashMap<u64, usize> = HashMap::new();
        for (file, done) in files.into_iter().zip(done) {
            let Some(done) = done else {
                own.is_stopped = true;
                return own;
            };
            found.replaced += 1;
            let kind = match kind(&file.name) {
                _ if done.is_text => "text",
                "text" => "other", // it is called so and does not read as one
                own => own,
            };
            found.kinds[place(kind)] += 1;
            let key = file.name.to_lowercase();
            if done.is_text {
                texts.insert(key.clone());
            }
            replaced.insert(key);
            let name = file.name.clone();
            match done.is {
                Ok(Is::Same) => found.same.push(name),
                Ok(Is::Text(sum, lines, left)) => match places.get(&sum) {
                    Some(&at) => found.groups[at].files.push(name),
                    None => {
                        places.insert(sum, found.groups.len());
                        found.groups.push(Group { files: vec![name], lines, left });
                    }
                },
                Ok(Is::Not(why)) => {
                    found.others.push(Other { name, sizes: [file.old, file.new], why });
                }
                Err(why) => own.problems.push(format!("{name} in {}: {why}", step.name)),
            }
        }
        found.groups.sort_by_key(|own| {
            let (files, lines) = (own.files.len(), own.lines.len() + own.left);
            // By name: what most files have; of all: what changed most.
            std::cmp::Reverse(if word.is_empty() { (lines, files) } else { (files, lines) })
        });
        if found.replaced + found.added.len() + found.gone.len() > 0 {
            own.patches.push(found);
        }
    }
    (own.names, own.replaced, own.texts) = (names.len(), replaced.len(), texts.len());
    own.never = never.difference(&names).count();
    own
}

fn many(own: usize) -> String {
    thousands(own as u64)
}

fn files(own: usize) -> String {
    format!("{} file{}", many(own), if own == 1 { "" } else { "s" })
}

impl Patch {
    pub fn head(&self) -> String {
        let made = if self.made == 0 { "date not said".into() } else { day(self.made) };
        let mut said = format!("{}   made {made}   {} replaced", self.archive, many(self.replaced));
        if self.replaced > 0 {
            let _ = write!(said, " ({})", counted(self.kinds));
        }
        for (all, what) in [(&self.added, "added"), (&self.gone, "taken away")] {
            if !all.is_empty() {
                let of = kinds(all.iter().map(String::as_str));
                let _ = write!(said, ", {} {what} ({of})", many(all.len()));
            }
        }
        said
    }

    /// For the terminal, where all files together have no room.
    fn most_changed(&self) -> Vec<String> {
        let texts: usize = self.groups.iter().map(|own| own.files.len()).sum();
        let mut all = vec![format!(
            "  {} texts changed in {} different ways, {} files stored anew with the same bytes",
            many(texts),
            many(self.groups.len()),
            many(self.same.len())
        )];
        all.extend(self.groups.iter().take(FIRST).map(|own| {
            let more = own.files.len() - 1;
            let more = if more > 0 { format!(" and {} more", many(more)) } else { String::new() };
            format!("    {} lines   {}{more}", many(own.lines.len() + own.left), own.files[0])
        }));
        all
    }
}

pub fn other(own: &Other) -> String {
    let [old, new] = own.sizes.map(size);
    let why = if own.why.is_empty() { String::new() } else { format!("   ({})", own.why) };
    format!("{old} -> {new}   {}{why}", own.name)
}

impl Named {
    pub fn head(&self) -> String {
        let which = match &*self.word {
            "" => "the game ever had".into(),
            word => format!("have \"{word}\" in their name"),
        };
        let mut said = format!(
            "{} files {which}; a later archive replaced {} of them, {} are text",
            many(self.names),
            many(self.replaced),
            many(self.texts)
        );
        if self.never > 0 {
            let _ = write!(
                said,
                ". {} more names are only taken away: no archive here ever had the file",
                many(self.never)
            );
        }
        said
    }

    /// For the terminal and the page Output.
    pub fn lines(&self) -> Vec<String> {
        let mut all = vec![self.head()];
        for patch in &self.patches {
            all.extend([String::new(), patch.head()]);
            if self.word.is_empty() {
                all.extend(patch.most_changed());
                continue;
            }
            for own in &patch.groups {
                let same = if own.files.len() > 1 { ", each the same change" } else { "" };
                all.push(format!("  {}{same}:", files(own.files.len())));
                all.extend(own.files.iter().map(|own| format!("    {own}")));
                all.extend(own.lines.iter().take(SHOWN).map(|own| format!("      {own}")));
                if own.lines.len() > SHOWN {
                    let more = many(own.lines.len() - SHOWN);
                    all.push(format!("      … {more} more changed lines: the page has them"));
                }
            }
            let lists = [
                ("not told line by line", patch.others.iter().map(other).collect()),
                ("stored anew with the same bytes", patch.same.clone()),
                ("added", patch.added.clone()),
                ("taken away", patch.gone.clone()),
            ];
            for (what, names) in lists.into_iter().filter(|own| !own.1.is_empty()) {
                all.push(format!("  {}, {what}:", files(names.len())));
                all.extend(names.iter().map(|own| format!("    {own}")));
            }
        }
        if self.patches.is_empty() {
            all.push("No patch replaced, added or took away one of them".into());
        }
        all.extend(self.problems.iter().map(|own| format!("  could not be read: {own}")));
        all.extend([String::new(), self.settings.clone()]);
        all
    }

    /// One page that holds everything. *game* and *generated*: its name and the time, as they stand on it.
    pub fn page(&self, game: &str, generated: &str) -> String {
        let mut blocks = String::new();
        let list = |names: &[String]| {
            let all = names.iter().map(|own| format!("<li>{}</li>", plain(own)));
            format!("<ul>{}</ul>", all.collect::<String>())
        };
        for patch in &self.patches {
            let _ = write!(blocks, "<section><h2>{}</h2>", plain(&patch.head()));
            for own in &patch.groups {
                let (head, rest) = (plain(&own.files[0]), own.files.len() - 1);
                let more = if rest > 0 { format!(" and {rest} more") } else { String::new() };
                let _ = write!(
                    blocks,
                    "<details open><summary>{head}{more} <span class='meta'>{} changed lines</span>\
                     </summary>",
                    many(own.lines.len())
                );
                if rest > 0 {
                    let _ = write!(
                        blocks,
                        "<details><summary class='meta'>The same change in these {} files</summary>{}</details>",
                        many(own.files.len()),
                        list(&own.files)
                    );
                }
                blocks += "<pre>";
                for line in &own.lines {
                    let kind = if line.starts_with('+') { "add" } else { "del" };
                    let _ = write!(blocks, "<span class='{kind}'>{}</span>", plain(line));
                }
                blocks += "</pre></details>";
            }
            let lists = [
                ("not told line by line", patch.others.iter().map(other).collect()),
                ("stored anew with the same bytes", patch.same.clone()),
                ("added", patch.added.clone()),
                ("taken away", patch.gone.clone()),
            ];
            for (what, names) in lists.into_iter().filter(|own| !own.1.is_empty()) {
                let head = files(names.len());
                let _ = write!(
                    blocks,
                    "<details><summary>{head}, {what}</summary>{}</details>",
                    list(&names)
                );
            }
            blocks += "</section>";
        }
        if self.patches.is_empty() {
            blocks += "<p>No patch replaced, added or took away one of them.</p>";
        }
        for own in &self.problems {
            let _ = write!(blocks, "<p>Could not be read: {}</p>", plain(own));
        }
        let values = [
            ("game", plain(game)),
            ("word", plain(&self.word)),
            ("head", plain(&self.head())),
            ("generated", plain(generated)),
            ("settings", plain(&self.settings)),
            ("blocks", blocks),
        ];
        let values: Vec<(&str, &str)> = values.iter().map(|own| (own.0, &*own.1)).collect();
        filled(include_str!("named.html"), &values)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_files::inspect::changes::Step;

    fn replaced(name: &str, at: usize) -> Replaced {
        Replaced { name: name.into(), before: (0, at), now: (1, at), old: 9, new: 9 }
    }

    fn told(word: &str) -> Named {
        let first = Step {
            name: "data0.rda".into(),
            added: ["a/Aqueduct_1.cfg", "a/aqueduct_2.cfg", "a/aqueduct.dds", "a/house.cfg"]
                .map(String::from)
                .to_vec(),
            ..Step::default()
        };
        let patch = Step {
            name: "patch_1.rda".into(),
            made: 86_400,
            replaced: vec![
                replaced("a/Aqueduct_1.cfg", 0),
                replaced("a/aqueduct_2.cfg", 1),
                replaced("a/aqueduct.dds", 2),
                replaced("a/house.cfg", 3),
            ],
            added: vec!["a/aqueduct_3.ifo".into()],
            gone: vec![("a/old_aqueduct.wem".into(), 4)],
            never: vec!["a/aqueduct_9.dds".into(), "a/house_9.dds".into()],
            ..Step::default()
        };
        let all = Changes { steps: vec![first, patch], ..Changes::default() };
        let read = |own: &Replaced| {
            Ok(match own.now.1 {
                2 => (vec![0, 1], vec![0, 2]),
                at => (format!("<a>{at}</a>\n<b>1</b>\n").into(), {
                    format!("<a>{at}</a>\n  <b>2<</b>\n").into()
                }),
            })
        };
        of(&all, (word, None), read, &AtomicBool::new(false), |_, _| ())
    }

    #[test]
    fn without_a_word_it_is_all_of_them() {
        let own = told("");
        assert_eq!((own.names, own.replaced, own.texts, own.never), (5, 4, 3, 2));
        assert!(own.head().starts_with("5 files the game ever had; a later archive replaced 4"));
        let lines = own.lines();
        assert!(lines.iter().any(|own| own.contains("in 1 different ways")), "{lines:?}");
    }

    #[test]
    fn the_same_change_is_said_once() {
        let own = told("aqueduct");
        assert_eq!((own.names, own.replaced, own.texts, own.never), (4, 3, 2, 1));
        let [patch] = &own.patches[..] else { panic!("{own:?}") };
        let lines = vec!["- <b>1</b>".to_string(), "+ <b>2<</b>".into()];
        let both = vec!["a/Aqueduct_1.cfg".to_string(), "a/aqueduct_2.cfg".into()];
        assert_eq!(patch.groups, [Group { files: both, lines, left: 0 }]);
        assert_eq!((patch.others.len(), patch.added.len(), patch.gone.len()), (1, 1, 1));
        let head = "patch_1.rda   made 1970-01-02   3 replaced (2 text, 1 pictures), \
                    1 added (1 text), 1 taken away (1 sounds)";
        assert!(own.lines().contains(&head.to_string()), "{:?}", own.lines());
    }

    #[test]
    fn the_page_says_all_of_it() {
        let page = told("aqueduct").page("Anno 117", "2026-12-31 22:00");
        for what in ["a/aqueduct.dds", "a/aqueduct_3.ifo", "a/old_aqueduct.wem", "+ &lt;b&gt;2&lt;"]
        {
            assert!(page.contains(what), "{what}");
        }
        assert!(!page.contains("<?") && !page.contains("house.cfg"));
    }

    #[test]
    fn a_file_is_the_same_a_text_or_not() {
        assert!(matches!(compared(b"a", b"a", 9), Is::Same));
        let long = |letter: &str| [vec![b'a'; 4095], letter.into()].concat();
        assert!(is_text(&long("ö")) && !is_text(&long("\u{0}")));
        assert!(!is_text(&[&long("")[..], &[0xff, b'a']].concat()));
        assert!(matches!(compared(b"a\r\n", b"a\n", 9), Is::Not(own) if own.contains("blanks")));
        assert!(matches!(compared(b"\0", b"a", 9), Is::Not("")));
    }
}
