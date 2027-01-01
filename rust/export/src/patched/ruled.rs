//! What changed in the settings of a game (assets.xml) between two versions, as lines and as a page, and the mod that
//! puts the old values back.
use std::collections::HashMap;
use std::path::Path;

use anno_files::game::Which;
use anno_files::inspect::settings::{Change, Changed, Settings, Who, mod_ops};
use anno_files::inspect::settings_lists::{List, Named};
use anno_files::json::Json;

use super::new_names::{place, renamed};
use super::words::{filled, plain, thousands};

/// So many assets, and letters of a value, are shown in the terminal; the page has them all.
const SHOWN: usize = 40;
const LETTERS: usize = 120;
/// So many entries of each other settings file, and changes of one, are shown in the terminal.
const FEW: usize = 8;
/// So many of the changes that several assets share stand on the page.
const OFTEN: usize = 40;
/// So many assets that changed in the same places and nowhere else are said together (OURS).
const TOGETHER: usize = 20;

fn has(own: &Who, word: &str) -> bool {
    own.guid.to_string() == word
        || own.name.to_lowercase().contains(word)
        || own.template.to_lowercase().contains(word)
}

/// Only the assets with *word* as their number, or in their name, their template or a changed path.
pub fn only(own: Settings, word: &str) -> Settings {
    let word = &*word.trim().to_lowercase();
    if word.is_empty() {
        return own;
    }
    let changed = |own: &Changed| {
        has(&own.who, word) || own.changes.iter().any(|own| own.path.to_lowercase().contains(word))
    };
    let is_named = |own: &Named| {
        own.name.to_lowercase().contains(word)
            || own.changes.iter().any(|own| {
                let texts = [Some(&own.path), own.old.as_ref(), own.new.as_ref()];
                texts.into_iter().flatten().any(|own| own.to_lowercase().contains(word))
            })
    };
    let list = |mut own: List| {
        [&mut own.added, &mut own.gone, &mut own.changed]
            .into_iter()
            .for_each(|all| all.retain(is_named));
        own
    };
    Settings {
        lists: own.lists.into_iter().map(list).collect(),
        added: own.added.into_iter().filter(|own| has(own, word)).collect(),
        gone: own.gone.into_iter().filter(|own| has(own, word)).collect(),
        changed: own.changed.into_iter().filter(changed).collect(),
        ..own
    }
}

/// *between*: the two versions, as they are called.
pub fn head(own: &Settings, between: &[String; 2]) -> String {
    let many = |own: usize| thousands(own as u64);
    let changes: usize = own.changed.iter().map(|own| own.changes.len()).sum();
    format!(
        "From {} ({} assets) to {} ({} assets): {} assets changed in {} places, {} added, {} taken away",
        between[0],
        many(own.assets[0]),
        between[1],
        many(own.assets[1]),
        many(own.changed.len()),
        many(changes),
        many(own.added.len()),
        many(own.gone.len())
    )
}

/// What is said of one of the other settings files.
fn head_of(own: &List) -> String {
    let many = |own: usize| thousands(own as u64);
    match &own.not {
        Some(why) => format!("{}: not compared: {why}", own.file),
        None => format!(
            "{} ({} entries, now {}): {} changed, {} added, {} taken away",
            own.file,
            many(own.counts[0]),
            many(own.counts[1]),
            many(own.changed.len()),
            many(own.added.len()),
            many(own.gone.len())
        ),
    }
}

fn line(own: &Change) -> String {
    format!("    {}: {} -> {}", own.path, short(own.old.as_ref()), short(own.new.as_ref()))
}

