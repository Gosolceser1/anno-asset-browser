//! One property of a game, whole: a row for each of its tags with its type, its choices or limits, its default, the
//! studio's sentence, what the assets say, which function of the exe takes the name and into which field, and who of us
//! names it. And back: which tag a field is.
//!
//! The function is the one that takes the most names of this property; the same name can belong to another property
//! too, so that a tag alone in a function is a lead. What the function does with it, its code says.
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;

use anno_files::assets::{self, Reading, Wanted};
use anno_files::catalogue::sources;
use anno_files::game::Which;

use crate::every::{Of, ROOT, Table};
use crate::exe::Exe;
use crate::takers::{self, Taker};
use crate::unpacked::Shipped;

const COMMON: usize = 3; // values that are told with how often they are said
const CHOICES: usize = 8; // names of a choice
const BRIEF: usize = 10; // tags in a short answer
const ALIKE: usize = 12; // names of other properties that are told

/// How a property is shown.
pub struct How {
    /// Only the tags that go into this field.
    pub field: Option<u64>,
    pub is_brief: bool,
}

/// Where the exe takes a tag.
#[derive(Clone, Debug, PartialEq)]
pub struct Taken {
    pub function: u64,
    pub call: Option<u64>,
    pub field: Option<String>,
}

/// The number that is added in `[rbx+0x40]`.
fn offset(field: &str) -> Option<u64> {
    let (_, number) = field.rsplit_once("0x")?;
    u64::from_str_radix(number.trim_end_matches(']'), 16).ok()
}

/// For each of the *names* that belong together, in small letters, the function that takes the most of them.
pub fn of_exe(exe: &Exe, is_117: bool, names: &[String]) -> HashMap<String, Taken> {
    chosen(&takers::of_names(exe, is_117, names).0.iter().collect::<Vec<_>>(), names.len())
}

/// The same for all tags of all properties, by their places in the *table*.
pub fn of_all(exe: &Exe, is_117: bool, table: &Table) -> HashMap<usize, Taken> {
    let below = table.below(ROOT);
    let mut names: Vec<String> = below[1..].iter().map(|own| table.name(*own).to_owned()).collect();
    names.sort();
    names.dedup();
    let all = takers::of_names(exe, is_117, &names).0;
    let mut by_name: HashMap<&str, Vec<&Taker>> = HashMap::new();
    all.iter().for_each(|own| by_name.entry(&own.tag).or_default().push(own));
    let mut found = HashMap::new();
    for root in table.properties().filter_map(|own| table.property(own)) {
        let below = table.below(root);
        let names: BTreeSet<&str> = below.iter().map(|own| table.name(*own)).collect();
        let own: Vec<&Taker> =
            names.iter().filter_map(|own| by_name.get(own)).flatten().copied().collect();
        let taken = chosen(&own, names.len());
        let of = |at: usize| Some((at, taken.get(&table.name(at).to_lowercase())?.clone()));
        found.extend(below.into_iter().filter_map(of));
    }
    found
}

fn chosen(all: &[&Taker], count: usize) -> HashMap<String, Taken> {
    let mut by_function: HashMap<u64, BTreeSet<&str>> = HashMap::new();
    for own in all {
        by_function.entry(own.function).or_default().insert(&own.tag);
    }
    let least = count.clamp(1, 2);
    let mut found: HashMap<String, (usize, Taken)> = HashMap::new();
    for own in all {
        let weight = by_function[&own.function].len();
        if weight < least {
            continue;
        }
        let field = own.reader.as_ref().and_then(|own| own.field.clone());
        let call = own.reader.as_ref().and_then(|own| own.call);
        let new = Taken { function: own.function, call, field };
        let at = found.entry(own.tag.to_lowercase());
        let known = at.or_insert_with(|| (weight, new.clone()));
        // Of the same weight the one that tells its field.
        if (weight, new.field.is_some()) > (known.0, known.1.field.is_some()) {
            *known = (weight, new);
        }
    }
    found.into_iter().map(|(name, own)| (name, own.1)).collect()
}

/// The table of the game with the *property* counted in its assets. None: it has no such property.
fn counted(game: &Shipped, property: &str) -> Result<(Table, Option<usize>), String> {
    let from = sources(game.which);
    let mut table = Table::described(game)?;
    table.walk(&game.bytes(from.properties)?, Of::Defaults);
    table.walk(&game.bytes(from.templates)?, Of::Templates);
    let Some(root) = table.property(property) else { return Ok((table, None)) };
    let tag = format!("<{}>", table.name(root));
    let raw = game.bytes(from.assets)?;
    let wanted = Wanted::new(b"", tag.as_bytes()).ok_or("no tags")?;
    let all = assets::entries(&raw, &wanted, Reading::Bytes);
    for own in all.ok_or("assets.xml: not readable")?.iter().filter(|own| own.tags != 0) {
        table.walk(&raw[own.start as usize..own.end as usize], Of::Assets);
    }
    Ok((table, Some(root)))
}

