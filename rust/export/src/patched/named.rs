//! What the patches did with the files that have a word in their name: patch by patch, the oldest first, as lines for
//! the terminal and as one page that holds everything.
//!
//! The same lines changed in many files are said once. What a kind is (by the ending of a name) is OURS.
use std::fmt::Write;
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

/// "3 text, 2 models".
fn kinds<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let mut counts = ["text", "pictures", "models", "sounds", "other"].map(|own| (own, 0u64));
    for name in names {
        let own = kind(name);
        counts.iter_mut().filter(|one| one.0 == own).for_each(|one| one.1 += 1);
    }
    let counts = counts.iter().filter(|own| own.1 > 0);
    counts.map(|own| format!("{} {}", thousands(own.1), own.0)).collect::<Vec<_>>().join(", ")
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
    Text(Vec<String>),
    Not(&'static str),
}

fn compared(old: &[u8], new: &[u8]) -> Is {
    match () {
        () if old == new => Is::Same,
        () if !is_text(old) || !is_text(new) => Is::Not(""),
        () if old.len().max(new.len()) as u64 > LARGEST => Is::Not("text, too large for its lines"),
        () => match changed(old, new) {
            own if own.is_empty() => Is::Not("only blanks or the ends of lines"),
            own => Is::Text(own),
        },
    }
}

fn joins(groups: &mut Vec<Group>, name: String, lines: Vec<String>) {
    match groups.iter_mut().find(|own| own.lines == lines) {
        Some(own) => own.files.push(name),
        None => groups.push(Group { files: vec![name], lines }),
    }
}

/// *patch*: only the archives with that in their name.
pub fn named(
    game: &Game,
    (word, patch): (&str, Option<&str>),
    stop: &AtomicBool,
) -> Result<Named, String> {
    let word = word.trim().replace('\\', "/").to_lowercase();
    if word.is_empty() {
        return Err("a word is missing".into());
    }
    let all = changes::changes(game, 0)?;
    let read =
        |own: &Replaced| Ok((version(game, &all, own.before)?, version(game, &all, own.now)?));
    Ok(Named { settings: settings(game), ..of(&all, (&word, patch), read, stop) })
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
             FOUND here. An older copy of that file would be needed."
        ),
        _ => format!(
            "The rules of the game (who may stand where, costs, ranges) stand in {name}, not in these files. \
             {} versions of it are in the archives: {}. They are not compared here yet.",
            all.len(),
            all.join(", ")
        ),
    }
}

fn of(
    all: &Changes,
    (word, patch): (&str, Option<&str>),
    read: impl Fn(&Replaced) -> Result<(Vec<u8>, Vec<u8>), String>,
    stop: &AtomicBool,
) -> Named {
    let has = |own: &str| own.to_lowercase().replace('\\', "/").contains(word);
    let patch = patch.map(str::to_lowercase);
    let mut names = std::collections::HashSet::new();
    let (mut replaced, mut texts, mut never) = (names.clone(), names.clone(), names.clone());
    let mut own = Named { word: word.into(), ..Named::default() };
    for step in &all.steps {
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
        for file in step.replaced.iter().filter(|own| has(&own.name)) {
            if stop.load(Ordering::Relaxed) {
                own.is_stopped = true;
                break;
            }
            found.replaced += 1;
            let key = file.name.to_lowercase();
            replaced.insert(key.clone());
            let (old, new) = match read(file) {
                Ok(own) => own,
                Err(why) => {
                    own.problems.push(format!("{} in {}: {why}", file.name, step.name));
                    continue;
                }
            };
            if is_text(&old) && is_text(&new) {
                texts.insert(key);
            }
            let name = file.name.clone();
            match compared(&old, &new) {
                Is::Same => found.same.push(name),
                Is::Text(lines) => joins(&mut found.groups, name, lines),
                Is::Not(why) => found.others.push(Other { name, sizes: [file.old, file.new], why }),
            }
        }
        found.groups.sort_by_key(|own| std::cmp::Reverse((own.files.len(), own.lines.len())));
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
    fn head(&self) -> String {
        let made = if self.made == 0 { "date not said".into() } else { day(self.made) };
        let names = self.groups.iter().flat_map(|own| &own.files).chain(&self.same);
        let names = names.chain(self.others.iter().map(|own| &own.name)).map(String::as_str);
        let mut said = format!("{}   made {made}   {} replaced", self.archive, many(self.replaced));
        if self.replaced > 0 {
            let _ = write!(said, " ({})", kinds(names));
        }
        for (all, what) in [(&self.added, "added"), (&self.gone, "taken away")] {
            if !all.is_empty() {
                let of = kinds(all.iter().map(String::as_str));
                let _ = write!(said, ", {} {what} ({of})", many(all.len()));
            }
        }
        said
    }
}

fn other(own: &Other) -> String {
    let [old, new] = own.sizes.map(size);
    let why = if own.why.is_empty() { String::new() } else { format!("   ({})", own.why) };
    format!("{old} -> {new}   {}{why}", own.name)
}

impl Named {
    pub fn head(&self) -> String {
        let mut said = format!(
            "{} files have \"{}\" in their name; a later archive replaced {} of them, {} are text",
            many(self.names),
            self.word,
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

    fn told() -> Named {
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
        of(&all, ("aqueduct", None), read, &AtomicBool::new(false))
    }

    #[test]
    fn the_same_change_is_said_once() {
        let own = told();
        assert_eq!((own.names, own.replaced, own.texts, own.never), (4, 3, 2, 1));
        let [patch] = &own.patches[..] else { panic!("{own:?}") };
        let lines = vec!["- <b>1</b>".to_string(), "+ <b>2<</b>".into()];
        let both = vec!["a/Aqueduct_1.cfg".to_string(), "a/aqueduct_2.cfg".into()];
        assert_eq!(patch.groups, [Group { files: both, lines }]);
        assert_eq!((patch.others.len(), patch.added.len(), patch.gone.len()), (1, 1, 1));
        let head = "patch_1.rda   made 1970-01-02   3 replaced (2 text, 1 pictures), \
                    1 added (1 text), 1 taken away (1 sounds)";
        assert!(own.lines().contains(&head.to_string()), "{:?}", own.lines());
    }

    #[test]
    fn the_page_says_all_of_it() {
        let page = told().page("Anno 117", "2026-12-31 22:00");
        for what in ["a/aqueduct.dds", "a/aqueduct_3.ifo", "a/old_aqueduct.wem", "+ &lt;b&gt;2&lt;"]
        {
            assert!(page.contains(what), "{what}");
        }
        assert!(!page.contains("<?") && !page.contains("house.cfg"));
    }

    #[test]
    fn a_file_is_the_same_a_text_or_not() {
        assert!(matches!(compared(b"a", b"a"), Is::Same));
        assert!(matches!(compared(b"a\r\n", b"a\n"), Is::Not(own) if own.contains("blanks")));
        assert!(matches!(compared(b"\0", b"a"), Is::Not("")));
    }
}