fn lines_of(own: &List) -> Vec<String> {
    let mut all = vec![String::new(), format!("  {}", head_of(own))];
    for own in own.changed.iter().take(FEW) {
        all.push(format!("   {}", own.name));
        all.extend(own.changes.iter().take(FEW).map(line));
    }
    for (what, own) in [("added", &own.added), ("taken away", &own.gone)] {
        if !own.is_empty() {
            let names: Vec<&str> = own.iter().take(SHOWN).map(|own| &*own.name).collect();
            all.push(format!("   {what}: {}", names.join(", ")));
        }
    }
    if own.changed.len() > FEW || own.added.len().max(own.gone.len()) > SHOWN {
        all.push("   … the page has them all".into());
    }
    all
}

/// The places of an asset that changed.
fn places(own: &Changed) -> String {
    let mut all: Vec<String> = Vec::new();
    for own in &own.changes {
        let place = place(&own.path);
        if !all.contains(&place) {
            all.push(place);
        }
    }
    all.join("  +  ")
}

/// Places that so many assets have in common, the most first; the others stand alone.
fn together(own: &[Changed]) -> Vec<(String, Vec<&Changed>)> {
    let mut all: HashMap<String, Vec<&Changed>> = HashMap::new();
    own.iter().for_each(|own| all.entry(places(own)).or_default().push(own));
    let mut all: Vec<_> = all.into_iter().filter(|own| own.1.len() >= TOGETHER).collect();
    all.sort_unstable_by(|one, other| {
        other.1.len().cmp(&one.1.len()).then_with(|| one.0.cmp(&other.0))
    });
    all
}

fn title(own: &Who) -> String {
    let name = if own.name.is_empty() { "without a name" } else { &own.name };
    let template = if own.template.is_empty() { "" } else { ", " };
    format!("{name} ({}{template}{})", own.guid, own.template)
}

fn short(own: Option<&String>) -> String {
    let Some(own) = own else { return "-".into() };
    let mut letters = own.chars();
    let first: String = letters.by_ref().take(LETTERS).collect();
    if letters.next().is_some() { first + "…" } else { first }
}

pub fn lines(own: &Settings, between: &[String; 2]) -> Vec<String> {
    let mut all = vec![head(own, between)];
    let same = together(&own.changed);
    for own in renamed(&own.changed) {
        all.push(format!("  {}", own.head()));
        let text = |own: &str| short(Some(&own.to_string()));
        all.extend(
            own.values
                .iter()
                .take(FEW)
                .map(|own| format!("    {} -> {} ({} assets)", text(own.0), text(own.1), own.2)),
        );
    }
    for (places, own) in &same {
        all.push(format!("  {} assets changed only in {places}", thousands(own.len() as u64)));
    }
    let is_alone = |own: &&Changed| !same.iter().any(|one| one.0 == places(own));
    for own in own.changed.iter().filter(is_alone).take(SHOWN) {
        all.extend([String::new(), format!("  {}", title(&own.who))]);
        all.extend(own.changes.iter().map(line));
    }
    for (what, own) in [("added", &own.added), ("taken away", &own.gone)] {
        if !own.is_empty() {
            all.extend([String::new(), format!("  {what}:")]);
            all.extend(own.iter().take(SHOWN).map(|own| format!("    {}", title(own))));
        }
    }
    if [own.changed.len(), own.added.len(), own.gone.len()].iter().any(|own| *own > SHOWN) {
        all.extend([
            String::new(),
            format!("  Only the first {SHOWN} of each: the page has them all"),
        ]);
    }
    own.lists.iter().for_each(|own| all.extend(lines_of(own)));
    all.extend(own.problems.iter().map(|own| format!("  could not be read: {own}")));
    all
}

/// The same value changed in the same way in several assets, the most first.
fn often(own: &Settings) -> Json {
    let mut counts: HashMap<(&str, &Option<String>, &Option<String>), usize> = HashMap::new();
    for own in own.changed.iter().flat_map(|own| &own.changes) {
        *counts.entry((&own.path, &own.old, &own.new)).or_default() += 1;
    }
    let mut all: Vec<_> = counts.into_iter().filter(|own| own.1 > 1).collect();
    all.sort_unstable_by(|one, other| other.1.cmp(&one.1).then_with(|| one.0.cmp(&other.0)));
    let text = |own: &Option<String>| {
        own.as_ref().map_or(Json::Nothing, |_| short(own.as_ref()).as_str().into())
    };
    let rows = all.into_iter().take(OFTEN);
    rows.map(|((path, old, new), count)| {
        Json::List(vec![path.into(), text(old), text(new), count.into()])
    })
    .collect()
}