/// What is known of the property *name*.
pub fn told(
    game: &Shipped,
    exe: &Exe,
    named: &HashMap<String, BTreeSet<String>>,
    name: &str,
    how: &How,
) -> Result<String, String> {
    let is_117 = game.which == Which::Anno117;
    let number = if is_117 { "117" } else { "1800" };
    let (table, root) = counted(game, name)?;
    let Some(root) = root else {
        let small = name.to_lowercase();
        let like: Vec<&str> =
            table.properties().filter(|own| own.to_lowercase().contains(&small)).collect();
        let more = like.len().saturating_sub(ALIKE);
        let more = if more > 0 { format!(" and {more} more") } else { String::new() };
        let like = like.iter().take(ALIKE).copied().collect::<Vec<_>>().join(", ");
        let like = if like.is_empty() { String::new() } else { format!("; there is {like}{more}") };
        return Ok(format!("  Anno {number}: no property {name}{like}\n"));
    };
    let below = table.below(root);
    let mut names: Vec<String> = below.iter().map(|own| table.name(*own).to_owned()).collect();
    names.sort();
    names.dedup();
    let taken = of_exe(exe, is_117, &names);
    let of = |at: usize| taken.get(&table.name(at).to_lowercase());
    let mut told = format!(
        "  property {} of Anno {number}: {} tags, {} of them described by the game; {}\n",
        table.name(root),
        below.len() - 1,
        below[1..].iter().filter(|own| table.kind(**own).is_some()).count(),
        table.said_by(root),
    );
    let is_in = |at: &usize| {
        how.field.is_none_or(|field| {
            of(*at).and_then(|own| offset(own.field.as_deref()?)).is_some_and(|own| own == field)
        })
    };
    let rows: Vec<usize> = below[1..].iter().copied().filter(is_in).collect();
    if rows.is_empty()
        && let Some(field) = how.field
    {
        let _ = writeln!(told, "  no tag of it is known to go into a field at {field:#x}");
    }
    let most = if how.is_brief { BRIEF } else { usize::MAX };
    for at in rows.iter().take(most) {
        let _ = writeln!(told, "  {}", table.told(*at, CHOICES));
        if !how.is_brief {
            let common = table.common(*at, COMMON);
            let common =
                if common.is_empty() { String::new() } else { format!("; most say {common}") };
            let _ = writeln!(told, "      {}{common}", table.said_by(*at));
        }
        if let Some(own) = of(*at) {
            let call = own.call.map_or(String::new(), |own| format!(" by {own:#x}"));
            let map = crate::map::loaded().filter(|_| !is_117);
            let field = map.and_then(|map| map.said(own.function, table.name(*at)));
            let field = field.or_else(|| own.field.as_ref().map(|own| format!("-> [{own}]")));
            let field = field.map_or(String::new(), |own| format!(" {own}"));
            let _ = writeln!(told, "      exe: {:#x} takes it{call}{field}", own.function);
        }
        if !how.is_brief {
            let files = named.get(&table.name(*at).to_lowercase());
            let files = files.map_or("nobody".into(), crate::every::shown);
            let _ = writeln!(told, "      named in our code: {files}");
        }
    }
    if rows.len() > most {
        let _ = writeln!(told, "  and {} more without --brief", rows.len() - most);
    }
    Ok(told)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tags::Reader;

    #[test]
    fn the_function_with_the_most_names_counts() {
        let taker = |tag: &str, function: u64, field: Option<&str>| Taker {
            tag: tag.into(),
            name: 0,
            site: 0,
            function,
            register: String::new(),
            reader: Some(Reader { call: None, field: field.map(str::to_owned) }),
            is_loose: false,
        };
        let all = [
            taker("A", 1, None),
            taker("A", 2, None),
            taker("A", 2, Some("rbx+0x18")),
            taker("B", 2, Some("rbx+0x1c")),
            taker("C", 3, Some("rbx+0x20")),
        ];
        let found = chosen(&all.iter().collect::<Vec<_>>(), 3);
        assert_eq!((found["a"].function, found["a"].field.as_deref()), (2, Some("rbx+0x18")));
        assert!(!found.contains_key("c"));
        assert_eq!(offset("rbx+0x18"), Some(0x18));
        assert_eq!(offset("stack"), None);
    }

    /// Each property has the tags that the studio's own file lists, and a value of both sides where they differ.
    /// ANNO_GAMES: the folders of both, Anno 1800 first.
    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn a_property_has_the_tags_of_the_studio() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Shipped::open(std::path::Path::new(folder)).unwrap();
            let number = if game.which == Which::Anno117 { "117" } else { "1800" };
            let from = crate::meant::source(number == "117");
            let text = String::from_utf8(game.bytes(from.definitions).unwrap()).unwrap();
            for name in ["Mesh", "Building", "Distribution", "SoundEmitter", "ModuleOwner"] {
                let clock = std::time::Instant::now();
                let (table, root) = counted(&game, name).unwrap();
                let Some(root) = root else {
                    println!("{number} {name}: none");
                    continue;
                };
                // Counted in the text itself: the definitions between this property and its end.
                let at = text.match_indices("<Property>").map(|own| own.0).find(|at| {
                    text[at + 10..].trim_start().starts_with(&format!("<Name>{name}</Name>"))
                });
                let own = &text[at.unwrap()..];
                let end = own.find("</Property>").unwrap();
                let listed = own[..end].matches("<ValueDefinition>").count();
                let described =
                    table.below(root)[1..].iter().filter(|own| table.kind(**own).is_some()).count();
                println!("{number} {name}: {described} of {listed}, {:?}", clock.elapsed());
                assert_eq!(described, listed);
            }
        }
    }
}