fn data(own: &Settings) -> String {
    let named = |own: &Who| {
        vec![
            ("guid".to_string(), Json::from(own.guid as f64)),
            ("template".into(), own.template.as_str().into()),
            ("name".into(), own.name.as_str().into()),
        ]
    };
    let whos = |own: &[Who]| own.iter().map(|own| Json::Object(named(own))).collect::<Json>();
    let text = |own: &Option<String>| own.as_ref().map_or(Json::Nothing, |own| own.as_str().into());
    let same = together(&own.changed);
    let changed = own.changed.iter().map(|own| {
        let rows = own.changes.iter();
        let rows = rows
            .map(|own| Json::List(vec![own.path.as_str().into(), text(&own.old), text(&own.new)]));
        let mut all = named(&own.who);
        all.push(("rows".into(), rows.collect()));
        if let Some(at) = same.iter().position(|one| one.0 == places(own)) {
            all.push(("same".into(), at.into()));
        }
        Json::Object(all)
    });
    let entry = |own: &Named| {
        let rows = own.changes.iter();
        let rows = rows
            .map(|own| Json::List(vec![own.path.as_str().into(), text(&own.old), text(&own.new)]));
        Json::Object(vec![
            ("name".into(), own.name.as_str().into()),
            ("rows".into(), rows.collect()),
        ])
    };
    let lists = own.lists.iter().map(|own| {
        Json::Object(vec![
            ("head".into(), head_of(own).as_str().into()),
            ("changed".into(), own.changed.iter().map(entry).collect()),
            ("added".into(), own.added.iter().map(entry).collect()),
            ("gone".into(), own.gone.iter().map(entry).collect()),
        ])
    });
    let new_names = renamed(&own.changed).into_iter().map(|own| {
        let head = own.head();
        let values = own.values.iter();
        let values = values.map(|own| {
            Json::List(vec![own.2.to_string().as_str().into(), own.0.into(), own.1.into()])
        });
        Json::List(vec![head.as_str().into(), values.collect()])
    });
    let all = vec![
        ("lists".into(), lists.collect::<Json>()),
        ("renamed".into(), new_names.collect()),
        ("changed".into(), changed.collect::<Json>()),
        ("added".into(), whos(&own.added)),
        ("gone".into(), whos(&own.gone)),
        ("often".into(), often(own)),
        ("same".into(), same.iter().map(|own| own.0.as_str()).collect()),
    ];
    // Nothing in it may end the script that holds it.
    Json::Object(all).to_string().replace("</", "<\\/").replace("<!--", "<\\u0021--")
}

/// The data of the page alone, for the tools of others, with the two versions it is from.
pub fn file(own: &Settings, [from, to]: &[String; 2]) -> String {
    let [from, to] = [from, to].map(|own| Json::from(own.as_str()).to_string());
    format!("{{\"from\":{from},\"to\":{to},\"data\":{}}}\n", data(own))
}

pub fn page(own: &Settings, between: &[String; 2], title: &str, generated: &str) -> String {
    let problems = own.problems.iter();
    let problems: String =
        problems.map(|own| format!("<p>Could not be read: {}</p>", plain(own))).collect();
    let values = [
        ("title", plain(title)),
        ("head", plain(&head(own, between))),
        ("generated", plain(generated)),
        ("problems", problems),
        ("data", data(own)),
    ];
    let values: Vec<(&str, &str)> = values.iter().map(|own| (own.0, &*own.1)).collect();
    filled(include_str!("ruled.html"), &values)
}

/// A name as Anno 117 takes it for a `ModID`: small letters, digits and single dashes, a letter
/// first and no dash at the end. Its check, 0x14045e600, goes through the name letter by letter and
/// takes a digit only when something stands before it (0x14045e6b1); otherwise the mod is left out:
/// docs/anno117/engine/runtime/ANNO117-07-EXECUTABLE.md.
fn mod_id(name: &str) -> String {
    let all = name.to_ascii_lowercase();
    let all = all.split(|own: char| !own.is_ascii_alphanumeric()).filter(|own| !own.is_empty());
    let own = all.collect::<Vec<_>>().join("-");
    match own.chars().next() {
        Some(first) if first.is_ascii_alphabetic() => own,
        Some(_) => format!("takes-back-{own}"),
        None => "takes-back".into(),
    }
}

/// Write the mod into the *folder*, which must not be there yet. *assets*: where the game has its assets.xml. What the
/// mod loader of each game asks of a modinfo.json: `Anno` 7 or 8, and Anno 117 a `Difficulty`.
pub fn writes_mod(
    own: &Settings,
    (which, assets): (Which, &str),
    between: &[String; 2],
    folder: &Path,
) -> Result<(), String> {
    if folder.exists() {
        return Err(format!("{} is there already: name a new folder", folder.display()));
    }
    let list = folder.join(assets);
    let above = list.parent().ok_or("the settings have no folder")?;
    std::fs::create_dir_all(above).map_err(|why| format!("{}: {why}", above.display()))?;
    let english = |own: &str| Json::Object(vec![("English".into(), own.into())]);
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    let said = format!("Puts values back that changed from {} to {}", between[0], between[1]);
    let mut about = vec![
        ("ModID".to_string(), Json::from(&*mod_id(&name))),
        ("Version".into(), "1.0.0".into()),
        ("Anno".into(), Json::from(if which == Which::Anno117 { 8usize } else { 7 })),
        ("Category".into(), english("Gameplay")),
        ("ModName".into(), english(&name)),
        ("Description".into(), english(&said)),
    ];
    if which == Which::Anno117 {
        about.push(("Difficulty".into(), "unchanged".into()));
    }
    for (to, text) in [
        (list, mod_ops(own.changed.iter())),
        (folder.join("modinfo.json"), Json::Object(about).to_string()),
    ] {
        std::fs::write(&to, text).map_err(|why| format!("{}: {why}", to.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn changed(guid: i64, path: &str) -> Changed {
        let who = Who { guid, template: "Wall".into(), name: format!("</script> {guid}") };
        let change = Change { path: path.into(), old: Some("1".into()), new: None };
        Changed { who, changes: vec![change], back: Vec::new() }
    }

    #[test]
    fn a_mod_has_a_name_that_the_game_takes() {
        assert_eq!(
            ["My_Mod (2.0)", "a--b-", "ö", "2.0"].map(mod_id),
            ["my-mod-2-0", "a-b", "takes-back", "takes-back-2-0"]
        );
    }

    #[test]
    fn what_many_share_is_said_once() {
        let mut all: Vec<Changed> =
            (0..30).map(|at| changed(at, &format!("/V/Item[{at}]"))).collect();
        all.push(changed(99, "/V/River"));
        let own = Settings { changed: all, ..Settings::default() };
        let between = ["a".to_string(), "b".to_string()];
        let lines = lines(&own, &between);
        assert!(lines.contains(&"  30 assets changed only in /V/Item".into()), "{lines:?}");
        assert_eq!(lines.iter().filter(|own| own.contains("(99, Wall)")).count(), 1);
        assert!(!lines.iter().any(|own| own.contains("(7, Wall)")));
        let page = page(&own, &between, "A", "today");
        assert_eq!(page.matches("</script>").count(), 2);
        assert_eq!(only(own.clone(), "river").changed.len(), 1);
        assert_eq!(only(own, "99").changed.len(), 1);
    }
}
